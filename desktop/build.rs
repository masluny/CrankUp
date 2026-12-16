// Builds the audio host and the shared C++ engine, so every CrankUp plays through the same code:
// on macOS the CoreAudio host the Swift app uses (../macos/Sources/CrankHost/host.cpp), on
// Windows the ASIO host (../windows/src/rune_host.cpp). Both include ../engine/*.hpp.
fn main() {
    for path in [
        "../macos/Sources/CrankHost/host.cpp",
        "../macos/Sources/CrankHost/include/crank_host.h",
        "../windows/src/rune_host.cpp",
        "../windows/src/asio_abi.hpp",
        "../windows/src/windows_output.hpp",
        "../engine",
        "../shared/catalog.xml",
    ] {
        println!("cargo:rerun-if-changed={path}");
    }
    match std::env::var("CARGO_CFG_TARGET_OS").as_deref() {
        Ok("macos") => {
            cc::Build::new()
                .cpp(true)
                .file("../macos/Sources/CrankHost/host.cpp")
                .include("../macos/Sources/CrankHost/include")
                .flag("-std=c++17")
                .flag("-O3")
                .warnings(false)
                .compile("crankhost");
            for framework in ["CoreAudio", "AudioToolbox", "CoreFoundation", "AVFoundation"] {
                println!("cargo:rustc-link-lib=framework={framework}");
            }
        }
        Ok("windows") => {
            // The host needs MSVC and the Windows SDK. A check from another system (cargo check
            // --target x86_64-pc-windows-msvc) type-checks the Rust without it, and can't link.
            if !cfg!(windows) {
                println!("cargo:warning=the Windows audio host builds on Windows only; this build can be checked, not linked");
                return;
            }
            cc::Build::new()
                .cpp(true)
                .file("../windows/src/rune_host.cpp")
                .include("../macos/Sources/CrankHost/include")
                .flag("/std:c++17")
                .flag("/EHsc")
                .flag("/utf-8")
                .flag("/O2")
                .define("UNICODE", None)
                .define("_UNICODE", None)
                .warnings(false)
                .compile("crankhost");
            for lib in ["ole32", "user32", "advapi32", "avrt", "uuid"] {
                println!("cargo:rustc-link-lib={lib}");
            }
            icon();
        }
        _ => {}
    }
}

/// CrankUp.exe's icon in File Explorer, from the WPF app's CrankUp.ico, through the Windows SDK's
/// resource compiler. Without the SDK the program just has no icon of its own.
fn icon() {
    let Some(rc) = rc_exe() else {
        println!("cargo:warning=rc.exe not found: CrankUp.exe gets no icon");
        return;
    };
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR"));
    let ico = std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").expect("manifest")).join("../windows/src/CrankUp.ico");
    println!("cargo:rerun-if-changed={}", ico.display());
    let script = out.join("crankup.rc");
    let res = out.join("crankup.res");
    std::fs::write(&script, format!("1 ICON \"{}\"\n", ico.display().to_string().replace('\\', "/"))).expect("rc script");
    let built = std::process::Command::new(rc).arg("/nologo").arg("/fo").arg(&res).arg(&script).status().is_ok_and(|s| s.success());
    if built {
        println!("cargo:rustc-link-arg-bins={}", res.display());
    } else {
        println!("cargo:warning=rc.exe failed: CrankUp.exe gets no icon");
    }
}

fn rc_exe() -> Option<std::path::PathBuf> {
    if let Some(rc) = std::env::var_os("RC") { return Some(rc.into()); }
    let kits = std::path::PathBuf::from(std::env::var_os("ProgramFiles(x86)")?).join("Windows Kits").join("10").join("bin");
    let mut found: Vec<std::path::PathBuf> = std::fs::read_dir(kits).ok()?
        .filter_map(|e| e.ok().map(|e| e.path().join("x64").join("rc.exe")))
        .filter(|p| p.is_file())
        .collect();
    found.sort();
    found.pop()
}
