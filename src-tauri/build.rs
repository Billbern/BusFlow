fn main() {
    println!("cargo:rerun-if-changed=tauri.conf.json");
    println!("cargo:rerun-if-changed=resources.rc");
    println!("cargo:rerun-if-changed=ledgr.manifest");

    #[cfg(target_os = "windows")]
    {
        // Only embed Windows resources (manifest with Common Controls v6.0)
        // for release builds. Debug/test builds don't need the application
        // manifest and embedding it can cause side-by-side configuration
        // errors in the test harness.
        let profile = std::env::var("PROFILE").unwrap_or_default();
        if profile != "release" {
            return;
        }

        // Compile Windows resources (.rc -> .res) and link them into the binary.
        // This embeds the application manifest with Common Controls v6.0,
        // which is required for TaskDialogIndirect (comctl32 v6).
        let out_dir = std::env::var("OUT_DIR").unwrap();
        let res_path = format!("{}/ledgr.res", out_dir);

        // Find the resource compiler (rc.exe).
        // MSVC toolchain uses rc.exe from the Windows SDK.
        let rc_exe = find_rc_exe();

        let status = std::process::Command::new(&rc_exe)
            .arg(format!("/fo{}", res_path))
            .arg("resources.rc")
            .status()
            .expect("failed to execute rc.exe");

        if !status.success() {
            panic!("rc.exe failed to compile resources.rc");
        }

        // Pass the compiled .res file directly to the linker.
        // The Windows linker accepts .res (COFF object) files as direct
        // linker input to embed resources into the binary.
        println!("cargo:rustc-link-arg={}", res_path);
    }
}

/// Find rc.exe from the Windows SDK.
/// First checks PATH, then common Windows SDK installation paths.
fn find_rc_exe() -> String {
    // First, check if rc.exe is already in PATH
    if std::process::Command::new("rc.exe")
        .arg("/?")
        .output()
        .ok()
        .map(|o| o.status.success())
        .unwrap_or(false)
    {
        return "rc.exe".to_string();
    }

    // Common Windows SDK locations for rc.exe (x64)
    let sdk_paths = [
        "C:\\Program Files (x86)\\Windows Kits\\10\\bin\\10.0.26100.0\\x64\\rc.exe",
        "C:\\Program Files (x86)\\Windows Kits\\10\\bin\\10.0.22621.0\\x64\\rc.exe",
        "C:\\Program Files (x86)\\Windows Kits\\10\\bin\\x64\\rc.exe",
        "C:\\Program Files\\Windows Kits\\10\\bin\\10.0.26100.0\\x64\\rc.exe",
        "C:\\Program Files\\Windows Kits\\10\\bin\\10.0.22621.0\\x64\\rc.exe",
        "C:\\Program Files\\Windows Kits\\10\\bin\\x64\\rc.exe",
    ];

    for path in &sdk_paths {
        if std::path::Path::new(path).exists() {
            return path.to_string();
        }
    }

    // Fall back to just "rc.exe" and hope it's found
    "rc.exe".to_string()
}
