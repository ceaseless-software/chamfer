use axum::{
    extract::{Form as AxumForm, Query, State},
    http::{header, HeaderValue, StatusCode},
    response::{Html, IntoResponse, Redirect, Response},
    routing::{get, post},
    Router,
};
use chamfer_ui::{
    AlertDialog, Button, ButtonKind, DataTable, Field, Form, FormEnctype, FormErrors, FormMethod,
    FormSummary, Input, SortDir, TableColumn, TableRow, CLIENT_JS, CLIENT_JS_HASH,
};
use hypertext::prelude::*;
use serde::Deserialize;
use std::sync::{Arc, RwLock};

#[allow(dead_code)]
mod styles {
    include!(concat!(env!("OUT_DIR"), "/styles.rs"));
}

use styles::app as s;

pub const TOKENS_CSS: &str = include_str!("../static/tokens.css");
pub const APP_CSS: &str = include_str!(concat!(env!("OUT_DIR"), "/app.bundle.css"));
pub const APP_CSS_HASH: &str = include_str!(concat!(env!("OUT_DIR"), "/app.bundle.hash"));

#[derive(Debug, Clone)]
pub struct Member {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub role: String,
}

#[derive(Clone)]
pub struct AppState {
    pub members: Arc<RwLock<Vec<Member>>>,
    next_id: Arc<RwLock<u64>>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            members: Arc::new(RwLock::new(vec![
                Member {
                    id: 1,
                    name: "Ada Lovelace".into(),
                    email: "ada@example.com".into(),
                    role: "Owner".into(),
                },
                Member {
                    id: 2,
                    name: "Grace Hopper".into(),
                    email: "grace@example.com".into(),
                    role: "Admin".into(),
                },
                Member {
                    id: 3,
                    name: "Ken Thompson".into(),
                    email: "ken@example.com".into(),
                    role: "Maintainer".into(),
                },
            ])),
            next_id: Arc::new(RwLock::new(4)),
        }
    }
}

#[derive(Debug, Default, Deserialize)]
pub struct ListQuery {
    pub q: Option<String>,
    pub sort: Option<String>,
    pub dir: Option<String>,
}

#[derive(Debug, Default, Clone, Deserialize, garde::Validate)]
pub struct CreateMemberForm {
    #[garde(length(min = 2, max = 80))]
    pub name: String,
    #[garde(email)]
    pub email: String,
    #[garde(length(min = 2, max = 40))]
    pub role: String,
}

fn next_sort_href(col: &str, current_sort: &str, current_dir: SortDir, q: &str) -> String {
    let next = if current_sort == col && current_dir == SortDir::Asc {
        SortDir::Desc
    } else {
        SortDir::Asc
    };
    if q.is_empty() {
        format!("/?sort={col}&dir={}", next.as_param())
    } else {
        format!("/?q={q}&sort={col}&dir={}", next.as_param())
    }
}

