use num_bigint::{BigInt, Sign};
use num_integer::Integer;
use std::process::Command;

fn number(s: &str) -> Option<BigInt> {
    let negative = s.starts_with('-');
    let s = s.strip_prefix(['-', '+']).unwrap_or(s).to_ascii_lowercase();
    let (radix, digits) = match s.get(..2) {
        Some("0x") => (16, &s[2..]),
        Some("0b") => (2, &s[2..]),
        Some("0o") => (8, &s[2..]),
        _ => (10, s.as_str()),
    };
    if digits.starts_with(['-', '+']) {
        return None;
    }
    let n = BigInt::parse_bytes(digits.as_bytes(), radix)?;
    Some(if negative { -n } else { n })
}
fn compute(expr: &str) -> Option<String> {
    let mut words = expr.split_whitespace();
    let mut x = number(words.next()?)?;
    if let Some(op) = words.next() {
        let y = number(words.next()?)?;
        if words.next().is_some() {
            return None;
        }
        x = match op {
            "+" => x + y,
            "-" => x - y,
            "*" => x * y,
            "//" if y != BigInt::ZERO => x.div_floor(&y),
            "%" if y != BigInt::ZERO => x.mod_floor(&y),
            "&" => x & y,
            "|" => x | y,
            "^" => x ^ y,
            "<<" | ">>" => {
                let count = usize::try_from(y).ok()?;
                if count > 1024 {
                    return None;
                }
                if op == "<<" {
                    x << count
                } else {
                    x >> count
                }
            }
            _ => return None,
        };
    }
    let sign = if x.sign() == Sign::Minus { "-" } else { "" };
    let m = x.magnitude();
    Some(format!(
        "Decimal   {x}\nHexadecimal   {sign}{m:#x}\nOctal   {sign}{m:#o}\nBinário   {sign}{m:#b}"
    ))
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut value = std::env::args().skip(1).collect::<Vec<_>>().join(" ");
    let error = "Verifique os números e o operador.";
    if !value.is_empty() {
        println!("{}", compute(&value).ok_or(error)?);
        return Ok(());
    }
    value = "0xFF + 0b10".into();
    let mut result = String::new();
    loop {
        let r=Command::new("kdialog").args(["--title","NitroCalc • Programador","--inputbox",&format!("{result}\nDigite um inteiro ou operação com espaços. Ex. 0xFF + 0b10\nOperadores  + - * // % & | ^ << >>"),&value]).output()?;
        if !r.status.success() {
            return Ok(());
        }
        value = String::from_utf8(r.stdout)?.trim().into();
        result = compute(&value).unwrap_or_else(|| error.into());
    }
}
