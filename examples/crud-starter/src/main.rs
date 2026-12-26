use crud_starter::{app, AppState};

#[tokio::main]
async fn main() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:8797")
        .await
        .expect("bind 127.0.0.1:8797");
    println!("crud-starter listening on http://127.0.0.1:8797");
    axum::serve(listener, app(AppState::default()))
        .await
        .expect("server error");
}
