use hypertext::{define_elements, prelude::*};

mod hypertext_elements {
    pub use hypertext::validation::hypertext_elements::*;
    super::define_elements! {
        ck_disclosure
    }
}

pub struct Disclosure<R: Renderable> {
    pub id: String,
    pub trigger_label: String,
    pub wrapper_class: Option<String>,
    pub trigger_class: Option<String>,
    pub panel_class: Option<String>,
    pub children: R,
}

impl<R: Renderable> Renderable for Disclosure<R> {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        let panel_id = format!("{}-panel", self.id);
        rsx! {
            <ck-disclosure class=(self.wrapper_class.as_deref())>
                <button
                    type="button"
                    aria-expanded="false"
                    aria-controls=(panel_id.as_str())
                    class=(self.trigger_class.as_deref())
                    data-disclosure-trigger
                >
                    (self.trigger_label.as_str())
                </button>
                <div
                    id=(panel_id)
                    hidden
                    class=(self.panel_class.as_deref())
                    data-disclosure-panel
                >
                    (&self.children)
                </div>
            </ck-disclosure>
        }
        .render_to(buffer);
    }
}
