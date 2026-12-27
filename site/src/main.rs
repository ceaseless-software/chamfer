use axum::{
    extract::{Path, State},
    http::{header, HeaderValue, StatusCode},
    response::{Html, IntoResponse, Response},
    routing::get,
    Router,
};
use chamfer::{compile_styles, CompileConfig};
use chamfer_site::{
    combined_js, combined_js_hash, guide_slugs, primitives_slugs, render_guide_route,
    render_guides, render_index, render_llms_txt, render_primitives, render_primitives_route,
    KIT_CSS, KIT_CSS_HASH, OG_IMAGE_PNG, SITE_CSS, SITE_CSS_HASH, THEME_INIT_JS, TOKENS_CSS,
};
use std::{
    fs,
    path::{Path as FsPath, PathBuf},
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc, RwLock,
    },
    time::{Duration, Instant, SystemTime},
};
use tower_http::compression::CompressionLayer;

const FONT_REGULAR: &[u8] = include_bytes!("../static/fonts/mona-sans-vf.woff2");
const FONT_ITALIC: &[u8] = include_bytes!("../static/fonts/mona-sans-vf-italic.woff2");
const FONT_MONO: &[u8] = include_bytes!("../static/fonts/mona-sans-mono-vf.woff2");

const DEV_RELOAD_SCRIPT: &str = r#"<script>
(() => {
  let curBoot = null;
  let curCss = null;
  setInterval(async () => {
    try {
      const r = await fetch('/dev/version', { cache: 'no-store' });
      if (!r.ok) return;
      const next = (await r.text()).trim();
      const [boot, cssVer] = next.split(':');
      if (!boot || !cssVer) return;
      if (curBoot === null) {
        curBoot = boot;
        curCss = cssVer;
        return;
      }
      if (boot !== curBoot) {
        location.reload();
        return;
      }
      if (cssVer !== curCss) {
        curCss = cssVer;
        for (const link of document.querySelectorAll('link[rel="stylesheet"]')) {
          const url = new URL(link.href, location.href);
          url.searchParams.set('v', cssVer);
          link.href = url.toString();
        }
      }
    } catch {}
  }, 600);
})();
</script>"#;

struct DevAssets {
    boot_id: String,
    tokens_css: String,
    site_css: String,
    kit_css: String,
    version: AtomicU64,
}

#[derive(Clone)]
struct AppState {
    dev: Option<Arc<RwLock<DevAssets>>>,
}

fn max_mtime(dir: &FsPath, latest: &mut SystemTime) {
    if let Ok(meta) = fs::metadata(dir) {
        if meta.is_file() {
            if let Ok(m) = meta.modified() {
                if m > *latest {
                    *latest = m;
                }
            }
            return;
        }
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            max_mtime(&path, latest);
        } else if path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.ends_with(".module.css") || n == "tokens.css")
        {
            if let Ok(m) = fs::metadata(&path).and_then(|meta| meta.modified()) {
                if m > *latest {
                    *latest = m;
                }
            }
        }
    }
}

