use hypertext::prelude::*;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ButtonKind {
    #[default]
    Button,
    Submit,
    Reset,
}

impl ButtonKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Button => "button",
            Self::Submit => "submit",
            Self::Reset => "reset",
        }
    }
}

pub struct Button<R: Renderable> {
    pub kind: ButtonKind,
    pub href: Option<String>,
    pub variant: Option<String>,
    pub size: Option<String>,
    pub disabled: bool,
    pub loading: bool,
    pub aria_label: Option<String>,
    pub class: Option<String>,
    pub children: R,
}

impl<R: Renderable> Renderable for Button<R> {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        let inactive = self.disabled || self.loading;
        if let Some(url) = self.href.as_deref() {
            rsx! {
                <a
                    href=(if inactive { None } else { Some(url) })
                    aria-disabled=[inactive.then_some("true")]
                    aria-busy=[self.loading.then_some("true")]
                    aria-label=(self.aria_label.as_deref())
                    data-variant=(self.variant.as_deref())
                    data-size=(self.size.as_deref())
                    data-loading=[self.loading.then_some("")]
                    data-disabled=[inactive.then_some("")]
                    class=(self.class.as_deref())
                >
                    (&self.children)
                </a>
            }
            .render_to(buffer);
        } else {
            rsx! {
                <button
                    type=(self.kind.as_str())
                    disabled[inactive]
                    aria-busy=[self.loading.then_some("true")]
                    aria-label=(self.aria_label.as_deref())
                    data-variant=(self.variant.as_deref())
                    data-size=(self.size.as_deref())
                    data-loading=[self.loading.then_some("")]
                    data-disabled=[inactive.then_some("")]
                    class=(self.class.as_deref())
                >
                    (&self.children)
                </button>
            }
            .render_to(buffer);
        }
    }
}
