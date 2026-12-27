use std::{env, path::PathBuf};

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
    let lib = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../engine/lib");
    println!("cargo:rerun-if-changed={}", lib.display());
    println!("cargo:rustc-link-search=native={}", lib.display());
    println!("cargo:rustc-link-lib=dylib=riteui");
    // macOS strips DYLD_LIBRARY_PATH when the CLI starts through /usr/bin/env.
    println!("cargo:rustc-link-arg-examples=-Wl,-rpath,{}", lib.display());
}
