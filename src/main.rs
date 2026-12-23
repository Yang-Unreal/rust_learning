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
fn main() {
    let trade1 = Trade {
        symbol: String::from("BTC-USDT"),
        side: Side::Buy,
        price: 95000.0,
        quantity: 0.1,
        fee: 0.5,
    };

    let trade2 = Trade {
        symbol: String::from("BTC-USDT"),
        side: Side::Sell,
        price: 80000.0,
        quantity: 0.5,
        fee: 2.0,
    };
    println!("完整记录：\ntrade1: {:?}\ntrade2: {:?}", trade1, trade2);
    println!("美化输出：\ntrade1:\n{:#?}\ntrade2:\n{:#?}", trade1, trade2);
    println!("品种：{},成交价: {}", trade1.symbol, trade1.price);
    println!(
        "trade1 成交额: {:.2}, 现金流: {:.2}, 有效价格： {:.2}",
        trade1.notional(),
        trade1.cash_flow(),
        trade1.effective_price()
    );
    println!(
        "trade2 成交额: {:.2}, 现金流: {:.2}, 有效价格： {:.2}",
        trade2.notional(),
        trade2.cash_flow(),
        trade2.effective_price()
    )
}
