use crate::select::SelectOption;
use hypertext::{define_elements, prelude::*};

mod hypertext_elements {
    pub use hypertext::validation::hypertext_elements::*;
    super::define_elements! {
        ch_combobox
    }
}

pub struct Combobox {
    pub id: String,
    pub name: String,
    pub placeholder: String,
    pub empty_text: String,
    pub value: Option<String>,
    pub options: Vec<SelectOption>,
    pub async_filter: bool,
    pub root_class: Option<String>,
    pub input_class: Option<String>,
    pub list_class: Option<String>,
    pub option_class: Option<String>,
    pub empty_class: Option<String>,
}

impl Renderable for Combobox {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        let list_id = format!("{}-listbox", self.id);
        let selected_value = self.value.as_deref().unwrap_or("");
        let display_label = self
            .options
            .iter()
            .find(|opt| opt.value == selected_value)
            .map(|opt| opt.label.as_str())
            .unwrap_or("");
        rsx! {
            <ch-combobox
                data-state="closed"
                data-async=[self.async_filter.then_some("")]
                class=(self.root_class.as_deref())
            >
                <input
                    type="text"
                    id=(self.id.as_str())
                    role="combobox"
                    autocomplete="off"
                    aria-autocomplete="list"
                    aria-expanded="false"
                    aria-controls=(list_id.as_str())
                    placeholder=(self.placeholder.as_str())
                    value=(display_label)
                    data-combobox-input
                    data-state="closed"
                    class=(self.input_class.as_deref())
                />
                <ul
                    role="listbox"
                    id=(list_id)
                    popover="manual"
                    data-combobox-list
                    data-state="closed"
                    hidden
                    class=(self.list_class.as_deref())
                >
                    @for (idx, opt) in self.options.iter().enumerate() {
                        @let is_selected = opt.value == selected_value;
                        @let opt_id = format!("{}-opt-{idx}", self.id);
                        <li
                            id=(opt_id)
                            role="option"
                            data-value=(opt.value.as_str())
                            data-label=(opt.label.as_str())
                            aria-selected=(if is_selected { "true" } else { "false" })
                            data-state=(if is_selected { "checked" } else { "unchecked" })
                            aria-disabled=[opt.disabled.then_some("true")]
                            data-disabled=[opt.disabled.then_some("")]
                            class=(self.option_class.as_deref())
                        >
                            (opt.label.as_str())
                        </li>
                    }
                    <li
                        role="presentation"
                        data-combobox-empty
                        hidden
                        class=(self.empty_class.as_deref())
                    >
                        (self.empty_text.as_str())
                    </li>
                </ul>
                <input
                    type="hidden"
                    name=(self.name.as_str())
                    value=(selected_value)
                    data-combobox-value
                />
            </ch-combobox>
        }
        .render_to(buffer);
    }
}
