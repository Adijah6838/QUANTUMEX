use std::collections::HashMap;
use crate::orderbook::OrderBook;
use crate::types::*;

#[derive(Debug, Clone)]
struct Location { instrument: String, side: Side, price: Price }

pub struct MatchingEngine {
    books: HashMap<String, OrderBook>,
    locations: HashMap<OrderId, Location>,
    next_order_id: OrderId,
    next_exec_id: ExecutionId,
    next_seq: u64,
}

impl Default for MatchingEngine { fn default() -> Self { Self::new() } }
impl MatchingEngine {
    pub fn new() -> Self {
        Self { books: HashMap::new(), locations: HashMap::new(), next_order_id: 0, next_exec_id: 0, next_seq: 0 }
    }
    pub fn register_instrument(&mut self, instrument: &str) {
        self.books.entry(instrument.to_string()).or_insert_with(|| OrderBook::new(instrument));
    }
    pub fn snapshot(&self, instrument: &str, depth: usize) -> Option<BookSnapshot> {
        self.books.get(instrument).map(|b| b.snapshot(depth))
    }
    pub fn submit(&mut self, instrument: &str, side: Side, order_type: OrderType, price: Option<Price>, quantity: Quantity) -> SubmitResult {
        if quantity == 0 { return rejected(instrument, side, order_type, price, quantity, "quantity must be > 0"); }
        if order_type == OrderType::Limit && price.map_or(true, |p| p <= 0) { return rejected(instrument, side, order_type, price, quantity, "limit price must be > 0"); }
        if order_type == OrderType::Market && price.is_some() { return rejected(instrument, side, order_type, price, quantity, "market order must not carry price"); }
        self.register_instrument(instrument);
        self.next_order_id += 1;
        self.next_seq += 1;
        let mut order = Order {
            id: self.next_order_id, instrument: instrument.to_string(), side, order_type, price, quantity, filled: 0, status: OrderStatus::New, seq: self.next_seq,
        };
        let (execs, filled_makers) = {
            let book = self.books.get_mut(instrument).unwrap();
            match_order(book, &mut order, &mut self.next_exec_id)
        };
        for id in filled_makers { self.locations.remove(&id); }
        if order.is_active() && order.remaining() > 0 {
            match order.order_type {
                OrderType::Limit => {
                    let p = order.price.unwrap();
                    self.locations.insert(order.id, Location { instrument: instrument.to_string(), side, price: p });
                    self.books.get_mut(instrument).unwrap().rest(order.clone());
                }
                OrderType::Market => {
                    order.status = if order.filled > 0 { OrderStatus::PartiallyFilled } else { OrderStatus::Cancelled };
                }
            }
        }
        SubmitResult { order, executions: execs, accepted: true, reason: None }
    }
    pub fn cancel(&mut self, order_id: OrderId) -> CancelResult {
        match self.locations.remove(&order_id) {
            None => CancelResult { order_id, cancelled: false, reason: Some("order not found or already inactive".into()) },
            Some(loc) => {
                let book = self.books.get_mut(&loc.instrument).unwrap();
                match book.remove_order(order_id, loc.side, loc.price) {
                    Some(_) => CancelResult { order_id, cancelled: true, reason: None },
                    None => CancelResult { order_id, cancelled: false, reason: Some("order missing from book".into()) },
                }
            }
        }
    }
}

fn match_order(book: &mut OrderBook, taker: &mut Order, next_exec_id: &mut ExecutionId) -> (Vec<Execution>, Vec<OrderId>) {
    let mut execs = Vec::new();
    let mut filled_makers = Vec::new();
    loop {
        if !taker.is_active() || taker.remaining() == 0 { break; }
        let maker_price = match taker.side {
            Side::Buy  => match book.best_ask() { Some(p) => p, None => break },
            Side::Sell => match book.best_bid() { Some(p) => p, None => break },
        };
        if taker.order_type == OrderType::Limit {
            let lim = taker.price.expect("limit price");
            match taker.side {
                Side::Buy  if maker_price > lim => break,
                Side::Sell if maker_price < lim => break,
                _ => {}
            }
        }
        let (maker_id, fill, level_empty) = {
            let side_map = match taker.side { Side::Buy => &mut book.asks, Side::Sell => &mut book.bids };
            let level = side_map.get_mut(&maker_price).unwrap();
            let maker = &mut level[0];
            let fill = taker.remaining().min(maker.remaining());
            maker.filled += fill;
            maker.status = if maker.remaining() == 0 { OrderStatus::Filled } else { OrderStatus::PartiallyFilled };
            let id = maker.id;
            let fully_filled = maker.remaining() == 0;
            if fully_filled { level.remove(0); }
            (id, fill, level.is_empty())
        };
        if level_empty {
            let side_map = match taker.side { Side::Buy => &mut book.asks, Side::Sell => &mut book.bids };
            side_map.remove(&maker_price);
        }
        *next_exec_id += 1;
        execs.push(Execution {
            id: *next_exec_id, instrument: taker.instrument.clone(),
            buy_order_id:  if taker.side == Side::Buy  { taker.id } else { maker_id },
            sell_order_id: if taker.side == Side::Sell { taker.id } else { maker_id },
            price: maker_price, quantity: fill,
        });
        if !book_contains(book, taker.side, maker_price, maker_id) { filled_makers.push(maker_id); }
        taker.filled += fill;
        taker.status = if taker.remaining() == 0 { OrderStatus::Filled } else { OrderStatus::PartiallyFilled };
    }
    (execs, filled_makers)
}

fn rejected(instrument: &str, side: Side, order_type: OrderType, price: Option<Price>, quantity: Quantity, reason: &str) -> SubmitResult {
    SubmitResult {
        order: Order { id: 0, instrument: instrument.to_string(), side, order_type, price, quantity, filled: 0, status: OrderStatus::Rejected, seq: 0 },
        executions: vec![], accepted: false, reason: Some(reason.into()),
    }
}

fn book_contains(book: &OrderBook, maker_side_of_taker: Side, price: Price, id: OrderId) -> bool {
    let side = match maker_side_of_taker { Side::Buy => Side::Sell, Side::Sell => Side::Buy };
    match side {
        Side::Buy => book.bids.get(&price).map(|v| v.iter().any(|o| o.id == id)).unwrap_or(false),
        Side::Sell => book.asks.get(&price).map(|v| v.iter().any(|o| o.id == id)).unwrap_or(false),
    }
}
