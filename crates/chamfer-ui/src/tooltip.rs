use crate::popover::PopoverSide;
use hypertext::{define_elements, prelude::*};

mod hypertext_elements {
    pub use hypertext::validation::hypertext_elements::*;
    super::define_elements! {
        ch_tooltip
    }
}

pub struct Tooltip<R: Renderable> {
    pub id: String,
    pub content: String,
    pub side: PopoverSide,
    pub delay_ms: u32,
    pub root_class: Option<String>,
    pub content_class: Option<String>,
    pub trigger: R,
}

impl<R: Renderable> Renderable for Tooltip<R> {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        let side = self.side.as_str();
        let delay = self.delay_ms.to_string();
        rsx! {
            <ch-tooltip
                data-state="closed"
                data-side=(side)
                data-delay-ms=(delay)
                data-tooltip-id=(self.id.as_str())
                class=(self.root_class.as_deref())
            >
                (&self.trigger)
                <span
                    role="tooltip"
                    id=(self.id.as_str())
                    popover="manual"
                    data-tooltip-content
                    data-state="closed"
                    data-side=(side)
                    hidden
                    class=(self.content_class.as_deref())
                >
                    (self.content.as_str())
                </span>
            </ch-tooltip>
        }
        .render_to(buffer);
    }
}
