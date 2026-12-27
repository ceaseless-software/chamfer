use chamfer::{compile_client_js, ClientJsConfig};
use std::path::PathBuf;

const FEATURE_STEMS: &[(&str, &str)] = &[
    ("CARGO_FEATURE_ACCORDION", "accordion"),
    ("CARGO_FEATURE_ALERT_DIALOG", "alert_dialog"),
    ("CARGO_FEATURE_CHECKBOX", "checkbox"),
    ("CARGO_FEATURE_COLLAPSIBLE", "collapsible"),
    ("CARGO_FEATURE_COMBOBOX", "combobox"),
    ("CARGO_FEATURE_COMMAND", "command"),
    ("CARGO_FEATURE_COPY_BUTTON", "copy_button"),
    ("CARGO_FEATURE_DATA_TABLE", "data_table"),
    ("CARGO_FEATURE_DIALOG", "dialog"),
    ("CARGO_FEATURE_DROPDOWN_MENU", "dropdown_menu"),
    ("CARGO_FEATURE_FILE_DROPZONE", "file_dropzone"),
    ("CARGO_FEATURE_FORM_VALIDATION", "form"),
    ("CARGO_FEATURE_POPOVER", "popover"),
    ("CARGO_FEATURE_RADIO_GROUP", "radio_group"),
    ("CARGO_FEATURE_SELECT", "select"),
    ("CARGO_FEATURE_SLIDER", "slider"),
    ("CARGO_FEATURE_SWITCH", "switch"),
    ("CARGO_FEATURE_TABS", "tabs"),
    ("CARGO_FEATURE_TOAST", "toast"),
    ("CARGO_FEATURE_TOOLTIP", "tooltip"),
];

fn main() {
    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());

    let include_stems = if std::env::var_os("CARGO_FEATURE_ALL").is_some() {
        None
    } else {
        let mut stems = Vec::new();
        for (env_key, stem) in FEATURE_STEMS {
            if std::env::var_os(env_key).is_some() {
                stems.push((*stem).to_string());
            }
        }
        if !stems.is_empty() {
            stems.insert(0, "a_core".to_string());
        }
        Some(stems)
    };

    let cfg = ClientJsConfig {
        src_dir: manifest_dir.join("src"),
        out_js_path: out_dir.join("chamfer-ui.bundle.js"),
        out_hash_path: out_dir.join("chamfer-ui.bundle.js.hash"),
        max_js_bytes: Some(84 * 1024),
        include_stems,
        exclude_dirs: Vec::new(),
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
