pub mod a_core;
pub mod accordion;
pub mod alert_dialog;
pub mod collapsible;
pub mod copy_button;
pub mod dialog;
pub mod dropdown_menu;
pub mod field;
pub mod popover;
pub mod radio_group;
pub mod select;
pub mod switch;
pub mod tabs;
pub mod toast;
pub mod tooltip;

pub use a_core::{
    DialogBody, DialogClose, DialogDescription, DialogFooter, DialogHeader, DialogRoot, DialogTitle,
};
pub use accordion::{Accordion, AccordionItem, AccordionMode};
pub use alert_dialog::AlertDialog;
pub use collapsible::Collapsible;
pub use copy_button::CopyButton;
pub use dialog::Dialog;
pub use dropdown_menu::{DropdownMenu, MenuEntry};
pub use field::Field;
pub use popover::{Popover, PopoverAlign, PopoverSide};
pub use radio_group::{RadioGroup, RadioOption, RadioOrientation};
pub use select::{Select, SelectOption};
pub use switch::Switch;
pub use tabs::{TabItem, TabOrientation, Tabs};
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
            "ch-collapsible",
            "ch-copy",
            "ch-dialog",
            "ch-menu",
            "ch-popover",
            "ch-radio-group",
            "ch-select",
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
    }
}
