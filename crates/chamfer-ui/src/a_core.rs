use hypertext::{define_elements, prelude::*};

mod hypertext_elements {
    pub use hypertext::validation::hypertext_elements::*;
    super::define_elements! {
        ch_dialog
    }
}

pub struct DialogRoot<R: Renderable> {
    pub id: String,
    pub modal: bool,
    pub dialog_class: Option<String>,
    pub children: R,
}

impl<R: Renderable> Renderable for DialogRoot<R> {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        let title_id = format!("{}-title", self.id);
        let desc_id = format!("{}-desc", self.id);
        rsx! {
            <ch-dialog
                data-dialog-id=(self.id.as_str())
                data-modal=(if self.modal { "true" } else { "false" })
                data-state="closed"
            >
                <dialog
                    class=(self.dialog_class.as_deref())
                    aria-labelledby=(title_id)
                    aria-describedby=(desc_id)
                    data-state="closed"
                >
                    (&self.children)
                </dialog>
            </ch-dialog>
        }
        .render_to(buffer);
    }
}

pub struct DialogHeader<R: Renderable> {
    pub class: Option<String>,
    pub children: R,
}

impl<R: Renderable> Renderable for DialogHeader<R> {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        rsx! {
            <div class=(self.class.as_deref())>(&self.children)</div>
        }
        .render_to(buffer);
    }
}

pub struct DialogTitle {
    pub dialog_id: String,
    pub text: String,
    pub class: Option<String>,
}

impl Renderable for DialogTitle {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        let id = format!("{}-title", self.dialog_id);
        rsx! {
            <h3 id=(id) class=(self.class.as_deref())>(self.text.as_str())</h3>
        }
        .render_to(buffer);
    }
}

pub struct DialogDescription {
    pub dialog_id: String,
    pub text: String,
    pub class: Option<String>,
}

impl Renderable for DialogDescription {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        let id = format!("{}-desc", self.dialog_id);
        rsx! {
            <p id=(id) class=(self.class.as_deref())>(self.text.as_str())</p>
        }
        .render_to(buffer);
    }
}

pub struct DialogBody<R: Renderable> {
    pub class: Option<String>,
    pub children: R,
}

impl<R: Renderable> Renderable for DialogBody<R> {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        rsx! {
            <div class=(self.class.as_deref())>(&self.children)</div>
        }
        .render_to(buffer);
    }
}

pub struct DialogFooter<R: Renderable> {
    pub class: Option<String>,
    pub children: R,
}

impl<R: Renderable> Renderable for DialogFooter<R> {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        rsx! {
            <div class=(self.class.as_deref())>(&self.children)</div>
        }
        .render_to(buffer);
    }
}

pub struct DialogClose {
    pub label: String,
    pub class: Option<String>,
}

impl Renderable for DialogClose {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        rsx! {
            <button
                type="button"
                class=(self.class.as_deref())
                aria-label=(self.label.as_str())
                data-dialog-close
            >
                "×"
            </button>
        }
        .render_to(buffer);
    }
}
