#[path = "../kit/mod.rs"]
pub mod kit;
pub mod primitives;
pub mod site;

#[deny(dead_code)]
pub(crate) mod styles {
    include!(concat!(env!("OUT_DIR"), "/styles.rs"));
}

#[deny(dead_code)]
pub(crate) mod kit_styles {
    include!(concat!(env!("OUT_DIR"), "/kit_styles.rs"));
}

pub mod tokens {
    include!(concat!(env!("OUT_DIR"), "/tokens.rs"));
}

pub const TOKENS_CSS: &str = include_str!("../static/tokens.css");
pub const THEME_INIT_JS: &str = include_str!("../static/theme-init.js");
pub const OG_IMAGE_PNG: &[u8] = include_bytes!("../static/og-image.png");
pub const SITE_CSS: &str = include_str!(concat!(env!("OUT_DIR"), "/site.bundle.css"));
pub const SITE_CSS_HASH: &str = include_str!(concat!(env!("OUT_DIR"), "/site.bundle.hash"));
pub const KIT_CSS: &str = include_str!(concat!(env!("OUT_DIR"), "/kit.bundle.css"));
pub const KIT_CSS_HASH: &str = include_str!(concat!(env!("OUT_DIR"), "/kit.bundle.hash"));
pub const SITE_JS: &str = include_str!(concat!(env!("OUT_DIR"), "/site.bundle.js"));
pub const SITE_JS_HASH: &str = include_str!(concat!(env!("OUT_DIR"), "/site.bundle.js.hash"));

pub fn combined_js() -> String {
    format!("{}\n{}", chamfer_ui::CLIENT_JS, SITE_JS)
}

pub fn combined_js_hash() -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in combined_js().bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{hash:016x}")[..12].to_string()
}

pub fn render_index(asset_prefix: &str) -> String {
    let js_hash = combined_js_hash();
    site::page::render_site(asset_prefix, &js_hash)
}

pub fn render_primitives(asset_prefix: &str) -> String {
    let js_hash = combined_js_hash();
    kit::primitives_page::render_primitives_page(asset_prefix, &js_hash)
}

pub fn render_primitives_route(slug: &str, asset_prefix: &str) -> Option<String> {
    let js_hash = combined_js_hash();
    kit::primitives_page::render_primitives_route(slug, asset_prefix, &js_hash)
}

pub fn primitives_slugs() -> Vec<&'static str> {
    kit::primitives_docs::primitive_slugs()
}

pub fn render_guides(asset_prefix: &str) -> String {
    let js_hash = combined_js_hash();
    kit::primitives_page::render_guides_page(asset_prefix, &js_hash)
}

pub fn render_guide_route(slug: &str, asset_prefix: &str) -> Option<String> {
    let js_hash = combined_js_hash();
    kit::primitives_page::render_guide_route(slug, asset_prefix, &js_hash)
}

pub fn guide_slugs() -> Vec<&'static str> {
    kit::primitives_docs::guide_slugs()
}

