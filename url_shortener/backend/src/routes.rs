use crate::models::*;
use crate::state::AppState;

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::extract::Path;
use axum::response::Redirect;
use serde::Serialize;
use rand::distr::{Alphanumeric, SampleString};

use std::sync::{Arc, Mutex};

#[derive(Serialize)]
pub struct AddResponse {
    key: String,
    long_url: String,
    short_url: String
}

impl AddResponse {
    fn new(key: String, entry: Entry) -> Self{
        AddResponse {key, long_url: entry.long_url, short_url: entry.short_url}
    }
}

pub(crate) async fn on_post(State(state): State<Arc<Mutex<AppState>>>, Json(req): Json<Data>) -> (StatusCode, Json<AddResponse>) {
    let mut state = state.lock().unwrap();
    let key = random_key(&state);

    let long_url = req.url;
    match state.find_by_url(&long_url){
        Some((key, entry)) => {
            let response = Json(AddResponse::new(key.clone(), entry.clone()));
            (StatusCode::OK, response)
        }
        None => {
            let short_url = state.create_short_url(&key);
            let entry = Entry{long_url: long_url.clone(), short_url};
            state.add(key.clone(), entry.clone());
            let response = Json(AddResponse::new(key, entry));
            (StatusCode::CREATED, response)
        }
    }
}

pub(crate) async fn on_delete(State(state): State<Arc<Mutex<AppState>>>, Path(key): Path<String>) -> Result<StatusCode, (StatusCode, String)> {
    let mut state = state.lock().unwrap();
    match state.remove(&key) {
        None => Err((StatusCode::NOT_FOUND, "URL not found".to_string())),
        Some(_) => Ok(StatusCode::OK)
    }
}

fn random_key(state: &AppState) -> String {
    Alphanumeric.sample_string(&mut rand::rng(), state.config.key_len)
}

pub(crate) async fn on_get(State(state): State<Arc<Mutex<AppState>>>, Path(key): Path<String>) -> Result<Redirect, StatusCode>{
    let state = state.lock().unwrap();
    let entry = state.get(&key).ok_or(StatusCode::NOT_FOUND)?;
    Ok(Redirect::temporary(&entry.long_url))
}


#[cfg(test)]
mod test {
use super::*;

const LONG_URL:&str = "https://example.com";

fn default_state() -> Arc<Mutex<AppState>> {
    Arc::new(Mutex::new(AppState::default()))
}

fn get_post_request() -> Json<Data> {
    Json(Data{url: LONG_URL.to_string()})
}

async fn add_data() -> (Arc<Mutex<AppState>>, String) {
    let state = default_state();
    let request = get_post_request();
    let (_, resp) = on_post(State(state.clone()), request).await;
    (state, resp.key.clone())
}

#[tokio::test]
async fn test_add() {
    let state = default_state();
    let request = get_post_request();

    let (code, response) = on_post(State(state.clone()), request).await;
    assert_eq!(code, StatusCode::CREATED);
    
    let state = state.lock().unwrap();
    let short_url = state.create_short_url(&response.key);

    assert_eq!(response.key.len(), state.config.key_len);
    assert_eq!(response.long_url, LONG_URL);
    assert_eq!(response.short_url, short_url);

    let entry = state.get(&response.key);
    assert!(entry.is_some());
    let entry = entry.unwrap();
    assert_eq!(entry.short_url, short_url);
}

#[tokio::test]
async fn test_add_dup() {
    let state = default_state();
    let data = get_post_request();

    let _ = on_post(State(state.clone()), data.clone()).await;
    let (code, response) = on_post(State(state.clone()), data).await;

    let state = state.lock().unwrap();
    assert_eq!(code, StatusCode::OK);
    assert_eq!(response.key.len(), state.config.key_len);
    assert_eq!(response.long_url, LONG_URL);
    assert_eq!(response.short_url, state.create_short_url(&response.key));
}

#[test]
fn test_random_key() {
    let state = AppState::default();
    let key = random_key(&state);
    assert_eq!(key.len(), state.config.key_len);
}

#[tokio::test]
async fn test_redirect_valid() {
    let (state, key) = add_data().await;
    let redirect = on_get(State(state), Path(key)).await.unwrap();
    assert_eq!(redirect.status_code(), StatusCode::TEMPORARY_REDIRECT);
    assert_eq!(redirect.location(), LONG_URL);
}

#[tokio::test]
async fn test_redirect_invalid() {
    let (state, mut key) = add_data().await;
    key.push_str("test");

    let err = on_get(State(state), Path(key)).await;
    assert_eq!(err.unwrap_err(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_delete_valid() {
    let (state, key) = add_data().await;
    let code = on_delete(State(state), Path(key)).await.unwrap();
    assert_eq!(code, StatusCode::OK);
}

#[tokio::test]
async fn test_delete_invalid() {
    let (state, mut key) = add_data().await;
    key.push_str("test");
    let (code, message) = on_delete(State(state), Path(key)).await.unwrap_err();
    assert_eq!(code, StatusCode::NOT_FOUND);
    assert_eq!(message, "URL not found");
}
}

