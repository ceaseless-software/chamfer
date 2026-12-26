use hypertext::{define_elements, prelude::*};

mod hypertext_elements {
    pub use hypertext::validation::hypertext_elements::*;
    super::define_elements! {
        ch_switch
    }
}

pub struct Switch {
    pub id: String,
    pub name: Option<String>,
    pub value: Option<String>,
    pub checked: bool,
    pub disabled: bool,
    pub label: String,
    pub root_class: Option<String>,
    pub thumb_class: Option<String>,
}

impl Renderable for Switch {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        let state = if self.checked { "checked" } else { "unchecked" };
        let val = self.value.as_deref().unwrap_or("on");
        rsx! {
            <ch-switch
                data-state=(state)
                data-disabled=[self.disabled.then_some("")]
            >
                <button
                    type="button"
                    role="switch"
                    id=(self.id.as_str())
                    aria-checked=(if self.checked { "true" } else { "false" })
                    aria-label=(self.label.as_str())
                    data-state=(state)
                    disabled[self.disabled]
                    data-disabled=[self.disabled.then_some("")]
                    class=(self.root_class.as_deref())
                >
                    <span data-state=(state) class=(self.thumb_class.as_deref()) aria-hidden="true"></span>
                </button>
                @if let Some(name) = self.name.as_deref() {
                    <input
                        type="checkbox"
                        name=(name)
                        value=(val)
                        checked[self.checked]
                        disabled[self.disabled]
                        hidden
                        aria-hidden="true"
                        tabindex="-1"
                    />
                }
            </ch-switch>
        }
        .render_to(buffer);
    }
}
