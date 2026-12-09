//! Shared helpers for the integration tests.
//!
//! Every expectation in the suite is derived from `docs/SPEC.md`. The table
//! helpers (`check_*`) evaluate every row, collect all failures and panic once
//! with the complete list, so a single run shows everything that is wrong.
#![allow(dead_code)]

use mathparser::{CalcError, Calculator, ErrorKind, Evaluation, Value};

/// Relative tolerance for numeric comparisons.
pub const REL_TOL: f64 = 1e-9;

/// Fixed rates, base USD: EUR 0.92, GBP 0.8, JPY 150, CAD 1.36, BTC 0.00002,
/// plus the non-built-in code XYZ 2.0.
pub fn calc_with_rates() -> Calculator {
    let mut c = Calculator::new();
    c.set_rates(
        "USD",
        [
            ("EUR", 0.92),
            ("GBP", 0.8),
            ("JPY", 150.0),
            ("CAD", 1.36),
            ("BTC", 0.00002),
            ("XYZ", 2.0),
        ],
    );
    c
}

pub fn eval(input: &str) -> Result<Evaluation, CalcError> {
    mathparser::evaluate(input)
}

fn expect_ok(calc: &Calculator, input: &str) -> Evaluation {
    match calc.evaluate(input) {
        Ok(ev) => ev,
        Err(e) => panic!("input {input:?}: expected success, got error {:?}: {}", e.kind, e.message),
    }
}

/// Formatted output of `input` (no rates). Panics, naming the input, on error.
pub fn out(input: &str) -> String {
    expect_ok(&Calculator::new(), input).output
}

/// Interpretation string of `input` (no rates).
pub fn interp(input: &str) -> String {
    expect_ok(&Calculator::new(), input).interpretation
}

/// Numeric magnitude of `input` (no rates).
pub fn num(input: &str) -> f64 {
    let ev = expect_ok(&Calculator::new(), input);
    match ev.value.as_f64() {
        Some(v) => v,
        None => panic!("input {input:?}: expected a number, got {:?}", ev.value),
    }
}

/// `Value.unit` of `input` (no rates).
pub fn unit(input: &str) -> Option<String> {
    expect_ok(&Calculator::new(), input).value.unit().map(str::to_string)
}

/// Error kind of `input` (no rates). Panics, naming the input, on success.
pub fn err(input: &str) -> ErrorKind {
    match eval(input) {
        Ok(ev) => panic!("input {input:?}: expected an error, got output {:?}", ev.output),
        Err(e) => e.kind,
    }
}

pub fn approx_eq(actual: f64, expected: f64) -> bool {
    if !actual.is_finite() {
        return false;
    }
    if expected == 0.0 {
        return actual.abs() <= 1e-12;
    }
    (actual - expected).abs() <= REL_TOL * expected.abs()
}

pub fn assert_approx(input: &str, expected: f64) {
    let actual = num(input);
    assert!(approx_eq(actual, expected), "input {input:?}: expected ≈ {expected}, got {actual}");
}

fn describe(r: &Result<Evaluation, CalcError>) -> String {
    match r {
        Ok(ev) => format!(
            "Ok {{ interpretation: {:?}, output: {:?}, value: {:?} }}",
            ev.interpretation, ev.output, ev.value
        ),
        Err(e) => format!("Err({:?}: {})", e.kind, e.message),
    }
}

fn finish(what: &str, total: usize, failures: Vec<String>) {
    assert!(
        failures.is_empty(),
        "{} of {} {what} case(s) failed:\n  {}\n",
        failures.len(),
        total,
        failures.join("\n  ")
    );
}

/// `(input, expected output)`
pub fn check_out_with(calc: &Calculator, cases: &[(&str, &str)]) {
    let mut failures = Vec::new();
    for (input, expected) in cases {
        let r = calc.evaluate(input);
        match &r {
            Ok(ev) if ev.output == *expected => {}
            _ => failures.push(format!("{input:?}: expected output {expected:?}, got {}", describe(&r))),
        }
    }
    finish("output", cases.len(), failures);
}

pub fn check_out(cases: &[(&str, &str)]) {
    check_out_with(&Calculator::new(), cases);
}

/// `(input, expected interpretation)`
pub fn check_interp_with(calc: &Calculator, cases: &[(&str, &str)]) {
    let mut failures = Vec::new();
    for (input, expected) in cases {
        let r = calc.evaluate(input);
        match &r {
            Ok(ev) if ev.interpretation == *expected => {}
            _ => failures.push(format!(
                "{input:?}: expected interpretation {expected:?}, got {}",
                describe(&r)
            )),
        }
    }
    finish("interpretation", cases.len(), failures);
}

