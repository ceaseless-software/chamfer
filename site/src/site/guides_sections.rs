use crate::{
    site::{
        code_block::{highlight_code, HighlightTone},
        diagrams::StackQuadrantDiagram,
    },
    styles::page as s,
};
use hypertext::{prelude::*, Raw};

pub fn render_cookbook_guide() -> String {
    let recipe_nesting_html = highlight_code(
        r#".card {
  background: var(--surface);
  & .title { font-weight: 700; }
  &:hover { border-color: var(--border-strong); }
}

@media (width <= 720px) {
  .card { padding: var(--space-sm); }
}
/* Lowered by Lightning CSS for your Targets */"#,
        "css",
        &[3, 4, 7],
        HighlightTone::Neutral,
    );

    let recipe_oklch_html = highlight_code(
        r#"// static/tokens.css
// :root { --brand-accent: oklch(0.54 0.14 235); }

// Auto-generated OUT_DIR/tokens.rs — zero typos
use crate::tokens;
let accent = tokens::BRAND_ACCENT; // "--brand-accent"
// Lightning CSS lowers oklch() for older Targets"#,
        "rs",
        &[2, 6],
        HighlightTone::Neutral,
    );

    let recipe_keyframes_html = highlight_code(
        r#"@keyframes fadeIn {
  from { opacity: 0; translate: 0 var(--lift); }
  to   { opacity: 1; translate: 0 0; }
}

.toast {
  --lift: 6px; /* module-local token */
  animation: fadeIn 180ms ease;
}"#,
        "css",
        &[1, 7, 8],
        HighlightTone::Neutral,
    );

    let recipe_build_rs_html = highlight_code(
        r#"CompileConfig {
    src_dir: dir.join("src"),
    token_css_files: vec![dir.join("static/tokens.css")],
    out_css_path: out_dir.join("ui.bundle.css"),
    out_rs_path: out_dir.join("styles.rs"),
    out_tokens_rs_path: Some(out_dir.join("tokens.rs")),
    layer_name: Some("ui".into()),
    targets: chamfer::modern_targets(),
    max_css_bytes: Some(64 * 1024),
    ..Default::default()
}"#,
        "rs",
        &[6, 8, 9],
        HighlightTone::Neutral,
    );

    let docker_rust_html = highlight_code(
        r#"FROM rust:1.85-slim AS build
COPY . .
RUN cargo build --release --locked
FROM debian:bookworm-slim
COPY --from=build /app/target/release/server /server
CMD ["/server"]"#,
        "dockerfile",
        &[3, 5],
        HighlightTone::Neutral,
    );

    let docker_node_html = highlight_code(
        r#"FROM node:22-slim AS web
COPY package*.json ./
RUN npm ci && npm run build   # 400+ MB node_modules
FROM rust:1.85-slim AS api
RUN cargo build --release
# Ship two runtimes, two lockfiles, two containers"#,
        "dockerfile",
        &[3, 6],
        HighlightTone::Neutral,
    );

    let recipe_hypertext_html = highlight_code(
        r#"// 1. Boolean hidden=(false) emits hidden="false" (still hidden!)
// Use optional data-* attributes (+ &[data-collapsed] { display: none; }) or @if
<div data-collapsed=[is_closed.then_some("")]> ... </div>

// 2. Inline <svg> isn't a built-in hypertext element macro
// Embed trusted static icons with Raw::dangerously_create(...)
(Raw::dangerously_create(ICON_SVG))"#,
        "rs",
        &[3, 7],
        HighlightTone::Neutral,
    );

    let recipe_workflow_html = highlight_code(
        r#"// Bump max_css_bytes intentionally as major feature areas land
max_css_bytes: Some(195_000), // e.g. 165 KB -> 175 KB -> 195 KB

// Tip: outside `serve --dev`, editing *.module.css rebuilds the UI crate (~3-5s).
// Prototype rapid visual variations in a standalone HTML file using tokens.css
// before porting into typed Rust components."#,
        "rs",
        &[2],
        HighlightTone::Neutral,
    );

    rsx! {
        <article id="cookbook" class=(s::GUIDE_ARTICLE)>
            <div class=(s::SECTION_HEAD)>
                <span class=(s::EYEBROW)>"Cookbook & Modern CSS"</span>
                <h1 class=(s::H2)>"Modern CSS & Chamfer recipes"</h1>
                <p class=(s::SECTION_LEAD)>
                    "Concrete patterns you can copy into any .module.css file or build.rs—Lightning CSS handles lowering, minification, and scoping at compile time with zero PostCSS."
                </p>
            </div>

            <div class=(s::COOKBOOK_GRID)>
                <div class=(s::CODE_CARD)>
                    <div class=(s::CODE_CARD_HEAD)>"& nesting & range media queries · card.module.css"</div>
                    <pre class=(s::CODE_PRE)><code>(Raw::dangerously_create(recipe_nesting_html.as_str()))</code></pre>
                    <p class=(s::COOKBOOK_NOTE)>"Flattens & selectors and lowers width <= 720px to max-width: 720px automatically for older browsers."</p>
                </div>

                <div class=(s::CODE_CARD)>
                    <div class=(s::CODE_CARD_HEAD)>"OKLCH & typed tokens.rs · tokens.css → badge.rs"</div>
                    <pre class=(s::CODE_PRE)><code>(Raw::dangerously_create(recipe_oklch_html.as_str()))</code></pre>
                    <p class=(s::COOKBOOK_NOTE)>"Emits typed Rust constants for every token and lowers oklch() when targeting older browsers."</p>
                </div>

                <div class=(s::CODE_CARD)>
                    <div class=(s::CODE_CARD_HEAD)>"Scoped @keyframes & local tokens · toast.module.css"</div>
                    <pre class=(s::CODE_PRE)><code>(Raw::dangerously_create(recipe_keyframes_html.as_str()))</code></pre>
                    <p class=(s::COOKBOOK_NOTE)>"Hashes fadeIn per module so two components never collide; module-local --lift passes guardrails cleanly."</p>
                </div>

                <div class=(s::CODE_CARD)>
                    <div class=(s::CODE_CARD_HEAD)>"Targets, tokens.rs & KB budgets · build.rs"</div>
                    <pre class=(s::CODE_PRE)><code>(Raw::dangerously_create(recipe_build_rs_html.as_str()))</code></pre>
                    <p class=(s::COOKBOOK_NOTE)>"Fails cargo build when CSS or JS exceeds your byte ceiling and keeps styles.rs untouched on value-only edits."</p>
                </div>

                <div class=(s::CODE_CARD)>
                    <div class=(s::CODE_CARD_HEAD)>"hypertext rsx! gotchas · hidden & inline <svg>"</div>
                    <pre class=(s::CODE_PRE)><code>(Raw::dangerously_create(recipe_hypertext_html.as_str()))</code></pre>
                    <p class=(s::COOKBOOK_NOTE)>"Avoid hidden=(bool) (it renders literal \"false\", which browsers treat as hidden) and render trusted static SVGs via Raw::dangerously_create."</p>
                </div>

                <div class=(s::CODE_CARD)>
                    <div class=(s::CODE_CARD_HEAD)>"Iteration workflow & max_css_bytes · build.rs"</div>
                    <pre class=(s::CODE_PRE)><code>(Raw::dangerously_create(recipe_workflow_html.as_str()))</code></pre>
                    <p class=(s::COOKBOOK_NOTE)>"max_css_bytes keeps bloat visible—bump it deliberately as features grow, and sketch fast visual tweaks in plain HTML with tokens.css first."</p>
                </div>
            </div>

            <div class=(s::HOOK_CALLOUT)>
                <span class=(s::HOOK_BADGE)>"ZERO NODE_MODULES"</span>
                <div class=(s::HOOK_COPY)>
                    <strong>"Zero node_modules in your repo, CI, or Docker image."</strong>
                    <p>"Compare a single-binary Rust Dockerfile against shipping Node, npm, and a separate frontend build stage just to render scoped CSS."</p>
                </div>
            </div>

            <div class=(s::DEPLOY_GRID)>
                <div class=(s::CODE_CARD)>
                    <div class=(s::CODE_CARD_HEAD_GOOD)>"Dockerfile · Chamfer (1 runtime, 1 lockfile)"</div>
                    <pre class=(s::CODE_PRE)><code>(Raw::dangerously_create(docker_rust_html.as_str()))</code></pre>
                </div>
                <div class=(s::CODE_CARD)>
                    <div class=(s::CODE_CARD_HEAD_BAD)>"Dockerfile · Rust API + Node/Vite frontend"</div>
                    <pre class=(s::CODE_PRE)><code>(Raw::dangerously_create(docker_node_html.as_str()))</code></pre>
                </div>
            </div>

            <p class=(s::BODY_SM)>
                <a href="/guides/authoring" class=(s::CITE_PHRASE)>"Build your own Chamfer component →"</a>
                " · "
                <a href="/guides/testing" class=(s::CITE_PHRASE)>"Component testing (Rust + Playwright) →"</a>
            </p>
        </article>
    }
    .render()
    .into_inner()
}

