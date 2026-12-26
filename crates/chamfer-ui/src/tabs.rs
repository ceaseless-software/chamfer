use hypertext::{define_elements, prelude::*, Raw};

mod hypertext_elements {
    pub use hypertext::validation::hypertext_elements::*;
    super::define_elements! {
        ch_tabs
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TabOrientation {
    #[default]
    Horizontal,
    Vertical,
}

impl TabOrientation {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
        }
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
    pub orientation: TabOrientation,
    pub items: Vec<TabItem>,
    pub root_class: Option<String>,
    pub list_class: Option<String>,
    pub tab_class: Option<String>,
    pub panel_class: Option<String>,
    pub code_class: Option<String>,
}

impl Default for Tabs {
    fn default() -> Self {
        Self {
            id_prefix: String::new(),
            aria_label: String::new(),
            orientation: TabOrientation::Horizontal,
            items: Vec::new(),
            root_class: None,
            list_class: None,
            tab_class: None,
            panel_class: None,
            code_class: None,
        }
    }
}

impl Renderable for Tabs {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        let orient = self.orientation.as_str();
        rsx! {
            <ch-tabs
                data-tabs-prefix=(self.id_prefix.as_str())
                data-orientation=(orient)
                class=(self.root_class.as_deref())
            >
                <div
                    role="tablist"
                    aria-label=(self.aria_label.as_str())
                    aria-orientation=(orient)
                    data-orientation=(orient)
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
                            data-state=(if selected { "active" } else { "inactive" })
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
                            data-state="active"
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
                            data-state="inactive"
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
