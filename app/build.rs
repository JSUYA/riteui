use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    // Standalone archives already include their selected subset of the engine.
    let sdk = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let installer = sdk.join("tools/engine.py");
    if installer.is_file() {
        println!(
            "cargo:rerun-if-changed={}",
            sdk.join("engine.lock.json").display()
        );
        println!("cargo:rerun-if-changed={}", installer.display());
        println!(
            "cargo:rerun-if-changed={}",
            sdk.join("tools/assemble.py").display()
        );
        println!(
            "cargo:rerun-if-changed={}",
            sdk.join("app/agent-catalog.json").display()
        );
        println!(
            "cargo:rerun-if-changed={}",
            sdk.join("engine/manifest.json").display()
        );
        let status = std::process::Command::new("python3")
            .arg(installer)
            .status()
            .expect("RiteUI setup requires Python 3.11 or newer");
        assert!(status.success(), "Run ./rite setup to check the engine");
    }
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../engine/rust");
    println!("cargo:rerun-if-changed={}", root.display());
    let version = fs::read_to_string(root.join("rustc.txt"))
        .expect("Install the matching Rust engine bundle under engine/ before building the SDK");
    let compiler = Command::new(env::var_os("RUSTC").unwrap())
        .arg("-vV")
        .output()
        .unwrap();
    let target = env::var("TARGET").unwrap();
    if compiler.stdout != version.as_bytes()
        || !version.lines().any(|s| s == format!("host: {target}"))
    {
        panic!("This engine requires the following compiler and host target:\n{version}");
    }
    println!("cargo:rustc-link-search=all={}", root.display());
    if cfg!(target_os = "macos") {
        println!("cargo:rerun-if-env-changed=HOMEBREW_PREFIX");
        let default = if cfg!(target_arch = "aarch64") {
            "/opt/homebrew"
        } else {
            "/usr/local"
        };
        let lib = PathBuf::from(env::var_os("HOMEBREW_PREFIX").unwrap_or_else(|| default.into()))
            .join("lib");
        if lib.is_absolute() && lib.join("libSDL2.dylib").is_file() {
            println!("cargo:rustc-link-search=native={}", lib.display());
        }
    }
    println!(
        "cargo:rustc-link-search=dependency={}",
        root.join("deps").display()
    );
}
