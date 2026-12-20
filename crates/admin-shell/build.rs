//! Windows only:
//! - the version resource that names this program in the consent prompt ("MyXterm administrator shell") and in
//!   Explorer › Properties › Details, plus the app icon (review M2: the prompt says what it elevates);
//! - `/DEPENDENTLOADFLAG:0x800` (`LOAD_LIBRARY_SEARCH_SYSTEM32`): the program's own imports are resolved from
//!   System32, not from its folder (review M2: safe DLL search for an elevated program).
//!
//! The application manifest (asInvoker, per-monitor DPI, common controls 6) comes from GPUI's build, as for
//! myxterm.exe. The program is elevated by the `runas` verb of the launcher, and refuses to run unelevated.

fn main() {
    println!("cargo:rerun-if-env-changed=MYXTERM_VERSION");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../../packaging/windows/myxterm.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo:rustc-link-arg-bins=/DEPENDENTLOADFLAG:0x800");
    }
    let version = std::env::var("MYXTERM_VERSION")
        .ok()
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| std::env::var("CARGO_PKG_VERSION").expect("cargo sets it"));
    let [major, minor, patch] = numeric_version(&version);
    let manifest =
        std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("cargo sets it"));
    // Not canonicalized: on Windows that gives a `\\?\` path, which rc.exe does not take.
    let icon = manifest
        .join("..")
        .join("..")
        .join("packaging")
        .join("windows")
        .join("myxterm.ico");
    let rc_str = |s: &str| s.replace('\\', "\\\\").replace('"', "\"\"");
    let rc = format!(
        r#"#pragma code_page(65001)
1 ICON "{icon}"
1 VERSIONINFO
FILEVERSION {major},{minor},{patch},0
PRODUCTVERSION {major},{minor},{patch},0
FILEOS 0x40004
FILETYPE 0x1
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904B0"
    BEGIN
      VALUE "CompanyName", "Pavel Stegnii"
      VALUE "FileDescription", "MyXterm administrator shell"
      VALUE "FileVersion", "{version}"
      VALUE "InternalName", "myxterm-admin-shell"
      VALUE "LegalCopyright", "(c) 2026 Pavel Stegnii and MyXterm contributors. Apache-2.0."
      VALUE "OriginalFilename", "myxterm-admin-shell.exe"
      VALUE "ProductName", "MyXterm"
      VALUE "ProductVersion", "{version}"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x409, 1200
  END
END
"#,
        icon = rc_str(&icon.display().to_string()),
        version = rc_str(&version),
    );
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").expect("cargo sets it"))
        .join("myxterm-admin-shell.rc");
    std::fs::write(&out, rc).expect("write myxterm-admin-shell.rc");
    embed_resource::compile(&out, embed_resource::NONE)
        .manifest_optional()
        .expect("compile the Windows resource (rc.exe from the Windows SDK)");
}

/// `0.4.0`, `0.4.0-rc.1`, `0.0.0-dev+abc1234` → `[0, 4, 0]` (a part that isn't a 16-bit number becomes 0).
fn numeric_version(v: &str) -> [u16; 3] {
    let core = v.split(['-', '+']).next().unwrap_or("");
    let mut parts = core.split('.').map(|p| p.parse::<u16>().unwrap_or(0));
    [
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    ]
}
