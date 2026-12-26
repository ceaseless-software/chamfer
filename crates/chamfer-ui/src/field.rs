use hypertext::prelude::*;

pub struct Field<R: Renderable> {
    pub id: String,
    pub label: String,
    pub hint: Option<String>,
    pub error: Option<String>,
    pub required: bool,
    pub disabled: bool,
    pub root_class: Option<String>,
    pub label_class: Option<String>,
    pub hint_class: Option<String>,
    pub error_class: Option<String>,
    pub control: R,
}

impl<R: Renderable> Field<R> {
    pub fn described_by(&self) -> Option<String> {
        let mut ids = Vec::new();
        if self.hint.is_some() {
            ids.push(format!("{}-hint", self.id));
        }
        if self.error.is_some() {
            ids.push(format!("{}-error", self.id));
        }
        if ids.is_empty() {
            None
        } else {
            Some(ids.join(" "))
        }
    }
}

impl<R: Renderable> Renderable for Field<R> {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        let invalid = self.error.is_some();
        let hint_id = self.hint.as_ref().map(|_| format!("{}-hint", self.id));
        let error_id = self.error.as_ref().map(|_| format!("{}-error", self.id));
        rsx! {
            <div
                data-field
                data-invalid=[invalid.then_some("")]
                data-disabled=[self.disabled.then_some("")]
                data-required=[self.required.then_some("")]
                class=(self.root_class.as_deref())
            >
                <label
                    for=(self.id.as_str())
                    class=(self.label_class.as_deref())
                >
                    (self.label.as_str())
                </label>
                (&self.control)
                @if let (Some(hint), Some(hid)) = (self.hint.as_deref(), hint_id.as_deref()) {
                    <p id=(hid) class=(self.hint_class.as_deref())>(hint)</p>
                }
                @if let (Some(err), Some(eid)) = (self.error.as_deref(), error_id.as_deref()) {
                    <p id=(eid) role="alert" data-field-error class=(self.error_class.as_deref())>(err)</p>
                } @else {
                    <p
                        id=(format!("{}-error", self.id))
                        data-field-error
                        aria-live="polite"
                        hidden
                        class=(self.error_class.as_deref())
                    ></p>
                }
            </div>
        }
        .render_to(buffer);
    }
}
