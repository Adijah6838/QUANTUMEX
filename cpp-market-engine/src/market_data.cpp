#include "market_data.hpp"
#include <cmath>
#include <algorithm>

void MarketDataEngine::process_trade(const std::string& instrument, const Trade& trade) {
    std::lock_guard<std::mutex> lock(mtx);
    
    auto& trades = recent_trades[instrument];
    trades.push_back(trade);
    if (trades.size() > 1000) trades.pop_front();

    std::vector<int> intervals = {60, 300, 900, 3600}; // 1m, 5m, 15m, 1h
    for (int interval : intervals) {
        aggregate_trade(instrument, trade, interval);
    }
}

void MarketDataEngine::aggregate_trade(const std::string& instrument, const Trade& trade, int interval_seconds) {
    auto& candles = data[instrument][interval_seconds];
    
    long long interval_ms = interval_seconds * 1000LL;
    long long candle_start = (trade.timestamp_ms / interval_ms) * interval_ms;

    if (candles.empty() || candles.back().start_time < candle_start) {
        Candle c;
        c.start_time = candle_start;
        c.open = trade.price;
        c.high = trade.price;
        c.low = trade.price;
        c.close = trade.price;
        c.volume = trade.quantity;
        c.trade_count = 1;
        candles.push_back(c);
    } else {
        auto& c = candles.back();
        c.high = std::max(c.high, trade.price);
        c.low = std::min(c.low, trade.price);
        c.close = trade.price;
        c.volume += trade.quantity;
        c.trade_count++;
    }
}

std::vector<Candle> MarketDataEngine::get_candles(const std::string& instrument, int interval_seconds, int limit) {
    std::lock_guard<std::mutex> lock(mtx);
    auto it = data.find(instrument);
    if (it == data.end()) return {};
    
    auto int_it = it->second.find(interval_seconds);
    if (int_it == it->second.end()) return {};
    
    auto& all_candles = int_it->second;
    int start = std::max(0, (int)all_candles.size() - limit);
    return std::vector<Candle>(all_candles.begin() + start, all_candles.end());
}

double MarketDataEngine::get_sma(const std::string& instrument, int interval_seconds, int period) {
    auto candles = get_candles(instrument, interval_seconds, period);
    if (candles.empty()) return 0.0;
    
    double sum = 0.0;
    for (const auto& c : candles) sum += c.close;
    return sum / candles.size();
}