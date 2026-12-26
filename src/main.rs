use axum::{
    extract::Path,
    http::{header, HeaderValue, StatusCode},
    response::{Html, IntoResponse, Response},
    routing::get,
    Router,
};
use css_kit_site::{render_index, SITE_CSS, SITE_CSS_HASH, SITE_JS, SITE_JS_HASH, TOKENS_CSS};
use std::{fs, path::Path as FsPath, time::Instant};
use tower_http::compression::CompressionLayer;

const FONT_REGULAR: &[u8] = include_bytes!("../static/fonts/mona-sans-vf.woff2");
const FONT_ITALIC: &[u8] = include_bytes!("../static/fonts/mona-sans-vf-italic.woff2");
const FONT_MONO: &[u8] = include_bytes!("../static/fonts/mona-sans-mono-vf.woff2");

async fn index() -> Html<String> {
    Html(render_index("/assets"))
}

async fn healthz() -> &'static str {
    "ok"
}

async fn tokens_css() -> Response {
    (
        StatusCode::OK,
        [(
            header::CONTENT_TYPE,
            HeaderValue::from_static("text/css; charset=utf-8"),
        )],
        TOKENS_CSS,
    )
        .into_response()
}

async fn kit_css() -> Response {
    (
        StatusCode::OK,
        [
            (
                header::CONTENT_TYPE,
                HeaderValue::from_static("text/css; charset=utf-8"),
            ),
            (
                header::CACHE_CONTROL,
                HeaderValue::from_static("public, max-age=31536000, immutable"),
            ),
        ],
        SITE_CSS,
    )
        .into_response()
}

async fn kit_js() -> Response {
    (
        StatusCode::OK,
        [
            (
                header::CONTENT_TYPE,
                HeaderValue::from_static("application/javascript; charset=utf-8"),
            ),
            (
                header::CACHE_CONTROL,
                HeaderValue::from_static("public, max-age=31536000, immutable"),
            ),
        ],
        SITE_JS,
    )
        .into_response()
}

async fn font_file(Path(name): Path<String>) -> Response {
    let bytes = match name.as_str() {
        "mona-sans-vf.woff2" => FONT_REGULAR,
        "mona-sans-vf-italic.woff2" => FONT_ITALIC,
        "mona-sans-mono-vf.woff2" => FONT_MONO,
        _ => return StatusCode::NOT_FOUND.into_response(),
    };
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, HeaderValue::from_static("font/woff2")),
            (
                header::CACHE_CONTROL,
                HeaderValue::from_static("public, max-age=31536000, immutable"),
            ),
        ],
        bytes,
    )
        .into_response()
}

fn export_static(out_dir: &FsPath) -> Result<(), String> {
    let start = Instant::now();
    let fonts_dir = out_dir.join("fonts");
    fs::create_dir_all(&fonts_dir).map_err(|e| format!("create dir: {e}"))?;

    let html = render_index(".");
    let css_name = format!("kit.{SITE_CSS_HASH}.css");
    let js_name = format!("kit.{SITE_JS_HASH}.js");

    fs::write(out_dir.join("index.html"), html.as_bytes()).map_err(|e| e.to_string())?;
    fs::write(out_dir.join("tokens.css"), TOKENS_CSS.as_bytes()).map_err(|e| e.to_string())?;
    fs::write(out_dir.join(&css_name), SITE_CSS.as_bytes()).map_err(|e| e.to_string())?;
    fs::write(out_dir.join(&js_name), SITE_JS.as_bytes()).map_err(|e| e.to_string())?;
    fs::write(fonts_dir.join("mona-sans-vf.woff2"), FONT_REGULAR).map_err(|e| e.to_string())?;
    fs::write(fonts_dir.join("mona-sans-vf-italic.woff2"), FONT_ITALIC)
        .map_err(|e| e.to_string())?;
    fs::write(fonts_dir.join("mona-sans-mono-vf.woff2"), FONT_MONO).map_err(|e| e.to_string())?;

    println!(
        "Exported static site to {} in {} ms\n  index.html: {} B\n  tokens.css: {} B\n  {css_name}: {} B\n  {js_name}: {} B",
        out_dir.display(),
        start.elapsed().as_millis(),
        html.len(),
        TOKENS_CSS.len(),
        SITE_CSS.len(),
        SITE_JS.len(),
    );
    Ok(())
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("export") => {
            let dir = args.get(1).map(String::as_str).unwrap_or("dist");
            if let Err(err) = export_static(FsPath::new(dir)) {
                eprintln!("export error: {err}");
                std::process::exit(1);
            }
        }
        Some("serve") | None => {
            let bind = if let Some(pos) = args.iter().position(|a| a == "--bind") {
                args.get(pos + 1)
                    .map(String::as_str)
                    .unwrap_or("127.0.0.1:8796")
            } else {
                "127.0.0.1:8796"
            };
            let css_route = format!("/assets/kit.{SITE_CSS_HASH}.css");
            let js_route = format!("/assets/kit.{SITE_JS_HASH}.js");

            let app = Router::new()
                .route("/", get(index))
                .route("/healthz", get(healthz))
                .route("/assets/tokens.css", get(tokens_css))
                .route(&css_route, get(kit_css))
                .route(&js_route, get(kit_js))
                .route("/assets/fonts/{name}", get(font_file))
                .layer(CompressionLayer::new());

            let listener = tokio::net::TcpListener::bind(bind)
                .await
                .unwrap_or_else(|e| panic!("failed to bind {bind}: {e}"));
            println!("css-kit-site listening on http://{bind}");
            axum::serve(listener, app)
                .with_graceful_shutdown(async {
                    let _ = tokio::signal::ctrl_c().await;
                })
                .await
                .expect("server error");
        }
        Some(other) => {
            eprintln!("Usage: css-kit-site [serve [--bind ADDR] | export [DIR]] (got: {other})");
            std::process::exit(2);
        }
    }
}
