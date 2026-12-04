# PROJECT QUANTUMEX

An institutional-grade, multi-language simulated trading platform. 

## Architecture
This project consists of five independent engines communicating via REST APIs:

* **Frontend (React + Vite):** Trading terminal UI, order entry, and live order book (Port 5173).
* **Java Order Service (Spring Boot):** Risk management, idempotency, and funds reservation (Port 8081).
* **Rust Matching Engine (Axum):** High-performance, deterministic price-time priority matching (Port 8080).
* **Python Research Engine (FastAPI):** Quantitative backtesting and historical simulation (Port 8083).
* **C++ Market Engine:** OHLC candle aggregation and moving average calculation (Port 8082).

## Getting Started
See individual folders for specific setup instructions.
