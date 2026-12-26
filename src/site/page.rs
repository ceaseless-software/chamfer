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
        root_class: None,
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
        root_class: None,
    };

    let playground = SkinPlayground;

    rsx! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8" />
                <meta name="viewport" content="width=device-width, initial-scale=1" />
                <title>"css-kit — Zero-Node UI components for Rust servers"</title>
                <meta name="description" content="Organize Rust server UI around components instead of global file silos: Lightning CSS Modules, Light-DOM Custom Elements, and headless primitives." />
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
                            <a href="#why">"Why"</a>
                            <a href="#apps-vs-sites">"Apps vs Sites"</a>
                            <a href="#askama">"Askama"</a>
                            <a href="#playground">"Playground"</a>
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
                                "React and Vue shine for heavy client apps where SSR and SEO don't matter. For content sites—forums, docs, portals—they pay a steep JS hydration tax. css-kit brings their component model directly to plain Rust SSR: headless primitives, scoped Lightning CSS, and Light-DOM Custom Elements, with zero Node and zero WASM."
                            </p>
                            <div class=(s::HERO_ACTIONS)>
                                <a href="#playground" class=(s::CTA_PRIMARY)>"Try the headless playground"</a>
                                <a href="#why" class=(s::CTA_SECONDARY)>"See how the architecture differs"</a>
                            </div>
                        </div>
                        <div class=(s::CODE_CARD)>
                            (&anatomy_tabs)
                        </div>
                    </section>

                    <section id="why" class=(s::SECTION)>
                        <div class=(s::SECTION_HEAD)>
                            <h2 class=(s::H2)>"Why components won—and why Rust web hasn't caught up"</h2>
                            <p class=(s::SECTION_LEAD)>
                                "The breakthrough of React and Vue was not virtual DOMs. It was changing how we separate concerns: grouping code by what a widget does (a dialog, a tab bar, a composer) instead of by file type (all HTML in one place, all CSS in one giant stylesheet, all JS in one global script). Most Rust server apps still split code by technology, forcing you to either live with global sprawl or jump all the way to client-side WASM."
                            </p>
                        </div>

                        <div class=(s::DIAGRAM_GRID)>
                            <figure class=(s::DIAGRAM_CARD)>
                                <figcaption class=(s::DIAGRAM_TITLE)>"Organized by technology (traditional server templates)"</figcaption>
                                <p class=(s::DIAGRAM_DESC)>"One UI feature is scattered across three distant global silos. Touching one style risks breaking another page, and nobody dares delete old CSS or JS."</p>
                                <div class=(s::SILO_LIST)>
                                    <div class=(s::SILO_BOX)>
                                        <span class=(s::SILO_PATH)>"templates/page.html"</span>
                                        <span class=(s::SILO_NOTE)>"String class names like \"modal-box\" with no compiler check."</span>
                                    </div>
                                    <div class=(s::SILO_BOX)>
                                        <span class=(s::SILO_PATH)>"static/css/app.css (6,000+ lines)"</span>
                                        <span class=(s::SILO_NOTE)>"Global cascade. Specificity fights. Dead selectors stay forever."</span>
                                    </div>
                                    <div class=(s::SILO_BOX)>
                                        <span class=(s::SILO_PATH)>"static/js/app.js (800+ lines)"</span>
                                        <span class=(s::SILO_NOTE)>"Global click switch statements + manual htmx:afterSwap re-binding."</span>
                                    </div>
                                </div>
                                <p class=(s::DIAGRAM_VERDICT_BAD)>"Result: delete one widget and leftover CSS/JS silently rots behind it."</p>
                            </figure>

                            <figure class=(s::DIAGRAM_CARD_GOOD)>
                                <figcaption class=(s::DIAGRAM_TITLE)>"Organized by concern (css-kit component model)"</figcaption>
                                <p class=(s::DIAGRAM_DESC)>"Each widget owns its markup, scoped CSS, and Light-DOM behavior in one folder—just like a Vue SFC or React CSS Module—compiled directly by Cargo."</p>
                                <div class=(s::COMPONENT_STACK)>
                                    <div class=(s::COMPONENT_BOX)>
                                        <span class=(s::SILO_PATH)>"primitives/dialog/"</span>
                                        <div class=(s::FILE_ROW)>
                                            <span class=(s::FILE_CHIP)>"dialog.rs"</span>
                                            <span class=(s::FILE_CHIP)>"dialog.module.css"</span>
                                            <span class=(s::FILE_CHIP)>"dialog.client.js"</span>
                                        </div>
                                    </div>
                                    <div class=(s::COMPONENT_BOX)>
                                        <span class=(s::SILO_PATH)>"primitives/tabs/"</span>
                                        <div class=(s::FILE_ROW)>
                                            <span class=(s::FILE_CHIP)>"tabs.rs"</span>
                                            <span class=(s::FILE_CHIP)>"tabs.module.css"</span>
                                            <span class=(s::FILE_CHIP)>"tabs.client.js"</span>
                                        </div>
                                    </div>
                                    <div class=(s::ARROW_ROW) aria-hidden="true">"↓  cargo build (Lightning CSS + CSP JS bundler)"</div>
                                    <div class=(s::OUTPUT_ROW)>
                                        <span class=(s::OUT_CHIP)>"Typed Rust constants"</span>
                                        <span class=(s::OUT_CHIP)>"kit.<hash>.css"</span>
                                        <span class=(s::OUT_CHIP)>"kit.<hash>.js"</span>
                                    </div>
                                </div>
                                <p class=(s::DIAGRAM_VERDICT_GOOD)>"Result: delete one folder and the feature—HTML, CSS, and JS—is cleanly gone."</p>
                            </figure>
                        </div>
                    </section>

                    <section id="apps-vs-sites" class=(s::SECTION)>
                        <div class=(s::SECTION_HEAD)>
                            <h2 class=(s::H2)>"Apps vs content sites: why React, Vue, and Next.js are slower here"</h2>
                            <p class=(s::SECTION_LEAD)>
                                "Not every web project is a client-side app. Spreadsheets, design tools, and offline-first canvases genuinely need megabytes of client state and React or Vue. A forum, documentation site, or marketing portal does not: it is server-rendered text, links, and light interactivity where SSR, SEO, and raw load speed decide how fast it feels."
                            </p>
                        </div>

                        <div class=(s::PIPELINE_CARD)>
                            <div class=(s::PIPELINE_TRACK)>
                                <div class=(s::PIPELINE_LABEL_BAD)>"React / Vue / Next.js SSR"</div>
                                <div class=(s::PIPELINE_STEPS)>
                                    <span class=(s::PIPE_STEP)>"1. Server renders HTML + duplicate JSON payload"</span>
                                    <span class=(s::PIPE_ARROW) aria-hidden="true">"→"</span>
                                    <span class=(s::PIPE_STEP_BAD)>"2. Download 150–300 KB JS bundle"</span>
                                    <span class=(s::PIPE_ARROW) aria-hidden="true">"→"</span>
                                    <span class=(s::PIPE_STEP_BAD)>"3. Parse & execute framework runtime"</span>
                                    <span class=(s::PIPE_ARROW) aria-hidden="true">"→"</span>
                                    <span class=(s::PIPE_STEP_BAD)>"4. Hydrate DOM a 2nd time"</span>
                                    <span class=(s::PIPE_ARROW) aria-hidden="true">"→"</span>
                                    <span class=(s::PIPE_STEP)>"5. Interactive"</span>
                                </div>
                            </div>

                            <div class=(s::PIPELINE_TRACK)>
                                <div class=(s::PIPELINE_LABEL_GOOD)>"css-kit + hypertext Rust SSR"</div>
                                <div class=(s::PIPELINE_STEPS)>
                                    <span class=(s::PIPE_STEP_GOOD)>"1. Rust renders final HTML in µs"</span>
                                    <span class=(s::PIPE_ARROW) aria-hidden="true">"→"</span>
                                    <span class=(s::PIPE_STEP_GOOD)>"2. ~2–15 KB hashed CSS + tiny Light-DOM JS"</span>
                                    <span class=(s::PIPE_ARROW) aria-hidden="true">"→"</span>
                                    <span class=(s::PIPE_STEP_GOOD)>"3. Zero hydration pass"</span>
                                    <span class=(s::PIPE_ARROW) aria-hidden="true">"→"</span>
                                    <span class=(s::PIPE_STEP_GOOD)>"4. Interactive immediately"</span>
                                </div>
                            </div>
                        </div>

                        <ul class=(s::TAKEAWAYS)>
                            <li><strong>"No double-shipping data:"</strong>" JS frameworks with SSR send the rendered HTML so crawlers can read it, then serialize the same data again as JSON so the client can rebuild the same DOM in memory. css-kit sends the HTML once."</li>
                            <li><strong>"SEO and speed without tricks:"</strong>" Every URL returns complete, semantic HTML directly from Rust—ideal for search engines, slow mobile connections, and instant back/forward or Speculation Rules navigation."</li>
                            <li><strong>"Use the right tool for each job:"</strong>" Keep React or Vue for thick client apps that live behind a login and don't depend on SSR or SEO. Reach for css-kit when the server already owns the data and pages should load instantaneously."</li>
                        </ul>
                    </section>

                    <section id="askama" class=(s::SECTION)>
                        <div class=(s::SECTION_HEAD)>
                            <h2 class=(s::H2)>"If you use Askama today, here is what you're stuck doing"</h2>
                            <p class=(s::SECTION_LEAD)>
                                "Askama is the most popular Rust templating crate, and it looks appealing at first because it compiles Jinja templates into Rust. Once a site grows past a handful of pages, four structural limits show up fast."
                            </p>
                        </div>

                        <div class=(s::PITFALL_GRID)>
                            <article class=(s::PITFALL_CARD)>
                                <h3 class=(s::PITFALL_TITLE)>"1. Jinja macros instead of real Rust components"</h3>
                                <p class=(s::PITFALL_BODY)>"Composition relies on string-based {% macro %} blocks and {% include %} files instead of typed Rust structs, generics, and traits. Refactoring props or nesting children feels brittle compared to hypertext or React."</p>
                            </article>
                            <article class=(s::PITFALL_CARD)>
                                <h3 class=(s::PITFALL_TITLE)>"2. Zero CSS or JS ownership"</h3>
                                <p class=(s::PITFALL_BODY)>"Askama only emits HTML. Styling falls back to one global stylesheet with cascade leaks and !important overrides, while interactivity spills into global click listeners and manual htmx:afterSwap re-binding."</p>
                            </article>
                            <article class=(s::PITFALL_CARD)>
                                <h3 class=(s::PITFALL_TITLE)>"3. Stringly-typed classes and silent rot"</h3>
                                <p class=(s::PITFALL_BODY)>"Class names are plain strings inside HTML templates. Rename or delete a widget and neither rustc nor Askama tells you about orphaned CSS selectors, mistyped classes, or unknown design tokens."</p>
                            </article>
                            <article class=(s::PITFALL_CARD)>
                                <h3 class=(s::PITFALL_TITLE)>"4. The LLVM release-compile wall"</h3>
                                <p class=(s::PITFALL_BODY)>"Compiling 50–70 Askama templates generates giant monomorphized render code that can stall opt-level = 3 or lto = \"thin\" builds for 10–20+ minutes—often forcing teams to downgrade release crates to opt-level = 1."</p>
                            </article>
                        </div>

                        <div class=(s::COMPARE_CODE_GRID)>
                            <div class=(s::CODE_CARD)>
                                <div class=(s::CODE_CARD_HEAD_BAD)>"Askama / traditional MPA — 3 distant global files"</div>
                                <pre class=(s::CODE_PRE)><code>r#"<!-- templates/modals.html -->
