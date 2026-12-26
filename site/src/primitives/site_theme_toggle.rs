use crate::styles::site_theme_toggle as s;
use hypertext::{define_elements, prelude::*, Raw};

mod hypertext_elements {
    pub use hypertext::validation::hypertext_elements::*;
    super::define_elements! {
        ch_site_theme_toggle
    }
}

const MOON_ICON: &str = r#"<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z"/></svg>"#;
const SUN_ICON: &str = r#"<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="12" r="4"/><path d="M12 2v2M12 20v2M4.93 4.93l1.41 1.41M17.66 17.66l1.41 1.41M2 12h2M20 12h2M6.34 17.66l-1.41 1.41M19.07 4.93l-1.41 1.41"/></svg>"#;

pub struct SiteThemeToggle;

impl Renderable for SiteThemeToggle {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        rsx! {
            <ch-site-theme-toggle class=(s::ROOT)>
                <button type="button" class=(s::BTN) data-theme-toggle>
                    <span class=(s::TO_DARK)>
                        (Raw::dangerously_create(MOON_ICON))
                        <span class=(s::SR_ONLY)>"Switch to dark theme"</span>
                    </span>
                    <span class=(s::TO_LIGHT)>
                        (Raw::dangerously_create(SUN_ICON))
                        <span class=(s::SR_ONLY)>"Switch to light theme"</span>
                    </span>
                </button>
            </ch-site-theme-toggle>
        }
        .render_to(buffer);
    }
}
