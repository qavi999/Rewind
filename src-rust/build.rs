use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn find_llvm_mingw_bin() -> Option<PathBuf> {
    let local_app = env::var_os("LOCALAPPDATA")?;
    let pkg_root = PathBuf::from(local_app)
        .join("Microsoft")
        .join("WinGet")
        .join("Packages");
    let entries = fs::read_dir(pkg_root).ok()?;
    for entry in entries.flatten() {
        if entry
            .file_name()
            .to_string_lossy()
            .starts_with("MartinStorsjo.LLVM-MinGW")
        {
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

fn find_windres() -> String {
    let candidates = [
        "x86_64-w64-mingw32-windres",
        "windres",
        "llvm-windres",
        "x86_64-w64-mingw32-windres.exe",
        "windres.exe",
        "llvm-windres.exe",
    ];
    for c in candidates {
        if let Ok(out) = Command::new(c).arg("--version").output() {
            if out.status.success() {
                return c.to_string();
            }
        }
    }
    if let Some(bin) = find_llvm_mingw_bin() {
        for exe in ["x86_64-w64-mingw32-windres.exe", "windres.exe", "llvm-windres.exe"] {
            let full = bin.join(exe);
            if full.exists() {
                return full.to_string_lossy().to_string();
            }
        }
    }
    "x86_64-w64-mingw32-windres".to_string()
}

fn main() {
    println!("cargo:rerun-if-changed=assets/app.ico");
    println!("cargo:rerun-if-changed=assets/logo.png");
    println!("cargo:rerun-if-changed=assets/clip.wav");
    println!("cargo:rerun-if-changed=../tools/ffmpeg.gz");

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let ico_path = manifest_dir.join("assets").join("app.ico");
    let ico_rc = ico_path.to_string_lossy().replace('\\', "/");

    let rc_content = format!(
        r#"1 ICON "{ico_rc}"

1 VERSIONINFO
FILEVERSION 0,4,0,0
PRODUCTVERSION 0,4,0,0
FILEFLAGSMASK 0x3fL
FILEFLAGS 0x0L
FILEOS 0x40004L
FILETYPE 0x1L
FILESUBTYPE 0x0L
BEGIN
    BLOCK "StringFileInfo"
    BEGIN
        BLOCK "040904b0"
        BEGIN
            VALUE "CompanyName", "Rewind"
            VALUE "FileDescription", "Rewind - Replay Buffer & Clipping"
            VALUE "FileVersion", "0.4.0.0"
            VALUE "InternalName", "Rewind"
            VALUE "OriginalFilename", "Rewind.exe"
            VALUE "ProductName", "Rewind"
            VALUE "ProductVersion", "0.4.0.0"
        END
    END
    BLOCK "VarFileInfo"
    BEGIN
        VALUE "Translation", 0x0409, 1200
    END
END
"#
    );

    let rc_path = out_dir.join("resource.rc");
    let obj_path = out_dir.join("resource.o");
    fs::write(&rc_path, rc_content).expect("Failed to write resource.rc");

    let windres = find_windres();
    let status = Command::new(&windres)
        .arg(&rc_path)
        .arg("-O")
        .arg("coff")
        .arg("-o")
        .arg(&obj_path)
        .status()
        .unwrap_or_else(|e| panic!("Failed to launch {windres}: {e}"));

    assert!(
        status.success() && Path::new(&obj_path).exists(),
        "windres failed to compile Windows icon resource"
    );

    // Link resource COFF object directly into the main binary so lld keeps .rsrc
    println!("cargo:rustc-link-arg-bin=rewind={}", obj_path.display());
}
