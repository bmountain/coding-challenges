mod models;
mod prelude;
mod routes;
pub mod state;

use axum::routing::{get, post};
use axum::Router;
use prelude::*;
use routes::{add, redirect};
use state::AppState;

use tokio::net::TcpListener;

fn app(state: AppState) -> Router {
    let state = Arc::new(Mutex::new(state));
    Router::new()
        .route("/", post(add))
        .route("/{key}", get(redirect))
        .with_state(state)
}

pub async fn serve_on(listener: TcpListener, state: AppState) -> Result<()>{
    axum::serve(listener, app(state)).await?;
    Ok(())
}

pub async fn serve() {
    let state = AppState::default();
    let url = format!("{}:{}", state.config.ip, state.config.port);
    eprintln!("{url}");
    let listener = TcpListener::bind(url).await.unwrap();
    let app = app(state);
    axum::serve(listener, app).await.unwrap();
}
