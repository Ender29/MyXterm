//! The fixed list of shells the administrator window may start (issue #360, ADR-0015 step 3, review M5).
//!
//! The elevated program accepts one argument, a shell id from [`AdminShell::ALL`], and finds the program itself in
//! system locations: `System32` from `GetSystemDirectoryW`, Program Files from the known-folder API. Never from `PATH`,
//! `%SystemRoot%`, `%ProgramFiles%` or any other environment variable, never from a session file or a custom path,
//! and never from the command line beyond the id.

use std::path::{Path, PathBuf};

/// A shell the administrator window can start.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AdminShell {
    /// Windows PowerShell 5.1 (`System32\WindowsPowerShell\v1.0\powershell.exe`).
    WindowsPowerShell,
    /// Command Prompt (`System32\cmd.exe`).
    Cmd,
    /// PowerShell 7 (`Program Files\PowerShell\<major>\pwsh.exe`), when installed there.
    Pwsh,
}

impl AdminShell {
    /// Every shell, in menu order.
    pub const ALL: [AdminShell; 3] = [
        AdminShell::WindowsPowerShell,
        AdminShell::Cmd,
        AdminShell::Pwsh,
    ];

    /// The id on the elevated program's command line.
    pub fn id(self) -> &'static str {
        match self {
            AdminShell::WindowsPowerShell => "powershell",
            AdminShell::Cmd => "cmd",
            AdminShell::Pwsh => "pwsh",
        }
    }

    /// The shell for an id: exact match only (no case folding, no paths, no extension).
    pub fn from_id(id: &str) -> Option<AdminShell> {
        AdminShell::ALL.into_iter().find(|s| s.id() == id)
    }

    /// The product name (not translated: product names stay as they are in every language).
    pub fn name(self) -> &'static str {
        match self {
            AdminShell::WindowsPowerShell => "Windows PowerShell",
            AdminShell::Cmd => "Command Prompt",
            AdminShell::Pwsh => "PowerShell 7",
        }
    }

    /// The shell's arguments in the administrator window: no code from the user profile (ADR-0015; any program of the
    /// same user can write `$PROFILE` and the `HKCU` AutoRun value). PowerShell: `-NoProfile` skips every profile
    /// script (`-NoLogo` as in a normal tab). Command Prompt: `/D` skips the AutoRun commands. Whoever wants their
    /// profile runs it themselves (`. $PROFILE`).
    pub fn args(self) -> &'static [&'static str] {
        match self {
            AdminShell::WindowsPowerShell | AdminShell::Pwsh => &["-NoLogo", "-NoProfile"],
            AdminShell::Cmd => &["/D"],
        }
    }

    /// The administrator shell that matches a local tab's program (`C:\…\pwsh.exe`, `cmd`, `powershell.exe`): by
    /// file name only, so the elevated side still resolves the path itself. Any other program (Git Bash, WSL, a
    /// custom path) and the default shell give Windows PowerShell.
    pub fn for_program(program: Option<&str>) -> AdminShell {
        let Some(p) = program else {
            return AdminShell::WindowsPowerShell;
        };
        let file = p
            .rsplit(['\\', '/'])
            .next()
            .unwrap_or(p)
            .to_ascii_lowercase();
        let stem = file.strip_suffix(".exe").unwrap_or(&file);
        match stem {
            "cmd" => AdminShell::Cmd,
            "pwsh" => AdminShell::Pwsh,
            _ => AdminShell::WindowsPowerShell,
        }
    }

    /// Where the program is, given `System32` and Program Files. For PowerShell 7, `pwsh_dirs` lists the folder
    /// names under `Program Files\PowerShell` and `exists` says whether a file is there.
    pub fn resolve(
        self,
        system32: &Path,
        program_files: Option<&Path>,
        pwsh_dirs: &[String],
        exists: impl Fn(&Path) -> bool,
    ) -> Option<PathBuf> {
        let path = match self {
            AdminShell::WindowsPowerShell => system32
                .join("WindowsPowerShell")
                .join("v1.0")
                .join("powershell.exe"),
            AdminShell::Cmd => system32.join("cmd.exe"),
            AdminShell::Pwsh => {
                let base = program_files?.join("PowerShell");
                let mut majors: Vec<(u32, &String)> = pwsh_dirs
                    .iter()
                    .filter_map(|d| pwsh_major(d).map(|m| (m, d)))
                    .collect();
                majors.sort_by_key(|a| std::cmp::Reverse(a.0));
                return majors
                    .into_iter()
                    .map(|(_, d)| base.join(d).join("pwsh.exe"))
                    .find(|p| exists(p));
            }
        };
        exists(&path).then_some(path)
    }
}

