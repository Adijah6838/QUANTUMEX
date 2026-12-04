use serde::{Deserialize, Serialize};
pub type Price = i64;
pub type Quantity = u64;
pub type OrderId = u64;
pub type ExecutionId = u64;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Side { Buy, Sell }
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum OrderType { Market, Limit }
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum OrderStatus { New, PartiallyFilled, Filled, Cancelled, Rejected }
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Order {
    pub id: OrderId,
    pub instrument: String,
    pub side: Side,
    pub order_type: OrderType,
    pub price: Option<Price>,
    pub quantity: Quantity,
    pub filled: Quantity,
    pub status: OrderStatus,
    pub seq: u64,
}
impl Order {
    pub fn remaining(&self) -> Quantity { self.quantity.saturating_sub(self.filled) }
    pub fn is_active(&self) -> bool {
        matches!(self.status, OrderStatus::New | OrderStatus::PartiallyFilled)
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Execution {
    pub id: ExecutionId,
    pub instrument: String,
    pub buy_order_id: OrderId,
    pub sell_order_id: OrderId,
    pub price: Price,
    pub quantity: Quantity,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BookLevel { pub price: Price, pub quantity: Quantity, pub orders: u64 }
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BookSnapshot {
    pub instrument: String,
    pub best_bid: Option<Price>,
    pub best_ask: Option<Price>,
    pub spread: Option<Price>,
    pub bids: Vec<BookLevel>,
    pub asks: Vec<BookLevel>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubmitResult {
    pub order: Order,
    pub executions: Vec<Execution>,
    pub accepted: bool,
    pub reason: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CancelResult {
    pub order_id: OrderId,
    pub cancelled: bool,
    pub reason: Option<String>,
}
