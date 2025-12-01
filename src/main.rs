use std::collections::HashMap;

use axum::{
    Json, Router,
    extract::{Path, Query},
    routing::{get, post},
};

use serde_json::{Value, json};

#[tokio::main]
async fn main() {
    // build our application with a single route
    let app = Router::new()
        .route("/", get(|| async { "Hello, World!" }))
        .route("/test/{user_id}", post(test));

    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn test(
    Path(user_id): Path<u32>,
    Query(params): Query<HashMap<String, String>>,
    Json(payload): Json<serde_json::Value>,
) -> Json<Value> {
    println!("Path is {p}", p = user_id);
    println!("Query is {q:?},", q = params);
    println!("Json is {j:?},", j = payload);

    Json(json!({ "data": user_id }))
}
