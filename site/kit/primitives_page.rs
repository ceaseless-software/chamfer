use crate::{
    kit::primitives_docs::{
        find_doc, guide_slugs, guide_title, is_valid_guide_slug, is_valid_slug, primitive_slugs,
        render_authoring_tabs, render_doc_tabs, render_testing_tabs, slug_title, CATEGORIES,
        DEFAULT_GUIDE_SLUG, DEFAULT_SLUG, DOCS, GUIDE_SLUGS,
    },
    kit_styles::primitives_page as p,
    site::{
        brand::{social_meta_tags, CHAMFER_FAVICON_HREF, CHAMFER_LOGO_SVG, GITHUB_ICON_SVG},
        diagrams::BuildPipelineDiagram,
        guides_sections,
    },
    KIT_CSS_HASH, SITE_CSS_HASH,
};
use chamfer_ui::{
    Accordion, AccordionItem, AccordionMode, Alert, AlertDialog, AlertTone, Avatar, Badge,
    Breadcrumb, BreadcrumbItem, Button, ButtonKind, Card, Checkbox, Collapsible, Combobox, Command,
    CommandItem, CopyButton, DataTable, Dialog, DropdownMenu, Field, FileDropzone, Form,
    FormEnctype, FormErrors, FormMethod, FormSummary, Input, Kbd, MenuEntry, Pagination, Popover,
    PopoverAlign, PopoverSide, Progress, RadioGroup, RadioOption, RadioOrientation, Select,
    SelectOption, Separator, SeparatorOrientation, Sheet, SheetSide, Skeleton, Slider, SortDir,
    Switch, TabItem, TabOrientation, TableColumn, TableRow, Tabs, Textarea, ToastRegion, Tooltip,
};
use hypertext::{define_elements, prelude::*, Raw};

mod hypertext_elements {
    pub use hypertext::validation::hypertext_elements::*;
    super::define_elements! {
        ch_site_theme_toggle
    }
}

const MOON_ICON: &str = r#"<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z"/></svg>"#;
const SUN_ICON: &str = r#"<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="12" r="4"/><path d="M12 2v2M12 20v2M4.93 4.93l1.41 1.41M17.66 17.66l1.41 1.41M2 12h2M20 12h2M6.34 17.66l-1.41 1.41M19.07 4.93l-1.41 1.41"/></svg>"#;
const MENU_ICON: &str = r#"<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><path d="M4 6h16M4 12h16M4 18h16"/></svg>"#;

fn render_theme_toggle() -> impl Renderable {
    rsx! {
        <ch-site-theme-toggle class=(p::THEME_WRAP)>
            <button type="button" class=(p::THEME_BTN) data-theme-toggle>
                <span class=(p::THEME_TO_DARK)>
                    (Raw::dangerously_create(MOON_ICON))
                    <span class=(p::SR_ONLY)>"Switch to dark theme"</span>
                </span>
                <span class=(p::THEME_TO_LIGHT)>
                    (Raw::dangerously_create(SUN_ICON))
                    <span class=(p::SR_ONLY)>"Switch to light theme"</span>
                </span>
            </button>
        </ch-site-theme-toggle>
    }
}

