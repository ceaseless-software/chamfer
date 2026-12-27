use crate::{
    kit_styles::primitives_page as p,
    site::code_block::{highlight_code, HighlightTone},
    styles::page as page_styles,
};
use chamfer_ui::{CopyButton, TabItem, TabOrientation, Tabs};
use hypertext::{prelude::*, Raw};

pub const DEFAULT_SLUG: &str = "button";
pub const DEFAULT_GUIDE_SLUG: &str = "authoring";

pub const CATEGORIES: &[&str] = &[
    "Actions & Forms",
    "Overlays",
    "Menus & Floating",
    "Disclosure & Nav",
    "Layout & Display",
    "Feedback & Utilities",
];

pub const GUIDE_SLUGS: &[(&str, &str)] = &[
    ("authoring", "Build your own component"),
    ("testing", "Component testing"),
    ("cookbook", "Modern CSS & build.rs cookbook"),
    ("askama", "Askama reality check"),
    ("compare", "Stack-by-stack comparison"),
    ("faq", "Frequently asked questions"),
];

pub struct PrimitiveDoc {
    pub slug: &'static str,
    pub category: &'static str,
    pub title: &'static str,
    pub tag: &'static str,
    pub keyboard: &'static str,
    pub summary: &'static str,
    pub usage_rs: &'static str,
    pub example_css: &'static str,
    pub source_rs_name: &'static str,
    pub source_rs: &'static str,
    pub source_js: Option<(&'static str, &'static str)>,
    pub props: &'static [(&'static str, &'static str, &'static str)],
    pub data_attrs: &'static [&'static str],
}

pub fn primitive_slugs() -> Vec<&'static str> {
    DOCS.iter().map(|d| d.slug).collect()
}

pub fn guide_slugs() -> Vec<&'static str> {
    GUIDE_SLUGS.iter().map(|(s, _)| *s).collect()
}

pub fn find_doc(slug: &str) -> Option<&'static PrimitiveDoc> {
    DOCS.iter().find(|d| d.slug == slug)
}

pub fn is_valid_slug(slug: &str) -> bool {
    find_doc(slug).is_some()
}

pub fn is_valid_guide_slug(slug: &str) -> bool {
    GUIDE_SLUGS.iter().any(|(s, _)| *s == slug)
}

pub fn guide_title(slug: &str) -> Option<&'static str> {
    GUIDE_SLUGS
        .iter()
        .find(|(s, _)| *s == slug)
        .map(|(_, t)| *t)
}

pub fn slug_title(slug: &str) -> &str {
    find_doc(slug).map(|d| d.title).unwrap_or(slug)
}

fn render_code_panel(file_label: &str, code: &str, ext: &str) -> String {
    let highlighted = highlight_code(code, ext, &[], HighlightTone::Neutral)
        .replace(page_styles::CODE_LINE_NUM, p::CODE_LINE_NUM)
        .replace(page_styles::CODE_LINE_TEXT, p::CODE_LINE_TEXT)
        .replace(page_styles::CODE_LINE, p::CODE_LINE);
    rsx! {
        <div class=(p::CODE_WRAP)>
            <div class=(p::CODE_BAR)>
                <span class=(p::CODE_FILE)>(file_label)</span>
                (CopyButton {
                    text: code.into(),
                    label: "Copy".into(),
                    copied_label: "Copied".into(),
                    button_class: Some(p::COPY_BTN.into()),
                })
            </div>
            <pre class=(p::CODE_PRE)><code>(Raw::dangerously_create(highlighted.as_str()))</code></pre>
        </div>
    }
    .render()
    .into_inner()
}

pub fn render_authoring_tabs() -> impl Renderable {
    let rs = r#"#[derive(Clone)]
pub struct Rating {
    pub name: String,
    pub value: u8,
    pub root_class: Option<String>,
    pub star_class: Option<String>,
}

impl Renderable for Rating {
    fn render_to(&self, buf: &mut hypertext::Buffer) {
        rsx! {
            <ch-rating
                data-value=(self.value.to_string())
                class=(self.root_class.as_deref())
            >
                @for n in 1..=5u8 {
                    <button
                        type="button"
                        aria-label=(format!("{n} stars"))
                        aria-pressed=(if n <= self.value {
                            "true"
                        } else {
                            "false"
                        })
                        data-star=(n.to_string())
                        data-state=(if n <= self.value {
                            "active"
                        } else {
                            "inactive"
                        })
                        class=(self.star_class.as_deref())
                    >(n.to_string())</button>
                }
                <input
                    type="hidden"
                    name=(self.name.as_str())
                    value=(self.value.to_string())
                />
            </ch-rating>
        }.render_to(buf);
    }
}"#;

    let css = r#".root {
  display: inline-flex;
  gap: 6px;
}

.star {
  padding: 6px 10px;
  border: 1px solid var(--site-border);
  border-radius: var(--radius-sm);
  background: var(--site-surface);
  color: var(--site-ink-2);
  cursor: pointer;

  &[data-state="active"] {
    background: var(--site-accent-soft);
    border-color: var(--site-accent);
    color: var(--site-accent);
  }
}"#;

    let js = r#"class ChRating extends HTMLElement {
  connectedCallback() {
    this._ac?.abort();
    const ac = new AbortController();
    this._ac = ac;
    const input = this.querySelector('input');
    const btns = [...this.querySelectorAll('[data-star]')];
    for (const btn of btns) {
      btn.addEventListener('click', () => {
        const val = Number(btn.dataset.star || '0');
        if (input) input.value = String(val);
        for (const b of btns) {
          const on = Number(b.dataset.star || '0') <= val;
          b.dataset.state = on ? 'active' : 'inactive';
          b.setAttribute('aria-pressed', String(on));
        }
      }, { signal: ac.signal });
    }
  }
  disconnectedCallback() {
    this._ac?.abort();
  }
}
if (!customElements.get('ch-rating')) {
  customElements.define('ch-rating', ChRating);
}"#;

    Tabs {
        id_prefix: "authoring-tabs".into(),
        aria_label: "Reusable component example".into(),
        orientation: TabOrientation::Horizontal,
        items: vec![
            TabItem {
                id: "rs".into(),
                label: "rating.rs".into(),
                content: render_code_panel("rating.rs", rs, "rs"),
                is_code: false,
                is_raw_html: true,
            },
            TabItem {
                id: "css".into(),
                label: "rating.module.css".into(),
                content: render_code_panel("rating.module.css", css, "css"),
                is_code: false,
                is_raw_html: true,
            },
            TabItem {
                id: "js".into(),
                label: "rating.client.js".into(),
                content: render_code_panel("rating.client.js", js, "js"),
                is_code: false,
                is_raw_html: true,
            },
        ],
        root_class: Some(p::DOC_TABS_ROOT.into()),
        list_class: Some(p::DOC_TABS_LIST.into()),
        tab_class: Some(p::DOC_TAB_BTN.into()),
        panel_class: Some(p::DOC_TAB_PANEL.into()),
        code_class: None,
    }
}

pub fn render_testing_tabs() -> impl Renderable {
    let rs = r#"#[test]
fn rating_renders_accessible_buttons_and_initial_state() {
    let html = Rating {
        name: "score".into(),
        value: 3,
        root_class: None,
        star_class: None,
    }
    .render()
    .into_inner();
    assert!(html.contains("aria-label=\"3 stars\""));
    assert!(html.contains("aria-pressed=\"true\""));
    assert!(html.contains("name=\"score\" value=\"3\""));
}"#;

    let mjs = r#"// Run against any route rendering your Chamfer component:
const star4 = page.getByRole('button', { name: '4 stars' });
await star4.click();
const pressed = await star4.getAttribute('aria-pressed');
const value = await page.locator('input[name="score"]')
  .inputValue();
// Zero data-* selectors: proves accessibility wiring works
if (pressed !== 'true' || value !== '4') {
  throw new Error('Rating did not update');
}"#;

    Tabs {
        id_prefix: "testing-tabs".into(),
        aria_label: "Component testing examples".into(),
        orientation: TabOrientation::Horizontal,
        items: vec![
            TabItem {
                id: "rust".into(),
                label: "cargo test (.rs)".into(),
                content: render_code_panel("lib.rs", rs, "rs"),
                is_code: false,
                is_raw_html: true,
            },
            TabItem {
                id: "pw".into(),
                label: "Playwright (.mjs)".into(),
                content: render_code_panel("site/e2e/primitives.mjs", mjs, "js"),
                is_code: false,
                is_raw_html: true,
            },
        ],
        root_class: Some(p::DOC_TABS_ROOT.into()),
        list_class: Some(p::DOC_TABS_LIST.into()),
        tab_class: Some(p::DOC_TAB_BTN.into()),
        panel_class: Some(p::DOC_TAB_PANEL.into()),
        code_class: None,
    }
}

pub fn render_doc_tabs(doc: &PrimitiveDoc) -> impl Renderable {
    let usage_html = render_code_panel(
        &format!("{}.rs", doc.slug.replace('-', "_")),
        doc.usage_rs,
        "rs",
    );

    let props_html = rsx! {
        <div class=(p::PROPS_WRAP)>
            <table class=(p::PROP_TABLE)>
                <thead>
                    <tr>
                        <th scope="col">"Prop"</th>
                        <th scope="col">"Type"</th>
                        <th scope="col">"Notes"</th>
                    </tr>
                </thead>
                <tbody>
                    @for (name, ty, notes) in doc.props {
                        <tr>
                            <th scope="row"><code>(*name)</code></th>
                            <td><code>(*ty)</code></td>
                            <td>(*notes)</td>
                        </tr>
                    }
                </tbody>
            </table>
            <div class=(p::ATTR_STRIP)>
                @for attr in doc.data_attrs {
                    <span class=(p::ATTR_PILL)>(*attr)</span>
                }
            </div>
        </div>
    }
    .render()
    .into_inner();

    let styles_html = render_code_panel(
        &format!("{}.module.css", doc.slug.replace('-', "_")),
        doc.example_css,
        "css",
    );

    let mut items = vec![
        TabItem {
            id: "usage".into(),
            label: "Usage (.rs)".into(),
            content: usage_html,
            is_code: false,
            is_raw_html: true,
        },
        TabItem {
            id: "styles".into(),
            label: "Styles (.css)".into(),
            content: styles_html,
            is_code: false,
            is_raw_html: true,
        },
        TabItem {
            id: "props".into(),
            label: "Props & API".into(),
            content: props_html,
            is_code: false,
            is_raw_html: true,
        },
        TabItem {
            id: "source-rs".into(),
            label: doc.source_rs_name.into(),
            content: render_code_panel(
                &format!("crates/chamfer-ui/src/{}", doc.source_rs_name),
                doc.source_rs,
                "rs",
            ),
            is_code: false,
            is_raw_html: true,
        },
    ];
    if let Some((js_name, js_src)) = doc.source_js {
        items.push(TabItem {
            id: "source-js".into(),
            label: js_name.into(),
            content: render_code_panel(&format!("crates/chamfer-ui/src/{js_name}"), js_src, "js"),
            is_code: false,
            is_raw_html: true,
        });
    }

    Tabs {
        id_prefix: format!("doc-{}", doc.slug),
        aria_label: format!("{} documentation", doc.title),
        orientation: TabOrientation::Horizontal,
        items,
        root_class: Some(p::DOC_TABS_ROOT.into()),
        list_class: Some(p::DOC_TABS_LIST.into()),
        tab_class: Some(p::DOC_TAB_BTN.into()),
        panel_class: Some(p::DOC_TAB_PANEL.into()),
        code_class: None,
    }
}

