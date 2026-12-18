//! The administrator shell's environment (issue #360, ADR-0015 amendment 3, review M4).
//!
//! The elevated program gets its environment from whoever triggered the consent prompt: the launcher's own block, or
//! one built from `HKCU\Environment`. Any program of the user can write both. Variables there can load code into the
//! shell before anything is typed: `COR_PROFILER` (Windows PowerShell), `CORECLR_*` and `DOTNET_STARTUP_HOOKS`
//! (PowerShell 7), `PSModulePath`, or a `PATH`, `PATHEXT` or `ComSpec` that a typed command would follow.
//!
//! So the elevated program throws its inherited environment away before anything else runs and builds a new one:
//! - **system values** it reads itself: `SystemRoot`, `windir`, `SystemDrive`, `ComSpec` (System32's `cmd.exe`),
//!   Program Files, ProgramData, Public, the computer name;
//! - **the machine environment** (`HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Environment`), with
//!   `REG_EXPAND_SZ` values expanded against what is already built, never against the inherited block;
//! - **the identity** of the account it runs as: `USERNAME`, `USERDOMAIN`, `USERPROFILE`, `HOMEDRIVE`, `HOMEPATH`,
//!   `APPDATA`, `LOCALAPPDATA`, `TEMP` and `TMP` (the account's `AppData\Local\Temp`), from the token and the
//!   known-folder API.
//!
//! Nothing else survives. Dropped even when the machine environment sets them: the .NET profiler and start-up hook
//! families (`COR_*`, `CORECLR_*`, `COMPlus_*`, `DOTNET_*`), `__PSLockdownPolicy` and
//! `PSExecutionPolicyPreference`. `PSModulePath` and `PATH` keep no folder under the user's profile.
//!
//! What this does not cover: PowerShell itself adds the user's module folder (`Documents\…\Modules`) when it starts
//! and loads PSReadLine from there if one is present. Known folders follow the user's own redirection settings.
//!
//! [`shell_env`] is pure and tested on every OS; `lib.rs` of the admin shell calls [`clean_process_env`] on Windows,
//! first thing, before any thread exists.

/// One value of the machine environment as the registry holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MachineValue {
    pub name: String,
    pub value: String,
    /// `REG_EXPAND_SZ`: `%NAME%` references are expanded.
    pub expand: bool,
}

/// An environment, names compared without case (as Windows does), first spelling kept.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Env(Vec<(String, String)>);

impl Env {
    pub fn get(&self, name: &str) -> Option<&str> {
        self.0
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }

    pub fn set(&mut self, name: &str, value: String) {
        match self
            .0
            .iter_mut()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
        {
            Some(slot) => slot.1 = value,
            None => self.0.push((name.to_string(), value)),
        }
    }

    pub fn remove(&mut self, name: &str) {
        self.0.retain(|(k, _)| !k.eq_ignore_ascii_case(name));
    }

    pub fn vars(&self) -> &[(String, String)] {
        &self.0
    }
}

/// Names that never reach the shell, whoever set them.
pub fn dropped(name: &str) -> bool {
    let up = name.to_ascii_uppercase();
    ["COR_", "CORECLR_", "COMPLUS_", "DOTNET_"]
        .iter()
        .any(|p| up.starts_with(p))
        || matches!(
            up.as_str(),
            "__PSLOCKDOWNPOLICY" | "PSEXECUTIONPOLICYPREFERENCE"
        )
}

/// System values the machine environment can't replace.
const OWN: [&str; 4] = ["SystemRoot", "windir", "SystemDrive", "ComSpec"];

/// Identity values: only from the token and the known folders.
pub const IDENTITY: [&str; 9] = [
    "USERNAME",
    "USERDOMAIN",
    "USERPROFILE",
    "HOMEDRIVE",
    "HOMEPATH",
    "APPDATA",
    "LOCALAPPDATA",
    "TEMP",
    "TMP",
];

/// Windows' default `PATHEXT`, when the machine environment has none.
pub const PATHEXT_DEFAULT: &str = ".COM;.EXE;.BAT;.CMD;.VBS;.VBE;.JS;.JSE;.WSF;.WSH;.MSC";

