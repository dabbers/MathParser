//! Bitwise operators (§4 operator table): 64-bit two's-complement semantics.

mod common;
use common::*;
use mathparser::ErrorKind::{Math, UnitMismatch};

#[test]
fn and_or_xor_not() {
    check_out(&[
        ("5 & 3", "1"),
        ("5 | 3", "7"),
        ("5 xor 3", "6"),
        ("~5", "-6"),
        ("~0", "-1"),
        ("~(-6)", "5"),
        ("0xFF & 0x0F", "15"),
        ("0xF0 | 0x0F", "255"),
        ("0xFF xor 0x0F", "240"),
        ("-1 & 255", "255"),
        ("-1 xor 0", "-1"),
        ("-1 | 0", "-1"),
        ("-6 & 3", "2"),
        ("6 & -3", "4"),
        ("0 | 0", "0"),
        ("5 xor 5", "0"),
        ("(2^53 - 1) & 1", "1"),
        ("6.0 & 3.0", "2"),
        ("~(2^53 - 1)", "-9.00719925474e15"),
    ]);
}

#[test]
fn shifts() {
    check_out(&[
        ("1 << 10", "1024"),
        ("1 << 0", "1"),
        ("1024 >> 2", "256"),
        ("5 >> 1", "2"),
        ("5 >> 63", "0"),
        ("3 << 4", "48"),
        ("1 << 52", "4503599627370496"),
        ("1 << 53", "9.00719925474e15"),
        ("1 << 62", "4.61168601843e18"),
        // shifting into the sign bit wraps in two's complement
        ("1 << 63", "-9.22337203685e18"),
        // >> is arithmetic
        ("-8 >> 1", "-4"),
        ("-1 >> 10", "-1"),
        ("-5 >> 63", "-1"),
        ("-1 << 1", "-2"),
        ("-3 << 2", "-12"),
    ]);
}

#[test]
fn non_integer_or_out_of_range_operands_are_math_errors() {
    check_all_err(
        Math,
        &[
            "1.5 & 1",
            "1 & 1.5",
            "1 | 2.5",
            "1.5 xor 1",
            "~1.5",
            "1.5 << 1",
            "1 << 1.5",
            "1 >> 0.5",
            "1 << 64",
            "1 >> 64",
            "1 << -1",
            "1 >> -1",
            "1 << 100",
            "2^53 & 1",
            "1 | 2^53",
            "1 xor 2^60",
            "~2^53",
            "1e20 >> 1",
            "pi & 1",
        ],
    );
}

#[test]
fn operands_with_units_are_unit_mismatches() {
    check_all_err(
        UnitMismatch,
        &[
            "1 km & 1",
            "1 & 1 km",
            "1 | 1 km",
            "1 gb | 1",
            "~(1 km)",
            "1 km << 1",
            "1 << 1 km",
            "8 gb >> 1",
            "5 usd xor 1",
            "1 xor 1 hr",
            "1 km & 1 km",
        ],
    );
}