pub const DOCS: &[PrimitiveDoc] = &[
    // ── Overlays ──────────────────────────────────────────────────────────────
    PrimitiveDoc {
        slug: "dialog",
        category: "Overlays",
        title: "Dialog",
        tag: "<ch-dialog>",
        keyboard: "Esc closes · focus restored",
        summary: "Native top-layer modal <dialog> with smooth scale/backdrop transitions and Light-DOM lifecycle cleanup.",
        usage_rs: r#"Dialog {
    id: "edit-profile".into(),
    title: "Edit profile".into(),
    close_label: "Close dialog".into(),
    dialog_class: Some(s::DIALOG.into()),
    header_class: Some(s::DIALOG_HEAD.into()),
    title_class: Some(s::DIALOG_TITLE.into()),
    close_class: Some(s::BTN.into()),
    body_class: Some(s::DIALOG_BODY.into()),
    children: rsx! { <p>"Modal content here."</p> },
}"#,
        example_css: r#".dialog {
  max-width: 440px;
  width: calc(100% - 32px);
  padding: 0;
  border: 1px solid var(--site-border-strong);
  border-radius: var(--radius-md);
  background: var(--site-surface);
  color: var(--site-ink);
  box-shadow: var(--site-shadow-md);
  overscroll-behavior: contain;
  opacity: 0;
  transition-property: opacity, transform, display, overlay;
  transition-duration: 200ms;
  transition-timing-function: var(--ease-out);
  transition-behavior: allow-discrete;
  transform: scale(0.95);
}

.dialog::backdrop {
  overflow: hidden;
  overscroll-behavior: contain;
  background-color: transparent;
  backdrop-filter: blur(0px);
  transition-property: background-color, backdrop-filter, display, overlay;
  transition-duration: 200ms;
  transition-behavior: allow-discrete;
}

.dialog[open]:where(:not([data-closing])) {
  opacity: 1;
  transform: scale(1);

  @starting-style {
    opacity: 0;
    transform: scale(0.95);
  }

  &::backdrop {
    background-color: var(--site-backdrop);
    backdrop-filter: blur(2px);
  }
}

.dialog[data-nested-dialog-open] {
  transform: scale(calc(1 - 0.05 * var(--nested-dialogs, 1)))
    translateY(calc(-10px * var(--nested-dialogs, 1)));
}

.dialogHead {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 14px 18px;
  border-bottom: 1px solid var(--site-border);
}

.dialogTitle {
  margin: 0;
  font-size: 1rem;
}

.dialogBody {
  padding: 16px 18px;
  color: var(--site-ink-2);
}"#,
        source_rs_name: "dialog.rs",
        source_rs: include_str!("../../crates/chamfer-ui/src/dialog.rs"),
        source_js: Some(("dialog.client.js", include_str!("../../crates/chamfer-ui/src/dialog.client.js"))),
        props: &[
            ("id", "String", "Matched by [data-open-dialog=\"<id>\"]"),
            ("title", "String", "Wired to aria-labelledby"),
            ("close_label", "String", "Accessible label for close button"),
            ("children", "R: Renderable", "Any hypertext body content"),
            ("*_class", "Option<String>", "dialog, header, title, close, body"),
        ],
        data_attrs: &["data-state", "data-closing", "data-nested", "--nested-dialogs"],
    },
    PrimitiveDoc {
        slug: "alert-dialog",
        category: "Overlays",
        title: "AlertDialog",
        tag: "<ch-alert-dialog>",
        keyboard: "Backdrop locked · Esc optional",
        summary: "Destructive confirmation modal using role=\"alertdialog\" with backdrop-click lock and explicit action buttons.",
        usage_rs: r#"AlertDialog {
    id: "delete-post".into(),
    title: "Delete this item?".into(),
    description: Some("This cannot be undone.".into()),
    close_on_escape: true,
    dialog_class: Some(s::ALERT_DIALOG.into()),
    title_class: Some(s::ALERT_TITLE.into()),
    description_class: Some(s::ALERT_DESC.into()),
    body_class: Some(s::ALERT_BODY.into()),
    children: rsx! {
        <button data-alert-cancel>"Cancel"</button>
        <button data-alert-action>"Confirm"</button>
    },
}"#,
        example_css: r#".alertDialog {
  max-width: 440px;
  width: calc(100% - 32px);
  padding: 20px 22px;
  border: 1px solid var(--site-border-strong);
  border-radius: var(--radius-md);
  background: var(--site-surface);
  color: var(--site-ink);
  box-shadow: var(--site-shadow-md);
  overscroll-behavior: contain;
  opacity: 0;
  transition-property: opacity, transform, display, overlay;
  transition-duration: 200ms;
  transition-timing-function: var(--ease-out);
  transition-behavior: allow-discrete;
  transform: scale(0.95);
}

.alertDialog::backdrop {
  overflow: hidden;
  overscroll-behavior: contain;
  background-color: transparent;
  transition-property: background-color, display, overlay;
  transition-duration: 200ms;
  transition-behavior: allow-discrete;
}

.alertDialog[open]:where(:not([data-closing])) {
  opacity: 1;
  transform: scale(1);

  @starting-style {
    opacity: 0;
    transform: scale(0.95);
  }

  &::backdrop {
    background-color: var(--site-backdrop);
  }
}

.alertTitle {
  margin: 0 0 8px;
  font-size: 1.05rem;
  font-weight: 700;
}

.alertDesc {
  margin: 0 0 18px;
  font-size: 0.88rem;
  color: var(--site-ink-2);
}

.alertBody {
  padding: 0;
}"#,
        source_rs_name: "alert_dialog.rs",
        source_rs: include_str!("../../crates/chamfer-ui/src/alert_dialog.rs"),
        source_js: Some(("alert_dialog.client.js", include_str!("../../crates/chamfer-ui/src/alert_dialog.client.js"))),
        props: &[
            ("id", "String", "Matched by [data-open-alert-dialog=\"<id>\"]"),
            ("title", "String", "Wired to aria-labelledby"),
            ("description", "Option<String>", "Wired to aria-describedby"),
            ("close_on_escape", "bool", "Prevents Esc dismiss when false"),
            ("children", "R: Renderable", "Action row with cancel/action attrs"),
        ],
        data_attrs: &["role=\"alertdialog\"", "data-state", "data-closing", "data-alert-cancel"],
    },
    PrimitiveDoc {
        slug: "sheet",
        category: "Overlays",
        title: "Sheet",
        tag: "<ch-dialog data-sheet>",
        keyboard: "Esc closes · backdrop click",
        summary: "Edge-sliding drawer built on native <dialog> and <ch-dialog>—zero extra JS, inherits scroll lock and Escape stack.",
        usage_rs: r#"Sheet {
    id: "filters".into(),
    title: "Filter results".into(),
    description: Some("Adjust visibility.".into()),
    close_label: "Close sheet".into(),
    side: SheetSide::Right,
    dialog_class: Some(s::SHEET_DIALOG.into()),
    header_class: Some(s::DIALOG_HEAD.into()),
    title_class: Some(s::DIALOG_TITLE.into()),
    close_class: Some(s::DIALOG_CLOSE.into()),
    body_class: Some(s::DIALOG_BODY.into()),
    children: rsx! { <p>"Filters here."</p> },
}"#,
        example_css: r#".sheetDialog {
  position: fixed;
  inset: 0 0 0 auto;
  margin: 0;
  width: min(320px, 90vw);
  height: 100dvh;
  max-height: 100dvh;
  padding: 0;
  border: 0;
  border-left: 1px solid var(--site-border-strong);
  background: var(--site-surface);
  color: var(--site-ink);
  box-shadow: var(--site-shadow-md);
  overscroll-behavior: contain;
  transform: translateX(100%);
  transition-property: transform, display, overlay;
  transition-duration: 220ms;
  transition-timing-function: var(--ease-out);
  transition-behavior: allow-discrete;

  &::backdrop {
    overflow: hidden;
    overscroll-behavior: contain;
    background-color: transparent;
    transition-property: background-color, display, overlay;
    transition-duration: 220ms;
    transition-behavior: allow-discrete;
  }

  &[open]:where(:not([data-closing])) {
    display: flex;
    flex-direction: column;
    transform: translateX(0);

    @starting-style {
      transform: translateX(100%);
    }

    &::backdrop {
      background-color: var(--site-backdrop);
    }
  }

  &[data-side="left"] {
    inset: 0 auto 0 0;
    border-left: 0;
    border-right: 1px solid var(--site-border-strong);
    transform: translateX(-100%);

    &[open]:where(:not([data-closing])) {
      transform: translateX(0);

      @starting-style {
        transform: translateX(-100%);
      }
    }
  }
}"#,
        source_rs_name: "sheet.rs",
        source_rs: include_str!("../../crates/chamfer-ui/src/sheet.rs"),
        source_js: None,
        props: &[
            ("id", "String", "Matched by [data-open-dialog=\"<id>\"]"),
            ("side", "SheetSide", "Right, Left, Top, or Bottom"),
            ("title", "String", "Wired to aria-labelledby"),
            ("description", "Option<String>", "Wired to aria-describedby"),
            ("children", "R: Renderable", "Any hypertext drawer body"),
        ],
        data_attrs: &["data-sheet", "data-side", "data-state", "data-closing"],
    },
    PrimitiveDoc {
        slug: "command",
        category: "Overlays",
        title: "Command",
        tag: "<ch-command>",
        keyboard: "⌘K / Ctrl+K · Arrow · Enter",
        summary: "Grouped modal command palette with live search filtering, empty group hiding, keyboard shortcuts, and Escape stack.",
        usage_rs: r##"Command {
    id: "cmd".into(),
    placeholder: "Jump to...".into(),
    empty_text: "No match.".into(),
    shortcut_key: Some("k".into()),
    items: vec![CommandItem {
        id: "go-slider".into(),
        label: "Slider".into(),
        href: Some("/primitives/slider".into()),
        group: Some("Form Controls".into()),
        shortcut: None,
        disabled: false,
    }],
    dialog_class: Some(s::CMD_DIALOG.into()),
    input_class: Some(s::CMD_INPUT.into()),
    list_class: Some(s::CMD_LIST.into()),
    ..Default::default()
}"##,
        example_css: r#".cmdDialog {
  width: min(520px, calc(100% - 32px));
  padding: 0;
  border: 1px solid var(--site-border-strong);
  border-radius: var(--radius-md);
  background: var(--site-surface);
  color: var(--site-ink);
  box-shadow: var(--site-shadow-md);
  overflow: hidden;

  &::backdrop {
    background: var(--site-backdrop);
  }
}

