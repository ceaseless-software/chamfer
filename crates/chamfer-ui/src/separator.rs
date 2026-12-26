use hypertext::prelude::*;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SeparatorOrientation {
    #[default]
    Horizontal,
    Vertical,
}

impl SeparatorOrientation {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
        }
    }
}

pub struct Separator {
    pub orientation: SeparatorOrientation,
    pub decorative: bool,
    pub class: Option<String>,
}

impl Renderable for Separator {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        let orient = self.orientation.as_str();
        if self.decorative {
            rsx! {
                <div
                    role="none"
                    data-separator
                    data-orientation=(orient)
                    class=(self.class.as_deref())
                ></div>
            }
            .render_to(buffer);
        } else {
            rsx! {
                <div
                    role="separator"
                    aria-orientation=(orient)
                    data-separator
                    data-orientation=(orient)
                    class=(self.class.as_deref())
                ></div>
            }
            .render_to(buffer);
        }
    }
}
