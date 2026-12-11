use axum::extract::{Path, Query};
use rug::{Complete, Integer};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct MyQuery {
    a: Option<i32>,
    b: Option<i32>,
}


pub async fn get_handler(Path(n): Path<i32>, Query(k): Query<MyQuery>) -> String {
    let result;
    if let (Some(a), Some(b)) = (k.a, k.b) {
        result = a + b;
    } else {
        result = 0;
    }
    format!("Get number: {n}\nResult: {result}")
}

pub async fn factorial_handle(Path(n): Path<u32>) -> String {
    Integer::factorial(n).complete().to_string()
}

pub async fn hello_handler() -> String {
    String::from("Привет Масюша")
}