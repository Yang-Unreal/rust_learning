use crate::model::Trade;
pub fn total_fees(trades: &[Trade]) -> f64 {
    let mut sum = 0.0;
    for trade in trades {
        sum += trade.fee;
    }
    sum
}

pub fn total_notional(trades: &[Trade]) -> f64 {
    let mut sum = 0.0;
    for trade in trades {
        sum += trade.notional();
    }
    sum
}

pub fn net_cash_flow(trades: &[Trade]) -> f64 {
    let mut sum = 0.0;
    for trade in trades {
        sum += trade.cash_flow();
    }
    sum
}

pub fn count_by_symbol(trades: &[Trade], symbol: &str) -> usize {
    let mut count = 0;
    for trade in trades {
        if trade.symbol == symbol {
            count += 1;
        }
    }
    count
}
