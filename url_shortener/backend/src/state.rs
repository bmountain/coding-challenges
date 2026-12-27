use crate::models::Entry;
use std::collections::HashMap;
use std::net::Ipv4Addr;

const DEFAULT_KEY_LEN: usize = 5;
const DEFAULT_PORT: u16 = 8080;

#[derive(Default)]
pub struct AppState {
    pub config: AppConfig,
    entries: HashMap<String, Entry>,
}

impl AppState {
    pub(crate) fn add(&mut self, key: String, entry: Entry) {
        self.entries.insert(key, entry);
    }
    pub(crate) fn get(&self, key: &str) -> Option<&Entry> {
        self.entries.get(key)
    }
    pub(crate) fn remove(&mut self, key: &str) -> Option<Entry> {
        self.entries.remove(key)
    }
    pub(crate) fn find_by_url(&self, long_url: &str) -> Option<(&String, &Entry)> {
        self.entries.iter().find(|(_, v)| v.long_url == long_url)
    }
    pub(crate) fn create_short_url(&self, key: &str) -> String {
        format!("http://{}:{}/{key}", self.config.ip, self.config.port)
    }
}

pub struct AppConfig {
    pub ip: Ipv4Addr,
    pub port: u16,
    pub key_len: usize,
}

impl AppConfig {
    fn new(ip: &str, port: u16, key_len: usize) -> Self {
        AppConfig {
            ip: ip.parse().unwrap(),
            port,
            key_len,
        }
    }
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            ip: "127.0.0.1".parse().unwrap(),
            port: DEFAULT_PORT,
            key_len: DEFAULT_KEY_LEN,
        }
    }
}
