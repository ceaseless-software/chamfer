use hypertext::prelude::*;

pub struct Input {
    pub id: String,
    pub name: String,
    pub input_type: Option<String>,
    pub value: Option<String>,
    pub placeholder: Option<String>,
    pub autocomplete: Option<String>,
    pub aria_describedby: Option<String>,
    pub disabled: bool,
    pub readonly: bool,
    pub required: bool,
    pub invalid: bool,
    pub class: Option<String>,
}

impl Renderable for Input {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        let ty = self.input_type.as_deref().unwrap_or("text");
        rsx! {
            <input
                id=(self.id.as_str())
                name=(self.name.as_str())
                type=(ty)
                value=(self.value.as_deref())
                placeholder=(self.placeholder.as_deref())
                autocomplete=(self.autocomplete.as_deref())
                aria-describedby=(self.aria_describedby.as_deref())
                aria-invalid=[self.invalid.then_some("true")]
                disabled[self.disabled]
                readonly[self.readonly]
                required[self.required]
                data-invalid=[self.invalid.then_some("")]
                data-disabled=[self.disabled.then_some("")]
                data-readonly=[self.readonly.then_some("")]
                class=(self.class.as_deref())
            />
        }
        .render_to(buffer);
    }
}
