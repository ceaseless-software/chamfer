pub mod primitives;
pub mod site;

#[deny(dead_code)]
pub(crate) mod styles {
    include!(concat!(env!("OUT_DIR"), "/styles.rs"));
}

pub const TOKENS_CSS: &str = include_str!("../static/tokens.css");
pub const SITE_CSS: &str = include_str!(concat!(env!("OUT_DIR"), "/site.bundle.css"));
pub const SITE_CSS_HASH: &str = include_str!(concat!(env!("OUT_DIR"), "/site.bundle.hash"));
pub const SITE_JS: &str = include_str!(concat!(env!("OUT_DIR"), "/site.bundle.js"));
pub const SITE_JS_HASH: &str = include_str!(concat!(env!("OUT_DIR"), "/site.bundle.js.hash"));

pub fn render_index(asset_prefix: &str) -> String {
    site::page::render_site(asset_prefix)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundle_is_layered_and_csp_clean() {
        assert!(SITE_CSS.starts_with("@layer kit_site {"));
        assert!(!SITE_CSS.contains("!important"));
        assert_eq!(SITE_CSS_HASH.len(), 12);
        assert!(SITE_JS.starts_with("\"use strict\";\n"));
        assert!(!SITE_JS.contains("eval("));
        assert!(!SITE_JS.contains("attachShadow("));
        assert_eq!(SITE_JS_HASH.len(), 12);
    }

    #[test]
    fn index_renders_all_skins_and_headless_elements() {
        let html = render_index("/assets");
        assert!(html.contains("data-set-skin=\"unstyled\""));
        assert!(html.contains("data-set-skin=\"nordic-mist-dark\""));
        assert!(html.contains("data-set-skin=\"nordic-mist-light\""));
        assert!(html.contains("data-set-skin=\"paper\""));
        assert!(html.contains("<ck-tabs"));
        assert!(html.contains("<ck-dialog"));
        assert!(html.contains("<ck-disclosure"));
        assert!(html.contains("<ck-theme-sandbox"));
        assert!(html.contains(&format!("/assets/kit.{SITE_CSS_HASH}.css")));
        assert!(html.contains(&format!("/assets/kit.{SITE_JS_HASH}.js")));
    }
}
