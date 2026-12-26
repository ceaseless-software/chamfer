pub mod primitives;
pub mod site;

#[deny(dead_code)]
pub(crate) mod styles {
    include!(concat!(env!("OUT_DIR"), "/styles.rs"));
}

pub mod tokens {
    include!(concat!(env!("OUT_DIR"), "/tokens.rs"));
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
        assert!(SITE_CSS.starts_with("@layer chamfer_site {"));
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
            "id=\"mission\"",
            "id=\"why\"",
            "id=\"spa-vs-ssr\"",
            "id=\"askama\"",
            "id=\"playground\"",
            "id=\"capabilities\"",
            "id=\"cookbook\"",
            "id=\"governance\"",
            "id=\"benchmarks\"",
            "id=\"compare\"",
            "id=\"deploy\"",
            "id=\"faq\"",
            "id=\"sources\"",
        ] {
            assert!(html.contains(id), "missing section {id}");
        }

        assert_eq!(tokens::SITE_ACCENT, "--site-accent");

        for phrase in [
            "SPA vs SSR vs content sites",
            "PARSE + HYDRATE",
            "FINAL HTML + 16 KB",
            "If you use Askama today",
            "LLVM release-compile wall",
            "opt-level = 1",
            "SSR or SEO",
            "role=\"img\"",
            "silos-vs-components-title",
            "silos-vs-components-mobile-title",
            "ssr-sequence-title",
            "ssr-sequence-mobile-title",
            "build-pipeline-title",
            "build-pipeline-mobile-title",
            "stack-quadrant-title",
            "stack-quadrant-mobile-title",
            "EXPLORER · TRADITIONAL RUST TEMPLATES",
            "EXPLORER · CHAMFER COMPONENT WORKSPACE",
            "zero package.json / node_modules",
            "Browser targets &amp; modern CSS",
            "KB budgets &amp; typed tokens.rs",
            "Built for AI coding agents",
            "<ch-copy",
            "Further Reading · Practitioner Evidence",
            "Askama Issue #826",
            "Locality of Behaviour",
            "id=\"faq-htmx\"",
            "id=\"faq-designers\"",
            "href=\"#src-4\"",
            "hypermedia-agnostic",
            "width &lt;= 720px",
            "@keyframes",
            "max_css_bytes",
            "out_tokens_rs_path",
            "hl-k",
        ] {
            assert!(html.contains(phrase), "missing thesis phrase {phrase}");
        }
        assert!(
            !html.contains("<span style="),
            "unexpected inline style on highlighted span"
        );

        for heading in [
            "Askama / Tera / Maud + Global CSS",
            "Tailwind CSS",
            "React / Vue / Next.js",
            "Leptos / Dioxus (Rust WASM)",
            "Companion hypermedia: HTMX + Idiomorph vs. Datastar (not a competitor)",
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
        assert!(html.contains("<ch-tabs"));
        assert!(html.contains("<ch-dialog"));
        assert!(html.contains("<ch-disclosure"));
        assert!(html.contains("<ch-theme-sandbox"));
        assert!(!html.contains("css-kit"), "leftover css-kit in HTML");
        assert!(!html.contains("css_kit"), "leftover css_kit in HTML");
        assert!(!html.contains("<ck-"), "leftover <ck- in HTML");
        assert!(!html.contains("</ck-"), "leftover </ck- in HTML");
        assert!(
            html.contains("dialog.module.css"),
            "missing dialog.module.css tab"
        );
        assert!(
            !html.contains("skin.module.css"),
            "leftover skin.module.css in HTML"
        );
        assert!(html.contains(">$ </span>"), "missing terminal prompt");
        assert!(html.contains("cargo build"), "missing cargo build command");
        assert!(html.contains("exit 1"), "missing exit 1 badge");
        for needle in [
            "id=\"faq-csp\"",
            "href=\"#src-6\"",
            "href=\"#src-7\"",
            "href=\"#src-8\"",
            "href=\"#src-9\"",
            "https://data-star.dev/reference/security#csp-mode",
            "https://github.com/starfederation/datastar/issues/1142",
            "https://htmx.org/docs/#security",
        ] {
            assert!(html.contains(needle), "missing CSP/source needle {needle}");
        }
    }
}