fn render_preview(slug: &'static str) -> String {
    match slug {
        "button" => rsx! {
            <div class=(p::ROW_FLEX)>
                (Button { kind: ButtonKind::Button, href: None, variant: Some("default".into()), size: None, disabled: false, loading: false, aria_label: None, class: Some(p::BTN.into()), children: "Default" })
                (Button { kind: ButtonKind::Button, href: None, variant: Some("primary".into()), size: None, disabled: false, loading: false, aria_label: None, class: Some(p::BTN_PRIMARY.into()), children: "Primary" })
                (Button { kind: ButtonKind::Button, href: None, variant: Some("danger".into()), size: None, disabled: false, loading: false, aria_label: None, class: Some(p::BTN_DANGER.into()), children: "Danger" })
                (Button { kind: ButtonKind::Button, href: None, variant: None, size: None, disabled: true, loading: false, aria_label: None, class: Some(p::BTN_MUTED.into()), children: "Disabled" })
                (Button { kind: ButtonKind::Button, href: None, variant: None, size: None, disabled: false, loading: true, aria_label: None, class: Some(p::BTN_MUTED.into()), children: "Saving…" })
                (Button { kind: ButtonKind::Button, href: Some("/guides/authoring".into()), variant: None, size: None, disabled: false, loading: false, aria_label: None, class: Some(p::BTN_LINK.into()), children: "Link button →" })
            </div>
        }
        .render()
        .into_inner(),
        "input" => rsx! {
            <div class=(p::STACK_COL)>
                (Input { id: "prim-in-1".into(), name: "name".into(), input_type: Some("text".into()), value: None, placeholder: Some("Full name".into()), autocomplete: None, aria_describedby: None, disabled: false, readonly: false, required: false, invalid: false, class: Some(p::FIELD_INPUT.into()) })
                (Input { id: "prim-in-2".into(), name: "email".into(), input_type: Some("email".into()), value: Some("not-an-email".into()), placeholder: None, autocomplete: None, aria_describedby: None, disabled: false, readonly: false, required: true, invalid: true, class: Some(p::FIELD_INPUT.into()) })
            </div>
        }
        .render()
        .into_inner(),
        "textarea" => rsx! {
            <div class=(p::FIELD_ROOT)>
                <label for="prim-ta" class=(p::FIELD_LABEL)>"Release notes"</label>
                (Textarea { id: "prim-ta".into(), name: "notes".into(), value: None, placeholder: Some("Summarize what changed...".into()), rows: Some(4), aria_describedby: None, disabled: false, readonly: false, required: false, invalid: false, class: Some(p::FIELD_INPUT.into()) })
            </div>
        }
        .render()
        .into_inner(),
        "form" => {
            let mut sample_errors = FormErrors::new();
            sample_errors.add_field("email", "Enter a valid email address (example FormSummary).");
            let summary = FormSummary {
                title: "Server 422 example".into(),
                errors: &sample_errors,
                id_prefix: Some("prim-form-".into()),
                root_class: Some(p::FORM_SUMMARY.into()),
                title_class: Some(p::FORM_SUMMARY_TITLE.into()),
                list_class: Some(p::FORM_SUMMARY_LIST.into()),
                link_class: Some(p::FORM_SUMMARY_LINK.into()),
            };
            let f = Form {
                action: Some("/primitives/form".into()),
                method: FormMethod::Post,
                enctype: FormEnctype::UrlEncoded,
                novalidate: false,
                client_validate: true,
                focus_first_error: false,
                class: Some(p::STACK_COL.into()),
                children: rsx! {
                    (&summary)
                    (Field {
                        id: "prim-form-email".into(),
                        label: "Newsletter email".into(),
                        hint: Some("Validated with native HTML5 constraints + focus-first-error.".into()),
                        error: None,
                        required: true,
                        disabled: false,
                        root_class: Some(p::FIELD_ROOT.into()),
                        label_class: Some(p::FIELD_LABEL.into()),
                        hint_class: Some(p::FIELD_HINT.into()),
                        error_class: Some(p::FIELD_ERROR.into()),
                        control: Input { id: "prim-form-email".into(), name: "email".into(), input_type: Some("email".into()), value: None, placeholder: Some("you@example.com".into()), autocomplete: Some("email".into()), aria_describedby: Some("prim-form-email-hint prim-form-email-error".into()), disabled: false, readonly: false, required: true, invalid: false, class: Some(p::FIELD_INPUT.into()) },
                    })
                    (Button { kind: ButtonKind::Submit, href: None, variant: Some("primary".into()), size: None, disabled: false, loading: false, aria_label: None, class: Some(p::BTN_PRIMARY.into()), children: "Subscribe" })
                },
            };
            f.render().into_inner()
        }
        "file-dropzone" => {
            let dz = FileDropzone {
                id: "prim-dropzone".into(),
                name: "files".into(),
                label: "Drop files here or click to browse".into(),
                hint: Some("Up to 2 MB per file".into()),
                accept: Some("image/*,.pdf,.txt".into()),
                multiple: true,
                max_bytes: Some(2 * 1024 * 1024),
                root_class: Some(p::DZ_ROOT.into()),
                zone_class: Some(p::DZ_AREA.into()),
                input_class: Some(p::DZ_INPUT.into()),
                list_class: Some(p::DZ_LIST.into()),
                error_class: Some(p::FIELD_ERROR.into()),
                clear_class: Some(p::BTN.into()),
            };
            dz.render().into_inner()
        }
        "data-table" => {
            let dt = DataTable {
                id: "prim-data-table".into(),
                caption: "Workspace members".into(),
                columns: vec![
                    TableColumn {
                        key: "name".into(),
                        label: "Name".into(),
                        sortable: true,
                        sort_href: Some("#kit-data-table".into()),
                        sort_dir: Some(SortDir::Asc),
                        header_class: None,
                        sort_link_class: Some(p::DT_SORT_LINK.into()),
                    },
                    TableColumn {
                        key: "role".into(),
                        label: "Role".into(),
                        sortable: true,
                        sort_href: Some("#kit-data-table".into()),
                        sort_dir: None,
                        header_class: None,
                        sort_link_class: Some(p::DT_SORT_LINK.into()),
                    },
                    TableColumn {
                        key: "status".into(),
                        label: "Status".into(),
                        sortable: false,
                        sort_href: None,
                        sort_dir: None,
                        header_class: None,
                        sort_link_class: None,
                    },
                ],
                rows: vec![
                    TableRow {
                        id: "m1".into(),
                        cells: vec![
                            rsx! { "Ada Lovelace" }.render(),
                            rsx! { "Owner" }.render(),
                            rsx! { "Active" }.render(),
                        ],
                        selected: false,
                        row_class: None,
                    },
                    TableRow {
                        id: "m2".into(),
                        cells: vec![
                            rsx! { "Grace Hopper" }.render(),
                            rsx! { "Admin" }.render(),
                            rsx! { "Active" }.render(),
                        ],
                        selected: false,
                        row_class: None,
                    },
                    TableRow {
                        id: "m3".into(),
                        cells: vec![
                            rsx! { "Linus Torvalds" }.render(),
                            rsx! { "Maintainer" }.render(),
                            rsx! { "Invited" }.render(),
                        ],
                        selected: false,
                        row_class: None,
                    },
                ],
                selectable: true,
                sticky_header: true,
                empty_text: "No members found.".into(),
                selection_input_name: "ids".into(),
                root_class: Some(p::DT_ROOT.into()),
                bulk_bar_class: Some(p::DT_BULK_BAR.into()),
                wrap_class: Some(p::DT_WRAP.into()),
                table_class: Some(p::DT_TABLE.into()),
                thead_class: Some(p::DT_THEAD.into()),
                th_class: Some(p::DT_TH.into()),
                tr_class: Some(p::DT_ROW.into()),
                td_class: Some(p::DT_TD.into()),
                empty_class: Some(p::DT_EMPTY.into()),
                checkbox_class: None,
                bulk_actions: rsx! { <button type="button">"Archive"</button> },
            };
            dt.render().into_inner()
        }
        "breadcrumb" => {
            let bc = Breadcrumb {
                aria_label: "Breadcrumb".into(),
                separator: "/".into(),
                items: vec![
                    BreadcrumbItem { label: "Chamfer".into(), href: Some("/".into()) },
                    BreadcrumbItem { label: "Primitives".into(), href: Some("/primitives".into()) },
                    BreadcrumbItem { label: "Breadcrumb".into(), href: None },
                ],
                nav_class: None,
                list_class: Some(p::BC_LIST.into()),
                item_class: Some(p::BC_ITEM.into()),
                link_class: Some(p::BC_LINK.into()),
                current_class: Some(p::BC_CURRENT.into()),
                separator_class: Some(p::BC_SEP.into()),
            };
            bc.render().into_inner()
        }
        "pagination" => {
            let pag = Pagination {
                aria_label: "Pagination".into(),
                current: 2,
                total: 5,
                href_prefix: "?page=".into(),
                prev_label: "Prev".into(),
                next_label: "Next".into(),
                nav_class: None,
                list_class: Some(p::PAG_LIST.into()),
                link_class: Some(p::PAG_LINK.into()),
                current_class: Some(p::PAG_CURRENT.into()),
            };
            pag.render().into_inner()
        }
        "card" => {
            let card = Card {
                title: Some("Release summary".into()),
                description: Some("Static build metrics from chamfer-site.".into()),
                root_class: Some(p::DEMO_CARD.into()),
                header_class: Some(p::DEMO_CARD_HEAD.into()),
                title_class: Some(p::DEMO_CARD_TITLE.into()),
                description_class: Some(p::FIELD_HINT.into()),
                body_class: Some(p::DEMO_CARD_BODY.into()),
                children: "35 headless primitives compiled into one binary with zero Node and zero WASM.",
            };
            card.render().into_inner()
        }
        "badge" => rsx! {
            <div class=(p::ROW_FLEX)>
                (Badge { tone: None, class: Some(p::BADGE.into()), children: "Neutral" })
                (Badge { tone: Some("accent".into()), class: Some(p::BADGE.into()), children: "Accent" })
                (Badge { tone: Some("success".into()), class: Some(p::BADGE.into()), children: "Verified" })
                (Badge { tone: Some("danger".into()), class: Some(p::BADGE.into()), children: "Deprecated" })
            </div>
        }
        .render()
        .into_inner(),
        "avatar" => rsx! {
            <div class=(p::ROW_FLEX)>
                (Avatar { src: None, alt: "Small avatar".into(), fallback: "SM".into(), size: Some("sm".into()), root_class: Some(p::AVATAR.into()), img_class: None, fallback_class: None })
                (Avatar { src: None, alt: "Silouan Wright".into(), fallback: "SW".into(), size: Some("md".into()), root_class: Some(p::AVATAR.into()), img_class: None, fallback_class: None })
                (Avatar { src: None, alt: "Chamfer UI".into(), fallback: "CH".into(), size: Some("lg".into()), root_class: Some(p::AVATAR.into()), img_class: None, fallback_class: None })
            </div>
        }
        .render()
        .into_inner(),
        "separator" => rsx! {
            <div class=(p::STACK_COL)>
                <span class=(p::KEY_HINT)>"Section A"</span>
                (Separator { orientation: SeparatorOrientation::Horizontal, decorative: false, class: Some(p::SEP.into()) })
                <div class=(p::ROW_FLEX)>
                    <span>"Docs"</span>
                    (Separator { orientation: SeparatorOrientation::Vertical, decorative: true, class: Some(p::SEP.into()) })
                    <span>"Primitives"</span>
                    (Separator { orientation: SeparatorOrientation::Vertical, decorative: true, class: Some(p::SEP.into()) })
                    <span>"Guides"</span>
                </div>
            </div>
        }
        .render()
        .into_inner(),
        "kbd" => rsx! {
            <div class=(p::ROW_FLEX)>
                (Kbd { keys: vec!["⌘".into(), "K".into()], group_class: Some(p::KBD_GROUP.into()), key_class: Some(p::KBD_KEY.into()) })
                <span class=(p::KEY_HINT)>"·"</span>
                (Kbd { keys: vec!["Shift".into(), "Tab".into()], group_class: Some(p::KBD_GROUP.into()), key_class: Some(p::KBD_KEY.into()) })
            </div>
        }
        .render()
        .into_inner(),
        "skeleton" => rsx! {
            <div class=(p::SKEL_CARD)>
                (Skeleton { shape: Some("circle".into()), class: Some(p::SKEL_CIRCLE.into()) })
                <div class=(p::SKEL_LINES)>
                    (Skeleton { shape: Some("line".into()), class: Some(p::SKEL_LINE.into()) })
                    (Skeleton { shape: Some("line".into()), class: Some(p::SKEL_LINE_SM.into()) })
                </div>
            </div>
        }
        .render()
        .into_inner(),
        "alert" => rsx! {
            <div class=(p::STACK_COL)>
                (Alert { tone: AlertTone::Info, title: "Heads up".into(), root_class: Some(p::ALERT_BOX.into()), title_class: Some(p::ALERT_BOX_TITLE.into()), body_class: Some(p::ALERT_BOX_BODY.into()), children: "This uses role=\"status\" for polite announcements." })
                (Alert { tone: AlertTone::Success, title: "Build passed".into(), root_class: Some(p::ALERT_BOX.into()), title_class: Some(p::ALERT_BOX_TITLE.into()), body_class: Some(p::ALERT_BOX_BODY.into()), children: "All 35 primitives validated against tokens.css." })
                (Alert { tone: AlertTone::Danger, title: "Token rejected".into(), root_class: Some(p::ALERT_BOX.into()), title_class: Some(p::ALERT_BOX_TITLE.into()), body_class: Some(p::ALERT_BOX_BODY.into()), children: "Raw hex color blocked by Cargo AST check." })
            </div>
        }
        .render()
        .into_inner(),
        "progress" => rsx! {
            <div class=(p::STACK_COL)>
                <div class=(p::PROG_META)>
                    <span>"Uploading assets"</span>
                    <span class=(p::KEY_HINT)>"68%"</span>
                </div>
                (Progress { label: "Uploading assets".into(), value: Some(68.0), max: 100.0, root_class: Some(p::PROG_TRACK.into()), indicator_class: Some(p::PROG_BAR.into()) })
            </div>
        }
        .render()
        .into_inner(),
        "dialog" => {
            let nested = Dialog {
                id: "prim-dialog-nested".into(),
                title: "Nested dialog".into(),
                close_label: "Close nested dialog".into(),
                dialog_class: Some(p::DIALOG.into()),
                header_class: Some(p::DIALOG_HEAD.into()),
                title_class: Some(p::DIALOG_TITLE.into()),
                close_class: Some(p::DIALOG_CLOSE.into()),
                body_class: Some(p::DIALOG_BODY.into()),
                children: "Press Escape once to close only this inner dialog—the parent stays open and scroll-locked.",
            };
            let dialog = Dialog {
                id: "prim-dialog".into(),
                title: "Dialog primitive".into(),
                close_label: "Close dialog".into(),
                dialog_class: Some(p::DIALOG.into()),
                header_class: Some(p::DIALOG_HEAD.into()),
                title_class: Some(p::DIALOG_TITLE.into()),
                close_class: Some(p::DIALOG_CLOSE.into()),
                body_class: Some(p::DIALOG_BODY.into()),
                children: rsx! {
                    <p class=(p::DIALOG_COPY)>"Press Escape, click outside, or use Close to dismiss smoothly and restore focus."</p>
                    <div class=(p::DIALOG_ACTIONS)>
                        <button type="button" class=(p::BTN) data-open-dialog="prim-dialog-nested">"Open nested dialog"</button>
                    </div>
                },
            };
            rsx! {
                <button type="button" class=(p::BTN_PRIMARY) data-open-dialog="prim-dialog">"Open dialog"</button>
                (&dialog)
                (&nested)
            }.render().into_inner()
        }
        "alert-dialog" => {
            let alert_dialog = AlertDialog {
                id: "prim-alert".into(),
                title: "Delete this item?".into(),
                description: Some("Backdrop click is locked on AlertDialog so destructive actions stay intentional.".into()),
                close_on_escape: true,
                dialog_class: Some(p::ALERT_DIALOG.into()),
                title_class: Some(p::ALERT_TITLE.into()),
                description_class: Some(p::ALERT_DESC.into()),
                body_class: Some(p::ALERT_BODY.into()),
                children: rsx! {
                    <div class=(p::DIALOG_ACTIONS)>
                        <button type="button" class=(p::BTN) data-alert-cancel autofocus>"Cancel"</button>
                        <button type="button" class=(p::BTN_DANGER) data-alert-action>"Confirm delete"</button>
                    </div>
                },
            };
            rsx! {
                <button type="button" class=(p::BTN) data-open-alert-dialog="prim-alert">"Open alert dialog"</button>
                (&alert_dialog)
            }.render().into_inner()
        }
        "tabs" => {
            let tabs = Tabs {
                id_prefix: "prim-tabs".into(),
                aria_label: "Sample tabs".into(),
                orientation: TabOrientation::Horizontal,
                items: vec![
                    TabItem {
                        id: "one".into(),
                        label: "Overview".into(),
                        content: "Use ArrowLeft, ArrowRight, Home, or End to move focus cleanly."
                            .into(),
                        is_code: false,
                        is_raw_html: false,
                    },
                    TabItem {
                        id: "two".into(),
                        label: "Tokens".into(),
                        content: "Styled strictly via tokens.css and data-state=\"active\".".into(),
                        is_code: false,
                        is_raw_html: false,
                    },
                    TabItem {
                        id: "three".into(),
                        label: "Keyboard".into(),
                        content:
                            "Roving tabindex keeps focus predictable with zero framework runtime."
                                .into(),
                        is_code: false,
                        is_raw_html: false,
                    },
                ],
                root_class: Some(p::TABS_ROOT.into()),
                list_class: Some(p::TABS_LIST.into()),
                tab_class: Some(p::TAB_BTN.into()),
                panel_class: Some(p::TAB_PANEL.into()),
                ..Default::default()
            };
            tabs.render().into_inner()
        }
        "accordion" => {
            let accordion = Accordion {
                id_prefix: "prim-acc".into(),
                mode: AccordionMode::Single,
                items: vec![
                    AccordionItem {
                        id: "a1".into(),
                        trigger: "Why Light DOM?".into(),
                        content: "Design tokens and @layer rules flow straight in without Shadow DOM styling walls.".into(),
                        default_open: true,
                        disabled: false,
                    },
                    AccordionItem {
                        id: "a2".into(),
                        trigger: "How does height animation work?".into(),
                        content: "Native interpolate-size: allow-keywords animates block-size from 0 to auto; data-closing holds the panel open while CSS transitions finish.".into(),
                        default_open: false,
                        disabled: false,
                    },
                    AccordionItem {
                        id: "a3".into(),
                        trigger: "Single or multiple open?".into(),
                        content: "Switch between AccordionMode::Single and AccordionMode::Multiple on the Rust struct.".into(),
                        default_open: false,
                        disabled: false,
                    },
                ],
                root_class: Some(p::ACCORDION.into()),
                item_class: Some(p::ACCORDION_ITEM.into()),
                trigger_class: Some(p::ACCORDION_TRIGGER.into()),
                content_class: Some(p::ACCORDION_CONTENT.into()),
            };
            accordion.render().into_inner()
        }
        "collapsible" => {
            let collapsible = Collapsible {
                id: "prim-col".into(),
                trigger_label: "Toggle details".into(),
                default_open: false,
                disabled: false,
                root_class: Some(p::COLLAPSIBLE_ROOT.into()),
                trigger_class: Some(p::COLLAPSIBLE_TRIGGER.into()),
                panel_class: Some(p::COLLAPSIBLE_PANEL.into()),
                children: "Single trigger + panel disclosure with interruptible height and opacity transitions.",
            };
            collapsible.render().into_inner()
        }
        "popover" => {
            let popover = Popover {
                id: "prim-pop".into(),
                trigger_label: "Open popover".into(),
                side: PopoverSide::Bottom,
                align: PopoverAlign::Start,
                root_class: Some(p::FLOAT_ROOT.into()),
                trigger_class: Some(p::BTN.into()),
                panel_class: Some(p::FLOAT_PANEL.into()),
                children: "Origin-aware floating panel with collision flip, Escape dismiss, and outside-click close.",
            };
            rsx! {
                <div class=(p::CLIP_DEMO)>
                    <span class=(p::CLIP_NOTE)>"Inside overflow: hidden"</span>
                    (&popover)
                </div>
            }
            .render()
            .into_inner()
        }
        "dropdown-menu" => {
            let menu = DropdownMenu {
                id: "prim-menu".into(),
                trigger_label: "Actions".into(),
                items: vec![
                    MenuEntry::Label("View".into()),
                    MenuEntry::Checkbox {
                        id: "m-lines".into(),
                        label: "Show line numbers".into(),
                        checked: true,
                        disabled: false,
                    },
                    MenuEntry::Separator,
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
                root_class: Some(p::FLOAT_ROOT.into()),
                trigger_class: Some(p::MENU_TRIGGER.into()),
                menu_class: Some(p::MENU_LIST.into()),
                item_class: Some(p::MENU_ITEM.into()),
                label_class: Some(p::MENU_LABEL.into()),
                separator_class: Some(p::MENU_SEP.into()),
            };
            menu.render().into_inner()
        }
        "tooltip" => {
            let tip_a = Tooltip {
                id: "prim-tip-a".into(),
                content: "Shown after 220ms delay".into(),
                side: PopoverSide::Top,
                delay_ms: 220,
                root_class: Some(p::TOOLTIP_WRAP.into()),
                content_class: Some(p::TOOLTIP_CONTENT.into()),
                trigger: rsx! { <button type="button" class=(p::BTN)>"Hover or focus"</button> },
            };
            let tip_b = Tooltip {
                id: "prim-tip-b".into(),
                content: "Opens instantly when warm".into(),
                side: PopoverSide::Top,
                delay_ms: 220,
                root_class: Some(p::TOOLTIP_WRAP.into()),
                content_class: Some(p::TOOLTIP_CONTENT.into()),
                trigger: rsx! { <button type="button" class=(p::BTN)>"Adjacent tip"</button> },
            };
            rsx! {
                <div class=(p::ROW_FLEX)>
                    (&tip_a)
                    (&tip_b)
                </div>
            }
            .render()
            .into_inner()
        }
        "switch" => {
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
            rsx! {
                <div class=(p::SWITCH_ROW)>
                    (&switch)
                    <label for="prim-switch" class=(p::SWITCH_LABEL)>"Enable notifications"</label>
                </div>
            }
            .render()
            .into_inner()
        }
        "select" => {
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
                root_class: Some(p::FLOAT_ROOT.into()),
                trigger_class: Some(p::SELECT_TRIGGER.into()),
                list_class: Some(p::SELECT_LIST.into()),
                option_class: Some(p::SELECT_OPTION.into()),
            };
            select.render().into_inner()
        }
        "radio-group" => {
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
            radio_group.render().into_inner()
        }
        "field" => {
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
            field.render().into_inner()
        }
        "copy-button" => {
            let copy = CopyButton {
                text: "cargo add chamfer chamfer-ui".into(),
                label: "Copy install command".into(),
                copied_label: "Copied!".into(),
                button_class: Some(p::BTN.into()),
            };
            copy.render().into_inner()
        }
        "checkbox" => {
            let cb = Checkbox {
                id: "prim-checkbox".into(),
                name: "select_all".into(),
                value: "all".into(),
                label: "Select all items".into(),
                description: Some("Tri-state: click to cycle indeterminate → checked → unchecked.".into()),
                checked: false,
                indeterminate: true,
                disabled: false,
                required: false,
                invalid: false,
                root_class: Some(p::CHECKBOX_ROOT.into()),
                control_class: Some(p::SR_ONLY.into()),
                indicator_class: Some(p::CHECKBOX_BOX.into()),
                label_class: Some(p::CHECKBOX_LABEL.into()),
                description_class: Some(p::FIELD_HINT.into()),
            };
            cb.render().into_inner()
        }
        "sheet" => {
            let sheet = Sheet {
                id: "prim-sheet".into(),
                title: "Filter results".into(),
                description: Some("Slides in from the edge using native <dialog> and ch-dialog.".into()),
                close_label: "Close sheet".into(),
                side: SheetSide::Right,
                dialog_class: Some(p::SHEET_DIALOG.into()),
                header_class: Some(p::DIALOG_HEAD.into()),
                title_class: Some(p::DIALOG_TITLE.into()),
                description_class: Some(p::FIELD_HINT.into()),
                close_class: Some(p::DIALOG_CLOSE.into()),
                body_class: Some(p::DIALOG_BODY.into()),
                children: rsx! {
                    <p class=(p::DIALOG_COPY)>"Reuses scroll lock, Escape layering, and focus restore with zero extra JS."</p>
                    <div class=(p::DIALOG_ACTIONS)>
                        <button type="button" class=(p::BTN_PRIMARY) data-dialog-close>"Apply filters"</button>
                    </div>
                },
            };
            rsx! {
                <button type="button" class=(p::BTN) data-open-dialog="prim-sheet">"Open sheet"</button>
                (&sheet)
            }
            .render()
            .into_inner()
        }
        "combobox" => {
            let cbx = Combobox {
                id: "prim-combobox".into(),
                name: "crate".into(),
                placeholder: "Search crates...".into(),
                empty_text: "No matching crate.".into(),
                value: None,
                options: vec![
                    SelectOption { value: "axum".into(), label: "Axum".into(), disabled: false },
                    SelectOption { value: "hypertext".into(), label: "Hypertext".into(), disabled: false },
                    SelectOption { value: "lightningcss".into(), label: "Lightning CSS".into(), disabled: false },
                    SelectOption { value: "tokio".into(), label: "Tokio".into(), disabled: false },
                ],
                async_filter: false,
                root_class: Some(p::FLOAT_ROOT.into()),
                input_class: Some(p::FIELD_INPUT.into()),
                list_class: Some(p::SELECT_LIST.into()),
                option_class: Some(p::SELECT_OPTION.into()),
                empty_class: Some(p::FIELD_HINT.into()),
            };
            cbx.render().into_inner()
        }
        "command" => rsx! {
            <button type="button" class=(p::BTN) data-open-command="prim-cmd">"Open command palette (⌘K)"</button>
        }
        .render()
        .into_inner(),
        "slider" => {
            let sl = Slider {
                id: "prim-slider".into(),
                name: "density".into(),
                label: "UI density".into(),
                min: 0.0,
                max: 100.0,
                step: 5.0,
                value: 40.0,
                disabled: false,
                root_class: Some(p::SLIDER_ROOT.into()),
                track_class: Some(p::SLIDER_TRACK.into()),
                range_class: Some(p::SLIDER_RANGE.into()),
                thumb_class: Some(p::SLIDER_THUMB.into()),
            };
            rsx! {
                <div class=(p::SLIDER_WRAP)>
                    (&sl)
                    <span class=(p::KEY_HINT)>"Arrow keys · drag track · step 5"</span>
                </div>
            }
            .render()
            .into_inner()
        }
        _ => rsx! {
            <div class=(p::ROW_FLEX)>
                <button
                    type="button"
                    class=(p::BTN)
                    data-toast-trigger
                    data-toast-title="Build ready"
                    data-toast-description="Static assets compiled in 399 ms."
                    data-toast-tone="info"
                >"Info toast"</button>
                <button
                    type="button"
                    class=(p::BTN_PRIMARY)
                    data-toast-trigger
                    data-toast-title="Saved changes"
                    data-toast-description="All 35 primitives passed checks."
                    data-toast-tone="success"
                    data-toast-action-label="Undo"
                >"Success toast"</button>
                <button
                    type="button"
                    class=(p::BTN_DANGER)
                    data-toast-trigger
                    data-toast-title="Delete failed"
                    data-toast-description="Token validation rejected raw hex."
                    data-toast-tone="danger"
                >"Danger toast"</button>
            </div>
        }
        .render()
        .into_inner(),
    }
}

