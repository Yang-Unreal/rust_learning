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
}

fn main() {
    let trade1 = Trade {
        symbol: String::from("BTC-USDT"),
        side: Side::Buy,
        price: 95000.0,
        quantity: 0.1,
    };
    println!("完整记录：{:?}", trade1);
    println!("美化输出：{:#?}", trade1);
    println!("品种：{},成交价: {}", trade1.symbol, trade1.price);
}
