// Builds the CoreAudio host and the shared C++ engine that the Swift app uses, so both apps play
// through the same code: ../macos/Sources/CrankHost/host.cpp includes ../engine/*.hpp.
fn main() {
    let host = "../macos/Sources/CrankHost/host.cpp";
    println!("cargo:rerun-if-changed={host}");
    println!("cargo:rerun-if-changed=../macos/Sources/CrankHost/include/crank_host.h");
    println!("cargo:rerun-if-changed=../engine");
    println!("cargo:rerun-if-changed=../shared/catalog.xml");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos") {
        return;
    }
    cc::Build::new()
        .cpp(true)
        .file(host)
        .include("../macos/Sources/CrankHost/include")
        .flag("-std=c++17")
        .flag("-O3")
        .warnings(false)
        .compile("crankhost");
    for framework in ["CoreAudio", "AudioToolbox", "CoreFoundation", "AVFoundation"] {
        println!("cargo:rustc-link-lib=framework={framework}");
    }
}