fn render_nav_tree(active_slug: &str) -> String {
    rsx! {
        <div class=(p::INSTALL_BAR)>
            <code class=(p::INSTALL_CODE)>"cargo add chamfer chamfer-ui"</code>
            (CopyButton {
                text: "cargo add chamfer chamfer-ui".into(),
                label: "Copy".into(),
                copied_label: "Copied".into(),
                button_class: Some(p::COPY_BTN.into()),
            })
        </div>
        <nav aria-label="Primitives">
            <div class=(p::NAV_GROUP)>
                <div class=(p::NAV_GROUP_LABEL)>"Getting started"</div>
                <ul class=(p::NAV_LIST)>
                    <li>
                        <a
                            href="/primitives"
                            class=(p::NAV_LINK)
                            aria-current=(if active_slug == "overview" { Some("page") } else { None })
                        >"Overview"</a>
                    </li>
                </ul>
            </div>
            @for category in CATEGORIES {
                <div class=(p::NAV_GROUP)>
                    <div class=(p::NAV_GROUP_LABEL)>(*category)</div>
                    <ul class=(p::NAV_LIST)>
                        @for doc in DOCS {
                            @if doc.category == *category {
                                <li>
                                    <a
                                        href=(format!("/primitives/{}", doc.slug))
                                        class=(p::NAV_LINK)
                                        aria-current=(if doc.slug == active_slug { Some("page") } else { None })
                                    >(doc.title)</a>
                                </li>
                            }
                        }
                    </ul>
                </div>
            }
        </nav>
    }
    .render()
    .into_inner()
}

