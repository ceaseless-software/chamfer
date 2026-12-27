pub const OG_IMAGE_URL: &str = "https://chamfer.ceaseless.software/og-image.png";

pub const CHAMFER_LOGO_SVG: &str = r#"<svg viewBox="0 0 24 24" width="20" height="20" fill="none" aria-hidden="true"><path d="M5 2H19L22 5V7H2V5Z" fill="currentColor" fill-opacity="0.54"/><path d="M2 17H22V19L19 22H5L2 19Z" fill="currentColor" fill-opacity="0.54"/><path d="M5 2H7V22H5L2 19V5Z" fill="currentColor" fill-opacity="0.54"/><path d="M17 2H19L22 5V19L19 22H17Z" fill="currentColor" fill-opacity="0.54"/></svg>"#;

pub const CHAMFER_FAVICON_HREF: &str = "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none'%3E%3Cstyle%3Epath%7Bfill:%2313161b%7D@media(prefers-color-scheme:dark)%7Bpath%7Bfill:%23ecf0f4%7D%7D%3C/style%3E%3Cpath d='M5 2H19L22 5V7H2V5Z' fill-opacity='0.56'/%3E%3Cpath d='M2 17H22V19L19 22H5L2 19Z' fill-opacity='0.56'/%3E%3Cpath d='M5 2H7V22H5L2 19V5Z' fill-opacity='0.56'/%3E%3Cpath d='M17 2H19L22 5V19L19 22H17Z' fill-opacity='0.56'/%3E%3C/svg%3E";

pub const GITHUB_ICON_SVG: &str = r#"<svg viewBox="0 0 24 24" width="16" height="16" fill="currentColor" aria-hidden="true"><path d="M12 2C6.477 2 2 6.484 2 12.017c0 4.425 2.865 8.18 6.839 9.504.5.092.682-.217.682-.483 0-.237-.008-.868-.013-1.703-2.782.605-3.369-1.343-3.369-1.343-.454-1.158-1.11-1.466-1.11-1.466-.908-.62.069-.608.069-.608 1.003.07 1.53 1.032 1.53 1.032.892 1.53 2.341 1.088 2.91.832.092-.647.35-1.088.636-1.338-2.22-.253-4.555-1.113-4.555-4.951 0-1.093.39-1.988 1.029-2.688-.103-.253-.446-1.272.098-2.65 0 0 .84-.27 2.75 1.026A9.564 9.564 0 0 1 12 6.844a9.59 9.59 0 0 1 2.504.337c1.909-1.296 2.747-1.027 2.747-1.027.546 1.379.202 2.398.1 2.651.64.7 1.028 1.595 1.028 2.688 0 3.848-2.339 4.695-4.566 4.943.359.309.678.92.678 1.855 0 1.338-.012 2.419-.012 2.747 0 .268.18.58.688.482A10.02 10.02 0 0 0 22 12.017C22 6.484 17.522 2 12 2Z"/></svg>"#;

fn escape_attr(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

pub fn social_meta_tags(url: &str, title: &str, description: &str) -> String {
    let url = escape_attr(url);
    let title = escape_attr(title);
    let description = escape_attr(description);
    format!(
        concat!(
            r#"<meta property="og:type" content="website">"#,
            r#"<meta property="og:site_name" content="Chamfer">"#,
            r#"<meta property="og:url" content="{url}">"#,
            r#"<meta property="og:title" content="{title}">"#,
            r#"<meta property="og:description" content="{description}">"#,
            r#"<meta property="og:image" content="{img}">"#,
            r#"<meta property="og:image:type" content="image/png">"#,
            r#"<meta property="og:image:width" content="1200">"#,
            r#"<meta property="og:image:height" content="630">"#,
            r#"<meta property="og:image:alt" content="Chamfer — Zero-Node UI components for Rust servers">"#,
            r#"<meta name="twitter:card" content="summary_large_image">"#,
            r#"<meta name="twitter:title" content="{title}">"#,
            r#"<meta name="twitter:description" content="{description}">"#,
            r#"<meta name="twitter:image" content="{img}">"#,
        ),
        url = url,
        title = title,
        description = description,
        img = OG_IMAGE_URL,
    )
}