fn spawn_dev_watcher(dev_assets: Arc<RwLock<DevAssets>>) {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let src_dir = manifest_dir.join("src");
    let kit_dir = manifest_dir.join("kit");
    let tokens_path = manifest_dir.join("static/tokens.css");
    let tmp_dir = std::env::temp_dir().join(format!("chamfer-site-dev-{}", std::process::id()));

    tokio::spawn(async move {
        let mut last = SystemTime::UNIX_EPOCH;
        max_mtime(&src_dir, &mut last);
        max_mtime(&kit_dir, &mut last);
        max_mtime(&tokens_path, &mut last);

        let mut tick = tokio::time::interval(Duration::from_millis(400));
        loop {
            tick.tick().await;
            let mut current = SystemTime::UNIX_EPOCH;
            max_mtime(&src_dir, &mut current);
            max_mtime(&kit_dir, &mut current);
            max_mtime(&tokens_path, &mut current);
            if current <= last {
                continue;
            }
            last = current;

            let site_cfg = CompileConfig {
                src_dir: src_dir.clone(),
                token_css_files: vec![tokens_path.clone()],
                out_css_path: tmp_dir.join("dev.bundle.css"),
                out_hash_path: tmp_dir.join("dev.bundle.hash"),
                out_rs_path: tmp_dir.join("dev.styles.rs"),
                out_tokens_rs_path: None,
                layer_name: Some("chamfer_site".into()),
                targets: chamfer::modern_targets(),
                max_css_bytes: Some(64 * 1024),
                exclude_dirs: Vec::new(),
                require_paired_rs: true,
                emit_cargo_directives: false,
            };

            let kit_cfg = CompileConfig {
                src_dir: kit_dir.clone(),
                token_css_files: vec![tokens_path.clone()],
                out_css_path: tmp_dir.join("dev.kit.bundle.css"),
                out_hash_path: tmp_dir.join("dev.kit.bundle.hash"),
                out_rs_path: tmp_dir.join("dev.kit_styles.rs"),
                out_tokens_rs_path: None,
                layer_name: Some("chamfer_kit".into()),
                targets: chamfer::modern_targets(),
                max_css_bytes: Some(56 * 1024),
                exclude_dirs: Vec::new(),
                require_paired_rs: true,
                emit_cargo_directives: false,
            };

            match (
                fs::read_to_string(&tokens_path),
                compile_styles(&site_cfg),
                compile_styles(&kit_cfg),
            ) {
                (Ok(tokens_css), Ok(site_out), Ok(kit_out)) => {
                    if let Ok(mut guard) = dev_assets.write() {
                        guard.tokens_css = tokens_css;
                        guard.site_css = site_out.css;
                        guard.kit_css = kit_out.css;
                        let v = guard.version.fetch_add(1, Ordering::Relaxed) + 1;
                        println!(
                            "dev reload: CSS updated (v{v}, {} ms)",
                            site_out.elapsed_ms + kit_out.elapsed_ms
                        );
                    }
                }
                (_, Err(errs), _) | (_, _, Err(errs)) => {
                    eprintln!("dev reload error:\n{}", errs.join("\n"));
                }
                (Err(e), _, _) => {
                    eprintln!("dev reload tokens error: {e}");
                }
            }
        }
    });
}

async fn index(State(state): State<AppState>) -> Response {
    let mut html = render_index("/assets");
    let cache = if state.dev.is_some() {
        html = html.replace("</body>", &format!("{DEV_RELOAD_SCRIPT}</body>"));
        "no-store"
    } else {
        "no-cache"
    };
    (
        StatusCode::OK,
        [(header::CACHE_CONTROL, HeaderValue::from_static(cache))],
        Html(html),
    )
        .into_response()
}

async fn primitives_index(State(state): State<AppState>) -> Response {
    let mut html = render_primitives("/assets");
    let cache = if state.dev.is_some() {
        html = html.replace("</body>", &format!("{DEV_RELOAD_SCRIPT}</body>"));
        "no-store"
    } else {
        "no-cache"
    };
    (
        StatusCode::OK,
        [(header::CACHE_CONTROL, HeaderValue::from_static(cache))],
        Html(html),
    )
        .into_response()
}

async fn primitives_detail(State(state): State<AppState>, Path(slug): Path<String>) -> Response {
    let Some(mut html) = render_primitives_route(&slug, "/assets") else {
        return (StatusCode::NOT_FOUND, "Not found").into_response();
    };
    let cache = if state.dev.is_some() {
        html = html.replace("</body>", &format!("{DEV_RELOAD_SCRIPT}</body>"));
        "no-store"
    } else {
        "no-cache"
    };
    (
        StatusCode::OK,
        [(header::CACHE_CONTROL, HeaderValue::from_static(cache))],
        Html(html),
    )
        .into_response()
}

async fn guides_index(State(state): State<AppState>) -> Response {
    let mut html = render_guides("/assets");
    let cache = if state.dev.is_some() {
        html = html.replace("</body>", &format!("{DEV_RELOAD_SCRIPT}</body>"));
        "no-store"
    } else {
        "no-cache"
    };
    (
        StatusCode::OK,
        [(header::CACHE_CONTROL, HeaderValue::from_static(cache))],
        Html(html),
    )
        .into_response()
}

