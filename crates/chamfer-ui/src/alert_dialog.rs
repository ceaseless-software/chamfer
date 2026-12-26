use hypertext::{define_elements, prelude::*};

mod hypertext_elements {
    pub use hypertext::validation::hypertext_elements::*;
    super::define_elements! {
        ch_alert_dialog
    }
}

pub struct AlertDialog<R: Renderable> {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    pub close_on_escape: bool,
    pub dialog_class: Option<String>,
    pub title_class: Option<String>,
    pub description_class: Option<String>,
    pub body_class: Option<String>,
    pub children: R,
}

impl<R: Renderable> Renderable for AlertDialog<R> {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        let title_id = format!("{}-title", self.id);
        let desc_id = self
            .description
            .as_ref()
            .map(|_| format!("{}-desc", self.id));
        rsx! {
            <ch-alert-dialog
                data-alert-dialog-id=(self.id.as_str())
                data-close-on-escape=(if self.close_on_escape { "true" } else { "false" })
                data-state="closed"
            >
                <dialog
                    role="alertdialog"
                    class=(self.dialog_class.as_deref())
                    aria-labelledby=(title_id.as_str())
                    aria-describedby=(desc_id.as_deref())
                    data-state="closed"
                >
                    <h3 id=(title_id) class=(self.title_class.as_deref())>(self.title.as_str())</h3>
                    @if let (Some(desc), Some(did)) = (self.description.as_deref(), desc_id.as_deref()) {
                        <p id=(did) class=(self.description_class.as_deref())>(desc)</p>
                    }
                    <div class=(self.body_class.as_deref())>
                        (&self.children)
                    </div>
                </dialog>
            </ch-alert-dialog>
        }
        .render_to(buffer);
    }
}
