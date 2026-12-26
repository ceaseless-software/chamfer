use hypertext::{define_elements, prelude::*, Raw};

mod hypertext_elements {
    pub use hypertext::validation::hypertext_elements::*;
    super::define_elements! {
        ch_tabs
    }
}

pub struct TabItem {
    pub id: String,
    pub label: String,
    pub content: String,
    pub is_code: bool,
    pub is_raw_html: bool,
}

pub struct Tabs {
    pub id_prefix: String,
    pub aria_label: String,
    pub items: Vec<TabItem>,
    pub root_class: Option<String>,
    pub list_class: Option<String>,
    pub tab_class: Option<String>,
    pub panel_class: Option<String>,
    pub code_class: Option<String>,
}

impl Renderable for Tabs {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        rsx! {
            <ch-tabs
                data-tabs-prefix=(self.id_prefix.as_str())
                class=(self.root_class.as_deref())
            >
                <div
                    role="tablist"
                    aria-label=(self.aria_label.as_str())
                    class=(self.list_class.as_deref())
                >
                    @for (idx, item) in self.items.iter().enumerate() {
                        @let tab_id = format!("{}-tab-{}", self.id_prefix, item.id);
                        @let panel_id = format!("{}-panel-{}", self.id_prefix, item.id);
                        @let selected = idx == 0;
                        <button
                            type="button"
                            role="tab"
                            id=(tab_id)
                            aria-selected=(if selected { "true" } else { "false" })
                            aria-controls=(panel_id)
                            tabindex=(if selected { "0" } else { "-1" })
                            class=(self.tab_class.as_deref())
                        >
                            (item.label.as_str())
                        </button>
                    }
                </div>
                @for (idx, item) in self.items.iter().enumerate() {
                    @let tab_id = format!("{}-tab-{}", self.id_prefix, item.id);
                    @let panel_id = format!("{}-panel-{}", self.id_prefix, item.id);
                    @let selected = idx == 0;
                    @if selected {
                        <div
                            role="tabpanel"
                            id=(panel_id)
                            aria-labelledby=(tab_id)
                            tabindex="0"
                            class=(self.panel_class.as_deref())
                        >
                            @if item.is_code {
                                @if item.is_raw_html {
                                    <pre class=(self.code_class.as_deref())><code>(Raw::dangerously_create(item.content.as_str()))</code></pre>
                                } @else {
                                    <pre class=(self.code_class.as_deref())><code>(item.content.as_str())</code></pre>
                                }
                            } @else if item.is_raw_html {
                                (Raw::dangerously_create(item.content.as_str()))
                            } @else {
                                <p>(item.content.as_str())</p>
                            }
                        </div>
                    } @else {
                        <div
                            role="tabpanel"
                            id=(panel_id)
                            aria-labelledby=(tab_id)
                            tabindex="0"
                            hidden
                            class=(self.panel_class.as_deref())
                        >
                            @if item.is_code {
                                @if item.is_raw_html {
                                    <pre class=(self.code_class.as_deref())><code>(Raw::dangerously_create(item.content.as_str()))</code></pre>
                                } @else {
                                    <pre class=(self.code_class.as_deref())><code>(item.content.as_str())</code></pre>
                                }
                            } @else if item.is_raw_html {
                                (Raw::dangerously_create(item.content.as_str()))
                            } @else {
                                <p>(item.content.as_str())</p>
                            }
                        </div>
                    }
                }
            </ch-tabs>
        }
        .render_to(buffer);
    }
}
