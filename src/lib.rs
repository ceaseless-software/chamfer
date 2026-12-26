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
    fn index_is_standalone_and_renders_all_sections_and_comparisons() {
        let html = render_index("/assets");
        let lower = html.to_ascii_lowercase();
        assert!(!lower.contains("forumshelf"));
        assert!(!lower.contains("daylatch"));

        for id in [
            "id=\"why\"",
            "id=\"apps-vs-sites\"",
            "id=\"askama\"",
            "id=\"playground\"",
            "id=\"capabilities\"",
            "id=\"governance\"",
            "id=\"benchmarks\"",
            "id=\"compare\"",
            "id=\"deploy\"",
        ] {
            assert!(html.contains(id), "missing section {id}");
        }

        for phrase in [
            "Apps vs content sites",
            "PARSE + HYDRATE",
            "FINAL HTML + 16 KB",
            "If you use Askama today",
            "LLVM release-compile wall",
            "opt-level = 1",
            "SSR or SEO",
            "role=\"img\"",
            "silos-vs-components-title",
            "ssr-sequence-title",
            "build-pipeline-title",
            "stack-quadrant-title",
            "EXPLORER · TRADITIONAL RUST TEMPLATES",
            "EXPLORER · CSS-KIT COMPONENT WORKSPACE",
            "zero package.json / node_modules",
            "Zero-recompile CSS edits",
            "Orphan &amp; duplicate-stem guards",
            "Built for AI coding agents",
            "<ck-copy",
        ] {
            assert!(html.contains(phrase), "missing thesis phrase {phrase}");
        }

        for heading in [
            "Askama / Tera / Maud + Global CSS",
            "Tailwind CSS",
            "React / Vue / Next.js",
            "Leptos / Dioxus (Rust WASM)",
            "Datastar",
        ] {
            assert!(html.contains(heading), "missing comparison {heading}");
        }

        for skin in [
            "data-set-skin=\"unstyled\"",
            "data-set-skin=\"nordic-mist-dark\"",
            "data-set-skin=\"editorial-serif\"",
            "data-set-skin=\"terminal-mono\"",
            "data-set-skin=\"brutalist-zine\"",
        ] {
            assert!(html.contains(skin), "missing skin button {skin}");
        }
        assert!(html.contains("<ck-tabs"));
        assert!(html.contains("<ck-dialog"));
        assert!(html.contains("<ck-disclosure"));
        assert!(html.contains("<ck-theme-sandbox"));
    }
}
