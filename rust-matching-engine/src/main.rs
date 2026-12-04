use std::sync::Arc;
use tokio::sync::Mutex;
use quantumex_matching_engine::{MatchingEngine, http};

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt().init();
    let engine = Arc::new(Mutex::new(MatchingEngine::new()));
    engine.lock().await.register_instrument("AAPL");
    engine.lock().await.register_instrument("BTC-USD");
    engine.lock().await.register_instrument("XYZ");
    let app = http::router(engine);
    let addr = "127.0.0.1:8080";
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    println!("quantumex matching engine -> http://{}", addr);
    axum::serve(listener, app).await.unwrap();
}
