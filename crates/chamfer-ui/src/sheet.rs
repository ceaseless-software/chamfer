use hypertext::{define_elements, prelude::*};

mod hypertext_elements {
    pub use hypertext::validation::hypertext_elements::*;
    super::define_elements! {
        ch_dialog
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SheetSide {
    #[default]
    Right,
    Left,
    Top,
    Bottom,
}

impl SheetSide {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Right => "right",
            Self::Left => "left",
            Self::Top => "top",
            Self::Bottom => "bottom",
        }
    }
}

pub struct Sheet<R: Renderable> {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    pub close_label: String,
    pub side: SheetSide,
    pub dialog_class: Option<String>,
    pub header_class: Option<String>,
    pub title_class: Option<String>,
    pub description_class: Option<String>,
    pub close_class: Option<String>,
    pub body_class: Option<String>,
    pub children: R,
}

impl<R: Renderable> Renderable for Sheet<R> {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        let title_id = format!("{}-title", self.id);
        let desc_id = self
            .description
            .as_ref()
            .map(|_| format!("{}-desc", self.id));
        let side = self.side.as_str();
        rsx! {
            <ch-dialog
                data-dialog-id=(self.id.as_str())
                data-sheet
                data-side=(side)
                data-state="closed"
            >
                <dialog
                    data-sheet
                    data-side=(side)
                    class=(self.dialog_class.as_deref())
                    aria-labelledby=(title_id)
                    aria-describedby=(desc_id.as_deref())
                    data-state="closed"
                >
                    <div class=(self.header_class.as_deref())>
                        <div>
                            <h3 id=(title_id) class=(self.title_class.as_deref())>(self.title.as_str())</h3>
                            @if let (Some(desc), Some(did)) = (self.description.as_deref(), desc_id.as_deref()) {
                                <p id=(did) class=(self.description_class.as_deref())>(desc)</p>
                            }
                        </div>
                        <button
                            type="button"
                            class=(self.close_class.as_deref())
                            aria-label=(self.close_label.as_str())
                            data-dialog-close
                        >
                            "×"
                        </button>
                    </div>
                    <div class=(self.body_class.as_deref())>
                        (&self.children)
                    </div>
                </dialog>
            </ch-dialog>
        }
        .render_to(buffer);
    }
}
