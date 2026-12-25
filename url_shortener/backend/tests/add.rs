mod common;

use common::spawn_app;
use reqwest::{Client, StatusCode};
use serde_json::{Value, json};

#[tokio::test]
async fn add_returns_created() {
    // Arrange
    let app = spawn_app().await;
    let client = Client::new();

    let long_url = "https://www.example.com";

    // Act
    let response = client
        .post(format!("{}/", app.address))
        .json(&json!({
            "url": long_url
        }))
        .send()
        .await
        .unwrap();

    // Assert
    assert_eq!(response.status(), StatusCode::CREATED);

    let body = response.json::<Value>().await.unwrap();

    let key = body["key"].as_str().unwrap();

    assert_eq!(key.len(), 5);
    assert!(key.chars().all(|c| c.is_ascii_alphanumeric()));

    assert_eq!(body["long_url"], long_url);

    assert_eq!(
        body["short_url"],
        format!("{}/{key}", app.address)
    );
}
