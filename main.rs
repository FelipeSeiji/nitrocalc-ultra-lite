#![no_std]
#![no_main]
mod adaptive;
extern crate alloc;
use alloc::{ffi::CString, string::String, vec::Vec};
use core::ffi::CStr;
use core::fmt::Write;
type P = *mut i8;
type S = *const i8;
const NIL: P = core::ptr::null_mut();
extern "C" {
    fn malloc(n: usize) -> P;
    fn free(p: P);
    fn abort() -> !;
    fn snprintf(p: P, n: usize, f: S, ...) -> i32;
    fn strtod(s: S, end: *mut P) -> f64;
    fn pow(x: f64, y: f64) -> f64;
}
mod runtime {
    use super::*;
    use core::alloc::{GlobalAlloc, Layout};
    struct Heap;
    extern "C" {
        fn aligned_alloc(a: usize, n: usize) -> P;
    }
    unsafe impl GlobalAlloc for Heap {
        unsafe fn alloc(&self, l: Layout) -> *mut u8 {
            if l.align() <= 16 {
                malloc(l.size()).cast()
            } else {
                aligned_alloc(l.align(), l.pad_to_align().size()).cast()
            }
        }
        unsafe fn dealloc(&self, p: *mut u8, _: Layout) {
            free(p.cast())
        }
    }
    #[global_allocator]
    static A: Heap = Heap;
    #[panic_handler]
    fn panic(_: &core::panic::PanicInfo) -> ! {
        unsafe { abort() }
    }
    #[no_mangle]
    extern "C" fn rust_eh_personality() {}
}
fn c(s: &str) -> CString {
    CString::new(s).unwrap()
}
fn number(s: &str) -> R {
    // The parser caps expressions at 192 bytes. Keep the terminator local.
    if s.len() > 192 {
        return Err("Número incompleto");
    }
    let mut tmp = [0u8; 193];
    tmp[..s.len()].copy_from_slice(s.as_bytes());
    let t = tmp.as_ptr().cast::<i8>();
    let mut end = NIL;
    let x = unsafe { strtod(t, &mut end) };
    if s.is_empty() || end != t.wrapping_add(s.len()).cast_mut() {
        Err("Número incompleto")
    } else {
        finite(x)
    }
}
fn print(x: f64, prec: i32) -> String {
    let mut buf = [0i8; 48];
    unsafe {
        snprintf(buf.as_mut_ptr(), 48, c"%.*g".as_ptr(), prec, x);
        CStr::from_ptr(buf.as_ptr()).to_str().unwrap().into()
    }
}
fn fmt(x: f64) -> String {
    print(x, 15)
}
include!("engine.rs");
const ROWS: &str = "MODE ANG HIST COPY DEL AC
MS MR M+ MC ( )
sin cos tan asin acos atan
sqrt ^ ! ln log exp
7 8 9 / % abs
4 5 6 * pi e
1 2 3 - E ans
neg 0 . + =";
type Id = u64;
type Event = [u64; 24];
extern "C" {
    fn getenv(s: S) -> P;
    fn open(s: S, f: i32) -> i32;
    fn read(fd: i32, p: P, n: usize) -> isize;
    fn close(fd: i32);
    fn XOpenDisplay(s: S) -> P;
    fn XDefaultRootWindow(d: P) -> Id;
    fn XCreateSimpleWindow(
        d: P,
        r: Id,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        b: i32,
        border: Id,
        bg: Id,
    ) -> Id;
    fn XSelectInput(d: P, w: Id, m: i64);
    fn XStoreName(d: P, w: Id, s: S);
    fn XSetWMProtocols(d: P, w: Id, a: *mut Id, n: i32);
    fn XInternAtom(d: P, s: S, b: i32) -> Id;
    fn XMapWindow(d: P, w: Id);
    fn XCreateGC(d: P, w: Id, m: Id, p: P) -> P;
    fn XSetForeground(d: P, g: P, col: Id);
    fn XFillRectangle(d: P, w: Id, g: P, x: i32, y: i32, a: i32, b: i32);
    fn XFillArc(d: P, w: Id, g: P, x: i32, y: i32, a: i32, b: i32, start: i32, angle: i32);
    fn XLoadQueryFont(d: P, s: S) -> P;
    fn XFreeFontInfo(names: P, font: P, count: i32);
    fn XEventsQueued(d: P, mode: i32) -> i32;
    fn XSetFont(d: P, g: P, f: Id);
    fn XTextWidth(f: P, s: S, n: i32) -> i32;
    fn XDrawString(d: P, w: Id, g: P, x: i32, y: i32, s: S, n: i32);
    fn XPeekEvent(d: P, e: *mut Event) -> i32;
    fn XNextEvent(d: P, e: *mut Event);
    fn XkbLookupKeySym(d: P, code: u8, state: u32, mods: *mut u32, sym: *mut Id) -> i32;
    fn XKeysymToString(k: Id) -> S;
    fn XSetSelectionOwner(d: P, a: Id, w: Id, t: Id);
    fn XChangeProperty(d: P, w: Id, p: Id, t: Id, f: i32, m: i32, b: S, n: i32);
    fn XSendEvent(d: P, w: Id, b: i32, m: i64, e: *mut Event);
}
unsafe fn config(file: &str, default: &str) -> String {
    let home = getenv(c"HOME".as_ptr());
    if !home.is_null() {
        let home = CStr::from_ptr(home).to_str().unwrap_or("");
        for dir in ["/.config/nitro-ultra/", "/.config/nitrocalc/"] {
            let fd = open(c(&(String::from(home) + dir + file)).as_ptr(), 0);
            if fd >= 0 {
                let mut buf = Vec::<u8>::with_capacity(16384);
                let n = read(fd, buf.as_mut_ptr().cast(), buf.capacity());
                close(fd);
                if n > 0 {
                    // read initialized exactly n bytes; its bound is the allocated capacity.
                    buf.set_len(n as usize);
                    return core::str::from_utf8(&buf).unwrap_or(default).into();
                }
            }
        }
    }
    default.into()
}
fn setting<'a>(cfg: &'a str, k: &str) -> Option<&'a str> {
    cfg.lines()
        .filter_map(|s| s.split_once('='))
        .find(|(a, _)| *a == k)
        .map(|(_, b)| b)
}
fn rule<'a>(css: &'a str, k: &str) -> &'a str {
    css.split('}')
        .find_map(|v| {
            let (s, b) = v.split_once('{')?;
            s.rsplit(';')
                .next()
                .unwrap_or("")
                .split(',')
                .any(|a| a.trim_ascii() == k)
                .then_some(b)
        })
        .unwrap_or("")
}
fn prop<'a>(r: &'a str, k: &str) -> &'a str {
    r.split(';')
        .filter_map(|v| v.split_once(':'))
        .find(|(a, _)| a.trim_ascii() == k)
        .map_or("", |(_, b)| b.trim_ascii())
}
fn px(s: &str, d: i32) -> i32 {
    s.split_ascii_whitespace()
        .find_map(|x| x.strip_suffix("px")?.parse::<i32>().ok())
        .unwrap_or(d)
        .clamp(0, 300)
}
fn color(css: &str, s: &str, d: Id) -> Id {
    let v = if let Some(n) = s.strip_prefix('@') {
        css.split(';')
            .find_map(|a| {
                a.trim_ascii()
                    .strip_prefix("@define-color ")?
                    .strip_prefix(n)?
                    .strip_prefix(' ')
            })
            .unwrap_or("")
    } else {
        s
    };
    if v == "white" {
        return 0xffffff;
    }
    Id::from_str_radix(v.trim_ascii().trim_start_matches('#'), 16).unwrap_or(d)
}
#[derive(Clone, Copy)]
struct Style {
    bg: Id,
    fg: Id,
    font: Id,
    widths: &'static [u8; 256],
    size: i32,
    r: i32,
}
type Font = (Id, &'static [u8; 256]);
unsafe fn style(d: P, css: &str, r: &str, base: Style, fallback: &mut Option<Font>) -> Style {
    let mut f = prop(r, "font");
    if f.is_empty() {
        f = prop(rule(css, "button"), "font");
    }
    let size = px(prop(r, "font-size"), px(f, base.size)).clamp(8, 64);
    let family = match f.split_ascii_whitespace().last() {
        Some("Monospace") => "courier",
        Some("Serif") => "times",
        Some("Sans") | None => "helvetica",
        Some(x) => x,
    };
    let name = String::from("-*-")
        + family
        + if f.contains("normal") {
            "-medium-r-normal--"
        } else {
            "-bold-r-normal--"
        }
        + &fmt(size as f64)
        + "-*-*-*-*-*-iso8859-1";
    let (font, widths) = if size == base.size && prop(r, "font").is_empty() && base.font != 0 {
        (base.font, base.widths)
    } else {
        let mut raw = XLoadQueryFont(d, c(&name).as_ptr());
        let missing = raw.is_null();
        if missing && fallback.is_some() {
            fallback.unwrap()
        } else {
            if raw.is_null() {
                raw = XLoadQueryFont(d, c"fixed".as_ptr())
            }
            if raw.is_null() {
                return base;
            }
            // XFreeFontInfo leaves the server font open until X11 disconnects.
            // The fixed startup palette owns one small advance table per font.
            let fid = *raw.cast::<Id>().add(1);
            let table = alloc::boxed::Box::leak(alloc::boxed::Box::new([0u8; 256]));
            for (i, item) in table.iter_mut().enumerate() {
                *item = XTextWidth(raw, &(i as i8), 1).clamp(0, 255) as u8;
            }
            XFreeFontInfo(NIL, raw, 1);
            let loaded: Font = (fid, &*table);
            if missing {
                *fallback = Some(loaded);
            }
            loaded
        }
    };
    Style {
        bg: color(css, prop(r, "background"), base.bg),
        fg: color(css, prop(r, "color"), base.fg),
        font,
        widths,
        size,
        r: px(prop(r, "border-radius"), base.r),
    }
}
fn integer(s: &str) -> Option<i64> {
    for (prefix, base) in [("0x", 16), ("0o", 8), ("0b", 2)] {
        if let Some(n) = s.strip_prefix(prefix) {
            return i64::from_str_radix(n, base).ok();
        }
    }
    s.parse().ok()
}
fn evaluate(s: &str) -> Option<i64> {
    let mut it = s.split_ascii_whitespace();
    let x = integer(it.next()?)?;
    let Some(op) = it.next() else { return Some(x) };
    let y = integer(it.next()?)?;
    if it.next().is_some() {
        return None;
    }
    match op {
        "+" => x.checked_add(y),
        "-" => x.checked_sub(y),
        "*" => x.checked_mul(y),
        "/" | "//" => x.checked_div(y),
        "%" => x.checked_rem(y),
        "&" => Some(x & y),
        "|" => Some(x | y),
        "^" => Some(x ^ y),
        "<<" => x.checked_shl(y.try_into().ok()?),
        ">>" => x.checked_shr(y.try_into().ok()?),
        _ => None,
    }
}
struct View {
    bases: Option<String>,
    d: P,
    w: Id,
    g: P,
    width: i32,
    height: i32,
    gap: i32,
    styles: Vec<Style>,
    history: bool,
    hover: i32,
    down: i32,
    copy: String,
    clip: Id,
}
fn action(i: usize, rpn: bool) -> &'static str {
    // Compute the boundaries at build time, leaving no allocated lookup table.
    const OFF: [u8; 48] = {
        let mut a = [0; 48];
        let b = ROWS.as_bytes();
        let mut j = 0;
        let mut n = 1;
        while j < b.len() {
            if b[j] == b' ' || b[j] == b'\n' {
                a[n] = (j + 1) as u8;
                n += 1;
            }
            j += 1;
        }
        a[47] = (b.len() + 1) as u8;
        a
    };
    if i >= 47 {
        return "";
    }
    let k = &ROWS[OFF[i] as usize..OFF[i + 1] as usize - 1];
    if rpn {
        match k {
            "(" => "swap",
            ")" => "drop",
            "ans" => "dup",
            _ => k,
        }
    } else {
        k
    }
}
impl View {
    fn top(&self) -> i32 {
        if self.history { 200 } else { 94 }.min(self.height - 160)
    }
    fn cell(&self) -> i32 {
        (self.width - 16) / 6
    }
    fn row(&self) -> i32 {
        (self.height - self.top() - 8) / 8
    }
    fn hit(&self, x: i32, y: i32) -> i32 {
        if x < 8 || y < self.top() || x >= 8 + 6 * self.cell() || y >= self.top() + 8 * self.row() {
            return -1;
        }
        let a = if y >= self.top() + 7 * self.row() && x >= 8 + 4 * self.cell() {
            self.gap
        } else {
            (x - 8) % self.cell()
        };
        let b = (y - self.top()) % self.row();
        if a < self.gap || b < self.gap || a >= self.cell() - self.gap || b >= self.row() - self.gap
        {
            return -1;
        }
        (((y - self.top()) / self.row()) * 6 + (x - 8) / self.cell()).min(46)
    }
    unsafe fn rect(&self, x: i32, y: i32, a: i32, b: i32, bg: Id, r: i32) {
        if a <= 0 || b <= 0 {
            return;
        }
        let r = r.min(a / 2).min(b / 2);
        let (d, p, g) = (self.d, self.w, self.g);
        XSetForeground(d, g, bg);
        XFillRectangle(d, p, g, x + r, y, a - 2 * r, b);
        if r > 0 {
            XFillRectangle(d, p, g, x, y + r, a, b - 2 * r);
            for i in [x, x + a - 2 * r] {
                for j in [y, y + b - 2 * r] {
                    XFillArc(d, p, g, i, j, 2 * r, 2 * r, 0, 360 * 64)
                }
            }
        }
    }
    unsafe fn text(&self, s: &str, x: i32, y: i32, w: i32, t: Style, right: bool) {
        if t.font == 0 {
            return;
        }
        let mut buf = [0u8; 512];
        let mut n = 0;
        for ch in s.chars().take(512) {
            buf[n] = ch as u8;
            n += 1
        }
        let mut width = 0;
        let mut start = n;
        while start > 0 {
            let next = width + t.widths[buf[start - 1] as usize] as i32;
            if next > w {
                break;
            }
            width = next;
            start -= 1;
        }
        XSetFont(self.d, self.g, t.font);
        XSetForeground(self.d, self.g, t.fg);
        XDrawString(
            self.d,
            self.w,
            self.g,
            x + if right { w - width } else { (w - width) / 2 },
            y + t.size / 3,
            buf.as_ptr().add(start).cast(),
            (n - start) as i32,
        )
    }
    unsafe fn button(&self, m: &Calc, i: i32) {
        if i < 0 {
            return;
        }
        let x = 8 + i % 6 * self.cell();
        let y = self.top() + i / 6 * self.row();
        let w = self.cell() * if i == 46 { 2 } else { 1 };
        let h = self.row();
        let k = action(i as usize, m.rpn);
        let mut t = self.styles[match k {
            "=" => 6,
            "AC" | "DEL" => 5,
            "+" | "-" | "*" | "/" => 4,
            _ if i < 6 => 2,
            _ if k.as_bytes()[0].is_ascii_digit() || k == "." || k == "neg" => 3,
            _ => 1,
        }];
        if self.hover == i || self.down == i {
            let a = self.styles[if self.down == i { 8 } else { 7 }];
            t.bg = a.bg;
            t.fg = a.fg
        }
        let s = match k {
            "MODE" => {
                if m.rpn {
                    "RPN"
                } else {
                    "ALG"
                }
            }
            "ANG" => ["DEG", "RAD", "GRAD"][m.angle],
            "COPY" => "Copiar",
            "HIST" => "Hist.",
            "DEL" => "Del",
            "neg" => "±",
            "sqrt" => "sqrt",
            "*" => "×",
            "/" => "÷",
            "^" => "x^y",
            "=" if m.rpn => "Enter",
            _ => k,
        };
        let g = self.gap;
        self.rect(x + g, y + g, w - 2 * g, h - 2 * g, t.bg, t.r);
        self.text(s, x, y + h / 2, w - 2, t, false);
    }
    unsafe fn draw(&self, m: &Calc, msg: &str, full: bool) {
        let h = if full { self.height } else { self.top() };
        self.rect(0, 0, self.width, h, self.styles[0].bg, 0);
        if let Some(s) = &self.bases {
            self.text(
                "F6 Bases   0xff + 0b10   Enter: copiar   Esc: voltar",
                12,
                18,
                self.width - 24,
                self.styles[9],
                false,
            );
            self.text(s, 12, 40, self.width - 24, self.styles[9], false);
            let line = match evaluate(s) {
                Some(n) => {
                    let mut l = String::new();
                    let _ = write!(l, "Dec {n}  Hex {n:X}  Oct {n:o}  Bin {n:b}");
                    l
                }
                None => "Separe operandos e operador com espacos".into(),
            };
            self.text(&line, 12, 65, self.width - 24, self.styles[9], false);
            if full {
                for i in 0..47 {
                    self.button(m, i)
                }
            }
            return;
        }
        let mut top = if !msg.is_empty() {
            String::from(msg)
        } else if m.rpn {
            let mut v = String::from("RPN [") + &fmt(m.stack.len() as f64) + "]";
            for x in m.stack.iter().skip(m.stack.len().saturating_sub(3)) {
                v.push_str("   ");
                v.push_str(&fmt(*x))
            }
            v
        } else {
            m.hist
                .last()
                .cloned()
                .unwrap_or_else(|| "NitroCalc  /  F6 Bases".into())
        };
        top.push_str("     M  ");
        top.push_str(&fmt(m.mem));
        let w = self.width - 32;
        self.text(&top, 16, 21, w, self.styles[9], true);
        let formatted;
        let result = if m.input.is_empty() {
            formatted = fmt(value(m));
            &formatted
        } else {
            &m.input
        };
        self.text(result, 16, 60, w, self.styles[10], true);
        if self.history {
            for (i, s) in m.hist.iter().rev().take(5).enumerate() {
                self.text(s, 16, 94 + i as i32 * 21, w, self.styles[11], true)
            }
        }
        if full {
            for i in 0..47 {
                self.button(m, i)
            }
        }
    }
}
fn value(m: &Calc) -> f64 {
    if m.rpn {
        m.stack.last().copied().unwrap_or(0.)
    } else if m.done {
        m.ans
    } else {
        0.
    }
}
unsafe fn selection(v: &View, e: &Event) {
    let d = v.d;
    let targets = XInternAtom(d, c"TARGETS".as_ptr(), 0);
    let utf = XInternAtom(d, c"UTF8_STRING".as_ptr(), 0);
    let mut res = [0; 24];
    res[0] = 31;
    res[3] = d as u64;
    res[4] = e[5];
    res[5] = e[6];
    res[6] = e[7];
    res[8] = e[9];
    let p = if e[8] == 0 { e[7] } else { e[8] };
    if e[7] == targets {
        XChangeProperty(d, e[5], p, 4, 32, 0, [targets, utf, 31].as_ptr().cast(), 3);
        res[7] = p
    } else if e[7] == utf || e[7] == 31 {
        XChangeProperty(
            d,
            e[5],
            p,
            e[7],
            8,
            0,
            v.copy.as_ptr().cast(),
            v.copy.len() as i32,
        );
        res[7] = p
    }
    XSendEvent(d, e[5], 0, 0, &mut res);
}
fn key<'a>(s: &'a str, cfg: &'a str) -> &'a str {
    let s = s.strip_prefix("KP_").unwrap_or(s);
    setting(cfg, s).unwrap_or(match s {
        "Return" | "Enter" | "equal" => "=",
        "BackSpace" => "DEL",
        "Escape" => "AC",
        "plus" | "Add" => "+",
        "minus" | "Subtract" => "-",
        "asterisk" | "Multiply" => "*",
        "slash" | "Divide" => "/",
        "period" | "comma" | "Decimal" | "Separator" => ".",
        "parenleft" => "(",
        "parenright" => ")",
        "asciicircum" => "^",
        "exclam" => "!",
        "percent" => "%",
        _ => s,
    })
}
#[no_mangle]
unsafe extern "C" fn main() -> i32 {
    let d = XOpenDisplay(NIL);
    if d.is_null() {
        return 1;
    }
    let css = config("theme.css", include_str!("theme.css"));
    let cfg = config("keys.conf", include_str!("keys.conf"));
    let mut m = Calc::default();
    m.rpn = setting(&cfg, "mode") == Some("RPN");
    m.angle = match setting(&cfg, "angle") {
        Some("RAD") => 1,
        Some("GRAD") => 2,
        _ => 0,
    };
    let b = rule(&css, "button");
    let gap = px(prop(b, "margin"), 3).min(14);
    let extra = 2 * (gap + px(prop(b, "padding"), 4).min(20));
    let width = 16 + 6 * (px(prop(b, "min-width"), 52).max(48) + extra);
    let height = 102 + 8 * (px(prop(b, "min-height"), 38).max(28) + extra);
    let base = Style {
        bg: color(&css, prop(rule(&css, "window"), "background"), 0x11151e),
        fg: color(&css, "@ink", 0xe0e7f5),
        font: 0,
        widths: &[0; 256],
        size: 15,
        r: 0,
    };
    let mut styles = Vec::with_capacity(12);
    styles.push(base);
    // Several XLFD sizes can be absent. Load the fallback only once.
    let mut fallback = None;
    let bt = style(d, &css, b, base, &mut fallback);
    for k in [
        "#fn",
        "#tool",
        "#digit",
        "#op",
        "#clear",
        "#equals",
        "button:hover",
        "button:active",
        "#info",
        "#result",
        "#history",
    ] {
        let r = rule(&css, k);
        if k == "#history" && r == rule(&css, "#info") {
            styles.push(styles[9]);
        } else {
            styles.push(style(d, &css, r, bt, &mut fallback))
        }
    }
    drop(css);
    let w = XCreateSimpleWindow(d, XDefaultRootWindow(d), 0, 0, width, height, 0, 0, base.bg);
    XStoreName(d, w, c"NitroCalc Ultra Lite".as_ptr());
    let mut delete = XInternAtom(d, c"WM_DELETE_WINDOW".as_ptr(), 0);
    XSetWMProtocols(d, w, &mut delete, 1);
    XSelectInput(d, w, 1 | 4 | 8 | 32 | 64 | 32768 | 131072);
    let g = XCreateGC(d, w, 0, NIL);
    let mut v = View {
        bases: None,
        d,
        w,
        g,
        width,
        height,
        gap,
        styles,
        history: false,
        hover: -1,
        down: -1,
        copy: String::new(),
        clip: XInternAtom(d, c"CLIPBOARD".as_ptr(), 0),
    };
    XMapWindow(d, w);
    let mut msg = "";
    // Merge queued changes, with a bounded batch for continuous input.
    let mut pending = 0u16;
    let mut limit = 96;
    let mut full = false;
    loop {
        if pending > 0 && (pending >= limit || XEventsQueued(d, 1) == 0) {
            v.draw(&m, msg, full);
            full = false;
            pending = 0;
        }
        let mut e = [0; 24];
        XNextEvent(d, &mut e);
        if matches!(e[0] as i32, 6 | 12 | 22) && pending == 0 {
            limit = if adaptive::pressure() != 0 { 384 } else { 96 };
        }
        // Keep the last pointer position without swallowing clicks or keys.
        if e[0] as i32 == 6 {
            for _ in 0..limit {
                if XEventsQueued(d, 1) == 0 {
                    break;
                }
                let mut next = [0; 24];
                XPeekEvent(d, &mut next);
                if next[0] as i32 != 6 {
                    break;
                }
                XNextEvent(d, &mut e);
            }
        }
        let pos = if matches!(e[0] as i32, 4..=6) {
            v.hit(e[8] as i32, (e[8] >> 32) as i32)
        } else {
            -1
        };
        let k = match e[0] as i32 {
            33 if e[7] == delete => break,
            17 => break,
            30 => {
                selection(&v, &e);
                continue;
            }
            22 => {
                let a = (e[7] as i32).clamp(240, 4096);
                let b = ((e[7] >> 32) as i32).clamp(320, 4096);
                if (a, b) != (v.width, v.height) {
                    v.width = a;
                    v.height = b;
                    full = true;
                    pending += 1;
                }
                continue;
            }
            12 if e[7] as i32 != 0 => continue,
            12 => {
                full = true;
                pending += 1;
                continue;
            }
            6 | 8 => {
                let old = v.hover;
                v.hover = if e[0] as i32 == 8 { -1 } else { pos };
                if old != v.hover && !full {
                    v.button(&m, old);
                    v.button(&m, v.hover)
                }
                continue;
            }
            4 => {
                if e[10] >> 32 == 1 {
                    v.down = pos;
                    v.button(&m, pos)
                }
                continue;
            }
            5 => {
                let old = v.down;
                v.down = -1;
                v.button(&m, old);
                if old != pos || old < 0 {
                    continue;
                }
                action(old as usize, m.rpn)
            }
            2 => {
                let mut sym = 0;
                let mut mods = 0;
                if XkbLookupKeySym(d, (e[10] >> 32) as u8, e[10] as u32, &mut mods, &mut sym) == 0 {
                    continue;
                }
                let p = XKeysymToString(sym);
                if p.is_null() {
                    continue;
                }
                key(CStr::from_ptr(p).to_str().unwrap_or(""), &cfg)
            }
            _ => continue,
        };
        if k == "F6" || (v.bases.is_some() && k == "AC") {
            v.bases = if v.bases.is_some() {
                None
            } else {
                Some(String::new())
            };
            v.draw(&m, "", true);
            continue;
        }
        if let Some(s) = &mut v.bases {
            match k {
                "DEL" => {
                    s.pop();
                }
                "=" | "COPY" => {
                    if let Some(n) = evaluate(s) {
                        v.copy.clear();
                        let _ = write!(v.copy, "{n}");
                        XSetSelectionOwner(d, v.clip, w, 0);
                        *s = v.copy.clone();
                    }
                }
                _ if s.len() < 62 => {
                    let part = match k {
                        "space" => " ",
                        "ampersand" => "&",
                        "bar" => "|",
                        "less" => "<",
                        "greater" => ">",
                        _ if k.len() == 1 => k,
                        _ => "",
                    };
                    s.push_str(part)
                }
                _ => (),
            }
            v.draw(&m, "", false);
            continue;
        }
        let clean = msg.is_empty();
        msg = "";
        match k {
            "COPY" => {
                v.copy = if !m.input.is_empty() {
                    m.input.clone()
                } else {
                    exact(value(&m))
                };
                XSetSelectionOwner(d, v.clip, w, 0);
                msg = "Copiado"
            }
            "HIST" => v.history = !v.history,
            _ if (k.len() == 1 && b"0123456789.+-*/^()!%Ee".contains(&k.as_bytes()[0]))
                || ROWS.split_ascii_whitespace().any(|s| s == k)
                || m.rpn && matches!(k, "swap" | "drop" | "dup") =>
            {
                msg = m.run(k).err().unwrap_or("")
            }
            _ => continue,
        }
        if e[0] as i32 == 2 && !matches!(k, "MODE" | "HIST" | "ANG") && XEventsQueued(d, 0) > 0 {
            pending += 1;
            continue;
        }
        let clean = clean && pending == 0;
        pending = 0;
        if clean
            && msg.is_empty()
            && !m.input.is_empty()
            && !m.rpn
            && !matches!(k, "MC" | "MS" | "M+" | "ANG")
            && v.styles[10].size <= 32
            && v.styles[9].size <= 15
            && !v.history
        {
            v.rect(0, 35, v.width, 59, v.styles[0].bg, 0);
            v.text(&m.input, 16, 60, v.width - 32, v.styles[10], true);
        } else {
            v.draw(&m, msg, full || matches!(k, "MODE" | "HIST" | "ANG"));
            full = false;
        }
    }
    0
}

fn exact(x: f64) -> String {
    let t = fmt(x);
    if number(&t) == Ok(x) {
        t
    } else {
        print(x, 17)
    }
}
