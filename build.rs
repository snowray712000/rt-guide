//! 輸出 RT_GUIDE_TARGET：線上更新要知道該下載哪個平台的 Release 檔（src/update.rs）。
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!(
        "cargo:rustc-env=RT_GUIDE_TARGET={}",
        std::env::var("TARGET").unwrap_or_default()
    );
}