.cmdInput {
  box-sizing: border-box;
  width: 100%;
  padding: 14px 16px;
  border: 0;
  border-bottom: 1px solid var(--site-border);
  background: var(--site-surface);
  color: var(--site-ink);
  font-size: 0.92rem;
  outline: none;

  &:focus {
    border-bottom-color: var(--site-accent);
  }
}

.cmdList {
  max-height: min(360px, 60dvh);
  overflow-y: auto;
  padding: 8px;
  scroll-padding-block: 8px;
}"#,
        source_rs_name: "command.rs",
        source_rs: include_str!("../../crates/chamfer-ui/src/command.rs"),
        source_js: Some(("command.client.js", include_str!("../../crates/chamfer-ui/src/command.client.js"))),
        props: &[
            ("id", "String", "Matched by [data-open-command=\"<id>\"]"),
            ("shortcut_key", "Option<String>", "Global Cmd/Ctrl + key opener"),
            ("items", "Vec<CommandItem>", "Grouped links or action buttons"),
            ("empty_text", "String", "Shown when no items match query"),
            ("*_class", "Option<String>", "dialog, input, list, group, item"),
        ],
        data_attrs: &["data-shortcut", "data-command-item", "data-highlighted"],
    },
    // ── Menus & Floating ──────────────────────────────────────────────────────
    PrimitiveDoc {
        slug: "popover",
        category: "Menus & Floating",
        title: "Popover",
        tag: "<ch-popover>",
        keyboard: "Esc closes · outside click",
        summary: "Collision-aware floating panel with origin-aware scale/fade transitions and viewport-edge flipping.",
        usage_rs: r#"Popover {
    id: "filters".into(),
    trigger_label: "Open popover".into(),
    side: PopoverSide::Bottom,
    align: PopoverAlign::Start,
    root_class: Some(s::FLOAT_ROOT.into()),
    trigger_class: Some(s::BTN.into()),
    panel_class: Some(s::FLOAT_PANEL.into()),
    children: "Contextual actions and controls.",
}"#,
        example_css: r#".floatRoot {
  position: relative;
  display: inline-block;
}

.floatPanel {
  position: fixed;
  inset: auto;
  margin: 0;
  z-index: 50;
  min-width: 240px;
  max-width: 280px;
  padding: 12px 14px;
  border: 1px solid var(--site-border-strong);
  border-radius: var(--radius-sm);
  background: var(--site-surface);
  color: var(--site-ink-2);
  font-size: 0.86rem;
  line-height: 1.5;
  box-shadow: var(--site-shadow-md);
  transform-origin: var(--transform-origin, top left);
  max-height: min(320px, var(--available-height, 320px));
  overflow-y: auto;
  transition: opacity 150ms var(--ease-out), transform 150ms var(--ease-out);

  @starting-style {
    opacity: 0;
    transform: translateY(-4px) scale(0.96);
  }

  &[hidden],
  &[data-closing] {
    opacity: 0;
    transform: translateY(-4px) scale(0.96);
  }

  &[hidden] {
    display: none;
  }
}"#,
        source_rs_name: "popover.rs",
        source_rs: include_str!("../../crates/chamfer-ui/src/popover.rs"),
        source_js: Some(("popover.client.js", include_str!("../../crates/chamfer-ui/src/popover.client.js"))),
        props: &[
            ("id", "String", "Panel ID wired to aria-controls"),
            ("side", "PopoverSide", "Top, Bottom, Left, Right (auto-flips)"),
            ("align", "PopoverAlign", "Start, Center, End"),
            ("children", "R: Renderable", "Popover body content"),
            ("*_class", "Option<String>", "root, trigger, panel"),
        ],
        data_attrs: &["popover=\"manual\"", "--available-height", "--transform-origin", "data-side"],
    },
    PrimitiveDoc {
        slug: "dropdown-menu",
        category: "Menus & Floating",
        title: "DropdownMenu",
        tag: "<ch-menu>",
        keyboard: "ArrowUp/Down · typeahead · Esc",
        summary: "ARIA menu button with roving focus, pointer hover highlighting, disabled items, separators, and typeahead.",
        usage_rs: r#"DropdownMenu {
    id: "row-actions".into(),
    trigger_label: "Actions".into(),
    items: vec![
        MenuEntry::Label("View".into()),
        MenuEntry::Checkbox {
            id: "lines".into(),
            label: "Line numbers".into(),
            checked: true,
            disabled: false,
        },
        MenuEntry::Separator,
        MenuEntry::Item {
            id: "edit".into(),
            label: "Edit".into(),
            href: None,
            disabled: false,
        },
    ],
    root_class: Some(s::FLOAT_ROOT.into()),
    trigger_class: Some(s::MENU_TRIGGER.into()),
    menu_class: Some(s::MENU_LIST.into()),
    item_class: Some(s::MENU_ITEM.into()),
    label_class: Some(s::MENU_LABEL.into()),
    separator_class: Some(s::MENU_SEP.into()),
}"#,
        example_css: r#".menuList {
  position: fixed;
  inset: auto;
  margin: 0;
  z-index: 50;
  display: flex;
  flex-direction: column;
  min-width: 210px;
  padding: 6px;
  border: 1px solid var(--site-border-strong);
  border-radius: var(--radius-sm);
  background: var(--site-surface);
  color: var(--site-ink);
  box-shadow: var(--site-shadow-md);
  transform-origin: var(--transform-origin, top left);
  max-height: min(320px, var(--available-height, 320px));
  overflow-y: auto;

  &[hidden] {
    display: none;
  }
}

.menuLabel {
  padding: 5px 10px 3px;
  font-family: var(--font-mono);
  font-size: 0.68rem;
  font-weight: 600;
  text-transform: uppercase;
  letter-spacing: 0.06em;
  color: var(--site-ink-3);
}

.menuItem {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 7px 10px;
  border: 0;
  border-radius: var(--radius-sm);
  background: transparent;
  color: var(--site-ink);
  font-size: 0.86rem;
  cursor: pointer;

  &[data-highlighted] {
    background: var(--site-accent-soft);
    color: var(--site-accent);
  }

  &[role="menuitemcheckbox"][aria-checked="true"]::after {
    content: "✓";
    color: var(--site-accent);
  }

  &[data-disabled] {
    opacity: 0.45;
    cursor: not-allowed;
  }

  &[hidden] {
    display: none;
  }
}

.menuSep {
  height: 1px;
  margin: 4px 0;
  background: var(--site-border);
}"#,
        source_rs_name: "dropdown_menu.rs",
        source_rs: include_str!("../../crates/chamfer-ui/src/dropdown_menu.rs"),
        source_js: Some(("dropdown_menu.client.js", include_str!("../../crates/chamfer-ui/src/dropdown_menu.client.js"))),
        props: &[
            ("id", "String", "Menu ID wired to aria-controls"),
            ("trigger_label", "String", "Button text"),
            ("items", "Vec<MenuEntry>", "Item (button or href link) / Separator"),
            ("*_class", "Option<String>", "root, trigger, menu, item, separator"),
        ],
        data_attrs: &["popover=\"manual\"", "role=\"menuitemcheckbox\"", "data-highlighted"],
    },
    PrimitiveDoc {
        slug: "select",
        category: "Menus & Floating",
        title: "Select",
        tag: "<ch-select>",
        keyboard: "ArrowUp/Down · typeahead · Enter",
        summary: "Accessible listbox select with hidden form input, animated popover list, checkmark indicator, and rotating caret.",
        usage_rs: r#"Select {
    id: "skin".into(),
    name: "theme".into(),
    placeholder: "Choose a skin".into(),
    value: Some("mist".into()),
    options: vec![SelectOption {
        value: "mist".into(),
        label: "Nordic Mist".into(),
        disabled: false,
    }],
    root_class: Some(s::FLOAT_ROOT.into()),
    trigger_class: Some(s::SELECT_TRIGGER.into()),
    list_class: Some(s::SELECT_LIST.into()),
    option_class: Some(s::SELECT_OPTION.into()),
}"#,
        example_css: r#".selectTrigger {
  display: inline-flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  min-width: 180px;
  padding: 7px 12px;
  border: 1px solid var(--site-border-strong);
  border-radius: var(--radius-sm);
  background: var(--site-surface);
  color: var(--site-ink);
  font-size: 0.86rem;
  cursor: pointer;
}

.selectList {
  position: fixed;
  inset: auto;
  margin: 0;
  padding: 4px;
  list-style: none;
  z-index: 50;
  min-width: var(--anchor-width, 180px);
  max-height: min(320px, var(--available-height, 320px));
  overflow-y: auto;
  border: 1px solid var(--site-border-strong);
  border-radius: var(--radius-sm);
  background: var(--site-surface);
  color: var(--site-ink);
  box-shadow: var(--site-shadow-md);
  transform-origin: var(--transform-origin, top left);

  &[hidden] {
    display: none;
  }
}

.selectOption {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 7px 10px;
  border-radius: var(--radius-sm);
  font-size: 0.86rem;
  cursor: pointer;

  &[data-highlighted] {
    background: var(--site-accent-soft);
    color: var(--site-accent);
  }

  &[data-state="checked"] {
    font-weight: 700;

    &::after {
      content: "✓";
      color: var(--site-accent);
    }
  }

  &[hidden] {
    display: none;
  }
}"#,
        source_rs_name: "select.rs",
        source_rs: include_str!("../../crates/chamfer-ui/src/select.rs"),
        source_js: Some(("select.client.js", include_str!("../../crates/chamfer-ui/src/select.client.js"))),
        props: &[
            ("id / name", "String", "Trigger ID and hidden input name"),
            ("placeholder", "String", "Shown when value is None"),
            ("value", "Option<String>", "Currently selected option value"),
            ("options", "Vec<SelectOption>", "value, label, disabled"),
            ("*_class", "Option<String>", "root, trigger, list, option"),
        ],
        data_attrs: &["popover=\"manual\"", "--anchor-width", "--available-height", "data-highlighted"],
    },
    PrimitiveDoc {
        slug: "combobox",
        category: "Menus & Floating",
        title: "Combobox",
        tag: "<ch-combobox>",
        keyboard: "Type filters · Arrow · Enter",
        summary: "Searchable autocomplete listbox in native top layer (popover=\"manual\") with aria-activedescendant and empty state.",
        usage_rs: r#"Combobox {
    id: "crate-pick".into(),
    name: "crate".into(),
    placeholder: "Search crates...".into(),
    empty_text: "No matching crate.".into(),
    value: None,
    options: vec![SelectOption {
        value: "axum".into(),
        label: "Axum".into(),
        disabled: false,
    }],
    root_class: Some(s::FLOAT_ROOT.into()),
    input_class: Some(s::FIELD_INPUT.into()),
    list_class: Some(s::SELECT_LIST.into()),
    option_class: Some(s::SELECT_OPTION.into()),
    empty_class: Some(s::FIELD_HINT.into()),
}"#,
        example_css: r#".fieldInput {
  padding: 8px 10px;
  border: 1px solid var(--site-border-strong);
  border-radius: var(--radius-sm);
  background: var(--site-surface);
  color: var(--site-ink);
  font-size: 0.9rem;
}

