use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=app.rc");
    println!("cargo:rerun-if-changed=../../tray/app.ico");

    let out_dir = std::env::var("OUT_DIR").expect("OUT_DIR");
    let res_obj = format!("{out_dir}/app_res.o");

    if Command::new("windres")
        .args(["app.rc", "-O", "coff", "-o", &res_obj])
        .status()
        .is_ok_and(|s| s.success())
    {
        println!("cargo:rustc-link-arg={res_obj}");
    }
}
