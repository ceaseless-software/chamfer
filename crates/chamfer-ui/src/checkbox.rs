use hypertext::{define_elements, prelude::*};

mod hypertext_elements {
    pub use hypertext::validation::hypertext_elements::*;
    super::define_elements! {
        ch_checkbox
    }
}

pub struct Checkbox {
    pub id: String,
    pub name: String,
    pub value: String,
    pub label: String,
    pub description: Option<String>,
    pub checked: bool,
    pub indeterminate: bool,
    pub disabled: bool,
    pub required: bool,
    pub invalid: bool,
    pub root_class: Option<String>,
    pub control_class: Option<String>,
    pub indicator_class: Option<String>,
    pub label_class: Option<String>,
    pub description_class: Option<String>,
}

impl Renderable for Checkbox {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        let state = if self.indeterminate {
            "indeterminate"
        } else if self.checked {
            "checked"
        } else {
            "unchecked"
        };
        let desc_id = self
            .description
            .as_ref()
            .map(|_| format!("{}-desc", self.id));
        rsx! {
            <ch-checkbox
                data-state=(state)
                data-indeterminate=[self.indeterminate.then_some("")]
                data-disabled=[self.disabled.then_some("")]
                data-invalid=[self.invalid.then_some("")]
                class=(self.root_class.as_deref())
            >
                <label for=(self.id.as_str()) class=(self.label_class.as_deref())>
                    <input
                        type="checkbox"
                        id=(self.id.as_str())
                        name=(self.name.as_str())
                        value=(self.value.as_str())
                        checked[self.checked]
                        disabled[self.disabled]
                        required[self.required]
                        aria-invalid=[self.invalid.then_some("true")]
                        aria-describedby=(desc_id.as_deref())
                        class=(self.control_class.as_deref())
                    />
                    <span
                        data-checkbox-indicator
                        data-state=(state)
                        aria-hidden="true"
                        class=(self.indicator_class.as_deref())
                    ></span>
                    <span>(self.label.as_str())</span>
                </label>
                @if let (Some(desc), Some(did)) = (self.description.as_deref(), desc_id.as_deref()) {
                    <p id=(did) class=(self.description_class.as_deref())>(desc)</p>
                }
            </ch-checkbox>
        }
        .render_to(buffer);
    }
}
