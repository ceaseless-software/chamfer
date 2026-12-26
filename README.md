# Chamfer

Compile-time CSS Modules, Light-DOM client JS bundling, typed CSS token constants, and AST guardrails for server-rendered Rust.

- **Website:** https://chamfer.ceaseless.software
- **Repository:** https://github.com/ceaseless-software/chamfer

Chamfer lets you colocate each component's Rust view, `*.module.css`, and `*.client.js` in one directory. At build time (`build.rs`), it parses stylesheets with `lightningcss`, hashes class names and `@keyframes`, lowers modern CSS syntax for configured browser targets, enforces design-system guardrails, emits typed Rust constants (`styles.rs` and optional `tokens.rs`), and enforces optional CSS/JS bundle size budgets.

## Workspace layout

- `crates/chamfer` — The build-time compiler crate (`compile_styles`, `compile_client_js`, `modern_targets`, AST selector guardrails).
- `crates/chamfer-ui` — 35 headless, WAI-ARIA accessible SSR + Light-DOM primitives with per-component Cargo feature JS tree-shaking (`default = ["all"]`) and optional `garde`/`validator` form adapters.
- `examples/crud-starter` — Working Axum CRUD starter using selective `chamfer-ui` features, `garde` 422 validation with `FormErrors`/`FormSummary`, `DataTable` sorting, and `AlertDialog` bulk delete.
- `site/` — Standalone showcase site (`chamfer-site`) demonstrating headless primitives, dual-mode Axum serving with `--dev` hot-swap CSS, and static export (`export dist`).

## What Chamfer enforces

- **Scoped CSS Modules & `@keyframes`:** Class names and keyframe names are hashed per module; global selector leaks and class-constant collisions fail the build.
- **Browser target lowering:** `modern_targets()` (Chrome 111 / Firefox 113 / Safari 16.4) lowers native `&` nesting, OKLCH, range media queries, and vendor prefixes.
- **Typed `tokens.rs`:** Optional emission of `pub const` CSS custom property names from your token stylesheets.
- **Design-system & security guardrails:** Rejects `!important`, hardcoded colors, single-side borders paired with `border-radius`, orphan CSS/JS files, disallowed `:global(...)` selectors, and `attachShadow(`.
- **Bundle size budgets:** Optional `max_css_bytes` and `max_js_bytes` compile-time gates.

## Running the showcase site

```bash
# Run with live CSS hot-swap
cargo run -p chamfer-site -- serve --dev

# Export static files (HTML, hashed CSS/JS, fonts)
cargo run -p chamfer-site -- export site/dist

# Verify workspace
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## License

Dual-licensed under `MIT OR Apache-2.0` at your option. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
