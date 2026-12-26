use hypertext::{define_elements, prelude::*};

mod hypertext_elements {
    pub use hypertext::validation::hypertext_elements::*;
    super::define_elements! {
        ch_accordion
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum AccordionMode {
    #[default]
    Single,
    Multiple,
}

impl AccordionMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Single => "single",
            Self::Multiple => "multiple",
        }
    }
}

pub struct AccordionItem {
    pub id: String,
    pub trigger: String,
    pub content: String,
    pub default_open: bool,
    pub disabled: bool,
}

pub struct Accordion {
    pub id_prefix: String,
    pub mode: AccordionMode,
    pub items: Vec<AccordionItem>,
    pub root_class: Option<String>,
    pub item_class: Option<String>,
    pub trigger_class: Option<String>,
    pub content_class: Option<String>,
}

impl Default for Accordion {
    fn default() -> Self {
        Self {
            id_prefix: String::new(),
            mode: AccordionMode::Single,
            items: Vec::new(),
            root_class: None,
            item_class: None,
            trigger_class: None,
            content_class: None,
        }
    }
}

impl Renderable for Accordion {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        let mode = self.mode.as_str();
        rsx! {
            <ch-accordion
                data-accordion-mode=(mode)
                data-orientation="vertical"
                class=(self.root_class.as_deref())
            >
                @for item in &self.items {
                    @let trig_id = format!("{}-trigger-{}", self.id_prefix, item.id);
                    @let panel_id = format!("{}-panel-{}", self.id_prefix, item.id);
                    @let state = if item.default_open { "open" } else { "closed" };
                    <div
                        data-accordion-item
                        data-state=(state)
                        data-disabled=[item.disabled.then_some("")]
                        class=(self.item_class.as_deref())
                    >
                        <button
                            type="button"
                            id=(trig_id)
                            data-accordion-trigger
                            aria-expanded=(if item.default_open { "true" } else { "false" })
                            aria-controls=(panel_id)
                            data-state=(state)
                            disabled[item.disabled]
                            data-disabled=[item.disabled.then_some("")]
                            class=(self.trigger_class.as_deref())
                        >
                            (item.trigger.as_str())
                        </button>
                        @if item.default_open {
                            <div
                                role="region"
                                id=(panel_id)
                                aria-labelledby=(trig_id)
                                data-accordion-content
                                data-state="open"
                                class=(self.content_class.as_deref())
                            >
                                (item.content.as_str())
                            </div>
                        } @else {
                            <div
                                role="region"
                                id=(panel_id)
                                aria-labelledby=(trig_id)
                                data-accordion-content
                                data-state="closed"
                                hidden
                                class=(self.content_class.as_deref())
                            >
                                (item.content.as_str())
                            </div>
                        }
                    </div>
                }
            </ch-accordion>
        }
        .render_to(buffer);
    }
}
