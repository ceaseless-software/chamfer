use hypertext::{define_elements, prelude::*};

mod hypertext_elements {
    pub use hypertext::validation::hypertext_elements::*;
    super::define_elements! {
        ch_toast_region
    }
}

pub struct ToastItem {
    pub title: String,
    pub description: Option<String>,
    pub tone: String,
}

pub struct ToastRegion {
    pub region_class: Option<String>,
    pub toast_class: Option<String>,
    pub close_class: Option<String>,
    pub items: Vec<ToastItem>,
}

impl Renderable for ToastRegion {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        rsx! {
            <ch-toast-region
                popover="manual"
                role="region"
                aria-label="Notifications"
                aria-live="polite"
                aria-atomic="false"
                data-toast-class=(self.toast_class.as_deref())
                data-close-class=(self.close_class.as_deref())
                class=(self.region_class.as_deref())
            >
                @for item in &self.items {
                    <div
                        role=(if item.tone == "danger" { "alert" } else { "status" })
                        data-toast
                        data-state="open"
                        data-tone=(item.tone.as_str())
                        class=(self.toast_class.as_deref())
                    >
                        <div data-toast-body>
                            <strong data-toast-title>(item.title.as_str())</strong>
                            @if let Some(desc) = item.description.as_deref() {
                                <p data-toast-description>(desc)</p>
                            }
                        </div>
                        <button
                            type="button"
                            data-toast-close
                            aria-label="Dismiss notification"
                            class=(self.close_class.as_deref())
                        >
                            "×"
                        </button>
                    </div>
                }
            </ch-toast-region>
        }
        .render_to(buffer);
    }
}
