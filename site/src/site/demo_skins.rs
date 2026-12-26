use crate::{
    primitives::{
        collapsible::Collapsible,
        dialog::Dialog,
        tabs::{TabItem, Tabs},
        theme_sandbox::ThemeSandbox,
    },
    styles::demo_skins as d,
};
use hypertext::prelude::*;

pub struct SkinPlayground;

impl Renderable for SkinPlayground {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        let tabs = Tabs {
            id_prefix: "demo-board".into(),
            aria_label: "Board views".into(),
            items: vec![
                TabItem {
                    id: "discussions".into(),
                    label: "Discussions".into(),
                    content: "Threads stay URL-driven and server-rendered. Press Left/Right arrows or Home/End to move across tabs with zero framework runtime.".into(),
                    is_code: false,
                    is_raw_html: false,
                },
                TabItem {
                    id: "guides".into(),
                    label: "Guides".into(),
                    content: "Structured documentation lives beside discussions using the exact same headless <ch-tabs>, <ch-collapsible>, and <ch-dialog> primitives.".into(),
                    is_code: false,
                    is_raw_html: false,
                },
                TabItem {
                    id: "settings".into(),
                    label: "Settings".into(),
                    content: "Switch the stage above to Unstyled (Headless) to strip every single token and confirm all ARIA state and keyboard behavior remains intact.".into(),
                    is_code: false,
                    is_raw_html: false,
                },
            ],
            root_class: Some(d::TABS_ROOT.into()),
            list_class: Some(d::TAB_LIST.into()),
            tab_class: Some(d::TAB.into()),
            panel_class: Some(d::PANEL.into()),
            code_class: None,
            ..Default::default()
        };

        let disclosure = Collapsible {
            id: "demo-filter".into(),
            trigger_label: "Filter view".into(),
            default_open: false,
            disabled: false,
            root_class: Some(d::DISCLOSURE.into()),
            trigger_class: Some(d::BTN_SECONDARY.into()),
            panel_class: Some(d::POPOVER.into()),
            children: rsx! {
                <div class=(d::POPOVER_LIST)>
                    <span class=(d::POPOVER_ITEM)>"Newest activity"</span>
                    <span class=(d::POPOVER_ITEM)>"Unanswered only"</span>
                    <span class=(d::POPOVER_ITEM)>"Guides & handbooks"</span>
                </div>
            },
        };

        let dialog = Dialog {
            id: "demo-modal".into(),
            title: "Headless dialog primitive".into(),
            close_label: "Close dialog".into(),
            dialog_class: Some(d::DIALOG.into()),
            header_class: Some(d::DIALOG_HEADER.into()),
            title_class: Some(d::DIALOG_TITLE.into()),
            close_class: Some(d::DIALOG_CLOSE.into()),
            body_class: Some(d::DIALOG_BODY.into()),
            children: rsx! {
                <p class=(d::DIALOG_TEXT)>
                    "Built on native <dialog> wrapped in Light-DOM <ch-dialog>. Press Escape, click the backdrop, or use the close button to dismiss and restore focus."
                </p>
            },
        };

        let inner = rsx! {
            <div class=(d::CONTROLS)>
                <button
                    type="button"
                    class=(d::SKIN_BTN)
                    data-set-skin="unstyled"
                    data-skin-name="Unstyled · Raw browser HTML"
                    data-orientation="horizontal"
                    aria-pressed="false"
                >
                    <span class=(d::SWATCH_UNSTYLED) aria-hidden="true"></span>
                    <span>"Unstyled (Headless)"</span>
                </button>
                <button
                    type="button"
                    class=(d::SKIN_BTN)
                    data-set-skin="nordic-mist-dark"
                    data-skin-name="Soft Rim · Sans · Top tabs"
                    data-orientation="horizontal"
                    aria-pressed="true"
                >
                    <span class=(d::SWATCH_MIST_DARK) aria-hidden="true"></span>
                    <span>"Soft Rim · Nordic Mist"</span>
                </button>
                <button
                    type="button"
                    class=(d::SKIN_BTN)
                    data-set-skin="editorial-serif"
                    data-skin-name="Editorial · Serif · Left rail"
                    data-orientation="vertical"
                    aria-pressed="false"
                >
                    <span class=(d::SWATCH_SERIF) aria-hidden="true"></span>
                    <span>"Editorial Serif"</span>
                </button>
                <button
                    type="button"
                    class=(d::SKIN_BTN)
                    data-set-skin="terminal-mono"
                    data-skin-name="CLI HUD · Mono · Bottom tabs"
                    data-orientation="horizontal"
                    aria-pressed="false"
                >
                    <span class=(d::SWATCH_MONO) aria-hidden="true"></span>
                    <span>"Terminal Mono"</span>
                </button>
                <button
                    type="button"
                    class=(d::SKIN_BTN)
                    data-set-skin="brutalist-zine"
                    data-skin-name="Brutalist · Bold · Right rail"
                    data-orientation="vertical"
                    aria-pressed="false"
                >
                    <span class=(d::SWATCH_BRUTALIST) aria-hidden="true"></span>
                    <span>"Brutalist Zine"</span>
                </button>
            </div>

            <div class=(d::STAGE_FRAME) data-sandbox-stage data-theme="nordic-mist-dark" data-theme-styled="">
                <div class=(d::STAGE_TOP)>
                    <div class=(d::STAGE_IDENTITY)>
                        <span class=(d::STAGE_DOT) aria-hidden="true"></span>
                        <strong class=(d::STAGE_TITLE)>"Product Support"</strong>
                        " "
                        <span class=(d::STAGE_META) data-skin-label>"Soft Rim · Sans · Top tabs"</span>
                    </div>
                    <div class=(d::STAGE_ACTIONS)>
                        (&disclosure)
                        <button type="button" class=(d::BTN_PRIMARY) data-open-dialog="demo-modal">
                            "Open dialog"
                        </button>
                    </div>
                </div>

                <div class=(d::BOARD)>
                    (&tabs)

                    <div class=(d::ROW)>
                        <div class=(d::ROW_MAIN)>
                            <span class=(d::ROW_TITLE)>"Weekly release checklist & migration notes"</span>
                            " "
                            <span class=(d::ROW_META)>"alex · 14 replies · updated 12m ago"</span>
                        </div>
                        <span class=(d::BADGE)>"Solved"</span>
                    </div>
                </div>

                (&dialog)
            </div>
        };

        ThemeSandbox { children: inner }.render_to(buffer);
    }
}