fn render_guides_nav_tree(active_slug: &str) -> String {
    let core_slugs = ["authoring", "testing", "cookbook"];
    let arch_slugs = ["askama", "compare", "faq"];
    rsx! {
        <div class=(p::INSTALL_BAR)>
            <code class=(p::INSTALL_CODE)>"cargo add chamfer"</code>
            (CopyButton {
                text: "cargo add chamfer".into(),
                label: "Copy".into(),
                copied_label: "Copied".into(),
                button_class: Some(p::COPY_BTN.into()),
            })
        </div>
        <nav aria-label="Chamfer Guides">
            <div class=(p::NAV_GROUP)>
                <div class=(p::NAV_GROUP_LABEL)>"Core guides"</div>
                <ul class=(p::NAV_LIST)>
                    @for (slug, label) in GUIDE_SLUGS {
                        @if core_slugs.contains(slug) {
                            <li>
                                <a
                                    href=(format!("/guides/{slug}"))
                                    class=(p::NAV_LINK)
                                    aria-current=(if *slug == active_slug { Some("page") } else { None })
                                >(*label)</a>
                            </li>
                        }
                    }
                </ul>
            </div>
            <div class=(p::NAV_GROUP)>
                <div class=(p::NAV_GROUP_LABEL)>"Architecture & comparisons"</div>
                <ul class=(p::NAV_LIST)>
                    @for (slug, label) in GUIDE_SLUGS {
                        @if arch_slugs.contains(slug) {
                            <li>
                                <a
                                    href=(format!("/guides/{slug}"))
                                    class=(p::NAV_LINK)
                                    aria-current=(if *slug == active_slug { Some("page") } else { None })
                                >(*label)</a>
                            </li>
                        }
                    }
                </ul>
            </div>
            <div class=(p::NAV_GROUP)>
                <div class=(p::NAV_GROUP_LABEL)>"Companion library"</div>
                <ul class=(p::NAV_LIST)>
                    <li>
                        <a href="/primitives" class=(p::NAV_LINK)>"Chamfer UI (35 primitives)"</a>
                    </li>
                </ul>
            </div>
        </nav>
    }
    .render()
    .into_inner()
}

