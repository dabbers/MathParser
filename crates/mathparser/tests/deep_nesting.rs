//! Deep nesting (~200 levels) must not panic (§1). Kept in its own test binary:
//! a stack overflow aborts the whole process and would otherwise hide the
//! results of the other robustness tests.
//!
//! Only "does not panic" is asserted; the spec does not say whether very deep
//! nesting must be accepted.

use std::panic::{catch_unwind, AssertUnwindSafe};

const DEPTH: usize = 200;

fn assert_no_panics(inputs: &[String]) {
    let mut panicked = Vec::new();
    for input in inputs {
        if catch_unwind(AssertUnwindSafe(|| {
            let _ = mathparser::evaluate(input);
        }))
        .is_err()
        {
            let preview: String = input.chars().take(60).collect();
            panicked.push(format!("{preview:?}… ({} bytes)", input.len()));
        }
    }
    assert!(panicked.is_empty(), "evaluate panicked on:\n  {}\n", panicked.join("\n  "));
}

#[test]
fn balanced_parentheses() {
    assert_no_panics(&[
        format!("{}1{}", "(".repeat(DEPTH), ")".repeat(DEPTH)),
        format!("{}1 km{} to m", "(".repeat(DEPTH), ")".repeat(DEPTH)),
        format!("{}{}", "(".repeat(DEPTH), ")".repeat(DEPTH)),
    ]);
}

#[test]
fn unbalanced_parentheses() {
    assert_no_panics(&["(".repeat(DEPTH), ")".repeat(DEPTH), format!("{}1", "(".repeat(DEPTH)), format!("1{}", ")".repeat(DEPTH))]);
}

#[test]
fn nested_arithmetic() {
    // (1+(1+(1+ ... )))
    let right = format!("{}1{}", "(1+".repeat(DEPTH), ")".repeat(DEPTH));
    // (((1)+1)+1) ...
    let left = format!("{}1{}", "(".repeat(DEPTH), "+1)".repeat(DEPTH));
    // 2(2(2( ... ))) via juxtaposition
    let juxt = format!("{}1{}", "2(".repeat(DEPTH), ")".repeat(DEPTH));
    assert_no_panics(&[right, left, juxt]);
}

#[test]
fn nested_function_calls() {
    assert_no_panics(&[
        format!("{}16{}", "sqrt(".repeat(DEPTH), ")".repeat(DEPTH)),
        format!("{}1{}", "abs(-".repeat(DEPTH), ")".repeat(DEPTH)),
        format!("{}1{}", "max(1, ".repeat(DEPTH), ")".repeat(DEPTH)),
        format!("{}1{}", "nosuch(".repeat(DEPTH), ")".repeat(DEPTH)),
    ]);
}

#[test]
fn nested_prefix_and_power_chains() {
    assert_no_panics(&[
        format!("{}1", "-".repeat(DEPTH)),
        format!("{}1", "~".repeat(DEPTH)),
        format!("{}1{}", "-(".repeat(DEPTH), ")".repeat(DEPTH)),
        vec!["2"; DEPTH].join("^"),
        vec!["1.0000001"; DEPTH].join("**"),
        format!("{}1", "2^-".repeat(DEPTH)),
    ]);
}

#[test]
fn nested_conversions() {
    assert_no_panics(&[
        format!("{}1 km{}", "(".repeat(DEPTH), " to m)".repeat(DEPTH)),
        format!("{}255{}", "(".repeat(DEPTH), " to hex)".repeat(DEPTH)),
    ]);
}
