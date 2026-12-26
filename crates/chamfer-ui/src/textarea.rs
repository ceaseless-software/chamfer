use hypertext::prelude::*;

pub struct Textarea {
    pub id: String,
    pub name: String,
    pub value: Option<String>,
    pub placeholder: Option<String>,
    pub rows: Option<u16>,
    pub aria_describedby: Option<String>,
    pub disabled: bool,
    pub readonly: bool,
    pub required: bool,
    pub invalid: bool,
    pub class: Option<String>,
}

impl Renderable for Textarea {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        let rows_str = self.rows.map(|r| r.to_string());
        let val = self.value.as_deref().unwrap_or("");
        rsx! {
            <textarea
                id=(self.id.as_str())
                name=(self.name.as_str())
                placeholder=(self.placeholder.as_deref())
                rows=(rows_str.as_deref())
                aria-describedby=(self.aria_describedby.as_deref())
                aria-invalid=[self.invalid.then_some("true")]
                disabled[self.disabled]
                readonly[self.readonly]
                required[self.required]
                data-invalid=[self.invalid.then_some("")]
                data-disabled=[self.disabled.then_some("")]
                data-readonly=[self.readonly.then_some("")]
                class=(self.class.as_deref())
            >(val)</textarea>
        }
        .render_to(buffer);
    }
}