pub fn render_llms_txt() -> String {
    let mut out = String::new();
    out.push_str("# Chamfer\n\n");
    out.push_str("> Zero-Node UI components for Rust servers: colocated hypertext markup, scoped Lightning CSS Modules, and CSP-safe Light-DOM Custom Elements compiled inside Cargo.\n\n");
    out.push_str("- Website: https://chamfer.ceaseless.software\n");
    out.push_str("- Repository: https://github.com/ceaseless-software/chamfer\n");
    out.push_str("- License: MIT OR Apache-2.0\n\n");
    out.push_str("## Core APIs\n\n");
    out.push_str("- `chamfer::compile_styles(&CompileConfig)`: compiles `*.module.css` with Lightning CSS, enforces semantic tokens, bans raw hex/rgb, `!important`, single-side borders on `border-radius`, dead classes (`#[deny(dead_code)]`), orphan files, and optional KB budgets (`max_css_bytes`). Emits `styles.rs` and optional typed `tokens.rs`.\n");
    out.push_str("- `chamfer::compile_client_js(&ClientJsConfig)`: bundles colocated `*.client.js` Light-DOM Custom Elements into one content-hashed IIFE with zero `eval(`, `new Function(`, `attachShadow(`, or `innerHTML`.\n");
    out.push_str("- `chamfer-ui`: 35 headless accessible SSR + Light-DOM primitives inspired by Radix UI, Base UI, Reka UI, and shadcn/ui.\n\n");
    out.push_str("## Guides\n\n");
    out.push_str("- [Authoring Guide](/guides/authoring): Build a colocated Chamfer component (`*.rs`, `*.module.css`, `*.client.js`) and inspect the compile pipeline.\n");
    out.push_str("- [Component Testing Guide](/guides/testing): Test Rust SSR markup and Playwright interactions using WAI-ARIA locators.\n");
    out.push_str("- [Modern CSS & build.rs Cookbook](/guides/cookbook): `&` nesting, OKLCH + `tokens.rs`, scoped `@keyframes`, `CompileConfig` budgets, and single-binary Dockerfile comparison.\n");
    out.push_str("- [Askama Reality Check](/guides/askama): 4-card bento comparing Jinja macros and global stylesheets against typed Rust components.\n");
    out.push_str("- [Stack-by-Stack Comparison](/guides/compare): Full 12-stack matrix, companion hypermedia notes, and 27 verified citations.\n");
    out.push_str("- [FAQ](/guides/faq): All 11 technical FAQs covering strict CSP, `@scope`, Tailwind v4, LiveView, and Rust CSS crates.\n");
    out.push_str("- [Showcase Home](/): Streamlined overview, interactive playground, compiler guardrails sandbox, benchmarks, and deploy commands.\n\n");
    out.push_str("## Chamfer UI Primitives (35)\n\n");
    for slug in primitives_slugs() {
        out.push_str(&format!("- `{slug}`: /primitives/{slug}\n"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundle_is_layered_and_csp_clean() {
        assert!(SITE_CSS.starts_with("@layer chamfer_site {"));
        assert!(!SITE_CSS.contains("!important"));
        assert!(SITE_CSS.contains("@container"));
        assert!(KIT_CSS.starts_with("@layer chamfer_kit {"));
        assert!(!KIT_CSS.contains("!important"));
        assert_eq!(KIT_CSS_HASH.len(), 12);
        assert!(TOKENS_CSS.contains("color-scheme: light dark"));
        assert!(TOKENS_CSS.contains("light-dark("));
        assert!(!THEME_INIT_JS.contains("eval("));
        assert_eq!(SITE_CSS_HASH.len(), 12);
        let js = combined_js();
        assert!(js.starts_with("\"use strict\";\n"));
        assert!(!js.contains("eval("));
        assert!(!js.contains("attachShadow("));
        assert_eq!(combined_js_hash().len(), 12);
    }

    #[test]
    fn index_is_standalone_and_renders_all_sections_and_comparisons() {
        let html = render_index("/assets");
        let lower = html.to_ascii_lowercase();
        assert!(!lower.contains("forumshelf"));
        assert!(!lower.contains("daylatch"));

        assert!(html.contains("M5 2H19L22 5V7H2V5Z"));
        assert!(html.contains("type=\"image/svg+xml\""));
        for id in [
            "id=\"mission\"",
            "id=\"why\"",
            "id=\"spa-vs-ssr\"",
            "id=\"playground\"",
            "id=\"capabilities\"",
            "id=\"guardrails\"",
            "id=\"benchmarks\"",
            "id=\"compare\"",
            "id=\"deploy\"",
            "id=\"faq\"",
            "id=\"start\"",
        ] {
            assert!(html.contains(id), "missing section {id}");
        }
        for moved in ["id=\"askama\"", "id=\"cookbook\"", "id=\"sources\""] {
            assert!(!html.contains(moved), "expected {moved} moved off homepage");
        }

        assert_eq!(tokens::SITE_ACCENT, "--site-accent");

        for phrase in [
            "SPA vs SSR vs content sites",
            "FINAL HTML + 16 KB",
            "SSR and SEO",
            "role=\"img\"",
            "silos-vs-components-title",
            "silos-vs-components-mobile-title",
            "ssr-sequence-title",
            "ssr-sequence-mobile-title",
            "stack-quadrant-title",
            "stack-quadrant-mobile-title",
            "EXPLORER · CHAMFER COMPONENT WORKSPACE",
            "zero package.json / node_modules",
            "Browser targets &amp; modern CSS",
            "KB budgets &amp; typed tokens.rs",
            "Built for AI coding agents",
            "<ch-copy",
            "LOCALITY OF BEHAVIOR",
            "id=\"faq-htmx\"",
            "id=\"faq-csp\"",
            "id=\"faq-designers\"",
            "id=\"faq-reload\"",
            "id=\"faq-when-not\"",
            "href=\"/guides/compare#src-5\"",
            "hypermedia-agnostic",
            "width &lt;= 720px",
            "@keyframes",
            "max_css_bytes",
            "hl-k",
            "meta name=\"color-scheme\" content=\"light dark\"",
            "theme-init.js",
            "<ch-site-theme-toggle",
            "<ch-page-receipt",
            "<ch-rule-sandbox",
            "cargo add chamfer chamfer-ui",
            "Delete one folder, delete the feature",
            "Read the full 12-stack matrix &amp; 27 sources →",
            "Askama reality check →",
            "Read all 11 FAQs",
            "href=\"/guides/cookbook\"",
            "href=\"/guides/askama\"",
            "href=\"/guides/compare\"",
            "href=\"/guides/faq\"",
        ] {
            assert!(html.contains(phrase), "missing thesis phrase {phrase}");
        }
        assert!(
            !html.contains("<span style="),
            "unexpected inline style on highlighted span"
        );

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
        assert!(html.contains("<ch-collapsible"));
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
        for needle in [
            "<ch-toc-rail",
            "view-source:/profile",
            "0 B JSON hydration blob",
            "Start building with Chamfer.",
            "/llms.txt",
            "https://chamfer.ceaseless.software/",
            "https://github.com/ceaseless-software/chamfer",
            "aria-label=\"GitHub repository\"",
            "MIT OR Apache-2.0",
            "Zero Node · Zero WASM · Pure Cargo.",
            "/guides/authoring",
            "/guides/testing",
            "/primitives",
            "data-icon=\"folder\"",
            "data-icon=\"html\"",
            "data-icon=\"css\"",
            "data-icon=\"js\"",
            "data-icon=\"rs\"",
            "data-icon=\"toml\"",
            "stroke=\"currentColor\"",
        ] {
            assert!(html.contains(needle), "missing source needle {needle}");
        }
        assert!(!html.contains("--icon-html"), "leftover --icon-html token");
        assert!(
            !html.contains("Self-hosted Mona Sans"),
            "unexpected Mona Sans footer disclosure"
        );
        assert!(
            !html.contains("Roadmap to publishing"),
            "leftover Roadmap section"
        );
        assert!(
            !html.contains("Deploy &amp; Roadmap"),
            "leftover Deploy & Roadmap eyebrow"
        );
        let deploy_pos = html.find("id=\"deploy\"").expect("missing deploy");
        let compare_pos = html.find("id=\"compare\"").expect("missing compare");
        let faq_pos = html.find("id=\"faq\"").expect("missing faq");
        assert!(
            deploy_pos < compare_pos && compare_pos < faq_pos,
            "expected deploy < compare < faq order"
        );
    }

    #[test]
    fn primitives_routes_render_sidebar_active_item_and_live_sources() {
        let overview = render_primitives("/assets");
        assert!(overview.contains("Headless accessible primitives for Chamfer."));
        assert!(overview.contains("Radix UI"));
        assert!(overview.contains("Base UI"));
        assert!(overview.contains("shadcn/ui"));
        assert!(overview.contains("id=\"overview\""));
        assert!(overview.contains("aria-current=\"page\""));
        assert!(overview.contains("M5 2H19L22 5V7H2V5Z"));
        assert!(overview.contains("type=\"image/svg+xml\""));
        for slug in primitives_slugs() {
            assert!(
                overview.contains(&format!("/primitives/{slug}")),
                "missing sidebar/catalog link for {slug}"
            );
        }

        let html = render_primitives_route("dialog", "/assets").expect("dialog route");
        assert!(html.contains("id=\"kit-dialog\""));
        assert!(html.contains("aria-current=\"page\""));
        assert!(html.contains("Usage (.rs)"));
        assert!(html.contains("Styles (.css)"));
        assert!(html.contains("Props &amp; API"));
        assert!(html.contains("dialog.rs"));
        assert!(html.contains("dialog.client.js"));
        assert!(html.contains("pub struct Dialog"));
        assert!(html.contains("class ChDialog"));
        assert!(html.contains("prim-nav-sheet"));
        assert!(html.contains("hl-k"));

        assert_eq!(primitives_slugs().len(), 35);
        assert!(render_primitives_route("nonexistent", "/assets").is_none());
        assert!(render_primitives_route("authoring", "/assets").is_none());
        assert!(render_primitives_route("testing", "/assets").is_none());

        for doc in kit::primitives_docs::DOCS {
            let route = render_primitives_route(doc.slug, "/assets")
                .unwrap_or_else(|| panic!("missing route for {}", doc.slug));
            assert!(
                route.contains(&format!("id=\"kit-{}\"", doc.slug)),
                "missing article id for {}",
                doc.slug
            );
            assert!(
                route.contains(&format!("href=\"/primitives/{}\" class=\"", doc.slug)),
                "missing active sidebar link for {}",
                doc.slug
            );
            assert!(
                route.contains("Styles (.css)"),
                "missing Styles (.css) tab for {}",
                doc.slug
            );
            assert!(
                route.contains(doc.source_rs_name),
                "missing source rs tab {} for {}",
                doc.source_rs_name,
                doc.slug
            );
            if let Some((js_name, _)) = doc.source_js {
                assert!(
                    route.contains(js_name),
                    "missing source js tab {js_name} for {}",
                    doc.slug
                );
            }
        }

        let btn = render_primitives_route("button", "/assets").expect("button route");
        assert!(btn.contains("id=\"kit-button\""));
        assert!(btn.contains("Styles (.css)"));
        assert!(btn.contains("button.rs"));

        let toast = render_primitives_route("toast-region", "/assets").expect("toast route");
        assert!(toast.contains("data-toast-trigger"));
    }

    #[test]
    fn guides_routes_render_chamfer_authoring_and_testing() {
        let html = render_guides("/assets");
        assert!(html.contains("cargo add chamfer"));
        assert!(html.contains("M5 2H19L22 5V7H2V5Z"));
        assert!(html.contains("type=\"image/svg+xml\""));
        assert!(!html.contains("cargo add chamfer chamfer-ui"));
        assert!(html.contains("id=\"authoring\""));
        assert!(html.contains("aria-current=\"page\""));
        assert!(html.contains("rating.rs"));
        assert!(html.contains("rating.client.js"));
        assert!(html.contains("Chamfer UI (35 primitives)"));

        let testing = render_guide_route("testing", "/assets").expect("testing guide");
        assert!(testing.contains("id=\"testing\""));
        assert!(testing.contains("Component testing"));
        assert!(testing.contains("getByRole"));
        assert!(testing.contains("4 stars"));
        assert!(!testing.contains("prim-dialog"));
        assert!(!testing.contains("data-dialog-id=\"prim-dialog\""));

        assert!(render_guide_route("dialog", "/assets").is_none());
        assert_eq!(
            guide_slugs(),
            vec![
                "authoring",
                "testing",
                "cookbook",
                "askama",
                "compare",
                "faq"
            ]
        );
        assert!(html.contains("build-pipeline-title"));
        assert!(html.contains("build-pipeline-mobile-title"));
    }

    #[test]
    fn guides_routes_render_all_moved_reference_sections() {
        let cookbook = render_guide_route("cookbook", "/assets").expect("cookbook guide");
        for needle in [
            "id=\"cookbook\"",
            "out_tokens_rs_path",
            "max_css_bytes",
            "Zero node_modules in your repo, CI, or Docker image",
            "Dockerfile · Chamfer",
            "Raw::dangerously_create",
            "data-collapsed",
        ] {
            assert!(cookbook.contains(needle), "cookbook missing {needle}");
        }

        let askama = render_guide_route("askama", "/assets").expect("askama guide");
        for needle in [
            "id=\"askama\"",
            "If you use Askama today",
            "LLVM release-compile wall",
            "{% macro btn(label, kind, extra) %}",
            "0 compiler errors",
            "href=\"/guides/compare#src-4\"",
            "href=\"/guides/faq#faq-designers\"",
        ] {
            assert!(askama.contains(needle), "askama missing {needle}");
        }

        let compare = render_guide_route("compare", "/assets").expect("compare guide");
        for heading in [
            "Askama / Tera / Maud + Global CSS",
            "Go + Templ (+ HTMX / Datastar)",
            "Phoenix LiveView (Elixir / BEAM)",
            "Hotwire / Turbo + Stimulus (Rails / Ruby)",
            "Laravel Livewire + Alpine (PHP)",
            "Tailwind CSS (v4)",
            "Astro (Islands Architecture)",
            "SvelteKit / Qwik",
            "React / Vue / Next.js (incl. RSC)",
            "Inertia.js (Laravel / Rails / Rust + React/Vue/Svelte)",
            ".NET Blazor (Static SSR + .razor.css + SignalR / WASM)",
            "Leptos / Dioxus (Rust WASM)",
            "Companion hypermedia: HTMX + Idiomorph vs. Datastar (not a competitor)",
            "When NOT to use Chamfer",
            "Further Reading · Practitioner Evidence",
            "STACK-BY-STACK MATRIX",
            "id=\"compare-table-caption\"",
            "role=\"region\"",
            "aria-labelledby=\"compare-table-caption\"",
            "Safari 16.4+",
            "Leptos Islands Mode",
            "ColocatedHook",
            "CVE-2025-55182",
            "13714",
            ".razor.css",
        ] {
            assert!(compare.contains(heading), "compare missing {heading}");
        }
        for i in 1..=27 {
            assert!(
                compare.contains(&format!("id=\"src-{i}\"")),
                "compare missing source id src-{i}"
            );
        }

        let faq = render_guide_route("faq", "/assets").expect("faq guide");
        for id in [
            "id=\"faq-htmx\"",
            "id=\"faq-csp\"",
            "id=\"faq-designers\"",
            "id=\"faq-reload\"",
            "id=\"faq-hypertext-gotchas\"",
            "id=\"faq-light-dom\"",
            "id=\"faq-liveview\"",
            "id=\"faq-astro-svelte-qwik\"",
            "id=\"faq-scope\"",
            "id=\"faq-tailwind-v4\"",
            "id=\"faq-rust-css\"",
            "id=\"faq-when-not\"",
        ] {
            assert!(faq.contains(id), "faq missing {id}");
        }
    }

    #[test]
    fn llms_txt_lists_guides_and_all_primitives() {
        let txt = render_llms_txt();
        assert!(txt.contains("# Chamfer"));
        for slug in guide_slugs() {
            assert!(
                txt.contains(&format!("/guides/{slug}")),
                "missing guide {slug} in llms.txt"
            );
        }
        assert!(txt.contains("/primitives/dialog"));
        assert!(txt.contains("/primitives/button"));
        for slug in primitives_slugs() {
            assert!(
                txt.contains(&format!("/primitives/{slug}")),
                "missing primitive {slug} in llms.txt"
            );
        }
    }

    #[test]
    fn example_stylesheets_pass_chamfer_ast_validation() {
        let dir =
            std::env::temp_dir().join(format!("chamfer-example-css-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create temp dir");
        let tokens_path =
            std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("static/tokens.css");

        for doc in kit::primitives_docs::DOCS {
            let css_file = dir.join(format!("{}.module.css", doc.slug.replace('-', "_")));
            std::fs::write(&css_file, doc.example_css).expect("write example css");
        }

        let cfg = chamfer::CompileConfig {
            src_dir: dir.clone(),
            token_css_files: vec![tokens_path],
            out_css_path: dir.join("out.bundle.css"),
            out_hash_path: dir.join("out.bundle.hash"),
            out_rs_path: dir.join("out.styles.rs"),
            out_tokens_rs_path: None,
            layer_name: Some("chamfer_examples".into()),
            targets: chamfer::modern_targets(),
            max_css_bytes: None,
            exclude_dirs: Vec::new(),
            require_paired_rs: false,
            emit_cargo_directives: false,
        };

        let result = chamfer::compile_styles(&cfg);
        let _ = std::fs::remove_dir_all(&dir);
        if let Err(errors) = result {
            panic!(
                "example stylesheet validation failed:\n{}",
                errors.join("\n")
            );
        }
    }

    #[test]
    fn pages_emit_opengraph_and_twitter_image_tags() {
        assert!(OG_IMAGE_PNG.starts_with(b"\x89PNG\r\n\x1a\n"));
        for (name, html) in [
            ("index", render_index(".")),
            ("primitives", render_primitives("..")),
            ("guides", render_guides("..")),
        ] {
            for needle in [
                r#"property="og:image" content="https://chamfer.ceaseless.software/og-image.png""#,
                r#"property="og:image:width" content="1200""#,
                r#"property="og:image:height" content="630""#,
                r#"name="twitter:card" content="summary_large_image""#,
                r#"name="twitter:image" content="https://chamfer.ceaseless.software/og-image.png""#,
            ] {
                assert!(html.contains(needle), "{name} missing {needle}");
            }
        }
    }
}
