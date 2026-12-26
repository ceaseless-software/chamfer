use crate::styles::rule_sandbox as s;
use hypertext::{define_elements, prelude::*};

mod hypertext_elements {
    pub use hypertext::validation::hypertext_elements::*;
    super::define_elements! {
        ch_rule_sandbox
    }
}

const PRESETS: &[(&str, &str)] = &[
    ("token", "Unknown token"),
    ("color", "Raw hex color"),
    ("important", "!important"),
    ("rounded", "Rounded side border"),
    ("scope", "Unscoped selector"),
    ("unused", "Unused class"),
    ("composes", "CSS composes"),
    ("orphan", "Orphan JS"),
    ("eval", "eval() in JS"),
    ("valid", "Valid baseline"),
];

const INITIAL_CSS: &str = ".card {\n  background: var(--site-surface);\n  color: var(--brand-purple);\n  border: 1px solid var(--site-border);\n  border-radius: var(--radius-md);\n}";

pub struct RuleSandbox;

impl Renderable for RuleSandbox {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        rsx! {
            <ch-rule-sandbox class=(s::ROOT)>
                <div class=(s::BAR) role="group" aria-label="Try breaking a Chamfer rule">
                    @for (id, label) in PRESETS {
                        <button
                            type="button"
                            class=(s::PILL)
                            data-sabotage=(*id)
                            aria-pressed=(if *id == "token" { "true" } else { "false" })
                        >
                            (*label)
                        </button>
                    }
                </div>
                <div class=(s::WORKBENCH)>
                    <div class=(s::SOURCE_PANE)>
                        <div class=(s::SOURCE_HEAD)>
                            <span class=(s::SOURCE_FILE) data-sandbox-file>"dialog.module.css"</span>
                            <span class=(s::SOURCE_TAG)>"EDITABLE SOURCE"</span>
                        </div>
                        <label class=(s::SR_ONLY) for="chamfer-rule-editor">
                            "Edit component CSS or JS to test Chamfer governance rules"
                        </label>
                        <textarea
                            id="chamfer-rule-editor"
                            class=(s::EDITOR)
                            spellcheck="false"
                            rows="8"
                            data-sandbox-input
                        >(INITIAL_CSS)</textarea>
                    </div>
                    <div class=(s::TERM_PANE)>
                        <div class=(s::TERM_HEAD)>
                            <span class=(s::TERM_TITLE)>"terminal"</span>
                            <span class=(s::TERM_STATUS) data-sandbox-status data-ok="false">"exit 1"</span>
                        </div>
                        <pre class=(s::TERM_PRE) aria-live="polite" data-sandbox-out>
                            <span class=(s::TERM_PROMPT)>"$ "</span>
                            "cargo build\n"
                            <span class=(s::TERM_ERR)>"chamfer error: "</span>
                            "dialog.module.css: unknown design token `var(--brand-purple)`\n"
                            <span class=(s::TERM_MUTED)>"hint: declare it in tokens.css or swap for var(--site-accent)"</span>
                        </pre>
                    </div>
                </div>
            </ch-rule-sandbox>
        }
        .render_to(buffer);
    }
}
