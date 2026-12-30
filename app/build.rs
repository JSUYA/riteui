use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

const ENGINE: &str = if cfg!(target_os = "macos") {
    "libriteui.dylib"
} else {
    "libriteui.so.1"
};

/// Links the engine by its full path, so that programs in `target` start from any directory.
/// `./rite build` makes packages for other computers.
fn link(engine: &Path, out: &Path) {
    let functions = [
        "call",
        "clock",
        "object_release",
        "object_share",
        "set_notify",
    ];
    // Programs take over the name of the library that they are linked with.
    if cfg!(target_os = "macos") {
        // Only the linker reads this file. `rite dev` searches this directory for libraries.
        let target = if cfg!(target_arch = "aarch64") {
            "arm64-macos"
        } else {
            "x86_64-macos"
        };
        let name = engine.to_str().unwrap().replace('\'', "''");
        let symbols = functions.map(|f| format!("_riteui_{f}")).join(", ");
        fs::write(
            out.join("libriteui.tbd"),
            format!(
                "--- !tapi-tbd\ntbd-version: 4\ntargets: [ {target} ]\ninstall-name: '{name}'\n\
                 current-version: 0\ncompatibility-version: 0\n\
                 exports:\n  - targets: [ {target} ]\n    symbols: [ {symbols} ]\n...\n"
            ),
        )
        .unwrap();
    } else {
        let source = out.join("engine.c");
        fs::write(
            &source,
            functions
                .map(|f| format!("void riteui_{f}(void) {{}}\n"))
                .concat(),
        )
        .unwrap();
        let mut command = Command::new("cc");
        command
            .args(["-shared", "-nostdlib", "-Xlinker", "-soname", "-Xlinker"])
            .args([engine, &source])
            .arg("-o")
            .arg(out.join(ENGINE));
        let status = command
            .status()
            .unwrap_or_else(|e| panic!("{command:?}: {e}"));
        assert!(status.success(), "{command:?}: {status}");
    }
    println!("cargo:rustc-link-search=native={}", out.display());
}

fn main() {
    let target = env::var("TARGET").unwrap();
    println!("cargo:rerun-if-env-changed=RITEUI_SHARED_SDK");
    if let Some(export) = env::var_os("RITEUI_SHARED_SDK") {
        // The CLI has checked the target, compiler and hashes of this export.
        let root = PathBuf::from(export);
        println!(
            "cargo:rerun-if-changed={}",
            root.join("shared.json").display()
        );
        println!(
            "cargo:rustc-link-search=all={}",
            root.join("rust").display()
        );
        println!(
            "cargo:rustc-link-search=dependency={}",
            root.join("rust/deps").display()
        );
        println!(
            "cargo:rustc-link-search=native={}",
            root.join("lib").display()
        );
        return;
    }
    let host = env::var("HOST").unwrap();
    assert_eq!(
        host, target,
        "RiteUI needs a native build. Remove --target or CARGO_BUILD_TARGET, or build on {target}."
    );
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
        for catalog in ["app/agent-catalog.json", "app/r2/agent-catalog.json"] {
            println!("cargo:rerun-if-changed={}", sdk.join(catalog).display());
        }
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
    if compiler.stdout != version.as_bytes()
        || !version.lines().any(|s| s == format!("host: {target}"))
    {
        panic!(
            "RiteUI requires this compiler and host:\n{version}Found:\n{}{}\nCheck rust-toolchain.toml, RUSTUP_TOOLCHAIN and RUSTC.",
            String::from_utf8_lossy(&compiler.stdout),
            String::from_utf8_lossy(&compiler.stderr)
        );
    }
    let dev = root.join("dev");
    // Earlier bundles ship one library for both modes.
    let library = if cfg!(feature = "reload") && dev.join("libriteui.rlib").is_file() {
        &dev
    } else {
        &root
    };
    println!("cargo:rustc-link-search=all={}", library.display());
    // Earlier bundles have the engine in the Rust library.
    if let Ok(engine) = fs::canonicalize(root.join("../bin").join(ENGINE)) {
        link(&engine, &PathBuf::from(env::var_os("OUT_DIR").unwrap()));
    }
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
