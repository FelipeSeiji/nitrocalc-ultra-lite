type R = Result<f64, &'static str>;
fn finite(x: f64) -> R {
    if x.is_finite() {
        Ok(x)
    } else {
        Err("Fora do domínio ou da faixa numérica")
    }
}
fn binary(x: f64, o: char, y: f64) -> R {
    finite(match o {
        '+' => x + y,
        '-' => x - y,
        '*' => x * y,
        '/' if y == 0. => return Err("Divisão por zero"),
        '/' => x / y,
        '^' => unsafe { pow(x, y) },
        _ => return Err("Operador inválido"),
    })
}
fn fun(s: &str, x: f64, a: f64) -> R {
    finite(match s {
        "sin" => unsafe {
            extern "C" {
                fn sin(v: f64) -> f64;
            }
            sin(x * a)
        },
        "cos" => unsafe {
            extern "C" {
                fn cos(v: f64) -> f64;
            }
            cos(x * a)
        },
        "tan"
            if unsafe {
                extern "C" {
                    fn cos(v: f64) -> f64;
                }
                cos(x * a)
            }
            .abs()
                < 1e-15 =>
        {
            return Err("Tangente indefinida")
        }
        "tan" => unsafe {
            extern "C" {
                fn tan(v: f64) -> f64;
            }
            tan(x * a)
        },
        "asin" => {
            (unsafe {
                extern "C" {
                    fn asin(v: f64) -> f64;
                }
                asin(x)
            }) / a
        }
        "acos" => {
            (unsafe {
                extern "C" {
                    fn acos(v: f64) -> f64;
                }
                acos(x)
            }) / a
        }
        "atan" => {
            (unsafe {
                extern "C" {
                    fn atan(v: f64) -> f64;
                }
                atan(x)
            }) / a
        }
        "ln" => unsafe {
            extern "C" {
                fn log(v: f64) -> f64;
            }
            log(x)
        },
        "log" => unsafe {
            extern "C" {
                fn log10(v: f64) -> f64;
            }
            log10(x)
        },
        "sqrt" => unsafe {
            extern "C" {
                fn sqrt(v: f64) -> f64;
            }
            sqrt(x)
        },
        "abs" => x.abs(),
        "exp" => unsafe {
            extern "C" {
                fn exp(v: f64) -> f64;
            }
            exp(x)
        },
        "neg" => -x,
        "%" => x / 100.,
        "!" => {
            if !(0.0..=170.).contains(&x) || x != x as u32 as f64 {
                return Err("Fatorial exige inteiro de 0 a 170");
            }
            (1..=x as u32).fold(1., |v, i| v * i as f64)
        }
        _ => return Err("Função desconhecida"),
    })
}
struct Parser<'a> {
    s: &'a str,
    a: f64,
    ans: f64,
}
impl Parser<'_> {
    fn eat(&mut self, c: char) -> bool {
        if let Some(t) = self.s.strip_prefix(c) {
            self.s = t;
            true
        } else {
            false
        }
    }
    fn expr(&mut self, min: u8) -> R {
        let mut x = if self.eat('-') {
            -self.expr(3)?
        } else if self.eat('+') {
            self.expr(3)?
        } else if self.eat('(') {
            let v = self.expr(0)?;
            if !self.eat(')') {
                return Err("Falta fechar parêntese");
            }
            v
        } else if self.s.starts_with(|c: char| c.is_ascii_alphabetic()) {
            let old = self.s;
            self.s = self.s.trim_start_matches(|c: char| c.is_ascii_alphabetic());
            let name = &old[..old.len() - self.s.len()];
            match name {
                "pi" => core::f64::consts::PI,
                "e" => core::f64::consts::E,
                "ans" => self.ans,
                _ => {
                    if !self.eat('(') {
                        return Err("Falta abrir parêntese");
                    }
                    let v = self.expr(0)?;
                    if !self.eat(')') {
                        return Err("Falta fechar parêntese");
                    }
                    fun(name, v, self.a)?
                }
            }
        } else {
            let old = self.s;
            self.s = self
                .s
                .trim_start_matches(|c: char| c.is_ascii_digit() || c == '.');
            if self.eat('E') || self.eat('e') {
                if !self.eat('-') {
                    self.eat('+');
                }
                self.s = self.s.trim_start_matches(|c: char| c.is_ascii_digit());
            }
            number(&old[..old.len() - self.s.len()])?
        };
        while let Some(o) = self.s.chars().next() {
            let p = match o {
                '+' | '-' => 1,
                '*' | '/' => 2,
                '^' => 3,
                '!' | '%' => 4,
                _ => break,
            };
            if p < min {
                break;
            }
            self.eat(o);
            x = if p == 4 {
                fun(if o == '!' { "!" } else { "%" }, x, self.a)?
            } else {
                binary(x, o, self.expr(if p == 3 { p } else { p + 1 })?)?
            };
        }
        Ok(x)
    }
}
fn eval(s: &str, a: f64, ans: f64) -> R {
    if s.len() > 192 {
        return Err("Máximo de 192 caracteres");
    }
    let mut p = Parser { s, a, ans };
    let x = p.expr(0)?;
    if p.s.is_empty() {
        Ok(x)
    } else {
        Err("Confira os operadores e parênteses")
    }
}
#[derive(Default)]
struct Calc {
    input: String,
    ans: f64,
    mem: f64,
    stack: Vec<f64>,
    rpn: bool,
    angle: usize,
    done: bool,
    hist: Vec<String>,
}
impl Calc {
    fn factor(&self) -> f64 {
        core::f64::consts::PI / [180., core::f64::consts::PI, 200.][self.angle]
    }
    fn run(&mut self, k: &str) -> Result<(), &'static str> {
        match k {
            "AC" => {
                self.stack.clear();
                self.input.clear();
                self.done = false;
                return Ok(());
            }
            "DEL" => {
                self.input.pop();
                self.done = false;
                return Ok(());
            }
            "ANG" => {
                self.angle = (self.angle + 1) % 3;
                return Ok(());
            }
            "MODE" => {
                self.rpn = !self.rpn;
                self.input.clear();
                self.done = false;
                return Ok(());
            }
            "MC" => {
                self.mem = 0.;
                return Ok(());
            }
            "MS" | "M+" => {
                let x = if self.input.is_empty() {
                    if self.rpn {
                        *self.stack.last().ok_or("Pilha vazia")?
                    } else {
                        self.ans
                    }
                } else {
                    eval(&self.input, self.factor(), self.ans)?
                };
                self.mem = if k == "MS" { x } else { finite(self.mem + x)? };
                return Ok(());
            }
            _ => (),
        }
        let bin = matches!(k, "+" | "-" | "*" | "/" | "^");
        let unary = matches!(
            k,
            "sin"
                | "cos"
                | "tan"
                | "asin"
                | "acos"
                | "atan"
                | "sqrt"
                | "ln"
                | "log"
                | "exp"
                | "abs"
                | "!"
                | "%"
                | "neg"
        );
        if k == "=" || self.rpn && (bin || unary || matches!(k, "swap" | "drop" | "dup")) {
            let mut trace = self.input.clone();
            let x = if self.rpn {
                let mut st = self.stack.clone();
                if !self.input.is_empty() {
                    st.push(eval(&self.input, self.factor(), self.ans)?);
                }
                let y = st.pop().ok_or("Pilha vazia")?;
                trace = fmt(y) + " " + k;
                let v = if bin || k == "swap" {
                    let x = st.pop().ok_or("São necessários dois valores")?;
                    trace = fmt(x) + " " + &trace;
                    if k == "swap" {
                        st.push(y);
                        x
                    } else {
                        binary(x, k.chars().next().unwrap(), y)?
                    }
                } else if unary {
                    fun(k, y, self.factor())?
                } else if k == "drop" {
                    self.stack = st;
                    self.input.clear();
                    self.ans = self.stack.last().copied().unwrap_or(0.);
                    return Ok(());
                } else {
                    if k == "dup" || self.input.is_empty() {
                        st.push(y)
                    }
                    y
                };
                if st.len() >= 32 {
                    return Err("Pilha cheia");
                }
                st.push(v);
                self.stack = st;
                v
            } else {
                if self.input.is_empty() {
                    return Ok(());
                }
                eval(&self.input, self.factor(), self.ans)?
            };
            self.ans = x;
            self.done = true;
            self.input.clear();
            self.hist.push(trace + "  =  " + &fmt(x));
            if self.hist.len() > 20 {
                self.hist.remove(0);
            }
            return Ok(());
        }
        if self.input.len() + 40 > 192 {
            return Err("Limite de entrada atingido");
        }
        if self.done && !self.rpn && (bin || matches!(k, "!" | "%")) {
            self.input = "ans".into()
        }
        if k == "neg" {
            if self.input.starts_with('-') {
                self.input.remove(0);
            } else if self.input.is_empty() && self.done {
                self.input = "-ans".into()
            } else {
                self.input.insert(0, '-');
            }
        } else if k == "MR" {
            self.input
                .push_str(&(String::from("(") + &exact(self.mem) + ")"))
        } else if unary && !matches!(k, "!" | "%") {
            self.input = if self.done {
                String::from(k) + "(ans)"
            } else {
                self.input.clone() + k + "("
            }
        } else {
            self.input.push_str(k)
        }
        self.done = false;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn priority() {
        for (s, x) in [
            ("2+3*4", 14.),
            ("2^3^2", 512.),
            ("-2^2", -4.),
            ("5!", 120.),
            ("1E-3", 0.001),
            ("sqrt(81)", 9.),
            ("50%", 0.5),
        ] {
            assert_eq!(eval(s, 1., 0.), Ok(x))
        }
    }
    #[test]
    fn errors() {
        for s in [
            "1/0", "171!", "(-2)!", "ln(0)", "1E", "sqrt(-1)", "2(3)", "1..2", "1e999",
        ] {
            assert!(eval(s, 1., 0.).is_err())
        }
        assert!(eval("170!", 1., 0.).is_ok())
    }
    #[test]
    fn angles() {
        let mut m = Calc::default();
        for s in ["sin(90)", "sin(pi/2)", "sin(100)"] {
            assert!((eval(s, m.factor(), 0.).unwrap() - 1.).abs() < 1e-12);
            m.run("ANG").unwrap()
        }
    }
    #[test]
    fn rpn() {
        let mut m = Calc::default();
        for k in ["MODE", "2", "=", "3", "+", "0"] {
            m.run(k).unwrap()
        }
        assert!(m.run("/").is_err());
        assert_eq!(m.stack, [5.]);
        assert_eq!(m.input, "0");
        m.run("DEL").unwrap();
        assert!(m.run("+").is_err());
        assert_eq!(m.stack, [5.]);
        for _ in 0..31 {
            m.run("dup").unwrap()
        }
        assert!(m.run("dup").is_err());
        assert_eq!(m.stack.len(), 32)
    }
    #[test]
    fn memory() {
        let mut m = Calc::default();
        for k in ["4", "MS", "AC", "MR", "*", "2", "="] {
            m.run(k).unwrap()
        }
        assert_eq!(m.ans, 8.)
    }
}

