fn main() {
    println!("cargo:rustc-link-lib=static=fdisk");
    println!("cargo:rustc-link-lib=static=uuid");
    println!("cargo:rerun-if-changed=build.rs");
}
