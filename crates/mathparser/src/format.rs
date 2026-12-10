//! Output formatting (SPEC §7).

use crate::units::Unit;

pub(crate) const TWO53: f64 = 9007199254740992.0;

/// `{:.11e}` split into (negative, 12 digits, exponent).
fn sci_parts(x: f64) -> (bool, String, i32) {
    let s = format!("{:.11e}", x.abs());
    let (mant, exp) = s.split_once('e').unwrap_or((s.as_str(), "0"));
    let digits: String = mant.chars().filter(|c| c.is_ascii_digit()).collect();
    (x < 0.0, digits, exp.parse().unwrap_or(0))
}

fn trim_fraction(s: &mut String) {
    if s.contains('.') {
        while s.ends_with('0') {
            s.pop();
        }
        if s.ends_with('.') {
            s.pop();
        }
    }
}

fn sci_string(x: f64) -> String {
    let (neg, digits, exp) = sci_parts(x);
    let mut m = String::new();
    if neg {
        m.push('-');
    }
    let mut chars = digits.chars();
    m.push(chars.next().unwrap_or('0'));
    m.push('.');
    m.extend(chars);
    trim_fraction(&mut m);
    format!("{m}e{exp}")
}

/// §7.1 number formatting.
pub(crate) fn fmt_num(x: f64) -> String {
    if x == 0.0 {
        return "0".to_string();
    }
    if !x.is_finite() {
        return x.to_string();
    }
    if x.fract() == 0.0 && x.abs() < TWO53 {
        return format!("{}", x as i64);
    }
    let ax = x.abs();
    if !(1e-9..1e15).contains(&ax) {
        return sci_string(x);
    }
    let (neg, digits, exp) = sci_parts(x);
    let mut s = String::new();
    if neg {
        s.push('-');
    }
    if exp >= 0 {
        let int_len = exp as usize + 1;
        if digits.len() <= int_len {
            s.push_str(&digits);
            s.extend(std::iter::repeat_n('0', int_len - digits.len()));
        } else {
            s.push_str(&digits[..int_len]);
            s.push('.');
            s.push_str(&digits[int_len..]);
        }
    } else {
        s.push_str("0.");
        s.extend(std::iter::repeat_n('0', (-exp - 1) as usize));
        s.push_str(&digits);
    }
    trim_fraction(&mut s);
    s
}

/// §7.4 scientific format target.
pub(crate) fn fmt_scientific(x: f64) -> String {
    if x == 0.0 {
        return "0e0".to_string();
    }
    sci_string(x)
}

fn digits_in_radix(mut v: u64, radix: u32) -> String {
    if v == 0 {
        return "0".to_string();
    }
    let mut buf = Vec::new();
    let r = radix as u64;
    while v > 0 {
        let d = (v % r) as u32;
        buf.push(std::char::from_digit(d, radix).unwrap_or('?').to_ascii_uppercase());
        v /= r;
    }
    buf.iter().rev().collect()
}

/// Radix output for an integer magnitude (|x| < 2^53 checked by the caller).
pub(crate) fn fmt_radix(x: f64, radix: u32) -> String {
    let neg = x < 0.0;
    let digits = digits_in_radix(x.abs() as u64, radix);
    let sign = if neg { "-" } else { "" };
    match radix {
        2 => format!("{sign}0b{digits}"),
        8 => format!("{sign}0o{digits}"),
        16 => format!("{sign}0x{digits}"),
        _ => format!("{sign}{digits} (base {radix})"),
    }
}

/// Per-byte encoding of a string (radix 2, 8 or 16).
pub(crate) fn fmt_string_radix(s: &str, radix: u32) -> String {
    let mut out = String::from(match radix {
        2 => "0b",
        8 => "0o",
        _ => "0x",
    });
    for b in s.bytes() {
        match radix {
            2 => out.push_str(&format!("{b:08b}")),
            8 => out.push_str(&format!("{b:03o}")),
            _ => out.push_str(&format!("{b:02X}")),
        }
    }
    out
}

