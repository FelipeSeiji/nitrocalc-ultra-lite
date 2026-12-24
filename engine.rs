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