async fn guides_detail(State(state): State<AppState>, Path(slug): Path<String>) -> Response {
    let Some(mut html) = render_guide_route(&slug, "/assets") else {
        return (StatusCode::NOT_FOUND, "Not found").into_response();
    };
    let cache = if state.dev.is_some() {
        html = html.replace("</body>", &format!("{DEV_RELOAD_SCRIPT}</body>"));
        "no-store"
    } else {
        "no-cache"
    };
    (
        StatusCode::OK,
        [(header::CACHE_CONTROL, HeaderValue::from_static(cache))],
        Html(html),
    )
        .into_response()
}

async fn dev_version(State(state): State<AppState>) -> Response {
    if let Some(dev) = &state.dev {
        if let Ok(guard) = dev.read() {
            return (
                StatusCode::OK,
                [(header::CACHE_CONTROL, HeaderValue::from_static("no-store"))],
                format!(
                    "{}:{}",
                    guard.boot_id,
                    guard.version.load(Ordering::Relaxed)
                ),
            )
                .into_response();
        }
    }
    StatusCode::NOT_FOUND.into_response()
}

async fn healthz() -> &'static str {
    "ok"
}

async fn tokens_css(State(state): State<AppState>) -> Response {
    let (body, cache) = if let Some(dev) = &state.dev {
        let css = dev
            .read()
            .map(|g| g.tokens_css.clone())
            .unwrap_or_else(|_| TOKENS_CSS.to_string());
        (css, "no-store")
    } else {
        (TOKENS_CSS.to_string(), "public, no-cache")
    };
    (
        StatusCode::OK,
        [
            (
                header::CONTENT_TYPE,
                HeaderValue::from_static("text/css; charset=utf-8"),
            ),
            (header::CACHE_CONTROL, HeaderValue::from_static(cache)),
        ],
        body,
    )
        .into_response()
}

async fn site_css(State(state): State<AppState>) -> Response {
    let (body, cache) = if let Some(dev) = &state.dev {
        let css = dev
            .read()
            .map(|g| g.site_css.clone())
            .unwrap_or_else(|_| SITE_CSS.to_string());
        (css, "no-store")
    } else {
        (SITE_CSS.to_string(), "public, max-age=31536000, immutable")
    };
    (
        StatusCode::OK,
        [
            (
                header::CONTENT_TYPE,
                HeaderValue::from_static("text/css; charset=utf-8"),
            ),
            (header::CACHE_CONTROL, HeaderValue::from_static(cache)),
        ],
        body,
    )
        .into_response()
}

async fn kit_css(State(state): State<AppState>) -> Response {
    let (body, cache) = if let Some(dev) = &state.dev {
        let css = dev
            .read()
            .map(|g| g.kit_css.clone())
            .unwrap_or_else(|_| KIT_CSS.to_string());
        (css, "no-store")
    } else {
        (KIT_CSS.to_string(), "public, max-age=31536000, immutable")
    };
    (
        StatusCode::OK,
        [
            (
                header::CONTENT_TYPE,
                HeaderValue::from_static("text/css; charset=utf-8"),
            ),
            (header::CACHE_CONTROL, HeaderValue::from_static(cache)),
        ],
        body,
    )
        .into_response()
}

