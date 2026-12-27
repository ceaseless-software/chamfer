use crate::{
    primitives::{
        copy_button::CopyButton,
        page_receipt::PageReceipt,
        rule_sandbox::RuleSandbox,
        site_theme_toggle::SiteThemeToggle,
        tabs::{TabItem, Tabs},
        toc_rail::{TocItem, TocRail},
    },
    site::{
        brand::{CHAMFER_FAVICON_HREF, CHAMFER_LOGO_SVG, GITHUB_ICON_SVG},
        code_block::{highlight_code, HighlightTone},
        demo_skins::SkinPlayground,
        diagrams::{SilosVsComponentsDiagram, SsrSequenceDiagram, StackQuadrantDiagram},
        file_icons::{tree_icon, FileIcon},
    },
    styles::page as s,
    SITE_CSS_HASH,
};
use hypertext::{prelude::*, Raw};

const TOC_ITEMS: &[TocItem] = &[
    TocItem {
        id: "mission",
        label: "Mission",
    },
    TocItem {
        id: "playground",
        label: "Playground",
    },
    TocItem {
        id: "why",
        label: "Why components",
    },
    TocItem {
        id: "spa-vs-ssr",
        label: "SPA vs SSR",
    },
    TocItem {
        id: "capabilities",
        label: "Built in",
    },
    TocItem {
        id: "guardrails",
        label: "Guardrails",
    },
    TocItem {
        id: "benchmarks",
        label: "Benchmarks",
    },
    TocItem {
        id: "deploy",
        label: "Deploy",
    },
    TocItem {
        id: "compare",
        label: "Compare",
    },
    TocItem {
        id: "faq",
        label: "FAQ",
    },
    TocItem {
        id: "start",
        label: "Get started",
    },
];

