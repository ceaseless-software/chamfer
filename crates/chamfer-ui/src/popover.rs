use hypertext::{define_elements, prelude::*};

mod hypertext_elements {
    pub use hypertext::validation::hypertext_elements::*;
    super::define_elements! {
        ch_popover
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum PopoverSide {
    Top,
    #[default]
    Bottom,
    Left,
    Right,
}

impl PopoverSide {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Top => "top",
            Self::Bottom => "bottom",
            Self::Left => "left",
            Self::Right => "right",
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum PopoverAlign {
    #[default]
    Start,
    Center,
    End,
}

impl PopoverAlign {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Center => "center",
            Self::End => "end",
        }
    }
}

pub struct Popover<R: Renderable> {
    pub id: String,
    pub trigger_label: String,
    pub side: PopoverSide,
    pub align: PopoverAlign,
    pub root_class: Option<String>,
    pub trigger_class: Option<String>,
    pub panel_class: Option<String>,
    pub children: R,
}

impl<R: Renderable> Renderable for Popover<R> {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        let side = self.side.as_str();
        let align = self.align.as_str();
        rsx! {
            <ch-popover
                data-state="closed"
                data-side=(side)
                data-align=(align)
                class=(self.root_class.as_deref())
            >
                <button
                    type="button"
                    aria-expanded="false"
                    aria-controls=(self.id.as_str())
                    data-popover-trigger
                    data-state="closed"
                    class=(self.trigger_class.as_deref())
                >
                    (self.trigger_label.as_str())
                </button>
                <div
                    id=(self.id.as_str())
                    popover="manual"
                    data-popover-content
                    data-state="closed"
                    data-side=(side)
                    data-align=(align)
                    hidden
                    class=(self.panel_class.as_deref())
                >
                    (&self.children)
                </div>
            </ch-popover>
        }
        .render_to(buffer);
    }
}