/// §7.4 fraction: smallest denominator ≤ 1e6 within 1e-12·max(1,|x|).
pub(crate) fn fmt_fraction(x: f64) -> Option<String> {
    if !x.is_finite() {
        return None;
    }
    if x.fract() == 0.0 {
        return Some(fmt_num(x));
    }
    let ax = x.abs();
    if ax >= TWO53 {
        return None;
    }
    const MAX_DEN: i128 = 1_000_000;
    let tol = 1e-12 * ax.max(1.0);
    let ok = |n: i128, d: i128| ((n as f64) / (d as f64) - ax).abs() <= tol;

    // convergents h/k
    let (mut h0, mut k0): (i128, i128) = (1, 0);
    let a0 = ax.floor();
    let (mut h1, mut k1): (i128, i128) = (a0 as i128, 1);
    let mut rem = ax - a0;
    let mut found: Option<(i128, i128)> = if ok(h1, k1) { Some((h1, k1)) } else { None };
    let mut steps = 0;
    while found.is_none() && steps < 64 {
        steps += 1;
        if rem <= 0.0 {
            break;
        }
        let inv = 1.0 / rem;
        if !inv.is_finite() || inv >= 1e18 {
            break;
        }
        let a = inv.floor();
        rem = inv - a;
        let a = a as i128;
        // largest multiplier keeping the denominator within bounds
        let jmax = if k1 == 0 { a } else { a.min((MAX_DEN - k0) / k1) };
        if jmax < 1 {
            break;
        }
        let semi = |j: i128| (h0 + j * h1, k0 + j * k1);
        let (hn, kn) = semi(jmax);
        if ok(hn, kn) {
            // error shrinks monotonically in j: find the smallest j that fits
            let (mut lo, mut hi) = (1i128, jmax);
            while lo < hi {
                let mid = (lo + hi) / 2;
                let (hm, km) = semi(mid);
                if ok(hm, km) {
                    hi = mid;
                } else {
                    lo = mid + 1;
                }
            }
            found = Some(semi(lo));
            break;
        }
        if jmax < a {
            break; // denominator limit reached
        }
        h0 = h1;
        k0 = k1;
        h1 = hn;
        k1 = kn;
    }
    let (n, d) = found?;
    let g = gcd(n, d).max(1);
    let (n, d) = (n / g, d / g);
    let sign = if x < 0.0 && n != 0 { "-" } else { "" };
    if d == 1 {
        Some(format!("{sign}{n}"))
    } else {
        Some(format!("{sign}{n}/{d}"))
    }
}

fn gcd(mut a: i128, mut b: i128) -> i128 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a.abs()
}

/// §7.3 symbol-form unit string (also the single-unit symbol).
pub(crate) fn unit_string(units: &[(Unit, i32)]) -> String {
    let part = |u: &Unit, p: i32| -> String {
        if p == 1 {
            u.sym.to_string()
        } else {
            format!("{}^{}", u.sym, p)
        }
    };
    let pos: Vec<String> = units.iter().filter(|(_, p)| *p > 0).map(|(u, p)| part(u, *p)).collect();
    let neg: Vec<String> =
        units.iter().filter(|(_, p)| *p < 0).map(|(u, p)| part(u, p.unsigned_abs() as i32)).collect();
    let mut s = if pos.is_empty() { "1".to_string() } else { pos.join("*") };
    if !neg.is_empty() {
        s.push('/');
        if neg.len() > 1 {
            s.push('(');
            s.push_str(&neg.join("*"));
            s.push(')');
        } else {
            s.push_str(&neg[0]);
        }
    }
    s
}

/// Append the unit to a formatted number: name form for a single unit to the
/// power 1 (singular iff the text is exactly `1`), symbol form otherwise.
pub(crate) fn with_unit(text: String, units: &[(Unit, i32)]) -> String {
    match units {
        [] => text,
        [(u, 1)] => {
            let name = if text == "1" { &u.sing } else { &u.plur };
            format!("{text} {name}")
        }
        _ => format!("{text} {}", unit_string(units)),
    }
}
