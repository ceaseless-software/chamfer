pub mod a_core;
pub mod accordion;
pub mod alert;
pub mod alert_dialog;
pub mod avatar;
pub mod badge;
pub mod breadcrumb;
pub mod button;
pub mod card;
pub mod checkbox;
pub mod collapsible;
pub mod combobox;
pub mod command;
pub mod copy_button;
pub mod data_table;
pub mod dialog;
pub mod dropdown_menu;
pub mod field;
pub mod file_dropzone;
pub mod form;
pub mod input;
pub mod kbd;
pub mod pagination;
pub mod popover;
pub mod progress;
pub mod radio_group;
pub mod select;
pub mod separator;
pub mod sheet;
pub mod skeleton;
pub mod slider;
pub mod switch;
pub mod tabs;
pub mod textarea;
pub mod toast;
pub mod tooltip;

pub use a_core::{
    DialogBody, DialogClose, DialogDescription, DialogFooter, DialogHeader, DialogRoot, DialogTitle,
};
pub use accordion::{Accordion, AccordionItem, AccordionMode};
pub use alert::{Alert, AlertTone};
pub use alert_dialog::AlertDialog;
pub use avatar::Avatar;
pub use badge::Badge;
pub use breadcrumb::{Breadcrumb, BreadcrumbItem};
pub use button::{Button, ButtonKind};
pub use card::Card;
pub use checkbox::Checkbox;
pub use collapsible::Collapsible;
pub use combobox::Combobox;
pub use command::{Command, CommandItem};
pub use copy_button::CopyButton;
pub use data_table::{DataTable, SortDir, TableColumn, TableRow};
pub use dialog::Dialog;
pub use dropdown_menu::{DropdownMenu, MenuEntry};
pub use field::Field;
pub use file_dropzone::FileDropzone;
pub use form::{Form, FormEnctype, FormErrors, FormMethod, FormSummary};
pub use input::Input;
pub use kbd::Kbd;
pub use pagination::Pagination;
pub use popover::{Popover, PopoverAlign, PopoverSide};
pub use progress::Progress;
pub use radio_group::{RadioGroup, RadioOption, RadioOrientation};
pub use select::{Select, SelectOption};
pub use separator::{Separator, SeparatorOrientation};
pub use sheet::{Sheet, SheetSide};
pub use skeleton::Skeleton;
pub use slider::Slider;
pub use switch::Switch;
pub use tabs::{TabItem, TabOrientation, Tabs};
pub use textarea::Textarea;
pub use toast::{ToastItem, ToastRegion};
pub use tooltip::Tooltip;

pub const CLIENT_JS: &str = include_str!(concat!(env!("OUT_DIR"), "/chamfer-ui.bundle.js"));
pub const CLIENT_JS_HASH: &str =
    include_str!(concat!(env!("OUT_DIR"), "/chamfer-ui.bundle.js.hash"));

#[cfg(test)]
mod tests {
    use super::*;
    use hypertext::prelude::*;

    #[test]
    fn client_js_bundle_registers_all_elements_and_is_csp_clean() {
        assert!(CLIENT_JS.starts_with("\"use strict\";\n"));
        assert!(!CLIENT_JS.contains("eval("));
        assert!(!CLIENT_JS.contains("new Function("));
        assert!(!CLIENT_JS.contains("attachShadow("));
        assert!(!CLIENT_JS.contains("innerHTML"));
        assert_eq!(CLIENT_JS_HASH.len(), 12);

        for tag in [
            "ch-accordion",
            "ch-alert-dialog",
            "ch-checkbox",
            "ch-collapsible",
            "ch-combobox",
            "ch-command",
            "ch-copy",
            "ch-data-table",
            "ch-dialog",
            "ch-file-dropzone",
            "ch-form",
            "ch-menu",
            "ch-popover",
            "ch-radio-group",
            "ch-select",
            "ch-slider",
            "ch-switch",
            "ch-tabs",
            "ch-toast-region",
            "ch-tooltip",
        ] {
            let needle = format!("customElements.define('{tag}'");
            assert!(CLIENT_JS.contains(&needle), "missing custom element {tag}");
        }
    }

