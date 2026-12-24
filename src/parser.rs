use crate::model::{Side, Trade};
use std::fs;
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
    if symbol.is_empty() {
        return Err("币种为空".to_string());
    }
    if price <= 0.0 {
        return Err(format!("价格必须大于 0，实际为 {}", price));
    }
    if quantity <= 0.0 {
        return Err(format!("数量必须大于 0，实际为 {}", quantity));
    }
    if fee < 0.0 {
        return Err(format!("手续费必须大于等于 0，实际为 {}", fee));
    }

    Ok(Trade {
        symbol,
        side,
        price,
        quantity,
        fee,
    })
}

pub fn load_trades(path: &str) -> Result<Vec<Trade>, String> {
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

#[cfg(test)]
mod tests {
    use super::*; // 导入外层 parser.rs 的所有东西（包括私有函数！）

    #[test]
    fn parses_valid_trade_line() {
        let trade = parse_trade_line("BTC-USDT,buy,95000.0,0.1,0.5").unwrap();
        assert_eq!(trade.symbol, "BTC-USDT");
        assert_eq!(trade.price, 95000.0);
        assert_eq!(trade.quantity, 0.1);
        assert_eq!(trade.fee, 0.5);
    }

    #[test]
    fn rejects_invalid_side() {
        let result = parse_trade_line("BTC-USDT,hold,95000.0,0.1,0.5");
        assert!(result.is_err());
    }
    #[test]
    fn rejects_invalid_price() {
        let result = parse_trade_line("BTC-USDT,buy,-95000.0,0.1,0.5");
        assert!(result.is_err());
    }

    #[test]
    fn rejects_invalid_quantity() {
        let result = parse_trade_line("BTC-USDT,buy,95000.0,-0.1,0.5");
        assert!(result.is_err());
    }
}
