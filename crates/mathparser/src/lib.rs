//! Embeddable math/unit expression evaluator. See `docs/SPEC.md` for the language.

use std::fmt;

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

impl fmt::Display for CalcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for CalcError {}

/// Evaluator holding currency exchange rates.
#[derive(Debug, Clone, Default)]
pub struct Calculator {
    // implementation fields go here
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
        let _ = (base, rates.into_iter().count());
    }

    pub fn clear_rates(&mut self) {}

    pub fn evaluate(&self, input: &str) -> Result<Evaluation, CalcError> {
        Err(CalcError {
            kind: ErrorKind::Syntax,
            message: format!("not implemented: {input}"),
            position: None,
        })
    }
}

/// Evaluate with no currency rates loaded.
pub fn evaluate(input: &str) -> Result<Evaluation, CalcError> {
    Calculator::new().evaluate(input)
}