.selectList {
  position: fixed;
  inset: auto;
  margin: 0;
  padding: 4px;
  list-style: none;
  z-index: 50;
  min-width: var(--anchor-width, 180px);
  max-height: min(320px, var(--available-height, 320px));
  overflow-y: auto;
  border: 1px solid var(--site-border-strong);
  border-radius: var(--radius-sm);
  background: var(--site-surface);
  box-shadow: var(--site-shadow-md);

  &[hidden] {
    display: none;
  }
}

.selectOption {
  padding: 7px 10px;
  border-radius: var(--radius-sm);
  font-size: 0.86rem;
  cursor: pointer;

  &[data-highlighted] {
    background: var(--site-accent-soft);
    color: var(--site-accent);
  }
}

.fieldHint {
  margin: 0;
  padding: 6px 10px;
  font-size: 0.8rem;
  color: var(--site-ink-3);
}"#,
        source_rs_name: "combobox.rs",
        source_rs: include_str!("../../crates/chamfer-ui/src/combobox.rs"),
        source_js: Some(("combobox.client.js", include_str!("../../crates/chamfer-ui/src/combobox.client.js"))),
        props: &[
            ("id / name", "String", "Input ID and hidden value name"),
            ("placeholder", "String", "Input placeholder text"),
            ("empty_text", "String", "Shown when filter matches 0 items"),
            ("options", "Vec<SelectOption>", "Reuses SelectOption items"),
            ("*_class", "Option<String>", "root, input, list, option, empty"),
        ],
        data_attrs: &["role=\"combobox\"", "popover=\"manual\"", "aria-activedescendant"],
    },
    PrimitiveDoc {
        slug: "tooltip",
        category: "Menus & Floating",
        title: "Tooltip",
        tag: "<ch-tooltip>",
        keyboard: "Hover / focus · Esc hides",
        summary: "Delayed floating tooltip that transfers instantly (0ms) across adjacent triggers once warm.",
        usage_rs: r#"Tooltip {
    id: "copy-tip".into(),
    content: "Copy snippet".into(),
    side: PopoverSide::Top,
    delay_ms: 220,
    root_class: Some(s::TOOLTIP_WRAP.into()),
    content_class: Some(s::TOOLTIP_CONTENT.into()),
    trigger: rsx! {
        <button class=(s::BTN)>"Hover me"</button>
    },
}"#,
        example_css: r#".tooltipWrap {
  position: relative;
  display: inline-flex;
  align-items: center;
}

.tooltipContent {
  position: fixed;
  inset: auto;
  margin: 0;
  padding: 5px 9px;
  border: 0;
  overflow: visible;
  white-space: nowrap;
  border-radius: var(--radius-sm);
  background: var(--term-bg);
  color: var(--term-fg);
  font-size: 0.76rem;
  box-shadow: var(--site-shadow-md);
  transform-origin: var(--transform-origin, bottom center);
  z-index: 60;
  transition: opacity 125ms var(--ease-out), transform 125ms var(--ease-out);

  &::after {
    content: "";
    position: absolute;
    left: 0;
    right: 0;
    top: 100%;
    height: 10px;
  }

  &[data-side="bottom"]::after {
    top: auto;
    bottom: 100%;
  }

  &[data-instant] {
    transition-duration: 0ms;
  }

  &[hidden],
  &[data-closing] {
    opacity: 0;
    pointer-events: none;
    transform: translateY(3px) scale(0.96);
  }

  &[hidden] {
    display: none;
  }
}"#,
        source_rs_name: "tooltip.rs",
        source_rs: include_str!("../../crates/chamfer-ui/src/tooltip.rs"),
        source_js: Some(("tooltip.client.js", include_str!("../../crates/chamfer-ui/src/tooltip.client.js"))),
        props: &[
            ("id", "String", "Wired to trigger aria-describedby"),
            ("content", "String", "Tooltip text"),
            ("side", "PopoverSide", "Top, Bottom, Left, Right"),
            ("delay_ms", "u32", "Initial hover delay (skipped when warm)"),
            ("trigger", "R: Renderable", "Button, link, or focusable element"),
        ],
        data_attrs: &["data-state", "data-instant", "data-closing", "aria-describedby"],
    },
    // ── Disclosure & Nav ──────────────────────────────────────────────────────
    PrimitiveDoc {
        slug: "tabs",
        category: "Disclosure & Nav",
        title: "Tabs",
        tag: "<ch-tabs>",
        keyboard: "ArrowLeft/Right · Home · End",
        summary: "WAI-ARIA tablist with roving tabindex, horizontal or vertical orientation, and zero-flash SSR first tab.",
        usage_rs: r#"Tabs {
    id_prefix: "settings".into(),
    aria_label: "Account settings".into(),
    orientation: TabOrientation::Horizontal,
    items: vec![TabItem {
        id: "general".into(),
        label: "General".into(),
        content: "Profile fields".into(),
        is_code: false,
        is_raw_html: false,
    }],
    list_class: Some(s::TABS_LIST.into()),
    tab_class: Some(s::TAB_BTN.into()),
    panel_class: Some(s::TAB_PANEL.into()),
    ..Default::default()
}"#,
        example_css: r#".tabsList {
  display: inline-flex;
  align-self: flex-start;
  gap: 4px;
  padding: 3px;
  border: 1px solid var(--site-border);
  border-radius: var(--radius-sm);
  background: var(--site-surface-2);
}

.tabBtn {
  padding: 5px 12px;
  border: 1px solid transparent;
  border-radius: var(--radius-sm);
  background: transparent;
  color: var(--site-ink-2);
  font-size: 0.84rem;
  font-weight: 600;
  cursor: pointer;

  &:hover {
    color: var(--site-ink);
  }

  &[data-state="active"] {
    background: var(--site-surface);
    color: var(--site-ink);
    border-color: var(--site-border);
    box-shadow: var(--site-shadow-sm);
  }
}

.tabPanel {
  padding: 12px 14px;
  border: 1px solid var(--site-border);
  border-radius: var(--radius-sm);
  background: var(--site-surface);
  font-size: 0.88rem;
  color: var(--site-ink-2);
}"#,
        source_rs_name: "tabs.rs",
        source_rs: include_str!("../../crates/chamfer-ui/src/tabs.rs"),
        source_js: Some(("tabs.client.js", include_str!("../../crates/chamfer-ui/src/tabs.client.js"))),
        props: &[
            ("id_prefix", "String", "Unique prefix for tab/panel IDs"),
            ("aria_label", "String", "Accessible name for role=\"tablist\""),
            ("orientation", "TabOrientation", "Horizontal or Vertical"),
            ("items", "Vec<TabItem>", "id, label, content, is_code, is_raw_html"),
            ("*_class", "Option<String>", "root, list, tab, panel, code"),
        ],
        data_attrs: &["data-state=\"active|inactive\"", "aria-selected", "data-orientation"],
    },
    PrimitiveDoc {
        slug: "accordion",
        category: "Disclosure & Nav",
        title: "Accordion",
        tag: "<ch-accordion>",
        keyboard: "ArrowUp/Down · Home · End",
        summary: "Single or multi-open disclosure stack animating smoothly to intrinsic height via interpolate-size + data-closing.",
        usage_rs: r#"Accordion {
    id_prefix: "faq".into(),
    mode: AccordionMode::Single,
    items: vec![AccordionItem {
        id: "a1".into(),
        trigger: "Why Light DOM?".into(),
        content: "Tokens flow right in.".into(),
        default_open: true,
        disabled: false,
    }],
    root_class: Some(s::ACCORDION.into()),
    item_class: Some(s::ACCORDION_ITEM.into()),
    trigger_class: Some(s::ACCORDION_TRIGGER.into()),
    content_class: Some(s::ACCORDION_CONTENT.into()),
}"#,
        example_css: r#".accordion {
  width: 100%;
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.accordionItem {
  border: 1px solid var(--site-border);
  border-radius: var(--radius-sm);
  background: var(--site-surface);
  overflow: hidden;
}

.accordionTrigger {
  width: 100%;
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 10px 14px;
  border: 0;
  background: var(--site-surface);
  color: var(--site-ink);
  font-size: 0.88rem;
  font-weight: 600;
  cursor: pointer;

  &:hover {
    background: var(--site-surface-2);
  }
}

.accordionContent {
  block-size: auto;
  overflow: hidden;
  padding: 0 14px 12px;
  font-size: 0.86rem;
  line-height: 1.5;
  color: var(--site-ink-2);
  transition: block-size 220ms var(--ease-out), opacity 180ms ease-out;

  @starting-style {
    block-size: 0;
    opacity: 0;
  }

  &:where([hidden], [data-closing]) {
    block-size: 0;
    opacity: 0;
    padding-bottom: 0;
  }

  &[hidden] {
    display: none;
  }
}"#,
        source_rs_name: "accordion.rs",
        source_rs: include_str!("../../crates/chamfer-ui/src/accordion.rs"),
        source_js: Some(("accordion.client.js", include_str!("../../crates/chamfer-ui/src/accordion.client.js"))),
        props: &[
            ("id_prefix", "String", "Unique prefix for trigger/panel IDs"),
            ("mode", "AccordionMode", "Single (exclusive) or Multiple"),
            ("items", "Vec<AccordionItem>", "id, trigger, content, default_open, disabled"),
            ("*_class", "Option<String>", "root, item, trigger, content"),
        ],
        data_attrs: &["data-state=\"open|closed\"", "data-closing", "aria-expanded"],
    },
    PrimitiveDoc {
        slug: "collapsible",
        category: "Disclosure & Nav",
        title: "Collapsible",
        tag: "<ch-collapsible>",
        keyboard: "Enter/Space · Esc collapses",
        summary: "Standalone single-trigger disclosure with interruptible height + opacity transitions and Escape dismissal.",
        usage_rs: r#"Collapsible {
    id: "more-info".into(),
    trigger_label: "Toggle details".into(),
    default_open: false,
    disabled: false,
    root_class: None,
    trigger_class: Some(s::BTN.into()),
    panel_class: Some(s::PANEL.into()),
    children: "Hidden details revealed smoothly.",
}"#,
        example_css: r#".btn {
  padding: 7px 14px;
  border: 1px solid var(--site-border-strong);
  border-radius: var(--radius-sm);
  background: var(--site-surface);
  color: var(--site-ink);
  font-size: 0.86rem;
  font-weight: 600;
  cursor: pointer;

  &:hover {
    background: var(--site-surface-2);
  }
}

