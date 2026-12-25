use serde::{Deserialize, Serialize};

#[derive(Deserialize, Clone)]
pub(crate) struct Data {
    pub url: String,
}

#[derive(Serialize, Clone)]
pub(crate) struct Entry {
    pub long_url: String,
    pub short_url: String,
}