/// `%NAME%` references replaced from `env` (names without case); an unknown name stays as written, as Windows
/// leaves it.
pub fn expand(value: &str, env: &Env) -> String {
    let mut out = String::with_capacity(value.len());
    let mut rest = value;
    while let Some(start) = rest.find('%') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        match after.find('%') {
            Some(end) if end > 0 => {
                let name = &after[..end];
                match env.get(name) {
                    Some(v) => out.push_str(v),
                    None => {
                        out.push('%');
                        out.push_str(name);
                        out.push('%');
                    }
                }
                rest = &after[end + 1..];
            }
            _ => {
                out.push('%');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// `C:\Users\name` → (`C:`, `\Users\name`).
pub fn home_parts(profile: &str) -> Option<(String, String)> {
    let b = profile.as_bytes();
    if b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && b[2] == b'\\' {
        Some((profile[..2].to_string(), profile[2..].to_string()))
    } else {
        None
    }
}

/// A `;` list without entries under any of `user_dirs` and without unexpanded `%` references.
fn without_user_entries(list: &str, user_dirs: &[String]) -> String {
    list.split(';')
        .filter(|e| !e.trim().is_empty())
        .filter(|e| !e.contains('%'))
        .filter(|e| {
            let e = e.trim().to_ascii_lowercase();
            !user_dirs.iter().any(|d| {
                let d = d.trim_end_matches('\\').to_ascii_lowercase();
                !d.is_empty() && (e == d || e.starts_with(&format!("{d}\\")))
            })
        })
        .collect::<Vec<_>>()
        .join(";")
}

/// The shell's environment (review M4): `system`, then the machine environment (`REG_SZ` first, then the expanded
/// `REG_EXPAND_SZ` values), then `identity` over both. Dropped names go; `PATH` and `PSModulePath` lose every folder
/// under the user's profile, `APPDATA` or `LOCALAPPDATA`. Nothing of the inherited environment is an input.
pub fn shell_env(system: &Env, machine: &[MachineValue], identity: &Env) -> Env {
    let mut env = system.clone();
    let own = |name: &str| OWN.iter().any(|o| o.eq_ignore_ascii_case(name));
    let ident = |name: &str| IDENTITY.iter().any(|o| o.eq_ignore_ascii_case(name));
    for v in machine.iter().filter(|v| !v.expand) {
        if !own(&v.name) && !ident(&v.name) {
            env.set(&v.name, v.value.clone());
        }
    }
    for v in machine.iter().filter(|v| v.expand) {
        if !own(&v.name) && !ident(&v.name) {
            let value = expand(&v.value, &env);
            env.set(&v.name, value);
        }
    }
    for name in IDENTITY {
        match identity.get(name) {
            Some(v) => env.set(name, v.to_string()),
            None => env.remove(name),
        }
    }
    let user_dirs: Vec<String> = ["USERPROFILE", "APPDATA", "LOCALAPPDATA"]
        .iter()
        .filter_map(|n| identity.get(n).map(str::to_string))
        .collect();
    for list in ["PATH", "PSModulePath"] {
        if let Some(v) = env.get(list).map(str::to_string) {
            env.set(list, without_user_entries(&v, &user_dirs));
        }
    }
    if env.get("PATHEXT").is_none_or(|v| v.trim().is_empty()) {
        env.set("PATHEXT", PATHEXT_DEFAULT.into());
    }
    let names: Vec<String> = env.vars().iter().map(|(k, _)| k.clone()).collect();
    for n in names.iter().filter(|n| dropped(n)) {
        env.remove(n);
    }
    env
}

/// Windows: replaces this process's environment with [`shell_env`] built from the system, the machine environment
/// and the account. Call it first thing, before any other thread exists (changing the environment is not
/// thread-safe). The shell then inherits only this. Elsewhere: `Unsupported`.
pub fn clean_process_env() -> std::io::Result<()> {
    imp::clean_process_env()
}

#[cfg(windows)]
#[allow(unsafe_code)]
mod imp {
    use super::{Env, MachineValue, home_parts, shell_env};
    use crate::shells::imp::{Guid, known_folder};
    use std::ffi::OsString;
    use std::io::{Error, ErrorKind};
    use std::os::windows::ffi::OsStringExt;

    const HKEY_LOCAL_MACHINE: isize = 0x8000_0002_u32 as i32 as isize;
    const KEY_READ: u32 = 0x2_0019;
    const KEY_WOW64_64KEY: u32 = 0x0100;
    const REG_SZ: u32 = 1;
    const REG_EXPAND_SZ: u32 = 2;
    const ERROR_NO_MORE_ITEMS: i32 = 259;
    const ERROR_MORE_DATA: i32 = 234;
    const MACHINE_KEY: &str = r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment";

    const fn guid(data1: u32, data2: u16, data3: u16, data4: [u8; 8]) -> Guid {
        Guid {
            data1,
            data2,
            data3,
            data4,
        }
    }
    /// knownfolders.h
    const PROFILE: Guid = guid(
        0x5e6c_858f,
        0x0e22,
        0x4760,
        [0x9a, 0xfe, 0xea, 0x33, 0x17, 0xb6, 0x71, 0x73],
    );
    const ROAMING_APP_DATA: Guid = guid(
        0x3eb6_85db,
        0x65f9,
        0x4cf6,
        [0xa0, 0x3a, 0xe3, 0xef, 0x65, 0x72, 0x9f, 0x3d],
    );
    const LOCAL_APP_DATA: Guid = guid(
        0xf1b3_2785,
        0x6fba,
        0x4fcf,
        [0x9d, 0x55, 0x7b, 0x8e, 0x7f, 0x15, 0x70, 0x91],
    );
    const PROGRAM_DATA: Guid = guid(
        0x62ab_5d82,
        0xfdc1,
        0x4dc3,
        [0xa9, 0xdd, 0x07, 0x0d, 0x1d, 0x49, 0x5d, 0x97],
    );
    const PUBLIC: Guid = guid(
        0xdfdf_76a2,
        0xc82a,
        0x4d63,
        [0x90, 0x6a, 0x56, 0x44, 0xac, 0x45, 0x73, 0x85],
    );
    const PROGRAM_FILES: Guid = guid(
        0x905e_63b6,
        0xc1bf,
        0x494e,
        [0xb2, 0x9c, 0x65, 0xb7, 0x32, 0xd3, 0xd2, 0x1a],
    );
    const PROGRAM_FILES_X86: Guid = guid(
        0x7c5a_40ef,
        0xa0fb,
        0x4bfc,
        [0x87, 0x4a, 0xc0, 0xf2, 0xe0, 0xb9, 0xfa, 0x8e],
    );
    const PROGRAM_FILES_COMMON: Guid = guid(
        0xf7f1_ed05,
        0x9f6d,
        0x47a2,
        [0xaa, 0xae, 0x29, 0xd3, 0x17, 0xc6, 0xf0, 0x66],
    );
    const PROGRAM_FILES_COMMON_X86: Guid = guid(
        0xde97_4d24,
        0xd9c6,
        0x4d3e,
        [0xbf, 0x91, 0xf4, 0x45, 0x51, 0x20, 0xb9, 0x17],
    );

    #[link(name = "advapi32")]
    unsafe extern "system" {
        fn RegOpenKeyExW(
            key: isize,
            subkey: *const u16,
            options: u32,
            sam: u32,
            out: *mut isize,
        ) -> i32;
        fn RegEnumValueW(
            key: isize,
            index: u32,
            name: *mut u16,
            name_len: *mut u32,
            reserved: *mut u32,
            kind: *mut u32,
            data: *mut u8,
            data_len: *mut u32,
        ) -> i32;
        fn RegCloseKey(key: isize) -> i32;
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetSystemWindowsDirectoryW(buffer: *mut u16, size: u32) -> u32;
        fn GetComputerNameW(buffer: *mut u16, size: *mut u32) -> i32;
    }

    fn text(path: std::path::PathBuf) -> std::io::Result<String> {
        path.into_os_string()
            .into_string()
            .map_err(|_| Error::new(ErrorKind::InvalidData, "a system path is not Unicode"))
    }

    fn windows_dir() -> std::io::Result<String> {
        let mut buf = [0u16; 260];
        // SAFETY: `buf` is live and writable for its length.
        let n = unsafe { GetSystemWindowsDirectoryW(buf.as_mut_ptr(), buf.len() as u32) };
        if n == 0 || n as usize >= buf.len() {
            return Err(Error::last_os_error());
        }
        OsString::from_wide(&buf[..n as usize])
            .into_string()
            .map_err(|_| Error::new(ErrorKind::InvalidData, "Windows folder is not Unicode"))
    }

    fn computer_name() -> Option<String> {
        let mut buf = [0u16; 64];
        let mut len = buf.len() as u32;
        // SAFETY: `buf` is live and writable for `len` units; Windows writes the length back.
        if unsafe { GetComputerNameW(buf.as_mut_ptr(), &raw mut len) } == 0 {
            return None;
        }
        OsString::from_wide(&buf[..len as usize]).into_string().ok()
    }

    /// The machine environment's string values, as stored.
    fn machine() -> std::io::Result<Vec<MachineValue>> {
        let key_name: Vec<u16> = MACHINE_KEY.encode_utf16().chain(Some(0)).collect();
        let mut key: isize = 0;
        // SAFETY: the subkey is NUL-terminated and live; `key` is a live out pointer.
        let rc = unsafe {
            RegOpenKeyExW(
                HKEY_LOCAL_MACHINE,
                key_name.as_ptr(),
                0,
                KEY_READ | KEY_WOW64_64KEY,
                &raw mut key,
            )
        };
        if rc != 0 {
            return Err(Error::from_raw_os_error(rc));
        }
        let mut out = Vec::new();
        let mut name = vec![0u16; 16_384];
        let mut data = vec![0u8; 8_192];
        let mut index = 0u32;
        let result = loop {
            let mut name_len = name.len() as u32;
            let mut data_len = data.len() as u32;
            let mut kind = 0u32;
            // SAFETY: both buffers are live and writable for the lengths passed; Windows writes the lengths back.
            let rc = unsafe {
                RegEnumValueW(
                    key,
                    index,
                    name.as_mut_ptr(),
                    &raw mut name_len,
                    std::ptr::null_mut(),
                    &raw mut kind,
                    data.as_mut_ptr(),
                    &raw mut data_len,
                )
            };
            if rc == ERROR_NO_MORE_ITEMS {
                break Ok(out);
            }
            if rc == ERROR_MORE_DATA && data.len() < (1 << 20) {
                data.resize(data.len() * 4, 0);
                continue;
            }
            if rc != 0 {
                break Err(Error::from_raw_os_error(rc));
            }
            index += 1;
            if kind != REG_SZ && kind != REG_EXPAND_SZ {
                continue;
            }
            let units: Vec<u16> = data[..data_len as usize]
                .as_chunks::<2>()
                .0
                .iter()
                .map(|c| u16::from_le_bytes(*c))
                .collect();
            let end = units.iter().position(|&u| u == 0).unwrap_or(units.len());
            let (Ok(n), Ok(v)) = (
                OsString::from_wide(&name[..name_len as usize]).into_string(),
                OsString::from_wide(&units[..end]).into_string(),
            ) else {
                continue;
            };
            out.push(MachineValue {
                name: n,
                value: v,
                expand: kind == REG_EXPAND_SZ,
            });
        };
        // SAFETY: `key` was opened above.
        unsafe { RegCloseKey(key) };
        result
    }

    fn system() -> std::io::Result<Env> {
        let mut e = Env::default();
        let windir = windows_dir()?;
        e.set("SystemRoot", windir.clone());
        e.set("windir", windir.clone());
        e.set("SystemDrive", windir.get(..2).unwrap_or("C:").to_string());
        e.set(
            "ComSpec",
            text(crate::shells::system_dir()?.join("cmd.exe"))?,
        );
        let program_data = text(known_folder(&PROGRAM_DATA)?)?;
        e.set("ProgramData", program_data.clone());
        e.set("ALLUSERSPROFILE", program_data);
        for (name, id) in [
            ("PUBLIC", &PUBLIC),
            ("ProgramFiles", &PROGRAM_FILES),
            ("ProgramW6432", &PROGRAM_FILES),
            ("ProgramFiles(x86)", &PROGRAM_FILES_X86),
            ("CommonProgramFiles", &PROGRAM_FILES_COMMON),
            ("CommonProgramW6432", &PROGRAM_FILES_COMMON),
            ("CommonProgramFiles(x86)", &PROGRAM_FILES_COMMON_X86),
        ] {
            if let Ok(p) = known_folder(id).and_then(text) {
                e.set(name, p);
            }
        }
        if let Some(c) = computer_name() {
            e.set("COMPUTERNAME", c);
        }
        Ok(e)
    }

    fn identity() -> std::io::Result<Env> {
        let mut e = Env::default();
        let account = crate::this_account()?;
        match account.rsplit_once('\\') {
            Some((domain, name)) => {
                e.set("USERDOMAIN", domain.to_string());
                e.set("USERNAME", name.to_string());
            }
            None => e.set("USERNAME", account),
        }
        let profile = text(known_folder(&PROFILE)?)?;
        if let Some((drive, path)) = home_parts(&profile) {
            e.set("HOMEDRIVE", drive);
            e.set("HOMEPATH", path);
        }
        e.set("USERPROFILE", profile);
        e.set("APPDATA", text(known_folder(&ROAMING_APP_DATA)?)?);
        let local = text(known_folder(&LOCAL_APP_DATA)?)?;
        let temp = format!("{local}\\Temp");
        e.set("LOCALAPPDATA", local);
        e.set("TEMP", temp.clone());
        e.set("TMP", temp);
        Ok(e)
    }

    pub fn clean_process_env() -> std::io::Result<()> {
        let env = shell_env(&system()?, &machine()?, &identity()?);
        let old: Vec<OsString> = std::env::vars_os().map(|(k, _)| k).collect();
        for k in old {
            // SAFETY: called by the elevated program first thing, before any other thread exists (see the caller).
            unsafe { std::env::remove_var(k) };
        }
        for (k, v) in env.vars() {
            // SAFETY: as above.
            unsafe { std::env::set_var(k, v) };
        }
        Ok(())
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn clean_process_env() -> std::io::Result<()> {
        Err(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "Windows only",
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(v: &[(&str, &str)]) -> Env {
        let mut e = Env::default();
        for (k, val) in v {
            e.set(k, val.to_string());
        }
        e
    }

    fn sz(name: &str, value: &str) -> MachineValue {
        MachineValue {
            name: name.into(),
            value: value.into(),
            expand: false,
        }
    }

    fn ex(name: &str, value: &str) -> MachineValue {
        MachineValue {
            expand: true,
            ..sz(name, value)
        }
    }

    fn system() -> Env {
        env(&[
            ("SystemRoot", r"C:\Windows"),
            ("windir", r"C:\Windows"),
            ("SystemDrive", "C:"),
            ("ComSpec", r"C:\Windows\system32\cmd.exe"),
            ("ProgramFiles", r"C:\Program Files"),
        ])
    }

    fn identity() -> Env {
        env(&[
            ("USERNAME", "admin"),
            ("USERDOMAIN", "LAB"),
            ("USERPROFILE", r"C:\Users\admin"),
            ("HOMEDRIVE", "C:"),
            ("HOMEPATH", r"\Users\admin"),
            ("APPDATA", r"C:\Users\admin\AppData\Roaming"),
            ("LOCALAPPDATA", r"C:\Users\admin\AppData\Local"),
            ("TEMP", r"C:\Users\admin\AppData\Local\Temp"),
            ("TMP", r"C:\Users\admin\AppData\Local\Temp"),
        ])
    }

    fn machine() -> Vec<MachineValue> {
        vec![
            ex(
                "Path",
                r"%SystemRoot%\system32;%SystemRoot%;%SystemRoot%\System32\Wbem;C:\Users\admin\AppData\Local\Microsoft\WindowsApps;%USERPROFILE%\bin",
            ),
            sz("PATHEXT", ".COM;.EXE;.BAT;.CMD"),
            ex(
                "PSModulePath",
                r"%ProgramFiles%\WindowsPowerShell\Modules;%SystemRoot%\system32\WindowsPowerShell\v1.0\Modules;C:\Users\admin\Documents\WindowsPowerShell\Modules",
            ),
            sz("OS", "Windows_NT"),
            sz("NUMBER_OF_PROCESSORS", "8"),
            ex("TEMP", r"%SystemRoot%\TEMP"),
            sz("COR_ENABLE_PROFILING", "1"),
            sz("ComSpec", r"C:\evil\cmd.exe"),
            sz("__PSLockdownPolicy", "8"),
        ]
    }

    /// Review M4, section 5.2 item 3: what the launcher or `HKCU\Environment` could set is not an input at all,
    /// and the dangerous names don't survive even from the machine environment.
    #[test]
    fn the_shell_gets_machine_system_and_identity_values_only() {
        let e = shell_env(&system(), &machine(), &identity());
        assert_eq!(
            e.get("PATH"),
            Some(r"C:\Windows\system32;C:\Windows;C:\Windows\System32\Wbem")
        );
        assert_eq!(e.get("PATHEXT"), Some(".COM;.EXE;.BAT;.CMD"));
        assert_eq!(
            e.get("PSModulePath"),
            Some(
                r"C:\Program Files\WindowsPowerShell\Modules;C:\Windows\system32\WindowsPowerShell\v1.0\Modules"
            )
        );
        assert_eq!(e.get("ComSpec"), Some(r"C:\Windows\system32\cmd.exe"));
        assert_eq!(e.get("TEMP"), Some(r"C:\Users\admin\AppData\Local\Temp"));
        assert_eq!(e.get("USERNAME"), Some("admin"));
        assert_eq!(e.get("OS"), Some("Windows_NT"));
        for gone in ["COR_ENABLE_PROFILING", "__PSLockdownPolicy"] {
            assert_eq!(e.get(gone), None, "{gone}");
        }
        for (k, _) in e.vars() {
            assert!(!dropped(k), "{k}");
        }
    }

    #[test]
    fn the_dropped_families() {
        for n in [
            "COR_ENABLE_PROFILING",
            "COR_PROFILER",
            "cor_profiler_path",
            "CORECLR_ENABLE_PROFILING",
            "CORECLR_PROFILER_PATH",
            "COMPlus_EnableDiagnostics",
            "DOTNET_STARTUP_HOOKS",
            "DOTNET_ADDITIONAL_DEPS",
            "__PSLockdownPolicy",
            "PSExecutionPolicyPreference",
        ] {
            assert!(dropped(n), "{n}");
        }
        for n in ["PATH", "PSModulePath", "COMPUTERNAME", "CORE", "OS"] {
            assert!(!dropped(n), "{n}");
        }
    }

    /// An identity value the account doesn't have is absent, never taken from the machine environment.
    #[test]
    fn identity_values_come_only_from_the_account() {
        let e = shell_env(
            &system(),
            &[sz("USERPROFILE", r"C:\evil"), sz("APPDATA", r"C:\evil")],
            &env(&[("USERNAME", "admin")]),
        );
        assert_eq!(e.get("USERPROFILE"), None);
        assert_eq!(e.get("APPDATA"), None);
        assert_eq!(e.get("PATHEXT"), Some(PATHEXT_DEFAULT));
    }

    #[test]
    fn expansion_uses_only_what_was_built() {
        let e = env(&[("SystemRoot", r"C:\Windows")]);
        assert_eq!(expand(r"%systemroot%\x", &e), r"C:\Windows\x");
        assert_eq!(expand(r"%NOPE%\x", &e), r"%NOPE%\x");
        assert_eq!(expand("100%", &e), "100%");
        assert_eq!(expand("%%", &e), "%%");
        assert_eq!(
            expand("a%SystemRoot%b%SystemRoot%", &e),
            r"aC:\WindowsbC:\Windows"
        );
    }

    #[test]
    fn home_drive_and_path() {
        assert_eq!(
            home_parts(r"C:\Users\admin"),
            Some(("C:".into(), r"\Users\admin".into()))
        );
        assert_eq!(home_parts(r"\\server\home"), None);
    }

    #[test]
    fn names_are_case_insensitive() {
        let mut e = env(&[("Path", "a")]);
        e.set("PATH", "b".into());
        assert_eq!(e.vars(), [("Path".to_string(), "b".to_string())]);
        e.remove("path");
        assert!(e.vars().is_empty());
    }

    #[cfg(not(windows))]
    #[test]
    fn nothing_changes_off_windows() {
        assert!(clean_process_env().is_err());
    }
}
