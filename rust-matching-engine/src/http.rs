use std::sync::Arc;
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{delete, get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;
use crate::engine::MatchingEngine;
use crate::types::*;

pub type SharedEngine = Arc<Mutex<MatchingEngine>>;

#[derive(Debug, Deserialize)]
pub struct SubmitOrderRequest {
    pub instrument: String,
    pub side: Side,
    pub order_type: OrderType,
    pub price: Option<Price>,
    pub quantity: Quantity,
}
#[derive(Debug, Serialize)]
pub struct ErrorResponse { pub error: String }

pub fn router(engine: SharedEngine) -> Router {
    Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/orders", post(submit_order))
        .route("/orders/:id", delete(cancel_order))
        .route("/books/:instrument", get(get_book))
        .with_state(engine)
}
async fn submit_order(State(engine): State<SharedEngine>, Json(req): Json<SubmitOrderRequest>) -> impl IntoResponse {
    let mut eng = engine.lock().await;
    let res = eng.submit(&req.instrument, req.side, req.order_type, req.price, req.quantity);
    let code = if res.accepted { StatusCode::OK } else { StatusCode::BAD_REQUEST };
    (code, Json(res))
}
async fn cancel_order(State(engine): State<SharedEngine>, Path(id): Path<u64>) -> impl IntoResponse {
    let mut eng = engine.lock().await;
    let res = eng.cancel(id);
    let code = if res.cancelled { StatusCode::OK } else { StatusCode::NOT_FOUND };
    (code, Json(res))
}
async fn get_book(State(engine): State<SharedEngine>, Path(instrument): Path<String>) -> axum::response::Response {
    let eng = engine.lock().await;
    match eng.snapshot(&instrument, 20) {
        Some(s) => (StatusCode::OK, Json(s)).into_response(),
        None => (StatusCode::NOT_FOUND, Json(ErrorResponse { error: format!("instrument '{}' not found", instrument) })).into_response(),
    }
}