fn render_page(
    state: &AppState,
    query: &ListQuery,
    draft: &CreateMemberForm,
    errors: &FormErrors,
) -> String {
    let q = query.q.as_deref().unwrap_or("").trim();
    let sort = query.sort.as_deref().unwrap_or("name");
    let dir = if query.dir.as_deref() == Some("desc") {
        SortDir::Desc
    } else {
        SortDir::Asc
    };

    let mut items: Vec<Member> = state
        .members
        .read()
        .unwrap()
        .iter()
        .filter(|m| {
            q.is_empty()
                || m.name
                    .to_ascii_lowercase()
                    .contains(&q.to_ascii_lowercase())
                || m.email
                    .to_ascii_lowercase()
                    .contains(&q.to_ascii_lowercase())
                || m.role
                    .to_ascii_lowercase()
                    .contains(&q.to_ascii_lowercase())
        })
        .cloned()
        .collect();

    items.sort_by(|a, b| {
        let ord = match sort {
            "role" => a.role.cmp(&b.role),
            _ => a.name.cmp(&b.name),
        };
        if dir == SortDir::Desc {
            ord.reverse()
        } else {
            ord
        }
    });

    let rows: Vec<TableRow> = items
        .into_iter()
        .map(|m| TableRow {
            id: m.id.to_string(),
            cells: vec![
                rsx! { (m.name.as_str()) }.render(),
                rsx! { (m.email.as_str()) }.render(),
                rsx! { (m.role.as_str()) }.render(),
            ],
            selected: false,
            row_class: Some(s::TR_SELECTED.into()),
        })
        .collect();

    let columns = vec![
        TableColumn {
            key: "name".into(),
            label: "Name".into(),
            sortable: true,
            sort_href: Some(next_sort_href("name", sort, dir, q)),
            sort_dir: (sort == "name").then_some(dir),
            header_class: None,
            sort_link_class: None,
        },
        TableColumn {
            key: "email".into(),
            label: "Email".into(),
            sortable: false,
            sort_href: None,
            sort_dir: None,
            header_class: None,
            sort_link_class: None,
        },
        TableColumn {
            key: "role".into(),
            label: "Role".into(),
            sortable: true,
            sort_href: Some(next_sort_href("role", sort, dir, q)),
            sort_dir: (sort == "role").then_some(dir),
            header_class: None,
            sort_link_class: None,
        },
    ];

    let table = DataTable {
        id: "members-table".into(),
        caption: "Team members".into(),
        columns,
        rows,
        selectable: true,
        sticky_header: true,
        empty_text: "No matching members.".into(),
        selection_input_name: "ids".into(),
        root_class: None,
        bulk_bar_class: Some(s::BULK_BAR.into()),
        wrap_class: Some(s::TABLE_WRAP.into()),
        table_class: Some(s::TABLE.into()),
        thead_class: Some(s::THEAD.into()),
        th_class: Some(s::TH.into()),
        tr_class: None,
        td_class: Some(s::TD.into()),
        empty_class: Some(s::TD.into()),
        checkbox_class: None,
        bulk_actions: rsx! {
            <button type="button" data-open-dialog="confirm-bulk-delete">"Delete selected"</button>
        },
    };

    let css_href = format!("/assets/app.{APP_CSS_HASH}.css");
    let js_href = format!("/assets/ui.{CLIENT_JS_HASH}.js");

    rsx! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8" />
                <meta name="viewport" content="width=device-width, initial-scale=1" />
                <title>"Chamfer CRUD Starter"</title>
                <link rel="stylesheet" href="/assets/tokens.css" />
                <link rel="stylesheet" href=(css_href) />
                <script src=(js_href) defer></script>
            </head>
            <body class=(s::PAGE)>
                <main class=(s::MAIN)>
                    <h1>"Team Members"</h1>
                    <section class=(s::CARD)>
                        <h2>"Directory"</h2>
                        <form method="get" action="/" class=(s::ROW)>
                            <input type="search" name="q" value=(q) placeholder="Filter members..." class=(s::INPUT) />
                            <input type="hidden" name="sort" value=(sort) />
                            <input type="hidden" name="dir" value=(dir.as_param()) />
                            <button type="submit" class=(s::BTN)>"Filter"</button>
                        </form>
                        <form method="post" action="/members/bulk-delete">
                            (&table)
                            (AlertDialog {
                                id: "confirm-bulk-delete".into(),
                                title: "Delete selected members?".into(),
                                description: Some("This removes the checked rows from memory.".into()),
                                close_on_escape: true,
                                dialog_class: Some(s::CARD.into()),
                                title_class: None,
                                description_class: Some(s::HINT.into()),
                                body_class: Some(s::ROW.into()),
                                children: rsx! {
                                    <button type="button" data-alert-cancel>"Cancel"</button>
                                    <button type="submit" class=(s::BTN)>"Confirm delete"</button>
                                },
                            })
                        </form>
                    </section>

                    <section class=(s::CARD)>
                        <h2>"Add Member"</h2>
                        (FormSummary {
                            title: format!("Fix {} validation error(s)", errors.field_count()),
                            errors,
                            id_prefix: Some("member-".into()),
                            root_class: Some(s::SUMMARY.into()),
                            title_class: None,
                            list_class: None,
                            link_class: None,
                        })
                        (Form {
                            action: Some("/members".into()),
                            method: FormMethod::Post,
                            enctype: FormEnctype::UrlEncoded,
                            novalidate: false,
                            client_validate: true,
                            focus_first_error: !errors.is_empty(),
                            class: Some(s::CARD.into()),
                            children: rsx! {
                                (Field {
                                    id: "member-name".into(),
                                    label: "Name".into(),
                                    hint: Some("At least 2 characters.".into()),
                                    error: errors.first("name").map(str::to_string),
                                    required: true,
                                    disabled: false,
                                    root_class: Some(s::FIELD.into()),
                                    label_class: Some(s::LABEL.into()),
                                    hint_class: Some(s::HINT.into()),
                                    error_class: Some(s::ERROR.into()),
                                    control: Input {
                                        id: "member-name".into(),
                                        name: "name".into(),
                                        input_type: Some("text".into()),
                                        value: Some(draft.name.clone()),
                                        placeholder: Some("Ada Lovelace".into()),
                                        autocomplete: Some("name".into()),
                                        aria_describedby: Some("member-name-hint member-name-error".into()),
                                        disabled: false,
                                        readonly: false,
                                        required: true,
                                        invalid: errors.first("name").is_some(),
                                        class: Some(s::INPUT.into()),
                                    },
                                })
                                (Field {
                                    id: "member-email".into(),
                                    label: "Email".into(),
                                    hint: None,
                                    error: errors.first("email").map(str::to_string),
                                    required: true,
                                    disabled: false,
                                    root_class: Some(s::FIELD.into()),
                                    label_class: Some(s::LABEL.into()),
                                    hint_class: Some(s::HINT.into()),
                                    error_class: Some(s::ERROR.into()),
                                    control: Input {
                                        id: "member-email".into(),
                                        name: "email".into(),
                                        input_type: Some("email".into()),
                                        value: Some(draft.email.clone()),
                                        placeholder: Some("ada@example.com".into()),
                                        autocomplete: Some("email".into()),
                                        aria_describedby: Some("member-email-error".into()),
                                        disabled: false,
                                        readonly: false,
                                        required: true,
                                        invalid: errors.first("email").is_some(),
                                        class: Some(s::INPUT.into()),
                                    },
                                })
                                (Field {
                                    id: "member-role".into(),
                                    label: "Role".into(),
                                    hint: None,
                                    error: errors.first("role").map(str::to_string),
                                    required: true,
                                    disabled: false,
                                    root_class: Some(s::FIELD.into()),
                                    label_class: Some(s::LABEL.into()),
                                    hint_class: Some(s::HINT.into()),
                                    error_class: Some(s::ERROR.into()),
                                    control: Input {
                                        id: "member-role".into(),
                                        name: "role".into(),
                                        input_type: Some("text".into()),
                                        value: Some(draft.role.clone()),
                                        placeholder: Some("Engineer".into()),
                                        autocomplete: None,
                                        aria_describedby: Some("member-role-error".into()),
                                        disabled: false,
                                        readonly: false,
                                        required: true,
                                        invalid: errors.first("role").is_some(),
                                        class: Some(s::INPUT.into()),
                                    },
                                })
                                (Button {
                                    kind: ButtonKind::Submit,
                                    href: None,
                                    variant: Some("primary".into()),
                                    size: None,
                                    disabled: false,
                                    loading: false,
                                    aria_label: None,
                                    class: Some(s::BTN.into()),
                                    children: "Add member",
                                })
                            },
                        })
                    </section>
                </main>
            </body>
        </html>
    }
    .render()
    .into_inner()
}

