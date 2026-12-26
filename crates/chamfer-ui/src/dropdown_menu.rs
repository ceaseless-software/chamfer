use hypertext::{define_elements, prelude::*};

mod hypertext_elements {
    pub use hypertext::validation::hypertext_elements::*;
    super::define_elements! {
        ch_menu
    }
}

pub enum MenuEntry {
    Label(String),
    Item {
        id: String,
        label: String,
        href: Option<String>,
        disabled: bool,
    },
    Checkbox {
        id: String,
        label: String,
        checked: bool,
        disabled: bool,
    },
    Separator,
}

pub struct DropdownMenu {
    pub id: String,
    pub trigger_label: String,
    pub items: Vec<MenuEntry>,
    pub root_class: Option<String>,
    pub trigger_class: Option<String>,
    pub menu_class: Option<String>,
    pub item_class: Option<String>,
    pub label_class: Option<String>,
    pub separator_class: Option<String>,
}

impl Renderable for DropdownMenu {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        rsx! {
            <ch-menu data-state="closed" class=(self.root_class.as_deref())>
                <button
                    type="button"
                    aria-haspopup="menu"
                    aria-expanded="false"
                    aria-controls=(self.id.as_str())
                    data-menu-trigger
                    data-state="closed"
                    class=(self.trigger_class.as_deref())
                >
                    (self.trigger_label.as_str())
                </button>
                <div
                    role="menu"
                    id=(self.id.as_str())
                    popover="manual"
                    data-menu-content
                    data-state="closed"
                    hidden
                    class=(self.menu_class.as_deref())
                >
                    @for entry in &self.items {
                        @match entry {
                            MenuEntry::Label(text) => {
                                <div role="presentation" data-menu-label class=(self.label_class.as_deref())>
                                    (text.as_str())
                                </div>
                            }
                            MenuEntry::Item { id, label, href, disabled } => {
                                @if let Some(url) = href.as_deref() {
                                    <a
                                        role="menuitem"
                                        id=(id.as_str())
                                        href=(url)
                                        tabindex="-1"
                                        aria-disabled=[(*disabled).then_some("true")]
                                        data-disabled=[(*disabled).then_some("")]
                                        class=(self.item_class.as_deref())
                                    >
                                        (label.as_str())
                                    </a>
                                } @else {
                                    <button
                                        type="button"
                                        role="menuitem"
                                        id=(id.as_str())
                                        tabindex="-1"
                                        disabled[*disabled]
                                        data-disabled=[(*disabled).then_some("")]
                                        class=(self.item_class.as_deref())
                                    >
                                        (label.as_str())
                                    </button>
                                }
                            }
                            MenuEntry::Checkbox { id, label, checked, disabled } => {
                                <button
                                    type="button"
                                    role="menuitemcheckbox"
                                    id=(id.as_str())
                                    tabindex="-1"
                                    aria-checked=(if *checked { "true" } else { "false" })
                                    data-state=(if *checked { "checked" } else { "unchecked" })
                                    disabled[*disabled]
                                    data-disabled=[(*disabled).then_some("")]
                                    class=(self.item_class.as_deref())
                                >
                                    (label.as_str())
                                </button>
                            }
                            MenuEntry::Separator => {
                                <div role="separator" class=(self.separator_class.as_deref())></div>
                            }
                        }
                    }
                </div>
            </ch-menu>
        }
        .render_to(buffer);
    }
}
