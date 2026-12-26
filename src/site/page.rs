use crate::{
    primitives::tabs::{TabItem, Tabs},
    site::demo_skins::SkinPlayground,
    styles::page as s,
    SITE_CSS_HASH, SITE_JS_HASH,
};
use hypertext::prelude::*;

pub fn render_site(asset_prefix: &str) -> String {
    let prefix = asset_prefix.trim_end_matches('/');
    let tokens_href = format!("{prefix}/tokens.css");
    let css_href = format!("{prefix}/kit.{SITE_CSS_HASH}.css");
    let js_href = format!("{prefix}/kit.{SITE_JS_HASH}.js");

    let anatomy_tabs = Tabs {
        id_prefix: "anatomy".into(),
        aria_label: "Component source files".into(),
        items: vec![
            TabItem {
                id: "rs".into(),
                label: "dialog.rs".into(),
                content: r#"pub struct Dialog<R: Renderable> {
    pub id: String,
    pub title: String,
    pub dialog_class: Option<String>,
    pub children: R,
}

// Headless: zero CSS baked in. Wire any theme via tokens."#
                    .into(),
                is_code: true,
            },
            TabItem {
                id: "css".into(),
                label: "skin.module.css".into(),
                content: r#".dialog {
  border: 1px solid var(--demo-border);
  border-radius: var(--demo-radius-card);
  background: var(--demo-surface);
  color: var(--demo-text);
  box-shadow: var(--demo-shadow-float);
}"#
                .into(),
                is_code: true,
            },
            TabItem {
                id: "js".into(),
                label: "dialog.client.js".into(),
                content: r#"class CkDialog extends HTMLElement {
  connectedCallback() {
    this._ac = new AbortController();
    const dialog = this.querySelector('dialog');
    dialog?.addEventListener('click', (e) => {
      if (e.target === dialog) dialog.close();
    }, { signal: this._ac.signal });
  }
  disconnectedCallback() { this._ac?.abort(); }
}
customElements.define('ck-dialog', CkDialog);"#
                    .into(),
                is_code: true,
            },
        ],
        list_class: Some(s::CODE_TAB_LIST.into()),
        tab_class: Some(s::CODE_TAB.into()),
        panel_class: Some(s::CODE_PANEL.into()),
        code_class: Some(s::CODE_PRE.into()),
    };

    let governance_tabs = Tabs {
        id_prefix: "gov".into(),
        aria_label: "Compile-time governance rules".into(),
        items: vec![
            TabItem {
                id: "tokens".into(),
                label: "Unknown token".into(),
                content: r#"/* Rejected at cargo build */
.card { color: var(--brand-purple); }

css-kit error: card.module.css: unknown design token `var(--brand-purple)`
(not defined in tokens.css or this module)"#
                    .into(),
                is_code: true,
            },
            TabItem {
                id: "colors".into(),
                label: "Raw colors".into(),
                content: r#"/* Rejected at cargo build */
.btn { background: #3b82f6; }

css-kit error: btn.module.css: hardcoded color literal is disallowed
in component CSS (use a `var(--*)` token from tokens.css)"#
                    .into(),
                is_code: true,
            },
            TabItem {
                id: "important".into(),
                label: "!important".into(),
                content: r#"/* Rejected at cargo build */
.row { padding: 12px !important; }

css-kit error: row.module.css: `!important` is disallowed on `Padding`"#
                    .into(),
                is_code: true,
            },
            TabItem {
                id: "borders".into(),
                label: "Rounded side border".into(),
                content: r#"/* Rejected at cargo build (prevents pinched corner hooks) */
.card { border-radius: 10px; border-top: 2px solid var(--border); }

css-kit error: card.module.css: combines `border-radius` with single-side
border (border-top) — use a uniform border or inset pseudo-element"#
                    .into(),
                is_code: true,
            },
            TabItem {
                id: "js".into(),
                label: "eval / Shadow DOM".into(),
                content: r#"/* Rejected at cargo build (strict CSP + Light DOM only) */
eval('1');
this.attachShadow({ mode: 'open' });

css-kit js error: bad.client.js: `eval(` is disallowed in client JS
css-kit js error: bad.client.js: `attachShadow(` is disallowed"#
                    .into(),
                is_code: true,
            },
            TabItem {
                id: "dead".into(),
                label: "Dead CSS class".into(),
                content: r#"/* Rejected by rustc with #[deny(dead_code)] */
.unusedLegacyBox { padding: 8px; }

error: constant `UNUSED_LEGACY_BOX` is never used"#
                    .into(),
                is_code: true,
            },
        ],
        list_class: Some(s::CODE_TAB_LIST.into()),
        tab_class: Some(s::CODE_TAB.into()),
        panel_class: Some(s::CODE_PANEL.into()),
        code_class: Some(s::CODE_PRE.into()),
    };

    let playground = SkinPlayground;

    rsx! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8" />
                <meta name="viewport" content="width=device-width, initial-scale=1" />
                <title>"css-kit — Headless Rust UI components with zero Node"</title>
                <meta name="description" content="Build-time CSS Modules, AST design governance, and Light-DOM Custom Elements for Rust servers and static exports." />
                <link rel="icon" href="data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 16 16'%3E%3Crect width='16' height='16' rx='3' fill='%2313161b'/%3E%3Crect x='4' y='4' width='8' height='8' rx='1' fill='none' stroke='%23f8f8f6' stroke-width='1.5'/%3E%3C/svg%3E" />
                <link rel="stylesheet" href=(tokens_href) />
                <link rel="stylesheet" href=(css_href) />
                <script src=(js_href) defer></script>
            </head>
            <body class=(s::PAGE)>
                <header class=(s::NAV_BAR)>
                    <div class=(s::NAV_INNER)>
                        <a href="#top" class=(s::WORDMARK)>"css-kit"</a>
                        <nav class=(s::NAV_LINKS) aria-label="Primary">
                            <a href="#playground">"Playground"</a>
                            <a href="#governance">"Governance"</a>
                            <a href="#benchmarks">"Numbers"</a>
                            <a href="#compare">"Compare"</a>
                            <a href="#deploy">"Deploy"</a>
                        </nav>
                    </div>
                </header>

                <main id="top" class=(s::MAIN)>
                    <section class=(s::HERO)>
                        <div class=(s::HERO_COPY)>
                            <h1 class=(s::H1)>"Zero-Node UI components for Rust servers."</h1>
                            <p class=(s::LEAD)>
                                "Write headless, accessible components in plain Rust, scope styles with Lightning CSS at build time, and ship tiny Light-DOM Custom Elements. Bring your own tokens—or borrow Soft Rim · Nordic Mist as an example."
                            </p>
                            <div class=(s::HERO_ACTIONS)>
                                <a href="#playground" class=(s::CTA_PRIMARY)>"Try the headless playground"</a>
                                <a href="#compare" class=(s::CTA_SECONDARY)>"Compare alternatives"</a>
                            </div>
                        </div>
                        <div class=(s::CODE_CARD)>
                            (&anatomy_tabs)
                        </div>
                    </section>

                    <section id="playground" class=(s::SECTION)>
                        <div class=(s::SECTION_HEAD)>
                            <h2 class=(s::H2)>"Headless behavior, bring-your-own theme"</h2>
                            <p class=(s::SECTION_LEAD)>
                                "Click Unstyled (Headless) to strip every color, shadow, and radius. Keyboard tabs (arrow keys, Home, End), disclosure Escape handling, and the native dialog keep working identically."
                            </p>
                        </div>
                        (&playground)
                    </section>

                    <section class=(s::SECTION)>
                        <div class=(s::SECTION_HEAD)>
                            <h2 class=(s::H2)>"Three layers, zero hydration"</h2>
                            <p class=(s::SECTION_LEAD)>
                                "Every component owns its markup, scoped stylesheet, and Light-DOM behavior in one folder—compiled by Cargo with no npm, Vite, or WebAssembly runtime."
                            </p>
                        </div>
                        <div class=(s::ARCH_GRID)>
                            <div class=(s::ARCH_STEP)>
                                <h3 class=(s::H3)>"Build time (css-kit)"</h3>
                                <p class=(s::BODY_SM)>
                                    "Parses *.module.css with Lightning CSS, enforces token and border rules, emits @layer CSS plus Rust constants, and wraps *.client.js into strict-CSP IIFEs."
                                </p>
                            </div>
                            <div class=(s::ARCH_STEP)>
                                <h3 class=(s::H3)>"Render time (hypertext)"</h3>
                                <p class=(s::BODY_SM)>
                                    "Typed Rust RSX renders complete HTML in microseconds. Custom tags like <ck-dialog> and <ck-tabs> are checked at compile time with define_elements!."
                                </p>
                            </div>
                            <div class=(s::ARCH_STEP)>
                                <h3 class=(s::H3)>"Delivery (Server or Static)"</h3>
                                <p class=(s::BODY_SM)>
                                    "Serve dynamically from Axum on a VPS, or run one subcommand to write plain HTML, hashed CSS/JS, and fonts for Cloudflare Pages."
                                </p>
                            </div>
                        </div>
                    </section>

                    <section id="governance" class=(s::SECTION)>
                        <div class=(s::SECTION_HEAD)>
                            <h2 class=(s::H2)>"Design rules enforced by the compiler"</h2>
                            <p class=(s::SECTION_LEAD)>
                                "Instead of hoping every contributor or coding agent remembers your style guide, cargo build rejects six failure modes before a page ships."
                            </p>
                        </div>
                        <div class=(s::CODE_CARD)>
                            (&governance_tabs)
                        </div>
                    </section>

                    <section id="benchmarks" class=(s::SECTION)>
                        <div class=(s::SECTION_HEAD)>
                            <h2 class=(s::H2)>"Measured numbers from Forumshelf"</h2>
                            <p class=(s::SECTION_LEAD)>
                                "Real outputs from migrating our first six production views and primitives off Askama and global CSS."
                            </p>
                        </div>
                        <div class=(s::TABLE_WRAP)>
                            <table class=(s::TABLE)>
                                <thead>
                                    <tr>
                                        <th>"Metric"</th>
                                        <th>"css-kit stack"</th>
                                        <th>"Previous stack (Askama + global CSS)"</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    <tr>
                                        <td>"CSS bundle (raw / zstd)"</td>
                                        <td>"9,999 B / 2,236 B"</td>
                                        <td>"212,156 B / 40,548 B"</td>
                                    </tr>
                                    <tr>
                                        <td>"CSS value edit (cargo check)"</td>
                                        <td>"399 ms (styles.rs untouched)"</td>
                                        <td>"Full Askama template rebuild"</td>
                                    </tr>
                                    <tr>
                                        <td>"Client runtime (compressed)"</td>
                                        <td>"~18 KB (HTMX + Idiomorph + Custom Elements)"</td>
                                        <td>"Global 793-line forum.js + plugins"</td>
                                    </tr>
                                    <tr>
                                        <td>"Node / npm / bundler deps"</td>
                                        <td>"0"</td>
                                        <td>"0 (but no scoped CSS or JS)"</td>
                                    </tr>
                                    <tr>
                                        <td>"unsafe-eval / Shadow DOM"</td>
                                        <td>"0"</td>
                                        <td>"0"</td>
                                    </tr>
                                </tbody>
                            </table>
                        </div>
                    </section>

                    <section id="compare" class=(s::SECTION)>
                        <div class=(s::SECTION_HEAD)>
                            <h2 class=(s::H2)>"Honest comparison"</h2>
                            <p class=(s::SECTION_LEAD)>
                                "No stack wins every app. Here is where css-kit beats the field and where you should pick something else."
                            </p>
                        </div>
                        <div class=(s::TABLE_WRAP)>
                            <table class=(s::TABLE)>
                                <thead>
                                    <tr>
                                        <th>"Stack"</th>
                                        <th>"Where css-kit wins"</th>
                                        <th>"When to pick the alternative instead"</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    <tr>
                                        <td><strong>"Askama + global CSS"</strong></td>
                                        <td>"Scoped CSS, token/a11y compiler checks, dead-code elimination, faster release compiles."</td>
                                        <td>"Small one-off template where you already maintain Askama."</td>
                                    </tr>
                                    <tr>
                                        <td><strong>"Tailwind CSS"</strong></td>
                                        <td>"Zero Node toolchain, readable HTML, strict token enforcement without utility bloat."</td>
                                        <td>"Fast prototyping with off-the-shelf Basecoat or shadcn kits."</td>
                                    </tr>
                                    <tr>
                                        <td><strong>"Leptos / Dioxus (WASM)"</strong></td>
                                        <td>"No 300 KB–2 MB WASM bundle, no hydration step, instant first paint."</td>
                                        <td>"Offline-first or compute-heavy client apps written in Rust."</td>
                                    </tr>
                                    <tr>
                                        <td><strong>"React / Vue / Next.js"</strong></td>
                                        <td>"One language and binary—no duplicate frontend repo, JSON API layer, or hydration bugs."</td>
                                        <td>"Thick client canvases like Figma, Linear, or collaborative editors."</td>
                                    </tr>
                                    <tr>
                                        <td><strong>"Datastar"</strong></td>
                                        <td>"True zero-eval/zero-nonce-parsing CSP for untrusted user HTML, URL-driven state."</td>
                                        <td>"Live multiplayer dashboards driven by continuous SSE signal push."</td>
                                    </tr>
                                </tbody>
                            </table>
                        </div>
                    </section>

                    <section id="deploy" class=(s::SECTION)>
                        <div class=(s::SECTION_HEAD)>
                            <h2 class=(s::H2)>"One codebase, two ways to ship"</h2>
                            <p class=(s::SECTION_LEAD)>
                                "This page itself runs identically as a live Axum server on RackNerd or as a static folder on Cloudflare Pages."
                            </p>
                        </div>
                        <div class=(s::DEPLOY_GRID)>
                            <div class=(s::CODE_CARD)>
                                <div class=(s::CODE_CARD_HEAD)>"Live server (Axum / RackNerd)"</div>
                                <pre class=(s::CODE_PRE)><code>"css-kit-site serve --bind 0.0.0.0:8796"</code></pre>
                            </div>
                            <div class=(s::CODE_CARD)>
                                <div class=(s::CODE_CARD_HEAD)>"Static export (Cloudflare Pages)"</div>
                                <pre class=(s::CODE_PRE)><code>"css-kit-site export dist\n# writes index.html, tokens.css, kit.<hash>.css/js, fonts/"</code></pre>
                            </div>
                        </div>
                    </section>

                    <section class=(s::SECTION)>
                        <div class=(s::SECTION_HEAD)>
                            <h2 class=(s::H2)>"Roadmap to publishing"</h2>
                        </div>
                        <ol class=(s::ROADMAP)>
                            <li><strong>"Battle-test in Forumshelf:"</strong>" migrate all 70 templates (Tracks A–E) to surface the real 20–25 primitives every server app needs."</li>
                            <li><strong>"Publish css-kit on crates.io:"</strong>" extract the compiler crate with zero Forumshelf coupling."</li>
                            <li><strong>"Ship a copy-paste headless registry:"</strong>" publish unstyled .rs + .client.js primitives alongside optional starter themes including Soft Rim · Nordic Mist."</li>
                        </ol>
                    </section>
                </main>

                <footer class=(s::FOOTER)>
                    <div class=(s::FOOTER_INNER)>
                        <span>"css-kit — built and dogfooded in Rust with Lightning CSS and hypertext."</span>
                        <span>"Self-hosted Mona Sans (SIL OFL)."</span>
                    </div>
                </footer>
            </body>
        </html>
    }
    .render()
    .into_inner()
}