pub fn check_interp(cases: &[(&str, &str)]) {
    check_interp_with(&Calculator::new(), cases);
}

/// `(input, expected interpretation, expected output)`; also checks that
/// `Evaluation::input` is the raw input and `formatted()` is `"{interp} = {out}"`.
pub fn check_full_with(calc: &Calculator, cases: &[(&str, &str, &str)]) {
    let mut failures = Vec::new();
    for (input, exp_interp, exp_out) in cases {
        let r = calc.evaluate(input);
        let ok = match &r {
            Ok(ev) => {
                ev.interpretation == *exp_interp
                    && ev.output == *exp_out
                    && ev.input == *input
                    && ev.formatted() == format!("{exp_interp} = {exp_out}")
            }
            Err(_) => false,
        };
        if !ok {
            failures.push(format!(
                "{input:?}: expected interpretation {exp_interp:?} and output {exp_out:?}, got {}",
                describe(&r)
            ));
        }
    }
    finish("interpretation/output", cases.len(), failures);
}

pub fn check_full(cases: &[(&str, &str, &str)]) {
    check_full_with(&Calculator::new(), cases);
}

/// `(input, expected magnitude)` compared with relative tolerance [`REL_TOL`].
pub fn check_num_with(calc: &Calculator, cases: &[(&str, f64)]) {
    let mut failures = Vec::new();
    for (input, expected) in cases {
        let r = calc.evaluate(input);
        let ok = match &r {
            Ok(ev) => ev.value.as_f64().is_some_and(|v| approx_eq(v, *expected)),
            Err(_) => false,
        };
        if !ok {
            failures.push(format!("{input:?}: expected value ≈ {expected}, got {}", describe(&r)));
        }
    }
    finish("numeric", cases.len(), failures);
}

pub fn check_num(cases: &[(&str, f64)]) {
    check_num_with(&Calculator::new(), cases);
}

/// `(input, expected magnitude, expected Value.unit)`
pub fn check_value_with(calc: &Calculator, cases: &[(&str, f64, Option<&str>)]) {
    let mut failures = Vec::new();
    for (input, expected, exp_unit) in cases {
        let r = calc.evaluate(input);
        let ok = match &r {
            Ok(ev) => match &ev.value {
                Value::Number { value, unit } => approx_eq(*value, *expected) && unit.as_deref() == *exp_unit,
                Value::Text(_) => false,
            },
            Err(_) => false,
        };
        if !ok {
            failures.push(format!(
                "{input:?}: expected Value::Number {{ value ≈ {expected}, unit: {exp_unit:?} }}, got {}",
                describe(&r)
            ));
        }
    }
    finish("value", cases.len(), failures);
}

pub fn check_value(cases: &[(&str, f64, Option<&str>)]) {
    check_value_with(&Calculator::new(), cases);
}

/// `(input, expected Value::Text content, expected output)`
pub fn check_text_with(calc: &Calculator, cases: &[(&str, &str, &str)]) {
    let mut failures = Vec::new();
    for (input, exp_text, exp_out) in cases {
        let r = calc.evaluate(input);
        let ok = match &r {
            Ok(ev) => ev.value.as_text() == Some(*exp_text) && ev.output == *exp_out,
            Err(_) => false,
        };
        if !ok {
            failures.push(format!(
                "{input:?}: expected Value::Text({exp_text:?}) and output {exp_out:?}, got {}",
                describe(&r)
            ));
        }
    }
    finish("text", cases.len(), failures);
}

pub fn check_text(cases: &[(&str, &str, &str)]) {
    check_text_with(&Calculator::new(), cases);
}

/// `(input, expected error kind)`; only the kind is compared.
pub fn check_err_with(calc: &Calculator, cases: &[(&str, ErrorKind)]) {
    let mut failures = Vec::new();
    for (input, expected) in cases {
        let r = calc.evaluate(input);
        match &r {
            Err(e) if e.kind == *expected => {}
            _ => failures.push(format!("{input:?}: expected Err({expected:?}), got {}", describe(&r))),
        }
    }
    finish("error", cases.len(), failures);
}

pub fn check_err(cases: &[(&str, ErrorKind)]) {
    check_err_with(&Calculator::new(), cases);
}

/// Every input must fail with the same kind.
pub fn check_all_err(kind: ErrorKind, inputs: &[&str]) {
    let cases: Vec<(&str, ErrorKind)> = inputs.iter().map(|i| (*i, kind)).collect();
    check_err(&cases);
}