/// A `Program Files\PowerShell` folder name that is a plain major version (`7`), never a preview or anything else.
fn pwsh_major(dir: &str) -> Option<u32> {
    if dir.is_empty() || dir.len() > 3 || !dir.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    dir.parse().ok().filter(|&m| m >= 6)
}

/// What the elevated program's command line asked for: exactly one argument, a known id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Args {
    Shell(AdminShell),
    /// Anything else: no argument, more than one, an unknown id, or text that isn't Unicode.
    Refused(String),
}

/// Parses the arguments after the program name.
pub fn parse_args<I: IntoIterator<Item = std::ffi::OsString>>(args: I) -> Args {
    let args: Vec<std::ffi::OsString> = args.into_iter().collect();
    match args.as_slice() {
        [one] => match one.to_str().and_then(AdminShell::from_id) {
            Some(s) => Args::Shell(s),
            None => Args::Refused(format!("unknown shell {:?}", one.to_string_lossy())),
        },
        [] => Args::Refused("no shell named".into()),
        _ => Args::Refused(format!("{} arguments, expected one", args.len())),
    }
}

/// `System32`, from `GetSystemDirectoryW` (not `%SystemRoot%`).
pub fn system_dir() -> std::io::Result<PathBuf> {
    imp::system_dir()
}

/// The native Program Files folder, from `SHGetKnownFolderPath(FOLDERID_ProgramFiles)` (not `%ProgramFiles%`).
pub fn program_files_dir() -> std::io::Result<PathBuf> {
    imp::program_files_dir()
}

/// The current user's Downloads folder, from `SHGetKnownFolderPath(FOLDERID_Downloads)`: where Windows keeps it,
/// also after the user moved it to another drive (issue #337). Not an elevation matter; it lives here beside the one
/// known-folder call of the app. `Unsupported` off Windows.
pub fn downloads_dir() -> std::io::Result<PathBuf> {
    imp::downloads_dir()
}

/// Where `shell` is on this machine, found in the system locations above; `None` when it isn't installed.
pub fn locate(shell: AdminShell) -> std::io::Result<Option<PathBuf>> {
    let system32 = system_dir()?;
    let program_files = program_files_dir().ok();
    let pwsh_dirs: Vec<String> = match (&program_files, shell) {
        (Some(pf), AdminShell::Pwsh) => std::fs::read_dir(pf.join("PowerShell"))
            .map(|rd| {
                rd.filter_map(Result::ok)
                    .filter_map(|e| e.file_name().into_string().ok())
                    .collect()
            })
            .unwrap_or_default(),
        _ => Vec::new(),
    };
    Ok(
        shell.resolve(&system32, program_files.as_deref(), &pwsh_dirs, |p| {
            p.is_file()
        }),
    )
}

#[cfg(windows)]
#[allow(unsafe_code)]
pub(crate) mod imp {
    use std::ffi::{OsString, c_void};
    use std::io::{Error, ErrorKind};
    use std::os::windows::ffi::OsStringExt;
    use std::path::PathBuf;

    #[repr(C)]
    pub(crate) struct Guid {
        pub data1: u32,
        pub data2: u16,
        pub data3: u16,
        pub data4: [u8; 8],
    }