fn render_pager(active_slug: &str) -> String {
    let slugs = primitive_slugs();
    let (prev, next) = if active_slug == "overview" {
        (None, slugs.first().map(|s| (*s, slug_title(s))))
    } else {
        let Some(idx) = slugs.iter().position(|s| *s == active_slug) else {
            return String::new();
        };
        let prev = if idx == 0 {
            Some(("overview", "Overview"))
        } else {
            slugs.get(idx - 1).map(|s| (*s, slug_title(s)))
        };
        let next = slugs.get(idx + 1).map(|s| (*s, slug_title(s)));
        (prev, next)
    };

    rsx! {
        <nav class=(p::PAGER) aria-label="Pagination">
            @if let Some((prev_slug, prev_label)) = prev {
                @let prev_href = if prev_slug == "overview" {
                    "/primitives".to_string()
                } else {
                    format!("/primitives/{prev_slug}")
                };
                <a href=(prev_href) class=(p::PAGER_LINK)>
                    <span class=(p::PAGER_DIR)>"← Previous"</span>
                    <span class=(p::PAGER_TITLE)>(prev_label)</span>
                </a>
            } @else {
                <span></span>
            }
            @if let Some((next_slug, next_label)) = next {
                <a href=(format!("/primitives/{next_slug}")) class=(format!("{} {}", p::PAGER_LINK, p::PAGER_NEXT))>
                    <span class=(p::PAGER_DIR)>"Next →"</span>
                    <span class=(p::PAGER_TITLE)>(next_label)</span>
                </a>
            }
        </nav>
    }
    .render()
    .into_inner()
}

