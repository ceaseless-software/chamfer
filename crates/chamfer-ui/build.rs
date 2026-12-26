use chamfer::{compile_client_js, ClientJsConfig};
use std::path::PathBuf;

fn main() {
    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());

    let cfg = ClientJsConfig {
        src_dir: manifest_dir.join("src"),
        out_js_path: out_dir.join("chamfer-ui.bundle.js"),
        out_hash_path: out_dir.join("chamfer-ui.bundle.js.hash"),
        max_js_bytes: Some(64 * 1024),
        require_paired_rs: true,
        emit_cargo_directives: true,
    };

    if let Err(errors) = compile_client_js(&cfg) {
        for err in errors {
            eprintln!("chamfer-ui js error: {err}");
        }
        std::process::exit(1);
    }
}