async fn list_members(State(state): State<AppState>, Query(query): Query<ListQuery>) -> Response {
    Html(render_page(
        &state,
        &query,
        &CreateMemberForm::default(),
        &FormErrors::new(),
    ))
    .into_response()
}

async fn create_member(
    State(state): State<AppState>,
    AxumForm(form): AxumForm<CreateMemberForm>,
) -> Response {
    if let Err(report) = garde::Validate::validate(&form) {
        let errors = FormErrors::from(&report);
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Html(render_page(&state, &ListQuery::default(), &form, &errors)),
        )
            .into_response();
    }
    let id = {
        let mut next = state.next_id.write().unwrap();
        let cur = *next;
        *next += 1;
        cur
    };
    state.members.write().unwrap().push(Member {
        id,
        name: form.name,
        email: form.email,
        role: form.role,
    });
    Redirect::to("/").into_response()
}

async fn bulk_delete(State(state): State<AppState>, body: String) -> Response {
    let ids: Vec<u64> = body
        .split('&')
        .filter_map(|pair| pair.strip_prefix("ids="))
        .filter_map(|raw| raw.parse::<u64>().ok())
        .collect();
    state
        .members
        .write()
        .unwrap()
        .retain(|m| !ids.contains(&m.id));
    Redirect::to("/").into_response()
}

