fn main() {
    // Keep the PE resources and login channel in sync. タグのないソースでも同じ版を使う。
    let version = env!("CARGO_PKG_VERSION");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rustc-env=RAINCHECK_UPDATE_TEST_BUILD=0");
    println!("cargo:rustc-env=RAINCHECK_COMPILED_VERSION={version}");
    println!("cargo:rustc-env=RAINCHECK_LOGIN_VERSION={version}.0");
    println!("cargo:rustc-env=RAINCHECK_BUILD_COMMIT=unknown");
    println!("cargo:display={version}");
    println!("cargo:numeric={version}.0");
}
