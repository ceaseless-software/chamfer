use hypertext::prelude::*;

pub struct Kbd {
    pub keys: Vec<String>,
    pub group_class: Option<String>,
    pub key_class: Option<String>,
}

impl Renderable for Kbd {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        rsx! {
            <span data-kbd-group class=(self.group_class.as_deref())>
                @for key in &self.keys {
                    <kbd class=(self.key_class.as_deref())>(key.as_str())</kbd>
                }
            </span>
        }
        .render_to(buffer);
    }
}
