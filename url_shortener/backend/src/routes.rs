use crate::models::*;
use crate::state::AppState;

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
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

pub(crate) async fn add(State(state): State<Arc<Mutex<AppState>>>, Json(req): Json<Data>) -> (StatusCode, Json<AddResponse>) {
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

fn random_key(state: &AppState) -> String {
    Alphanumeric.sample_string(&mut rand::rng(), state.config.key_len)
}


#[cfg(test)]
mod test {
use super::*;

const LONG_URL:&str = "https://example.com";

fn default_state() -> Arc<Mutex<AppState>> {
    Arc::new(Mutex::new(AppState::default()))
}

fn get_request() -> Json<Data> {
    Json(Data{url: LONG_URL.to_string()})
}

#[tokio::test]
async fn test_add() {
    let state = default_state();
    let request = get_request();

    let (code, response) = add(State(state.clone()), request).await;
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
    let data = get_request();

    let _ = add(State(state.clone()), data.clone()).await;
    let (code, response) = add(State(state.clone()), data).await;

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
}

