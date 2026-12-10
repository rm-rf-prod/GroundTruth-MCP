//! Reads the server version from package.json, the one place the npm release bumps it.

#[path = "src/version_text.rs"]
mod version_text;

fn main() {
    let dir = std::env::var_os("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR");
    let path = std::path::Path::new(&dir).join("../../package.json");
    println!("cargo:rerun-if-changed={}", path.display());
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("gt-core build: cannot read {}: {e}", path.display()));
    let version = version_text::version_of(&text)
        .unwrap_or_else(|e| panic!("gt-core build: {}: {e}", path.display()));
    println!("cargo:rustc-env=GT_SERVER_VERSION={version}");
}