.panel {
  width: 100%;
  block-size: auto;
  overflow: hidden;
  padding: 10px 14px;
  border: 1px solid var(--site-border);
  border-radius: var(--radius-sm);
  background: var(--site-surface);
  font-size: 0.86rem;
  color: var(--site-ink-2);
  transition: block-size 220ms var(--ease-out), opacity 180ms ease-out;

  @starting-style {
    block-size: 0;
    opacity: 0;
  }

  &:where([hidden], [data-closing]) {
    block-size: 0;
    opacity: 0;
    padding-top: 0;
    padding-bottom: 0;
    border-color: transparent;
  }

  &[hidden] {
    display: none;
  }
}"#,
        source_rs_name: "collapsible.rs",
        source_rs: include_str!("../../crates/chamfer-ui/src/collapsible.rs"),
        source_js: Some(("collapsible.client.js", include_str!("../../crates/chamfer-ui/src/collapsible.client.js"))),
        props: &[
            ("id", "String", "Panel ID wired to aria-controls"),
            ("trigger_label", "String", "Button text"),
            ("default_open", "bool", "Initial SSR state"),
            ("disabled", "bool", "Disables trigger button"),
            ("children", "R: Renderable", "Panel body"),
        ],
        data_attrs: &["data-state=\"open|closed\"", "data-closing", "aria-expanded"],
    },
    // ── Form Controls ─────────────────────────────────────────────────────────
    PrimitiveDoc {
        slug: "checkbox",
        category: "Actions & Forms",
        title: "Checkbox",
        tag: "<ch-checkbox>",
        keyboard: "Space toggles · form reset",
        summary: "Native checkbox with tri-state indeterminate support, indicator slot, description linkage, and form reset sync.",
        usage_rs: r#"Checkbox {
    id: "agree".into(),
    name: "select_all".into(),
    value: "all".into(),
    label: "Select all items".into(),
    description: Some("Includes archived rows.".into()),
    checked: false,
    indeterminate: true,
    disabled: false,
    required: false,
    invalid: false,
    ..Default::default()
}"#,
        example_css: r#".checkboxLabel {
  display: inline-flex;
  align-items: center;
  gap: 9px;
  font-size: 0.88rem;
  font-weight: 500;
  color: var(--site-ink);
  cursor: pointer;
}

.checkboxBox {
  width: 17px;
  height: 17px;
  border: 1.5px solid var(--site-border-strong);
  border-radius: 4px;
  background: var(--site-surface);
  display: inline-grid;
  place-items: center;
  font-size: 0.72rem;
  font-weight: 700;
  line-height: 1;
  flex-shrink: 0;

  &[data-state="checked"] {
    background: var(--site-accent);
    border-color: var(--site-accent);
    color: var(--site-surface);

    &::after {
      content: "✓";
    }
  }

  &[data-state="indeterminate"] {
    background: var(--site-accent);
    border-color: var(--site-accent);
    color: var(--site-surface);

    &::after {
      content: "−";
    }
  }
}"#,
        source_rs_name: "checkbox.rs",
        source_rs: include_str!("../../crates/chamfer-ui/src/checkbox.rs"),
        source_js: Some(("checkbox.client.js", include_str!("../../crates/chamfer-ui/src/checkbox.client.js"))),
        props: &[
            ("indeterminate", "bool", "Syncs input.indeterminate on mount"),
            ("checked", "bool", "Initial checked state"),
            ("description", "Option<String>", "Wired to aria-describedby"),
            ("invalid", "bool", "Sets aria-invalid & data-invalid"),
            ("*_class", "Option<String>", "root, control, indicator, label"),
        ],
        data_attrs: &["data-state=\"checked|unchecked|indeterminate\"", "data-indeterminate"],
    },
    PrimitiveDoc {
        slug: "switch",
        category: "Actions & Forms",
        title: "Switch",
        tag: "<ch-switch>",
        keyboard: "Space / Enter toggles",
        summary: "Form-synced role=\"switch\" button with GPU transform thumb slide and hidden checkbox input.",
        usage_rs: r#"Switch {
    id: "notify".into(),
    name: Some("notifications".into()),
    value: Some("yes".into()),
    checked: false,
    disabled: false,
    label: "Enable notifications".into(),
    root_class: Some(s::SWITCH_TRACK.into()),
    thumb_class: Some(s::SWITCH_THUMB.into()),
}"#,
        example_css: r#".switchTrack {
  width: 44px;
  height: 24px;
  padding: 2px;
  border: 1px solid var(--site-border-strong);
  border-radius: 999px;
  background: var(--switch-track-off);
  display: inline-flex;
  align-items: center;
  cursor: pointer;
  transition: background-color 180ms var(--ease-out), border-color 180ms var(--ease-out);

  &[data-state="checked"] {
    background: var(--site-accent);
    border-color: var(--site-accent);
  }
}

.switchThumb {
  width: 18px;
  height: 18px;
  border-radius: 999px;
  background: var(--switch-thumb-off);
  box-shadow: var(--switch-thumb-shadow);
  transform: translateX(0);
  transition: transform 180ms var(--ease-out), background-color 180ms var(--ease-out);

  &[data-state="checked"] {
    background: var(--switch-thumb-on);
    transform: translateX(20px);
  }
}"#,
        source_rs_name: "switch.rs",
        source_rs: include_str!("../../crates/chamfer-ui/src/switch.rs"),
        source_js: Some(("switch.client.js", include_str!("../../crates/chamfer-ui/src/switch.client.js"))),
        props: &[
            ("id", "String", "Button ID (pair with <label for=\"...\">)"),
            ("name / value", "Option<String>", "Hidden checkbox synced for forms"),
            ("checked", "bool", "Initial aria-checked state"),
            ("disabled", "bool", "Disables interaction"),
            ("label", "String", "Accessible aria-label"),
        ],
        data_attrs: &["role=\"switch\"", "data-state=\"checked|unchecked\"", "aria-checked"],
    },
    PrimitiveDoc {
        slug: "radio-group",
        category: "Actions & Forms",
        title: "RadioGroup",
        tag: "<ch-radio-group>",
        keyboard: "Arrow keys move + select",
        summary: "Segmented or stacked radio choices backed by a hidden input for standard HTML form submission.",
        usage_rs: r#"RadioGroup {
    name: "tier".into(),
    aria_label: "Plan tier".into(),
    value: Some("free".into()),
    orientation: RadioOrientation::Horizontal,
    options: vec![
        RadioOption {
            value: "free".into(),
            label: "Free".into(),
            disabled: false,
        },
        RadioOption {
            value: "pro".into(),
            label: "Pro".into(),
            disabled: false,
        },
    ],
    root_class: Some(s::RADIO_GROUP.into()),
    item_class: Some(s::RADIO_ITEM.into()),
}"#,
        example_css: r#".radioGroup {
  display: flex;
  gap: 8px;
  flex-wrap: wrap;
}

.radioItem {
  padding: 6px 14px;
  border: 1px solid var(--site-border-strong);
  border-radius: var(--radius-sm);
  background: var(--site-surface);
  color: var(--site-ink);
  font-size: 0.86rem;
  font-weight: 500;
  cursor: pointer;

  &[data-state="checked"] {
    background: var(--site-accent-soft);
    border-color: var(--site-accent);
    color: var(--site-accent);
    font-weight: 600;
  }
}"#,
        source_rs_name: "radio_group.rs",
        source_rs: include_str!("../../crates/chamfer-ui/src/radio_group.rs"),
        source_js: Some(("radio_group.client.js", include_str!("../../crates/chamfer-ui/src/radio_group.client.js"))),
        props: &[
            ("name", "String", "Hidden input name for form submit"),
            ("aria_label", "String", "Accessible group label"),
            ("value", "Option<String>", "Initially selected value"),
            ("orientation", "RadioOrientation", "Horizontal or Vertical"),
            ("options", "Vec<RadioOption>", "value, label, disabled"),
        ],
        data_attrs: &["role=\"radiogroup\"", "data-state=\"checked|unchecked\"", "aria-checked"],
    },
    PrimitiveDoc {
        slug: "slider",
        category: "Actions & Forms",
        title: "Slider",
        tag: "<ch-slider>",
        keyboard: "Arrow · PageUp/Down · Home/End",
        summary: "Accessible range slider with pointer drag capture, step snapping, --slider-pct fill, and hidden form input.",
        usage_rs: r#"Slider {
    id: "volume".into(),
    name: "volume".into(),
    label: "Volume".into(),
    min: 0.0,
    max: 100.0,
    step: 5.0,
    value: 40.0,
    disabled: false,
    root_class: Some(s::SLIDER_ROOT.into()),
    track_class: Some(s::SLIDER_TRACK.into()),
    range_class: Some(s::SLIDER_RANGE.into()),
    thumb_class: Some(s::SLIDER_THUMB.into()),
}"#,
        example_css: r#".sliderRoot {
  position: relative;
  display: flex;
  align-items: center;
  width: 100%;
  max-width: 280px;
  height: 24px;
  cursor: pointer;
  touch-action: none;
}

.sliderTrack {
  position: relative;
  width: 100%;
  height: 6px;
  border-radius: 999px;
  background: var(--site-surface-2);
  border: 1px solid var(--site-border);
  overflow: hidden;
}

.sliderRange {
  position: absolute;
  inset: 0 auto 0 0;
  width: var(--slider-pct);
  background: var(--site-accent);
}

.sliderThumb {
  position: absolute;
  left: var(--slider-pct);
  width: 18px;
  height: 18px;
  transform: translateX(-50%);
  border-radius: 999px;
  background: var(--site-surface);
  border: 2px solid var(--site-accent);
  box-shadow: var(--site-shadow-sm);
}"#,
        source_rs_name: "slider.rs",
        source_rs: include_str!("../../crates/chamfer-ui/src/slider.rs"),
        source_js: Some(("slider.client.js", include_str!("../../crates/chamfer-ui/src/slider.client.js"))),
        props: &[
            ("min / max / step", "f64", "Clamped and snapped range values"),
            ("value", "f64", "Initial SSR value and --slider-pct"),
            ("label", "String", "Accessible aria-label on thumb"),
            ("name", "String", "Hidden input name for forms"),
            ("*_class", "Option<String>", "root, track, range, thumb"),
        ],
        data_attrs: &["role=\"slider\"", "aria-valuenow", "--slider-pct"],
    },
    PrimitiveDoc {
        slug: "field",
        category: "Actions & Forms",
        title: "Field",
        tag: "Pure Rust SSR",
        keyboard: "Native label → input focus",
        summary: "Zero-JS form field wrapper wiring label, hint, error text, required marker, and invalid state cleanly.",
        usage_rs: r#"Field {
    id: "email".into(),
    label: "Work email".into(),
    hint: Some("Used for release notes.".into()),
    error: Some("Enter a valid email.".into()),
    required: true,
    disabled: false,
    root_class: Some(s::FIELD_ROOT.into()),
    label_class: Some(s::FIELD_LABEL.into()),
    hint_class: Some(s::FIELD_HINT.into()),
    error_class: Some(s::FIELD_ERROR.into()),
    control: rsx! { <input id="email" type="email" /> },
}"#,
        example_css: r#".fieldRoot {
  display: flex;
  flex-direction: column;
  gap: 6px;
  width: 100%;
  max-width: 340px;
}

