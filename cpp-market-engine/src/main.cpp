#include "market_data.hpp"
#include <httplib.h>
#include <nlohmann/json.hpp>
#include <iostream>

using json = nlohmann::json;

int main() {
    MarketDataEngine engine;
    httplib::Server svr;

    svr.Post("/trade", [&](const httplib::Request& req, httplib::Response& res) {
        try {
            auto j = json::parse(req.body);
            Trade t;
            t.timestamp_ms = j.at("timestamp_ms").get<long long>();
            t.price = j.at("price").get<double>();
            t.quantity = j.at("quantity").get<double>();
            std::string instrument = j.at("instrument").get<std::string>();

            engine.process_trade(instrument, t);
            res.set_content("{\"status\":\"ok\"}", "application/json");
        } catch (const std::exception& e) {
            res.status = 400;
            res.set_content(json{{"error", e.what()}}.dump(), "application/json");
        }
    });

    svr.Get(R"(/candles/(.*))", [&](const httplib::Request& req, httplib::Response& res) {
        std::string instrument = req.matches[1];
        int interval = 60;
        int limit = 50;
        
        if (req.has_param("interval")) interval = std::stoi(req.get_param_value("interval"));
        if (req.has_param("limit")) limit = std::stoi(req.get_param_value("limit"));

        auto candles = engine.get_candles(instrument, interval, limit);
        
        json arr = json::array();
        for (const auto& c : candles) {
            arr.push_back({
                {"time", c.start_time / 1000},
                {"open", c.open}, {"high", c.high}, {"low", c.low}, {"close", c.close},
                {"volume", c.volume}, {"trade_count", c.trade_count}
            });
        }
        res.set_content(arr.dump(), "application/json");
    });

    svr.Get(R"(/sma/(.*))", [&](const httplib::Request& req, httplib::Response& res) {
        std::string instrument = req.matches[1];
        int interval = 60;
        int period = 14;
        
        if (req.has_param("interval")) interval = std::stoi(req.get_param_value("interval"));
        if (req.has_param("period")) period = std::stoi(req.get_param_value("period"));

        double sma = engine.get_sma(instrument, interval, period);
        res.set_content(json{{"instrument", instrument}, {"sma", sma}}.dump(), "application/json");
    });

    std::cout << "C++ Market Engine -> http://127.0.0.1:8082\n";
    svr.listen("127.0.0.1", 8082);
}