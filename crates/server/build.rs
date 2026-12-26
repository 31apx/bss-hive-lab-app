// Windows program icon: packaging/build_windows.sh compiles it and passes the file here.
fn main() {
    println!("cargo:rerun-if-env-changed=HIVE_LAB_RES");
    if let Ok(r) = std::env::var("HIVE_LAB_RES") { if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") { println!("cargo:rustc-link-arg-bins={r}\ncargo:rerun-if-changed={r}"); } }
}
