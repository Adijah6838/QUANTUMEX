from fastapi import FastAPI
from app.models.schemas import BacktestRequest, BacktestResponse
from app.backtesting.engine import run_backtest

app = FastAPI(title="Quantumex Research Engine")

@app.get("/health")
def health():
    return {"status": "ok", "service": "research-engine"}

@app.post("/backtest", response_model=BacktestResponse)
def execute_backtest(req: BacktestRequest):
    return run_backtest(req)
