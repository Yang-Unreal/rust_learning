use std::collections::HashMap;
use std::fs;

#[derive(Debug, Default)]
struct Position {
    buy_qty: f64,
    buy_notional: f64,
    sell_qty: f64,
    sell_notional: f64,
    total_fees: f64,
}
impl Position {
    fn apply(&mut self, trade: &Trade) {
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
    fn net_qty(&self) -> f64 {
        self.buy_qty - self.sell_qty
    }
    fn avg_sell_price(&self) -> Option<f64> {
        if self.sell_qty > 0.0 {
            Some(self.sell_notional / self.sell_qty)
        } else {
            None
        }
    }
    fn avg_buy_price(&self) -> Option<f64> {
        if self.buy_qty > 0.0 {
            Some(self.buy_notional / self.buy_qty)
        } else {
            None
        }
    }

    fn matched_pnl(&self) -> Option<f64> {
        match (self.avg_buy_price(), self.avg_sell_price()) {
            (Some(buy), Some(sell)) => {
                let matched_qty = self.buy_qty.min(self.sell_qty);
                Some((sell - buy) * matched_qty)
            }
            _ => None,
        }
    }
    fn build_positions(trades: &[Trade]) -> HashMap<String, Position> {
        let mut positions: HashMap<String, Position> = HashMap::new();
        for trade in trades {
            let pos = positions.entry(trade.symbol.clone()).or_default();
            pos.apply(trade);
        }
        positions
    }
}

#[derive(Debug)]
enum Side {
    Buy,
    Sell,
}
#[derive(Debug)]
struct Trade {
    symbol: String,
    side: Side,
    price: f64,
    quantity: f64,
    fee: f64,
}

impl Trade {
    fn notional(&self) -> f64 {
        self.price * self.quantity
    }
    fn cash_flow(&self) -> f64 {
        match self.side {
            Side::Buy => -(self.notional() + self.fee),
            Side::Sell => self.notional() - self.fee,
        }
    }

    fn effective_price(&self) -> f64 {
        match self.side {
            Side::Buy => (self.notional() + self.fee) / self.quantity,
            Side::Sell => (self.notional() - self.fee) / self.quantity,
        }
    }
}

fn total_fees(trades: &[Trade]) -> f64 {
    let mut sum = 0.0;
    for trade in trades {
        sum += trade.fee;
    }
    sum
}

fn total_notional(trades: &[Trade]) -> f64 {
    let mut sum = 0.0;
    for trade in trades {
        sum += trade.notional();
    }
    sum
}

fn net_cash_flow(trades: &[Trade]) -> f64 {
    let mut sum = 0.0;
    for trade in trades {
        sum += trade.cash_flow();
    }
    sum
}

fn count_by_symbol(trades: &[Trade], symbol: &str) -> usize {
    let mut count = 0;
    for trade in trades {
        if trade.symbol == symbol {
            count += 1;
        }
    }
    count
}

fn parse_side(s: &str) -> Result<Side, String> {
    match s.trim().to_ascii_lowercase().as_str() {
        "buy" => Ok(Side::Buy),
        "sell" => Ok(Side::Sell),
        other => Err(format!("未知的交易方向：‘{}’", other)),
    }
}

fn parse_trade_line(line: &str) -> Result<Trade, String> {
    let parts: Vec<&str> = line.split(',').collect();
    if parts.len() != 5 {
        return Err(format!("期望5个字段，实际收到{}个", parts.len()));
    };
    let symbol = parts[0].trim().to_string();
    let side = parse_side(parts[1])?;
    let price = parts[2]
        .trim()
        .parse::<f64>()
        .map_err(|e| format!("价格解析失败‘{}'：{}", parts[2].trim(), e))?;

    let quantity = parts[3]
        .trim()
        .parse::<f64>()
        .map_err(|e| format!("数量解析失败‘{}'：{}", parts[3].trim(), e))?;
    let fee = parts[4]
        .trim()
        .parse::<f64>()
        .map_err(|e| format!("手续费解析失败‘{}'：{}", parts[4].trim(), e))?;

    if price <= 0.0 {
        return Err(format!("价格必须大于 0，实际为 {}", price));
    }
    if quantity <= 0.0 {
        return Err(format!("数量必须大于 0，实际为 {}", quantity));
    }
    if fee <= 0.0 {
        return Err(format!("手续费必须大于 0，实际为 {}", fee));
    }

    Ok(Trade {
        symbol,
        side,
        price,
        quantity,
        fee,
    })
}

fn load_trades(path: &str) -> Result<Vec<Trade>, String> {
    let content = fs::read_to_string(path).map_err(|e| format!("无法读取文件‘{}’：{}", path, e))?;
    let mut trades = Vec::new();
    for (index, line) in content.lines().enumerate() {
        let line_num = index + 1;
        if line_num == 1 || line.trim().is_empty() {
            continue;
        }
        let trade = parse_trade_line(line).map_err(|e| format!("第{}行错误：{}", line_num, e))?;
        trades.push(trade);
    }
    Ok(trades)
}

fn main() {
    let trades = match load_trades("trades.csv") {
        Ok(list) => list,
        Err(err) => {
            eprintln!("加载交易记录失败：{}", err);
            return;
        }
    };

    let positions = Position::build_positions(&trades);
    for (symbol, pos) in &positions {
        println!("==={}===", symbol);
        match pos.matched_pnl() {
            Some(pnl) => println!("毛盈亏：{:.4}", pnl),
            None => println!("毛盈亏：暂无"),
        }

        println!(
            "净持仓：{:.4}, 总手续费：{:.2}",
            pos.net_qty(),
            pos.total_fees,
        );
        match pos.avg_sell_price() {
            Some(price) => println!("卖出均价：{:.2}", price),
            None => println!("卖出均价：暂无卖出记录"),
        }
    }

    for trade in &trades {
        println!("{}", trade.symbol);
        println!("{:?}", trade.side);
        println!("有效价格：{}", trade.effective_price())
    }
    println!("共{}笔交易", trades.len());
    println!("总手续费：{:.2}", total_fees(&trades));
    println!("总成交额：{:.2}", total_notional(&trades));
    println!("总成现金流：{:.2}", net_cash_flow(&trades));
    println!("BTC交易笔数：{}", count_by_symbol(&trades, "BTC-USDT"));
}
