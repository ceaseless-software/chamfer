use hypertext::prelude::*;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum AlertTone {
    #[default]
    Info,
    Success,
    Warning,
    Danger,
}

impl AlertTone {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Info => "info",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Danger => "danger",
        }
    }

    pub fn role(self) -> &'static str {
        match self {
            Self::Danger => "alert",
            Self::Info | Self::Success | Self::Warning => "status",
        }
    }
}

pub struct Alert<R: Renderable> {
    pub tone: AlertTone,
    pub title: String,
    pub root_class: Option<String>,
    pub title_class: Option<String>,
    pub body_class: Option<String>,
    pub children: R,
}

impl<R: Renderable> Renderable for Alert<R> {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        rsx! {
            <div
                role=(self.tone.role())
                data-alert
                data-tone=(self.tone.as_str())
                class=(self.root_class.as_deref())
            >
                <div class=(self.title_class.as_deref())>(self.title.as_str())</div>
                <div class=(self.body_class.as_deref())>(&self.children)</div>
            </div>
        }
        .render_to(buffer);
    }
}