<div class="modal-box" data-modal="edit">
  <button data-action="close-modal">×</button>
</div>

/* static/css/app.css (global scope) */
.modal-box { background: #1a2026 !important; }

// static/js/app.js (global listener)
document.addEventListener('click', (e) => {
  if (e.target.closest('[data-action="close-modal"]')) {
    // hope this still matches after a swap
  }
});
document.body.addEventListener('htmx:afterSwap', rebind);"#</code></pre>
                            </div>

                            <div class=(s::CODE_CARD)>
                                <div class=(s::CODE_CARD_HEAD_GOOD)>"css-kit + hypertext — 1 cohesive component"</div>
                                <pre class=(s::CODE_PRE)><code>r#"// dialog/dialog.rs (typed constant, zero typos)
<ck-dialog data-dialog-id=(id)>
  <dialog class=(s::DIALOG)>...</dialog>
</ck-dialog>

/* dialog/dialog.module.css (hashed + token-checked) */
.dialog { background: var(--demo-surface); }

// dialog/dialog.client.js (browser-native lifecycle)
class CkDialog extends HTMLElement {
  connectedCallback() { /* auto-runs on HTMX swap */ }
  disconnectedCallback() { this._ac.abort(); }
}
customElements.define('ck-dialog', CkDialog);"#</code></pre>
                            </div>
                        </div>

                        <ul class=(s::TAKEAWAYS)>
                            <li><strong>"No global listener soup:"</strong>" Custom Elements automatically call connectedCallback() when inserted—even after an HTMX or Idiomorph swap—and clean themselves up in disconnectedCallback()."</li>
                            <li><strong>"Zero specificity wars:"</strong>" css-kit hashes every class name (e.g. dialog_a1b2c3_dialog) and puts output inside @layer, so editing one component can never bleed into another."</li>
                            <li><strong>"No dead-code fear:"</strong>" Rust's #[deny(dead_code)] fails compilation the moment a CSS class in a module is no longer referenced in its paired .rs file."</li>
                        </ul>
                    </section>

                    <section id="playground" class=(s::SECTION)>
                        <div class=(s::SECTION_HEAD)>
                            <h2 class=(s::H2)>"Headless behavior, bring-your-own theme"</h2>
                            <p class=(s::SECTION_LEAD)>
                                "Every theme below renders the exact same HTML and Custom Elements—zero DOM swaps, zero JS re-renders. Click through Unstyled (raw browser HTML), Soft Rim · Nordic Mist (sans, top tabs), Editorial Serif (centered masthead, left tab rail), Terminal Mono (flipped header, bottom tmux bar), and Brutalist Zine (offset shadows, right tab rail). Arrow keys follow whichever orientation is active."
                            </p>
                        </div>
                        (&playground)
                    </section>

                    <section id="governance" class=(s::SECTION)>
                        <div class=(s::SECTION_HEAD)>
                            <h2 class=(s::H2)>"Design rules enforced by Cargo, not willpower"</h2>
                            <p class=(s::SECTION_LEAD)>
                                "Style guides drift the moment multiple people—or multiple AI coding agents—ship UI quickly. Moving six core rules into the build-time AST compiler turns taste and CSP discipline into hard compile checks."
                            </p>
                        </div>
                        <div class=(s::CODE_CARD)>
                            (&governance_tabs)
                        </div>
                    </section>

                    <section id="benchmarks" class=(s::SECTION)>
                        <div class=(s::SECTION_HEAD)>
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
                                        <th>"css-kit component stack"</th>
                                        <th>"Previous global template stack"</th>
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
                                        <td>"Full template crate rebuild"</td>
                                    </tr>
                                    <tr>
                                        <td>"Client runtime (compressed)"</td>
                                        <td>"~18 KB (HTMX + Idiomorph + Custom Elements)"</td>
                                        <td>"793-line global script + plugins"</td>
                                    </tr>
                                    <tr>
                                        <td>"Node / npm / bundler deps"</td>
                                        <td>"0"</td>
                                        <td>"0 (no scoped CSS or JS)"</td>
                                    </tr>
                                    <tr>
                                        <td>"unsafe-eval / Shadow DOM"</td>
                                        <td>"0"</td>
                                        <td>"0"</td>
                                    </tr>
                                </tbody>
                            </table>
                        </div>
                        <p class=(s::BODY_SM)>
                            "Why it matters: the CSS payload dropped roughly 18× compressed because each page only ships rules belonging to real components. Editing a spacing or color value does not regenerate styles.rs, so Rust only repackages the CSS asset without recompiling downstream modules."
                        </p>
                    </section>

                    <section id="compare" class=(s::SECTION)>
                        <div class=(s::SECTION_HEAD)>
                            <h2 class=(s::H2)>"Honest comparisons"</h2>
                            <p class=(s::SECTION_LEAD)>
                                "No single UI architecture wins every project. Here is where each popular alternative genuinely shines—and where css-kit wins instead."
                            </p>
                        </div>

                        <div class=(s::COMPARE_LIST)>
                            <article class=(s::COMPARE_ITEM)>
                                <h3 class=(s::COMPARE_TITLE)>"Askama / Tera / Maud + Global CSS"</h3>
                                <div class=(s::COMPARE_COLS)>
                                    <div>
                                        <p class=(s::COMPARE_LABEL)>"Where it shines"</p>
                                        <ul class=(s::BULLETS)>
                                            <li>"Dead-simple setup for tiny 1–3 page tools with almost no interactive JS."</li>
                                            <li>"Mature ecosystem and straightforward HTML authoring."</li>
                                        </ul>
                                    </div>
                                    <div>
                                        <p class=(s::COMPARE_LABEL_WIN)>"Where css-kit wins"</p>
                                        <ul class=(s::BULLETS)>
                                            <li>"Real typed Rust components (hypertext structs/traits) instead of Jinja macros and stringly-typed class names."</li>
                                            <li>"Eliminates global CSS specificity wars, bad tokens, and unused CSS via Cargo compile checks."</li>
                                            <li>"Avoids Askama's LLVM release-compile wall on 50–70 templates—CSS edits rebuild in ~399 ms without touching Rust."</li>
                                            <li>"Replaces global htmx:afterSwap listener spaghetti with self-cleaning Light-DOM Custom Elements."</li>
                                        </ul>
                                    </div>
                                </div>
                            </article>

                            <article class=(s::COMPARE_ITEM)>
                                <h3 class=(s::COMPARE_TITLE)>"Tailwind CSS"</h3>
                                <div class=(s::COMPARE_COLS)>
                                    <div>
                                        <p class=(s::COMPARE_LABEL)>"Where it shines"</p>
                                        <ul class=(s::BULLETS)>
                                            <li>"Unmatched speed for rapid prototyping and huge copy-paste ecosystems (shadcn, Basecoat)."</li>
                                            <li>"Colocates styling decisions right on the element without inventing class names."</li>
                                        </ul>
                                    </div>
                                    <div>
                                        <p class=(s::COMPARE_LABEL_WIN)>"Where css-kit wins"</p>
                                        <ul class=(s::BULLETS)>
                                            <li>"Zero Node, npm, or separate CSS watcher—everything builds inside Cargo."</li>
                                            <li>"Clean, readable HTML templates without 15-class utility strings on every div."</li>
                                            <li>"Enforces semantic design tokens and bans hardcoded colors or !important by AST check."</li>
                                        </ul>
                                    </div>
                                </div>
                            </article>

                            <article class=(s::COMPARE_ITEM)>
                                <h3 class=(s::COMPARE_TITLE)>"React / Vue / Next.js"</h3>
                                <div class=(s::COMPARE_COLS)>
                                    <div>
                                        <p class=(s::COMPARE_LABEL)>"Where it shines"</p>
                                        <ul class=(s::BULLETS)>
                                            <li>"Thick client apps where you don't need SSR or SEO: design tools, spreadsheets, offline-first canvases."</li>
                                            <li>"Unrivaled library ecosystem (rich editors, charting, complex drag-and-drop)."</li>
                                        </ul>
                                    </div>
                                    <div>
                                        <p class=(s::COMPARE_LABEL_WIN)>"Where css-kit wins"</p>
                                        <ul class=(s::BULLETS)>
                                            <li>"Dramatically faster on SSR/SEO content sites: skips the 150–300 KB JS download, duplicate JSON payload, and 2nd hydration pass."</li>
                                            <li>"One language, one repo, and one compiled binary—no Node server, duplicate JSON API, or type-sync layer."</li>
                                            <li>"Gives Rust teams Vue/React-style component boundaries without turning a forum or docs site into a JavaScript app."</li>
                                        </ul>
                                    </div>
                                </div>
                            </article>

                            <article class=(s::COMPARE_ITEM)>
                                <h3 class=(s::COMPARE_TITLE)>"Leptos / Dioxus (Rust WASM)"</h3>
                                <div class=(s::COMPARE_COLS)>
                                    <div>
                                        <p class=(s::COMPARE_LABEL)>"Where it shines"</p>
                                        <ul class=(s::BULLETS)>
                                            <li>"Great when you genuinely need heavy client-side Rust logic or offline reactivity."</li>
                                            <li>"Fine-grained signals in Rust without writing a line of JavaScript."</li>
                                        </ul>
                                    </div>
                                    <div>
                                        <p class=(s::COMPARE_LABEL_WIN)>"Where css-kit wins"</p>
                                        <ul class=(s::BULLETS)>
                                            <li>"Avoids 300 KB–2 MB WASM downloads and client hydration waterfalls on reading-heavy sites."</li>
                                            <li>"Uses standard browser primitives (<dialog>, Custom Elements, CSS vars) directly."</li>
                                            <li>"Pairs naturally with plain HTTP caching, Speculation Rules prefetch, and progressive enhancement."</li>
                                        </ul>
                                    </div>
                                </div>
                            </article>

                            <article class=(s::COMPARE_ITEM)>
                                <h3 class=(s::COMPARE_TITLE)>"Datastar"</h3>
                                <div class=(s::COMPARE_COLS)>
                                    <div>
                                        <p class=(s::COMPARE_LABEL)>"Where it shines"</p>
                                        <ul class=(s::BULLETS)>
                                            <li>"Very terse inline reactive signals combined with SSE morphing in one ~14 KB script."</li>
                                            <li>"Excellent fit for live multiplayer dashboards driven by continuous server push."</li>
                                        </ul>
                                    </div>
                                    <div>
                                        <p class=(s::COMPARE_LABEL_WIN)>"Where css-kit wins"</p>
                                        <ul class=(s::BULLETS)>
                                            <li>"Strict zero-eval CSP without nonce-stamping attribute expressions on untrusted user HTML."</li>
                                            <li>"Real .client.js syntax with proper stack traces instead of string expressions in HTML attributes."</li>
                                            <li>"Natural fit for URL-driven, cacheable pages instead of holding SSE streams open everywhere."</li>
                                        </ul>
                                    </div>
                                </div>
                            </article>
                        </div>
                    </section>

                    <section id="deploy" class=(s::SECTION)>
                        <div class=(s::SECTION_HEAD)>
                            <h2 class=(s::H2)>"One Rust binary: live server or 0 ms static export"</h2>
                            <p class=(s::SECTION_LEAD)>
                                "This very site runs identically as an Axum server on a VPS or as a static folder on Cloudflare Pages—no Astro, no Node, no separate build tool."
                            </p>
                        </div>
                        <div class=(s::DEPLOY_GRID)>
                            <div class=(s::CODE_CARD)>
                                <div class=(s::CODE_CARD_HEAD)>"Live server (Axum)"</div>
                                <pre class=(s::CODE_PRE)><code>"css-kit-site serve --bind 0.0.0.0:8796"</code></pre>
                            </div>
                            <div class=(s::CODE_CARD)>
                                <div class=(s::CODE_CARD_HEAD)>"Static export (Cloudflare Pages)"</div>
                                <pre class=(s::CODE_PRE)><code>"css-kit-site export dist\n# index.html, tokens.css, kit.<hash>.css/js, fonts/"</code></pre>
                            </div>
                        </div>
                    </section>

                    <section class=(s::SECTION)>
                        <div class=(s::SECTION_HEAD)>
                            <h2 class=(s::H2)>"Roadmap to publishing"</h2>
                        </div>
                        <ol class=(s::ROADMAP)>
                            <li><strong>"Battle-test on a full production app:"</strong>" migrate all remaining server templates to surface the real 20–25 primitives every Rust web app needs."</li>
                            <li><strong>"Publish css-kit on crates.io:"</strong>" release the standalone Lightning CSS + Light-DOM JS governance compiler crate."</li>
                            <li><strong>"Ship a copy-paste headless registry:"</strong>" publish unstyled .rs + .client.js primitives alongside optional starter themes such as Soft Rim · Nordic Mist."</li>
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
