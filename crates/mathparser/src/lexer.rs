//! Tokenizer (SPEC §2).

use crate::{CalcError, ErrorKind};

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Tok {
    Num { value: f64, radix: u32, text: String },
    Str(String),
    Ident(String),
    Cur(char),
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Caret,
    Bang,
    Tilde,
    Amp,
    Pipe,
    Shl,
    Shr,
    LParen,
    RParen,
    Comma,
    Arrow,
}

#[derive(Debug, Clone)]
pub(crate) struct Token {
    pub tok: Tok,
    pub pos: usize,
}

fn syntax(msg: impl Into<String>, pos: usize) -> CalcError {
    CalcError::new(ErrorKind::Syntax, msg, Some(pos))
}

fn is_ident_start(c: char) -> bool {
    c.is_alphabetic() || c == '_' || c == '°' || c == 'µ' || c == 'μ'
}

fn is_ident_continue(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

pub(crate) fn lex(input: &str) -> Result<Vec<Token>, CalcError> {
    let chars: Vec<(usize, char)> = input.char_indices().collect();
    let n = chars.len();
    let at = |i: usize| -> Option<char> { chars.get(i).map(|&(_, c)| c) };
    let mut out = Vec::new();
    let mut i = 0;
    while i < n {
        let (pos, c) = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if c.is_ascii_digit() || c == '.' {
            let (tok, next) = lex_number(&chars, i, pos)?;
            out.push(Token { tok, pos });
            i = next;
            continue;
        }
        if c == '"' || c == '\'' {
            let mut j = i + 1;
            let mut s = String::new();
            let mut closed = false;
            while j < n {
                let ch = chars[j].1;
                j += 1;
                if ch == c {
                    closed = true;
                    break;
                }
                s.push(ch);
            }
            if !closed {
                return Err(syntax("unterminated string", pos));
            }
            out.push(Token { tok: Tok::Str(s), pos });
            i = j;
            continue;
        }
        if is_ident_start(c) {
            let mut j = i + 1;
            let mut s = String::new();
            s.push(c);
            while let Some(ch) = at(j) {
                if !is_ident_continue(ch) {
                    break;
                }
                s.push(ch);
                j += 1;
            }
            out.push(Token { tok: Tok::Ident(s), pos });
            i = j;
            continue;
        }
        let next = at(i + 1);
        let (tok, len) = match c {
            '$' | '€' | '£' | '¥' => (Tok::Cur(c), 1),
            '+' => (Tok::Plus, 1),
            '-' if next == Some('>') => (Tok::Arrow, 2),
            '-' => (Tok::Minus, 1),
            '*' if next == Some('*') => (Tok::Caret, 2),
            '*' => (Tok::Star, 1),
            '/' => (Tok::Slash, 1),
            '%' => (Tok::Percent, 1),
            '^' => (Tok::Caret, 1),
            '!' => (Tok::Bang, 1),
            '~' => (Tok::Tilde, 1),
            '&' => (Tok::Amp, 1),
            '|' => (Tok::Pipe, 1),
            '<' if next == Some('<') => (Tok::Shl, 2),
            '>' if next == Some('>') => (Tok::Shr, 2),
            '(' => (Tok::LParen, 1),
            ')' => (Tok::RParen, 1),
            ',' => (Tok::Comma, 1),
            _ => return Err(syntax(format!("unexpected character '{c}'"), pos)),
        };
        out.push(Token { tok, pos });
        i += len;
    }
    Ok(out)
}

fn lex_number(chars: &[(usize, char)], start: usize, pos: usize) -> Result<(Tok, usize), CalcError> {
    let at = |i: usize| -> Option<char> { chars.get(i).map(|&(_, c)| c) };
    let c = at(start).unwrap_or('0');

    // radix literal
    if c == '0' {
        let radix = match at(start + 1) {
            Some('x') | Some('X') => 16,
            Some('b') | Some('B') => 2,
            Some('o') | Some('O') => 8,
            _ => 0,
        };
        if radix != 0 {
            let mut j = start + 2;
            let mut digits = String::new();
            let mut value = 0f64;
            loop {
                match at(j) {
                    Some(ch) if ch.is_digit(radix) => {
                        value = value * radix as f64 + ch.to_digit(radix).unwrap_or(0) as f64;
                        digits.push(ch.to_ascii_uppercase());
                        j += 1;
                    }
                    Some('_')
                        if !digits.is_empty() && at(j + 1).is_some_and(|d| d.is_digit(radix)) =>
                    {
                        j += 1;
                    }
                    _ => break,
                }
            }
            if digits.is_empty() || at(j).is_some_and(|ch| ch.is_ascii_digit()) {
                return Err(syntax("malformed radix literal", pos));
            }
            if !value.is_finite() {
                return Err(CalcError::new(ErrorKind::Math, "number too large", Some(pos)));
            }
            let trimmed = digits.trim_start_matches('0');
            let prefix = match radix {
                16 => "0x",
                2 => "0b",
                _ => "0o",
            };
            let text = format!("{prefix}{}", if trimmed.is_empty() { "0" } else { trimmed });
            return Ok((Tok::Num { value, radix, text }, j));
        }
    }

    let mut j = start;
    let mut s = String::new();
    let mut ndigits = 0usize;
    // Consumes a run of digits, allowing single underscores between digits.
    let digits = |j: &mut usize, s: &mut String| -> usize {
        let mut count = 0;
        loop {
            match at(*j) {
                Some(ch) if ch.is_ascii_digit() => {
                    s.push(ch);
                    *j += 1;
                    count += 1;
                }
                Some('_') if count > 0 && at(*j + 1).is_some_and(|d| d.is_ascii_digit()) => {
                    *j += 1;
                }
                _ => break,
            }
        }
        count
    };
    ndigits += digits(&mut j, &mut s);
    if at(j) == Some('.') {
        s.push('.');
        j += 1;
        ndigits += digits(&mut j, &mut s);
    }
    if ndigits == 0 {
        return Err(syntax("malformed number", pos));
    }
    if matches!(at(j), Some('e') | Some('E')) {
        let sign = matches!(at(j + 1), Some('+') | Some('-'));
        let digit_at = if sign { j + 2 } else { j + 1 };
        if at(digit_at).is_some_and(|d| d.is_ascii_digit()) {
            s.push('e');
            if sign {
                s.push(at(j + 1).unwrap_or('+'));
            }
            j = digit_at;
            while let Some(ch) = at(j) {
                if !ch.is_ascii_digit() {
                    break;
                }
                s.push(ch);
                j += 1;
            }
        }
    }
    let value: f64 = s.parse().map_err(|_| syntax("malformed number", pos))?;
    if !value.is_finite() {
        return Err(CalcError::new(ErrorKind::Math, "number too large", Some(pos)));
    }
    Ok((Tok::Num { value, radix: 10, text: String::new() }, j))
}
