use hypertext::prelude::*;

pub struct Pagination {
    pub aria_label: String,
    pub current: usize,
    pub total: usize,
    pub href_prefix: String,
    pub prev_label: String,
    pub next_label: String,
    pub nav_class: Option<String>,
    pub list_class: Option<String>,
    pub link_class: Option<String>,
    pub current_class: Option<String>,
}

impl Renderable for Pagination {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        let total = self.total.max(1);
        let current = self.current.clamp(1, total);
        let has_prev = current > 1;
        let has_next = current < total;
        let prefix = self.href_prefix.as_str();
        rsx! {
            <nav aria-label=(self.aria_label.as_str()) class=(self.nav_class.as_deref())>
                <ul class=(self.list_class.as_deref())>
                    <li>
                        @if has_prev {
                            <a
                                href=(format!("{prefix}{}", current - 1))
                                rel="prev"
                                class=(self.link_class.as_deref())
                            >(self.prev_label.as_str())</a>
                        } @else {
                            <span
                                aria-disabled="true"
                                data-disabled=""
                                class=(self.link_class.as_deref())
                            >(self.prev_label.as_str())</span>
                        }
                    </li>
                    @for page in 1..=total {
                        <li>
                            @if page == current {
                                <a
                                    href=(format!("{prefix}{page}"))
                                    aria-current="page"
                                    class=(self.current_class.as_deref())
                                >(page.to_string())</a>
                            } @else {
                                <a
                                    href=(format!("{prefix}{page}"))
                                    class=(self.link_class.as_deref())
                                >(page.to_string())</a>
                            }
                        </li>
                    }
                    <li>
                        @if has_next {
                            <a
                                href=(format!("{prefix}{}", current + 1))
                                rel="next"
                                class=(self.link_class.as_deref())
                            >(self.next_label.as_str())</a>
                        } @else {
                            <span
                                aria-disabled="true"
                                data-disabled=""
                                class=(self.link_class.as_deref())
                            >(self.next_label.as_str())</span>
                        }
                    </li>
                </ul>
            </nav>
        }
        .render_to(buffer);
    }
}
