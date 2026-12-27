<div align="center">

<h1>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/logo-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="docs/assets/logo-light.svg" />
    <img alt="Chamfer logo" src="docs/assets/logo-light.svg" width="56" height="56" />
  </picture>
  <br />
  Chamfer
</h1>

<p>
  <strong>Zero-Node UI components for Rust servers.</strong><br />
  Colocated <code>hypertext</code> markup, scoped Lightning CSS Modules, AST guardrails, and 35 headless Light-DOM primitives—compiled inside Cargo.
</p>

<p>
  <a href="https://chamfer.ceaseless.software"><img alt="Website" src="https://img.shields.io/badge/website-chamfer.ceaseless.software-1e4d6b?style=flat-square" /></a>
  <a href="LICENSE-MIT"><img alt="License: MIT OR Apache-2.0" src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-1e4d6b?style=flat-square" /></a>
  <img alt="35 Primitives" src="https://img.shields.io/badge/primitives-35-1e4d6b?style=flat-square" />
  <img alt="Zero Node / WASM" src="https://img.shields.io/badge/runtime-0%20Node%20%C2%B7%200%20WASM-b8431e?style=flat-square" />
</p>

<p>
  <a href="https://chamfer.ceaseless.software">Website</a> ·
  <a href="https://chamfer.ceaseless.software/primitives">35 Primitives</a> ·
  <a href="https://chamfer.ceaseless.software/guides/authoring">Authoring Guide</a> ·
  <a href="examples/crud-starter">CRUD Starter</a>
</p>

</div>

<br />

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/hero-dark.png" />
    <source media="(prefers-color-scheme: light)" srcset="docs/assets/hero-light.png" />
    <img alt="Chamfer hero showing typed Rust component anatomy, stat strip, and live page receipt" src="docs/assets/hero-light.png" width="100%" />
  </picture>
</p>

---

## Why Chamfer?

React and Vue won because they organized code around **what a widget does** instead of splitting HTML, CSS, and JS across three distant folders. Most Rust server stacks still force you to pick between global template sprawl or heavy WASM hydration.

Chamfer brings component ergonomics to plain server-rendered Rust:

- **Colocate by widget:** Keep `dialog.rs`, `dialog.module.css`, and `dialog.client.js` in one directory. Delete the folder and the markup, styles, and behavior vanish cleanly.
- **Zero hydration tax:** Emit final HTML once over stateless HTTP (or export static HTML in `0 ms`). No Node runtime, no WASM bundle, and no `<script type="application/json">` hydration blob.
- **Strict static CSP:** Light-DOM Custom Elements bundle into one content-hashed IIFE with zero `eval(`, `new Function(`, `attachShadow(`, or `innerHTML`.
- **Built for AI coding agents:** Cargo catches unknown tokens, raw colors, `!important`, dead CSS classes, and orphan files in ~400 ms before code review.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/explorer-dark.png" />
    <source media="(prefers-color-scheme: light)" srcset="docs/assets/explorer-light.png" />
    <img alt="Side-by-side explorer comparison: traditional 3-folder Rust templates vs Chamfer colocated component folder" src="docs/assets/explorer-light.png" width="100%" />
  </picture>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/ssr-sequence-dark.png" />
    <source media="(prefers-color-scheme: light)" srcset="docs/assets/ssr-sequence-light.png" />
    <img alt="Request to time-to-interactive sequence comparing Client SPA, SSR-bolted SPA, and Chamfer + Rust SSR" src="docs/assets/ssr-sequence-light.png" width="100%" />
  </picture>
</p>

---

## Quick Start

Add `chamfer` as a build dependency, and optionally `chamfer-ui` with only the interactive features your app uses (granular Cargo features tree-shake client JS automatically):

```toml
[dependencies]
hypertext = "0.12.1"
chamfer-ui = { version = "0.1", default-features = false, features = [
    "alert-dialog",
    "data-table",
    "form-validation",
    "garde",
] }

[build-dependencies]
chamfer = "0.1"
```

Wire `build.rs`:

```rust
use chamfer::{compile_styles, CompileConfig};
use std::path::PathBuf;

fn main() {
    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());

    compile_styles(&CompileConfig {
        src_dir: manifest_dir.join("src"),
        token_css_files: vec![manifest_dir.join("static/tokens.css")],
        out_css_path: out_dir.join("app.bundle.css"),
        out_hash_path: out_dir.join("app.bundle.hash"),
        out_rs_path: out_dir.join("styles.rs"),
        out_tokens_rs_path: Some(out_dir.join("tokens.rs")),
        layer_name: Some("app".into()),
        targets: chamfer::modern_targets(),
        max_css_bytes: Some(64 * 1024),
        require_paired_rs: true,
        emit_cargo_directives: true,
    })
    .expect("chamfer CSS compilation failed");
}
```

Colocate a component's stylesheet and view:

```css
/* src/components/card/card.module.css */
.card {
  padding: var(--space-4);
  border: 1px solid var(--border);
  border-radius: var(--radius-md);
  background: var(--surface);
}
```

