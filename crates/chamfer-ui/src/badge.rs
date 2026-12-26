use hypertext::prelude::*;

pub struct Badge<R: Renderable> {
    pub tone: Option<String>,
    pub class: Option<String>,
    pub children: R,
}

impl<R: Renderable> Renderable for Badge<R> {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        rsx! {
            <span
                data-badge
                data-tone=(self.tone.as_deref())
                class=(self.class.as_deref())
            >
                (&self.children)
            </span>
        }
        .render_to(buffer);
    }
}
