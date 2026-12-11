use serde::{Deserialize, Serialize};

#[derive(Serialize)]
pub struct Something {
    pub id: i64,
    pub name: String,
}

#[derive(Deserialize)]
pub struct SomethingDto {
    pub name: String,
}
