#pragma once
#include <string>
#include <vector>
#include <map>
#include <deque>
#include <mutex>

struct Trade {
    long long timestamp_ms;
    double price;
    double quantity;
};

struct Candle {
    long long start_time;
    double open;
    double high;
    double low;
    double close;
    double volume;
    int trade_count;
};

class MarketDataEngine {
public:
    void process_trade(const std::string& instrument, const Trade& trade);
    std::vector<Candle> get_candles(const std::string& instrument, int interval_seconds, int limit);
    double get_sma(const std::string& instrument, int interval_seconds, int period);

private:
    std::map<std::string, std::map<int, std::vector<Candle>>> data;
    std::map<std::string, std::deque<Trade>> recent_trades;
    std::mutex mtx;

    void aggregate_trade(const std::string& instrument, const Trade& trade, int interval_seconds);
};