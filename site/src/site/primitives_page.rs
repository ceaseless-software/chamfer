use crate::{
    primitives::site_theme_toggle::SiteThemeToggle, styles::primitives_page as p, SITE_CSS_HASH,
};
use chamfer_ui::{
    Accordion, AccordionItem, AccordionMode, AlertDialog, Collapsible, CopyButton, Dialog,
    DropdownMenu, Field, MenuEntry, Popover, PopoverAlign, PopoverSide, RadioGroup, RadioOption,
    RadioOrientation, Select, SelectOption, Switch, TabItem, TabOrientation, Tabs, ToastItem,
    ToastRegion, Tooltip,
};
use hypertext::prelude::*;

pub fn render_primitives_page(asset_prefix: &str, js_hash: &str) -> String {
    let prefix = asset_prefix.trim_end_matches('/');
    let tokens_href = format!("{prefix}/tokens.css");
    let theme_init_href = format!("{prefix}/theme-init.js");
    let css_href = format!("{prefix}/chamfer.{SITE_CSS_HASH}.css");
    let js_href = format!("{prefix}/chamfer.{js_hash}.js");

    let dialog = Dialog {
        id: "prim-dialog".into(),
        title: "Dialog primitive".into(),
        close_label: "Close dialog".into(),
        dialog_class: Some(p::DIALOG.into()),
        header_class: Some(p::DIALOG_HEAD.into()),
        title_class: Some(p::DIALOG_TITLE.into()),
        close_class: Some(p::BTN.into()),
        body_class: Some(p::DIALOG_BODY.into()),
        children: "Press Escape, click outside, or use Close to dismiss and restore focus.",
    };

    let alert_dialog = AlertDialog {
        id: "prim-alert".into(),
        title: "Delete this item?".into(),
        description: Some("Backdrop click is blocked on AlertDialog.".into()),
        close_on_escape: true,
        dialog_class: Some(p::DIALOG.into()),
        title_class: Some(p::DIALOG_TITLE.into()),
        description_class: Some(p::FIELD_HINT.into()),
        body_class: Some(p::DIALOG_BODY.into()),
        children: rsx! {
            <div class=(p::DIALOG_ACTIONS)>
                <button type="button" class=(p::BTN) data-alert-cancel>"Cancel"</button>
                <button type="button" class=(p::BTN_PRIMARY) data-alert-action>"Confirm"</button>
            </div>
        },
    };

    let tabs = Tabs {
        id_prefix: "prim-tabs".into(),
        aria_label: "Sample tabs".into(),
        orientation: TabOrientation::Horizontal,
        items: vec![
            TabItem {
                id: "one".into(),
                label: "Overview".into(),
                content: "Use ArrowLeft, ArrowRight, Home, or End.".into(),
                is_code: false,
                is_raw_html: false,
            },
            TabItem {
                id: "two".into(),
                label: "Tokens".into(),
                content: "Styled strictly via data-state=\"active\".".into(),
                is_code: false,
                is_raw_html: false,
            },
            TabItem {
                id: "three".into(),
                label: "Keyboard".into(),
                content: "Roving tabindex keeps focus predictable.".into(),
                is_code: false,
                is_raw_html: false,
            },
        ],
        list_class: Some(p::TABS_LIST.into()),
        tab_class: Some(p::TAB_BTN.into()),
        panel_class: Some(p::TAB_PANEL.into()),
        ..Default::default()
    };

    let accordion = Accordion {
        id_prefix: "prim-acc".into(),
        mode: AccordionMode::Single,
        items: vec![
            AccordionItem {
                id: "a1".into(),
                trigger: "Why Light DOM?".into(),
                content: "Design tokens and @layer rules flow right in without Shadow DOM walls."
                    .into(),
                default_open: true,
                disabled: false,
            },
            AccordionItem {
                id: "a2".into(),
                trigger: "Single or multiple?".into(),
                content: "Set AccordionMode::Single or AccordionMode::Multiple.".into(),
                default_open: false,
                disabled: false,
            },
        ],
        root_class: Some(p::ACCORDION.into()),
        item_class: Some(p::ACCORDION_ITEM.into()),
        trigger_class: Some(p::ACCORDION_TRIGGER.into()),
        content_class: Some(p::ACCORDION_CONTENT.into()),
    };

    let collapsible = Collapsible {
        id: "prim-col".into(),
        trigger_label: "Toggle details".into(),
        default_open: false,
        disabled: false,
        root_class: None,
        trigger_class: Some(p::BTN.into()),
        panel_class: Some(p::PANEL.into()),
        children: "Single trigger + panel disclosure primitive.",
    };

    let popover = Popover {
        id: "prim-pop".into(),
        trigger_label: "Open popover".into(),
        side: PopoverSide::Bottom,
        align: PopoverAlign::Start,
        root_class: None,
        trigger_class: Some(p::BTN.into()),
        panel_class: Some(p::PANEL.into()),
        children: "Collision-aware popover with Escape and outside-click dismiss.",
    };

    let menu = DropdownMenu {
        id: "prim-menu".into(),
        trigger_label: "Actions".into(),
        items: vec![
            MenuEntry::Item {
                id: "m-edit".into(),
                label: "Edit".into(),
                href: None,
                disabled: false,
            },
            MenuEntry::Item {
                id: "m-dup".into(),
                label: "Duplicate".into(),
                href: None,
                disabled: false,
            },
            MenuEntry::Separator,
            MenuEntry::Item {
                id: "m-arch".into(),
                label: "Archive".into(),
                href: None,
                disabled: true,
            },
        ],
        root_class: None,
        trigger_class: Some(p::BTN.into()),
        menu_class: Some(p::MENU_LIST.into()),
        item_class: Some(p::MENU_ITEM.into()),
        separator_class: Some(p::MENU_SEP.into()),
    };

    let tooltip = Tooltip {
        id: "prim-tip".into(),
        content: "Shown on hover or keyboard focus".into(),
        side: PopoverSide::Top,
        delay_ms: 0,
        root_class: Some(p::TOOLTIP_WRAP.into()),
        content_class: Some(p::TOOLTIP_CONTENT.into()),
        trigger: rsx! { <button type="button" class=(p::BTN)>"Focus or hover me"</button> },
    };

    let switch = Switch {
        id: "prim-switch".into(),
        name: Some("notifications".into()),
        value: Some("yes".into()),
        checked: false,
        disabled: false,
        label: "Enable notifications".into(),
        root_class: Some(p::SWITCH_TRACK.into()),
        thumb_class: Some(p::SWITCH_THUMB.into()),
    };

    let select = Select {
        id: "prim-select".into(),
        name: "framework".into(),
        placeholder: "Choose a skin".into(),
        value: Some("mist".into()),
        options: vec![
            SelectOption {
                value: "mist".into(),
                label: "Nordic Mist".into(),
                disabled: false,
            },
            SelectOption {
                value: "serif".into(),
                label: "Editorial Serif".into(),
                disabled: false,
            },
            SelectOption {
                value: "mono".into(),
                label: "Terminal Mono".into(),
                disabled: false,
            },
        ],
        root_class: None,
        trigger_class: Some(p::BTN.into()),
        list_class: Some(p::SELECT_LIST.into()),
        option_class: Some(p::SELECT_OPTION.into()),
    };

    let radio_group = RadioGroup {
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
            RadioOption {
                value: "team".into(),
                label: "Team".into(),
                disabled: false,
            },
        ],
        root_class: Some(p::RADIO_GROUP.into()),
        item_class: Some(p::RADIO_ITEM.into()),
    };

    let field_control = rsx! {
        <input
            id="prim-email"
            type="email"
            class=(p::FIELD_INPUT)
            aria-describedby="prim-email-hint prim-email-error"
            aria-invalid="true"
            placeholder="you@example.com"
        />
    };
    let field = Field {
        id: "prim-email".into(),
        label: "Work email".into(),
        hint: Some("Used for release notifications.".into()),
        error: Some("Please enter a valid email address.".into()),
        required: true,
        disabled: false,
        root_class: Some(p::FIELD_ROOT.into()),
        label_class: Some(p::FIELD_LABEL.into()),
        hint_class: Some(p::FIELD_HINT.into()),
        error_class: Some(p::FIELD_ERROR.into()),
        control: field_control,
    };

    let copy = CopyButton {
        text: "cargo add chamfer chamfer-ui".into(),
        label: "Copy install command".into(),
        copied_label: "Copied!".into(),
        button_class: Some(p::BTN.into()),
    };

    let toast_region = ToastRegion {
        region_class: Some(p::TOAST_REGION.into()),
        toast_class: Some(p::TOAST.into()),
        close_class: Some(p::BTN.into()),
        items: vec![ToastItem {
            title: "chamfer-ui loaded".into(),
            description: Some("14 headless primitives ready.".into()),
            tone: "info".into(),
        }],
    };

    rsx! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8" />
                <meta name="viewport" content="width=device-width, initial-scale=1" />
                <meta name="color-scheme" content="light dark" />
                <script src=(theme_init_href) blocking="render"></script>
                <title>"chamfer-ui — Headless Primitives Harness"</title>
                <link rel="stylesheet" href=(tokens_href) />
                <link rel="stylesheet" href=(css_href) />
                <script src=(js_href) defer></script>
            </head>
            <body class=(p::PAGE)>
                <main class=(p::MAIN)>
                    <header class=(p::HEADER)>
                        <div class=(p::HEADER_TOP)>
                            <a href="/" class=(p::BACK_LINK)>"← Back to Chamfer showcase"</a>
                            (SiteThemeToggle)
                        </div>
                        <h1 class=(p::H1)>"chamfer-ui — 14 headless primitives"</h1>
                        <p class=(p::LEAD)>"Unstyled WAI-ARIA APG components in Rust (hypertext) + Light-DOM Custom Elements. Zero CSS inside the crate; styled here only via tokens and data-* attributes."</p>
                    </header>

                    <div class=(p::GRID)>
                        <article class=(p::CARD)><h2 class=(p::CARD_TITLE)>"Dialog"</h2><p class=(p::CARD_META)>"<ch-dialog> · data-state"</p><button type="button" class=(p::BTN_PRIMARY) data-open-dialog="prim-dialog">"Open dialog"</button>(&dialog)</article>
                        <article class=(p::CARD)><h2 class=(p::CARD_TITLE)>"AlertDialog"</h2><p class=(p::CARD_META)>"<ch-alert-dialog> · role=alertdialog"</p><button type="button" class=(p::BTN) data-open-alert-dialog="prim-alert">"Open alert dialog"</button>(&alert_dialog)</article>
                        <article class=(p::CARD)><h2 class=(p::CARD_TITLE)>"Tabs"</h2><p class=(p::CARD_META)>"<ch-tabs> · roving tabindex"</p>(&tabs)</article>
                        <article class=(p::CARD)><h2 class=(p::CARD_TITLE)>"Accordion"</h2><p class=(p::CARD_META)>"<ch-accordion> · single / multiple"</p>(&accordion)</article>
                        <article class=(p::CARD)><h2 class=(p::CARD_TITLE)>"Collapsible"</h2><p class=(p::CARD_META)>"<ch-collapsible> · aria-expanded"</p>(&collapsible)</article>
                        <article class=(p::CARD)><h2 class=(p::CARD_TITLE)>"Popover"</h2><p class=(p::CARD_META)>"<ch-popover> · collision flip"</p>(&popover)</article>
                        <article class=(p::CARD)><h2 class=(p::CARD_TITLE)>"DropdownMenu"</h2><p class=(p::CARD_META)>"<ch-menu> · typeahead + arrows"</p>(&menu)</article>
                        <article class=(p::CARD)><h2 class=(p::CARD_TITLE)>"Tooltip"</h2><p class=(p::CARD_META)>"<ch-tooltip> · aria-describedby"</p>(&tooltip)</article>
                        <article class=(p::CARD)><h2 class=(p::CARD_TITLE)>"Switch"</h2><p class=(p::CARD_META)>"<ch-switch> · form synced"</p>(&switch)</article>
                        <article class=(p::CARD)><h2 class=(p::CARD_TITLE)>"Select"</h2><p class=(p::CARD_META)>"<ch-select> · listbox + typeahead"</p>(&select)</article>
                        <article class=(p::CARD)><h2 class=(p::CARD_TITLE)>"RadioGroup"</h2><p class=(p::CARD_META)>"<ch-radio-group> · hidden input"</p>(&radio_group)</article>
                        <article class=(p::CARD)><h2 class=(p::CARD_TITLE)>"Field"</h2><p class=(p::CARD_META)>"pure Rust SSR · data-invalid"</p>(&field)</article>
                        <article class=(p::CARD)><h2 class=(p::CARD_TITLE)>"CopyButton"</h2><p class=(p::CARD_META)>"<ch-copy> · aria-live"</p>(&copy)</article>
                        <article class=(p::CARD)><h2 class=(p::CARD_TITLE)>"ToastRegion"</h2><p class=(p::CARD_META)>"<ch-toast-region> · CustomEvent ch-toast"</p><p class=(p::FIELD_HINT)>"Dispatch window CustomEvent('ch-toast') to append a toast without innerHTML."</p></article>
                    </div>
                </main>
                (&toast_region)
            </body>
        </html>
    }
    .render()
    .into_inner()
}
