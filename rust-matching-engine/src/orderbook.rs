use std::collections::BTreeMap;
use crate::types::*;

#[derive(Debug, Default, Clone)]
pub struct OrderBook {
    pub instrument: String,
    pub bids: BTreeMap<Price, Vec<Order>>,
    pub asks: BTreeMap<Price, Vec<Order>>,
}

impl OrderBook {
    pub fn new(instrument: impl Into<String>) -> Self {
        Self { instrument: instrument.into(), bids: BTreeMap::new(), asks: BTreeMap::new() }
    }
    pub fn best_bid(&self) -> Option<Price> { self.bids.keys().next_back().copied() }
    pub fn best_ask(&self) -> Option<Price> { self.asks.keys().next().copied() }
    pub fn spread(&self) -> Option<Price> {
        match (self.best_bid(), self.best_ask()) {
            (Some(b), Some(a)) => Some(a - b),
            _ => None,
        }
    }
    pub fn rest(&mut self, order: Order) {
        let price = order.price.expect("resting orders require a price");
        match order.side {
            Side::Buy  => self.bids.entry(price).or_default().push(order),
            Side::Sell => self.asks.entry(price).or_default().push(order),
        }
    }
    pub fn remove_order(&mut self, order_id: OrderId, side: Side, price: Price) -> Option<Order> {
        let map = match side { Side::Buy => &mut self.bids, Side::Sell => &mut self.asks };
        let level = map.get_mut(&price)?;
        let pos = level.iter().position(|o| o.id == order_id)?;
        let mut order = level.remove(pos);
        order.status = OrderStatus::Cancelled;
        let empty = level.is_empty();
        if empty { map.remove(&price); }
        Some(order)
    }
    pub fn snapshot(&self, depth: usize) -> BookSnapshot {
        let bids = self.bids.iter().rev().take(depth).map(|(p, v)| BookLevel {
            price: *p,
            quantity: v.iter().map(|o| o.remaining()).sum(),
            orders: v.len() as u64,
        }).collect();
        let asks = self.asks.iter().take(depth).map(|(p, v)| BookLevel {
            price: *p,
            quantity: v.iter().map(|o| o.remaining()).sum(),
            orders: v.len() as u64,
        }).collect();
        BookSnapshot {
            instrument: self.instrument.clone(),
            best_bid: self.best_bid(),
            best_ask: self.best_ask(),
            spread: self.spread(),
            bids, asks,
        }
    }
}