.fieldLabel {
  font-size: 0.86rem;
  font-weight: 600;
}

.fieldInput {
  padding: 8px 10px;
  border: 1px solid var(--site-border-strong);
  border-radius: var(--radius-sm);
  background: var(--site-surface);
  color: var(--site-ink);
  font-size: 0.9rem;

  &[aria-invalid="true"] {
    border-color: var(--site-err-ring);
  }
}

.fieldHint {
  margin: 0;
  font-size: 0.8rem;
  color: var(--site-ink-3);
}

.fieldError {
  margin: 0;
  font-size: 0.8rem;
  color: var(--site-err-fg);
  font-weight: 600;
}"#,
        source_rs_name: "field.rs",
        source_rs: include_str!("../../crates/chamfer-ui/src/field.rs"),
        source_js: None,
        props: &[
            ("id", "String", "Base ID for label, hint, and error"),
            ("label", "String", "Visible <label for=\"<id>\">"),
            ("hint / error", "Option<String>", "Optional helper and error lines"),
            ("required / disabled", "bool", "Sets data-required / data-disabled"),
            ("control", "R: Renderable", "Your input, select, or textarea"),
        ],
        data_attrs: &["data-invalid", "data-required", "data-disabled"],
    },
    // ── Feedback & Utilities ──────────────────────────────────────────────────
    PrimitiveDoc {
        slug: "toast-region",
        category: "Feedback & Utilities",
        title: "ToastRegion",
        tag: "<ch-toast-region>",
        keyboard: "Pause on hover/focus/hidden",
        summary: "Stackable notification region driven declaratively via [data-toast-trigger] or window CustomEvent('ch-toast') without innerHTML.",
        usage_rs: r#"ToastRegion {
    region_class: Some(s::TOAST_REGION.into()),
    toast_class: Some(s::TOAST.into()),
    close_class: Some(s::BTN.into()),
    items: vec![],
}
// Trigger from plain HTML with zero JS:
// <button
//   data-toast-trigger
//   data-toast-title="Saved"
//   data-toast-tone="success"
// >"Save"</button>"#,
        example_css: r#".toastRegion {
  position: fixed;
  inset: auto 20px 20px auto;
  margin: 0;
  padding: 0;
  border: 0;
  width: 340px;
  max-width: calc(100vw - 32px);
  height: 0;
  overflow: visible;
  background: transparent;
  pointer-events: none;
  z-index: 70;
}

.toast {
  position: absolute;
  right: 0;
  bottom: 0;
  width: 100%;
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
  padding: 12px 14px;
  border: 1px solid var(--site-border-strong);
  border-radius: var(--radius-md);
  background: var(--site-surface);
  color: var(--site-ink);
  box-shadow: var(--site-shadow-md);
  pointer-events: auto;
  touch-action: none;
  z-index: calc(100 - var(--toast-index, 0));
  transform-origin: bottom center;
  transform:
    translateX(var(--toast-swipe-movement-x, 0px))
    translateY(calc(var(--toast-index, 0) * -12px + var(--toast-swipe-movement-y, 0px)))
    scale(calc(1 - var(--toast-index, 0) * 0.05));
  transition: opacity 220ms var(--ease-out), transform 260ms var(--ease-out);

  &[data-expanded] {
    transform:
      translateX(var(--toast-swipe-movement-x, 0px))
      translateY(calc(var(--toast-offset-y, 0px) * -1 + var(--toast-swipe-movement-y, 0px)))
      scale(1);
  }

  &[data-swiping] {
    transition: none;
  }

  &[data-tone="success"] {
    border-color: var(--site-ok-ring);
    background: var(--site-ok-bg);
    color: var(--site-ok-fg);
  }

  &[data-tone="danger"] {
    border-color: var(--site-err-ring);
    background: var(--site-err-bg);
    color: var(--site-err-fg);
  }
}"#,
        source_rs_name: "toast.rs",
        source_rs: include_str!("../../crates/chamfer-ui/src/toast.rs"),
        source_js: Some(("toast.client.js", include_str!("../../crates/chamfer-ui/src/toast.client.js"))),
        props: &[
            ("items", "Vec<ToastItem>", "Optional SSR initial toasts"),
            ("region_class", "Option<String>", "Fixed container class"),
            ("toast_class", "Option<String>", "Individual toast card class"),
            ("close_class", "Option<String>", "Dismiss button class"),
        ],
        data_attrs: &["popover=\"manual\"", "--toast-index", "--toast-offset-y", "data-expanded", "data-swiping"],
    },
    PrimitiveDoc {
        slug: "copy-button",
        category: "Feedback & Utilities",
        title: "CopyButton",
        tag: "<ch-copy>",
        keyboard: "Enter / Space copies",
        summary: "Clipboard button with data-state=\"copied\" confirmation and polite aria-live feedback—zero global JS.",
        usage_rs: r#"CopyButton {
    text: "cargo add chamfer chamfer-ui".into(),
    label: "Copy install command".into(),
    copied_label: "Copied!".into(),
    button_class: Some(s::BTN.into()),
}"#,
        example_css: r#".btn {
  padding: 7px 14px;
  border: 1px solid var(--site-border-strong);
  border-radius: var(--radius-sm);
  background: var(--site-surface);
  color: var(--site-ink);
  font-size: 0.86rem;
  font-weight: 600;
  cursor: pointer;
  transition: background-color 140ms ease, border-color 140ms ease, color 140ms ease;

  &:hover {
    background: var(--site-surface-2);
  }

  &[data-state="copied"] {
    background: var(--site-ok-bg);
    border-color: var(--site-ok-ring);
    color: var(--site-ok-fg);
  }
}"#,
        source_rs_name: "copy_button.rs",
        source_rs: include_str!("../../crates/chamfer-ui/src/copy_button.rs"),
        source_js: Some(("copy_button.client.js", include_str!("../../crates/chamfer-ui/src/copy_button.client.js"))),
        props: &[
            ("text", "String", "Exact string written to clipboard"),
            ("label", "String", "Default button text"),
            ("copied_label", "String", "Temporary confirmation label"),
            ("button_class", "Option<String>", "Optional scoped class"),
        ],
        data_attrs: &["data-state=\"idle|copied\"", "data-copied-label", "aria-live=\"polite\""],
    },
    // ── Foundational Pure-Rust SSR Primitives ────────────────────────────────
    PrimitiveDoc {
        slug: "button",
        category: "Actions & Forms",
        title: "Button",
        tag: "Pure Rust SSR",
        keyboard: "Enter / Space · link or button",
        summary: "Polymorphic button or link with variant/size data hooks, disabled handling, and aria-busy loading state.",
        usage_rs: r#"Button {
    kind: ButtonKind::Button,
    href: None,
    variant: Some("primary".into()),
    size: Some("md".into()),
    disabled: false,
    loading: false,
    aria_label: None,
    class: Some(s::BTN_PRIMARY.into()),
    children: "Save changes",
}"#,
        example_css: r#".btn {
  padding: 7px 14px;
  border: 1px solid var(--site-border-strong);
  border-radius: var(--radius-sm);
  background: var(--site-surface);
  color: var(--site-ink);
  font-size: 0.86rem;
  font-weight: 600;
  text-decoration: none;
  cursor: pointer;

  &:hover {
    background: var(--site-surface-2);
  }

  &[data-variant="primary"] {
    border-color: var(--site-cta-bg);
    background: var(--site-cta-bg);
    color: var(--site-cta-fg);
  }

  &[data-disabled] {
    opacity: 0.55;
    cursor: not-allowed;
  }

  &[data-loading] {
    cursor: progress;
  }
}"#,
        source_rs_name: "button.rs",
        source_rs: include_str!("../../crates/chamfer-ui/src/button.rs"),
        source_js: None,
        props: &[
            ("kind", "ButtonKind", "Button, Submit, or Reset"),
            ("href", "Option<String>", "Renders <a> when Some"),
            ("variant / size", "Option<String>", "Sets data-variant / data-size"),
            ("disabled / loading", "bool", "Sets disabled & aria-busy"),
            ("children", "R: Renderable", "Label text or icon + text"),
        ],
        data_attrs: &["data-variant", "data-size", "data-loading", "aria-busy"],
    },
    PrimitiveDoc {
        slug: "input",
        category: "Actions & Forms",
        title: "Input",
        tag: "Pure Rust SSR",
        keyboard: "Native input interaction",
        summary: "Headless text, email, password, or search input with ARIA invalid, readonly, required, and disabled hooks.",
        usage_rs: r#"Input {
    id: "work-email".into(),
    name: "email".into(),
    input_type: Some("email".into()),
    value: None,
    placeholder: Some("you@example.com".into()),
    autocomplete: Some("email".into()),
    aria_describedby: None,
    disabled: false,
    readonly: false,
    required: true,
    invalid: false,
    class: Some(s::FIELD_INPUT.into()),
}"#,
        example_css: r#".input {
  width: 100%;
  padding: 8px 10px;
  border: 1px solid var(--site-border-strong);
  border-radius: var(--radius-sm);
  background: var(--site-surface);
  color: var(--site-ink);
  font-size: 0.9rem;

  &[aria-invalid="true"] {
    border-color: var(--site-err-ring);
  }

  &:disabled {
    opacity: 0.55;
    cursor: not-allowed;
  }
}"#,
        source_rs_name: "input.rs",
        source_rs: include_str!("../../crates/chamfer-ui/src/input.rs"),
        source_js: None,
        props: &[
            ("id / name", "String", "Element ID and form field name"),
            ("input_type", "Option<String>", "Defaults to \"text\""),
            ("value / placeholder", "Option<String>", "Initial value & placeholder"),
            ("invalid / required", "bool", "Sets aria-invalid / required"),
            ("disabled / readonly", "bool", "Sets data-disabled / data-readonly"),
        ],
        data_attrs: &["aria-invalid", "data-invalid", "data-disabled", "data-readonly"],
    },
    PrimitiveDoc {
        slug: "textarea",
        category: "Actions & Forms",
        title: "Textarea",
        tag: "Pure Rust SSR",
        keyboard: "Native multiline editing",
        summary: "Headless multiline text input with rows, ARIA invalid/describedby wiring, and state data attributes.",
        usage_rs: r#"Textarea {
    id: "notes".into(),
    name: "notes".into(),
    value: None,
    placeholder: Some("Write a note...".into()),
    rows: Some(4),
    aria_describedby: None,
    disabled: false,
    readonly: false,
    required: false,
    invalid: false,
    class: Some(s::FIELD_INPUT.into()),
}"#,
        example_css: r#".textarea {
  width: 100%;
  padding: 8px 10px;
  border: 1px solid var(--site-border-strong);
  border-radius: var(--radius-sm);
  background: var(--site-surface);
  color: var(--site-ink);
  font-family: inherit;
  font-size: 0.9rem;
  resize: vertical;

  &[aria-invalid="true"] {
    border-color: var(--site-err-ring);
  }
}"#,
        source_rs_name: "textarea.rs",
        source_rs: include_str!("../../crates/chamfer-ui/src/textarea.rs"),
        source_js: None,
        props: &[
            ("id / name", "String", "Element ID and form field name"),
            ("value / placeholder", "Option<String>", "Inner text & placeholder"),
            ("rows", "Option<u16>", "Visible text rows"),
            ("invalid / required", "bool", "Sets aria-invalid / required"),
            ("disabled / readonly", "bool", "Sets data-disabled / data-readonly"),
        ],
        data_attrs: &["aria-invalid", "data-invalid", "data-disabled", "data-readonly"],
    },
    PrimitiveDoc {
        slug: "form",
        category: "Actions & Forms",
        title: "Form",
        tag: "Pure Rust SSR",
        keyboard: "Enter submits",
        summary: "Zero-JS native <form> wrapper with typed FormMethod (Get/Post/Dialog) and FormEnctype (UrlEncoded/Multipart).",
        usage_rs: r#"Form {
    action: Some("/subscribe".into()),
    method: FormMethod::Post,
    enctype: FormEnctype::UrlEncoded,
    class: Some(s::FORM_STACK.into()),
    children: rsx! {
        // Field + Input + Button(Submit)
    },
}"#,
        example_css: r#".formStack {
  display: flex;
  flex-direction: column;
  gap: 12px;
  width: 100%;
  max-width: 340px;
}"#,
        source_rs_name: "form.rs",
        source_rs: include_str!("../../crates/chamfer-ui/src/form.rs"),
        source_js: None,
        props: &[
            ("action", "Option<String>", "Form submit target URL"),
            ("method", "FormMethod", "Get, Post, or Dialog"),
            ("enctype", "FormEnctype", "UrlEncoded or Multipart"),
            ("class", "Option<String>", "Optional scoped class"),
            ("children", "R: Renderable", "Inputs, fields, and submit button"),
        ],
        data_attrs: &["method", "enctype", "action"],
    },
    PrimitiveDoc {
        slug: "breadcrumb",
        category: "Disclosure & Nav",
        title: "Breadcrumb",
        tag: "Pure Rust SSR",
        keyboard: "Tab between links",
        summary: "Semantic <nav><ol> breadcrumb trail with aria-hidden separators and aria-current=\"page\" on the final item.",
        usage_rs: r#"Breadcrumb {
    aria_label: "Breadcrumb".into(),
    separator: "/".into(),
    items: vec![
        BreadcrumbItem {
            label: "Chamfer".into(),
            href: Some("/".into()),
        },
        BreadcrumbItem {
            label: "Primitives".into(),
            href: Some("/primitives".into()),
        },
        BreadcrumbItem {
            label: "Breadcrumb".into(),
            href: None,
        },
    ],
    ..Default::default()
}"#,
        example_css: r#".breadcrumbList {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 6px;
  list-style: none;
  margin: 0;
  padding: 0;
  font-size: 0.86rem;
}

