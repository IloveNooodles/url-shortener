use serde::Deserialize;

#[derive(Deserialize)]
pub struct Link {
    pub id: i32,
    pub short_url: String,
    pub long_url: String,
    pub click: i32,
    pub title: String,
    pub updated_at: String,
}
