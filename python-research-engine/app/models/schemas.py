from pydantic import BaseModel
from typing import List

class Candle(BaseModel):
    time: int
    open: float
    high: float
    low: float
    close: float
    volume: float

class BacktestRequest(BaseModel):
    symbol: str
    strategy: str = "sma_crossover"
    short_period: int = 10
    long_period: int = 30
    initial_balance: float = 10000.0
    candles: List[Candle]

class BacktestResponse(BaseModel):
    symbol: str
    total_return_pct: float
    max_drawdown_pct: float
    win_rate_pct: float
    total_trades: int
    final_balance: float
    equity_curve: List[float]