.breadcrumbLink {
  color: var(--site-accent);
  text-decoration: none;

  &:hover {
    text-decoration: underline;
  }
}

.breadcrumbCurrent {
  color: var(--site-ink);
  font-weight: 600;
}

.breadcrumbSep {
  color: var(--site-ink-3);
  margin-left: 6px;
}"#,
        source_rs_name: "breadcrumb.rs",
        source_rs: include_str!("../../crates/chamfer-ui/src/breadcrumb.rs"),
        source_js: None,
        props: &[
            ("aria_label", "String", "Accessible name for <nav>"),
            ("separator", "String", "Rendered with aria-hidden=\"true\""),
            ("items", "Vec<BreadcrumbItem>", "label + optional href"),
            ("*_class", "Option<String>", "nav, list, item, link, current"),
        ],
        data_attrs: &["aria-current=\"page\"", "aria-hidden=\"true\""],
    },
    PrimitiveDoc {
        slug: "pagination",
        category: "Disclosure & Nav",
        title: "Pagination",
        tag: "Pure Rust SSR",
        keyboard: "Tab between page links",
        summary: "Accessible page navigation with rel=\"prev\" / rel=\"next\", boundary aria-disabled states, and aria-current=\"page\".",
        usage_rs: r#"Pagination {
    aria_label: "Pagination".into(),
    current: 2,
    total: 5,
    href_prefix: "?page=".into(),
    prev_label: "Prev".into(),
    next_label: "Next".into(),
    nav_class: None,
    list_class: Some(s::PAG_LIST.into()),
    link_class: Some(s::PAG_LINK.into()),
    current_class: Some(s::PAG_CURRENT.into()),
}"#,
        example_css: r#".pagList {
  display: flex;
  align-items: center;
  gap: 6px;
  list-style: none;
  margin: 0;
  padding: 0;
}

.pagLink,
.pagCurrent {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-width: 34px;
  height: 34px;
  padding: 0 10px;
  border: 1px solid var(--site-border);
  border-radius: var(--radius-sm);
  font-size: 0.84rem;
  font-weight: 500;
  text-decoration: none;
}

.pagLink {
  background: var(--site-surface);
  color: var(--site-ink);

  &[data-disabled] {
    opacity: 0.45;
    pointer-events: none;
  }
}

.pagCurrent {
  background: var(--site-accent-soft);
  border-color: var(--site-accent);
  color: var(--site-accent);
  font-weight: 700;
}"#,
        source_rs_name: "pagination.rs",
        source_rs: include_str!("../../crates/chamfer-ui/src/pagination.rs"),
        source_js: None,
        props: &[
            ("current / total", "usize", "Clamped 1-based page indices"),
            ("href_prefix", "String", "Prepended to each page number"),
            ("prev_label / next_label", "String", "Boundary control labels"),
            ("*_class", "Option<String>", "nav, list, link, current"),
        ],
        data_attrs: &["aria-current=\"page\"", "rel=\"prev|next\"", "aria-disabled"],
    },
    PrimitiveDoc {
        slug: "card",
        category: "Layout & Display",
        title: "Card",
        tag: "Pure Rust SSR",
        keyboard: "Static container",
        summary: "Semantic <section> surface container with optional title, description, header, and body class slots.",
        usage_rs: r#"Card {
    title: Some("Release summary".into()),
    description: Some("Static build metrics.".into()),
    root_class: Some(s::DEMO_CARD.into()),
    header_class: Some(s::DEMO_CARD_HEAD.into()),
    title_class: Some(s::DEMO_CARD_TITLE.into()),
    description_class: Some(s::FIELD_HINT.into()),
    body_class: Some(s::DEMO_CARD_BODY.into()),
    children: "Zero JS frameworks shipped.",
}"#,
        example_css: r#".card {
  width: 100%;
  max-width: 380px;
  border: 1px solid var(--site-border);
  border-radius: var(--radius-md);
  background: var(--site-surface);
  box-shadow: var(--site-shadow-sm);
  overflow: hidden;
}

.cardHead {
  padding: 16px 18px 8px;
}

.cardTitle {
  margin: 0 0 4px;
  font-size: 1rem;
  font-weight: 700;
}

.cardBody {
  padding: 0 18px 16px;
  font-size: 0.88rem;
  color: var(--site-ink-2);
}"#,
        source_rs_name: "card.rs",
        source_rs: include_str!("../../crates/chamfer-ui/src/card.rs"),
        source_js: None,
        props: &[
            ("title", "Option<String>", "Renders <h3> when Some"),
            ("description", "Option<String>", "Renders <p> when Some"),
            ("children", "R: Renderable", "Any card body content"),
            ("*_class", "Option<String>", "root, header, title, body"),
        ],
        data_attrs: &["data-card"],
    },
    PrimitiveDoc {
        slug: "badge",
        category: "Layout & Display",
        title: "Badge",
        tag: "Pure Rust SSR",
        keyboard: "Static label",
        summary: "Compact inline status or category pill styled via data-tone attributes and design tokens.",
        usage_rs: r#"Badge {
    tone: Some("success".into()),
    class: Some(s::BADGE.into()),
    children: "Verified",
}"#,
        example_css: r#".badge {
  display: inline-flex;
  align-items: center;
  padding: 2px 8px;
  border: 1px solid var(--site-border);
  border-radius: 999px;
  background: var(--site-surface-2);
  color: var(--site-ink-2);
  font-family: var(--font-mono);
  font-size: 0.72rem;
  font-weight: 600;

  &[data-tone="accent"] {
    border-color: var(--site-accent);
    background: var(--site-accent-soft);
    color: var(--site-accent);
  }

  &[data-tone="success"] {
    border-color: var(--site-ok-ring);
    background: var(--site-ok-bg);
    color: var(--site-ok-fg);
  }

  &[data-tone="danger"] {
    border-color: var(--site-err-ring);
    background: var(--site-err-bg);
    color: var(--site-err-fg);
  }
}"#,
        source_rs_name: "badge.rs",
        source_rs: include_str!("../../crates/chamfer-ui/src/badge.rs"),
        source_js: None,
        props: &[
            ("tone", "Option<String>", "Sets data-tone for styling"),
            ("class", "Option<String>", "Optional scoped class"),
            ("children", "R: Renderable", "Badge text or icon"),
        ],
        data_attrs: &["data-badge", "data-tone"],
    },
    PrimitiveDoc {
        slug: "avatar",
        category: "Layout & Display",
        title: "Avatar",
        tag: "Pure Rust SSR",
        keyboard: "Static media / initials",
        summary: "User image avatar with accessible initials fallback (role=\"img\" + aria-label) and data-size hook.",
        usage_rs: r#"Avatar {
    src: None,
    alt: "Silouan Wright".into(),
    fallback: "SW".into(),
    size: Some("md".into()),
    root_class: Some(s::AVATAR.into()),
    img_class: None,
    fallback_class: None,
}"#,
        example_css: r#".avatar {
  display: inline-grid;
  place-items: center;
  width: 38px;
  height: 38px;
  border-radius: 999px;
  border: 1px solid var(--site-border-strong);
  background: var(--site-accent-soft);
  color: var(--site-accent);
  font-size: 0.8rem;
  font-weight: 700;
  overflow: hidden;

  &[data-size="sm"] {
    width: 28px;
    height: 28px;
    font-size: 0.68rem;
  }

  &[data-size="lg"] {
    width: 52px;
    height: 52px;
    font-size: 0.96rem;
  }
}"#,
        source_rs_name: "avatar.rs",
        source_rs: include_str!("../../crates/chamfer-ui/src/avatar.rs"),
        source_js: None,
        props: &[
            ("src", "Option<String>", "Renders <img> when Some"),
            ("alt", "String", "Accessible name / img alt"),
            ("fallback", "String", "Initials shown when src is None"),
            ("size", "Option<String>", "Sets data-size"),
        ],
        data_attrs: &["data-avatar", "data-size", "role=\"img\""],
    },
    PrimitiveDoc {
        slug: "separator",
        category: "Layout & Display",
        title: "Separator",
        tag: "Pure Rust SSR",
        keyboard: "Visual or ARIA divider",
        summary: "Horizontal or vertical divider that emits role=\"separator\" + aria-orientation, or role=\"none\" when decorative.",
        usage_rs: r#"Separator {
    orientation: SeparatorOrientation::Horizontal,
    decorative: false,
    class: Some(s::SEP.into()),
}"#,
        example_css: r#".sep {
  background: var(--site-border-strong);

  &[data-orientation="horizontal"] {
    width: 100%;
    height: 1px;
  }

  &[data-orientation="vertical"] {
    width: 1px;
    height: 20px;
  }
}"#,
        source_rs_name: "separator.rs",
        source_rs: include_str!("../../crates/chamfer-ui/src/separator.rs"),
        source_js: None,
        props: &[
            ("orientation", "SeparatorOrientation", "Horizontal or Vertical"),
            ("decorative", "bool", "Uses role=\"none\" when true"),
            ("class", "Option<String>", "Optional scoped class"),
        ],
        data_attrs: &["role=\"separator\"", "aria-orientation", "data-orientation"],
    },
    PrimitiveDoc {
        slug: "kbd",
        category: "Layout & Display",
        title: "Kbd",
        tag: "Pure Rust SSR",
        keyboard: "Shortcut hint display",
        summary: "Renders accessible grouped <kbd> keycaps for documenting keyboard shortcuts consistently.",
        usage_rs: r#"Kbd {
    keys: vec!["⌘".into(), "K".into()],
    group_class: Some(s::KBD_GROUP.into()),
    key_class: Some(s::KBD_KEY.into()),
}"#,
        example_css: r#".kbdGroup {
  display: inline-flex;
  align-items: center;
  gap: 4px;
}

