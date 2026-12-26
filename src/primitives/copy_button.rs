use hypertext::{define_elements, prelude::*};

mod hypertext_elements {
    pub use hypertext::validation::hypertext_elements::*;
    super::define_elements! {
        ck_copy
    }
}

pub struct CopyButton {
    pub text: String,
    pub button_class: Option<String>,
}

impl Renderable for CopyButton {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        rsx! {
            <ck-copy data-copy-text=(self.text.as_str())>
                <button type="button" class=(self.button_class.as_deref()) aria-label="Copy command">
                    "Copy"
                </button>
            </ck-copy>
        }
        .render_to(buffer);
    }
}
