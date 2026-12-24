use std::collections::HashMap;

#[derive(Debug)]
pub enum Side {
    Buy,
    Sell,
}

#[derive(Debug)]
pub struct Trade {
    pub symbol: String,
    pub side: Side,
    pub price: f64,
    pub quantity: f64,
    pub fee: f64,
}

impl Trade {
    pub fn notional(&self) -> f64 {
        self.price * self.quantity
    }
    pub fn cash_flow(&self) -> f64 {
        match self.side {
            Side::Buy => -(self.notional() + self.fee),
            Side::Sell => self.notional() - self.fee,
        }
    }

    pub fn effective_price(&self) -> f64 {
        match self.side {
            Side::Buy => (self.notional() + self.fee) / self.quantity,
            Side::Sell => (self.notional() - self.fee) / self.quantity,
        }
    }
}

#[derive(Debug, Default)]
pub struct Position {
    buy_qty: f64,
    buy_notional: f64,
    sell_qty: f64,
    sell_notional: f64,
    total_fees: f64,
}
impl Position {
    pub fn apply(&mut self, trade: &Trade) {
        self.total_fees += trade.fee;
        match trade.side {
            Side::Buy => {
                self.buy_qty += trade.quantity;
                self.buy_notional += trade.notional();
            }
            Side::Sell => {
                self.sell_qty += trade.quantity;
                self.sell_notional += trade.notional();
            }
        }
    }
    pub fn net_qty(&self) -> f64 {
        self.buy_qty - self.sell_qty
    }
    pub fn avg_sell_price(&self) -> Option<f64> {
        if self.sell_qty > 0.0 {
            Some(self.sell_notional / self.sell_qty)
        } else {
            None
        }
    }
    pub fn avg_buy_price(&self) -> Option<f64> {
        if self.buy_qty > 0.0 {
            Some(self.buy_notional / self.buy_qty)
        } else {
            None
        }
    }

    pub fn matched_pnl(&self) -> Option<f64> {
        match (self.avg_buy_price(), self.avg_sell_price()) {
            (Some(buy), Some(sell)) => {
                let matched_qty = self.buy_qty.min(self.sell_qty);
                Some((sell - buy) * matched_qty)
            }
            _ => None,
        }
    }
    pub fn build_positions(trades: &[Trade]) -> HashMap<String, Position> {
        let mut positions: HashMap<String, Position> = HashMap::new();
        for trade in trades {
            let pos = positions.entry(trade.symbol.clone()).or_default();
            pos.apply(trade);
        }
        positions
    }

    pub fn total_fees(&self) -> f64 {
        self.total_fees
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matched_pnl_is_none_when_only_bought() {
        let trades = vec![
            Trade {
                symbol: String::from("BTC-USDT"),
                side: Side::Buy,
                price: 95000.0,
                quantity: 0.1,
                fee: 0.5,
            },
            Trade {
                symbol: String::from("BTC-USDT"),
                side: Side::Sell,
                price: 98000.0,
                quantity: 0.1,
                fee: 0.6,
            },
            Trade {
                symbol: String::from("ETH-USDT"),
                side: Side::Buy,
                price: 3500.0,
                quantity: 1.0,
                fee: 0.4,
            },
        ];
        let positions = Position::build_positions(&trades);
        let pos = positions.get("ETH-USDT").unwrap();
        assert_eq!(pos.matched_pnl(), None);
    }
}
