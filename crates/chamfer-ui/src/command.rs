use hypertext::{define_elements, prelude::*};

mod hypertext_elements {
    pub use hypertext::validation::hypertext_elements::*;
    super::define_elements! {
        ch_command
    }
}

pub struct CommandItem {
    pub id: String,
    pub label: String,
    pub href: Option<String>,
    pub group: Option<String>,
    pub shortcut: Option<String>,
    pub disabled: bool,
}

pub struct Command {
    pub id: String,
    pub placeholder: String,
    pub empty_text: String,
    pub shortcut_key: Option<String>,
    pub items: Vec<CommandItem>,
    pub dialog_class: Option<String>,
    pub input_class: Option<String>,
    pub list_class: Option<String>,
    pub group_class: Option<String>,
    pub item_class: Option<String>,
    pub shortcut_class: Option<String>,
    pub empty_class: Option<String>,
}

impl Renderable for Command {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        let mut groups: Vec<Option<&str>> = Vec::new();
        for item in &self.items {
            let g = item.group.as_deref();
            if !groups.contains(&g) {
                groups.push(g);
            }
        }
        rsx! {
            <ch-command
                data-command-id=(self.id.as_str())
                data-shortcut=(self.shortcut_key.as_deref())
                data-state="closed"
            >
                <dialog
                    aria-label="Command palette"
                    class=(self.dialog_class.as_deref())
                    data-state="closed"
                >
                    <input
                        type="search"
                        autocomplete="off"
                        placeholder=(self.placeholder.as_str())
                        data-command-input
                        class=(self.input_class.as_deref())
                    />
                    <div data-command-list role="listbox" class=(self.list_class.as_deref())>
                        @for grp in &groups {
                            <div data-command-group>
                                @if let Some(label) = grp {
                                    <div data-command-group-label class=(self.group_class.as_deref())>(*label)</div>
                                }
                                @for item in self.items.iter().filter(|i| i.group.as_deref() == *grp) {
                                    @if let Some(url) = item.href.as_deref() {
                                        <a
                                            role="option"
                                            id=(item.id.as_str())
                                            href=(url)
                                            data-command-item
                                            data-label=(item.label.as_str())
                                            aria-disabled=[item.disabled.then_some("true")]
                                            data-disabled=[item.disabled.then_some("")]
                                            class=(self.item_class.as_deref())
                                        >
                                            <span>(item.label.as_str())</span>
                                            @if let Some(sc) = item.shortcut.as_deref() {
                                                <kbd class=(self.shortcut_class.as_deref())>(sc)</kbd>
                                            }
                                        </a>
                                    } @else {
                                        <button
                                            type="button"
                                            role="option"
                                            id=(item.id.as_str())
                                            data-command-item
                                            data-label=(item.label.as_str())
                                            disabled[item.disabled]
                                            data-disabled=[item.disabled.then_some("")]
                                            class=(self.item_class.as_deref())
                                        >
                                            <span>(item.label.as_str())</span>
                                            @if let Some(sc) = item.shortcut.as_deref() {
                                                <kbd class=(self.shortcut_class.as_deref())>(sc)</kbd>
                                            }
                                        </button>
                                    }
                                }
                            </div>
                        }
                        <div data-command-empty hidden class=(self.empty_class.as_deref())>
                            (self.empty_text.as_str())
                        </div>
                    </div>
                </dialog>
            </ch-command>
        }
        .render_to(buffer);
    }
}
