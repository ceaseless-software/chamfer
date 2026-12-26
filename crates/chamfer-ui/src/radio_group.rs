use hypertext::{define_elements, prelude::*};

mod hypertext_elements {
    pub use hypertext::validation::hypertext_elements::*;
    super::define_elements! {
        ch_radio_group
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum RadioOrientation {
    #[default]
    Vertical,
    Horizontal,
}

impl RadioOrientation {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Vertical => "vertical",
            Self::Horizontal => "horizontal",
        }
    }
}

pub struct RadioOption {
    pub value: String,
    pub label: String,
    pub disabled: bool,
}

pub struct RadioGroup {
    pub name: String,
    pub aria_label: String,
    pub value: Option<String>,
    pub orientation: RadioOrientation,
    pub options: Vec<RadioOption>,
    pub root_class: Option<String>,
    pub item_class: Option<String>,
}

impl Renderable for RadioGroup {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        let orient = self.orientation.as_str();
        let selected_value = self
            .value
            .as_deref()
            .or_else(|| {
                self.options
                    .iter()
                    .find(|o| !o.disabled)
                    .map(|o| o.value.as_str())
            })
            .unwrap_or("");
        rsx! {
            <ch-radio-group data-orientation=(orient)>
                <div
                    role="radiogroup"
                    aria-label=(self.aria_label.as_str())
                    aria-orientation=(orient)
                    data-orientation=(orient)
                    class=(self.root_class.as_deref())
                >
                    @for opt in &self.options {
                        @let checked = opt.value == selected_value;
                        <button
                            type="button"
                            role="radio"
                            aria-checked=(if checked { "true" } else { "false" })
                            data-state=(if checked { "checked" } else { "unchecked" })
                            data-value=(opt.value.as_str())
                            tabindex=(if checked { "0" } else { "-1" })
                            disabled[opt.disabled]
                            data-disabled=[opt.disabled.then_some("")]
                            class=(self.item_class.as_deref())
                        >
                            (opt.label.as_str())
                        </button>
                    }
                </div>
                <input
                    type="hidden"
                    name=(self.name.as_str())
                    value=(selected_value)
                    data-radio-input
                />
            </ch-radio-group>
        }
        .render_to(buffer);
    }
}
