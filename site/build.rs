use chamfer::{compile_client_js, compile_styles, ClientJsConfig, CompileConfig};
use std::path::PathBuf;

fn main() {
    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let src_dir = manifest_dir.join("src");

    let css_cfg = CompileConfig {
        src_dir: src_dir.clone(),
        token_css_files: vec![manifest_dir.join("static/tokens.css")],
        out_css_path: out_dir.join("site.bundle.css"),
        out_hash_path: out_dir.join("site.bundle.hash"),
        out_rs_path: out_dir.join("styles.rs"),
        out_tokens_rs_path: Some(out_dir.join("tokens.rs")),
        layer_name: Some("chamfer_site".into()),
        targets: chamfer::modern_targets(),
        max_css_bytes: Some(64 * 1024),
        require_paired_rs: true,
        emit_cargo_directives: true,
    };

    if let Err(errors) = compile_styles(&css_cfg) {
        for err in errors {
            eprintln!("chamfer error: {err}");
        }
        std::process::exit(1);
    }

    let js_cfg = ClientJsConfig {
        src_dir,
        out_js_path: out_dir.join("site.bundle.js"),
        out_hash_path: out_dir.join("site.bundle.js.hash"),
        max_js_bytes: Some(16 * 1024),
        require_paired_rs: true,
        emit_cargo_directives: true,
    };

    if let Err(errors) = compile_client_js(&js_cfg) {
        for err in errors {
            eprintln!("chamfer js error: {err}");
        }
        std::process::exit(1);
    }
}
