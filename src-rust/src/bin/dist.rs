use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn find_llvm_mingw_bin() -> Option<PathBuf> {
    let local_app = env::var_os("LOCALAPPDATA")?;
    let pkg_root = PathBuf::from(local_app)
        .join("Microsoft")
        .join("WinGet")
        .join("Packages");
    let entries = fs::read_dir(pkg_root).ok()?;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with("MartinStorsjo.LLVM-MinGW") {
            if let Ok(sub) = fs::read_dir(entry.path()) {
                for s in sub.flatten() {
                    let bin = s.path().join("bin");
                    if bin.join("x86_64-w64-mingw32-windres.exe").exists()
                        || bin.join("windres.exe").exists()
                    {
                        return Some(bin);
                    }
                }
            }
        }
    }
    None
}

fn build_path_env() -> std::ffi::OsString {
    let mut parts: Vec<PathBuf> = Vec::new();
    if let Some(profile) = env::var_os("USERPROFILE") {
        let cargo_bin = PathBuf::from(profile).join(".cargo").join("bin");
        if cargo_bin.exists() {
            parts.push(cargo_bin);
        }
    }
    if let Some(llvm_bin) = find_llvm_mingw_bin() {
        parts.push(llvm_bin);
    }
    if let Some(existing) = env::var_os("PATH") {
        parts.extend(env::split_paths(&existing));
    }
    env::join_paths(parts).unwrap_or_default()
}

fn main() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let path_env = build_path_env();

    println!("Running release unit tests...");
    let test_status = Command::new("cargo")
        .current_dir(&manifest_dir)
        .env("PATH", &path_env)
        .args(["test", "--release", "--bin", "rewind"])
        .status()
        .expect("Failed to execute cargo test");
    assert!(test_status.success(), "Unit tests failed");

    println!("Building standalone Rewind.exe (100% Rust release)...");
    let build_status = Command::new("cargo")
        .current_dir(&manifest_dir)
        .env("PATH", &path_env)
        .args(["build", "--release", "--bin", "rewind"])
        .status()
        .expect("Failed to execute cargo build");
    assert!(build_status.success(), "Release build failed");

    let target_dir = env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| manifest_dir.join("target"));
    let built_exe = target_dir.join("release").join("rewind.exe");
    let out_dir = manifest_dir
        .parent()
        .expect("workspace parent")
        .join("builds")
        .join("v0.4")
        .join("rust");
    fs::create_dir_all(&out_dir).expect("Failed to create builds output directory");
    let dst_exe = out_dir.join("Rewind.exe");
    fs::copy(&built_exe, &dst_exe).expect("Failed to copy Rewind.exe");

    let mb = fs::metadata(&dst_exe)
        .map(|m| m.len() as f64 / (1024.0 * 1024.0))
        .unwrap_or(0.0);
    println!("Done! Standalone Rust EXE: {} ({:.2} MB)", dst_exe.display(), mb);
}