.kbdKey {
  display: inline-grid;
  place-items: center;
  min-width: 24px;
  height: 24px;
  padding: 0 6px;
  border: 1px solid var(--site-border-strong);
  border-radius: var(--radius-sm);
  background: var(--site-surface);
  color: var(--site-ink);
  font-family: var(--font-mono);
  font-size: 0.72rem;
  font-weight: 600;
  box-shadow: var(--site-shadow-sm);
}"#,
        source_rs_name: "kbd.rs",
        source_rs: include_str!("../../crates/chamfer-ui/src/kbd.rs"),
        source_js: None,
        props: &[
            ("keys", "Vec<String>", "Sequence of keycap labels"),
            ("group_class", "Option<String>", "Wrapper flex container class"),
            ("key_class", "Option<String>", "Individual <kbd> class"),
        ],
        data_attrs: &["data-kbd-group"],
    },
    PrimitiveDoc {
        slug: "skeleton",
        category: "Layout & Display",
        title: "Skeleton",
        tag: "Pure Rust SSR",
        keyboard: "aria-hidden placeholder",
        summary: "Subtle CSS loading placeholder hidden from screen readers with shape variants (circle, line, block).",
        usage_rs: r#"Skeleton {
    shape: Some("line".into()),
    class: Some(s::SKEL_LINE.into()),
}"#,
        example_css: r#".skeleton {
  display: block;
  background: var(--site-surface-2);
  border-radius: var(--radius-sm);
  height: 12px;
  animation: pulse 1.4s ease-in-out infinite;

  &[data-shape="circle"] {
    width: 40px;
    height: 40px;
    border-radius: 999px;
    flex-shrink: 0;
  }
}

@keyframes pulse {
  50% {
    opacity: 0.5;
  }
}"#,
        source_rs_name: "skeleton.rs",
        source_rs: include_str!("../../crates/chamfer-ui/src/skeleton.rs"),
        source_js: None,
        props: &[
            ("shape", "Option<String>", "Sets data-shape (circle, line)"),
            ("class", "Option<String>", "Dimensions and animation class"),
        ],
        data_attrs: &["aria-hidden=\"true\"", "data-skeleton", "data-shape"],
    },
    PrimitiveDoc {
        slug: "alert",
        category: "Feedback & Utilities",
        title: "Alert",
        tag: "Pure Rust SSR",
        keyboard: "role=\"status\" or \"alert\"",
        summary: "Inline callout banner emitting role=\"alert\" for Danger and role=\"status\" for Info, Success, and Warning tones.",
        usage_rs: r#"Alert {
    tone: AlertTone::Success,
    title: "Build succeeded".into(),
    root_class: Some(s::ALERT_BOX.into()),
    title_class: Some(s::ALERT_BOX_TITLE.into()),
    body_class: Some(s::ALERT_BOX_BODY.into()),
    children: "Static export finished in 338 ms.",
}"#,
        example_css: r#".alertBox {
  width: 100%;
  padding: 12px 14px;
  border: 1px solid var(--site-border-strong);
  border-radius: var(--radius-md);
  background: var(--site-surface);
  color: var(--site-ink);

  &[data-tone="success"] {
    border-color: var(--site-ok-ring);
    background: var(--site-ok-bg);
    color: var(--site-ok-fg);
  }

  &[data-tone="danger"] {
    border-color: var(--site-err-ring);
    background: var(--site-err-bg);
    color: var(--site-err-fg);
  }
}

.alertBoxTitle {
  font-size: 0.88rem;
  font-weight: 700;
  margin-bottom: 2px;
}

.alertBoxBody {
  font-size: 0.84rem;
}"#,
        source_rs_name: "alert.rs",
        source_rs: include_str!("../../crates/chamfer-ui/src/alert.rs"),
        source_js: None,
        props: &[
            ("tone", "AlertTone", "Info, Success, Warning, Danger"),
            ("title", "String", "Heading line inside banner"),
            ("children", "R: Renderable", "Body message content"),
            ("*_class", "Option<String>", "root, title, body"),
        ],
        data_attrs: &["role=\"status|alert\"", "data-alert", "data-tone"],
    },
    PrimitiveDoc {
        slug: "progress",
        category: "Feedback & Utilities",
        title: "Progress",
        tag: "Pure Rust SSR",
        keyboard: "role=\"progressbar\"",
        summary: "Accessible determinate or indeterminate progress bar driven purely via --progress-pct and ARIA value attributes.",
        usage_rs: r#"Progress {
    label: "Upload progress".into(),
    value: Some(68.0),
    max: 100.0,
    root_class: Some(s::PROG_TRACK.into()),
    indicator_class: Some(s::PROG_BAR.into()),
}"#,
        example_css: r#".progressTrack {
  width: 100%;
  max-width: 320px;
  height: 8px;
  border-radius: 999px;
  border: 1px solid var(--site-border);
  background: var(--site-surface-2);
  overflow: hidden;
}

.progressBar {
  height: 100%;
  width: var(--progress-pct);
  background: var(--site-accent);
  transition: width 220ms var(--ease-out);
}"#,
        source_rs_name: "progress.rs",
        source_rs: include_str!("../../crates/chamfer-ui/src/progress.rs"),
        source_js: None,
        props: &[
            ("label", "String", "Accessible aria-label"),
            ("value", "Option<f64>", "None renders indeterminate state"),
            ("max", "f64", "Maximum value (defaults to 100)"),
            ("*_class", "Option<String>", "root, indicator"),
        ],
        data_attrs: &["role=\"progressbar\"", "aria-valuenow", "--progress-pct"],
    },
    PrimitiveDoc {
        slug: "data-table",
        category: "Layout & Display",
        title: "DataTable",
        tag: "<ch-data-table>",
        keyboard: "Shift+Click range select",
        summary: "Semantic HTML table for server-driven sorting/filtering with sticky header, aria-sort links, tri-state Select All, Shift-click range selection, and BulkActionBar.",
        usage_rs: r#"DataTable {
    id: "members-table".into(),
    caption: "Team members".into(),
    columns: vec![/* TableColumn with sort_href & sort_dir */],
    rows: vec![/* TableRow with cells & selected */],
    selectable: true,
    sticky_header: true,
    empty_text: "No matching rows.".into(),
    selection_input_name: "ids".into(),
    bulk_actions: rsx! { <button type="submit">"Delete"</button> },
    // *_class fields...
}"#,
        example_css: r#".dtBulkBar {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 8px 12px;
  border-radius: var(--radius-sm);
  border: 1px solid var(--site-accent);
  background: var(--site-accent-soft);
  color: var(--site-ink);

  &[hidden] {
    display: none;
  }
}

.dtThead {
  position: sticky;
  top: 0;
  background: var(--site-surface-2);
}

.dtRow[data-selected] {
  background: var(--site-accent-soft);
}"#,
        source_rs_name: "data_table.rs",
        source_rs: include_str!("../../crates/chamfer-ui/src/data_table.rs"),
        source_js: Some(("data_table.client.js", include_str!("../../crates/chamfer-ui/src/data_table.client.js"))),
        props: &[
            ("columns / rows", "Vec<TableColumn> / Vec<TableRow>", "Server-sorted headers & rendered cells"),
            ("selectable", "bool", "Adds Select All, row checkboxes, BulkActionBar"),
            ("sticky_header", "bool", "Marks sticky <thead> viewport"),
            ("selection_input_name", "String", "Form checkbox name for bulk POSTs"),
            ("bulk_actions", "B: Renderable", "Controls inside the bulk bar"),
        ],
        data_attrs: &["aria-sort", "aria-selected", "data-bulk-bar", "ch-selection-change"],
    },
    PrimitiveDoc {
        slug: "file-dropzone",
        category: "Actions & Forms",
        title: "FileDropzone",
        tag: "<ch-file-dropzone>",
        keyboard: "Enter / Space opens picker",
        summary: "Progressive-enhancement drag-and-drop wrapper over native <input type=\"file\"> with max-byte validation, safe textContent file listing, and Clear.",
        usage_rs: r#"FileDropzone {
    id: "avatar".into(),
    name: "avatar".into(),
    label: "Drop files here or click to browse".into(),
    hint: Some("PNG or PDF up to 2 MB".into()),
    accept: Some("image/*,.pdf".into()),
    multiple: true,
    max_bytes: Some(2 * 1024 * 1024),
    // *_class fields...
}"#,
        example_css: r#".dzArea {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 4px;
  padding: 22px 16px;
  border: 1px dashed var(--site-border-strong);
  border-radius: var(--radius-md);
  background: var(--site-surface-2);

  &[data-drag-over] {
    border-color: var(--site-accent);
    background: var(--site-accent-soft);
  }
}"#,
        source_rs_name: "file_dropzone.rs",
        source_rs: include_str!("../../crates/chamfer-ui/src/file_dropzone.rs"),
        source_js: Some(("file_dropzone.client.js", include_str!("../../crates/chamfer-ui/src/file_dropzone.client.js"))),
        props: &[
            ("id / name", "String", "Native file input ID & form field name"),
            ("accept", "Option<String>", "HTML accept filter"),
            ("multiple", "bool", "Allows selecting multiple files"),
            ("max_bytes", "Option<u64>", "Client-side per-file size check"),
        ],
        data_attrs: &["data-drag-over", "data-dropzone-list", "data-dropzone-error"],
    },
];