pub fn app(state: AppState) -> Router {
    let css_route = format!("/assets/app.{APP_CSS_HASH}.css");
    let js_route = format!("/assets/ui.{CLIENT_JS_HASH}.js");
    Router::new()
        .route("/", get(list_members))
        .route("/members", post(create_member))
        .route("/members/bulk-delete", post(bulk_delete))
        .route(
            "/assets/tokens.css",
            get(|| async {
                (
                    [(header::CONTENT_TYPE, HeaderValue::from_static("text/css"))],
                    TOKENS_CSS,
                )
            }),
        )
        .route(
            &css_route,
            get(|| async {
                (
                    [(header::CONTENT_TYPE, HeaderValue::from_static("text/css"))],
                    APP_CSS,
                )
            }),
        )
        .route(
            &js_route,
            get(|| async {
                (
                    [(
                        header::CONTENT_TYPE,
                        HeaderValue::from_static("text/javascript"),
                    )],
                    CLIENT_JS,
                )
            }),
        )
        .with_state(state)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{body::Body, http::Request};
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    #[test]
    fn tree_shaken_js_includes_only_selected_primitives() {
        assert!(CLIENT_JS.contains("customElements.define('ch-data-table'"));
        assert!(CLIENT_JS.contains("customElements.define('ch-form'"));
        assert!(CLIENT_JS.contains("customElements.define('ch-alert-dialog'"));
        if std::env::var_os("CRUD_STARTER_ISOLATED").is_some() {
            assert!(
                CLIENT_JS.len() < 20_000,
                "expected selective JS bundle < 20 KB, got {} B",
                CLIENT_JS.len()
            );
            assert!(!CLIENT_JS.contains("customElements.define('ch-slider'"));
            assert!(!CLIENT_JS.contains("customElements.define('ch-tabs'"));
        }
    }

    #[tokio::test]
    async fn sort_and_422_validation_and_create_work() {
        let router = app(AppState::default());

        let resp = router
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/?sort=name&dir=desc")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let body = String::from_utf8(
            resp.into_body()
                .collect()
                .await
                .unwrap()
                .to_bytes()
                .to_vec(),
        )
        .unwrap();
        assert!(body.contains("aria-sort=\"descending\""));
        assert!(body.find("Ken Thompson").unwrap() < body.find("Ada Lovelace").unwrap());

        let bad_resp = router
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/members")
                    .header("content-type", "application/x-www-form-urlencoded")
                    .body(Body::from("name=A&email=not-an-email&role=Dev"))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(bad_resp.status(), StatusCode::UNPROCESSABLE_ENTITY);
        let bad_body = String::from_utf8(
            bad_resp
                .into_body()
                .collect()
                .await
                .unwrap()
                .to_bytes()
                .to_vec(),
        )
        .unwrap();
        assert!(bad_body.contains("data-form-summary"));
        assert!(bad_body.contains("aria-invalid=\"true\""));
        assert!(bad_body.contains("value=\"not-an-email\""));

        let ok_resp = router
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/members")
                    .header("content-type", "application/x-www-form-urlencoded")
                    .body(Body::from(
                        "name=Margaret+Hamilton&email=margaret@example.com&role=Lead",
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(ok_resp.status(), StatusCode::SEE_OTHER);

        let after = router
            .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
            .await
            .unwrap();
        let after_body = String::from_utf8(
            after
                .into_body()
                .collect()
                .await
                .unwrap()
                .to_bytes()
                .to_vec(),
        )
        .unwrap();
        assert!(after_body.contains("Margaret Hamilton"));
    }
}