pub fn render_site(asset_prefix: &str, js_hash: &str) -> String {
    let prefix = asset_prefix.trim_end_matches('/');
    let tokens_href = format!("{prefix}/tokens.css");
    let theme_init_href = format!("{prefix}/theme-init.js");
    let css_href = format!("{prefix}/chamfer.{SITE_CSS_HASH}.css");
    let js_href = format!("{prefix}/chamfer.{js_hash}.js");

    let anatomy_tabs = Tabs {
        id_prefix: "anatomy".into(),
        aria_label: "Component source files".into(),
        items: vec![
            TabItem {
                id: "rs".into(),
                label: "dialog.rs".into(),
                content: highlight_code(
                    r#"pub struct Dialog<R: Renderable> {
    pub id: String,
    pub title: String,
    pub dialog_class: Option<String>,
    pub children: R,
}

// Headless: zero CSS. Theme via tokens."#,
                    "rs",
                    &[4],
                    HighlightTone::Neutral,
                ),
                is_code: true,
                is_raw_html: true,
            },
            TabItem {
                id: "css".into(),
                label: "dialog.module.css".into(),
                content: highlight_code(
                    r#".dialog {
  border: 1px solid var(--demo-border);
  border-radius: var(--demo-radius-card);
  background: var(--demo-surface);
  color: var(--demo-text);
  box-shadow: var(--demo-shadow-float);
}"#,
                    "css",
                    &[],
                    HighlightTone::Neutral,
                ),
                is_code: true,
                is_raw_html: true,
            },
            TabItem {
                id: "js".into(),
                label: "dialog.client.js".into(),
                content: highlight_code(
                    r#"class ChDialog extends HTMLElement {
  connectedCallback() {
    this._ac = new AbortController();
    const dialog = this.querySelector('dialog');
    dialog?.addEventListener('click', (e) => {
      if (e.target === dialog) dialog.close();
    }, { signal: this._ac.signal });
  }
  disconnectedCallback() { this._ac?.abort(); }
}
customElements.define('ch-dialog', ChDialog);"#,
                    "js",
                    &[2, 9],
                    HighlightTone::Neutral,
                ),
                is_code: true,
                is_raw_html: true,
            },
        ],
        list_class: Some(s::CODE_TAB_LIST.into()),
        tab_class: Some(s::CODE_TAB.into()),
        panel_class: Some(s::CODE_PANEL.into()),
        code_class: Some(s::CODE_PRE.into()),
        ..Default::default()
    };

    let wire_source_html = highlight_code(
        r#"// dialog.rs — compiled by Cargo
rsx! {
  <ch-dialog id="edit">
    <dialog class=(s::PANEL)>
      <h2>"Edit profile"</h2>
    </dialog>
  </ch-dialog>
}"#,
        "rs",
        &[3, 4],
        HighlightTone::Neutral,
    );

    let wire_output_html = highlight_code(
        r#"<!DOCTYPE html>
<link rel="stylesheet" href="/assets/app.87d495.css">
<script src="/assets/app.80b912.js" defer></script>
<!-- 0 B JSON hydration blob -->
<ch-dialog id="edit">
  <dialog class="dialog_7f2a_panel">
    <h2>Edit profile</h2>
  </dialog>
</ch-dialog>"#,
        "html",
        &[4, 5, 6],
        HighlightTone::Neutral,
    );

    let playground = SkinPlayground;

    rsx! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8" />
                <meta name="viewport" content="width=device-width, initial-scale=1" />
                <meta name="color-scheme" content="light dark" />
                <script src=(theme_init_href) blocking="render"></script>
                <title>"Chamfer — Zero-Node UI components for Rust servers"</title>
                <meta name="description" content="Organize Rust server UI around components instead of global file silos: Lightning CSS Modules, Light-DOM Custom Elements, and headless primitives." />
                <link rel="canonical" href="https://chamfer.ceaseless.software/" />
                (Raw::dangerously_create(r#"<meta property="og:type" content="website"><meta property="og:url" content="https://chamfer.ceaseless.software/"><meta property="og:title" content="Chamfer — Zero-Node UI components for Rust servers"><meta property="og:description" content="Headless Rust components, scoped Lightning CSS, and Light-DOM Custom Elements—compiled by Cargo with zero Node and zero WASM.">"#))
                <link rel="icon" type="image/svg+xml" href=(CHAMFER_FAVICON_HREF) />
                <link rel="stylesheet" href=(tokens_href) />
                <link rel="stylesheet" href=(css_href) />
                <script src=(js_href) defer></script>
            </head>
            <body class=(s::PAGE)>
                <header class=(s::NAV_BAR)>
                    <div class=(s::NAV_INNER)>
                        <div class=(s::WORDMARK_WRAP)>
                            <a href="#top" class=(s::WORDMARK)>
                                (Raw::dangerously_create(CHAMFER_LOGO_SVG))
                                <span>"Chamfer"</span>
                            </a>
                            <span class=(s::VERSION_BADGE)>"v0.1 · Rust"</span>
                        </div>
                        <nav class=(s::NAV_LINKS) aria-label="Primary">
                            <a href="/guides/authoring">"Guides"</a>
                            <a href="/primitives">"Chamfer UI"</a>
                            <a href="#start" class=(s::NAV_CTA)>"Get started"</a>
                            <a
                                href="https://github.com/ceaseless-software/chamfer"
                                target="_blank"
                                rel="noopener noreferrer"
                                class=(s::NAV_ICON_BTN)
                                aria-label="GitHub repository"
                            >
                                (Raw::dangerously_create(GITHUB_ICON_SVG))
                                <span class=(s::SR_ONLY)>"GitHub"</span>
                            </a>
                            (SiteThemeToggle)
                        </nav>
                    </div>
                </header>

                <main id="top" class=(s::MAIN)>
                    <div class=(s::HERO_BLOCK)>
                        <section class=(s::HERO)>
                            <div class=(s::HERO_COPY)>
                                <h1 class=(s::H1)>"Zero-Node UI components for Rust servers."</h1>
                                <p class=(s::LEAD)>
                                    "Headless Rust components, scoped Lightning CSS, and Light-DOM Custom Elements—compiled by Cargo with zero Node and zero WASM."
                                </p>
                                <div class=(s::HERO_ACTIONS)>
                                    <a href="#playground" class=(s::CTA_PRIMARY)>"Try the headless playground"</a>
                                    <a href="#guardrails" class=(s::CTA_SECONDARY)>"Try breaking a rule"</a>
                                </div>
                                <div class=(s::INSTALL_ROW)>
                                    <code class=(s::INSTALL_CMD)>"cargo add chamfer chamfer-ui"</code>
                                    (CopyButton {
                                        text: "cargo add chamfer chamfer-ui".into(),
                                        label: "Copy".into(),
                                        copied_label: "Copied".into(),
                                        button_class: Some(s::COPY_BTN.into()),
                                    })
                                </div>
                            </div>
                            <div class=(s::CODE_CARD)>
                                (&anatomy_tabs)
                            </div>
                        </section>

                        <div class=(s::STAT_STRIP) aria-label="Key metrics">
                            <div class=(s::STAT_CARD)>
                                <span class=(s::STAT_VAL)>"0"</span>
                                <span class=(s::STAT_LABEL)>"Node, npm, or WASM dependencies"</span>
                            </div>
                            <div class=(s::STAT_CARD)>
                                <span class=(s::STAT_VAL)>"399 ms"</span>
                                <span class=(s::STAT_LABEL)>"CSS value edit (skips Rust recompile)"</span>
                            </div>
                            <div class=(s::STAT_CARD)>
                                <span class=(s::STAT_VAL)>"18×"</span>
                                <span class=(s::STAT_LABEL)>"Smaller compressed CSS in production"</span>
                            </div>
                            <div class=(s::STAT_CARD)>
                                <span class=(s::STAT_VAL)>"0 ms"</span>
                                <span class=(s::STAT_LABEL)>"Static HTML/CSS/JS export time"</span>
                            </div>
                        </div>

                        (PageReceipt)
                    </div>

                    <div class=(s::CONTENT_SHELL)>
                        <aside class=(s::RAIL_COL)>
                            (TocRail { items: TOC_ITEMS })
                        </aside>
                        <div class=(s::SECTIONS_COL)>
                            <section id="mission" class=(s::MISSION_SECTION) aria-label="Mission">
                                <span class=(s::EYEBROW_WARM)>"Mission"</span>
                                <p class=(s::MISSION_LEAD)>
                                    <strong class=(s::MISSION_STRONG)>"Get the component architecture that made React and Vue win—without the JS hydration tax, Node toolchain, or global template sprawl."</strong>
                                    " Existing Rust web stacks force a false choice between scattered Askama templates with global CSS or heavy WASM frameworks. Chamfer puts typed HTML, scoped Lightning CSS, and Light-DOM behavior into one Cargo binary."
                                </p>
                            </section>

                    <section id="playground" class=(s::SECTION)>
                        <div class=(s::SECTION_HEAD)>
                            <span class=(s::EYEBROW)>"01 · Headless Primitives"</span>
                            <h2 class=(s::H2)>"Headless behavior, bring-your-own theme"</h2>
                            <p class=(s::SECTION_LEAD)>
                                "Every theme below renders the exact same HTML and Custom Elements—zero DOM swaps, zero JS re-renders. Click through Unstyled (raw browser HTML), Soft Rim · Nordic Mist (sans, top tabs), Editorial Serif (warm paper, left tab rail), Terminal Mono (flipped header, bottom tmux bar), and Brutalist Zine (offset shadows, right tab rail). Arrow keys follow whichever orientation is active."
                            </p>
                        </div>
                        (&playground)
                        <p class=(s::BODY_SM)>
                            <a href="/primitives" class=(s::CITE_PHRASE)>"Open the interactive 35-primitive chamfer-ui harness →"</a>
                        </p>
                    </section>

                    <section id="why" class=(s::SECTION)>
                        <div class=(s::SECTION_HEAD)>
                            <span class=(s::EYEBROW)>"02 · Why Components"</span>
                            <h2 class=(s::H2)>"Why components won—and why Rust web hasn't caught up"</h2>
                            <p class=(s::SECTION_LEAD)>
                                "The breakthrough of React and Vue was not virtual DOMs. It was changing how we separate concerns: "
                                <a href="/guides/compare#src-1" class=(s::CITE_PHRASE)>"grouping code by what a widget does"</a>
                                " (a dialog, a tab bar, a composer) instead of by file type (all HTML in one place, all CSS in one giant stylesheet, all JS in one global script). Most Rust server apps still split code by technology, forcing you to either live with global sprawl or jump all the way to client-side WASM."
                            </p>
                        </div>

                        (SilosVsComponentsDiagram)

                        <div class=(s::TREE_GRID)>
                            <div class=(s::TREE_PANEL)>
                                <div class=(s::TREE_HEAD_BAD)>"EXPLORER · TRADITIONAL RUST TEMPLATES"</div>
                                <div class=(s::TREE_BODY)>
                                    <div class=(s::TREE_LINE)>
                                        <span class=(s::TREE_PATH)>(tree_icon(FileIcon::Folder, s::TREE_ICON_FOLDER))<strong class=(s::TREE_DIR)>"my-rust-app/"</strong></span>
                                        <span class=(s::TREE_NOTE)>""</span>
                                    </div>
                                    <div class=(s::TREE_LINE)>
                                        <span class=(s::TREE_PATH)><span class=(s::TREE_BRANCH)>"├── "</span>(tree_icon(FileIcon::Folder, s::TREE_ICON_FOLDER))<strong class=(s::TREE_DIR)>"templates/"</strong></span>
                                        <span class=(s::TREE_NOTE)>""</span>
                                    </div>
                                    <div class=(s::TREE_LINE)>
                                        <span class=(s::TREE_PATH)><span class=(s::TREE_BRANCH)>"│   ├── "</span>(tree_icon(FileIcon::Html, s::TREE_ICON_FILE))"layout.html"</span>
                                        <span class=(s::TREE_NOTE)>""</span>
                                    </div>
                                    <div class=(s::TREE_LINE)>
                                        <span class=(s::TREE_PATH)><span class=(s::TREE_BRANCH)>"│   ├── "</span>(tree_icon(FileIcon::Folder, s::TREE_ICON_FOLDER))<strong class=(s::TREE_DIR)>"partials/"</strong></span>
                                        <span class=(s::TREE_NOTE)>""</span>
                                    </div>
                                    <div class=(s::TREE_LINE_BAD)>
                                        <span class=(s::TREE_PATH)><span class=(s::TREE_BRANCH)>"│   │   └── "</span>(tree_icon(FileIcon::Html, s::TREE_ICON_FILE))"edit_modal.html"</span>
                                        <span class=(s::TREE_NOTE)>"← HTML strings"</span>
                                    </div>
                                    <div class=(s::TREE_LINE)>
                                        <span class=(s::TREE_PATH)><span class=(s::TREE_BRANCH)>"│   └── "</span>(tree_icon(FileIcon::Folder, s::TREE_ICON_FOLDER))<strong class=(s::TREE_DIR)>"pages/"</strong></span>
                                        <span class=(s::TREE_NOTE)>""</span>
                                    </div>
                                    <div class=(s::TREE_LINE)>
                                        <span class=(s::TREE_PATH)><span class=(s::TREE_BRANCH)>"│       └── "</span>(tree_icon(FileIcon::Html, s::TREE_ICON_FILE))"thread.html"</span>
                                        <span class=(s::TREE_NOTE)>""</span>
                                    </div>
                                    <div class=(s::TREE_LINE)>
                                        <span class=(s::TREE_PATH)><span class=(s::TREE_BRANCH)>"├── "</span>(tree_icon(FileIcon::Folder, s::TREE_ICON_FOLDER))<strong class=(s::TREE_DIR)>"static/"</strong></span>
                                        <span class=(s::TREE_NOTE)>""</span>
                                    </div>
                                    <div class=(s::TREE_LINE)>
                                        <span class=(s::TREE_PATH)><span class=(s::TREE_BRANCH)>"│   ├── "</span>(tree_icon(FileIcon::Folder, s::TREE_ICON_FOLDER))<strong class=(s::TREE_DIR)>"css/"</strong></span>
                                        <span class=(s::TREE_NOTE)>""</span>
                                    </div>
                                    <div class=(s::TREE_LINE_BAD)>
                                        <span class=(s::TREE_PATH)><span class=(s::TREE_BRANCH)>"│   │   └── "</span>(tree_icon(FileIcon::Css, s::TREE_ICON_FILE))"app.css"</span>
                                        <span class=(s::TREE_NOTE)>"← 6,000+ lines global"</span>
                                    </div>
                                    <div class=(s::TREE_LINE)>
                                        <span class=(s::TREE_PATH)><span class=(s::TREE_BRANCH)>"│   └── "</span>(tree_icon(FileIcon::Folder, s::TREE_ICON_FOLDER))<strong class=(s::TREE_DIR)>"js/"</strong></span>
                                        <span class=(s::TREE_NOTE)>""</span>
                                    </div>
                                    <div class=(s::TREE_LINE_BAD)>
                                        <span class=(s::TREE_PATH)><span class=(s::TREE_BRANCH)>"│       └── "</span>(tree_icon(FileIcon::Js, s::TREE_ICON_FILE))"app.js"</span>
                                        <span class=(s::TREE_NOTE)>"← global click + afterSwap"</span>
                                    </div>
                                    <div class=(s::TREE_LINE)>
                                        <span class=(s::TREE_PATH)><span class=(s::TREE_BRANCH)>"└── "</span>(tree_icon(FileIcon::Folder, s::TREE_ICON_FOLDER))<strong class=(s::TREE_DIR)>"src/"</strong></span>
                                        <span class=(s::TREE_NOTE)>""</span>
                                    </div>
                                    <div class=(s::TREE_LINE)>
                                        <span class=(s::TREE_PATH)><span class=(s::TREE_BRANCH)>"    └── "</span>(tree_icon(FileIcon::Folder, s::TREE_ICON_FOLDER))<strong class=(s::TREE_DIR)>"web/"</strong></span>
                                        <span class=(s::TREE_NOTE)>""</span>
                                    </div>
                                    <div class=(s::TREE_LINE)>
                                        <span class=(s::TREE_PATH)><span class=(s::TREE_BRANCH)>"        └── "</span>(tree_icon(FileIcon::Rust, s::TREE_ICON_FILE))"handlers.rs"</span>
                                        <span class=(s::TREE_NOTE)>""</span>
                                    </div>
                                </div>
                                <div class=(s::TREE_FOOT_BAD)>"3 distant folders touched to edit or delete one modal."</div>
                            </div>

                            <div class=(s::TREE_PANEL)>
                                <div class=(s::TREE_HEAD_GOOD)>"EXPLORER · CHAMFER COMPONENT WORKSPACE"</div>
                                <div class=(s::TREE_BODY)>
                                    <div class=(s::TREE_LINE)>
                                        <span class=(s::TREE_PATH)>(tree_icon(FileIcon::Folder, s::TREE_ICON_FOLDER))<strong class=(s::TREE_DIR)>"my-rust-app/"</strong></span>
                                        <span class=(s::TREE_NOTE)>""</span>
                                    </div>
                                    <div class=(s::TREE_LINE)>
                                        <span class=(s::TREE_PATH)><span class=(s::TREE_BRANCH)>"├── "</span>(tree_icon(FileIcon::Rust, s::TREE_ICON_FILE))"build.rs"</span>
                                        <span class=(s::TREE_NOTE)>"← runs chamfer at cargo build"</span>
                                    </div>
                                    <div class=(s::TREE_LINE)>
                                        <span class=(s::TREE_PATH)><span class=(s::TREE_BRANCH)>"├── "</span>(tree_icon(FileIcon::Folder, s::TREE_ICON_FOLDER))<strong class=(s::TREE_DIR)>"static/"</strong></span>
                                        <span class=(s::TREE_NOTE)>""</span>
                                    </div>
                                    <div class=(s::TREE_LINE)>
                                        <span class=(s::TREE_PATH)><span class=(s::TREE_BRANCH)>"│   └── "</span>(tree_icon(FileIcon::Css, s::TREE_ICON_FILE))"tokens.css"</span>
                                        <span class=(s::TREE_NOTE)>"← single source of tokens"</span>
                                    </div>
                                    <div class=(s::TREE_LINE)>
                                        <span class=(s::TREE_PATH)><span class=(s::TREE_BRANCH)>"├── "</span>(tree_icon(FileIcon::Folder, s::TREE_ICON_FOLDER))<strong class=(s::TREE_DIR)>"src/"</strong></span>
                                        <span class=(s::TREE_NOTE)>""</span>
                                    </div>
                                    <div class=(s::TREE_LINE)>
                                        <span class=(s::TREE_PATH)><span class=(s::TREE_BRANCH)>"│   ├── "</span>(tree_icon(FileIcon::Folder, s::TREE_ICON_FOLDER))<strong class=(s::TREE_DIR)>"components/"</strong></span>
                                        <span class=(s::TREE_NOTE)>""</span>
                                    </div>
                                    <div class=(s::TREE_LINE_GOOD)>
                                        <span class=(s::TREE_PATH)><span class=(s::TREE_BRANCH)>"│   │   ├── "</span>(tree_icon(FileIcon::Folder, s::TREE_ICON_FOLDER))<strong class=(s::TREE_DIR)>"dialog/"</strong></span>
                                        <span class=(s::TREE_NOTE)>"← 1 folder owns the widget"</span>
                                    </div>
                                    <div class=(s::TREE_LINE_GOOD)>
                                        <span class=(s::TREE_PATH)><span class=(s::TREE_BRANCH)>"│   │   │   ├── "</span>(tree_icon(FileIcon::Rust, s::TREE_ICON_FILE))"dialog.rs"</span>
                                        <span class=(s::TREE_NOTE)>"← typed hypertext markup"</span>
                                    </div>
                                    <div class=(s::TREE_LINE_GOOD)>
                                        <span class=(s::TREE_PATH)><span class=(s::TREE_BRANCH)>"│   │   │   ├── "</span>(tree_icon(FileIcon::Css, s::TREE_ICON_FILE))"dialog.module.css"</span>
                                        <span class=(s::TREE_NOTE)>"← hashed + token-checked"</span>
                                    </div>
                                    <div class=(s::TREE_LINE_GOOD)>
                                        <span class=(s::TREE_PATH)><span class=(s::TREE_BRANCH)>"│   │   │   └── "</span>(tree_icon(FileIcon::Js, s::TREE_ICON_FILE))"dialog.client.js"</span>
                                        <span class=(s::TREE_NOTE)>"← Light-DOM Custom Element"</span>
                                    </div>
                                    <div class=(s::TREE_LINE)>
                                        <span class=(s::TREE_PATH)><span class=(s::TREE_BRANCH)>"│   │   └── "</span>(tree_icon(FileIcon::Folder, s::TREE_ICON_FOLDER))<strong class=(s::TREE_DIR)>"tabs/"</strong></span>
                                        <span class=(s::TREE_NOTE)>""</span>
                                    </div>
                                    <div class=(s::TREE_LINE)>
                                        <span class=(s::TREE_PATH)><span class=(s::TREE_BRANCH)>"│   │       ├── "</span>(tree_icon(FileIcon::Rust, s::TREE_ICON_FILE))"tabs.rs"</span>
                                        <span class=(s::TREE_NOTE)>""</span>
                                    </div>
                                    <div class=(s::TREE_LINE)>
                                        <span class=(s::TREE_PATH)><span class=(s::TREE_BRANCH)>"│   │       ├── "</span>(tree_icon(FileIcon::Css, s::TREE_ICON_FILE))"tabs.module.css"</span>
                                        <span class=(s::TREE_NOTE)>""</span>
                                    </div>
                                    <div class=(s::TREE_LINE)>
                                        <span class=(s::TREE_PATH)><span class=(s::TREE_BRANCH)>"│   │       └── "</span>(tree_icon(FileIcon::Js, s::TREE_ICON_FILE))"tabs.client.js"</span>
                                        <span class=(s::TREE_NOTE)>""</span>
                                    </div>
                                    <div class=(s::TREE_LINE)>
                                        <span class=(s::TREE_PATH)><span class=(s::TREE_BRANCH)>"│   └── "</span>(tree_icon(FileIcon::Folder, s::TREE_ICON_FOLDER))<strong class=(s::TREE_DIR)>"web/"</strong></span>
                                        <span class=(s::TREE_NOTE)>""</span>
                                    </div>
                                    <div class=(s::TREE_LINE)>
                                        <span class=(s::TREE_PATH)><span class=(s::TREE_BRANCH)>"│       └── "</span>(tree_icon(FileIcon::Rust, s::TREE_ICON_FILE))"handlers.rs"</span>
                                        <span class=(s::TREE_NOTE)>""</span>
                                    </div>
                                    <div class=(s::TREE_LINE)>
                                        <span class=(s::TREE_PATH)><span class=(s::TREE_BRANCH)>"└── "</span>(tree_icon(FileIcon::Toml, s::TREE_ICON_FILE))"Cargo.toml"</span>
                                        <span class=(s::TREE_NOTE)>"← zero package.json / node_modules"</span>
                                    </div>
                                </div>
                                <div class=(s::TREE_FOOT_GOOD)>"Delete dialog/ and its HTML, CSS, and JS vanish cleanly."</div>
                            </div>
                        </div>

                        <div class=(s::HOOK_CALLOUT)>
                            <span class=(s::HOOK_BADGE)>"LOCALITY OF BEHAVIOR"</span>
                            <div class=(s::HOOK_COPY)>
                                <strong>"Delete one folder, delete the feature—ideal for AI coding agents."</strong>
                                <p>"When HTML, scoped CSS, and Light-DOM JS live in one directory, a single feature fits in a tiny context window. Agents cannot hallucinate client state machines or leave orphaned stylesheet rules behind—Cargo rejects drift at compile time."</p>
                            </div>
                        </div>
                    </section>

                    <section id="spa-vs-ssr" class=(s::SECTION)>
                        <div class=(s::SECTION_HEAD)>
                            <span class=(s::EYEBROW)>"03 · SPA vs SSR"</span>
                            <h2 class=(s::H2)>"SPA vs SSR vs content sites: why you don't always want React or Vue"</h2>
                            <p class=(s::SECTION_LEAD)>
                                "Not every web project needs a client-side application framework. Compare the three real options before defaulting to React or Vue:"
                            </p>
                        </div>

                        <div class=(s::ARCH_GRID)>
                            <article class=(s::ARCH_CARD)>
                                <span class=(s::ARCH_TAG)>"OPTION A · CLIENT SPA"</span>
                                <h3 class=(s::ARCH_TITLE)>"React / Vue CSR"</h3>
                                <p class=(s::ARCH_BODY)>"Great for thick client apps behind a login—editors, spreadsheets, canvases, offline tools—where SSR and SEO do not matter."</p>
                            </article>
                            <article class=(s::ARCH_CARD)>
                                <span class=(s::ARCH_TAG)>"OPTION B · SSR-BOLTED SPA"</span>
                                <h3 class=(s::ARCH_TITLE)>"Next.js / Nuxt"</h3>
                                <p class=(s::ARCH_BODY)>"Adds a Node server, duplicate JSON serialization, 150–300 KB JS download, and "<a href="/guides/compare#src-2" class=(s::CITE_PHRASE)>"a 2nd hydration pass on mobile CPUs"</a>" just to get SEO on a content site."</p>
                            </article>
                            <article class=(s::ARCH_CARD_WIN)>
                                <span class=(s::ARCH_TAG_WIN)>"OPTION C · SERVER-FIRST"</span>
                                <h3 class=(s::ARCH_TITLE)>"Chamfer + hypertext"</h3>
                                <p class=(s::ARCH_BODY)>"Sends "<a href="/guides/compare#src-3" class=(s::CITE_PHRASE)>"final HTML once with zero hydration"</a>"—giving forums, docs, portals, and CRUD apps React/Vue-style components at native Rust speed."</p>
                            </article>
                        </div>

                        (SsrSequenceDiagram)

                        <div class=(s::WIRE_PROOF_GRID)>
                            <div class=(s::CODE_CARD)>
                                <div class=(s::CODE_CARD_HEAD)>"dialog.rs + dialog.module.css · what you write"</div>
                                <pre class=(s::CODE_PRE)><code>(Raw::dangerously_create(wire_source_html.as_str()))</code></pre>
                                <p class=(s::COOKBOOK_NOTE)>"Typed hypertext markup bound to a compile-time hashed CSS module constant."</p>
                            </div>
                            <div class=(s::CODE_CARD)>
                                <div class=(s::CODE_CARD_HEAD)>"view-source:/profile · what hits the browser (0 B JSON blob)"</div>
                                <pre class=(s::CODE_PRE)><code>(Raw::dangerously_create(wire_output_html.as_str()))</code></pre>
                                <p class=(s::COOKBOOK_NOTE)>"No <script type=\"application/json\"> hydration payload, no Flight stream, no double render."</p>
                            </div>
                        </div>
                    </section>

                    <section id="capabilities" class=(s::SECTION)>
                        <div class=(s::SECTION_HEAD)>
                            <span class=(s::EYEBROW)>"04 · Built-in Capabilities"</span>
                            <h2 class=(s::H2)>"Built-in superpowers you don't have to wire yourself"</h2>
                            <p class=(s::SECTION_LEAD)>
                                "Beyond scoped CSS and Light-DOM Custom Elements, Chamfer ships practical production guardrails directly inside Cargo—no Vite plugins, ESLint rules, or custom CI scripts required."
                            </p>
                        </div>

                        <div class=(s::FEATURE_GRID)>
                            <article class=(s::FEATURE_CARD)>
                                <span class=(s::FEATURE_NUM)>"CSS Pipeline"</span>
                                <h3 class=(s::FEATURE_TITLE)>"Browser targets & modern CSS"</h3>
                                <p class=(s::FEATURE_BODY)>"Write native & nesting, OKLCH colors, and range media queries (width <= 720px). Lightning CSS "<a href="/guides/compare#src-5" class=(s::CITE_PHRASE)>"lowers and vendor-prefixes for your configured Targets"</a>"—zero PostCSS."</p>
                                <a href="/guides/cookbook" class=(s::FEATURE_LINK)>"See recipes ›"</a>
                            </article>
                            <article class=(s::FEATURE_CARD)>
                                <span class=(s::FEATURE_NUM)>"Guardrails"</span>
                                <h3 class=(s::FEATURE_TITLE)>"KB budgets & typed tokens.rs"</h3>
                                <p class=(s::FEATURE_BODY)>"Set max_css_bytes and max_js_bytes to fail cargo build on silent bloat, and emit typed Rust constants for every token defined in tokens.css."</p>
                                <a href="#guardrails" class=(s::FEATURE_LINK)>"Try the rules ›"</a>
                            </article>
                            <article class=(s::FEATURE_CARD)>
                                <span class=(s::FEATURE_NUM)>"Scoping"</span>
                                <h3 class=(s::FEATURE_TITLE)>"Scoped @keyframes & orphan guards"</h3>
                                <p class=(s::FEATURE_BODY)>"Two modules can both define @keyframes fadeIn without colliding. Deleting modal.rs fails the build on leftover .module.css or .client.js; duplicate stems are rejected."</p>
                                <a href="/guides/authoring" class=(s::FEATURE_LINK)>"Authoring guide ›"</a>
                            </article>
                            <article class=(s::FEATURE_CARD)>
                                <span class=(s::FEATURE_NUM)>"Iteration"</span>
                                <h3 class=(s::FEATURE_TITLE)>"Zero-recompile CSS & --dev hot-swap"</h3>
                                <p class=(s::FEATURE_BODY)>"Value-only edits leave styles.rs untouched on disk (~399 ms cargo check). Pass --dev to serve to hot-swap CSS in place without recompiling Rust."</p>
                                <a href="#deploy" class=(s::FEATURE_LINK)>"Deploy commands ›"</a>
                            </article>
                            <article class=(s::FEATURE_CARD)>
                                <span class=(s::FEATURE_NUM)>"AI Workflow"</span>
                                <h3 class=(s::FEATURE_TITLE)>"Built for AI coding agents"</h3>
                                <p class=(s::FEATURE_BODY)>"Style drift disappears when Cargo rejects unknown tokens, raw hex, !important, dead CSS classes, and eval() in under 400 ms before code review."</p>
                                <a href="/guides/testing" class=(s::FEATURE_LINK)>"Testing guide ›"</a>
                            </article>
                            <article class=(s::FEATURE_CARD)>
                                <span class=(s::FEATURE_NUM)>"Deploy"</span>
                                <h3 class=(s::FEATURE_TITLE)>"One binary, two deploy targets"</h3>
                                <p class=(s::FEATURE_BODY)>"Serve live Axum SSR with compression on a VPS or export a zero-JS-framework static folder for Cloudflare Pages in 0 ms from the same crate."</p>
                                <a href="/primitives" class=(s::FEATURE_LINK)>"35 primitives ›"</a>
                            </article>
                        </div>
                    </section>

                    <section id="guardrails" class=(s::SECTION)>
                        <div class=(s::SECTION_HEAD)>
                            <span class=(s::EYEBROW)>"05 · Compile-Time Guardrails"</span>
                            <h2 class=(s::H2)>"Design rules enforced by Cargo, not willpower"</h2>
                            <p class=(s::SECTION_LEAD)>
                                "Style guides drift the moment multiple people—or multiple AI coding agents—ship UI quickly. Moving nine core rules into the build-time AST compiler turns taste, budgets, and CSP discipline into hard compile checks. "
                                <a href="/guides/authoring" class=(s::INLINE_LINK)>"See the build pipeline diagram in the authoring guide →"</a>
                            </p>
                        </div>
                        (RuleSandbox)
                    </section>

                    <section id="benchmarks" class=(s::SECTION)>
                        <div class=(s::SECTION_HEAD)>
                            <span class=(s::EYEBROW)>"06 · Measured Benchmarks"</span>
                            <h2 class=(s::H2)>"Measured on a real production migration"</h2>
                            <p class=(s::SECTION_LEAD)>
                                "Numbers captured when migrating the first six core views and primitives of a production Rust web app off traditional server templates and a global stylesheet."
                            </p>
                        </div>
                        <div class=(s::TABLE_WRAP)>
                            <table class=(s::TABLE)>
                                <thead>
                                    <tr>
                                        <th>"Metric"</th>
                                        <th>"Chamfer component stack"</th>
                                        <th>"Previous global template stack"</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    <tr>
                                        <td>"CSS bundle (raw / zstd)"</td>
                                        <td class=(s::TD_WIN)>"9,999 B / 2,236 B "<span class=(s::DELTA_TAG)>"−94% zstd"</span></td>
                                        <td>"212,156 B / 40,548 B"</td>
                                    </tr>
                                    <tr>
                                        <td>"CSS value edit (cargo check)"</td>
                                        <td class=(s::TD_WIN)>"399 ms "<span class=(s::DELTA_TAG)>"0 rustc rebuilds"</span></td>
                                        <td>"Full template crate rebuild"</td>
                                    </tr>
                                    <tr>
                                        <td>"Client runtime (compressed)"</td>
                                        <td class=(s::TD_WIN)>"~18 KB (HTMX + Idiomorph + Custom Elements)"</td>
                                        <td>"793-line global script + plugins"</td>
                                    </tr>
                                    <tr>
                                        <td>"Node / npm / bundler deps"</td>
                                        <td class=(s::TD_WIN)>"0"</td>
                                        <td>"0 (no scoped CSS or JS)"</td>
                                    </tr>
                                    <tr>
                                        <td>"unsafe-eval / Shadow DOM"</td>
                                        <td class=(s::TD_WIN)>"0"</td>
                                        <td>"0"</td>
                                    </tr>
                                </tbody>
                            </table>
                        </div>
                        <p class=(s::BODY_SM)>
                            "Why it matters: the CSS payload dropped roughly 18× compressed because each page only ships rules belonging to real components. Editing a spacing or color value does not regenerate styles.rs, so Rust only repackages the CSS asset without recompiling downstream modules."
                        </p>
                    </section>

                    <section id="deploy" class=(s::SECTION)>
                        <div class=(s::SECTION_HEAD)>
                            <span class=(s::EYEBROW)>"07 · Deploy"</span>
                            <h2 class=(s::H2)>"One Rust binary: live server or 0 ms static export"</h2>
                            <p class=(s::SECTION_LEAD)>
                                "This very site runs identically as an Axum server on a VPS or as a static folder on Cloudflare Pages—no Astro, no Node, no separate build tool."
                            </p>
                        </div>
                        <div class=(s::DEPLOY_GRID)>
                            <div class=(s::DEPLOY_TERM)>
                                <div class=(s::DEPLOY_TERM_BAR)>
                                    <span>"Live dev server with CSS hot-swap"</span>
                                    (CopyButton {
                                        text: "chamfer-site serve --dev --bind 0.0.0.0:8796".into(),
                                        label: "Copy".into(),
                                        copied_label: "Copied".into(),
                                        button_class: Some(s::TERM_COPY_BTN.into()),
                                    })
                                </div>
                                <pre class=(s::DEPLOY_TERM_PRE)>
                                    <span class=(s::BENTO_PROMPT)>"$ "</span>"chamfer-site serve --dev --bind 0.0.0.0:8796\n"
                                    <span class=(s::BENTO_MUTED)>"chamfer-site listening on http://0.0.0.0:8796 (live CSS hot-swap enabled)"</span>
                                </pre>
                            </div>
                            <div class=(s::DEPLOY_TERM)>
                                <div class=(s::DEPLOY_TERM_BAR)>
                                    <span>"Static export (Cloudflare Pages)"</span>
                                    (CopyButton {
                                        text: "chamfer-site export dist".into(),
                                        label: "Copy".into(),
                                        copied_label: "Copied".into(),
                                        button_class: Some(s::TERM_COPY_BTN.into()),
                                    })
                                </div>
                                <pre class=(s::DEPLOY_TERM_PRE)>
                                    <span class=(s::BENTO_PROMPT)>"$ "</span>"chamfer-site export dist\n"
                                    <span class=(s::BENTO_MUTED)>"Exported static site to dist in 0.9 s\n  index.html, tokens.css, chamfer.<hash>.css/js, fonts/"</span>
                                </pre>
                            </div>
                        </div>
                        <p class=(s::BODY_SM)>
                            <a href="/guides/cookbook" class=(s::CITE_PHRASE)>"Compare single-binary Rust vs. Node/Vite Dockerfiles & CSS recipes →"</a>
                        </p>
                    </section>

                    <section id="compare" class=(s::SECTION)>
                        <div class=(s::SECTION_HEAD)>
                            <span class=(s::EYEBROW)>"08 · Honest Comparisons"</span>
                            <h2 class=(s::H2)>"Honest comparisons"</h2>
                            <p class=(s::SECTION_LEAD)>
                                "No single UI architecture wins every project. Chamfer is hypermedia-agnostic and fits best when the server owns your data and pages should ship as fast, cacheable HTML."
                            </p>
                        </div>

                        (StackQuadrantDiagram)

                        <div class=(s::TABLE_WRAP)>
                            <table class=(s::TABLE)>
                                <thead>
                                    <tr>
                                        <th>"Stack"</th>
                                        <th>"Where it shines"</th>
                                        <th>"Where Chamfer wins"</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    <tr>
                                        <td><strong>"Askama / Tera"</strong></td>
                                        <td>"Tiny 1–3 page Rust tools with minimal JS."</td>
                                        <td class=(s::TD_WIN)>"Typed Rust components, scoped CSS, ~399 ms CSS edits."</td>
                                    </tr>
                                    <tr>
                                        <td><strong>"Go + Templ"</strong></td>
                                        <td>"Shallow human learning curve and fast Go builds."</td>
                                        <td class=(s::TD_WIN)>"Stricter compiler for AI agents, full CSS Modules, no GC spikes."</td>
                                    </tr>
                                    <tr>
                                        <td><strong>"Phoenix LiveView"</strong></td>
                                        <td>"Collaborative real-time UIs on BEAM."</td>
                                        <td class=(s::TD_WIN)>"Stateless single render, CDN caching, 0 ms offline UI."</td>
                                    </tr>
                                    <tr>
                                        <td><strong>"Tailwind CSS v4"</strong></td>
                                        <td>"Rapid prototyping and utility ecosystems."</td>
                                        <td class=(s::TD_WIN)>"Configurable browser targets, typed class checks, pure Cargo."</td>
                                    </tr>
                                    <tr>
                                        <td><strong>"React / Next.js / Inertia"</strong></td>
                                        <td>"Thick client apps and rich JS widget ecosystems."</td>
                                        <td class=(s::TD_WIN)>"Zero hydration tax, zero Node SSR sidecar, one Rust binary."</td>
                                    </tr>
                                </tbody>
                            </table>
                        </div>

                        <p class=(s::BODY_SM)>
                            <a href="/guides/compare" class=(s::CITE_PHRASE)>"Read the full 12-stack matrix & 27 sources →"</a>
                            " · "
                            <a href="/guides/askama" class=(s::CITE_PHRASE)>"Askama reality check →"</a>
                        </p>
                    </section>

                    <section id="faq" class=(s::SECTION)>
                        <div class=(s::SECTION_HEAD)>
                            <span class=(s::EYEBROW)>"09 · FAQ"</span>
                            <h2 class=(s::H2)>"Frequently asked questions"</h2>
                        </div>
                        <div class=(s::FAQ_LIST)>
                            <details id="faq-htmx" class=(s::FAQ_ITEM)>
                                <summary class=(s::FAQ_SUMMARY)>
                                    <span>"Why do you pair this with HTMX + Idiomorph instead of Datastar? Does Chamfer require HTMX?"</span>
                                    <span class=(s::FAQ_CHEVRON) aria-hidden="true">"+"</span>
                                </summary>
                                <p class=(s::FAQ_BODY)>
                                    "No. Chamfer is hypermedia-agnostic—it only owns scoped CSS, design tokens, and Light-DOM Custom Elements. This showcase site ships zero HTMX and zero Datastar. Light-DOM Custom Elements mount cleanly after "<a href="/guides/compare#src-9" class=(s::CITE_PHRASE)>"HTMX/Idiomorph swaps"</a>", Datastar SSE patches, or plain links. Our reference app defaults to HTMX + Idiomorph because it preserves a "<a href="/guides/compare#src-7" class=(s::CITE_PHRASE)>"strict zero-eval CSP"</a>" on untrusted user HTML without "<a href="/guides/compare#src-6" class=(s::CITE_PHRASE)>"Datastar's nonce-based CSP Mode"</a>", keeps logic inside real .client.js files, and fits URL-driven cacheable pages."
                                </p>
                            </details>

                            <details id="faq-csp" class=(s::FAQ_ITEM)>
                                <summary class=(s::FAQ_SUMMARY)>
                                    <span>"How does Chamfer handle strict Content Security Policy (CSP) without 'unsafe-eval' or per-request nonces?"</span>
                                    <span class=(s::FAQ_CHEVRON) aria-hidden="true">"+"</span>
                                </summary>
                                <p class=(s::FAQ_BODY)>
                                    "Chamfer bundles every .client.js file into one static, content-hashed IIFE (chamfer.<hash>.js) and rejects eval( and new Function( at compile time. Pages run under script-src 'self' with "<a href="/guides/compare#src-9" class=(s::CITE_PHRASE)>"zero 'unsafe-eval', zero 'unsafe-inline', and zero per-request nonces"</a>", keeping HTML fully CDN-cacheable."
                                </p>
                            </details>

                            <details id="faq-designers" class=(s::FAQ_ITEM)>
                                <summary class=(s::FAQ_SUMMARY)>
                                    <span>"If markup lives in Rust (hypertext), won't non-Rust designers be locked out of editing HTML?"</span>
                                    <span class=(s::FAQ_CHEVRON) aria-hidden="true">"+"</span>
                                </summary>
                                <p class=(s::FAQ_BODY)>
                                    "In theory, yes—inline Rust macros eliminate standalone .html template files. In practice, tightly coupled 3-file template/CSS/JS repos are rarely safe for non-engineers to hand-edit anyway. With AI coding tools, the syntax barrier between Rust and HTML is effectively gone—and compiling in Rust catches far more real footguns (typos, dead CSS, unknown tokens, !important leaks) than unguarded HTML edits ever could."
                                </p>
                            </details>

                            <details id="faq-reload" class=(s::FAQ_ITEM)>
                                <summary class=(s::FAQ_SUMMARY)>
                                    <span>"Doesn't compiling templates and CSS in Rust ruin fast UI iteration?"</span>
                                    <span class=(s::FAQ_CHEVRON) aria-hidden="true">"+"</span>
                                </summary>
                                <p class=(s::FAQ_BODY)>
                                    "No. Editing CSS values without renaming classes leaves styles.rs untouched on disk, so cargo check only repackages the stylesheet (~399 ms). During active styling, serve --dev watches src/*.module.css and tokens.css, recompiles in-process via "<a href="/guides/compare#src-5" class=(s::CITE_PHRASE)>"Lightning CSS"</a>", and hot-swaps the stylesheet in the browser with zero rustc rebuild."
                                </p>
                            </details>

                            <details id="faq-when-not" class=(s::FAQ_ITEM)>
                                <summary class=(s::FAQ_SUMMARY)>
                                    <span>"When should I NOT use Chamfer and stick with React, Vue, or Rust WASM?"</span>
                                    <span class=(s::FAQ_CHEVRON) aria-hidden="true">"+"</span>
                                </summary>
                                <p class=(s::FAQ_BODY)>
                                    "Whenever you are building a thick client application behind a login where SSR and SEO do not matter: collaborative design canvases, spreadsheets, rich media editors, or offline-first local-state tools. Use Chamfer when the server owns the data and pages should render fast as clean HTML."
                                </p>
                            </details>
                        </div>
                        <p class=(s::BODY_SM)>
                            <a href="/guides/faq" class=(s::CITE_PHRASE)>"Read all 11 FAQs (CSS @scope, LiveView, Tailwind v4, stylance-rs) →"</a>
                        </p>
                    </section>

                    <section id="start" class=(s::START_SECTION)>
                        <h2 class=(s::START_TITLE)>"Start building with Chamfer."</h2>
                        <p class=(s::START_LEAD)>"Read the component authoring guide, explore all 35 accessible headless primitives, or add Chamfer to an existing Axum workspace."</p>
                        <div class=(s::INSTALL_ROW)>
                            <code class=(s::INSTALL_CMD)>"cargo add chamfer chamfer-ui"</code>
                            (CopyButton {
                                text: "cargo add chamfer chamfer-ui".into(),
                                label: "Copy".into(),
                                copied_label: "Copied".into(),
                                button_class: Some(s::COPY_BTN.into()),
                            })
                        </div>
                        <div class=(s::HERO_ACTIONS)>
                            <a href="/guides/authoring" class=(s::CTA_PRIMARY)>"Read the guides →"</a>
                            <a href="/primitives" class=(s::CTA_SECONDARY)>"Browse 35 primitives"</a>
                        </div>
                    </section>
                        </div>
                    </div>
                </main>

                <footer class=(s::FOOTER)>
                    <div class=(s::FOOTER_INNER)>
                        <div class=(s::FOOTER_GRID)>
                            <div class=(s::FOOTER_BRAND)>
                                <a href="#top" class=(s::WORDMARK)>
                                    (Raw::dangerously_create(CHAMFER_LOGO_SVG))
                                    <span>"Chamfer"</span>
                                </a>
                                <p class=(s::FOOTER_BRAND_TEXT)>"Zero-Node UI components for Rust servers. Scoped Lightning CSS, Light-DOM Custom Elements, and typed hypertext markup."</p>
                            </div>
                            <div class=(s::FOOTER_COL)>
                                <h3 class=(s::FOOTER_COL_TITLE)>"Learn"</h3>
                                <ul class=(s::FOOTER_COL_LINKS)>
                                    <li><a href="/guides/authoring">"Authoring guide"</a></li>
                                    <li><a href="/guides/cookbook">"CSS & build.rs cookbook"</a></li>
                                    <li><a href="/guides/compare">"Full stack comparison"</a></li>
                                    <li><a href="/primitives">"35 Primitives"</a></li>
                                    <li><a href="https://github.com/ceaseless-software/chamfer" target="_blank" rel="noopener noreferrer">"GitHub"</a></li>
                                    <li><a href="/llms.txt">"llms.txt"</a></li>
                                </ul>
                            </div>
                            <div class=(s::FOOTER_COL)>
                                <h3 class=(s::FOOTER_COL_TITLE)>"On this page"</h3>
                                <ul class=(s::FOOTER_COL_LINKS)>
                                    <li><a href="#playground">"Headless playground"</a></li>
                                    <li><a href="#why">"Why components"</a></li>
                                    <li><a href="#guardrails">"Compiler guardrails"</a></li>
                                    <li><a href="#benchmarks">"Benchmarks"</a></li>
                                    <li><a href="#deploy">"Deploy"</a></li>
                                </ul>
                            </div>
                            <div class=(s::FOOTER_COL)>
                                <h3 class=(s::FOOTER_COL_TITLE)>"Built with"</h3>
                                <ul class=(s::FOOTER_COL_LINKS)>
                                    <li><a href="/guides/compare#src-5">"Lightning CSS"</a></li>
                                    <li><a href="#spa-vs-ssr">"hypertext + Axum"</a></li>
                                    <li><a href="/guides/faq#faq-light-dom">"Light-DOM Custom Elements"</a></li>
                                </ul>
                            </div>
                        </div>
                        <div class=(s::FOOTER_META)>
                            <span>"Chamfer by Ceaseless Software — MIT OR Apache-2.0."</span>
                            <span>"Zero Node · Zero WASM · Pure Cargo."</span>
                        </div>
                    </div>
                </footer>
            </body>
        </html>
    }
    .render()
    .into_inner()
}
