use hypertext::{prelude::*, Raw};

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum FileIcon {
    Folder,
    Html,
    Css,
    Js,
    Rust,
    Toml,
}

impl FileIcon {
    fn view_box(self) -> &'static str {
        match self {
            Self::Folder | Self::Js | Self::Toml => "0 0 16 16",
            Self::Html | Self::Css | Self::Rust => "0 0 32 32",
        }
    }

    fn markup(self) -> &'static str {
        match self {
            Self::Folder => {
                r#"<path fill="var(--icon-folder)" d="m6.922 3.768-.644-.536A1 1 0 0 0 5.638 3H2a1 1 0 0 0-1 1v8a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1V5a1 1 0 0 0-1-1H7.562a1 1 0 0 1-.64-.232"/>"#
            }
            Self::Html => {
                r#"<path fill="var(--icon-html)" d="m4 4 2 22 10 2 10-2 2-22Zm19.72 7H11.28l.29 3h11.86l-.802 9.335L15.99 25l-6.635-1.646L8.93 19h3.02l.19 2 3.86.77 3.84-.77.29-4H8.84L8 8h16Z"/>"#
            }
            Self::Css => {
                r#"<path fill="var(--icon-css)" d="M20 18h-2v-2h-2v2c0 .193 0 .703 1.254 1.033A3.345 3.345 0 0 1 20 22h2v2h2v-2c0-.388-.562-.851-1.254-1.034C20.356 20.34 20 18.84 20 18m-3.254 2.966C14.356 20.34 14 18.84 14 18h-2v-2h-2v8h2v-2h4v2h2v-2c0-.388-.562-.851-1.254-1.034"/><path fill="var(--icon-css)" d="M24 4H4v20a4 4 0 0 0 4 4h16.16A3.84 3.84 0 0 0 28 24.16V8a4 4 0 0 0-4-4m2 14h-2v-2h-2v2c0 .193 0 .703 1.254 1.033A3.345 3.345 0 0 1 26 22v2a2 2 0 0 1-2 2h-2a2 2 0 0 1-2-2 2 2 0 0 1-2 2h-2a2 2 0 0 1-2-2 2 2 0 0 1-2 2h-2a2 2 0 0 1-2-2v-8a2 2 0 0 1 2-2h2a2 2 0 0 1 2 2 2 2 0 0 1 2-2h2a2 2 0 0 1 2 2 2 2 0 0 1 2-2h2a2 2 0 0 1 2 2Z"/>"#
            }
            Self::Js => {
                r#"<path fill="var(--icon-js)" d="M2 2v12h12V2zm6 6h1v4a1.003 1.003 0 0 1-1 1H7a1.003 1.003 0 0 1-1-1v-1h1v1h1zm3 0h2v1h-2v1h1a1.003 1.003 0 0 1 1 1v1a1.003 1.003 0 0 1-1 1h-2v-1h2v-1h-1a1.003 1.003 0 0 1-1-1V9a1.003 1.003 0 0 1 1-1"/>"#
            }
            Self::Rust => {
                r#"<path fill="var(--icon-rs)" d="m30 12-4-2V6h-4l-2-4-4 2-4-2-2 4H6v4l-4 2 2 4-2 4 4 2v4h4l2 4 4-2 4 2 2-4h4v-4l4-2-2-4ZM6 16a9.9 9.9 0 0 1 .842-4H10v8H6.842A9.9 9.9 0 0 1 6 16m10 10a9.98 9.98 0 0 1-7.978-4H16v-2h-2v-2h4c.819.819.297 2.308 1.179 3.37a1.89 1.89 0 0 0 1.46.63h3.34A9.98 9.98 0 0 1 16 26m-2-12v-2h4a1 1 0 0 1 0 2Zm11.158 6H24a2.006 2.006 0 0 1-2-2 2 2 0 0 0-2-2 3 3 0 0 0 3-3q0-.08-.004-.161A3.115 3.115 0 0 0 19.83 10H8.022a9.986 9.986 0 0 1 17.136 10"/>"#
            }
            Self::Toml => {
                r#"<path fill="var(--site-ink-2)" d="M4 6V4h8v2H9v7H7V6z"/><path fill="var(--icon-toml)" d="M4 1v1H2v12h2v1H1V1zm8 0v1h2v12h-2v1h3V1z"/>"#
            }
        }
    }
}

pub fn tree_icon(icon: FileIcon, class: &'static str) -> impl Renderable {
    let svg = format!(
        r#"<svg class="{class}" viewBox="{}" aria-hidden="true" focusable="false">{}</svg>"#,
        icon.view_box(),
        icon.markup(),
    );
    Raw::dangerously_create(svg)
}