#[cfg(test)]
mod scientific_tests {
    use super::*;
    #[test]
    fn integer_reference() {
        for a in -50..50 {
            for b in 1..=100 {
                let s = format!("({a}+{b})*({a}-{b})");
                assert_eq!(eval(&s, 1., 0.), Ok((a * a - b * b) as f64), "{s}");
            }
        }
    }
    #[test]
    fn scientific() {
        for (s, y) in [
            ("sin(30)", 0.5),
            ("cos(60)", 0.5),
            ("tan(45)", 1.),
            ("asin(0.5)", 30.),
            ("acos(0)", 90.),
            ("atan(1)", 45.),
            ("ln(e)", 1.),
            ("log(1000)", 3.),
            ("exp(0)", 1.),
            ("sqrt(3^2+4^2)", 5.),
            ("abs(-42)", 42.),
            ("0!", 1.),
            ("10!", 3628800.),
            ("2^-3", 0.125),
            ("200*15%", 30.),
            ("ans/7", 6.),
            ("(2+3)*4", 20.),
            ("1.25E+3/5", 250.),
            ("0.1+0.2", 0.3),
            ("8/4/2", 1.),
        ] {
            let x = eval(s, Calc::default().factor(), 42.).unwrap();
            assert!((x - y).abs() < 1e-11, "{s} = {x}");
        }
    }
    #[test]
    fn invalid_and_recovery() {
        for s in [
            "tan(90)",
            "acos(2)",
            "asin(-2)",
            "(3+4",
            "2.5!",
            "0^-2",
            "exp(1000)",
            "1/(-0)",
            "(-4)^0.5",
            "1+",
            "()",
        ] {
            assert!(eval(s, Calc::default().factor(), 0.).is_err(), "{s}");
        }
        let mut m = Calc::default();
        for k in ["6", "MS", "/", "0"] {
            m.run(k).unwrap()
        }
        assert!(m.run("=").is_err());
        assert_eq!(m.mem, 6.);
        assert!(m.hist.is_empty());
        for k in ["DEL", "2", "=", "M+", "AC", "MR", "="] {
            m.run(k).unwrap()
        }
        assert_eq!(m.ans, 9.);
    }
    #[test]
    fn extended_rpn() {
        let mut m = Calc::default();
        for k in [
            "MODE", "3", "=", "4", "=", "swap", "-", "dup", "+", "5", "*", "sqrt",
        ] {
            m.run(k).unwrap()
        }
        assert_eq!(m.stack, [10f64.sqrt()]);
        for k in ["neg"] {
            m.run(k).unwrap()
        }
        let old = m.stack.clone();
        assert!(m.run("sqrt").is_err());
        assert_eq!(m.stack, old);
        m.run("drop").unwrap();
        assert!(m.stack.is_empty());
    }
}
