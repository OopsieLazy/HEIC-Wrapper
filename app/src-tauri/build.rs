fn main() {
    // Re-embed the Windows icon whenever it changes. Without this, Cargo keeps
    // the previously compiled resource and a rebuilt exe can still show the old
    // icon.
    println!("cargo:rerun-if-changed=icons/icon.ico");
    tauri_build::build()
}
