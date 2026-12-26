use hypertext::{define_elements, prelude::*};

mod hypertext_elements {
    super::define_elements! {
        ch_theme_sandbox
    }
}

pub struct ThemeSandbox<R: Renderable> {
    pub children: R,
}

impl<R: Renderable> Renderable for ThemeSandbox<R> {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        rsx! {
            <ch-theme-sandbox>
                (&self.children)
            </ch-theme-sandbox>
        }
        .render_to(buffer);
    }
}
