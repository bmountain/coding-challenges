mod models;
mod prelude;
mod routes;
pub mod state;

use axum::routing::{get, post, delete};
use axum::Router;
use prelude::*;
use routes::{on_post, on_get, on_delete};
use state::AppState;

use tokio::net::TcpListener;

fn app(state: AppState) -> Router {
    let state = Arc::new(Mutex::new(state));
    Router::new()
        .route("/", post(on_post))
        .route("/{key}", get(on_get))
        .route("/{key}", delete(on_delete))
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
