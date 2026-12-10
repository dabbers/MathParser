//! Extreme operator chains (thousands of terms / prefix operators).
//!
//! §1: "Evaluation never panics, for any input." A stack overflow is not a
//! catchable panic, it aborts the process, so these inputs live in their own
//! test binary to keep a crash here from hiding other results. Nothing is
//! asserted about the result of each evaluation; rejecting such input with an
//! error is as acceptable as evaluating it.

use std::panic::{catch_unwind, AssertUnwindSafe};

const N: usize = 3000;

fn assert_no_panics(inputs: &[String]) {
    let mut panicked = Vec::new();
    for input in inputs {
        if catch_unwind(AssertUnwindSafe(|| {
            let _ = mathparser::evaluate(input);
        }))
        .is_err()
        {
            let preview: String = input.chars().take(40).collect();
            panicked.push(format!("{preview:?}… ({} bytes)", input.len()));
        }
    }
    assert!(panicked.is_empty(), "evaluate panicked on:\n  {}\n", panicked.join("\n  "));
}

#[test]
fn long_left_associative_chains() {
    let mut inputs = Vec::new();
    for op in ["+", "-", "*", "/", " mod ", "&", "|", " xor ", "<<", ">>"] {
        inputs.push(vec!["1"; N].join(op));
    }
    inputs.push(vec!["2 km"; N].join(" + "));
    assert_no_panics(&inputs);
}

#[test]
fn long_right_associative_power_chains() {
    assert_no_panics(&[vec!["1"; N].join("^"), vec!["2"; N].join("**"), format!("{}1", "2^-".repeat(N))]);
}

#[test]
fn long_prefix_and_postfix_chains() {
    assert_no_panics(&[
        format!("{}1", "-".repeat(N)),
        format!("{}1", "+".repeat(N)),
        format!("{}1", "~".repeat(N)),
        format!("{}1", "-~+".repeat(N / 3)),
        format!("1{}", "!".repeat(N)),
        format!("1{}", "%".repeat(N)),
        format!("0{}", "!".repeat(N)),
    ]);
}

#[test]
fn long_juxtaposition_and_conversion_chains() {
    assert_no_panics(&[
        "pi ".repeat(N),
        "km ".repeat(N),
        format!("1{}", " to km".repeat(N)),
        format!("1 km{}", " to m to km".repeat(N / 2)),
        format!("255{}", " to hex".repeat(N)),
    ]);
}

#[test]
fn very_deep_parentheses() {
    assert_no_panics(&[
        format!("{}1{}", "(".repeat(N), ")".repeat(N)),
        "(".repeat(N),
        format!("{}16{}", "sqrt(".repeat(N), ")".repeat(N)),
    ]);
}
