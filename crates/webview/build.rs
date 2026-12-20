//! Gives this crate's engine test the App Transport Security keys the app bundle carries (`ats-keys.plist.part`, also
//! read by `xtask bundle`), embedded in the test binary as its Info.plist: a load the shipped app allows is the load
//! the test checks.

fn main() {
    println!("cargo:rerun-if-changed=ats-keys.plist.part");
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos") {
        return;
    }
    let keys = std::fs::read_to_string("ats-keys.plist.part").expect("ats-keys.plist.part");
    let plist = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleIdentifier</key><string>org.myxterm.webview-engine-test</string>
{keys}</dict>
</plist>
"#
    );
    let out =
        std::path::PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR")).join("Info.plist");
    std::fs::write(&out, plist).expect("write Info.plist");
    println!(
        "cargo:rustc-link-arg-tests=-Wl,-sectcreate,__TEXT,__info_plist,{}",
        out.display()
    );
}