pub fn render_askama_guide() -> String {
    let bento_jinja_html = highlight_code(
        r#"{% macro btn(label, kind, extra) %}
  {% include "partials/icon.html" %}
  <button class="btn {{ kind }} {{ extra }}">
    {{ label }}
  </button>
{% endmacro %}"#,
        "html",
        &[1, 2, 3],
        HighlightTone::Neutral,
    );

    let bento_rust_html = highlight_code(
        r#"pub struct Button {
    pub label: String,
    pub variant: Variant,
}
// Checked by rustc: exhaustive variants"#,
        "rs",
        &[1, 3],
        HighlightTone::Neutral,
    );

    let bento_global_css_html = highlight_code(
        r#"/* static/app.css — line 4,812 */
.modal-wrap .header .btn {
  color: #1e4d6b !important;
}"#,
        "css",
        &[2, 3],
        HighlightTone::Neutral,
    );

    let bento_global_js_html = highlight_code(
        r#"// static/app.js — line 792
document.body.addEventListener(
  'htmx:afterSwap', rebindAll
);"#,
        "js",
        &[2, 3],
        HighlightTone::Neutral,
    );

    let bento_typo_html = highlight_code(
        r#"<button class="btn-primry legacy-card-v2">
  Save changes
</button>"#,
        "html",
        &[1],
        HighlightTone::Neutral,
    );

    let before_modal_html = highlight_code(
        r#"<!-- templates/modals.html -->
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
document.body.addEventListener('htmx:afterSwap', rebind);"#,
        "js",
        &[2, 7, 15],
        HighlightTone::Neutral,
    );

    let after_modal_html = highlight_code(
        r#"// dialog/dialog.rs (typed constant, zero typos)
<ch-dialog data-dialog-id=(id)>
  <dialog class=(s::DIALOG)>...</dialog>
</ch-dialog>

/* dialog/dialog.module.css (hashed + token-checked) */
.dialog { background: var(--demo-surface); }

// dialog/dialog.client.js (browser-native lifecycle)
class ChDialog extends HTMLElement {
  connectedCallback() { /* auto-runs on HTMX swap */ }
  disconnectedCallback() { this._ac.abort(); }
}
customElements.define('ch-dialog', ChDialog);"#,
        "js",
        &[3, 7, 11],
        HighlightTone::Neutral,
    );

    rsx! {
        <article id="askama" class=(s::GUIDE_ARTICLE)>
            <div class=(s::SECTION_HEAD)>
                <span class=(s::EYEBROW)>"Askama Reality Check"</span>
                <h1 class=(s::H2)>"If you use Askama today, here is what you're stuck doing"</h1>
                <p class=(s::SECTION_LEAD)>
                    "Askama is the most popular Rust templating crate, and it looks appealing at first because it compiles Jinja templates into Rust. Once a site grows past a handful of pages, four structural limits show up fast."
                </p>
            </div>

            <div class=(s::ASKAMA_BENTO)>
                <article class=(s::BENTO_WIDE)>
                    <div class=(s::BENTO_HEAD)>
                        <span class=(s::BENTO_NUM)>"01"</span>
                        <h3 class=(s::BENTO_TITLE)>"Jinja macros instead of real Rust components"</h3>
                    </div>
                    <p class=(s::BENTO_BODY)>"Composition relies on string-based {% macro %} blocks and {% include %} files instead of typed Rust structs, generics, and traits. Refactoring props feels brittle compared to hypertext or React."</p>
                    <div class=(s::BENTO_PAIR)>
                        <div class=(s::BENTO_CODE)>
                            <div class=(s::BENTO_CODE_BAR_BAD)>"macros/btn.html · Askama"</div>
                            <pre class=(s::CODE_PRE)><code>(Raw::dangerously_create(bento_jinja_html.as_str()))</code></pre>
                        </div>
                        <div class=(s::BENTO_CODE)>
                            <div class=(s::BENTO_CODE_BAR_GOOD)>"button.rs · Chamfer"</div>
                            <pre class=(s::CODE_PRE)><code>(Raw::dangerously_create(bento_rust_html.as_str()))</code></pre>
                        </div>
                    </div>
                </article>

                <article class=(s::BENTO_NARROW)>
                    <div class=(s::BENTO_HEAD)>
                        <span class=(s::BENTO_NUM)>"02"</span>
                        <h3 class=(s::BENTO_TITLE)>"Zero CSS or JS ownership"</h3>
                    </div>
                    <p class=(s::BENTO_BODY)>"Askama only emits HTML. Styling falls into one giant global stylesheet, while JS leaks into global listeners."</p>
                    <div class=(s::BENTO_STACK)>
                        <div class=(s::BENTO_CODE)>
                            <div class=(s::BENTO_CODE_BAR_BAD)>"static/app.css · global cascade"</div>
                            <pre class=(s::CODE_PRE)><code>(Raw::dangerously_create(bento_global_css_html.as_str()))</code></pre>
                        </div>
                        <div class=(s::BENTO_CODE)>
                            <div class=(s::BENTO_CODE_BAR_BAD)>"static/app.js · global rebind"</div>
                            <pre class=(s::CODE_PRE)><code>(Raw::dangerously_create(bento_global_js_html.as_str()))</code></pre>
                        </div>
                    </div>
                </article>

                <article class=(s::BENTO_NARROW)>
                    <div class=(s::BENTO_HEAD)>
                        <span class=(s::BENTO_NUM)>"03"</span>
                        <h3 class=(s::BENTO_TITLE)>"Stringly-typed classes and silent rot"</h3>
                    </div>
                    <p class=(s::BENTO_BODY)>"Class names are raw strings. Rename a widget and neither rustc nor Askama flags orphaned selectors or typos."</p>
                    <div class=(s::BENTO_CODE)>
                        <div class=(s::BENTO_CODE_BAR_BAD)>"templates/card.html · typo passes build"</div>
                        <pre class=(s::CODE_PRE)><code>(Raw::dangerously_create(bento_typo_html.as_str()))</code></pre>
                    </div>
                    <div class=(s::BENTO_ROT_METER)>
                        <span class=(s::BENTO_ROT_BADGE)>"0 compiler errors"</span>
                        <span class=(s::BENTO_ROT_TEXT)>"1,900+ unused CSS lines ship silently"</span>
                    </div>
                </article>

                <article class=(s::BENTO_WIDE)>
                    <div class=(s::BENTO_HEAD)>
                        <span class=(s::BENTO_NUM)>"04"</span>
                        <h3 class=(s::BENTO_TITLE)>"The LLVM release-compile wall"</h3>
                    </div>
                    <p class=(s::BENTO_BODY)>"Compiling 50–70 Askama templates generates giant monomorphized render code that can "<a href="/guides/compare#src-4" class=(s::CITE_PHRASE)>"stall opt-level = 3 or lto = \"thin\" builds for 10–20+ minutes"</a>"—forcing teams to downgrade release crates to opt-level = 1."</p>
                    <div class=(s::BENTO_TERM)>
                        <div class=(s::BENTO_TERM_BAR)>
                            <span>"terminal · release profile"</span>
                            <span class=(s::BENTO_TERM_TAG)>"stalled"</span>
                        </div>
                        <pre class=(s::BENTO_TERM_PRE)><code><span class=(s::BENTO_PROMPT)>"$ "</span>"cargo build --release
"<span class=(s::BENTO_MUTED)>"   Compiling app v0.1.0 (57 Askama templates)
"</span><span class=(s::BENTO_WARN)>"   LLVM opt-level=3 optimizing monomorphized render()... 14m 22s"</span></code></pre>
                    </div>
                    <div class=(s::BENTO_BARS) aria-label="Build time comparison">
                        <div class=(s::BAR_ROW)>
                            <span class=(s::BAR_LABEL)>"Askama release build"</span>
                            <div class=(s::BAR_TRACK)><div class=(s::BAR_FILL_BAD)></div></div>
                            <span class=(s::BAR_VAL)>"10–20+ min"</span>
                        </div>
                        <div class=(s::BAR_ROW)>
                            <span class=(s::BAR_LABEL)>"Chamfer CSS edit"</span>
                            <div class=(s::BAR_TRACK)><div class=(s::BAR_FILL_GOOD)></div></div>
                            <span class=(s::BAR_VAL_OK)>"399 ms"</span>
                        </div>
                    </div>
                </article>
            </div>

            <div class=(s::COMPARE_CODE_GRID)>
                <div class=(s::CODE_CARD)>
                    <div class=(s::CODE_CARD_HEAD_BAD)>"Askama / traditional MPA — 3 distant global files"</div>
                    <pre class=(s::CODE_PRE)><code>(Raw::dangerously_create(before_modal_html.as_str()))</code></pre>
                </div>

                <div class=(s::CODE_CARD)>
                    <div class=(s::CODE_CARD_HEAD_GOOD)>"Chamfer + hypertext — 1 cohesive component"</div>
                    <pre class=(s::CODE_PRE)><code>(Raw::dangerously_create(after_modal_html.as_str()))</code></pre>
                </div>
            </div>

            <ul class=(s::TAKEAWAYS)>
                <li><strong>"No global listener soup:"</strong>" Custom Elements automatically call connectedCallback() when inserted—even after an HTMX or Idiomorph swap—and clean themselves up in disconnectedCallback()."</li>
                <li><strong>"Zero specificity wars:"</strong>" Chamfer hashes every class name (e.g. dialog_a1b2c3_dialog) and puts output inside @layer, so editing one component can never bleed into another."</li>
                <li><strong>"No dead-code fear:"</strong>" Rust's #[deny(dead_code)] fails compilation the moment a CSS class in a module is no longer referenced in its paired .rs file."</li>
            </ul>

            <div class=(s::TRADEOFF_NOTE)>
                <strong>"About the \"designers editing HTML\" objection:"</strong>
                " Inline Rust macros do remove standalone .html files, but in real companies tightly coupled 3-file template/CSS/JS repos are rarely safe for non-engineers to hand-edit anyway. AI removes the syntax barrier, and Cargo catches far more footguns than raw HTML edits ever did. "
                <a href="/guides/faq#faq-designers" class=(s::INLINE_LINK)>"Read the full answer in the FAQ →"</a>
            </div>
        </article>
    }
    .render()
    .into_inner()
}

