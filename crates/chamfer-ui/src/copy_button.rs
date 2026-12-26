use hypertext::{define_elements, prelude::*};

mod hypertext_elements {
    pub use hypertext::validation::hypertext_elements::*;
    super::define_elements! {
        ch_copy
    }
}

pub struct CopyButton {
    pub text: String,
    pub label: String,
    pub copied_label: String,
    pub button_class: Option<String>,
}

impl CopyButton {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            label: "Copy".into(),
            copied_label: "Copied".into(),
            button_class: None,
        }
    }
}

impl Renderable for CopyButton {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        rsx! {
            <ch-copy
                data-copy-text=(self.text.as_str())
                data-copy-label=(self.label.as_str())
                data-copied-label=(self.copied_label.as_str())
                data-state="idle"
            >
                <button
                    type="button"
                    aria-live="polite"
                    data-state="idle"
                    class=(self.button_class.as_deref())
                >
                    (self.label.as_str())
                </button>
            </ch-copy>
        }
        .render_to(buffer);
    }
}
