use crate::{
    kit_styles::primitives_page as p,
    site::code_block::{highlight_code, HighlightTone},
    styles::page as page_styles,
};
use chamfer_ui::{CopyButton, TabItem, TabOrientation, Tabs};
use hypertext::{prelude::*, Raw};

pub const DEFAULT_SLUG: &str = "dialog";

pub const CATEGORIES: &[&str] = &[
    "Overlays",
    "Menus & Floating",
    "Disclosure & Nav",
    "Form Controls",
    "Feedback & Utilities",
];

pub const GUIDE_SLUGS: &[(&str, &str)] = &[
    ("authoring", "Build your own"),
    ("testing", "Component testing"),
];

pub struct PrimitiveDoc {
    pub slug: &'static str,
    pub category: &'static str,
    pub title: &'static str,
    pub tag: &'static str,
    pub keyboard: &'static str,
    pub summary: &'static str,
    pub usage_rs: &'static str,
    pub source_rs_name: &'static str,
    pub source_rs: &'static str,
    pub source_js: Option<(&'static str, &'static str)>,
    pub props: &'static [(&'static str, &'static str, &'static str)],
    pub data_attrs: &'static [&'static str],
}

pub fn all_slugs() -> Vec<&'static str> {
    DOCS.iter()
        .map(|d| d.slug)
        .chain(GUIDE_SLUGS.iter().map(|(s, _)| *s))
        .collect()
}

pub fn find_doc(slug: &str) -> Option<&'static PrimitiveDoc> {
    DOCS.iter().find(|d| d.slug == slug)
}

pub fn is_valid_slug(slug: &str) -> bool {
    find_doc(slug).is_some() || GUIDE_SLUGS.iter().any(|(s, _)| *s == slug)
}

pub fn slug_title(slug: &str) -> &str {
    if let Some(doc) = find_doc(slug) {
        return doc.title;
    }
    GUIDE_SLUGS
        .iter()
        .find(|(s, _)| *s == slug)
        .map(|(_, t)| *t)
        .unwrap_or(slug)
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
fn dialog_renders_aria_and_closed_state() {
    let html = Dialog {
        id: "d1".into(),
        title: "Settings".into(),
        close_label: "Close".into(),
        dialog_class: None,
        header_class: None,
        title_class: None,
        close_class: None,
        body_class: None,
        children: "body",
    }
    .render()
    .into_inner();
    assert!(html.contains("aria-labelledby=\"d1-title\""));
    assert!(html.contains("data-state=\"closed\""));
}"#;

    let mjs = r#"// Run against live /primitives preview:
// BASE_URL=http://127.0.0.1:8796 node site/e2e/primitives.mjs
await page.locator('[data-open-dialog="prim-dialog"]').click();
await page.locator('[data-open-dialog="prim-dialog-nested"]')
  .click();
await page.keyboard.press('Escape');
// Only inner closes; parent stays open & scroll-locked
const state = await page.evaluate(() => ({
  outer: document.querySelector(
    '[data-dialog-id="prim-dialog"] dialog'
  ).open,
  inner: document.querySelector(
    '[data-dialog-id="prim-dialog-nested"] dialog'
  ).open,
}));"#;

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

    let mut items = vec![
        TabItem {
            id: "usage".into(),
            label: "Usage (.rs)".into(),
            content: usage_html,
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
        category: "Form Controls",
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
        category: "Form Controls",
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
        category: "Form Controls",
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
        category: "Form Controls",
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
        category: "Form Controls",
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
];
