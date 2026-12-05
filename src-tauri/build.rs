use std::process::Command;

fn main() {
    link_clang_runtime_on_macos();
    tauri_build::build()
}

fn link_clang_runtime_on_macos() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos") {
        return;
    }
    let runtime_dir = match Command::new("clang").arg("--print-runtime-dir").output() {
        Ok(output) => String::from_utf8_lossy(&output.stdout).trim().to_string(),
        Err(error) => {
            println!("cargo:warning=clang --print-runtime-dir failed: {error}");
            return;
        }
    };
    println!("cargo:rustc-link-search=native={runtime_dir}");
    println!("cargo:rustc-link-lib=static=clang_rt.osx");
}
