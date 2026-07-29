use std::{env, fs::File, io::Write, path::PathBuf};

fn main() {
    let out_dir =
        PathBuf::from(env::var_os("OUT_DIR").expect("La variable OUT_DIR devrait exister"));

    File::create(out_dir.join("memory.x"))
        .expect("Impossible de créer memory.x dans OUT_DIR")
        .write_all(include_bytes!("memory.x"))
        .expect("Impossible de copier memory.x");

    println!("cargo:rustc-link-search={}", out_dir.display());
    println!("cargo:rerun-if-changed=memory.x");

    println!("cargo:rustc-link-arg-bins=--nmagic");
    println!("cargo:rustc-link-arg-bins=-Tlink.x");
    println!("cargo:rustc-link-arg-bins=-Tdefmt.x");
}
