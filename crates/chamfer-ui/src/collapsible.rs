use hypertext::{define_elements, prelude::*};

mod hypertext_elements {
    pub use hypertext::validation::hypertext_elements::*;
    super::define_elements! {
        ch_collapsible
    }
}

pub struct Collapsible<R: Renderable> {
    pub id: String,
    pub trigger_label: String,
    pub default_open: bool,
    pub disabled: bool,
    pub root_class: Option<String>,
    pub trigger_class: Option<String>,
    pub panel_class: Option<String>,
    pub children: R,
}

impl<R: Renderable> Renderable for Collapsible<R> {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        let state = if self.default_open { "open" } else { "closed" };
        rsx! {
            <ch-collapsible
                data-state=(state)
                data-disabled=[self.disabled.then_some("")]
                class=(self.root_class.as_deref())
            >
                <button
                    type="button"
                    aria-expanded=(if self.default_open { "true" } else { "false" })
                    aria-controls=(self.id.as_str())
                    data-collapsible-trigger
                    data-state=(state)
                    disabled[self.disabled]
                    data-disabled=[self.disabled.then_some("")]
                    class=(self.trigger_class.as_deref())
                >
                    (self.trigger_label.as_str())
                </button>
                @if self.default_open {
                    <div
                        id=(self.id.as_str())
                        data-collapsible-content
                        data-state="open"
                        class=(self.panel_class.as_deref())
                    >
                        (&self.children)
                    </div>
                } @else {
                    <div
                        id=(self.id.as_str())
                        data-collapsible-content
                        data-state="closed"
                        hidden
                        class=(self.panel_class.as_deref())
                    >
                        (&self.children)
                    </div>
                }
            </ch-collapsible>
        }
        .render_to(buffer);
    }
}
