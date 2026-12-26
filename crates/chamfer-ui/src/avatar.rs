use hypertext::prelude::*;

pub struct Avatar {
    pub src: Option<String>,
    pub alt: String,
    pub fallback: String,
    pub size: Option<String>,
    pub root_class: Option<String>,
    pub img_class: Option<String>,
    pub fallback_class: Option<String>,
}

impl Renderable for Avatar {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        rsx! {
            <span
                data-avatar
                data-size=(self.size.as_deref())
                class=(self.root_class.as_deref())
            >
                @if let Some(src) = self.src.as_deref() {
                    <img
                        src=(src)
                        alt=(self.alt.as_str())
                        class=(self.img_class.as_deref())
                    />
                } @else {
                    <span
                        role="img"
                        aria-label=(self.alt.as_str())
                        class=(self.fallback_class.as_deref())
                    >(self.fallback.as_str())</span>
                }
            </span>
        }
        .render_to(buffer);
    }
}