    /// `FOLDERID_ProgramFiles` {905E63B6-C1BF-494E-B29C-65B732D3D21A} (knownfolders.h).
    const FOLDERID_PROGRAM_FILES: Guid = Guid {
        data1: 0x905e_63b6,
        data2: 0xc1bf,
        data3: 0x494e,
        data4: [0xb2, 0x9c, 0x65, 0xb7, 0x32, 0xd3, 0xd2, 0x1a],
    };
    /// `FOLDERID_Downloads` {374DE290-123F-4565-9164-39C4925E467B} (knownfolders.h).
    const FOLDERID_DOWNLOADS: Guid = Guid {
        data1: 0x374d_e290,
        data2: 0x123f,
        data3: 0x4565,
        data4: [0x91, 0x64, 0x39, 0xc4, 0x92, 0x5e, 0x46, 0x7b],
    };
    /// MAX_PATH is enough for System32; a longer answer is refused.
    const MAX: u32 = 260;
    /// A known-folder path is far below this; a longer one is refused, never read on.
    const MAX_KNOWN: usize = 32_768;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetSystemDirectoryW(buffer: *mut u16, size: u32) -> u32;
    }

    #[link(name = "shell32")]
    unsafe extern "system" {
        fn SHGetKnownFolderPath(
            id: *const Guid,
            flags: u32,
            token: isize,
            path: *mut *mut u16,
        ) -> i32;
    }

    #[link(name = "ole32")]
    unsafe extern "system" {
        fn CoTaskMemFree(mem: *mut c_void);
    }

    pub fn system_dir() -> std::io::Result<PathBuf> {
        let mut buf = [0u16; MAX as usize];
        // SAFETY: `buf` is live and writable for MAX units.
        let n = unsafe { GetSystemDirectoryW(buf.as_mut_ptr(), MAX) };
        if n == 0 {
            return Err(Error::last_os_error());
        }
        if n >= MAX {
            return Err(Error::new(ErrorKind::InvalidData, "System32 path too long"));
        }
        Ok(PathBuf::from(OsString::from_wide(&buf[..n as usize])))
    }

    pub fn program_files_dir() -> std::io::Result<PathBuf> {
        known_folder(&FOLDERID_PROGRAM_FILES)
    }

    pub fn downloads_dir() -> std::io::Result<PathBuf> {
        known_folder(&FOLDERID_DOWNLOADS)
    }

    /// A known folder's path (`SHGetKnownFolderPath`, no token: the current user's).
    pub(crate) fn known_folder(id: &Guid) -> std::io::Result<PathBuf> {
        let mut out = std::ptr::null_mut::<u16>();
        // SAFETY: the GUID is live for the call; `out` is a live out pointer. The string is freed below whether or not
        // the call succeeded (CoTaskMemFree accepts null).
        let hr = unsafe { SHGetKnownFolderPath(id, 0, 0, &raw mut out) };
        let result = if hr < 0 || out.is_null() {
            Err(Error::other(format!(
                "SHGetKnownFolderPath failed ({hr:#x})"
            )))
        } else {
            let mut len = 0usize;
            // SAFETY: on success Windows returned a NUL-terminated string; the walk stops at the NUL or the cap.
            while len < MAX_KNOWN && unsafe { out.add(len).read() } != 0 {
                len += 1;
            }
            if len == MAX_KNOWN {
                Err(Error::new(
                    ErrorKind::InvalidData,
                    "known folder path too long",
                ))
            } else {
                // SAFETY: `len` initialized units precede the NUL (counted above).
                let units = unsafe { std::slice::from_raw_parts(out, len) };
                Ok(PathBuf::from(OsString::from_wide(units)))
            }
        };
        // SAFETY: `out` came from SHGetKnownFolderPath, whose documented release is CoTaskMemFree.
        unsafe { CoTaskMemFree(out.cast()) };
        result
    }
}

#[cfg(not(windows))]
mod imp {
    use std::path::PathBuf;

    fn unsupported() -> std::io::Error {
        std::io::Error::new(std::io::ErrorKind::Unsupported, "Windows only")
    }

    pub fn system_dir() -> std::io::Result<PathBuf> {
        Err(unsupported())
    }

    pub fn program_files_dir() -> std::io::Result<PathBuf> {
        Err(unsupported())
    }

