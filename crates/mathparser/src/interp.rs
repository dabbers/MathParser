//! Interpretation string (SPEC §8).

use crate::ast::{Expr, PostOp, Target, UnOp};
use crate::eval::{self, Resolved};
use crate::format;
use crate::units::{self, Unit};
use crate::Calculator;

pub(crate) fn render(e: &Expr, calc: &Calculator) -> String {
    let mut out = String::new();
    write(e, calc, &mut out);
    out
}

fn literal(e: &Expr) -> Option<String> {
    match e {
        Expr::Num { value, radix: 10, .. } => Some(format::fmt_num(*value)),
        Expr::Num { text, .. } => Some(text.clone()),
        _ => None,
    }
}

/// The unit an expression denotes when it is a bare unit identifier or
/// currency symbol.
fn bare_unit(e: &Expr, calc: &Calculator) -> Option<Unit> {
    match e {
        Expr::Ident { name, .. } => match eval::resolve(name, calc) {
            Some(Resolved::Unit(u)) => Some(u),
            _ => None,
        },
        Expr::Cur(c) => units::currency_symbol(*c),
        _ => None,
    }
}

fn named(lit: &str, unit: &Unit) -> String {
    let name = if lit == "1" { &unit.sing } else { &unit.plur };
    format!("{lit} {name}")
}

fn write(e: &Expr, calc: &Calculator, out: &mut String) {
    match e {
        Expr::Num { .. } => out.push_str(&literal(e).unwrap_or_default()),
        Expr::Str(s) => {
            out.push('"');
            out.push_str(s);
            out.push('"');
        }
        Expr::Ident { name, .. } => match eval::resolve(name, calc) {
            Some(Resolved::Const(c, _)) => out.push_str(c),
            Some(Resolved::Unit(u)) => out.push_str(&u.sym),
            None => out.push_str(name),
        },
        Expr::Cur(c) => match units::currency_symbol(*c) {
            Some(u) => out.push_str(&u.sym),
            None => out.push(*c),
        },
        Expr::CurPrefix(c, inner) => {
            let unit = units::currency_symbol(*c);
            match (literal(inner), &unit) {
                (Some(lit), Some(u)) => out.push_str(&named(&lit, u)),
                _ => {
                    write(inner, calc, out);
                    out.push_str(" * ");
                    match &unit {
                        Some(u) => out.push_str(&u.sym),
                        None => out.push(*c),
                    }
                }
            }
        }
        Expr::Call { name, args, .. } => {
            let mut chars = name.chars();
            if let Some(first) = chars.next() {
                out.extend(first.to_uppercase());
                out.push_str(&chars.as_str().to_lowercase());
            }
            out.push('(');
            for (i, a) in args.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                write(a, calc, out);
            }
            out.push(')');
        }
        Expr::Paren(inner) => {
            out.push('(');
            write(inner, calc, out);
            out.push(')');
        }
        Expr::Unary(op, inner) => {
            out.push(match op {
                UnOp::Neg => '-',
                UnOp::Pos => '+',
                UnOp::Not => '~',
            });
            write(inner, calc, out);
        }
        Expr::Pow(a, b) => {
            write(a, calc, out);
            out.push('^');
            write(b, calc, out);
        }
        Expr::Postfix(inner, ops) => {
            write(inner, calc, out);
            for op in ops {
                out.push(match op {
                    PostOp::Factorial => '!',
                    PostOp::Percent => '%',
                });
            }
        }
        Expr::Juxt(first, rest) => {
            let mut rest = rest.as_slice();
            // A negated literal keeps name form too: `-5 km` reads `-5 Kilometers`.
            let lit = match &**first {
                Expr::Unary(UnOp::Neg, inner) => literal(inner).map(|l| format!("-{l}")),
                other => literal(other),
            };
            let joined = match (lit, rest.first().and_then(|r| bare_unit(r, calc))) {
                (Some(lit), Some(u)) => Some(named(&lit, &u)),
                _ => None,
            };
            match joined {
                Some(s) => {
                    out.push_str(&s);
                    rest = &rest[1..];
                }
                None => write(first, calc, out),
            }
            for r in rest {
                out.push_str(" * ");
                write(r, calc, out);
            }
        }
        Expr::Bin(first, rest) => {
            write(first, calc, out);
            for (op, r) in rest {
                out.push(' ');
                out.push_str(op.render());
                out.push(' ');
                write(r, calc, out);
            }
        }
        Expr::Conv(first, steps) => {
            let mut s = String::new();
            write(first, calc, &mut s);
            let mut parenthesised = matches!(**first, Expr::Paren(_));
            for (kw, target) in steps {
                if !parenthesised {
                    s = format!("({s})");
                }
                parenthesised = false;
                s.push(' ');
                s.push_str(kw.render());
                s.push(' ');
                match target {
                    Target::Radix(2) => s.push_str("binary"),
                    Target::Radix(8) => s.push_str("octal"),
                    Target::Radix(_) => s.push_str("hex"),
                    Target::BaseN(n) => s.push_str(&format!("base {n}")),
                    Target::Decimal => s.push_str("decimal"),
                    Target::Fraction => s.push_str("fraction"),
                    Target::Scientific => s.push_str("scientific"),
                    Target::Text => s.push_str("string"),
                    Target::Unit(expr) => match eval::target_units(expr, calc) {
                        Ok(units) => s.push_str(&format::unit_string(&units)),
                        Err(_) => write(expr, calc, &mut s),
                    },
                }
            }
            out.push_str(&s);
        }
    }
}
