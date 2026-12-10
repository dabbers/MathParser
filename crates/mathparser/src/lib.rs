//! Embeddable math/unit expression evaluator. See `docs/SPEC.md` for the language.

use std::collections::HashMap;
use std::fmt;

mod ast;
mod eval;
mod format;
mod interp;
mod lexer;
mod parser;
mod units;

#[cfg(test)]
mod smoke;

/// Result of evaluating one expression.
#[derive(Debug, Clone, PartialEq)]
pub struct Evaluation {
    /// Raw input, unchanged.
    pub input: String,
    /// Canonical rendering of what was parsed.
    pub interpretation: String,
    /// Formatted result.
    pub output: String,
    pub value: Value,
}

impl Evaluation {
    /// `"{interpretation} = {output}"`
    pub fn formatted(&self) -> String {
        format!("{} = {}", self.interpretation, self.output)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    /// Magnitude in the displayed unit; `unit` is the displayed unit in symbol form.
    Number { value: f64, unit: Option<String> },
    /// String content, without quotes.
    Text(String),
}

impl Value {
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Value::Number { value, .. } => Some(*value),
            Value::Text(_) => None,
        }
    }
    pub fn unit(&self) -> Option<&str> {
        match self {
            Value::Number { unit, .. } => unit.as_deref(),
            Value::Text(_) => None,
        }
    }
    pub fn as_text(&self) -> Option<&str> {
        match self {
            Value::Text(s) => Some(s),
            Value::Number { .. } => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorKind {
    Syntax,
    UnknownIdentifier,
    InvalidArguments,
    UnitMismatch,
    Math,
    MissingRate,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CalcError {
    pub kind: ErrorKind,
    pub message: String,
    /// Byte offset into the input, when known.
    pub position: Option<usize>,
}

impl CalcError {
    pub(crate) fn new(kind: ErrorKind, message: impl Into<String>, position: Option<usize>) -> Self {
        CalcError { kind, message: message.into(), position }
    }
}

impl fmt::Display for CalcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for CalcError {}

/// Evaluator holding currency exchange rates.
#[derive(Debug, Clone, Default)]
pub struct Calculator {
    /// Upper-case currency code → rate (`1 base == rate * code`).
    rates: HashMap<String, f64>,
}

impl Calculator {
    pub fn new() -> Self {
        Self::default()
    }

    /// Replace all rates. `1 base == rate * code`. Codes are case-insensitive.
    pub fn set_rates<I, S>(&mut self, base: &str, rates: I)
    where
        I: IntoIterator<Item = (S, f64)>,
        S: AsRef<str>,
    {
        self.rates.clear();
        for (code, rate) in rates {
            if rate.is_finite() && rate > 0.0 {
                self.rates.insert(code.as_ref().trim().to_uppercase(), rate);
            }
        }
        let base = base.trim().to_uppercase();
        if !base.is_empty() {
            self.rates.entry(base).or_insert(1.0);
        }
    }

    pub fn clear_rates(&mut self) {
        self.rates.clear();
    }

    pub(crate) fn rate(&self, code: &str) -> Option<f64> {
        self.rates.get(code).copied()
    }

    pub fn evaluate(&self, input: &str) -> Result<Evaluation, CalcError> {
        let tokens = lexer::lex(input)?;
        let expr = parser::parse(&tokens, input.len(), self)?;
        let val = eval::eval(&expr, self)?;
        let mut top = &expr;
        while let ast::Expr::Paren(inner) = top {
            top = inner;
        }
        let scale = !matches!(top, ast::Expr::Conv(..));
        let (output, value) = eval::finish(val, scale, self)?;
        let interpretation = interp::render(&expr, self);
        Ok(Evaluation { input: input.to_string(), interpretation, output, value })
    }
}

/// Evaluate with no currency rates loaded.
pub fn evaluate(input: &str) -> Result<Evaluation, CalcError> {
    Calculator::new().evaluate(input)
}