async fn theme_init_js(State(state): State<AppState>) -> Response {
    let cache = if state.dev.is_some() {
        "no-store"
    } else {
        "public, no-cache"
    };
    (
        StatusCode::OK,
        [
            (
                header::CONTENT_TYPE,
                HeaderValue::from_static("application/javascript; charset=utf-8"),
            ),
            (header::CACHE_CONTROL, HeaderValue::from_static(cache)),
        ],
        THEME_INIT_JS,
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
        combined_js(),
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
    let prim_html = render_primitives("..");
    let js = combined_js();
    let js_hash = combined_js_hash();
    let css_name = format!("chamfer.{SITE_CSS_HASH}.css");
    let kit_css_name = format!("kit.{KIT_CSS_HASH}.css");
    let js_name = format!("chamfer.{js_hash}.js");

    fs::create_dir_all(out_dir.join("primitives"))
        .map_err(|e| format!("create primitives: {e}"))?;
    fs::write(out_dir.join("index.html"), html.as_bytes()).map_err(|e| e.to_string())?;
    fs::write(out_dir.join("llms.txt"), render_llms_txt().as_bytes()).map_err(|e| e.to_string())?;
    fs::write(
        out_dir.join("_headers"),
        "/*\n  X-Content-Type-Options: nosniff\n  Referrer-Policy: strict-origin-when-cross-origin\n  Content-Security-Policy: default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; font-src 'self'; object-src 'none'; base-uri 'self'; frame-ancestors 'none'\n\n/og-image.png\n  Cache-Control: public, max-age=86400\n\n/chamfer.*.css\n  Cache-Control: public, max-age=31536000, immutable\n\n/kit.*.css\n  Cache-Control: public, max-age=31536000, immutable\n\n/chamfer.*.js\n  Cache-Control: public, max-age=31536000, immutable\n\n/fonts/*\n  Cache-Control: public, max-age=31536000, immutable\n",
    )
    .map_err(|e| e.to_string())?;
    fs::write(out_dir.join("og-image.png"), OG_IMAGE_PNG).map_err(|e| e.to_string())?;
    fs::write(out_dir.join("primitives/index.html"), prim_html.as_bytes())
        .map_err(|e| e.to_string())?;
    fs::write(out_dir.join("tokens.css"), TOKENS_CSS.as_bytes()).map_err(|e| e.to_string())?;
    fs::write(out_dir.join("theme-init.js"), THEME_INIT_JS.as_bytes())
        .map_err(|e| e.to_string())?;
    fs::write(out_dir.join(&css_name), SITE_CSS.as_bytes()).map_err(|e| e.to_string())?;
    fs::write(out_dir.join(&kit_css_name), KIT_CSS.as_bytes()).map_err(|e| e.to_string())?;
    fs::write(out_dir.join(&js_name), js.as_bytes()).map_err(|e| e.to_string())?;
    fs::write(fonts_dir.join("mona-sans-vf.woff2"), FONT_REGULAR).map_err(|e| e.to_string())?;
    fs::write(fonts_dir.join("mona-sans-vf-italic.woff2"), FONT_ITALIC)
        .map_err(|e| e.to_string())?;
    fs::write(fonts_dir.join("mona-sans-mono-vf.woff2"), FONT_MONO).map_err(|e| e.to_string())?;

    let slugs = primitives_slugs();
    for slug in &slugs {
        let Some(page_html) = render_primitives_route(slug, "../..") else {
            return Err(format!("failed to render primitive route {slug}"));
        };
        let dir = out_dir.join("primitives").join(slug);
        fs::create_dir_all(&dir).map_err(|e| format!("create primitives/{slug}: {e}"))?;
        fs::write(dir.join("index.html"), page_html.as_bytes()).map_err(|e| e.to_string())?;
    }

    let guides_html = render_guides("..");
    fs::create_dir_all(out_dir.join("guides")).map_err(|e| format!("create guides: {e}"))?;
    fs::write(out_dir.join("guides/index.html"), guides_html.as_bytes())
        .map_err(|e| e.to_string())?;
    let g_slugs = guide_slugs();
    for slug in &g_slugs {
        let Some(page_html) = render_guide_route(slug, "../..") else {
            return Err(format!("failed to render guide route {slug}"));
        };
        let dir = out_dir.join("guides").join(slug);
        fs::create_dir_all(&dir).map_err(|e| format!("create guides/{slug}: {e}"))?;
        fs::write(dir.join("index.html"), page_html.as_bytes()).map_err(|e| e.to_string())?;
    }

    println!(
        "Exported static site to {} in {} ms\n  index.html: {} B\n  primitives/index.html: {} B (+ {} sub-pages)\n  guides/index.html: {} B (+ {} sub-pages)\n  og-image.png: {} B\n  tokens.css: {} B\n  {css_name}: {} B\n  {kit_css_name}: {} B\n  {js_name}: {} B",
        out_dir.display(),
        start.elapsed().as_millis(),
        html.len(),
        prim_html.len(),
        slugs.len(),
        guides_html.len(),
        g_slugs.len(),
        OG_IMAGE_PNG.len(),
        TOKENS_CSS.len(),
        SITE_CSS.len(),
        KIT_CSS.len(),
        js.len(),
    );
    Ok(())
}

async fn og_image() -> Response {
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, HeaderValue::from_static("image/png")),
            (
                header::CACHE_CONTROL,
                HeaderValue::from_static("public, max-age=86400"),
            ),
        ],
        OG_IMAGE_PNG,
    )
        .into_response()
}

