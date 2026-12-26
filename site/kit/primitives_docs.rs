use crate::{
    kit_styles::primitives_page as p,
    site::code_block::{highlight_code, HighlightTone},
    styles::page as page_styles,
};
use chamfer_ui::{CopyButton, TabItem, TabOrientation, Tabs};
use hypertext::{prelude::*, Raw};

pub struct PrimitiveDoc {
    pub slug: &'static str,
    pub title: &'static str,
    pub tag: &'static str,
    pub keyboard: &'static str,
    pub summary: &'static str,
    pub usage_rs: &'static str,
    pub props: &'static [(&'static str, &'static str, &'static str)],
    pub data_attrs: &'static [&'static str],
}

pub fn render_doc_tabs(doc: &PrimitiveDoc) -> impl Renderable {
    let highlighted = highlight_code(doc.usage_rs, "rs", &[], HighlightTone::Neutral)
        .replace(page_styles::CODE_LINE_NUM, p::CODE_LINE_NUM)
        .replace(page_styles::CODE_LINE_TEXT, p::CODE_LINE_TEXT)
        .replace(page_styles::CODE_LINE, p::CODE_LINE);
    let usage_html = rsx! {
        <div class=(p::CODE_WRAP)>
            <div class=(p::CODE_BAR)>
                <span class=(p::CODE_FILE)>(format!("{}.rs", doc.slug.replace('-', "_")))</span>
                (CopyButton {
                    text: doc.usage_rs.into(),
                    label: "Copy".into(),
                    copied_label: "Copied".into(),
                    button_class: Some(p::COPY_BTN.into()),
                })
            </div>
            <pre class=(p::CODE_PRE)><code>(Raw::dangerously_create(highlighted.as_str()))</code></pre>
        </div>
    }
    .render()
    .into_inner();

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

    Tabs {
        id_prefix: format!("doc-{}", doc.slug),
        aria_label: format!("{} documentation", doc.title),
        orientation: TabOrientation::Horizontal,
        items: vec![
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
        ],
        root_class: Some(p::DOC_TABS_ROOT.into()),
        list_class: Some(p::DOC_TABS_LIST.into()),
        tab_class: Some(p::DOC_TAB_BTN.into()),
        panel_class: Some(p::DOC_TAB_PANEL.into()),
        code_class: None,
    }
}

pub const DOCS: &[PrimitiveDoc] = &[
    PrimitiveDoc {
        slug: "dialog",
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
        slug: "tabs",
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
        props: &[
            ("id", "String", "Panel ID wired to aria-controls"),
            ("trigger_label", "String", "Button text"),
            ("default_open", "bool", "Initial SSR state"),
            ("disabled", "bool", "Disables trigger button"),
            ("children", "R: Renderable", "Panel body"),
        ],
        data_attrs: &["data-state=\"open|closed\"", "data-closing", "aria-expanded"],
    },
    PrimitiveDoc {
        slug: "popover",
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
        props: &[
            ("id", "String", "Menu ID wired to aria-controls"),
            ("trigger_label", "String", "Button text"),
            ("items", "Vec<MenuEntry>", "Item (button or href link) / Separator"),
            ("*_class", "Option<String>", "root, trigger, menu, item, separator"),
        ],
        data_attrs: &["popover=\"manual\"", "role=\"menuitemcheckbox\"", "data-highlighted"],
    },
    PrimitiveDoc {
        slug: "tooltip",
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
        props: &[
            ("id", "String", "Wired to trigger aria-describedby"),
            ("content", "String", "Tooltip text"),
            ("side", "PopoverSide", "Top, Bottom, Left, Right"),
            ("delay_ms", "u32", "Initial hover delay (skipped when warm)"),
            ("trigger", "R: Renderable", "Button, link, or focusable element"),
        ],
        data_attrs: &["data-state", "data-instant", "data-closing", "aria-describedby"],
    },
    PrimitiveDoc {
        slug: "switch",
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
        slug: "select",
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
        slug: "radio-group",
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
        slug: "field",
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
        props: &[
            ("id", "String", "Base ID for label, hint, and error"),
            ("label", "String", "Visible <label for=\"<id>\">"),
            ("hint / error", "Option<String>", "Optional helper and error lines"),
            ("required / disabled", "bool", "Sets data-required / data-disabled"),
            ("control", "R: Renderable", "Your input, select, or textarea"),
        ],
        data_attrs: &["data-invalid", "data-required", "data-disabled"],
    },
    PrimitiveDoc {
        slug: "copy-button",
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
        props: &[
            ("text", "String", "Exact string written to clipboard"),
            ("label", "String", "Default button text"),
            ("copied_label", "String", "Temporary confirmation label"),
            ("button_class", "Option<String>", "Optional scoped class"),
        ],
        data_attrs: &["data-state=\"idle|copied\"", "data-copied-label", "aria-live=\"polite\""],
    },
    PrimitiveDoc {
        slug: "toast-region",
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
        props: &[
            ("items", "Vec<ToastItem>", "Optional SSR initial toasts"),
            ("region_class", "Option<String>", "Fixed container class"),
            ("toast_class", "Option<String>", "Individual toast card class"),
            ("close_class", "Option<String>", "Dismiss button class"),
        ],
        data_attrs: &["popover=\"manual\"", "--toast-index", "--toast-offset-y", "data-expanded", "data-swiping"],
    },
];