pub fn render_compare_guide() -> String {
    rsx! {
        <article id="compare" class=(s::GUIDE_ARTICLE)>
            <div class=(s::SECTION_HEAD)>
                <span class=(s::EYEBROW)>"Honest Comparisons"</span>
                <h1 class=(s::H2)>"Stack-by-stack comparison & sources"</h1>
                <p class=(s::SECTION_LEAD)>
                    "No single UI architecture wins every project. Here is where each alternative genuinely shines—and note that Chamfer itself is hypermedia-agnostic: it pairs cleanly with plain HTML (this site uses zero HTMX), HTMX + Idiomorph, or Datastar."
                </p>
            </div>

            (StackQuadrantDiagram)

            <div class=(s::COMPARE_SUBHEAD)>
                <span class=(s::EYEBROW)>"STACK-BY-STACK MATRIX"</span>
                <h2 class=(s::COMPARE_SUBTITLE)>"Where each alternative shines, and where Chamfer wins"</h2>
                <p class=(s::BODY_SM)>
                    "Side-by-side breakdown across Rust templates, Go, Elixir/BEAM, Rails/Hotwire, PHP/Livewire, utility CSS, modern JS meta-frameworks, Rust WASM, and companion hypermedia."
                </p>
            </div>

            <div tabindex="0" role="region" aria-labelledby="compare-table-caption" class=(s::COMPARE_WRAP)>
                <table class=(s::COMPARE_TABLE)>
                    <caption id="compare-table-caption" class=(s::SR_ONLY)>
                        "Honest comparison of Chamfer against alternative UI stacks"
                    </caption>
                    <thead class=(s::COMPARE_HEAD)>
                        <tr>
                            <th scope="col">"Stack"</th>
                            <th scope="col">"Runtime & JS"</th>
                            <th scope="col">"Where it shines"</th>
                            <th scope="col" class=(s::COMPARE_TH_WIN)>"Where Chamfer wins"</th>
                        </tr>
                    </thead>
                    <tbody>
                        <tr>
                            <th scope="row" class=(s::COMPARE_STACK)>
                                <span class=(s::COMPARE_STACK_NAME)>"Askama / Tera / Maud + Global CSS"</span>
                                <span class=(s::COMPARE_KIND)>"Rust templates"</span>
                            </th>
                            <td class=(s::COMPARE_RUNTIME)>"Rust SSR · manual global JS & CSS"</td>
                            <td>
                                <ul class=(s::BULLETS)>
                                    <li>"Dead-simple setup for tiny 1–3 page tools with almost no interactive JS."</li>
                                    <li>"Mature ecosystem and straightforward HTML authoring."</li>
                                </ul>
                            </td>
                            <td class=(s::COMPARE_WIN_CELL)>
                                <ul class=(s::BULLETS)>
                                    <li>"Real typed Rust components (hypertext structs/traits) instead of Jinja macros and stringly-typed class names."</li>
                                    <li>"Eliminates global CSS specificity wars, bad tokens, and unused CSS via Cargo compile checks."</li>
                                    <li>"Avoids Askama's LLVM release-compile wall on 50–70 templates—CSS edits rebuild in ~399 ms without touching Rust."</li>
                                    <li>"Replaces global htmx:afterSwap listener spaghetti with self-cleaning Light-DOM Custom Elements."</li>
                                </ul>
                            </td>
                        </tr>

                        <tr>
                            <th scope="row" class=(s::COMPARE_STACK)>
                                <span class=(s::COMPARE_STACK_NAME)>"Go + Templ (+ HTMX / Datastar)"</span>
                                <span class=(s::COMPARE_KIND)>"Go SSR"</span>
                            </th>
                            <td class=(s::COMPARE_RUNTIME)>"Go SSR · templ codegen + HTMX/DS"</td>
                            <td>
                                <ul class=(s::BULLETS)>
                                    <li>"Fast compile times, shallow human learning curve, and simple goroutine DX."</li>
                                    <li>"Mature community starter kits for HTMX and Datastar."</li>
                                </ul>
                            </td>
                            <td class=(s::COMPARE_WIN_CELL)>
                                <ul class=(s::BULLETS)>
                                    <li><strong>"Built for the age of AI agents:"</strong>" Go's main edge was human typing DX. Agents write Rust effortlessly while benefiting massively from a stricter compiler—exhaustive enum UI states, no nil/zero-value drift, and #[deny(dead_code)] on unused CSS classes."</li>
                                    <li>"Real compile-time CSS Modules & AST governance: templ's built-in css blocks lack :hover, nesting, and @media (proposed for deprecation in "<a href="#src-10" class=(s::CITE_PHRASE)>"a-h/templ#740"</a>"), pushing apps back to untyped Tailwind/global CSS; Chamfer compiles full modern CSS inside Cargo with zero templ generate codegen step."</li>
                                    <li>"Faster, deterministic runtime: single Rust binary with no GC tail-latency cliffs under load ("<a href="#src-11" class=(s::CITE_PHRASE)>"lower memory and predictable p99 latency"</a>")."</li>
                                </ul>
                            </td>
                        </tr>

                        <tr>
                            <th scope="row" class=(s::COMPARE_STACK)>
                                <span class=(s::COMPARE_STACK_NAME)>"Phoenix LiveView (Elixir / BEAM)"</span>
                                <span class=(s::COMPARE_KIND)>"Stateful WebSocket SSR"</span>
                            </th>
                            <td class=(s::COMPARE_RUNTIME)>"BEAM process/tab · persistent WebSocket"</td>
                            <td>
                                <ul class=(s::BULLETS)>
                                    <li>"Real-time collaborative UIs, live dashboards, and presence where server-pushed diffs over BEAM processes shine with minimal JS."</li>
                                    <li>"Declarative "<a href="#src-12" class=(s::CITE_PHRASE)>"Phoenix.LiveView.JS commands"</a>" and streams reduce boilerplate for server-driven updates."</li>
                                    <li>"LiveView 1.1/1.2 added "<a href="#src-24" class=(s::CITE_PHRASE)>"ColocatedHook / ColocatedCSS"</a>" for component-adjacent JS and @scope styles."</li>
                                </ul>
                            </td>
                            <td class=(s::COMPARE_WIN_CELL)>
                                <ul class=(s::BULLETS)>
                                    <li><strong>"Stateless HTTP, single render & full CDN caching:"</strong>" LiveView runs "<a href="#src-12" class=(s::CITE_PHRASE)>"mount/3 twice (dead HTTP + WebSocket)"</a>", holds socket.assigns in a per-tab BEAM process, and cannot edge-cache dynamic views. Chamfer renders once over stateless HTTP (or 0 ms static export) with zero per-tab RAM."</li>
                                    <li><strong>"Resilient on flaky mobile networks & rolling deploys:"</strong>" Non-scripted clicks round-trip over the WebSocket; dropped connections or deploys trigger reconnect storms and can wipe transient state without explicit "<a href="#src-16" class=(s::CITE_PHRASE)>"recovery handling"</a>". Chamfer's Light-DOM Custom Elements respond locally in 0 ms even offline."</li>
                                    <li><strong>"Clean JS interop & compile-time CSS governance:"</strong>" Even with colocated hooks (which still extract into _build/.../phoenix-colocated for esbuild/Tailwind), interactive widgets still navigate "<a href="#src-16" class=(s::CITE_PHRASE)>"phx-hook and phx-update=\"ignore\""</a>" DOM-patch boundaries—practitioners report "<a href="#src-17" class=(s::CITE_PHRASE)>"brittle JS hooks, markup/JS state desync, and bolting on Alpine or LiveSvelte"</a>"—whereas Chamfer compiles CSS Modules, token AST checks, and Light-DOM JS inside Cargo."</li>
                                </ul>
                            </td>
                        </tr>

                        <tr>
                            <th scope="row" class=(s::COMPARE_STACK)>
                                <span class=(s::COMPARE_STACK_NAME)>"Hotwire / Turbo + Stimulus (Rails / Ruby)"</span>
                                <span class=(s::COMPARE_KIND)>"HTML-over-the-wire · Ruby"</span>
                            </th>
                            <td class=(s::COMPARE_RUNTIME)>"Ruby/Rails · Turbo Drive/Frames/Streams + Stimulus"</td>
                            <td>
                                <ul class=(s::BULLETS)>
                                    <li>"Fast Rails productivity for server-rendered CRUD apps using Turbo Drive navigation, Frames, and Action Cable Streams without an SPA."</li>
                                    <li>"Progressive enhancement over standard ERB templates and form submissions."</li>
                                </ul>
                            </td>
                            <td class=(s::COMPARE_WIN_CELL)>
                                <ul class=(s::BULLETS)>
                                    <li><strong>"No Turbo Drive cache-snapshot bugs:"</strong>" Turbo caches mutated <body> snapshots requiring manual "<a href="#src-18" class=(s::CITE_PHRASE)>"turbo:before-cache widget teardown"</a>", and Turbo morphing can clash with third-party widget state; Chamfer uses stateless HTML + self-cleaning Light-DOM Custom Elements (disconnectedCallback + AbortController)."</li>
                                    <li><strong>"Real component boundaries & compile-time CSS governance:"</strong>" Stimulus glues imperative JS controllers via data-* attributes onto ERB/Tailwind templates without compile-time CSS token or dead-class checks; Chamfer colocates typed Rust markup, hashed CSS Modules, and Light-DOM JS in one folder."</li>
                                    <li><strong>"Single Rust binary vs. Ruby/Redis/Action Cable:"</strong>" Deterministic Rust memory and p99 latency without Ruby GC overhead or Action Cable WebSocket scaling infrastructure."</li>
                                </ul>
                            </td>
                        </tr>

                        <tr>
                            <th scope="row" class=(s::COMPARE_STACK)>
                                <span class=(s::COMPARE_STACK_NAME)>"Laravel Livewire + Alpine (PHP)"</span>
                                <span class=(s::COMPARE_KIND)>"AJAX component diffs · PHP"</span>
                            </th>
                            <td class=(s::COMPARE_RUNTIME)>"PHP/Laravel · JSON snapshots + Alpine morph"</td>
                            <td>
                                <ul class=(s::BULLETS)>
                                    <li>"Full-stack PHP teams building reactive CRUD forms, tables, and admin dashboards inside Blade templates with zero separate SPA repo."</li>
                                    <li>"Seamless pairing with Laravel validation, Eloquent models, and Alpine for quick local toggles."</li>
                                </ul>
                            </td>
                            <td class=(s::COMPARE_WIN_CELL)>
                                <ul class=(s::BULLETS)>
                                    <li><strong>"Zero snapshot bloat & wire:key morphing bugs:"</strong>" Livewire embeds serialized component snapshots/checksums in HTML and round-trips wire:model.live updates over HTTP ("<a href="#src-19" class=(s::CITE_PHRASE)>"morphing, wire:key & live updates"</a>"), requiring strict wire:key discipline across loops and nested components to prevent DOM-diff mismatches."</li>
                                    <li><strong>"Clean local vs. server split with strict zero-eval CSP:"</strong>" Chamfer's Light-DOM Custom Elements respond locally in 0 ms under strict static CSP (default Alpine evaluates attribute expressions unless switched to its CSP build), and static export needs zero PHP runtime."</li>
                                    <li><strong>"Compile-time Rust types & CSS AST guardrails:"</strong>" Static Rust types + Cargo token/color/dead-code checks vs. dynamic PHP/Blade + untyped Tailwind."</li>
                                </ul>
                            </td>
                        </tr>

                        <tr>
                            <th scope="row" class=(s::COMPARE_STACK)>
                                <span class=(s::COMPARE_STACK_NAME)>"Tailwind CSS (v4)"</span>
                                <span class=(s::COMPARE_KIND)>"Utility CSS"</span>
                            </th>
                            <td class=(s::COMPARE_RUNTIME)>"Standalone Oxide CLI or Node/Vite · any runtime"</td>
                            <td>
                                <ul class=(s::BULLETS)>
                                    <li>"Unmatched speed for rapid prototyping and huge copy-paste ecosystems (shadcn, Basecoat)."</li>
                                    <li>"Colocates styling on the element, and v4's "<a href="#src-20" class=(s::CITE_PHRASE)>"Oxide standalone CLI"</a>" compiles CSS fast without Node.js."</li>
                                </ul>
                            </td>
                            <td class=(s::COMPARE_WIN_CELL)>
                                <ul class=(s::BULLETS)>
                                    <li><strong>"Configurable browser targets vs. v4's Baseline cliff:"</strong>" Tailwind v4 requires "<a href="#src-20" class=(s::CITE_PHRASE)>"Safari 16.4+, Chrome 111+, and Firefox 128+"</a>" because it relies on un-polyfillable @property, color-mix(), and oklch()—breaking older mobile/enterprise webviews unless you stay on v3.4. Chamfer uses Lightning CSS Targets so you control browser lowering explicitly."</li>
                                    <li><strong>"Compile-time typo & dead-CSS checks:"</strong>" Tailwind's JIT scanner silently ignores misspelled utilities (bg-blu-500). Chamfer generates typed Rust constants under #[deny(dead_code)] so typos, unknown tokens, raw hex, !important, and unused rules fail cargo build."</li>
                                    <li><strong>"Pure Cargo dep vs. external binary & @source traps:"</strong>" Standalone Tailwind still requires fetching/pinning OS-specific binaries outside Cargo, drops legacy JS plugins, and needs manual @source directives for external UI libs or monorepos. Chamfer runs inside build.rs via crates.io."</li>
                                    <li><strong>"Clean templates + colocated .client.js:"</strong>" Semantic .module.css keeps Rust markup readable without 15-class utility strings, and Chamfer bundles CSP-safe Light-DOM Custom Elements in the same pipeline."</li>
                                </ul>
                            </td>
                        </tr>

                        <tr>
                            <th scope="row" class=(s::COMPARE_STACK)>
                                <span class=(s::COMPARE_STACK_NAME)>"Astro (Islands Architecture)"</span>
                                <span class=(s::COMPARE_KIND)>"Node / Vite SSG & SSR + Islands"</span>
                            </th>
                            <td class=(s::COMPARE_RUNTIME)>"Node build · 0 KB shell + framework islands"</td>
                            <td>
                                <ul class=(s::BULLETS)>
                                    <li>"Best-in-class JS-ecosystem DX for content sites, blogs, and docs with "<a href="#src-13" class=(s::CITE_PHRASE)>"zero JS by default and selective island hydration"</a>"."</li>
                                    <li>"Lets TypeScript teams drop existing React, Vue, or Svelte widgets into static pages via client:visible / client:load."</li>
                                </ul>
                            </td>
                            <td class=(s::COMPARE_WIN_CELL)>
                                <ul class=(s::BULLETS)>
                                    <li><strong>"One Rust binary, zero Node/Vite:"</strong>" Astro still requires Node, npm, and a separate backend API (or Node SSR adapter) when your data layer is in Rust. Chamfer serves dynamic Axum routes AND runs static export inside Cargo with zero node_modules."</li>
                                    <li><strong>"No framework runtime per island:"</strong>" Hydrating a single interactive Astro island still ships a React/Vue/Svelte runtime and requires Nano Stores or URL glue to share state across islands. Chamfer's Light-DOM Custom Elements are ~1–3 KB vanilla browser APIs."</li>
                                    <li><strong>"Compile-time CSS AST governance:"</strong>" Cargo rejects raw hex colors, unknown tokens, !important, dead CSS classes, and rounded single-side borders before a deploy—guardrails Astro does not enforce."</li>
                                </ul>
                            </td>
                        </tr>

                        <tr>
                            <th scope="row" class=(s::COMPARE_STACK)>
                                <span class=(s::COMPARE_STACK_NAME)>"SvelteKit / Qwik"</span>
                                <span class=(s::COMPARE_KIND)>"Lean JS meta-frameworks"</span>
                            </th>
                            <td class=(s::COMPARE_RUNTIME)>"Node/Edge JS · hydration (SK) or QRLs (Qwik)"</td>
                            <td>
                                <ul class=(s::BULLETS)>
                                    <li>"SvelteKit compiles away most framework overhead for ergonomic full-stack TypeScript apps with tiny bundles."</li>
                                    <li><a href="#src-15" class=(s::CITE_PHRASE)>"Qwik eliminates initial hydration via resumability"</a>", serializing state and lazy-loading event handlers on interaction for instant mobile INP."</li>
                                </ul>
                            </td>
                            <td class=(s::COMPARE_WIN_CELL)>
                                <ul class=(s::BULLETS)>
                                    <li><strong>"Single Rust stack instead of a split JS frontend:"</strong>" Both require a Node/Edge JS runtime and split types, auth, and containers if your backend is Rust. Chamfer renders directly from your Rust domain structs."</li>
                                    <li><strong>"No hydration tax or QRL serialization constraints:"</strong>" SvelteKit still hydrates pages on load ("<a href="#src-14" class=(s::CITE_PHRASE)>"turning off csr disables Svelte interactivity"</a>"; Svelte 5 custom elements with shadow: 'none' drop native <slot> projection and still need Node/JS for SSR); Qwik avoids hydration by imposing strict $ QRL serialization rules, micro-chunk debugging, and a smaller third-party ecosystem."</li>
                                    <li><strong>"Standard browser primitives & strict static CSP:"</strong>" Chamfer ships one static, content-hashed IIFE with zero eval, zero serialized framework state blobs, and compile-time design-token enforcement."</li>
                                </ul>
                            </td>
                        </tr>

                        <tr>
                            <th scope="row" class=(s::COMPARE_STACK)>
                                <span class=(s::COMPARE_STACK_NAME)>"React / Vue / Next.js (incl. RSC)"</span>
                                <span class=(s::COMPARE_KIND)>"JS SPA / meta-framework"</span>
                            </th>
                            <td class=(s::COMPARE_RUNTIME)>"Node SSR + 150–300 KB client JS"</td>
                            <td>
                                <ul class=(s::BULLETS)>
                                    <li>"Thick client apps where you don't need SSR or SEO: design tools, spreadsheets, offline-first canvases."</li>
                                    <li>"Unrivaled library ecosystem (rich editors, charting, complex drag-and-drop)."</li>
                                </ul>
                            </td>
                            <td class=(s::COMPARE_WIN_CELL)>
                                <ul class=(s::BULLETS)>
                                    <li>"Dramatically faster on SSR/SEO content sites: skips the 150–300 KB JS download, duplicate JSON payload, and 2nd hydration pass."</li>
                                    <li>"One language, one repo, and one compiled binary—no Node server, duplicate JSON API, or type-sync layer."</li>
                                    <li>"Gives Rust teams Vue/React-style component boundaries without turning a forum or docs site into a JavaScript app."</li>
                                    <li><strong>"No RSC serialization boundary or Flight surface:"</strong>" React Server Components split trees with \"use client\" contagion, serialize props across a custom Flight protocol, and add a server deserialization attack surface ("<a href="#src-27" class=(s::CITE_PHRASE)>"CVE-2025-55182"</a>"). Chamfer emits plain HTML directly from Rust structs."</li>
                                </ul>
                            </td>
                        </tr>

                        <tr>
                            <th scope="row" class=(s::COMPARE_STACK)>
                                <span class=(s::COMPARE_STACK_NAME)>"Inertia.js (Laravel / Rails / Rust + React/Vue/Svelte)"</span>
                                <span class=(s::COMPARE_KIND)>"Monolith-backed SPA adapter"</span>
                            </th>
                            <td class=(s::COMPARE_RUNTIME)>"Backend + client SPA (+ Node v22+ SSR sidecar)"</td>
                            <td>
                                <ul class=(s::BULLETS)>
                                    <li>"Authenticated monolith apps where teams want React, Vue, or Svelte pages driven by server controllers without building a separate REST or GraphQL API."</li>
                                    <li>"v2 adds prefetching, deferred props, and partial reloads while keeping backend routing and auth."</li>
                                </ul>
                            </td>
                            <td class=(s::COMPARE_WIN_CELL)>
                                <ul class=(s::BULLETS)>
                                    <li><strong>"Zero Node SSR sidecar in production:"</strong>" Inertia SSR requires supervising a persistent "<a href="#src-25" class=(s::CITE_PHRASE)>"Node.js server (port 13714)"</a>" and dual client+SSR Vite bundles alongside your backend. Chamfer renders HTML natively inside one Rust binary."</li>
                                    <li><strong>"No hydration mismatch or deferred-prop SEO gaps:"</strong>" Inertia still ships a full JS framework bundle to hydrate every page, and deferred props fetch only after client mount. Chamfer streams complete, SEO-ready HTML on the first byte."</li>
                                    <li><strong>"One toolchain & compile-time CSS governance:"</strong>" No split Vite/npm pipeline or untyped utility classes—Rust types, CSS Modules, and Light-DOM JS compile together in Cargo."</li>
                                </ul>
                            </td>
                        </tr>

                        <tr>
                            <th scope="row" class=(s::COMPARE_STACK)>
                                <span class=(s::COMPARE_STACK_NAME)>".NET Blazor (Static SSR + .razor.css + SignalR / WASM)"</span>
                                <span class=(s::COMPARE_KIND)>"Compiled SSR + CSS isolation"</span>
                            </th>
                            <td class=(s::COMPARE_RUNTIME)>".NET SSR · optional SignalR WebSocket or WASM"</td>
                            <td>
                                <ul class=(s::BULLETS)>
                                    <li>"Closest compiled-language cousin: C# Razor components with "<a href="#src-26" class=(s::CITE_PHRASE)>"build-time .razor.css isolation"</a>" bundled into one static stylesheet."</li>
                                    <li>"Strong full-stack C# productivity for teams already standardized on .NET."</li>
                                </ul>
                            </td>
                            <td class=(s::COMPARE_WIN_CELL)>
                                <ul class=(s::BULLETS)>
                                    <li><strong>"0 ms local UI without SignalR lag or WASM weight:"</strong>" Interactive Blazor forces either stateful SignalR WebSocket round-trips (same reconnect/latency trade-offs as LiveView) or multi-MB .NET WASM downloads with prerender flashes. Chamfer uses tiny Light-DOM Custom Elements for instant local UI."</li>
                                    <li><strong>"AST design-token & CSP governance:"</strong>" Blazor scopes selectors via [b-...] attributes but does not enforce semantic tokens, ban raw hex/!important, or audit JS for strict zero-eval CSP."</li>
                                    <li><strong>"Single native Rust binary:"</strong>" Deterministic memory with no CLR/GC runtime overhead and native static HTML export for edge CDNs."</li>
                                </ul>
                            </td>
                        </tr>

                        <tr>
                            <th scope="row" class=(s::COMPARE_STACK)>
                                <span class=(s::COMPARE_STACK_NAME)>"Leptos / Dioxus (Rust WASM)"</span>
                                <span class=(s::COMPARE_KIND)>"Rust WASM"</span>
                            </th>
                            <td class=(s::COMPARE_RUNTIME)>"40 KB–2 MB WASM + hydration (or #[island])"</td>
                            <td>
                                <ul class=(s::BULLETS)>
                                    <li>"Great when you genuinely need heavy client-side Rust logic, complex offline reactivity, or shared browser/server Rust algorithms."</li>
                                    <li><a href="#src-23" class=(s::CITE_PHRASE)>"Leptos Islands Mode (#[island])"</a>" keeps non-island HTML at 0 B WASM and shrinks interactive client payloads to ~40–50 KB compressed."</li>
                                </ul>
                            </td>
                            <td class=(s::COMPARE_WIN_CELL)>
                                <ul class=(s::BULLETS)>
                                    <li><strong>"True 0 B WASM & single Cargo target:"</strong>" Even with #[island], Leptos requires wasm32-unknown-unknown, cargo-leptos, dual ssr/hydrate feature flags, opaque <leptos-children> boundaries, and a WASM bootstrap payload. Chamfer compiles one native Rust binary with plain cargo build."</li>
                                    <li><strong>"Standard browser primitives & zero hydration:"</strong>" Uses <dialog>, Custom Elements, and CSS vars directly (~1–3 KB JS per control) with no island serialization boundary."</li>
                                    <li><strong>"Built-in CSS Modules & AST governance:"</strong>" Ships compile-time scoped CSS, token checks, and hot-swap --dev CSS out of the box (Leptos delegates styling to Tailwind or stylance)."</li>
                                </ul>
                            </td>
                        </tr>

                        <tr class=(s::COMPARE_COMPANION)>
                            <th scope="row" class=(s::COMPARE_STACK)>
                                <span class=(s::COMPARE_STACK_NAME)>"Companion hypermedia: HTMX + Idiomorph vs. Datastar (not a competitor)"</span>
                                <span class=(s::COMPARE_KIND)>"Companion layer"</span>
                            </th>
                            <td class=(s::COMPARE_RUNTIME)>"0 KB required · hypermedia-agnostic"</td>
                            <td>
                                <ul class=(s::BULLETS)>
                                    <li>"Works with both: Chamfer only owns scoped CSS, design tokens, and Light-DOM Custom Elements (this site ships neither)."</li>
                                    <li>"Light-DOM Custom Elements auto-mount cleanly after HTMX/Idiomorph swaps, Datastar SSE patches, or plain page loads."</li>
                                </ul>
                            </td>
                            <td class=(s::COMPARE_WIN_CELL)>
                                <ul class=(s::BULLETS)>
                                    <li>"Reference default (HTMX + Idiomorph): "<a href="#src-6" class=(s::CITE_PHRASE)>"strict zero-eval CSP without per-request nonces"</a>" using "<a href="#src-7" class=(s::CITE_PHRASE)>"HTMX's allowEval = false and hx-disable"</a>" on untrusted user content (Datastar v1.0.3 CSP Mode uses a per-request data-nonce)."</li>
                                    <li>"Real .client.js files give proper stack traces and natural fit for URL-driven, cacheable pages."</li>
                                    <li>"Swap in Datastar when you want continuous SSE server push and inline reactive signals on live multiplayer dashboards."</li>
                                </ul>
                            </td>
                        </tr>
                    </tbody>
                </table>
            </div>

            <div class=(s::NOT_BOX)>
                <h3 class=(s::NOT_TITLE)>"When NOT to use Chamfer"</h3>
                <ul class=(s::BULLETS)>
                    <li>"Offline-first canvas, spreadsheet, or Figma-class editors where all state lives in the browser."</li>
                    <li>"Heavy client-side CRDT multiplayer apps that require constant sub-50ms local graph updates."</li>
                    <li>"Teams already standardized on a React/Vue design system with dozens of bespoke JS widgets (Vite or Inertia fits better)."</li>
                    <li>"Heavy client-side Rust state or shared browser/server algorithms (Leptos Islands or Dioxus fits better)."</li>
                    <li>"Continuous server-pushed collaborative apps where your team already runs Elixir/BEAM (Phoenix LiveView is purpose-built for that)."</li>
                </ul>
            </div>

            <section id="sources" class=(s::SECTION)>
                <div class=(s::SECTION_HEAD)>
                    <span class=(s::EYEBROW)>"Further Reading · Practitioner Evidence"</span>
                    <h2 class=(s::H2)>"Sources & references"</h2>
                </div>
                <ol class=(s::SOURCES_LIST)>
                    <li id="src-1" class=(s::SOURCE_ITEM)>
                        <span class=(s::SOURCE_NUM)>"[1]"</span>
                        <div class=(s::SOURCE_BODY)>
                            <a href="https://htmx.org/essays/locality-of-behaviour/" class=(s::SOURCE_LINK) target="_blank" rel="noopener noreferrer">"Carson Gross — Locality of Behaviour (htmx.org)"</a>
                            ": Explains why keeping markup, styles, and behavior together makes a unit of code obvious on inspection and eliminates spooky action across distant global files."
                        </div>
                    </li>
                    <li id="src-2" class=(s::SOURCE_ITEM)>
                        <span class=(s::SOURCE_NUM)>"[2]"</span>
                        <div class=(s::SOURCE_BODY)>
                            <a href="https://infrequently.org/" class=(s::SOURCE_LINK) target="_blank" rel="noopener noreferrer">"Alex Russell — The Performance Inequality Gap (infrequently.org, 2024–2026)"</a>
                            ": Documents the CPU gap between developer laptops and 75th-percentile mobile phones, main-thread blocking from JS hydration, and low soft-navigation counts on content sites."
                        </div>
                    </li>
                    <li id="src-3" class=(s::SOURCE_ITEM)>
                        <span class=(s::SOURCE_NUM)>"[3]"</span>
                        <div class=(s::SOURCE_BODY)>
                            <a href="https://htmx.org/essays/" class=(s::SOURCE_LINK) target="_blank" rel="noopener noreferrer">"HTMX Essays & Real-World MPA Migrations (htmx.org)"</a>
                            ": Practitioner reports on replacing React/Next.js SPAs with server-rendered HTML fragments to remove duplicate JSON APIs, client caches, and state-sync bugs."
                        </div>
                    </li>
                    <li id="src-4" class=(s::SOURCE_ITEM)>
                        <span class=(s::SOURCE_NUM)>"[4]"</span>
                        <div class=(s::SOURCE_BODY)>
                            <a href="https://github.com/rinja-rs/askama/issues/826" class=(s::SOURCE_LINK) target="_blank" rel="noopener noreferrer">"Askama Issue #826"</a>
                            " & "
                            <a href="https://askama.readthedocs.io/" class=(s::SOURCE_LINK) target="_blank" rel="noopener noreferrer">"Askama Performance Docs"</a>
                            ": Tracks proc-macro compile times scaling with template count; official docs recommend "
                            <code>"askama_derive opt-level = 3"</code>
                            " and nightly "
                            <code>"-Z threads=16"</code>
                            " to keep incremental builds manageable."
                        </div>
                    </li>
                    <li id="src-5" class=(s::SOURCE_ITEM)>
                        <span class=(s::SOURCE_NUM)>"[5]"</span>
                        <div class=(s::SOURCE_BODY)>
                            <a href="https://lightningcss.dev/" class=(s::SOURCE_LINK) target="_blank" rel="noopener noreferrer">"Lightning CSS (lightningcss.dev)"</a>
                            ": Rust-native CSS parser, bundler, minifier, and CSS Modules compiler supporting browser "
                            <code>"Targets"</code>
                            ", native nesting, OKLCH, range media queries, and scoped "
                            <code>"@keyframes"</code>
                            "."
                        </div>
                    </li>
                    <li id="src-6" class=(s::SOURCE_ITEM)>
                        <span class=(s::SOURCE_NUM)>"[6]"</span>
                        <div class=(s::SOURCE_BODY)>
                            <a href="https://data-star.dev/reference/security#csp-mode" class=(s::SOURCE_LINK) target="_blank" rel="noopener noreferrer">"Datastar Security Reference (CSP Mode)"</a>
                            ", "
                            <a href="https://github.com/starfederation/datastar/issues/1142" class=(s::SOURCE_LINK) target="_blank" rel="noopener noreferrer">"GitHub Issue #1142"</a>
                            ", & "
                            <a href="https://github.com/starfederation/datastar/releases/tag/v1.0.3" class=(s::SOURCE_LINK) target="_blank" rel="noopener noreferrer">"v1.0.3 release"</a>
                            ": Default Datastar evaluates expressions with "
                            <code>"new Function"</code>
                            " ("
                            <code>"'unsafe-eval'"</code>
                            "); v1.0.3 added CSP Mode using a per-request server nonce ("
                            <code>"data-nonce"</code>
                            ") instead of "
                            <code>"'unsafe-eval'"</code>
                            "."
                        </div>
                    </li>
                    <li id="src-7" class=(s::SOURCE_ITEM)>
                        <span class=(s::SOURCE_NUM)>"[7]"</span>
                        <div class=(s::SOURCE_BODY)>
                            <a href="https://htmx.org/docs/#security" class=(s::SOURCE_LINK) target="_blank" rel="noopener noreferrer">"HTMX Security Docs"</a>
                            " & "
                            <a href="https://htmx.org/essays/web-security-basics-with-htmx/" class=(s::SOURCE_LINK) target="_blank" rel="noopener noreferrer">"Web Security Basics with htmx"</a>
                            ": Documents "
                            <code>"htmx.config.allowEval = false"</code>
                            ", "
                            <code>"allowScriptTags = false"</code>
                            ", "
                            <code>"selfRequestsOnly = true"</code>
                            ", and "
                            <code>"hx-disable"</code>
                            " to keep strict zero-eval CSP on untrusted user HTML."
                        </div>
                    </li>
                    <li id="src-8" class=(s::SOURCE_ITEM)>
                        <span class=(s::SOURCE_NUM)>"[8]"</span>
                        <div class=(s::SOURCE_BODY)>
                            <a href="https://blog.jim-nielsen.com/2023/html-web-components/" class=(s::SOURCE_LINK) target="_blank" rel="noopener noreferrer">"Jim Nielsen — HTML Web Components"</a>
                            " & "
                            <a href="https://developer.mozilla.org/en-US/docs/Web/CSS/@layer" class=(s::SOURCE_LINK) target="_blank" rel="noopener noreferrer">"MDN CSS @layer"</a>
                            ": Why Light-DOM Custom Elements wrapping server-rendered HTML avoid Shadow DOM styling walls and compose cleanly with cascade layers and design tokens."
                        </div>
                    </li>
                    <li id="src-9" class=(s::SOURCE_ITEM)>
                        <span class=(s::SOURCE_NUM)>"[9]"</span>
                        <div class=(s::SOURCE_BODY)>
                            <a href="https://github.com/bigskysoftware/idiomorph" class=(s::SOURCE_LINK) target="_blank" rel="noopener noreferrer">"Idiomorph (bigskysoftware/idiomorph)"</a>
                            " & "
                            <a href="https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/CSP" class=(s::SOURCE_LINK) target="_blank" rel="noopener noreferrer">"MDN Content Security Policy Guide"</a>
                            ": DOM morphing that preserves Light-DOM Custom Element state and focus across partial HTML updates, plus MDN's CSP guidance on avoiding "
                            <code>"'unsafe-eval'"</code>
                            " and "
                            <code>"'unsafe-inline'"</code>
                            "."
                        </div>
                    </li>
                    <li id="src-10" class=(s::SOURCE_ITEM)>
                        <span class=(s::SOURCE_NUM)>"[10]"</span>
                        <div class=(s::SOURCE_BODY)>
                            <a href="https://templ.guide/syntax-and-usage/css-style-management/" class=(s::SOURCE_LINK) target="_blank" rel="noopener noreferrer">"Go Templ CSS Style Management Docs"</a>
                            " & "
                            <a href="https://github.com/a-h/templ/issues/740" class=(s::SOURCE_LINK) target="_blank" rel="noopener noreferrer">"a-h/templ Issue #740"</a>
                            ": Documents built-in "
                            <code>"css"</code>
                            " template limitations (no pseudo-classes, nesting, or media queries) and the maintainer proposal to deprecate CSS components."
                        </div>
                    </li>
                    <li id="src-11" class=(s::SOURCE_ITEM)>
                        <span class=(s::SOURCE_NUM)>"[11]"</span>
                        <div class=(s::SOURCE_BODY)>
                            <a href="https://discord.com/blog/why-discord-is-switching-from-go-to-rust" class=(s::SOURCE_LINK) target="_blank" rel="noopener noreferrer">"Discord Engineering — Why Discord is Switching from Go to Rust"</a>
                            ": Real-world evidence on Go GC tail-latency spikes versus Rust's deterministic performance and lower memory footprint."
                        </div>
                    </li>
                    <li id="src-12" class=(s::SOURCE_ITEM)>
                        <span class=(s::SOURCE_NUM)>"[12]"</span>
                        <div class=(s::SOURCE_BODY)>
                            <a href="https://hexdocs.pm/phoenix_live_view/Phoenix.LiveView.html#module-life-cycle" class=(s::SOURCE_LINK) target="_blank" rel="noopener noreferrer">"Phoenix.LiveView Lifecycle Docs"</a>
                            " & "
                            <a href="https://hexdocs.pm/phoenix_live_view/Phoenix.LiveView.JS.html" class=(s::SOURCE_LINK) target="_blank" rel="noopener noreferrer">"Phoenix.LiveView.JS Docs"</a>
                            ": Documents the two-phase "
                            <code>"mount/3"</code>
                            " lifecycle (dead HTTP render + WebSocket connect), stateful "
                            <code>"socket.assigns"</code>
                            ", "
                            <code>"streams"</code>
                            " for bounding server memory on large collections, and declarative "
                            <code>"JS"</code>
                            " commands for local client transitions."
                        </div>
                    </li>
                    <li id="src-13" class=(s::SOURCE_ITEM)>
                        <span class=(s::SOURCE_NUM)>"[13]"</span>
                        <div class=(s::SOURCE_BODY)>
                            <a href="https://docs.astro.build/en/concepts/islands/" class=(s::SOURCE_LINK) target="_blank" rel="noopener noreferrer">"Astro Docs — Islands Architecture"</a>
                            ": Explains Astro's zero-JS-by-default HTML rendering and selective client hydration ("
                            <code>"client:load"</code>
                            ", "
                            <code>"client:visible"</code>
                            ") of isolated UI framework islands in a Node/Vite pipeline."
                        </div>
                    </li>
                    <li id="src-14" class=(s::SOURCE_ITEM)>
                        <span class=(s::SOURCE_NUM)>"[14]"</span>
                        <div class=(s::SOURCE_BODY)>
                            <a href="https://svelte.dev/docs/kit/page-options" class=(s::SOURCE_LINK) target="_blank" rel="noopener noreferrer">"SvelteKit Docs — Page Options (ssr / csr / prerender)"</a>
                            ": Explains SvelteKit's SSR + client hydration model and how setting "
                            <code>"csr = false"</code>
                            " removes client JavaScript along with Svelte interactivity."
                        </div>
                    </li>
                    <li id="src-15" class=(s::SOURCE_ITEM)>
                        <span class=(s::SOURCE_NUM)>"[15]"</span>
                        <div class=(s::SOURCE_BODY)>
                            <a href="https://qwik.dev/docs/concepts/resumable/" class=(s::SOURCE_LINK) target="_blank" rel="noopener noreferrer">"Qwik Docs — Resumability"</a>
                            ": Explains Qwik's serialization of component boundaries and "
                            <code>"$"</code>
                            " QRL event handlers into HTML to resume execution lazily without traditional hydration, along with its serializability requirements."
                        </div>
                    </li>
                    <li id="src-16" class=(s::SOURCE_ITEM)>
                        <span class=(s::SOURCE_NUM)>"[16]"</span>
                        <div class=(s::SOURCE_BODY)>
                            <a href="https://hexdocs.pm/phoenix_live_view/js-interop.html" class=(s::SOURCE_LINK) target="_blank" rel="noopener noreferrer">"Phoenix LiveView JS Interop Docs"</a>
                            " & "
                            <a href="https://hexdocs.pm/phoenix_live_view/form-bindings.html#recovery-following-crashes-or-disconnects" class=(s::SOURCE_LINK) target="_blank" rel="noopener noreferrer">"LiveView Form Recovery Docs"</a>
                            ": Documents "
                            <code>"phx-hook"</code>
                            ", "
                            <code>"phx-update=\"ignore\""</code>
                            " DOM-patching caveats, and the explicit recovery machinery required when stateful WebSocket connections crash or disconnect."
                        </div>
                    </li>
                    <li id="src-17" class=(s::SOURCE_ITEM)>
                        <span class=(s::SOURCE_NUM)>"[17]"</span>
                        <div class=(s::SOURCE_BODY)>
                            <a href="https://dnlytras.com/blog/on-liveview/" class=(s::SOURCE_LINK) target="_blank" rel="noopener noreferrer">"Dimitrios Lytras — My experience with Phoenix LiveView (Jan 2025)"</a>
                            ": First-hand production report documenting JS hooks growing brittle, server-markup vs. client-JS desync, teams bolting on Alpine or LiveSvelte, and LiveView/controller boundary friction."
                        </div>
                    </li>
                    <li id="src-18" class=(s::SOURCE_ITEM)>
                        <span class=(s::SOURCE_NUM)>"[18]"</span>
                        <div class=(s::SOURCE_BODY)>
                            <a href="https://turbo.hotwired.dev/handbook/building" class=(s::SOURCE_LINK) target="_blank" rel="noopener noreferrer">"Hotwire Turbo Handbook — Building Your Turbo Application"</a>
                            " & "
                            <a href="https://turbo.hotwired.dev/handbook/drive#caching" class=(s::SOURCE_LINK) target="_blank" rel="noopener noreferrer">"Turbo Drive Caching Docs"</a>
                            ": Documents Turbo Drive "
                            <code>"<body>"</code>
                            " snapshot caching, "
                            <code>"turbo:before-cache"</code>
                            " widget teardown requirements, and lifecycle hooks across navigation and streams."
                        </div>
                    </li>
                    <li id="src-19" class=(s::SOURCE_ITEM)>
                        <span class=(s::SOURCE_NUM)>"[19]"</span>
                        <div class=(s::SOURCE_BODY)>
                            <a href="https://livewire.laravel.com/docs/morphing" class=(s::SOURCE_LINK) target="_blank" rel="noopener noreferrer">"Laravel Livewire Docs — Morphing"</a>
                            ", "
                            <a href="https://livewire.laravel.com/docs/nesting" class=(s::SOURCE_LINK) target="_blank" rel="noopener noreferrer">"Nesting"</a>
                            ", & "
                            <a href="https://livewire.laravel.com/docs/wire-model#live-updating" class=(s::SOURCE_LINK) target="_blank" rel="noopener noreferrer">"Live Updating"</a>
                            ": Documents DOM morphing and "
                            <code>"wire:key"</code>
                            " tracking pitfalls on loops/nested components, serialized component snapshots, and "
                            <code>"wire:model.live"</code>
                            " network round-trips."
                        </div>
                    </li>
                    <li id="src-20" class=(s::SOURCE_ITEM)>
                        <span class=(s::SOURCE_NUM)>"[20]"</span>
                        <div class=(s::SOURCE_BODY)>
                            <a href="https://tailwindcss.com/docs/compatibility" class=(s::SOURCE_LINK) target="_blank" rel="noopener noreferrer">"Tailwind CSS v4 Browser Support & Compatibility"</a>
                            " & "
                            <a href="https://tailwindcss.com/blog/standalone-cli" class=(s::SOURCE_LINK) target="_blank" rel="noopener noreferrer">"Tailwind Standalone CLI"</a>
                            ": Documents v4's minimum baseline ("
                            <code>"Safari 16.4+"</code>
                            ", "
                            <code>"Chrome 111+"</code>
                            ", "
                            <code>"Firefox 128+"</code>
                            ") driven by "
                            <code>"@property"</code>
                            ", "
                            <code>"color-mix()"</code>
                            ", and "
                            <code>"oklch()"</code>
                            ", plus the standalone Oxide executable."
                        </div>
                    </li>
                    <li id="src-21" class=(s::SOURCE_ITEM)>
                        <span class=(s::SOURCE_NUM)>"[21]"</span>
                        <div class=(s::SOURCE_BODY)>
                            <a href="https://developer.mozilla.org/en-US/docs/Web/CSS/@scope" class=(s::SOURCE_LINK) target="_blank" rel="noopener noreferrer">"MDN CSS @scope Reference"</a>
                            ": Explains "
                            <code>"@scope"</code>
                            " selector scoping roots/limits and why global declarations such as "
                            <code>"@keyframes"</code>
                            " remain document-scoped rather than module-hashed."
                        </div>
                    </li>
                    <li id="src-22" class=(s::SOURCE_ITEM)>
                        <span class=(s::SOURCE_NUM)>"[22]"</span>
                        <div class=(s::SOURCE_BODY)>
                            <a href="https://github.com/basro/stylance-rs" class=(s::SOURCE_LINK) target="_blank" rel="noopener noreferrer">"stylance-rs"</a>
                            " & "
                            <a href="https://docs.rs/turf/latest/turf/" class=(s::SOURCE_LINK) target="_blank" rel="noopener noreferrer">"turf docs.rs"</a>
                            ": Rust CSS Modules crates: "
                            <code>"stylance-rs"</code>
                            " pairs "
                            <code>"import_style!"</code>
                            " with an external "
                            <code>"stylance-cli"</code>
                            " bundler; "
                            <code>"turf"</code>
                            " compiles SCSS/CSS inside proc-macros ("
                            <code>"grass"</code>
                            " + "
                            <code>"lightningcss"</code>
                            ") without design-token AST checks or "
                            <code>".client.js"</code>
                            " bundling."
                        </div>
                    </li>
                    <li id="src-23" class=(s::SOURCE_ITEM)>
                        <span class=(s::SOURCE_NUM)>"[23]"</span>
                        <div class=(s::SOURCE_BODY)>
                            <a href="https://book.leptos.dev/islands.html" class=(s::SOURCE_LINK) target="_blank" rel="noopener noreferrer">"Leptos Book — Islands Mode"</a>
                            ": Documents "
                            <code>"#[island]"</code>
                            " for server-only HTML by default with selective WASM islands, opaque "
                            <code>"<leptos-children>"</code>
                            " boundaries, and dual "
                            <code>"ssr"</code>
                            "/"
                            <code>"hydrate"</code>
                            " compilation."
                        </div>
                    </li>
                    <li id="src-24" class=(s::SOURCE_ITEM)>
                        <span class=(s::SOURCE_NUM)>"[24]"</span>
                        <div class=(s::SOURCE_BODY)>
                            <a href="https://hexdocs.pm/phoenix_live_view/Phoenix.LiveView.ColocatedHook.html" class=(s::SOURCE_LINK) target="_blank" rel="noopener noreferrer">"Phoenix.LiveView.ColocatedHook Docs"</a>
                            ": Documents LiveView 1.1/1.2 compile-time extraction of component-adjacent hooks/JS/CSS into "
                            <code>"_build/.../phoenix-colocated"</code>
                            " for frontend bundlers."
                        </div>
                    </li>
                    <li id="src-25" class=(s::SOURCE_ITEM)>
                        <span class=(s::SOURCE_NUM)>"[25]"</span>
                        <div class=(s::SOURCE_BODY)>
                            <a href="https://inertiajs.com/server-side-rendering" class=(s::SOURCE_LINK) target="_blank" rel="noopener noreferrer">"Inertia.js — Server-Side Rendering Docs"</a>
                            ": Documents Inertia's persistent Node.js SSR server (default port "
                            <code>"13714"</code>
                            "), dual client + SSR bundle build, and process supervision alongside the backend."
                        </div>
                    </li>
                    <li id="src-26" class=(s::SOURCE_ITEM)>
                        <span class=(s::SOURCE_NUM)>"[26]"</span>
                        <div class=(s::SOURCE_BODY)>
                            <a href="https://learn.microsoft.com/en-us/aspnet/core/blazor/components/css-isolation" class=(s::SOURCE_LINK) target="_blank" rel="noopener noreferrer">"Microsoft Learn — ASP.NET Core Blazor CSS Isolation"</a>
                            ": Documents build-time "
                            <code>".razor.css"</code>
                            " scoping ("
                            <code>"[b-...]"</code>
                            ") into "
                            <code>"{PROJECT_NAME}.styles.css"</code>
                            ", paired with Blazor's Static SSR, SignalR, or WASM interactivity modes."
                        </div>
                    </li>
                    <li id="src-27" class=(s::SOURCE_ITEM)>
                        <span class=(s::SOURCE_NUM)>"[27]"</span>
                        <div class=(s::SOURCE_BODY)>
                            <a href="https://react.dev/blog/2025/12/03/critical-security-vulnerability-in-react-server-components" class=(s::SOURCE_LINK) target="_blank" rel="noopener noreferrer">"React Blog — Critical Security Vulnerability in React Server Components"</a>
                            ": Official disclosure of "
                            <code>"CVE-2025-55182"</code>
                            " (CVSS 10.0) in the React Server Components Flight deserialization protocol."
                        </div>
                    </li>
                </ol>
            </section>
        </article>
    }
    .render()
    .into_inner()
}

