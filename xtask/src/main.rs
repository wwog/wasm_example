use std::process::Command;

fn main() {
    println!("🔧 Building wasm_crate for wasm32-unknown-unknown...");
    let status = Command::new("cargo")
        .args([
            "build",
            "--release",
            "--target",
            "wasm32-unknown-unknown",
            "-p",
            "wasm_crate",
        ])
        .status()
        .expect("Failed to build wasm target");
    assert!(status.success());

    let wasm_path = "target/wasm32-unknown-unknown/release/wasm_crate.wasm";
    let web_out_dir = "pkg/web";

    wasm_bindgen(wasm_path, web_out_dir, "web").unwrap();

    let nodejs_out_dir = "pkg/nodejs";
    wasm_bindgen(wasm_path, nodejs_out_dir, "nodejs").unwrap();
}

fn wasm_bindgen(
    wasm_path: &str,
    out_dir: &str,
    target: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    println!("✨ Running wasm-bindgen for {target}...");
    let status = Command::new("wasm-bindgen")
        .args([wasm_path, "--out-dir", out_dir, "--target", target])
        .status()
        .expect("Failed to run wasm-bindgen");
    assert!(status.success());
    println!("✅ Build {target} complete. Output at: {out_dir}/");
    Ok(())
}
