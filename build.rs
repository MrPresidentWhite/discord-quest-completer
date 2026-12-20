//! Compiles the dummy game runner for the target platform and exposes its path
//! as `DQC_RUNNER`, so the app can embed it with `include_bytes!`.
//!
//! - Linux: `runner/linux/main.c`, a headless C program (~6 KB) that sleeps
//!   until it receives SIGTERM/SIGINT/SIGHUP.
//! - Windows (MSVC): `runner/windows/main.cpp`, a CRT-free Win32 program with a
//!   small window and tray icon (Discord on Windows wants a window).

use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap();
    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());

    let runner = match target_os.as_str() {
        "linux" => build_linux(&manifest_dir, &out_dir),
        "windows" if target_env == "msvc" => build_windows(&manifest_dir, &out_dir),
        "windows" => panic!("the Windows runner needs the MSVC toolchain (x86_64-pc-windows-msvc)"),
        other => panic!("unsupported target OS: {other} (supported: linux, windows)"),
    };

    println!("cargo:rustc-env=DQC_RUNNER={}", runner.display());

    if target_os == "windows" {
        embed_windows_icon(&manifest_dir);
    }
}

/// Give the app executable the original project icon in Explorer and the taskbar.
#[cfg(windows)]
fn embed_windows_icon(manifest_dir: &Path) {
    let icon = manifest_dir.join("assets/icons/icon.ico");
    println!("cargo:rerun-if-changed={}", icon.display());
    winresource::WindowsResource::new()
        .set_icon(icon.to_str().expect("icon path is UTF-8"))
        .compile()
        .expect("embedding the Windows icon failed");
}

#[cfg(not(windows))]
fn embed_windows_icon(_manifest_dir: &Path) {
    // Cross-compiling to Windows from another OS: no resource compiler, skip the icon.
}

fn build_linux(manifest_dir: &Path, out_dir: &Path) -> PathBuf {
    let source = manifest_dir.join("runner/linux/main.c");
    println!("cargo:rerun-if-changed={}", source.display());

    let output = out_dir.join("runner-linux");
    let compiler = cc::Build::new().opt_level_str("s").get_compiler();
    let status = compiler
        .to_command()
        .arg(&source)
        .arg("-s")
        .arg("-o")
        .arg(&output)
        .status()
        .expect("failed to run the C compiler for the Linux runner");
    assert!(status.success(), "building the Linux runner failed");
    output
}

fn build_windows(manifest_dir: &Path, out_dir: &Path) -> PathBuf {
    let source = manifest_dir.join("runner/windows/main.cpp");
    println!("cargo:rerun-if-changed={}", source.display());

    let output = out_dir.join("runner-windows.exe");
    let compiler = cc::Build::new().cpp(true).get_compiler();
    let mut cmd: Command = compiler.to_command();
    cmd.current_dir(out_dir)
        .arg("/nologo")
        .arg("/GS-")
        .arg("/O1")
        .arg(&source)
        .arg(format!("/Fe{}", output.display()))
        .arg("/link")
        .args([
            "/NODEFAULTLIB",
            "/ENTRY:mainEntryPoint",
            "/SUBSYSTEM:WINDOWS",
            "/ALIGN:16",
            "/FILEALIGN:16",
            "kernel32.lib",
            "user32.lib",
            "shell32.lib",
            "gdi32.lib",
        ]);
    let status = cmd
        .status()
        .expect("failed to run cl.exe for the Windows runner");
    assert!(status.success(), "building the Windows runner failed");
    output
}
