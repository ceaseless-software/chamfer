use hypertext::prelude::*;

pub struct Card<R: Renderable> {
    pub title: Option<String>,
    pub description: Option<String>,
    pub root_class: Option<String>,
    pub header_class: Option<String>,
    pub title_class: Option<String>,
    pub description_class: Option<String>,
    pub body_class: Option<String>,
    pub children: R,
}

impl<R: Renderable> Renderable for Card<R> {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        let has_header = self.title.is_some() || self.description.is_some();
        rsx! {
            <section data-card class=(self.root_class.as_deref())>
                @if has_header {
                    <div class=(self.header_class.as_deref())>
                        @if let Some(title) = self.title.as_deref() {
                            <h3 class=(self.title_class.as_deref())>(title)</h3>
                        }
                        @if let Some(desc) = self.description.as_deref() {
                            <p class=(self.description_class.as_deref())>(desc)</p>
                        }
                    </div>
                }
                <div class=(self.body_class.as_deref())>
                    (&self.children)
                </div>
            </section>
        }
        .render_to(buffer);
    }
}
