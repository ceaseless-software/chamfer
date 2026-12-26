use hypertext::prelude::*;

pub struct BreadcrumbItem {
    pub label: String,
    pub href: Option<String>,
}

pub struct Breadcrumb {
    pub aria_label: String,
    pub separator: String,
    pub items: Vec<BreadcrumbItem>,
    pub nav_class: Option<String>,
    pub list_class: Option<String>,
    pub item_class: Option<String>,
    pub link_class: Option<String>,
    pub current_class: Option<String>,
    pub separator_class: Option<String>,
}

impl Renderable for Breadcrumb {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        let last_idx = self.items.len().saturating_sub(1);
        rsx! {
            <nav aria-label=(self.aria_label.as_str()) class=(self.nav_class.as_deref())>
                <ol class=(self.list_class.as_deref())>
                    @for (idx, item) in self.items.iter().enumerate() {
                        @let is_last = idx == last_idx;
                        <li class=(self.item_class.as_deref())>
                            @if is_last {
                                <span
                                    aria-current="page"
                                    class=(self.current_class.as_deref())
                                >(item.label.as_str())</span>
                            } @else if let Some(href) = item.href.as_deref() {
                                <a href=(href) class=(self.link_class.as_deref())>(item.label.as_str())</a>
                            } @else {
                                <span class=(self.link_class.as_deref())>(item.label.as_str())</span>
                            }
                            @if !is_last {
                                <span
                                    aria-hidden="true"
                                    class=(self.separator_class.as_deref())
                                >(self.separator.as_str())</span>
                            }
                        </li>
                    }
                </ol>
            </nav>
        }
        .render_to(buffer);
    }
}