fn render_guides_pager(active_slug: &str) -> String {
    let slugs = guide_slugs();
    let Some(idx) = slugs.iter().position(|s| *s == active_slug) else {
        return String::new();
    };
    let prev = idx.checked_sub(1).and_then(|i| slugs.get(i).copied());
    let next = slugs.get(idx + 1).copied();

    rsx! {
        <nav class=(p::PAGER) aria-label="Pagination">
            @if let Some(prev_slug) = prev {
                <a href=(format!("/guides/{prev_slug}")) class=(p::PAGER_LINK)>
                    <span class=(p::PAGER_DIR)>"← Previous"</span>
                    <span class=(p::PAGER_TITLE)>(guide_title(prev_slug).unwrap_or(prev_slug))</span>
                </a>
            } @else {
                <span></span>
            }
            @if let Some(next_slug) = next {
                <a href=(format!("/guides/{next_slug}")) class=(format!("{} {}", p::PAGER_LINK, p::PAGER_NEXT))>
                    <span class=(p::PAGER_DIR)>"Next →"</span>
                    <span class=(p::PAGER_TITLE)>(guide_title(next_slug).unwrap_or(next_slug))</span>
                </a>
            }
        </nav>
    }
    .render()
    .into_inner()
}

fn render_guide_article(slug: &str) -> String {
    match slug {
        "authoring" => rsx! {
            <article id="authoring" class=(p::DOC_ARTICLE)>
                <div class=(p::DOC_HEAD)>
                    <div class=(p::DOC_TITLE_ROW)>
                        <h1 class=(p::H1)>"Build your own component"</h1>
                        <span class=(p::TAG_BADGE)>"5-rule contract"</span>
                    </div>
                    <span class=(p::KEY_HINT)>"3-file triad"</span>
                </div>
                <p class=(p::DOC_SUMMARY)>
                    "How to author reusable components with Chamfer—for your own app or as a publishable crate—without React, Shadow DOM, or global listeners. Just like Tailwind is separate from Tailwind UI, this workflow applies whether or not you use chamfer-ui."
                </p>
                <div class=(p::RULE_CARD)>
                    <ol class=(p::RULE_LIST)>
                        <li><strong>"Owned props & 3-file triad:"</strong>" Keep "<code>"<name>.rs"</code>", optional "<code>"<name>.module.css"</code>", and optional "<code>"<name>.client.js"</code>" in one folder with owned "<code>"String"</code>"/"<code>"Vec"</code>" props."</li>
                        <li><strong>"Headless state contract:"</strong>" Expose "<code>"Option<String>"</code>" class slots and signal state only via ARIA, "<code>"data-state"</code>", and CSS vars—never inline styles or raw hex."</li>
                        <li><strong>"Swap-safe Light-DOM lifecycle:"</strong>" Abort any prior "<code>"AbortController"</code>" at the top of "<code>"connectedCallback()"</code>", pass "<code>"{ signal }"</code>", abort on disconnect, and guard "<code>"customElements.get()"</code>"."</li>
                        <li><strong>"Compile-time CSS & JS governance:"</strong>" Cargo enforces design tokens, scoped "<code>"@keyframes"</code>", KB budgets, and CSP-clean Light-DOM JS before review—and optional "<code>"chamfer-ui"</code>" primitives are there when you don't want to write ARIA widgets from scratch."</li>
                        <li><strong>"Publishable UI crate:"</strong>" Run "<code>"chamfer::compile_client_js"</code>" in "<code>"build.rs"</code>", export "<code>"pub const CLIENT_JS"</code>", and concat it in the host app."</li>
                    </ol>
                </div>
                <div class=(p::DOC_CODE)>
                    (render_authoring_tabs())
                </div>
                (BuildPipelineDiagram)
            </article>
        }
        .render()
        .into_inner(),
        "cookbook" => guides_sections::render_cookbook_guide(),
        "askama" => guides_sections::render_askama_guide(),
        "compare" => guides_sections::render_compare_guide(),
        "faq" => guides_sections::render_faq_guide(),
        _ => rsx! {
            <article id="testing" class=(p::DOC_ARTICLE)>
                <div class=(p::DOC_HEAD)>
                    <div class=(p::DOC_TITLE_ROW)>
                        <h1 class=(p::H1)>"Component testing"</h1>
                        <span class=(p::TAG_BADGE)>"Rust + Playwright"</span>
                    </div>
                    <span class=(p::KEY_HINT)>"2-layer Vitest flow"</span>
                </div>
                <p class=(p::DOC_SUMMARY)>
                    "Pair 0 ms Rust unit tests for SSR markup and ARIA invariants with real-browser Playwright assertions against any route rendering your Chamfer component."
                </p>
                <div class=(p::RULE_CARD)>
                    <ol class=(p::RULE_LIST)>
                        <li><strong>"Layer 1 — cargo test (0 ms):"</strong>" Render structs directly via "<code>".render().into_inner()"</code>" to verify ARIA wiring, initial state, and CSP-clean JS bundles."</li>
                        <li><strong>"Layer 2 — Playwright (real browser):"</strong>" Drive interactive behavior against a live route serving your component—verifying keyboard handling, focus flow, and computed styles."</li>
                        <li><strong>"Query by ARIA role, not data-* hooks:"</strong>" Use "<code>"getByRole"</code>", "<code>"getByLabel"</code>", "<code>"getByPlaceholder"</code>", and "<code>"getByText"</code>" so tests prove accessibility wiring works and never break on internal attribute or class refactors."</li>
                        <li><strong>"No JSDOM emulation:"</strong>" Real Chromium tests native "<code>"<dialog>"</code>", "<code>"popover=\"manual\""</code>", "<code>":starting-style"</code>", and "<code>"getComputedStyle()"</code>" accurately."</li>
                    </ol>
                </div>
                <div class=(p::DOC_CODE)>
                    (render_testing_tabs())
                </div>
            </article>
        }
        .render()
        .into_inner(),
    }
}

fn render_active_article(slug: &str) -> String {
    let doc = find_doc(slug).expect("validated primitive slug must exist");
    let preview = render_preview(doc.slug);
    rsx! {
        <article id=(format!("kit-{}", doc.slug)) class=(p::DOC_ARTICLE)>
            <div class=(p::DOC_HEAD)>
                <div class=(p::DOC_TITLE_ROW)>
                    <h1 class=(p::H1)>(doc.title)</h1>
                    <span class=(p::TAG_BADGE)>(doc.tag)</span>
                </div>
                <span class=(p::KEY_HINT)>(doc.keyboard)</span>
            </div>
            <p class=(p::DOC_SUMMARY)>(doc.summary)</p>
            <div class=(p::STAGE)>
                (Raw::dangerously_create(preview.as_str()))
            </div>
            <div class=(p::DOC_CODE)>
                (render_doc_tabs(doc))
            </div>
        </article>
    }
    .render()
    .into_inner()
}

pub fn render_guides_page(asset_prefix: &str, js_hash: &str) -> String {
    render_guide_route(DEFAULT_GUIDE_SLUG, asset_prefix, js_hash)
        .expect("default guide slug must exist")
}

