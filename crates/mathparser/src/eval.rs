//! Evaluation (SPEC §4–§6) and final result construction (§7).

use crate::ast::{BinOp, Expr, PostOp, Target, UnOp};
use crate::format::{self, TWO53};
use crate::units::{self, Dim, Unit};
use crate::{CalcError, Calculator, ErrorKind, Value};

type R<T> = Result<T, CalcError>;

fn err<T>(kind: ErrorKind, msg: impl Into<String>) -> R<T> {
    Err(CalcError::new(kind, msg, None))
}

fn fin(x: f64) -> R<f64> {
    if x.is_finite() {
        Ok(x)
    } else {
        err(ErrorKind::Math, "result is not a finite number")
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Qty {
    pub mag: f64,
    pub units: Vec<(Unit, i32)>,
}

impl Qty {
    fn num(mag: f64) -> Qty {
        Qty { mag, units: Vec::new() }
    }

    fn is_abs_temp(&self) -> bool {
        matches!(self.units.as_slice(), [(u, 1)] if u.dim == Dim::Temperature)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Fmt {
    Default,
    Radix(u32),
    Fraction,
    Scientific,
}

#[derive(Debug, Clone)]
pub(crate) enum V {
    Str(String),
    Q(Qty),
}

#[derive(Debug, Clone)]
pub(crate) struct Val {
    pub v: V,
    pub fmt: Fmt,
}

impl Val {
    fn q(q: Qty) -> Val {
        Val { v: V::Q(q), fmt: Fmt::Default }
    }

    fn n(x: f64) -> Val {
        Val::q(Qty::num(x))
    }
}

pub(crate) enum Resolved {
    Const(&'static str, f64),
    Unit(Unit),
}

/// §3.4 identifier resolution (constants, then units).
pub(crate) fn resolve(name: &str, calc: &Calculator) -> Option<Resolved> {
    if name.len() <= 3 {
        match name.to_lowercase().as_str() {
            "pi" | "π" => return Some(Resolved::Const("pi", std::f64::consts::PI)),
            "e" => return Some(Resolved::Const("e", std::f64::consts::E)),
            "tau" => return Some(Resolved::Const("tau", std::f64::consts::TAU)),
            _ => {}
        }
    }
    units::lookup(name, calc).map(Resolved::Unit)
}

// ---------------------------------------------------------------- coercions

fn string_number(s: &str) -> R<f64> {
    let bytes = s.as_bytes();
    if bytes.len() > 6 {
        return err(ErrorKind::Math, "string too long to be used as a number");
    }
    Ok(bytes.iter().fold(0u64, |acc, &b| (acc << 8) | b as u64) as f64)
}

fn to_qty(v: Val) -> R<Qty> {
    match v.v {
        V::Q(q) => Ok(q),
        V::Str(s) => Ok(Qty::num(string_number(&s)?)),
    }
}

fn dimensionless(q: &Qty, what: &str) -> R<f64> {
    if q.units.is_empty() {
        Ok(q.mag)
    } else {
        err(ErrorKind::UnitMismatch, format!("{what} must be dimensionless"))
    }
}

/// Dimensionless integer with |x| < 2^53.
fn integer(q: &Qty, what: &str) -> R<i64> {
    let x = dimensionless(q, what)?;
    if x.fract() != 0.0 || x.abs() >= TWO53 {
        return err(ErrorKind::Math, format!("{what} must be an integer"));
    }
    Ok(x as i64)
}

// --------------------------------------------------------------- unit maths

/// Multiplier (a, b) such that `x from` = `x * a / b to`.
fn ratio(from: &Unit, to: &Unit, calc: &Calculator) -> R<(f64, f64)> {
    if from.sym == to.sym {
        return Ok((1.0, 1.0));
    }
    if from.dim == Dim::Currency {
        let rf = calc.rate(&from.sym);
        let rt = calc.rate(&to.sym);
        return match (rf, rt) {
            (Some(rf), Some(rt)) => Ok((rt, rf)),
            _ => {
                let missing = if rf.is_none() { &from.sym } else { &to.sym };
                err(ErrorKind::MissingRate, format!("no exchange rate for {missing}"))
            }
        };
    }
    Ok((from.num * to.den, from.den * to.num))
}

fn apply(v: f64, (a, b): (f64, f64), p: i32) -> f64 {
    if a == b || p == 0 {
        v
    } else if p == 1 {
        v * a / b
    } else if p == -1 {
        v * b / a
    } else if p > 0 {
        v * a.powi(p) / b.powi(p)
    } else {
        let n = p.checked_neg().unwrap_or(i32::MAX);
        v * b.powi(n) / a.powi(n)
    }
}

fn temp_convert(v: f64, from: &str, to: &str) -> f64 {
    match (from, to) {
        ("°C", "°F") => v * 9.0 / 5.0 + 32.0,
        ("°F", "°C") => (v - 32.0) * 5.0 / 9.0,
        ("°C", "K") => v + 273.15,
        ("K", "°C") => v - 273.15,
        ("°F", "K") => (v - 32.0) * 5.0 / 9.0 + 273.15,
        ("K", "°F") => (v - 273.15) * 9.0 / 5.0 + 32.0,
        _ => v,
    }
}

/// Convert the magnitude of `q` into `target` units (same dimensions required).
fn convert_to(q: &Qty, target: &[(Unit, i32)], calc: &Calculator) -> R<f64> {
    if q.units.len() != target.len() {
        return err(ErrorKind::UnitMismatch, mismatch_msg(&q.units, target));
    }
    if q.is_abs_temp() {
        if let [(t, 1)] = target {
            if t.dim == Dim::Temperature {
                return fin(temp_convert(q.mag, &q.units[0].0.sym, &t.sym));
            }
        }
    }
    let mut v = q.mag;
    for (u, p) in &q.units {
        match target.iter().find(|(t, _)| t.dim == u.dim) {
            Some((t, tp)) if tp == p => v = apply(v, ratio(u, t, calc)?, *p),
            _ => return err(ErrorKind::UnitMismatch, mismatch_msg(&q.units, target)),
        }
    }
    fin(v)
}

fn mismatch_msg(a: &[(Unit, i32)], b: &[(Unit, i32)]) -> String {
    let name = |u: &[(Unit, i32)]| {
        if u.is_empty() {
            "a dimensionless number".to_string()
        } else {
            format::unit_string(u)
        }
    };
    format!("incompatible units: {} and {}", name(a), name(b))
}

fn add_sub(a: Qty, b: &Qty, sub: bool, calc: &Calculator) -> R<Qty> {
    let bm = convert_to(b, &a.units, calc)?;
    let mag = fin(if sub { a.mag - bm } else { a.mag + bm })?;
    Ok(Qty { mag, units: a.units })
}

fn rem(a: Qty, b: &Qty, calc: &Calculator) -> R<Qty> {
    let bm = convert_to(b, &a.units, calc)?;
    if bm == 0.0 {
        return err(ErrorKind::Math, "modulo by zero");
    }
    Ok(Qty { mag: fin(a.mag % bm)?, units: a.units })
}

fn mul_div(a: Qty, b: &Qty, div: bool, calc: &Calculator) -> R<Qty> {
    if div && b.mag == 0.0 {
        return err(ErrorKind::Math, "division by zero");
    }
    let mut mag = if div { a.mag / b.mag } else { a.mag * b.mag };
    let mut units = a.units;
    for (u, p) in &b.units {
        let p = if div { p.checked_neg() } else { Some(*p) };
        let Some(p) = p else {
            return err(ErrorKind::Math, "unit power out of range");
        };
        if let Some(idx) = units.iter().position(|(lu, _)| lu.dim == u.dim) {
            mag = apply(mag, ratio(u, &units[idx].0, calc)?, p);
            match units[idx].1.checked_add(p) {
                Some(0) => {
                    units.remove(idx);
                }
                Some(np) => units[idx].1 = np,
                None => return err(ErrorKind::Math, "unit power out of range"),
            }
        } else {
            units.push((u.clone(), p));
        }
    }
    Ok(Qty { mag: fin(mag)?, units })
}

fn pow(a: Qty, b: &Qty) -> R<Qty> {
    let e = dimensionless(b, "exponent")?;
    let mut units = a.units;
    if !units.is_empty() {
        if e.fract() != 0.0 {
            return err(ErrorKind::UnitMismatch, "a quantity with units needs an integer exponent");
        }
        if e.abs() > i32::MAX as f64 {
            return err(ErrorKind::Math, "exponent out of range");
        }
        let ei = e as i32;
        if ei == 0 {
            units.clear();
        } else {
            for (_, p) in units.iter_mut() {
                match p.checked_mul(ei) {
                    Some(np) => *p = np,
                    None => return err(ErrorKind::Math, "unit power out of range"),
                }
            }
        }
    }
    Ok(Qty { mag: fin(a.mag.powf(e))?, units })
}

fn bitwise(op: BinOp, a: &Qty, b: &Qty) -> R<Qty> {
    let x = integer(a, "bitwise operand")?;
    let y = integer(b, "bitwise operand")?;
    let shift = |y: i64| -> R<u32> {
        if (0..=63).contains(&y) {
            Ok(y as u32)
        } else {
            err(ErrorKind::Math, "shift count must be between 0 and 63")
        }
    };
    let r = match op {
        BinOp::Or => x | y,
        BinOp::Xor => x ^ y,
        BinOp::And => x & y,
        BinOp::Shl => x.wrapping_shl(shift(y)?),
        _ => x.wrapping_shr(shift(y)?),
    };
    Ok(Qty::num(r as f64))
}

fn binary(op: BinOp, a: Qty, b: &Qty, calc: &Calculator) -> R<Qty> {
    match op {
        BinOp::Add => add_sub(a, b, false, calc),
        BinOp::Sub => add_sub(a, b, true, calc),
        BinOp::Mul | BinOp::Of => mul_div(a, b, false, calc),
        BinOp::Div | BinOp::Per => mul_div(a, b, true, calc),
        BinOp::Rem | BinOp::ModKw => rem(a, b, calc),
        _ => bitwise(op, &a, b),
    }
}

fn factorial(q: &Qty) -> R<Qty> {
    let x = dimensionless(q, "factorial operand")?;
    if x.fract() != 0.0 || !(0.0..=170.0).contains(&x) {
        return err(ErrorKind::Math, "factorial needs an integer between 0 and 170");
    }
    let mut r = 1f64;
    let mut i = 2f64;
    while i <= x {
        r *= i;
        i += 1.0;
    }
    Ok(Qty::num(fin(r)?))
}

// --------------------------------------------------------------- evaluation

pub(crate) fn eval(e: &Expr, calc: &Calculator) -> R<Val> {
    match e {
        Expr::Num { value, .. } => Ok(Val::n(*value)),
        Expr::Str(s) => Ok(Val { v: V::Str(s.clone()), fmt: Fmt::Default }),
        Expr::Ident { name, pos } => eval_ident(name, *pos, calc),
        Expr::Cur(c) => eval_cur(*c),
        Expr::CurPrefix(c, inner) => {
            let q = to_qty(eval(inner, calc)?)?;
            let unit = to_qty(eval_cur(*c)?)?;
            Ok(Val::q(mul_div(q, &unit, false, calc)?))
        }
        Expr::Call { name, args, pos } => eval_call(name, args, *pos, calc),
        Expr::Paren(inner) => eval(inner, calc),
        Expr::Unary(op, inner) => {
            let q = to_qty(eval(inner, calc)?)?;
            eval_unary(*op, q)
        }
        Expr::Pow(a, b) => {
            let a = to_qty(eval(a, calc)?)?;
            let b = to_qty(eval(b, calc)?)?;
            Ok(Val::q(pow(a, &b)?))
        }
        Expr::Postfix(inner, ops) => {
            let mut q = to_qty(eval(inner, calc)?)?;
            for op in ops {
                q = match op {
                    PostOp::Factorial => factorial(&q)?,
                    PostOp::Percent => Qty { mag: fin(q.mag / 100.0)?, units: q.units },
                };
            }
            Ok(Val::q(q))
        }
        Expr::Juxt(first, rest) => {
            let mut q = to_qty(eval(first, calc)?)?;
            for r in rest {
                let b = to_qty(eval(r, calc)?)?;
                q = mul_div(q, &b, false, calc)?;
            }
            Ok(Val::q(q))
        }
        Expr::Bin(first, rest) => {
            let mut q = to_qty(eval(first, calc)?)?;
            for (op, r) in rest {
                let b = to_qty(eval(r, calc)?)?;
                q = binary(*op, q, &b, calc)?;
            }
            Ok(Val::q(q))
        }
        Expr::Conv(first, steps) => {
            let mut v = eval(first, calc)?;
            for (_, target) in steps {
                v = convert(v, target, calc)?;
            }
            Ok(v)
        }
    }
}

#[inline(never)]
fn eval_ident(name: &str, pos: usize, calc: &Calculator) -> R<Val> {
    match resolve(name, calc) {
        Some(Resolved::Const(_, v)) => Ok(Val::n(v)),
        Some(Resolved::Unit(u)) => Ok(Val::q(Qty { mag: 1.0, units: vec![(u, 1)] })),
        None => Err(CalcError::new(
            ErrorKind::UnknownIdentifier,
            format!("unknown identifier '{name}'"),
            Some(pos),
        )),
    }
}

#[inline(never)]
fn eval_cur(c: char) -> R<Val> {
    match units::currency_symbol(c) {
        Some(u) => Ok(Val::q(Qty { mag: 1.0, units: vec![(u, 1)] })),
        None => err(ErrorKind::Syntax, "unknown currency symbol"),
    }
}

#[inline(never)]
fn eval_unary(op: UnOp, q: Qty) -> R<Val> {
    Ok(Val::q(match op {
        UnOp::Neg => Qty { mag: -q.mag, units: q.units },
        UnOp::Pos => q,
        UnOp::Not => Qty::num(!integer(&q, "bitwise operand")? as f64),
    }))
}

/// The units of a unit conversion target (`Syntax` if it has none).
pub(crate) fn target_units(target: &Expr, calc: &Calculator) -> R<Vec<(Unit, i32)>> {
    let t = to_qty(eval(target, calc)?)?;
    if t.units.is_empty() {
        return err(ErrorKind::Syntax, "conversion target must be a unit or a format");
    }
    Ok(t.units)
}

fn check_radix(q: &Qty) -> R<()> {
    if q.mag.fract() != 0.0 || q.mag.abs() >= TWO53 {
        return err(ErrorKind::Math, "radix output needs an integer below 2^53");
    }
    Ok(())
}

#[inline(never)]
fn convert(v: Val, target: &Target, calc: &Calculator) -> R<Val> {
    let radix = |v: Val, r: u32| -> R<Val> {
        if let (V::Str(_), 2 | 8 | 16) = (&v.v, r) {
            return Ok(Val { v: v.v, fmt: Fmt::Radix(r) });
        }
        let q = to_qty(v)?;
        check_radix(&q)?;
        Ok(Val { v: V::Q(q), fmt: Fmt::Radix(r) })
    };
    match target {
        Target::Radix(r) => radix(v, *r),
        Target::BaseN(10) | Target::Decimal => Ok(Val::q(to_qty(v)?)),
        Target::BaseN(r) => radix(v, *r),
        Target::Fraction => {
            let q = to_qty(v)?;
            if format::fmt_fraction(q.mag).is_none() {
                return err(ErrorKind::Math, "no fraction found");
            }
            Ok(Val { v: V::Q(q), fmt: Fmt::Fraction })
        }
        Target::Scientific => Ok(Val { v: V::Q(to_qty(v)?), fmt: Fmt::Scientific }),
        Target::Text => match v.v {
            V::Str(s) => Ok(Val { v: V::Str(s), fmt: Fmt::Default }),
            V::Q(q) => {
                let x = dimensionless(&q, "a number converted to a string")?;
                if x.fract() != 0.0 || !(0.0..TWO53).contains(&x) {
                    return err(ErrorKind::Math, "only non-negative integers convert to strings");
                }
                let all = (x as u64).to_be_bytes();
                let skip = all.iter().take_while(|b| **b == 0).count().min(all.len() - 1);
                match String::from_utf8(all[skip..].to_vec()) {
                    Ok(s) => Ok(Val { v: V::Str(s), fmt: Fmt::Default }),
                    Err(_) => err(ErrorKind::Math, "bytes are not valid UTF-8"),
                }
            }
        },
        Target::Unit(expr) => {
            let units = target_units(expr, calc)?;
            let fmt = v.fmt;
            let q = to_qty(v)?;
            let mag = if q.units.is_empty() { q.mag } else { convert_to(&q, &units, calc)? };
            Ok(Val { v: V::Q(Qty { mag, units }), fmt })
        }
    }
}

// ---------------------------------------------------------------- functions

fn arity(name: &str) -> (usize, usize) {
    match name {
        "round" | "log" => (1, 2),
        "min" | "max" | "sum" | "avg" | "mean" => (1, usize::MAX),
        "pow" | "atan2" | "gcd" | "lcm" | "frombase" => (2, 2),
        _ => (1, 1),
    }
}

#[inline(never)]
fn eval_call(name: &str, args: &[Expr], pos: usize, calc: &Calculator) -> R<Val> {
    let lname = name.to_ascii_lowercase();
    let (lo, hi) = arity(&lname);
    if args.len() < lo || args.len() > hi {
        return Err(CalcError::new(
            ErrorKind::InvalidArguments,
            format!("wrong number of arguments to {lname}()"),
            Some(pos),
        ));
    }
    let mut vals = Vec::with_capacity(args.len());
    for a in args {
        vals.push(eval(a, calc)?);
    }
    if lname == "frombase" {
        return frombase(vals, calc);
    }
    let mut qs = Vec::with_capacity(vals.len());
    for v in vals {
        qs.push(to_qty(v)?);
    }
    call(&lname, qs, calc).map(Val::q)
}

fn frombase(mut vals: Vec<Val>, _calc: &Calculator) -> R<Val> {
    let base = match vals.pop() {
        Some(v) => integer(&to_qty(v)?, "base")?,
        None => return err(ErrorKind::InvalidArguments, "frombase needs two arguments"),
    };
    let digits = match vals.pop().map(|v| v.v) {
        Some(V::Str(s)) => s,
        Some(V::Q(q)) if q.units.is_empty() && q.mag.fract() == 0.0 && q.mag >= 0.0 && q.mag < TWO53 => {
            format::fmt_num(q.mag)
        }
        _ => return err(ErrorKind::Math, "frombase needs a string of digits"),
    };
    if !(2..=36).contains(&base) {
        return err(ErrorKind::Math, "base must be between 2 and 36");
    }
    let base = base as u32;
    let text = digits.trim();
    let (neg, body) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text),
    };
    if body.is_empty() {
        return err(ErrorKind::Math, "no digits to parse");
    }
    let mut acc = 0f64;
    for ch in body.chars() {
        match ch.to_digit(base) {
            Some(d) => acc = acc * base as f64 + d as f64,
            None => return err(ErrorKind::Math, format!("'{ch}' is not a digit in base {base}")),
        }
    }
    Ok(Val::n(fin(if neg { -acc } else { acc })?))
}

fn radians(q: &Qty) -> R<f64> {
    match q.units.as_slice() {
        [] => Ok(q.mag),
        [(u, 1)] if u.dim == Dim::Angle => Ok(q.mag * u.num / u.den),
        _ => err(ErrorKind::UnitMismatch, "trigonometric functions need an angle or a plain number"),
    }
}

fn root(q: Qty, n: i32) -> R<Qty> {
    let mut units = q.units;
    for (_, p) in units.iter_mut() {
        if *p % n != 0 {
            return err(ErrorKind::UnitMismatch, "unit powers do not divide evenly");
        }
        *p /= n;
    }
    let mag = if n == 2 {
        if q.mag < 0.0 {
            return err(ErrorKind::Math, "square root of a negative number");
        }
        q.mag.sqrt()
    } else {
        q.mag.cbrt()
    };
    Ok(Qty { mag: fin(mag)?, units })
}

fn round_to(x: f64, digits: i64) -> f64 {
    if digits == 0 {
        return x.round();
    }
    let n = digits.clamp(-400, 400) as i32;
    let scale = 10f64.powi(n.abs());
    if !scale.is_finite() {
        return if n > 0 { x } else { 0.0 };
    }
    let r = if n > 0 { (x * scale).round() / scale } else { (x / scale).round() * scale };
    if r.is_finite() {
        r
    } else {
        x
    }
}

fn gcd_u(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

fn rad_unit(calc: &Calculator) -> Vec<(Unit, i32)> {
    units::lookup("rad", calc).map(|u| vec![(u, 1)]).unwrap_or_default()
}

fn call(name: &str, mut args: Vec<Qty>, calc: &Calculator) -> R<Qty> {
    let domain = |ok: bool| -> R<()> {
        if ok {
            Ok(())
        } else {
            err(ErrorKind::Math, format!("argument out of domain for {name}()"))
        }
    };
    // variadic functions first
    match name {
        "min" | "max" => {
            let mut it = args.into_iter();
            let Some(mut best) = it.next() else {
                return err(ErrorKind::InvalidArguments, "missing argument");
            };
            for q in it {
                let m = convert_to(&q, &best.units, calc)?;
                if (name == "min" && m < best.mag) || (name == "max" && m > best.mag) {
                    best.mag = m;
                }
            }
            return Ok(best);
        }
        "sum" | "avg" | "mean" => {
            let n = args.len() as f64;
            let mut it = args.into_iter();
            let Some(mut acc) = it.next() else {
                return err(ErrorKind::InvalidArguments, "missing argument");
            };
            for q in it {
                acc = add_sub(acc, &q, false, calc)?;
            }
            if name != "sum" {
                acc.mag = fin(acc.mag / n)?;
            }
            return Ok(acc);
        }
        _ => {}
    }
    let second = if args.len() > 1 { args.pop() } else { None };
    let Some(x) = args.pop() else {
        return err(ErrorKind::InvalidArguments, "missing argument");
    };
    let keep = |x: Qty, f: fn(f64) -> f64| -> R<Qty> { Ok(Qty { mag: fin(f(x.mag))?, units: x.units }) };
    let plain = |x: &Qty| dimensionless(x, "argument");
    let num = |v: f64| -> R<Qty> { Ok(Qty::num(fin(v)?)) };
    match name {
        "sqrt" => root(x, 2),
        "cbrt" => root(x, 3),
        "abs" => keep(x, f64::abs),
        "floor" => keep(x, f64::floor),
        "ceil" => keep(x, f64::ceil),
        "trunc" => keep(x, f64::trunc),
        "sign" => num(if x.mag > 0.0 {
            1.0
        } else if x.mag < 0.0 {
            -1.0
        } else {
            0.0
        }),
        "round" => {
            let digits = match &second {
                Some(d) => {
                    let v = dimensionless(d, "digits")?;
                    if v.fract() != 0.0 {
                        return err(ErrorKind::Math, "digits must be an integer");
                    }
                    v.clamp(-1000.0, 1000.0) as i64
                }
                None => 0,
            };
            Ok(Qty { mag: fin(round_to(x.mag, digits))?, units: x.units })
        }
        "ln" | "log10" | "log2" | "log" => {
            let v = plain(&x)?;
            domain(v > 0.0)?;
            match (name, &second) {
                ("ln", _) => num(v.ln()),
                ("log2", _) => num(v.log2()),
                ("log", Some(b)) => {
                    let b = plain(b)?;
                    domain(b > 0.0 && b != 1.0)?;
                    if b == 2.0 {
                        num(v.log2())
                    } else if b == 10.0 {
                        num(v.log10())
                    } else {
                        num(v.ln() / b.ln())
                    }
                }
                _ => num(v.log10()),
            }
        }
        "exp" => num(plain(&x)?.exp()),
        "pow" => match &second {
            Some(y) => pow(x, y),
            None => err(ErrorKind::InvalidArguments, "pow needs two arguments"),
        },
        "sin" => num(radians(&x)?.sin()),
        "cos" => num(radians(&x)?.cos()),
        "tan" => num(radians(&x)?.tan()),
        "sinh" => num(radians(&x)?.sinh()),
        "cosh" => num(radians(&x)?.cosh()),
        "tanh" => num(radians(&x)?.tanh()),
        "asin" | "acos" | "atan" => {
            let v = plain(&x)?;
            let r = match name {
                "asin" => v.asin(),
                "acos" => v.acos(),
                _ => v.atan(),
            };
            domain(r.is_finite())?;
            Ok(Qty { mag: r, units: rad_unit(calc) })
        }
        "atan2" => {
            let y = plain(&x)?;
            let xx = match &second {
                Some(s) => plain(s)?,
                None => return err(ErrorKind::InvalidArguments, "atan2 needs two arguments"),
            };
            Ok(Qty { mag: fin(y.atan2(xx))?, units: rad_unit(calc) })
        }
        "gcd" | "lcm" => {
            let a = integer(&x, "argument")?.unsigned_abs();
            let b = match &second {
                Some(s) => integer(s, "argument")?.unsigned_abs(),
                None => return err(ErrorKind::InvalidArguments, "two arguments needed"),
            };
            let g = gcd_u(a, b);
            if name == "gcd" {
                num(g as f64)
            } else {
                match a.checked_div(g) {
                    None => num(0.0),
                    Some(q) => match q.checked_mul(b) {
                        Some(l) => num(l as f64),
                        None => err(ErrorKind::Math, "lcm overflow"),
                    },
                }
            }
        }
        _ => err(ErrorKind::UnknownIdentifier, format!("unknown function '{name}'")),
    }
}

// ------------------------------------------------------------ final output

/// §7.2: rescale a single ladder unit so that the magnitude is ≥ 1.
fn auto_scale(q: Qty, calc: &Calculator) -> Qty {
    let [(unit, 1)] = q.units.as_slice() else {
        return q;
    };
    if q.mag == 0.0 {
        return q;
    }
    let Some(ladder) = units::ladder(&unit.sym) else {
        return q;
    };
    let scaled = |to: &Unit| ratio(unit, to, calc).ok().map(|r| apply(q.mag, r, 1)).filter(|m| m.is_finite());
    for cand in ladder.iter().rev() {
        if let Some(m) = scaled(cand) {
            if m.abs() >= 1.0 {
                return Qty { mag: m, units: vec![(cand.clone(), 1)] };
            }
        }
    }
    if let Some(smallest) = ladder.first() {
        if let Some(m) = scaled(smallest) {
            return Qty { mag: m, units: vec![(smallest.clone(), 1)] };
        }
    }
    q
}

/// Build the output string and public `Value` from the evaluated result.
pub(crate) fn finish(val: Val, scale: bool, calc: &Calculator) -> R<(String, Value)> {
    match val.v {
        V::Str(s) => match val.fmt {
            Fmt::Radix(r) => {
                let out = format::fmt_string_radix(&s, r);
                let value = if s.len() <= 6 {
                    Value::Number { value: string_number(&s)?, unit: None }
                } else {
                    Value::Text(out.clone())
                };
                Ok((out, value))
            }
            _ => Ok((format!("\"{s}\""), Value::Text(s))),
        },
        V::Q(q) => {
            let mut q = if scale { auto_scale(q, calc) } else { q };
            if q.mag == 0.0 {
                q.mag = 0.0; // normalize -0
            }
            let text = match val.fmt {
                Fmt::Default => {
                    let mut x = q.mag;
                    let is_currency = matches!(q.units.as_slice(), [(u, 1)] if u.dim == Dim::Currency);
                    if is_currency && x.abs() >= 1.0 {
                        let r = (x * 100.0).round() / 100.0;
                        if r.is_finite() {
                            x = r;
                        }
                    }
                    format::fmt_num(x)
                }
                Fmt::Radix(r) => {
                    check_radix(&q)?;
                    format::fmt_radix(q.mag, r)
                }
                Fmt::Fraction => match format::fmt_fraction(q.mag) {
                    Some(t) => t,
                    None => return err(ErrorKind::Math, "no fraction found"),
                },
                Fmt::Scientific => format::fmt_scientific(q.mag),
            };
            let unit = if q.units.is_empty() { None } else { Some(format::unit_string(&q.units)) };
            Ok((format::with_unit(text, &q.units), Value::Number { value: q.mag, unit }))
        }
    }
}
