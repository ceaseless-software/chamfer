use chamfer::{compile_styles, CompileConfig};
use std::path::PathBuf;

fn main() {
    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());

    let cfg = CompileConfig {
        src_dir: manifest_dir.join("src"),
        token_css_files: vec![manifest_dir.join("static/tokens.css")],
        out_css_path: out_dir.join("app.bundle.css"),
        out_hash_path: out_dir.join("app.bundle.hash"),
        out_rs_path: out_dir.join("styles.rs"),
        out_tokens_rs_path: None,
        layer_name: Some("crud_starter".into()),
        targets: chamfer::modern_targets(),
        max_css_bytes: Some(24 * 1024),
        exclude_dirs: Vec::new(),
        require_paired_rs: false,
        emit_cargo_directives: true,
    };

    if let Err(errors) = compile_styles(&cfg) {
        for err in errors {
            eprintln!("chamfer error: {err}");
        }
        std::process::exit(1);
    }
}
