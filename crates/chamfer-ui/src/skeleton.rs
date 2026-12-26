use hypertext::prelude::*;

pub struct Skeleton {
    pub shape: Option<String>,
    pub class: Option<String>,
}

impl Renderable for Skeleton {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        rsx! {
            <span
                aria-hidden="true"
                data-skeleton
                data-shape=(self.shape.as_deref())
                class=(self.class.as_deref())
            ></span>
        }
        .render_to(buffer);
    }
}
