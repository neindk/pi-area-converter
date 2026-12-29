use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");

    // Embed the application icon and version information into the Windows
    // executable. On non-Windows targets this is skipped.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    // tauri-winres requires a resource compiler (rc.exe on Windows, or
    // llvm-rc/windres when cross-compiling). Skip the resource instead of
    // failing the whole build when none is available.
    let host = std::env::var("HOST").unwrap_or_default();
    if !host.contains("windows") && !resource_compiler_available() {
        println!(
            "cargo:warning=skipping Windows icon and metadata: no resource compiler found \
             (install llvm-rc or mingw-w64 windres to embed them when cross-compiling)"
        );
        return;
    }

    let mut res = tauri_winres::WindowsResource::new();
    res.set_icon("assets/icon.ico");
    res.set("ProductName", "PI Area Converter");
    res.set("FileDescription", "PI Area Converter");
    res.set("OriginalFilename", "PI Area Converter.exe");
    if let Err(error) = res.compile() {
        println!("cargo:warning=failed to compile Windows resources: {error}");
    }
}

fn resource_compiler_available() -> bool {
    if let Some(rc) = std::env::var_os("RC") {
        let rc = Path::new(&rc);
        if !rc.as_os_str().is_empty() && rc.is_file() {
            return true;
        }
    }

    let candidates = [
        "llvm-rc",
        "llvm-rc.exe",
        "windres",
        "windres.exe",
        "x86_64-w64-mingw32-windres",
        "x86_64-w64-mingw32-windres.exe",
        "rc",
        "rc.exe",
    ];
    let Some(path_var) = std::env::var_os("PATH") else {
        return false;
    };
    std::env::split_paths(&path_var)
        .any(|dir| candidates.iter().any(|name| dir.join(name).is_file()))
}
