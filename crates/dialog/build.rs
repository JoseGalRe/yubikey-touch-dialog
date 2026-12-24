use std::{env, path::PathBuf, process::Command};

fn main() {
    println!("cargo::rerun-if-changed=assets/resources.gresource.xml");
    println!("cargo::rerun-if-changed=assets/yubikey-touch-symbolic.svg");

    let output = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("resources.gresource");

    let status = Command::new("glib-compile-resources")
        .current_dir("assets")
        .args(["resources.gresource.xml", "--target"])
        .arg(output)
        .status()
        .expect("Failed to run glib-compile-resources");

    assert!(status.success(), "Failed to compile resources: {status}");
}
