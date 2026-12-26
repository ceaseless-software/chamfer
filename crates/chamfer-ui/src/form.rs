use hypertext::prelude::*;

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

pub struct Form<R: Renderable> {
    pub action: Option<String>,
    pub method: FormMethod,
    pub enctype: FormEnctype,
    pub class: Option<String>,
    pub children: R,
}

impl<R: Renderable> Renderable for Form<R> {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        rsx! {
            <form
                action=(self.action.as_deref())
                method=(self.method.as_str())
                enctype=(self.enctype.as_attr())
                class=(self.class.as_deref())
            >
                (&self.children)
            </form>
        }
        .render_to(buffer);
    }
}
