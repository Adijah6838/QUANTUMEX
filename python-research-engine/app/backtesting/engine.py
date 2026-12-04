import pandas as pd
from app.models.schemas import BacktestRequest, BacktestResponse

def run_backtest(req: BacktestRequest) -> BacktestResponse:
    df = pd.DataFrame([c.model_dump() for c in req.candles])
    if df.empty:
        return BacktestResponse(symbol=req.symbol, total_return_pct=0, max_drawdown_pct=0, win_rate_pct=0, total_trades=0, final_balance=req.initial_balance, equity_curve=[])

    df['sma_short'] = df['close'].rolling(window=req.short_period).mean()
    df['sma_long'] = df['close'].rolling(window=req.long_period).mean()

    df['signal'] = 0
    df.loc[df['sma_short'] > df['sma_long'], 'signal'] = 1
    df.loc[df['sma_short'] < df['sma_long'], 'signal'] = -1
    
    df['position'] = df['signal'].shift(1).fillna(0)
    df['market_return'] = df['close'].pct_change()
    df['strategy_return'] = df['position'] * df['market_return']
    
    df['equity'] = req.initial_balance * (1 + df['strategy_return']).cumprod()
    final_balance = df['equity'].iloc[-1] if not df['equity'].empty else req.initial_balance

    rolling_max = df['equity'].cummax()
    drawdown = (df['equity'] - rolling_max) / rolling_max
    max_drawdown_pct = drawdown.min() * 100 if not drawdown.empty else 0

    trades = df[df['position'].diff() != 0]
    total_trades = len(trades) // 2
    
    active_returns = df[df['position'] != 0]['strategy_return']
    win_rate = (active_returns > 0).sum() / len(active_returns) * 100 if len(active_returns) > 0 else 0

    return BacktestResponse(
        symbol=req.symbol,
        total_return_pct=((final_balance - req.initial_balance) / req.initial_balance) * 100,
        max_drawdown_pct=max_drawdown_pct,
        win_rate_pct=win_rate,
        total_trades=total_trades,
        final_balance=final_balance,
        equity_curve=df['equity'].dropna().tolist()
    )