async fn llms_txt() -> Response {
    (
        StatusCode::OK,
        [(
            header::CONTENT_TYPE,
            HeaderValue::from_static("text/plain; charset=utf-8"),
        )],
        render_llms_txt(),
    )
        .into_response()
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
            let dev_mode = args.iter().any(|a| a == "--dev");
            let bind = if let Some(pos) = args.iter().position(|a| a == "--bind") {
                args.get(pos + 1)
                    .map(String::as_str)
                    .unwrap_or("127.0.0.1:8796")
            } else {
                "127.0.0.1:8796"
            };
            let js_hash = combined_js_hash();
            let css_route = format!("/assets/chamfer.{SITE_CSS_HASH}.css");
            let kit_css_route = format!("/assets/kit.{KIT_CSS_HASH}.css");
            let js_route = format!("/assets/chamfer.{js_hash}.js");

            let dev = if dev_mode {
                let nanos = SystemTime::now()
                    .duration_since(SystemTime::UNIX_EPOCH)
                    .map(|d| d.as_nanos())
                    .unwrap_or(0);
                let assets = Arc::new(RwLock::new(DevAssets {
                    boot_id: format!("{nanos}-{}", std::process::id()),
                    tokens_css: TOKENS_CSS.to_string(),
                    site_css: SITE_CSS.to_string(),
                    kit_css: KIT_CSS.to_string(),
                    version: AtomicU64::new(1),
                }));
                spawn_dev_watcher(Arc::clone(&assets));
                Some(assets)
            } else {
                None
            };

            let state = AppState { dev };

            let app = Router::new()
                .route("/", get(index))
                .route("/primitives", get(primitives_index))
                .route("/primitives/", get(primitives_index))
                .route("/primitives/{slug}", get(primitives_detail))
                .route("/primitives/{slug}/", get(primitives_detail))
                .route("/guides", get(guides_index))
                .route("/guides/", get(guides_index))
                .route("/guides/{slug}", get(guides_detail))
                .route("/guides/{slug}/", get(guides_detail))
                .route("/healthz", get(healthz))
                .route("/llms.txt", get(llms_txt))
                .route("/og-image.png", get(og_image))
                .route("/dev/version", get(dev_version))
                .route("/assets/tokens.css", get(tokens_css))
                .route("/assets/theme-init.js", get(theme_init_js))
                .route(&css_route, get(site_css))
                .route(&kit_css_route, get(kit_css))
                .route(&js_route, get(kit_js))
                .route("/assets/fonts/{name}", get(font_file))
                .layer(CompressionLayer::new())
                .with_state(state);

            let listener = tokio::net::TcpListener::bind(bind)
                .await
                .unwrap_or_else(|e| panic!("failed to bind {bind}: {e}"));
            if dev_mode {
                println!("chamfer-site listening on http://{bind} (live CSS hot-swap enabled)");
            } else {
                println!("chamfer-site listening on http://{bind}");
            }
            axum::serve(listener, app)
                .with_graceful_shutdown(async {
                    let _ = tokio::signal::ctrl_c().await;
                })
                .await
                .expect("server error");
        }
        Some(other) => {
            eprintln!(
                "Usage: chamfer-site [serve [--dev] [--bind ADDR] | export [DIR]] (got: {other})"
            );
            std::process::exit(2);
        }
    }
}