pub fn render_guide_route(slug: &str, asset_prefix: &str, js_hash: &str) -> Option<String> {
    if !is_valid_guide_slug(slug) {
        return None;
    }

    let prefix = asset_prefix.trim_end_matches('/');
    let tokens_href = format!("{prefix}/tokens.css");
    let theme_init_href = format!("{prefix}/theme-init.js");
    let site_css_href = format!("{prefix}/chamfer.{SITE_CSS_HASH}.css");
    let css_href = format!("{prefix}/kit.{KIT_CSS_HASH}.css");
    let js_href = format!("{prefix}/chamfer.{js_hash}.js");
    let page_title = format!("{} — Chamfer Guides", guide_title(slug).unwrap_or("Guides"));

    let nav_html = render_guides_nav_tree(slug);
    let nav_sheet_html = format!(
        r#"<a href="/" class="{}">← Back to Chamfer showcase</a>{}"#,
        p::BACK_LINK,
        nav_html
    );
    let nav_sheet = Sheet {
        id: "guide-nav-sheet".into(),
        title: "Chamfer Guides".into(),
        description: Some("Component authoring & testing".into()),
        close_label: "Close guides menu".into(),
        side: SheetSide::Left,
        dialog_class: Some(p::SHEET_DIALOG.into()),
        header_class: Some(p::DIALOG_HEAD.into()),
        title_class: Some(p::DIALOG_TITLE.into()),
        description_class: Some(p::FIELD_HINT.into()),
        close_class: Some(p::DIALOG_CLOSE.into()),
        body_class: Some(p::DIALOG_BODY.into()),
        children: Raw::dangerously_create(nav_sheet_html.as_str()),
    };

    let article_html = render_guide_article(slug);
    let pager_html = render_guides_pager(slug);
    let canonical = format!("https://chamfer.ceaseless.software/guides/{slug}");
    let og_meta = social_meta_tags(
        &canonical,
        &page_title,
        "Component authoring, testing, modern CSS, and architecture guides for Chamfer.",
    );

    Some(
        rsx! {
            <!DOCTYPE html>
            <html lang="en">
                <head>
                    <meta charset="utf-8" />
                    <meta name="viewport" content="width=device-width, initial-scale=1" />
                    <meta name="color-scheme" content="light dark" />
                    <script src=(theme_init_href) blocking="render"></script>
                    <title>(page_title)</title>
                    <link rel="canonical" href=(canonical) />
                    (Raw::dangerously_create(og_meta.as_str()))
                    <link rel="icon" type="image/svg+xml" href=(CHAMFER_FAVICON_HREF) />
                    <link rel="stylesheet" href=(tokens_href) />
                    <link rel="stylesheet" href=(site_css_href) />
                    <link rel="stylesheet" href=(css_href) />
                    <script src=(js_href) defer></script>
                </head>
                <body class=(p::PAGE)>
                    <header class=(p::TOP_BAR)>
                        <div class=(p::TOP_BAR_INNER)>
                            <div class=(p::TOP_LEFT)>
                                <button
                                    type="button"
                                    class=(p::MENU_BTN)
                                    data-open-dialog="guide-nav-sheet"
                                    aria-label="Open guides menu"
                                >
                                    (Raw::dangerously_create(MENU_ICON))
                                    <span>"Guides"</span>
                                </button>
                                <a href="/" class=(p::BRAND_LINK)>
                                    (Raw::dangerously_create(CHAMFER_LOGO_SVG))
                                    <span>"Chamfer"</span>
                                </a>
                                <span class=(p::KEY_HINT)>"/"</span>
                                <span class=(p::TOP_TITLE)>"guides"</span>
                                <span class=(p::TAG_BADGE)>"chamfer"</span>
                            </div>
                            <div class=(p::ROW_FLEX)>
                                <a href="/primitives" class=(p::BACK_LINK)>"Chamfer UI →"</a>
                                <a
                                    href="https://github.com/ceaseless-software/chamfer"
                                    target="_blank"
                                    rel="noopener noreferrer"
                                    class=(p::THEME_BTN)
                                    aria-label="GitHub repository"
                                >
                                    (Raw::dangerously_create(GITHUB_ICON_SVG))
                                    <span class=(p::SR_ONLY)>"GitHub"</span>
                                </a>
                                (render_theme_toggle())
                            </div>
                        </div>
                    </header>

                    <div class=(p::DOCS_SHELL)>
                        <aside class=(p::SIDEBAR)>
                            (Raw::dangerously_create(nav_html.as_str()))
                        </aside>
                        <main class=(p::MAIN_PANE)>
                            (Raw::dangerously_create(article_html.as_str()))
                            (Raw::dangerously_create(pager_html.as_str()))
                        </main>
                    </div>

                    (&nav_sheet)
                </body>
            </html>
        }
        .render()
        .into_inner(),
    )
}

fn render_overview_article() -> String {
    rsx! {
        <article id="overview" class=(p::DOC_ARTICLE)>
            <section class=(p::OVERVIEW_HERO)>
                <span class=(p::TAG_BADGE)>"chamfer-ui · Headless Primitive Library"</span>
                <h1 class=(p::H1)>"Headless accessible primitives for Chamfer."</h1>
                <p class=(p::DOC_SUMMARY)>
                    "Built on the Chamfer paradigm—Rust (hypertext) markup, scoped Lightning CSS, and Light-DOM Custom Elements—and inspired by Radix UI, Base UI, Reka UI, and shadcn/ui. Every primitive ships unstyled with WAI-ARIA APG keyboard, focus, and top-layer behavior out of the box, themed strictly through your own tokens.css and .module.css."
                </p>
                <div class=(p::ROW_FLEX)>
                    <a href=(format!("/primitives/{DEFAULT_SLUG}")) class=(p::BTN_PRIMARY)>"Explore primitives →"</a>
                    <button type="button" class=(p::BTN) data-open-command="prim-cmd">"Quick jump (⌘K)"</button>
                </div>
            </section>

            <div class=(p::PILLAR_GRID)>
                <div class=(p::PILLAR_CARD)>
                    <h2 class=(p::PILLAR_TITLE)>"Unstyled & token-driven"</h2>
                    <p class=(p::PILLAR_BODY)>"Typed Option<String> class slots, data-state hooks, and CSS variables—zero Shadow DOM styling walls."</p>
                </div>
                <div class=(p::PILLAR_CARD)>
                    <h2 class=(p::PILLAR_TITLE)>"WAI-ARIA APG accessible"</h2>
                    <p class=(p::PILLAR_BODY)>"Roving tabindex, focus restoration, nested Escape stacks, zero-shift scroll lock, and proper screen-reader roles."</p>
                </div>
                <div class=(p::PILLAR_CARD)>
                    <h2 class=(p::PILLAR_TITLE)>"Browser-native primitives"</h2>
                    <p class=(p::PILLAR_BODY)>"Built on native <dialog>, popover=\"manual\", @starting-style, and interpolate-size with zero JS framework or WASM."</p>
                </div>
                <div class=(p::PILLAR_CARD)>
                    <h2 class=(p::PILLAR_TITLE)>"Copy-paste ready"</h2>
                    <p class=(p::PILLAR_BODY)>"Every component pairs a live preview with Rust usage, a compile-validated .module.css recipe, props API, and crate source."</p>
                </div>
            </div>

            @for category in CATEGORIES {
                <section class=(p::CATALOG_SECTION)>
                    <div class=(p::NAV_GROUP_LABEL)>(*category)</div>
                    <div class=(p::CATALOG_GRID)>
                        @for doc in DOCS {
                            @if doc.category == *category {
                                <a href=(format!("/primitives/{}", doc.slug)) class=(p::CATALOG_CARD)>
                                    <div class=(p::DOC_TITLE_ROW)>
                                        <span class=(p::CATALOG_TITLE)>(doc.title)</span>
                                        <span class=(p::TAG_BADGE)>(doc.tag)</span>
                                    </div>
                                    <p class=(p::CATALOG_BODY)>(doc.summary)</p>
                                </a>
                            }
                        }
                    </div>
                </section>
            }
        </article>
    }
    .render()
    .into_inner()
}

