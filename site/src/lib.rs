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
    out.push_str("- [Authoring Guide](/guides/authoring): Build a colocated Chamfer component (`*.rs`, `*.module.css`, `*.client.js`).\n");
    out.push_str("- [Component Testing Guide](/guides/testing): Test Rust SSR markup and Playwright interactions using WAI-ARIA locators.\n");
    out.push_str("- [Showcase Home](/): Architecture, Askama reality check, guardrails sandbox, benchmarks, deploy, and framework matrix.\n\n");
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
            "id=\"askama\"",
            "id=\"playground\"",
            "id=\"capabilities\"",
            "id=\"cookbook\"",
            "id=\"guardrails\"",
            "id=\"benchmarks\"",
            "id=\"compare\"",
            "id=\"deploy\"",
            "id=\"faq\"",
            "id=\"sources\"",
            "id=\"start\"",
        ] {
            assert!(html.contains(id), "missing section {id}");
        }

        assert_eq!(tokens::SITE_ACCENT, "--site-accent");

        for phrase in [
            "SPA vs SSR vs content sites",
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
            "Go + Templ (+ HTMX / Datastar)",
            "href=\"#src-10\"",
            "href=\"#src-11\"",
            "id=\"compare-table-caption\"",
            "role=\"region\"",
            "aria-labelledby=\"compare-table-caption\"",
            "scope=\"row\"",
            "scope=\"col\"",
            "meta name=\"color-scheme\" content=\"light dark\"",
            "theme-init.js",
            "<ch-site-theme-toggle",
            "<ch-page-receipt",
            "<ch-rule-sandbox",
            "cargo add chamfer chamfer-ui",
            "When NOT to use Chamfer",
            "Delete one folder, delete the feature",
            "Zero node_modules in your repo, CI, or Docker image",
            "{% macro btn(label, kind, extra) %}",
            "0 compiler errors",
        ] {
            assert!(html.contains(phrase), "missing thesis phrase {phrase}");
        }
        assert!(
            !html.contains("<span style="),
            "unexpected inline style on highlighted span"
        );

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
        assert!(html.contains(">$ </span>"), "missing terminal prompt");
        assert!(html.contains("cargo build"), "missing cargo build command");
        assert!(html.contains("exit 1"), "missing exit 1 badge");
        for needle in [
            "id=\"faq-csp\"",
            "id=\"faq-liveview\"",
            "id=\"faq-astro-svelte-qwik\"",
            "id=\"faq-scope\"",
            "id=\"faq-tailwind-v4\"",
            "id=\"faq-rust-css\"",
            "href=\"#src-6\"",
            "href=\"#src-7\"",
            "href=\"#src-8\"",
            "href=\"#src-9\"",
            "href=\"#src-12\"",
            "href=\"#src-13\"",
            "href=\"#src-14\"",
            "href=\"#src-15\"",
            "href=\"#src-16\"",
            "href=\"#src-17\"",
            "href=\"#src-18\"",
            "href=\"#src-19\"",
            "href=\"#src-20\"",
            "href=\"#src-21\"",
            "href=\"#src-22\"",
            "href=\"#src-23\"",
            "href=\"#src-24\"",
            "href=\"#src-25\"",
            "href=\"#src-26\"",
            "href=\"#src-27\"",
            "STACK-BY-STACK MATRIX",
            "https://data-star.dev/reference/security#csp-mode",
            "https://github.com/starfederation/datastar/issues/1142",
            "https://htmx.org/docs/#security",
            "https://templ.guide/syntax-and-usage/css-style-management/",
            "https://github.com/a-h/templ/issues/740",
            "https://discord.com/blog/why-discord-is-switching-from-go-to-rust",
            "https://hexdocs.pm/phoenix_live_view/Phoenix.LiveView.html#module-life-cycle",
            "https://hexdocs.pm/phoenix_live_view/Phoenix.LiveView.JS.html",
            "https://hexdocs.pm/phoenix_live_view/js-interop.html",
            "https://hexdocs.pm/phoenix_live_view/form-bindings.html#recovery-following-crashes-or-disconnects",
            "https://docs.astro.build/en/concepts/islands/",
            "https://svelte.dev/docs/kit/page-options",
            "https://qwik.dev/docs/concepts/resumable/",
            "https://dnlytras.com/blog/on-liveview/",
            "https://turbo.hotwired.dev/handbook/building",
            "https://turbo.hotwired.dev/handbook/drive#caching",
            "https://livewire.laravel.com/docs/morphing",
            "https://livewire.laravel.com/docs/nesting",
            "https://livewire.laravel.com/docs/wire-model#live-updating",
            "https://tailwindcss.com/docs/compatibility",
            "https://tailwindcss.com/blog/standalone-cli",
            "https://developer.mozilla.org/en-US/docs/Web/CSS/@scope",
            "https://github.com/basro/stylance-rs",
            "https://docs.rs/turf/latest/turf/",
            "https://book.leptos.dev/islands.html",
            "https://hexdocs.pm/phoenix_live_view/Phoenix.LiveView.ColocatedHook.html",
            "https://inertiajs.com/server-side-rendering",
            "https://learn.microsoft.com/en-us/aspnet/core/blazor/components/css-isolation",
            "https://react.dev/blog/2025/12/03/critical-security-vulnerability-in-react-server-components",
            "Safari 16.4+",
            "Leptos Islands Mode",
            "ColocatedHook",
            "CVE-2025-55182",
            "13714",
            ".razor.css",
            "stylance-rs",
            "<ch-toc-rail",
            "view-source:/profile",
            "0 B JSON hydration blob",
            "Start building with Chamfer.",
            "/llms.txt",
            "https://chamfer.ceaseless.software/",
            "https://github.com/ceaseless-software/chamfer",
            "MIT OR Apache-2.0",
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
        assert_eq!(guide_slugs(), vec!["authoring", "testing"]);
    }

    #[test]
    fn llms_txt_lists_guides_and_all_primitives() {
        let txt = render_llms_txt();
        assert!(txt.contains("# Chamfer"));
        assert!(txt.contains("/guides/authoring"));
        assert!(txt.contains("/guides/testing"));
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
}