```rust
// src/components/card/card.rs
use crate::styles::card as s;
use hypertext::prelude::*;

pub fn card(title: &str) -> impl Renderable + '_ {
    rsx! {
        <article class=(s::CARD)>
            <h3>(title)</h3>
        </article>
    }
}
```

---

## Compile-Time Guardrails

Every rule runs inside `build.rs` with zero PostCSS, ESLint, or Node toolchain:

| Guardrail | What Cargo enforces |
| --- | --- |
| **Scoped CSS Modules & `@keyframes`** | Hashes class and keyframe names per module so unrelated components never collide. |
| **Browser target lowering** | `modern_targets()` (Chrome 111 / Firefox 113 / Safari 16.4) lowers `&` nesting, OKLCH, range media queries, and prefixes. |
| **Semantic design tokens** | Rejects `var(--missing)` not declared in `tokens.css` or the module itself, and emits optional typed `tokens.rs`. |
| **No hardcoded colors** | Disallows hex/rgb/hsl/oklch literals and named colors in component CSS (allows `transparent` and `currentColor`). |
| **No `!important` or `composes:`** | Keeps cascade layers predictable; compose classes explicitly in Rust. |
| **No single-side border on `border-radius`** | Prevents pinched/hooked corner rendering artifacts across rounded containers. |
| **Dead CSS & orphan guards** | `#[deny(dead_code)]` flags unused class constants; orphan `.module.css`/`.client.js` files and duplicate stems fail the build. |
| **Strict static CSP JS lints** | Rejects `eval(`, `new Function(`, and `attachShadow(` so apps run cleanly under `script-src 'self'`. |
| **Optional KB budgets** | `max_css_bytes` and `max_js_bytes` fail the build on silent bundle bloat. |

---

## `chamfer-ui` — 35 Headless Primitives

Inspired by Radix UI, Base UI, Reka UI, and shadcn/ui—built strictly for server-rendered Rust with native `<dialog>`/Popover top-layer promotion, zero-shift scroll lock, roving tabindex, and WAI-ARIA roles.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/primitives-dark.png" />
    <source media="(prefers-color-scheme: light)" srcset="docs/assets/primitives-light.png" />
    <img alt="chamfer-ui DataTable primitive with BulkActionBar, sticky header, and live source tabs" src="docs/assets/primitives-light.png" width="100%" />
  </picture>
</p>

| Category | Primitives |
| --- | --- |
| **Actions & Forms** | `Checkbox`, `Switch`, `RadioGroup`, `Slider`, `Field`, `Button`, `Input`, `Textarea`, `Form` (+ `FormErrors`, `FormSummary`), `FileDropzone` |
| **Overlays** | `Dialog`, `AlertDialog`, `Sheet`, `Command` |
| **Menus & Floating** | `Popover`, `DropdownMenu`, `Select`, `Combobox` (sync & async), `Tooltip` |
| **Disclosure & Nav** | `Tabs`, `Accordion`, `Collapsible`, `Breadcrumb`, `Pagination` |
| **Layout & Display** | `Card`, `Badge`, `Avatar`, `Separator`, `Kbd`, `DataTable` (+ `BulkActionBar`) |
| **Feedback & Utilities** | `ToastRegion`, `CopyButton`, `Skeleton`, `Alert`, `Progress` |

**Use it either way:**
- **As a tree-shaken crate:** Enable only the features you need (`default-features = false, features = ["data-table", "form-validation", "alert-dialog", "garde"]`). `examples/crud-starter` ships `< 20 KB` raw JS.
- **Copy-paste (`shadcn` style):** Every `/primitives/<slug>` page includes live `Usage (.rs)`, `Styles (.css)`, `*.rs`, and `*.client.js` tabs ready to copy straight into your project.

---

## Workspace Layout

- `crates/chamfer` — Build-time compiler crate (`compile_styles`, `compile_client_js`, `modern_targets`, AST guardrails).
- `crates/chamfer-ui` — 35 headless SSR + Light-DOM primitives with Cargo feature JS tree-shaking and optional `garde`/`validator` form adapters.
- `examples/crud-starter` — Working Axum CRUD starter demonstrating selective features, `garde` 422 validation, `DataTable` sorting, and `AlertDialog` bulk delete.
- `site/` — Standalone showcase & docs site (`chamfer-site`) with dual-mode Axum `--dev` CSS hot-swap and `0 ms`-runtime static export (`export dist`).

## Local Development

```bash
# Run showcase site with live CSS hot-swap
cargo run -p chamfer-site -- serve --dev

# Export static site (HTML, hashed CSS/JS, fonts, llms.txt)
cargo run -p chamfer-site -- export site/dist

# Verify workspace
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo test -p chamfer-ui --all-features
```

## License

Dual-licensed under `MIT OR Apache-2.0` at your option. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).

Built by **Ceaseless Software** · [chamfer.ceaseless.software](https://chamfer.ceaseless.software)