pub fn render_primitives_page(asset_prefix: &str, js_hash: &str) -> String {
    render_primitives_shell("overview", asset_prefix, js_hash)
}

pub fn render_primitives_route(slug: &str, asset_prefix: &str, js_hash: &str) -> Option<String> {
    if !is_valid_slug(slug) {
        return None;
    }
    Some(render_primitives_shell(slug, asset_prefix, js_hash))
}

fn render_primitives_shell(slug: &str, asset_prefix: &str, js_hash: &str) -> String {
    let prefix = asset_prefix.trim_end_matches('/');
    let tokens_href = format!("{prefix}/tokens.css");
    let theme_init_href = format!("{prefix}/theme-init.js");
    let site_css_href = format!("{prefix}/chamfer.{SITE_CSS_HASH}.css");
    let css_href = format!("{prefix}/kit.{KIT_CSS_HASH}.css");
    let js_href = format!("{prefix}/chamfer.{js_hash}.js");
    let page_title = if slug == "overview" {
        "chamfer-ui — Headless Accessible Primitives for Chamfer".to_string()
    } else {
        format!("{} — chamfer-ui Primitives", slug_title(slug))
    };

    let toast_region = ToastRegion {
        region_class: Some(p::TOAST_REGION.into()),
        toast_class: Some(p::TOAST.into()),
        close_class: Some(p::TOAST_CLOSE.into()),
        items: vec![],
    };

    let cmd_items: Vec<CommandItem> = DOCS
        .iter()
        .map(|doc| CommandItem {
            id: format!("cmd-{}", doc.slug),
            label: doc.title.into(),
            href: Some(format!("/primitives/{}", doc.slug)),
            group: Some(doc.category.into()),
            shortcut: None,
            disabled: false,
        })
        .collect();
    let command_palette = Command {
        id: "prim-cmd".into(),
        placeholder: "Jump to primitive...".into(),
        empty_text: "No matching primitive.".into(),
        shortcut_key: Some("k".into()),
        items: cmd_items,
        dialog_class: Some(p::CMD_DIALOG.into()),
        input_class: Some(p::CMD_INPUT.into()),
        list_class: Some(p::CMD_LIST.into()),
        group_class: Some(p::MENU_LABEL.into()),
        item_class: Some(p::MENU_ITEM.into()),
        shortcut_class: Some(p::KEY_HINT.into()),
        empty_class: Some(p::FIELD_HINT.into()),
    };

    let nav_html = render_nav_tree(slug);
    let nav_sheet_html = format!(
        r#"<a href="/" class="{}">← Back to Chamfer showcase</a><a href="/guides/authoring" class="{}">Chamfer Guides →</a>{}"#,
        p::BACK_LINK,
        p::BACK_LINK,
        nav_html
    );
    let nav_sheet = Sheet {
        id: "prim-nav-sheet".into(),
        title: "chamfer-ui".into(),
        description: Some("35 headless primitives".into()),
        close_label: "Close components menu".into(),
        side: SheetSide::Left,
        dialog_class: Some(p::SHEET_DIALOG.into()),
        header_class: Some(p::DIALOG_HEAD.into()),
        title_class: Some(p::DIALOG_TITLE.into()),
        description_class: Some(p::FIELD_HINT.into()),
        close_class: Some(p::DIALOG_CLOSE.into()),
        body_class: Some(p::DIALOG_BODY.into()),
        children: Raw::dangerously_create(nav_sheet_html.as_str()),
    };

    let article_html = if slug == "overview" {
        render_overview_article()
    } else {
        render_active_article(slug)
    };
    let pager_html = render_pager(slug);
    let canonical = if slug == "overview" {
        "https://chamfer.ceaseless.software/primitives".to_string()
    } else {
        format!("https://chamfer.ceaseless.software/primitives/{slug}")
    };
    let og_meta = social_meta_tags(
        &canonical,
        &page_title,
        "35 unstyled, WAI-ARIA accessible headless UI primitives for server-rendered Rust.",
    );

    rsx! {
            <!DOCTYPE html>
            <html lang="en">
                <head>
                    <meta charset="utf-8" />
                    <meta name="viewport" content="width=device-width, initial-scale=1" />
                    <meta name="color-scheme" content="light dark" />
                    <script src=(theme_init_href) blocking="render"></script>
                    <title>(page_title)</title>
                    <link rel="canonical" href=(canonical) />
                    (Raw::dangerously_create(og_meta.as_str()))
                    <link rel="icon" type="image/svg+xml" href=(CHAMFER_FAVICON_HREF) />
                    <link rel="stylesheet" href=(tokens_href) />
                    <link rel="stylesheet" href=(site_css_href) />
                    <link rel="stylesheet" href=(css_href) />
                    <script src=(js_href) defer></script>
                </head>
                <body class=(p::PAGE)>
                    <header class=(p::TOP_BAR)>
                        <div class=(p::TOP_BAR_INNER)>
                            <div class=(p::TOP_LEFT)>
                                <button
                                    type="button"
                                    class=(p::MENU_BTN)
                                    data-open-dialog="prim-nav-sheet"
                                    aria-label="Open components menu"
                                >
                                    (Raw::dangerously_create(MENU_ICON))
                                    <span>"Components"</span>
                                </button>
                                <a href="/" class=(p::BRAND_LINK)>
                                    (Raw::dangerously_create(CHAMFER_LOGO_SVG))
                                    <span>"Chamfer"</span>
                                </a>
                                <span class=(p::KEY_HINT)>"/"</span>
                                <span class=(p::TOP_TITLE)>"chamfer-ui"</span>
                                <span class=(p::TAG_BADGE)>"35 primitives"</span>
                            </div>
                            <div class=(p::ROW_FLEX)>
                                <a href="/guides/authoring" class=(p::BACK_LINK)>"Guides"</a>
                                <button type="button" class=(p::BTN) data-open-command="prim-cmd">"Quick jump (⌘K)"</button>
                                <a
                                    href="https://github.com/ceaseless-software/chamfer"
                                    target="_blank"
                                    rel="noopener noreferrer"
                                    class=(p::THEME_BTN)
                                    aria-label="GitHub repository"
                                >
                                    (Raw::dangerously_create(GITHUB_ICON_SVG))
                                    <span class=(p::SR_ONLY)>"GitHub"</span>
                                </a>
                                (render_theme_toggle())
                            </div>
                        </div>
                    </header>

                    <div class=(p::DOCS_SHELL)>
                        <aside class=(p::SIDEBAR)>
                            (Raw::dangerously_create(nav_html.as_str()))
                        </aside>
                        <main class=(p::MAIN_PANE)>
                            (Raw::dangerously_create(article_html.as_str()))
                            (Raw::dangerously_create(pager_html.as_str()))
                        </main>
                    </div>

                    (&nav_sheet)
                (&toast_region)
                (&command_palette)
            </body>
        </html>
    }
    .render()
    .into_inner()
}
