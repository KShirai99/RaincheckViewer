fn main() {
    for file in ["native/vhacd/bridge.cpp", "native/vhacd/VHACD.h"] {
        println!("cargo:rerun-if-changed={file}");
    }
    let mut build = cc::Build::new();
    // Match Rust's release profile. MSVC の assert はソースの絶対パスを埋め込む。
    if std::env::var("PROFILE").as_deref() == Ok("release") {
        build.define("NDEBUG", None);
    }
    build
        .cpp(true)
        .std("c++17")
        .flag_if_supported("/EHsc")
        .warnings(false)
        .file("native/vhacd/bridge.cpp")
        .compile("raincheck_vhacd");
}
