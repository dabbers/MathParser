//! Precedence-climbing parser (SPEC §3).

use crate::ast::{BinOp, ConvKw, Expr, PostOp, Target, UnOp};
use crate::lexer::{Tok, Token};
use crate::{CalcError, Calculator, ErrorKind};

/// Maximum nesting of parentheses / calls / prefix operators / exponents.
const MAX_DEPTH: usize = 128;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kw {
    To,
    As,
    In,
    Mod,
    Xor,
    Per,
    Of,
    Base,
}

fn keyword(name: &str) -> Option<Kw> {
    if name.len() > 4 {
        return None;
    }
    Some(match name.to_ascii_lowercase().as_str() {
        "to" => Kw::To,
        "as" => Kw::As,
        "in" => Kw::In,
        "mod" => Kw::Mod,
        "xor" => Kw::Xor,
        "per" => Kw::Per,
        "of" => Kw::Of,
        "base" => Kw::Base,
        _ => return None,
    })
}

fn tok_kw(tok: &Tok) -> Option<Kw> {
    match tok {
        Tok::Ident(name) => keyword(name),
        _ => None,
    }
}

pub(crate) fn is_function(name: &str) -> bool {
    matches!(
        name.to_ascii_lowercase().as_str(),
        "sqrt" | "cbrt" | "abs" | "floor" | "ceil" | "trunc" | "sign" | "round" | "min" | "max"
            | "sum" | "avg" | "mean" | "ln" | "log" | "log10" | "log2" | "exp" | "pow" | "sin"
            | "cos" | "tan" | "sinh" | "cosh" | "tanh" | "asin" | "acos" | "atan" | "atan2"
            | "gcd" | "lcm" | "frombase"
    )
}

fn format_target(name: &str) -> Option<Target> {
    Some(match name.to_ascii_lowercase().as_str() {
        "binary" | "bin" => Target::Radix(2),
        "hex" | "hexadecimal" => Target::Radix(16),
        "octal" | "oct" => Target::Radix(8),
        "decimal" | "dec" | "number" | "num" => Target::Decimal,
        "fraction" | "frac" => Target::Fraction,
        "scientific" | "sci" => Target::Scientific,
        "string" | "str" | "text" | "ascii" => Target::Text,
        _ => return None,
    })
}

struct Parser<'a> {
    toks: &'a [Token],
    i: usize,
    depth: usize,
    end: usize,
    calc: &'a Calculator,
}

type PResult = Result<Expr, CalcError>;

