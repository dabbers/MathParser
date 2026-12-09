//! Public API surface (§1): types, accessors, rate management plumbing.

mod common;
use common::*;
use mathparser::{evaluate, CalcError, Calculator, ErrorKind, Evaluation, Value};

#[test]
fn input_is_returned_unchanged() {
    for input in ["1+1", "  1 +   1  ", "45 GB to mb", "SQRT(4)", "\t2*3 "] {
        let ev = evaluate(input).unwrap_or_else(|e| panic!("input {input:?}: {:?} {}", e.kind, e.message));
        assert_eq!(ev.input, input, "Evaluation::input must be the raw input");
    }
}

#[test]
fn formatted_is_interpretation_equals_output() {
    for input in ["1+1", "sqrt(4) + 10", "1024gb", "5 km to m", "255 to hex", "2 pi"] {
        let ev = evaluate(input).unwrap_or_else(|e| panic!("input {input:?}: {:?} {}", e.kind, e.message));
        assert_eq!(
            ev.formatted(),
            format!("{} = {}", ev.interpretation, ev.output),
            "input {input:?}"
        );
    }
}

#[test]
fn free_function_matches_fresh_calculator() {
    for input in ["1+1", "1024gb", "45 usd / 3 hours", "\"a\" to binary"] {
        let a: Result<Evaluation, CalcError> = evaluate(input);
        let b = Calculator::new().evaluate(input);
        let a = a.unwrap_or_else(|e| panic!("input {input:?}: {:?} {}", e.kind, e.message));
        let b = b.unwrap_or_else(|e| panic!("input {input:?}: {:?} {}", e.kind, e.message));
        assert_eq!(a.output, b.output, "input {input:?}");
        assert_eq!(a.interpretation, b.interpretation, "input {input:?}");
    }
    // Neither has rates loaded.
    assert_eq!(evaluate("1 usd to eur").map(|e| e.output).map_err(|e| e.kind), Err(ErrorKind::MissingRate));
    assert_eq!(
        Calculator::new().evaluate("1 usd to eur").map(|e| e.output).map_err(|e| e.kind),
        Err(ErrorKind::MissingRate)
    );
}

#[test]
fn calculator_is_reusable_across_evaluations() {
    let calc = Calculator::new();
    for _ in 0..3 {
        assert_eq!(calc.evaluate("2 + 2").map(|e| e.output).map_err(|e| e.kind), Ok("4".to_string()));
        assert_eq!(calc.evaluate("2 +").map(|e| e.output).map_err(|e| e.kind), Err(ErrorKind::Syntax));
    }
}

#[test]
fn value_accessors_for_plain_number() {
    let ev = evaluate("1 + 1").expect("1 + 1");
    assert_eq!(ev.value.as_f64(), Some(2.0));
    assert_eq!(ev.value.unit(), None);
    assert_eq!(ev.value.as_text(), None);
    assert!(matches!(ev.value, Value::Number { unit: None, .. }));
}

#[test]
fn value_accessors_for_quantity() {
    let ev = evaluate("45 hours to minutes").expect("45 hours to minutes");
    assert_eq!(ev.value.as_f64(), Some(2700.0));
    assert_eq!(ev.value.unit(), Some("min"));
    assert_eq!(ev.value.as_text(), None);
}

#[test]
fn value_accessors_for_text() {
    let ev = evaluate("'hello'").expect("'hello'");
    assert_eq!(ev.value, Value::Text("hello".to_string()));
    assert_eq!(ev.value.as_text(), Some("hello"));
    assert_eq!(ev.value.as_f64(), None);
    assert_eq!(ev.value.unit(), None);
}

#[test]
fn value_magnitude_is_in_the_displayed_unit() {
    // 1024 GB auto-scales to 1 TB; Value follows the displayed unit.
    check_value(&[
        ("1024 gb", 1.0, Some("TB")),
        ("90 minutes", 1.5, Some("hr")),
        ("24 inches", 2.0, Some("ft")),
        ("500 mb * 4", 1.953125, Some("GB")),
        ("0.5 hours", 30.0, Some("min")),
        ("150 cm", 150.0, Some("cm")),
    ]);
}

#[test]
fn calc_error_is_a_std_error_with_display() {
    fn assert_error<E: std::error::Error + std::fmt::Display>(_: &E) {}
    let e: CalcError = evaluate("").expect_err("empty input must fail");
    assert_error(&e);
    assert_eq!(e.kind, ErrorKind::Syntax);
    // Display must not panic; its content is unspecified.
    let _ = e.to_string();
    let _: &String = &e.message;
    let _: Option<usize> = e.position;
    let boxed: Box<dyn std::error::Error> = Box::new(e);
    let _ = boxed.to_string();
}

#[test]
fn set_rates_accepts_various_iterables() {
    let mut c = Calculator::new();
    c.set_rates("USD", vec![("EUR".to_string(), 0.5)]);
    check_out_with(&c, &[("10 usd to eur", "5 Euros")]);
    c.set_rates("USD", [("EUR", 0.25)]);
    check_out_with(&c, &[("10 usd to eur", "2.5 Euros")]);
    let map: std::collections::BTreeMap<&str, f64> = [("EUR", 2.0)].into_iter().collect();
    c.set_rates("USD", map);
    check_out_with(&c, &[("10 usd to eur", "20 Euros")]);
}