pub fn render_faq_guide() -> String {
    rsx! {
        <article id="faq" class=(s::GUIDE_ARTICLE)>
            <div class=(s::SECTION_HEAD)>
                <span class=(s::EYEBROW)>"FAQ"</span>
                <h1 class=(s::H2)>"Frequently asked questions"</h1>
                <p class=(s::SECTION_LEAD)>
                    "Direct answers to common questions on hypermedia pairing, strict static CSP, CSS @scope, Tailwind v4, Rust CSS crates, and when not to use Chamfer."
                </p>
            </div>
            <div class=(s::FAQ_LIST)>
                <details id="faq-htmx" class=(s::FAQ_ITEM)>
                    <summary class=(s::FAQ_SUMMARY)>
                        <span>"Why do you pair this with HTMX + Idiomorph instead of Datastar? Does Chamfer require HTMX?"</span>
                        <span class=(s::FAQ_CHEVRON) aria-hidden="true">"+"</span>
                    </summary>
                    <p class=(s::FAQ_BODY)>
                        "No. Chamfer is hypermedia-agnostic—it only owns scoped CSS, design tokens, and Light-DOM Custom Elements. This showcase site ships zero HTMX and zero Datastar. Light-DOM Custom Elements mount cleanly after "<a href="/guides/compare#src-9" class=(s::CITE_PHRASE)>"HTMX/Idiomorph swaps"</a>", Datastar SSE patches, or plain links. Our reference app defaults to HTMX + Idiomorph because it preserves a "<a href="/guides/compare#src-7" class=(s::CITE_PHRASE)>"strict zero-eval CSP"</a>" on untrusted user HTML without "<a href="/guides/compare#src-6" class=(s::CITE_PHRASE)>"Datastar's nonce-based CSP Mode"</a>", keeps logic inside real .client.js files, and fits URL-driven cacheable pages. Use Datastar when you want continuous SSE server push and inline reactive signals for live dashboards."
                    </p>
                </details>

                <details id="faq-csp" class=(s::FAQ_ITEM)>
                    <summary class=(s::FAQ_SUMMARY)>
                        <span>"How does Chamfer handle strict Content Security Policy (CSP) without 'unsafe-eval' or per-request nonces?"</span>
                        <span class=(s::FAQ_CHEVRON) aria-hidden="true">"+"</span>
                    </summary>
                    <p class=(s::FAQ_BODY)>
                        "Chamfer bundles every .client.js file into one static, content-hashed IIFE (chamfer.<hash>.js) and rejects eval( and new Function( at compile time. Pages run under script-src 'self' with "<a href="/guides/compare#src-9" class=(s::CITE_PHRASE)>"zero 'unsafe-eval', zero 'unsafe-inline', and zero per-request nonces"</a>", keeping HTML fully CDN-cacheable. By contrast, default Datastar evaluates expressions with new Function ('unsafe-eval'), while "<a href="/guides/compare#src-6" class=(s::CITE_PHRASE)>"Datastar v1.0.3's CSP Mode removes 'unsafe-eval' via a per-request server nonce (data-nonce)"</a>" (see Issue #1142), which requires generating and injecting a nonce on each response. When pairing Chamfer with HTMX on untrusted user HTML, setting "<a href="/guides/compare#src-7" class=(s::CITE_PHRASE)>"allowEval = false, allowScriptTags = false, and hx-disable"</a>" keeps that same static-cacheable CSP."
                    </p>
                </details>

                <details id="faq-designers" class=(s::FAQ_ITEM)>
                    <summary class=(s::FAQ_SUMMARY)>
                        <span>"If markup lives in Rust (hypertext), won't non-Rust designers be locked out of editing HTML?"</span>
                        <span class=(s::FAQ_CHEVRON) aria-hidden="true">"+"</span>
                    </summary>
                    <p class=(s::FAQ_BODY)>
                        "In theory, yes—inline Rust macros eliminate standalone .html template files. In practice, that objection overestimates how often designers safely hand-edit raw HTML inside a sprawling 3-file setup (templates/, global app.css, global app.js) where markup is tightly coupled to template structs and global JS listeners. Most teams don't actually work that way anymore—and with AI coding tools, the syntax barrier between Rust and HTML is effectively gone. Meanwhile, compiling markup and CSS in Rust catches far more real footguns (typos, dead CSS, unknown tokens, !important leaks, broken borders) than unguarded HTML edits ever could."
                    </p>
                </details>

                <details id="faq-reload" class=(s::FAQ_ITEM)>
                    <summary class=(s::FAQ_SUMMARY)>
                        <span>"Doesn't compiling templates and CSS in Rust ruin fast UI iteration?"</span>
                        <span class=(s::FAQ_CHEVRON) aria-hidden="true">"+"</span>
                    </summary>
                    <p class=(s::FAQ_BODY)>
                        "No. Editing CSS values without renaming classes leaves styles.rs untouched on disk, so cargo check only repackages the stylesheet (~399 ms). During active styling, serve --dev watches src/*.module.css and tokens.css, recompiles in-process via "<a href="/guides/compare#src-5" class=(s::CITE_PHRASE)>"Lightning CSS"</a>", and hot-swaps the stylesheet in the browser with zero rustc rebuild and zero full-page flicker. Outside serve --dev, a CSS edit still triggers a ~3–5s UI crate rebuild during cargo build, so prototyping rapid visual variations in a standalone HTML file importing tokens.css before porting to Rust is a practical workflow. As major feature areas land, expect to bump max_css_bytes in build.rs intentionally (for example 165 KB → 175 KB → 195 KB)—it's a guardrail to keep bloat visible, not a rigid ceiling."
                    </p>
                </details>

                <details id="faq-hypertext-gotchas" class=(s::FAQ_ITEM)>
                    <summary class=(s::FAQ_SUMMARY)>
                        <span>"What are the main hypertext rsx! gotchas when authoring Chamfer components?"</span>
                        <span class=(s::FAQ_CHEVRON) aria-hidden="true">"+"</span>
                    </summary>
                    <p class=(s::FAQ_BODY)>
                        "Two sharp edges come up most often: (1) "<code>"hidden=(bool)"</code>" emits literal "<code>"hidden=\"false\""</code>", which HTML treats as present and therefore hidden—use an optional attribute like "<code>"data-collapsed=[cond.then_some(\"\")]"</code>" with "<code>"&[data-collapsed] { display: none; }"</code>" or branch with "<code>"@if"</code>"; (2) inline "<code>"<svg>"</code>" tags aren't built into hypertext's HTML element macro set—render trusted static icon strings via "<code>"Raw::dangerously_create(ICON_SVG)"</code>" (never untrusted user input)."
                    </p>
                </details>

                <details id="faq-light-dom" class=(s::FAQ_ITEM)>
                    <summary class=(s::FAQ_SUMMARY)>
                        <span>"Why Light-DOM Custom Elements instead of Shadow DOM or React/Vue islands?"</span>
                        <span class=(s::FAQ_CHEVRON) aria-hidden="true">"+"</span>
                    </summary>
                    <p class=(s::FAQ_BODY)>
                        "Shadow DOM blocks global design tokens and "<a href="/guides/compare#src-8" class=(s::CITE_PHRASE)>"@layer stylesheets"</a>" from reaching inside components and complicates partial HTML swaps. "<a href="/guides/compare#src-8" class=(s::CITE_PHRASE)>"Light-DOM Custom Elements"</a>" inherit scoped styles natively, automatically run connectedCallback() whenever inserted (even after "<a href="/guides/compare#src-9" class=(s::CITE_PHRASE)>"HTMX or Idiomorph swaps"</a>"), and clean up event listeners via AbortController in disconnectedCallback()—with zero framework runtime."
                    </p>
                </details>

                <details id="faq-liveview" class=(s::FAQ_ITEM)>
                    <summary class=(s::FAQ_SUMMARY)>
                        <span>"How does Chamfer compare to Phoenix LiveView?"</span>
                        <span class=(s::FAQ_CHEVRON) aria-hidden="true">"+"</span>
                    </summary>
                    <p class=(s::FAQ_BODY)>
                        "Phoenix LiveView keeps UI state inside a persistent BEAM process per browser tab ("<code>"socket.assigns"</code>", with "<code>"streams"</code>" to cap list memory) and pushes DOM diffs over a WebSocket, running "<a href="/guides/compare#src-12" class=(s::CITE_PHRASE)>"mount/3 twice (dead HTTP + WebSocket)"</a>" unless guarded with "<code>"connected?(socket)"</code>". It uses "<a href="/guides/compare#src-12" class=(s::CITE_PHRASE)>"Phoenix.LiveView.JS commands"</a>" to avoid round-trips for simple transitions, and LiveView 1.1/1.2 added "<a href="/guides/compare#src-24" class=(s::CITE_PHRASE)>"ColocatedHook / ColocatedCSS"</a>" (still extracted into "<code>"_build/.../phoenix-colocated"</code>" for esbuild/Tailwind and tied to "<code>"phx-hook"</code>" / WebSocket lifecycles). It shines for live collaborative dashboards and presence. The production trade-offs are real: per-tab server RAM, non-CDN-cacheable dynamic pages, thundering-herd reconnects and transient state loss during deploys or mobile drops (requiring explicit "<a href="/guides/compare#src-16" class=(s::CITE_PHRASE)>"recovery handling"</a>"), and fighting DOM patches with "<code>"phx-hook"</code>" / "<code>"phx-update=\"ignore\""</code>" escape hatches when integrating third-party JS widgets—"<a href="/guides/compare#src-17" class=(s::CITE_PHRASE)>"first-hand reports"</a>" note JS hooks turning brittle, markup/JS state desync, teams bolting on Alpine or LiveSvelte for local interactions, and component/controller ceremony. Chamfer takes the stateless HTTP + Light-DOM Custom Element path: single render, cacheable HTML (or 0 ms static export), offline-capable local controls, Rust's static type system, and compile-time CSS Modules + token governance inside Cargo."
                    </p>
                </details>

                <details id="faq-astro-svelte-qwik" class=(s::FAQ_ITEM)>
                    <summary class=(s::FAQ_SUMMARY)>
                        <span>"Why not Astro, SvelteKit, or Qwik if I already want fast SSR and minimal JS?"</span>
                        <span class=(s::FAQ_CHEVRON) aria-hidden="true">"+"</span>
                    </summary>
                    <p class=(s::FAQ_BODY)>
                        <strong>"Astro"</strong>" is the closest JS cousin ("<a href="/guides/compare#src-13" class=(s::CITE_PHRASE)>"zero JS by default + static export"</a>"), great for TypeScript/content teams—but still brings Node/Vite, a separate backend boundary for Rust apps, framework runtimes inside interactive islands, and no compile-time CSS token governance. "
                        <strong>"SvelteKit"</strong>" ships much smaller JS than React/Next.js, yet still runs a JS server/build toolchain and hydrates pages on load unless "<code>"csr"</code>" is disabled ("<a href="/guides/compare#src-14" class=(s::CITE_PHRASE)>"which removes Svelte interactivity"</a>"). "
                        <strong>"Qwik"</strong>" bypasses initial hydration via "<a href="/guides/compare#src-15" class=(s::CITE_PHRASE)>"resumability"</a>" (serialized state + "<code>"$"</code>" QRL lazy chunks), trading hydration for strict serializability rules, micro-chunk debugging, a smaller ecosystem, and still living in Node/JS separate from Rust. Chamfer gives Rust teams that same sub-second HTML baseline inside one Cargo workspace, with zero "<code>"node_modules"</code>" and zero framework runtimes."
                    </p>
                </details>

                <details id="faq-scope" class=(s::FAQ_ITEM)>
                    <summary class=(s::FAQ_SUMMARY)>
                        <span>"Why compile CSS Modules when native CSS @scope is now Baseline?"</span>
                        <span class=(s::FAQ_CHEVRON) aria-hidden="true">"+"</span>
                    </summary>
                    <p class=(s::FAQ_BODY)>
                        "Four reasons: (1) strict static CSP ("<code>"style-src 'self'"</code>") blocks inline "<code>"<style>@scope"</code>" blocks without per-request nonces, which breaks edge CDN caching; (2) naive SSR duplicates inline "<code>"<style>"</code>" tags on every repeated list row; (3) "<strong>"@keyframes do NOT scope inside @scope"</strong>" ("<a href="/guides/compare#src-21" class=(s::CITE_PHRASE)>"MDN @scope"</a>")—animation names stay global, whereas Lightning CSS hashes "<code>"@keyframes"</code>" per module; and (4) "<code>"@scope"</code>" provides zero compile-time token validation, dead-class "<code>"#[deny(dead_code)]"</code>", raw-hex/"<code>"!important"</code>"/rounded-border AST bans, or KB budgets. The same CSP and duplication trade-offs rule out Declarative Shadow DOM (which also blocks global tokens and "<code>"@layer"</code>") and inline helpers like "<code>"css-scope-inline"</code>" / "<code>"surreal"</code>"."
                    </p>
                </details>

                <details id="faq-tailwind-v4" class=(s::FAQ_ITEM)>
                    <summary class=(s::FAQ_SUMMARY)>
                        <span>"Doesn't Tailwind CSS v4's standalone CLI also eliminate Node.js?"</span>
                        <span class=(s::FAQ_CHEVRON) aria-hidden="true">"+"</span>
                    </summary>
                    <p class=(s::FAQ_BODY)>
                        "Yes—Tailwind v4's "<a href="/guides/compare#src-20" class=(s::CITE_PHRASE)>"standalone Oxide CLI"</a>" compiles CSS quickly without Node.js. What it does not solve: (1) v4 raises the browser baseline to "<code>"Safari 16.4+"</code>", "<code>"Chrome 111+"</code>", and "<code>"Firefox 128+"</code>" via un-polyfillable "<code>"@property"</code>", "<code>"color-mix()"</code>", and "<code>"oklch()"</code>" (Chamfer lowers syntax explicitly via Lightning CSS "<code>"Targets"</code>"); (2) the JIT scanner silently ignores misspelled utility classes like "<code>"bg-blu-500"</code>" instead of failing the build; (3) teams must still fetch and pin OS-specific executables outside Cargo, lose legacy JS plugins, and configure "<code>"@source"</code>" directives for external UI libraries or monorepos; and (4) Tailwind only compiles CSS—no semantic "<code>".module.css"</code>" cleanliness, no "<code>".client.js"</code>" bundling, and no zero-eval CSP audits."
                    </p>
                </details>

                <details id="faq-rust-css" class=(s::FAQ_ITEM)>
                    <summary class=(s::FAQ_SUMMARY)>
                        <span>"Why build Chamfer instead of using stylance-rs, turf, or Svelte components?"</span>
                        <span class=(s::FAQ_CHEVRON) aria-hidden="true">"+"</span>
                    </summary>
                    <p class=(s::FAQ_BODY)>
                        <strong>"stylance-rs"</strong>" ("<a href="/guides/compare#src-22" class=(s::CITE_PHRASE)>"basro/stylance-rs"</a>") requires running an external "<code>"stylance-cli"</code>" binary outside "<code>"cargo build"</code>" and omits Lightning CSS target lowering, AST token governance, and "<code>".client.js"</code>" bundling. "
                        <strong>"turf"</strong>" ("<a href="/guides/compare#src-22" class=(s::CITE_PHRASE)>"turf docs.rs"</a>") compiles SCSS/CSS inside proc-macros ("<code>"grass"</code>" + "<code>"lightningcss"</code>"), avoiding a CLI but adding proc-macro compile overhead without design-system AST checks or JS bundling. "
                        <strong>"Svelte 5"</strong>" components still need Node/Vite for SSR, hydrate unless "<code>"csr = false"</code>" disables interactivity ("<a href="/guides/compare#src-14" class=(s::CITE_PHRASE)>"SvelteKit page options"</a>"), and drop native "<code>"<slot>"</code>" projection if compiled as Light-DOM custom elements ("<code>"shadow: 'none'"</code>"). Chamfer keeps typed markup, CSS Modules, AST guardrails, and CSP-safe JS in one Cargo build."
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
        </article>
    }
    .render()
    .into_inner()
}
