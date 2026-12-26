use crate::styles::toc_rail as s;
use hypertext::{define_elements, prelude::*};

mod hypertext_elements {
    pub use hypertext::validation::hypertext_elements::*;
    super::define_elements! {
        ch_toc_rail
    }
}

pub struct TocItem {
    pub id: &'static str,
    pub label: &'static str,
}

pub struct TocRail {
    pub items: &'static [TocItem],
}

impl Renderable for TocRail {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        rsx! {
            <ch-toc-rail class=(s::RAIL)>
                <nav class=(s::NAV) aria-label="On this page">
                    <ol class=(s::LIST)>
                        @for (idx, item) in self.items.iter().enumerate() {
                            <li>
                                <a
                                    href=(format!("#{}", item.id))
                                    class=(s::LINK)
                                    data-toc-id=(item.id)
                                    aria-current=(if idx == 0 { Some("true") } else { None })
                                >
                                    (item.label)
                                </a>
                            </li>
                        }
                    </ol>
                </nav>
            </ch-toc-rail>
        }
        .render_to(buffer);
    }
}