    #[test]
    fn all_14_primitives_render_aria_and_state_attributes() {
        let dialog = Dialog {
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
        assert!(dialog.contains("aria-labelledby=\"d1-title\""));
        assert!(dialog.contains("data-state=\"closed\""));

        let alert = AlertDialog {
            id: "a1".into(),
            title: "Delete?".into(),
            description: Some("Cannot undo.".into()),
            close_on_escape: false,
            dialog_class: None,
            title_class: None,
            description_class: None,
            body_class: None,
            children: "actions",
        }
        .render()
        .into_inner();
        assert!(alert.contains("role=\"alertdialog\""));
        assert!(alert.contains("aria-describedby=\"a1-desc\""));
        assert!(alert.contains("data-close-on-escape=\"false\""));

        let tabs = Tabs {
            id_prefix: "t1".into(),
            aria_label: "Sections".into(),
            orientation: TabOrientation::Vertical,
            items: vec![
                TabItem {
                    id: "a".into(),
                    label: "A".into(),
                    content: "One".into(),
                    is_code: false,
                    is_raw_html: false,
                },
                TabItem {
                    id: "b".into(),
                    label: "B".into(),
                    content: "Two".into(),
                    is_code: false,
                    is_raw_html: false,
                },
            ],
            ..Default::default()
        }
        .render()
        .into_inner();
        assert!(tabs.contains("aria-orientation=\"vertical\""));
        assert!(tabs.contains("data-state=\"active\""));
        assert!(tabs.contains("data-state=\"inactive\""));

        let acc = Accordion {
            id_prefix: "acc".into(),
            mode: AccordionMode::Single,
            items: vec![AccordionItem {
                id: "q1".into(),
                trigger: "Question".into(),
                content: "Answer".into(),
                default_open: false,
                disabled: false,
            }],
            ..Default::default()
        }
        .render()
        .into_inner();
        assert!(acc.contains("aria-controls=\"acc-panel-q1\""));
        assert!(acc.contains("data-accordion-mode=\"single\""));

        let col = Collapsible {
            id: "c1".into(),
            trigger_label: "Toggle".into(),
            default_open: false,
            disabled: false,
            root_class: None,
            trigger_class: None,
            panel_class: None,
            children: "Details",
        }
        .render()
        .into_inner();
        assert!(col.contains("aria-controls=\"c1\""));
        assert!(col.contains("<ch-collapsible"));

        let pop = Popover {
            id: "p1".into(),
            trigger_label: "Open".into(),
            side: PopoverSide::Bottom,
            align: PopoverAlign::Start,
            root_class: None,
            trigger_class: None,
            panel_class: None,
            children: "Menu",
        }
        .render()
        .into_inner();
        assert!(pop.contains("data-side=\"bottom\""));
        assert!(pop.contains("data-align=\"start\""));
        assert!(pop.contains("popover=\"manual\""));

        let menu = DropdownMenu {
            id: "m1".into(),
            trigger_label: "Actions".into(),
            items: vec![
                MenuEntry::Label("View".into()),
                MenuEntry::Item {
                    id: "mi1".into(),
                    label: "Edit".into(),
                    href: None,
                    disabled: false,
                },
                MenuEntry::Checkbox {
                    id: "mc1".into(),
                    label: "Line numbers".into(),
                    checked: true,
                    disabled: false,
                },
                MenuEntry::Separator,
            ],
            root_class: None,
            trigger_class: None,
            menu_class: None,
            item_class: None,
            label_class: None,
            separator_class: None,
        }
        .render()
        .into_inner();
        assert!(menu.contains("role=\"menu\""));
        assert!(menu.contains("role=\"menuitem\""));
        assert!(menu.contains("role=\"menuitemcheckbox\""));
        assert!(menu.contains("data-menu-label"));
        assert!(menu.contains("popover=\"manual\""));
        assert!(menu.contains("role=\"separator\""));

        let tip = Tooltip {
            id: "tip1".into(),
            content: "Helpful hint".into(),
            side: PopoverSide::Top,
            delay_ms: 150,
            root_class: None,
            content_class: None,
            trigger: "?",
        }
        .render()
        .into_inner();
        assert!(tip.contains("role=\"tooltip\""));
        assert!(tip.contains("data-delay-ms=\"150\""));
        assert!(tip.contains("popover=\"manual\""));

        let sw = Switch {
            id: "sw1".into(),
            name: Some("alerts".into()),
            value: None,
            checked: true,
            disabled: false,
            label: "Alerts".into(),
            root_class: None,
            thumb_class: None,
        }
        .render()
        .into_inner();
        assert!(sw.contains("role=\"switch\""));
        assert!(sw.contains("aria-checked=\"true\""));
        assert!(sw.contains("data-state=\"checked\""));
        assert!(sw.contains("name=\"alerts\""));

        let sel = Select {
            id: "s1".into(),
            name: "theme".into(),
            placeholder: "Pick...".into(),
            value: Some("dark".into()),
            options: vec![SelectOption {
                value: "dark".into(),
                label: "Dark".into(),
                disabled: false,
            }],
            root_class: None,
            trigger_class: None,
            list_class: None,
            option_class: None,
        }
        .render()
        .into_inner();
        assert!(sel.contains("role=\"listbox\""));
        assert!(sel.contains("role=\"option\""));
        assert!(sel.contains("name=\"theme\""));
        assert!(sel.contains("value=\"dark\""));

        let rg = RadioGroup {
            name: "plan".into(),
            aria_label: "Plan".into(),
            value: Some("pro".into()),
            orientation: RadioOrientation::Horizontal,
            options: vec![RadioOption {
                value: "pro".into(),
                label: "Pro".into(),
                disabled: false,
            }],
            root_class: None,
            item_class: None,
        }
        .render()
        .into_inner();
        assert!(rg.contains("role=\"radiogroup\""));
        assert!(rg.contains("role=\"radio\""));
        assert!(rg.contains("data-radio-input"));

        let toast = ToastRegion {
            region_class: None,
            toast_class: None,
            close_class: None,
            items: vec![ToastItem {
                title: "Saved".into(),
                description: None,
                tone: "success".into(),
            }],
        }
        .render()
        .into_inner();
        assert!(toast.contains("role=\"region\""));
        assert!(toast.contains("popover=\"manual\""));
        assert!(toast.contains("aria-live=\"polite\""));
        assert!(toast.contains("data-tone=\"success\""));

        let copy = CopyButton::new("cargo test").render().into_inner();
        assert!(copy.contains("data-copy-text=\"cargo test\""));
        assert!(copy.contains("data-state=\"idle\""));

        let field = Field {
            id: "email".into(),
            label: "Email".into(),
            hint: Some("Work address".into()),
            error: Some("Required".into()),
            required: true,
            disabled: false,
            root_class: None,
            label_class: None,
            hint_class: None,
            error_class: None,
            control: "input",
        };
        assert_eq!(
            field.described_by().as_deref(),
            Some("email-hint email-error")
        );
        let field_html = field.render().into_inner();
        assert!(field_html.contains("data-invalid"));
        assert!(field_html.contains("role=\"alert\""));

        let composed = DialogRoot {
            id: "comp1".into(),
            modal: true,
            dialog_class: None,
            children: rsx! {
                (DialogHeader {
                    class: None,
                    children: rsx! {
                        (DialogTitle { dialog_id: "comp1".into(), text: "Title".into(), class: None })
                        (DialogClose { label: "Close".into(), class: None })
                    },
                })
                (DialogDescription { dialog_id: "comp1".into(), text: "Desc".into(), class: None })
                (DialogBody { class: None, children: "Body" })
                (DialogFooter { class: None, children: "Foot" })
            },
        }
        .render()
        .into_inner();
        assert!(composed.contains("aria-labelledby=\"comp1-title\""));
        assert!(composed.contains("aria-describedby=\"comp1-desc\""));
        assert!(composed.contains("data-modal=\"true\""));

        let cb = Checkbox {
            id: "cb1".into(),
            name: "agree".into(),
            value: "1".into(),
            label: "Select all".into(),
            description: Some("Includes archived.".into()),
            checked: false,
            indeterminate: true,
            disabled: false,
            required: false,
            invalid: false,
            root_class: None,
            control_class: None,
            indicator_class: None,
            label_class: None,
            description_class: None,
        }
        .render()
        .into_inner();
        assert!(cb.contains("data-indeterminate"));
        assert!(cb.contains("data-state=\"indeterminate\""));

        let sh = Sheet {
            id: "sh1".into(),
            title: "Filters".into(),
            description: None,
            close_label: "Close".into(),
            side: SheetSide::Right,
            dialog_class: None,
            header_class: None,
            title_class: None,
            description_class: None,
            close_class: None,
            body_class: None,
            children: "panel",
        }
        .render()
        .into_inner();
        assert!(sh.contains("data-sheet"));
        assert!(sh.contains("data-side=\"right\""));

        let cbx = Combobox {
            id: "cbx1".into(),
            name: "crate".into(),
            placeholder: "Search...".into(),
            empty_text: "No match".into(),
            value: Some("axum".into()),
            options: vec![SelectOption {
                value: "axum".into(),
                label: "Axum".into(),
                disabled: false,
            }],
            async_filter: false,
            root_class: None,
            input_class: None,
            list_class: None,
            option_class: None,
            empty_class: None,
        }
        .render()
        .into_inner();
        assert!(cbx.contains("role=\"combobox\""));
        assert!(cbx.contains("popover=\"manual\""));

        let cmd = Command {
            id: "cmd1".into(),
            placeholder: "Jump...".into(),
            empty_text: "None".into(),
            shortcut_key: Some("k".into()),
            items: vec![CommandItem {
                id: "ci1".into(),
                label: "Slider".into(),
                href: Some("#kit-slider".into()),
                group: Some("Primitives".into()),
                shortcut: Some("S".into()),
                disabled: false,
            }],
            dialog_class: None,
            input_class: None,
            list_class: None,
            group_class: None,
            item_class: None,
            shortcut_class: None,
            empty_class: None,
        }
        .render()
        .into_inner();
        assert!(cmd.contains("data-shortcut=\"k\""));
        assert!(cmd.contains("data-command-item"));

        let sl = Slider {
            id: "sl1".into(),
            name: "vol".into(),
            label: "Volume".into(),
            min: 0.0,
            max: 100.0,
            step: 5.0,
            value: 50.0,
            disabled: false,
            root_class: None,
            track_class: None,
            range_class: None,
            thumb_class: None,
        }
        .render()
        .into_inner();
        assert!(sl.contains("role=\"slider\""));
        assert!(sl.contains("--slider-pct: 50.00%"));

        let fm = Form {
            action: Some("/save".into()),
            method: FormMethod::Post,
            enctype: FormEnctype::Multipart,
            novalidate: false,
            client_validate: true,
            focus_first_error: false,
            class: None,
            children: "fields",
        }
        .render()
        .into_inner();
        assert!(fm.contains("<ch-form"));
        assert!(fm.contains("enctype=\"multipart/form-data\""));
        assert!(fm.contains("method=\"post\""));
    }

    #[test]
    fn foundational_ssr_primitives_render_aria_and_state() {
        let btn = Button {
            kind: ButtonKind::Submit,
            href: None,
            variant: Some("primary".into()),
            size: Some("md".into()),
            disabled: false,
            loading: true,
            aria_label: None,
            class: None,
            children: "Save",
        }
        .render()
        .into_inner();
        assert!(btn.contains("type=\"submit\""));
        assert!(btn.contains("aria-busy=\"true\""));
        assert!(btn.contains("data-loading"));
        assert!(btn.contains("disabled"));

        let link_btn = Button {
            kind: ButtonKind::Button,
            href: Some("/docs".into()),
            variant: None,
            size: None,
            disabled: true,
            loading: false,
            aria_label: None,
            class: None,
            children: "Docs",
        }
        .render()
        .into_inner();
        assert!(link_btn.contains("aria-disabled=\"true\""));
        assert!(!link_btn.contains("href=\"/docs\""));

        let inp = Input {
            id: "i1".into(),
            name: "email".into(),
            input_type: Some("email".into()),
            value: None,
            placeholder: Some("a@b.com".into()),
            autocomplete: None,
            aria_describedby: None,
            disabled: false,
            readonly: false,
            required: true,
            invalid: true,
            class: None,
        }
        .render()
        .into_inner();
        assert!(inp.contains("type=\"email\""));
        assert!(inp.contains("aria-invalid=\"true\""));

        let ta = Textarea {
            id: "t1".into(),
            name: "bio".into(),
            value: Some("Hello".into()),
            placeholder: None,
            rows: Some(4),
            aria_describedby: None,
            disabled: false,
            readonly: false,
            required: false,
            invalid: false,
            class: None,
        }
        .render()
        .into_inner();
        assert!(ta.contains("rows=\"4\""));
        assert!(ta.contains(">Hello</textarea>"));

        let bd = Badge {
            tone: Some("success".into()),
            class: None,
            children: "New",
        }
        .render()
        .into_inner();
        assert!(bd.contains("data-badge"));
        assert!(bd.contains("data-tone=\"success\""));

        let al = Alert {
            tone: AlertTone::Danger,
            title: "Error".into(),
            root_class: None,
            title_class: None,
            body_class: None,
            children: "Failed.",
        }
        .render()
        .into_inner();
        assert!(al.contains("role=\"alert\""));
        assert!(al.contains("data-tone=\"danger\""));

        let cd = Card {
            title: Some("Title".into()),
            description: Some("Desc".into()),
            root_class: None,
            header_class: None,
            title_class: None,
            description_class: None,
            body_class: None,
            children: "Body",
        }
        .render()
        .into_inner();
        assert!(cd.contains("data-card"));
        assert!(cd.contains("Title"));

        let av = Avatar {
            src: None,
            alt: "Silouan Wright".into(),
            fallback: "SW".into(),
            size: Some("md".into()),
            root_class: None,
            img_class: None,
            fallback_class: None,
        }
        .render()
        .into_inner();
        assert!(av.contains("role=\"img\""));
        assert!(av.contains("aria-label=\"Silouan Wright\""));

        let sep = Separator {
            orientation: SeparatorOrientation::Vertical,
            decorative: false,
            class: None,
        }
        .render()
        .into_inner();
        assert!(sep.contains("role=\"separator\""));
        assert!(sep.contains("aria-orientation=\"vertical\""));

        let pg = Progress {
            label: "Upload".into(),
            value: Some(68.0),
            max: 100.0,
            root_class: None,
            indicator_class: None,
        }
        .render()
        .into_inner();
        assert!(pg.contains("role=\"progressbar\""));
        assert!(pg.contains("aria-valuenow=\"68\""));
        assert!(pg.contains("--progress-pct: 68.00%"));

        let bc = Breadcrumb {
            aria_label: "Breadcrumb".into(),
            separator: "/".into(),
            items: vec![
                BreadcrumbItem {
                    label: "Home".into(),
                    href: Some("/".into()),
                },
                BreadcrumbItem {
                    label: "Docs".into(),
                    href: None,
                },
            ],
            nav_class: None,
            list_class: None,
            item_class: None,
            link_class: None,
            current_class: None,
            separator_class: None,
        }
        .render()
        .into_inner();
        assert!(bc.contains("aria-current=\"page\""));
        assert!(bc.contains("aria-hidden=\"true\""));

        let pag = Pagination {
            aria_label: "Pages".into(),
            current: 2,
            total: 4,
            href_prefix: "?page=".into(),
            prev_label: "Prev".into(),
            next_label: "Next".into(),
            nav_class: None,
            list_class: None,
            link_class: None,
            current_class: None,
        }
        .render()
        .into_inner();
        assert!(pag.contains("aria-current=\"page\""));
        assert!(pag.contains("rel=\"prev\""));
        assert!(pag.contains("rel=\"next\""));

        let kbd = Kbd {
            keys: vec!["⌘".into(), "K".into()],
            group_class: None,
            key_class: None,
        }
        .render()
        .into_inner();
        assert!(kbd.contains("<kbd"));
        assert!(kbd.contains("⌘"));

        let sk = Skeleton {
            shape: Some("circle".into()),
            class: None,
        }
        .render()
        .into_inner();
        assert!(sk.contains("aria-hidden=\"true\""));
        assert!(sk.contains("data-shape=\"circle\""));
    }

    #[test]
    fn crud_primitives_render_aria_and_validation() {
        let table = DataTable {
            id: "members-table".into(),
            caption: "Team members".into(),
            columns: vec![
                TableColumn {
                    key: "name".into(),
                    label: "Name".into(),
                    sortable: true,
                    sort_href: Some("/?sort=name&dir=desc".into()),
                    sort_dir: Some(SortDir::Asc),
                    header_class: None,
                    sort_link_class: None,
                },
                TableColumn {
                    key: "role".into(),
                    label: "Role".into(),
                    sortable: false,
                    sort_href: None,
                    sort_dir: None,
                    header_class: None,
                    sort_link_class: None,
                },
            ],
            rows: vec![TableRow {
                id: "1".into(),
                cells: vec![rsx! { "Ada" }.render(), rsx! { "Admin" }.render()],
                selected: false,
                row_class: None,
            }],
            selectable: true,
            sticky_header: true,
            empty_text: "No members.".into(),
            selection_input_name: "ids".into(),
            root_class: None,
            bulk_bar_class: None,
            wrap_class: None,
            table_class: None,
            thead_class: None,
            th_class: None,
            tr_class: None,
            td_class: None,
            empty_class: None,
            checkbox_class: None,
            bulk_actions: rsx! { <button type="submit">"Delete"</button> },
        }
        .render()
        .into_inner();
        assert!(table.contains("<ch-data-table"));
        assert!(table.contains("aria-sort=\"ascending\""));
        assert!(table.contains("data-table-select-all"));
        assert!(table.contains("data-bulk-bar"));

        let mut errs = FormErrors::new();
        errs.add_field("email", "Enter a valid email.");
        let summary = FormSummary {
            title: "Fix 1 error".into(),
            errors: &errs,
            id_prefix: Some("member-".into()),
            root_class: None,
            title_class: None,
            list_class: None,
            link_class: None,
        }
        .render()
        .into_inner();
        assert!(summary.contains("role=\"alert\""));
        assert!(summary.contains("href=\"#member-email\""));

        let dz = FileDropzone {
            id: "avatar".into(),
            name: "avatar".into(),
            label: "Drop file".into(),
            hint: Some("PNG up to 2 MB".into()),
            accept: Some("image/*".into()),
            multiple: false,
            max_bytes: Some(2 * 1024 * 1024),
            root_class: None,
            zone_class: None,
            input_class: None,
            list_class: None,
            error_class: None,
            clear_class: None,
        }
        .render()
        .into_inner();
        assert!(dz.contains("<ch-file-dropzone"));
        assert!(dz.contains("data-max-bytes=\"2097152\""));
    }

    #[cfg(feature = "garde")]
    #[test]
    fn form_errors_from_garde_report() {
        #[derive(garde::Validate)]
        struct Input {
            #[garde(length(min = 3))]
            name: String,
            #[garde(email)]
            email: String,
        }
        let bad = Input {
            name: "a".into(),
            email: "nope".into(),
        };
        let report = garde::Validate::validate(&bad).expect_err("should fail");
        let errs = FormErrors::from(&report);
        assert!(errs.first("name").is_some());
        assert!(errs.first("email").is_some());
    }

    #[cfg(feature = "validator")]
    #[test]
    fn form_errors_from_validator_errors() {
        #[derive(validator::Validate)]
        struct Input {
            #[validate(length(min = 3, message = "Too short"))]
            name: String,
            #[validate(email(message = "Bad email"))]
            email: String,
        }
        let bad = Input {
            name: "a".into(),
            email: "nope".into(),
        };
        let report = validator::Validate::validate(&bad).expect_err("should fail");
        let errs = FormErrors::from(&report);
        assert_eq!(errs.first("name"), Some("Too short"));
        assert_eq!(errs.first("email"), Some("Bad email"));
    }
}
