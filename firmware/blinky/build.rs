// Build script: runs on your PC before the firmware is compiled.
// Its only job is to make memory.x visible to the linker.
use std::{env, fs, path::PathBuf};

fn main() {
    // Cargo gives every build a private output folder.
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    // Copy memory.x into that folder.
    fs::copy("memory.x", out.join("memory.x")).unwrap();
    // Tell the linker to search that folder.
    println!("cargo:rustc-link-search={}", out.display());
    // Rebuild if memory.x changes.
    println!("cargo:rerun-if-changed=memory.x");
}