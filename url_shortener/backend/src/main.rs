#[tokio::main]
async fn main() {
    url_shortener::serve().await;
}
