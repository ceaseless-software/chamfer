use hypertext::{define_elements, prelude::*};

mod hypertext_elements {
    pub use hypertext::validation::hypertext_elements::*;
    super::define_elements! {
        ch_select
    }
}

pub struct SelectOption {
    pub value: String,
    pub label: String,
    pub disabled: bool,
}

pub struct Select {
    pub id: String,
    pub name: String,
    pub placeholder: String,
    pub value: Option<String>,
    pub options: Vec<SelectOption>,
    pub root_class: Option<String>,
    pub trigger_class: Option<String>,
    pub list_class: Option<String>,
    pub option_class: Option<String>,
}

impl Renderable for Select {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        let list_id = format!("{}-listbox", self.id);
        let selected_value = self.value.as_deref().unwrap_or("");
        let display_label = self
            .options
            .iter()
            .find(|opt| opt.value == selected_value)
            .map(|opt| opt.label.as_str())
            .unwrap_or(self.placeholder.as_str());
        rsx! {
            <ch-select data-state="closed" class=(self.root_class.as_deref())>
                <button
                    type="button"
                    id=(self.id.as_str())
                    aria-haspopup="listbox"
                    aria-expanded="false"
                    aria-controls=(list_id.as_str())
                    data-select-trigger
                    data-state="closed"
                    class=(self.trigger_class.as_deref())
                >
                    <span data-select-value>(display_label)</span>
                </button>
                <ul
                    role="listbox"
                    id=(list_id)
                    popover="manual"
                    data-select-list
                    data-state="closed"
                    hidden
                    class=(self.list_class.as_deref())
                >
                    @for opt in &self.options {
                        @let is_selected = opt.value == selected_value;
                        <li
                            role="option"
                            tabindex="-1"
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
                </ul>
                <input
                    type="hidden"
                    name=(self.name.as_str())
                    value=(selected_value)
                    data-select-input
                />
            </ch-select>
        }
        .render_to(buffer);
    }
}
