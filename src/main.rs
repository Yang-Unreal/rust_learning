mod model;
mod parser;
mod stats;
use crate::model::Position;
use crate::parser::load_trades;
use crate::stats::{count_by_symbol, net_cash_flow, total_fees, total_notional};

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
            pos.total_fees(),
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
