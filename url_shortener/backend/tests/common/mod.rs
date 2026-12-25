use tokio::net::TcpListener;
use tokio::task::JoinHandle;
use anyhow::Result;
use url_shortener::state::AppState;

pub struct TestApp {
    pub address: String,
    server: JoinHandle<Result<()>>,
}

pub async fn spawn_app() -> TestApp {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap();

    let addr = listener.local_addr().unwrap();

    let mut state = AppState::default();
    state.config.port = listener.local_addr().unwrap().port();
    let server = tokio::spawn(
        url_shortener::serve_on(listener, state)
    );

    TestApp {
        address: format!("http://{addr}"),
        server,
    }
}

impl Drop for TestApp {
    fn drop(&mut self) {
        self.server.abort();
    }
}
