use rust_decimal::Decimal;
use crate::calc::error::CalcResult;

mod token;
mod tokenizer;
mod ast;
mod error;
mod parser;

pub fn calculate(expression: &str) -> CalcResult<Decimal> {
    let mut parser = parser::Parser::new(expression)?;
    let ast = parser.parse()?;

    Ok(ast.eval())
}

#[cfg(test)]
mod tests {
    use rust_decimal::dec;
    use super::*;

    #[test]
    fn test_calculate() {
        assert_eq!(calculate("1 + 2").unwrap(), dec!(3));
        assert_eq!(calculate("1 - 2").unwrap(), dec!(-1));
        assert_eq!(calculate("1 * 2").unwrap(), dec!(2));
        assert_eq!(calculate("1 / 2").unwrap(), dec!(0.5));
        assert_eq!(calculate("1 ^ 2").unwrap(), dec!(1));
        assert_eq!(calculate("-1").unwrap(), dec!(-1));
        assert_eq!(calculate("-1 + 2").unwrap(), dec!(1));
        assert_eq!(calculate("-1 - 2").unwrap(), dec!(-3));
        assert_eq!(calculate("-1 * 2").unwrap(), dec!(-2));
        assert_eq!(calculate("-1 / 2").unwrap(), dec!(-0.5));
        assert_eq!(calculate("-1 ^ 2").unwrap(), dec!(1));
        assert_eq!(calculate("3 - (2+3) * 2 - 1 * (-3 *3)").unwrap(), dec!(2));
    }
}
