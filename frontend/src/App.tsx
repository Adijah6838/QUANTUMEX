import { useState, useEffect } from 'react';
import axios from 'axios';
import './App.css';

interface BookLevel { price: number; quantity: number; }
interface BookSnapshot { best_bid?: number; best_ask?: number; bids: BookLevel[]; asks: BookLevel[]; }

function App() {
  const [instrument, setInstrument] = useState('XYZ');
  const [side, setSide] = useState('BUY');
  const [price, setPrice] = useState('100');
  const [quantity, setQuantity] = useState('10');
  const [book, setBook] = useState<BookSnapshot | null>(null);
  const [status, setStatus] = useState('');

  useEffect(() => {
    const fetchBook = async () => {
      try {
        const res = await axios.get('/engine/books/' + instrument);
        setBook(res.data);
      } catch (e) {}
    };
    fetchBook();
    const interval = setInterval(fetchBook, 1000);
    return () => clearInterval(interval);
  }, [instrument]);

  const submitOrder = async (e: React.FormEvent) => {
    e.preventDefault();
    setStatus('Submitting...');
    try {
      const payload = {
        accountId: 'acc-1',
        instrument: instrument,
        side: side,
        orderType: 'LIMIT',
        price: parseFloat(price),
        quantity: parseInt(quantity)
      };
      
      const res = await axios.post('/api/orders', payload, {
        headers: { 'Idempotency-Key': crypto.randomUUID() }
      });
      
      setStatus('Success! Rust Order ID: ' + res.data.rustOrderId + ' (Status: ' + res.data.status + ')');
    } catch (err: any) {
      setStatus('Error: ' + (err.response?.data || err.message));
    }
  };

  return (
    <div className="terminal">
      <header>
        <h1>QUANTUMEX Exchange</h1>
        <input value={instrument} onChange={e => setInstrument(e.target.value.toUpperCase())} placeholder="Symbol" />
      </header>

      <div className="main-layout">
        <div className="panel">
          <h2>Place Order</h2>
          <form onSubmit={submitOrder}>
            <div className="form-group">
              <label>Side</label>
              <select value={side} onChange={e => setSide(e.target.value)}>
                <option value="BUY">BUY</option>
                <option value="SELL">SELL</option>
              </select>
            </div>
            <div className="form-group">
              <label>Price</label>
              <input type="number" value={price} onChange={e => setPrice(e.target.value)} />
            </div>
            <div className="form-group">
              <label>Quantity</label>
              <input type="number" value={quantity} onChange={e => setQuantity(e.target.value)} />
            </div>
            <button type="submit" className={side === 'BUY' ? 'btn-buy' : 'btn-sell'}>
              Submit {side} ORDER
            </button>
          </form>
          {status && <div className="status">{status}</div>}
        </div>

        <div className="panel">
          <h2>Order Book: {instrument}</h2>
          <div className="book-stats">
            <span>Best Bid: {book?.best_bid || '-'}</span>
            <span>Best Ask: {book?.best_ask || '-'}</span>
          </div>
          
          <div className="book-grid">
            <div className="asks">
              <h3>Asks (Sells)</h3>
              {book?.asks.map((a, i) => (
                <div key={i} className="row ask-row">
                  <span>{a.price}</span>
                  <span>{a.quantity}</span>
                </div>
              )).reverse()}
            </div>
            
            <div className="bids">
              <h3>Bids (Buys)</h3>
              {book?.bids.map((b, i) => (
                <div key={i} className="row bid-row">
                  <span>{b.price}</span>
                  <span>{b.quantity}</span>
                </div>
              ))}
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}

export default App;