pub(crate) fn parse(toks: &[Token], input_len: usize, calc: &Calculator) -> PResult {
    if toks.is_empty() {
        return Err(CalcError::new(ErrorKind::Syntax, "empty input", None));
    }
    let mut p = Parser { toks, i: 0, depth: 0, end: input_len, calc };
    let expr = p.parse_conv()?;
    if p.i < toks.len() {
        return Err(p.unexpected());
    }
    Ok(expr)
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<&'a Tok> {
        self.toks.get(self.i).map(|t| &t.tok)
    }

    fn peek_at(&self, idx: usize) -> Option<&'a Tok> {
        self.toks.get(idx).map(|t| &t.tok)
    }

    fn pos(&self) -> usize {
        self.toks.get(self.i).map_or(self.end, |t| t.pos)
    }

    fn unexpected(&self) -> CalcError {
        let msg = if self.i < self.toks.len() { "unexpected token" } else { "unexpected end of input" };
        CalcError::new(ErrorKind::Syntax, msg, Some(self.pos()))
    }

    fn enter(&mut self) -> Result<(), CalcError> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err(CalcError::new(ErrorKind::Syntax, "expression nested too deeply", Some(self.pos())));
        }
        Ok(())
    }

    fn leave(&mut self) {
        self.depth = self.depth.saturating_sub(1);
    }

    /// Can the token start a conversion target (§3.3)?
    fn target_start(tok: Option<&Tok>) -> bool {
        match tok {
            Some(Tok::Ident(name)) => matches!(keyword(name), None | Some(Kw::Base)),
            Some(Tok::Cur(_)) | Some(Tok::LParen) => true,
            _ => false,
        }
    }

    /// Is the `in` token at `idx` the conversion keyword (as opposed to inches)?
    fn in_is_conversion(&self, idx: usize) -> bool {
        Self::target_start(self.peek_at(idx + 1))
    }

    /// Can the token after a `%` start an operand without a sign (§3.2)?
    fn percent_is_modulo(&self, idx: usize) -> bool {
        match self.peek_at(idx + 1) {
            Some(Tok::Num { .. }) | Some(Tok::Str(_)) | Some(Tok::Cur(_)) | Some(Tok::LParen)
            | Some(Tok::Tilde) => true,
            Some(Tok::Ident(name)) => keyword(name).is_none(),
            _ => false,
        }
    }

    fn can_start_juxt(&self) -> bool {
        match self.peek() {
            Some(Tok::Ident(name)) => match keyword(name) {
                None => true,
                Some(Kw::In) => !self.in_is_conversion(self.i),
                Some(_) => false,
            },
            Some(Tok::Cur(_)) | Some(Tok::LParen) => true,
            _ => false,
        }
    }

    // level 1
    fn parse_conv(&mut self) -> PResult {
        let first = self.parse_bin(2)?;
        let mut steps = Vec::new();
        loop {
            let kw = match self.peek() {
                Some(Tok::Arrow) => ConvKw::To,
                Some(tok) => match tok_kw(tok) {
                    Some(Kw::To) => ConvKw::To,
                    Some(Kw::As) => ConvKw::As,
                    Some(Kw::In) if self.in_is_conversion(self.i) => ConvKw::In,
                    _ => break,
                },
                None => break,
            };
            self.i += 1;
            let target = self.parse_target()?;
            steps.push((kw, target));
        }
        if steps.is_empty() {
            Ok(first)
        } else {
            Ok(Expr::Conv(Box::new(first), steps))
        }
    }

    fn parse_target(&mut self) -> Result<Target, CalcError> {
        if let Some(Tok::Ident(name)) = self.peek() {
            match keyword(name) {
                Some(Kw::Base) => {
                    self.i += 1;
                    if let Some(Tok::Num { value, radix: 10, .. }) = self.peek() {
                        if value.fract() == 0.0 && (2.0..=36.0).contains(value) {
                            self.i += 1;
                            return Ok(Target::BaseN(*value as u32));
                        }
                    }
                    return Err(CalcError::new(
                        ErrorKind::Syntax,
                        "base must be a decimal literal between 2 and 36",
                        Some(self.pos()),
                    ));
                }
                Some(Kw::In) if !self.in_is_conversion(self.i) => {}
                Some(_) => return Err(self.unexpected()),
                None => {
                    if let Some(t) = format_target(name) {
                        self.i += 1;
                        return Ok(t);
                    }
                }
            }
        }
        Ok(Target::Unit(self.parse_bin(2)?))
    }

    fn peek_binop(&self) -> Option<BinOp> {
        Some(match self.peek()? {
            Tok::Pipe => BinOp::Or,
            Tok::Amp => BinOp::And,
            Tok::Shl => BinOp::Shl,
            Tok::Shr => BinOp::Shr,
            Tok::Plus => BinOp::Add,
            Tok::Minus => BinOp::Sub,
            Tok::Star => BinOp::Mul,
            Tok::Slash => BinOp::Div,
            Tok::Percent => BinOp::Rem,
            Tok::Ident(name) => match keyword(name)? {
                Kw::Xor => BinOp::Xor,
                Kw::Mod => BinOp::ModKw,
                Kw::Per => BinOp::Per,
                Kw::Of => BinOp::Of,
                _ => return None,
            },
            _ => return None,
        })
    }

    // levels 2..=7
    fn parse_bin(&mut self, min_prec: u8) -> PResult {
        let first = self.parse_juxt()?;
        let mut rest = Vec::new();
        while let Some(op) = self.peek_binop() {
            let prec = op.prec();
            if prec < min_prec {
                break;
            }
            self.i += 1;
            let rhs = self.parse_bin(prec + 1)?;
            rest.push((op, rhs));
        }
        if rest.is_empty() {
            Ok(first)
        } else {
            Ok(Expr::Bin(Box::new(first), rest))
        }
    }

    // level 8
    fn parse_juxt(&mut self) -> PResult {
        let first = self.parse_unary()?;
        let mut rest = Vec::new();
        while self.can_start_juxt() {
            rest.push(self.parse_pow()?);
        }
        if rest.is_empty() {
            Ok(first)
        } else {
            Ok(Expr::Juxt(Box::new(first), rest))
        }
    }

    // level 9
    fn parse_unary(&mut self) -> PResult {
        let op = match self.peek() {
            Some(Tok::Minus) => UnOp::Neg,
            Some(Tok::Plus) => UnOp::Pos,
            Some(Tok::Tilde) => UnOp::Not,
            _ => return self.parse_pow(),
        };
        self.i += 1;
        self.enter()?;
        let inner = self.parse_unary()?;
        self.leave();
        Ok(Expr::Unary(op, Box::new(inner)))
    }

    // level 10
    fn parse_pow(&mut self) -> PResult {
        let base = self.parse_postfix()?;
        if let Some(Tok::Caret) = self.peek() {
            self.i += 1;
            self.enter()?;
            let exp = self.parse_unary()?;
            self.leave();
            return Ok(Expr::Pow(Box::new(base), Box::new(exp)));
        }
        Ok(base)
    }

    // level 11
    fn parse_postfix(&mut self) -> PResult {
        let inner = self.parse_primary()?;
        let mut ops = Vec::new();
        loop {
            match self.peek() {
                Some(Tok::Bang) => ops.push(PostOp::Factorial),
                Some(Tok::Percent) if !self.percent_is_modulo(self.i) => ops.push(PostOp::Percent),
                _ => break,
            }
            self.i += 1;
        }
        if ops.is_empty() {
            Ok(inner)
        } else {
            Ok(Expr::Postfix(Box::new(inner), ops))
        }
    }

    // level 12
    fn parse_primary(&mut self) -> PResult {
        let pos = self.pos();
        let tok = match self.peek() {
            Some(t) => t,
            None => return Err(self.unexpected()),
        };
        match tok {
            Tok::Num { value, radix, text } => {
                self.i += 1;
                if let Some(Tok::Num { .. }) | Some(Tok::Str(_)) = self.peek() {
                    return Err(self.unexpected());
                }
                Ok(Expr::Num { value: *value, radix: *radix, text: text.clone() })
            }
            Tok::Str(s) => {
                self.i += 1;
                if let Some(Tok::Num { .. }) | Some(Tok::Str(_)) = self.peek() {
                    return Err(self.unexpected());
                }
                Ok(Expr::Str(s.clone()))
            }
            Tok::Ident(name) => {
                match keyword(name) {
                    None => {}
                    Some(Kw::In) if !self.in_is_conversion(self.i) => {}
                    Some(_) => return Err(self.unexpected()),
                }
                self.i += 1;
                if let Some(Tok::LParen) = self.peek() {
                    if is_function(name) {
                        self.i += 1;
                        self.enter()?;
                        let mut args = Vec::new();
                        if let Some(Tok::RParen) = self.peek() {
                            self.i += 1;
                        } else {
                            loop {
                                args.push(self.parse_conv()?);
                                match self.peek() {
                                    Some(Tok::Comma) => self.i += 1,
                                    Some(Tok::RParen) => {
                                        self.i += 1;
                                        break;
                                    }
                                    _ => return Err(self.unexpected()),
                                }
                            }
                        }
                        self.leave();
                        return Ok(Expr::Call { name: name.clone(), args, pos });
                    }
                    // A call to something that is not a function, constant or unit.
                    if crate::eval::resolve(name, self.calc).is_none() {
                        return Err(CalcError::new(
                            ErrorKind::UnknownIdentifier,
                            format!("unknown function '{name}'"),
                            Some(pos),
                        ));
                    }
                }
                Ok(Expr::Ident { name: name.clone(), pos })
            }
            Tok::Cur(c) => {
                self.i += 1;
                let prefix = match self.peek() {
                    Some(Tok::Num { .. }) | Some(Tok::Str(_)) | Some(Tok::LParen) | Some(Tok::Cur(_)) => true,
                    Some(Tok::Ident(name)) => keyword(name).is_none(),
                    _ => false,
                };
                if prefix {
                    self.enter()?;
                    let operand = self.parse_pow()?;
                    self.leave();
                    Ok(Expr::CurPrefix(*c, Box::new(operand)))
                } else {
                    Ok(Expr::Cur(*c))
                }
            }
            Tok::LParen => {
                self.i += 1;
                self.enter()?;
                let inner = self.parse_conv()?;
                self.leave();
                match self.peek() {
                    Some(Tok::RParen) => {
                        self.i += 1;
                        Ok(Expr::Paren(Box::new(inner)))
                    }
                    _ => Err(self.unexpected()),
                }
            }
            _ => Err(self.unexpected()),
        }
    }
}
