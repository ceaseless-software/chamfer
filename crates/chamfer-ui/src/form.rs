use hypertext::{define_elements, prelude::*};
use std::collections::BTreeMap;

mod hypertext_elements {
    pub use hypertext::validation::hypertext_elements::*;
    super::define_elements! {
        ch_form
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum FormMethod {
    Get,
    #[default]
    Post,
    Dialog,
}

impl FormMethod {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Get => "get",
            Self::Post => "post",
            Self::Dialog => "dialog",
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum FormEnctype {
    #[default]
    UrlEncoded,
    Multipart,
}

impl FormEnctype {
    pub fn as_attr(self) -> Option<&'static str> {
        match self {
            Self::UrlEncoded => None,
            Self::Multipart => Some("multipart/form-data"),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FormErrors {
    fields: BTreeMap<String, Vec<String>>,
    form: Vec<String>,
}

impl FormErrors {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_field(&mut self, field: impl Into<String>, message: impl Into<String>) {
        self.fields
            .entry(field.into())
            .or_default()
            .push(message.into());
    }

    pub fn add_form(&mut self, message: impl Into<String>) {
        self.form.push(message.into());
    }

    pub fn is_empty(&self) -> bool {
        self.fields.is_empty() && self.form.is_empty()
    }

    pub fn field_count(&self) -> usize {
        self.fields.len()
    }

    pub fn first(&self, field: &str) -> Option<&str> {
        self.fields
            .get(field)
            .and_then(|v| v.first())
            .map(String::as_str)
    }

    pub fn field_errors(&self, field: &str) -> &[String] {
        self.fields.get(field).map(Vec::as_slice).unwrap_or(&[])
    }

    pub fn form_errors(&self) -> &[String] {
        &self.form
    }

    pub fn entries(&self) -> impl Iterator<Item = (&str, &[String])> {
        self.fields.iter().map(|(k, v)| (k.as_str(), v.as_slice()))
    }
}

#[cfg(feature = "garde")]
impl From<&garde::Report> for FormErrors {
    fn from(report: &garde::Report) -> Self {
        let mut out = Self::new();
        for (path, error) in report.iter() {
            let key = path.to_string();
            let msg = error.message().to_string();
            if key.is_empty() {
                out.add_form(msg);
            } else {
                out.add_field(key, msg);
            }
        }
        out
    }
}

#[cfg(feature = "validator")]
impl From<&validator::ValidationErrors> for FormErrors {
    fn from(errors: &validator::ValidationErrors) -> Self {
        let mut out = Self::new();
        for (field, field_errs) in errors.field_errors() {
            for err in field_errs {
                let msg = err
                    .message
                    .as_ref()
                    .map(|m| m.to_string())
                    .unwrap_or_else(|| err.code.to_string());
                out.add_field(field.as_ref(), msg);
            }
        }
        out
    }
}

pub struct FormSummary<'a> {
    pub title: String,
    pub errors: &'a FormErrors,
    pub id_prefix: Option<String>,
    pub root_class: Option<String>,
    pub title_class: Option<String>,
    pub list_class: Option<String>,
    pub link_class: Option<String>,
}

impl Renderable for FormSummary<'_> {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        if self.errors.is_empty() {
            return;
        }
        let prefix = self.id_prefix.as_deref().unwrap_or("");
        rsx! {
            <div
                role="alert"
                tabindex="-1"
                data-form-summary
                class=(self.root_class.as_deref())
            >
                <p class=(self.title_class.as_deref())>(self.title.as_str())</p>
                <ul class=(self.list_class.as_deref())>
                    @for msg in self.errors.form_errors() {
                        <li>(msg.as_str())</li>
                    }
                    @for (field, msgs) in self.errors.entries() {
                        @if let Some(first) = msgs.first() {
                            <li>
                                <a href=(format!("#{prefix}{field}")) class=(self.link_class.as_deref())>
                                    (first.as_str())
                                </a>
                            </li>
                        }
                    }
                </ul>
            </div>
        }
        .render_to(buffer);
    }
}

pub struct Form<R: Renderable> {
    pub action: Option<String>,
    pub method: FormMethod,
    pub enctype: FormEnctype,
    pub novalidate: bool,
    pub client_validate: bool,
    pub focus_first_error: bool,
    pub class: Option<String>,
    pub children: R,
}

impl<R: Renderable> Renderable for Form<R> {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        let no_val = self.novalidate || self.client_validate;
        rsx! {
            <ch-form
                data-client-validate=[self.client_validate.then_some("")]
                data-focus-first-error=[self.focus_first_error.then_some("")]
            >
                <form
                    action=(self.action.as_deref())
                    method=(self.method.as_str())
                    enctype=(self.enctype.as_attr())
                    novalidate[no_val]
                    class=(self.class.as_deref())
                >
                    (&self.children)
                </form>
            </ch-form>
        }
        .render_to(buffer);
    }
}
