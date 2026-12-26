use crate::styles::page_receipt as s;
use hypertext::{define_elements, prelude::*};

mod hypertext_elements {
    pub use hypertext::validation::hypertext_elements::*;
    super::define_elements! {
        ch_page_receipt
    }
}

pub struct PageReceipt;

impl Renderable for PageReceipt {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        rsx! {
            <ch-page-receipt class=(s::ROOT) aria-label="Live page telemetry">
                <div class=(s::HEAD)>
                    <span class=(s::BADGE)>"THIS PAGE'S RECEIPT · LIVE"</span>
                    <span class=(s::CAPTION)>"Measured by your browser right now (cross-check in DevTools Network)"</span>
                </div>
                <dl class=(s::GRID)>
                    <div class=(s::CELL)>
                        <dt class=(s::LABEL)>"HTML transfer"</dt>
                        <dd class=(s::VAL) data-receipt="html">"—"</dd>
                    </div>
                    <div class=(s::CELL)>
                        <dt class=(s::LABEL)>"CSS transfer"</dt>
                        <dd class=(s::VAL) data-receipt="css">"—"</dd>
                    </div>
                    <div class=(s::CELL)>
                        <dt class=(s::LABEL)>"Framework JS"</dt>
                        <dd class=(s::VAL_OK) data-receipt="js">"0 KB"</dd>
                    </div>
                    <div class=(s::CELL)>
                        <dt class=(s::LABEL)>"DOM nodes"</dt>
                        <dd class=(s::VAL) data-receipt="dom">"—"</dd>
                    </div>
                    <div class=(s::CELL)>
                        <dt class=(s::LABEL)>"Interactive"</dt>
                        <dd class=(s::VAL) data-receipt="tti">"—"</dd>
                    </div>
                </dl>
                <noscript class=(s::NOSCRIPT)>
                    "JS is disabled: every section, diagram, comparison table, and styled component on this page still rendered cleanly from Rust."
                </noscript>
            </ch-page-receipt>
        }
        .render_to(buffer);
    }
}