    pub fn downloads_dir() -> std::io::Result<PathBuf> {
        Err(unsupported())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ADR-0015: no profile script and no AutoRun command runs in the elevated shell. The exact argument lists.
    #[test]
    fn the_shells_start_without_user_profile_code() {
        assert_eq!(
            AdminShell::WindowsPowerShell.args(),
            ["-NoLogo", "-NoProfile"]
        );
        assert_eq!(AdminShell::Pwsh.args(), ["-NoLogo", "-NoProfile"]);
        assert_eq!(AdminShell::Cmd.args(), ["/D"]);
        for s in AdminShell::ALL {
            let a = s.args();
            assert!(
                a.contains(&"-NoProfile") || a.contains(&"/D"),
                "{s:?} must skip profile code"
            );
            assert!(
                !a.iter().any(|x| x.eq_ignore_ascii_case("-Command")
                    || x.eq_ignore_ascii_case("-File")
                    || x.eq_ignore_ascii_case("/C")
                    || x.eq_ignore_ascii_case("/K")),
                "{s:?}: an interactive shell, nothing to run"
            );
        }
    }
    use std::ffi::OsString;

    fn os(v: &[&str]) -> Vec<OsString> {
        v.iter().map(OsString::from).collect()
    }

    #[test]
    fn ids_round_trip_and_nothing_else_parses() {
        for s in AdminShell::ALL {
            assert_eq!(AdminShell::from_id(s.id()), Some(s));
        }
        for bad in [
            "",
            "PowerShell",
            "cmd.exe",
            "pwsh ",
            "C:\\Windows\\System32\\cmd.exe",
            "bash",
            "wsl",
        ] {
            assert_eq!(AdminShell::from_id(bad), None, "{bad:?}");
        }
    }

    /// The only argument accepted is one known id: never a path, a second argument or an option.
    #[test]
    fn the_command_line_takes_exactly_one_known_id() {
        assert_eq!(parse_args(os(&["cmd"])), Args::Shell(AdminShell::Cmd));
        assert_eq!(parse_args(os(&["pwsh"])), Args::Shell(AdminShell::Pwsh));
        for bad in [
            os(&[]),
            os(&["cmd", "/c", "whoami"]),
            os(&["powershell", "-Command", "x"]),
            os(&["C:\\evil\\cmd.exe"]),
            os(&["--test-mode"]),
            os(&["cmd", "cmd"]),
        ] {
            assert!(
                matches!(parse_args(bad.clone()), Args::Refused(_)),
                "{bad:?}"
            );
        }
    }

    #[test]
    fn a_tab_program_maps_to_a_shell_by_file_name_only() {
        assert_eq!(AdminShell::for_program(None), AdminShell::WindowsPowerShell);
        assert_eq!(
            AdminShell::for_program(Some(r"C:\Program Files\PowerShell\7\pwsh.exe")),
            AdminShell::Pwsh
        );
        assert_eq!(AdminShell::for_program(Some("CMD.EXE")), AdminShell::Cmd);
        assert_eq!(
            AdminShell::for_program(Some(r"D:\evil\cmd.exe")),
            AdminShell::Cmd,
            "the path is never passed"
        );
        for other in [
            r"C:\Program Files\Git\bin\bash.exe",
            "wsl.exe",
            r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe",
        ] {
            assert_eq!(
                AdminShell::for_program(Some(other)),
                AdminShell::WindowsPowerShell,
                "{other}"
            );
        }
    }

    #[test]
    fn shells_resolve_only_in_system_locations() {
        let sys = Path::new(r"C:\Windows\System32");
        let pf = Path::new(r"C:\Program Files");
        let all = |_: &Path| true;
        assert_eq!(
            AdminShell::Cmd.resolve(sys, Some(pf), &[], all),
            Some(sys.join("cmd.exe"))
        );
        assert_eq!(
            AdminShell::WindowsPowerShell.resolve(sys, Some(pf), &[], all),
            Some(
                sys.join("WindowsPowerShell")
                    .join("v1.0")
                    .join("powershell.exe")
            )
        );
        let dirs = vec![
            "7-preview".to_string(),
            "6".into(),
            "7".into(),
            "..".into(),
            "77777".into(),
        ];
        assert_eq!(
            AdminShell::Pwsh.resolve(sys, Some(pf), &dirs, all),
            Some(pf.join("PowerShell").join("7").join("pwsh.exe")),
            "the highest plain major version; previews and odd names never"
        );
        let only_six =
            |p: &Path| p.to_string_lossy().contains("\\6\\") || p.to_string_lossy().contains("/6/");
        assert_eq!(
            AdminShell::Pwsh.resolve(sys, Some(pf), &dirs, only_six),
            Some(pf.join("PowerShell").join("6").join("pwsh.exe"))
        );
        assert_eq!(AdminShell::Pwsh.resolve(sys, None, &dirs, all), None);
        assert_eq!(
            AdminShell::Cmd.resolve(sys, Some(pf), &[], |_| false),
            None,
            "not installed"
        );
    }

    /// Windows CI: the system shells are found through the APIs, never the environment.
    #[cfg(windows)]
    #[test]
    fn the_system_shells_are_found() {
        let sys = system_dir().expect("System32");
        assert!(sys.join("cmd.exe").is_file());
        assert_eq!(
            locate(AdminShell::Cmd).expect("locate"),
            Some(sys.join("cmd.exe"))
        );
        assert!(
            locate(AdminShell::WindowsPowerShell)
                .expect("locate")
                .is_some()
        );
        assert!(program_files_dir().expect("Program Files").is_dir());
        // Issue #337: the Downloads known folder is an absolute path (it may not exist on a CI runner).
        assert!(downloads_dir().expect("Downloads").is_absolute());
    }

    #[cfg(not(windows))]
    #[test]
    fn nothing_is_located_off_windows() {
        assert!(system_dir().is_err());
        assert!(program_files_dir().is_err());
        assert!(downloads_dir().is_err());
        assert!(locate(AdminShell::Cmd).is_err());
    }
}
