use hypertext::{define_elements, prelude::*};

mod hypertext_elements {
    pub use hypertext::validation::hypertext_elements::*;
    super::define_elements! {
        ch_dialog
    }
}

pub struct Dialog<R: Renderable> {
    pub id: String,
    pub title: String,
    pub close_label: String,
    pub dialog_class: Option<String>,
    pub header_class: Option<String>,
    pub title_class: Option<String>,
    pub close_class: Option<String>,
    pub body_class: Option<String>,
    pub children: R,
}

impl<R: Renderable> Renderable for Dialog<R> {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        let title_id = format!("{}-title", self.id);
        rsx! {
            <ch-dialog data-dialog-id=(self.id.as_str()) data-state="closed">
                <dialog
                    class=(self.dialog_class.as_deref())
                    aria-labelledby=(title_id.as_str())
                    data-state="closed"
                >
                    <div class=(self.header_class.as_deref())>
                        <h3 id=(title_id) class=(self.title_class.as_deref())>(self.title.as_str())</h3>
                        <button
                            type="button"
                            class=(self.close_class.as_deref())
                            aria-label=(self.close_label.as_str())
                            data-dialog-close
                        >
                            "×"
                        </button>
                    </div>
                    <div class=(self.body_class.as_deref())>
                        (&self.children)
                    </div>
                </dialog>
            </ch-dialog>
        }
        .render_to(buffer);
    }
}
