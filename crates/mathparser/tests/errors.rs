//! Invalid input (§1 error kinds). Only `kind` is asserted.

mod common;
use common::*;
use mathparser::ErrorKind::{Math, Syntax, UnitMismatch, UnknownIdentifier};

#[test]
fn empty_and_whitespace_only() {
    check_all_err(Syntax, &["", " ", "   ", "\t", "\n", " \t \n "]);
}

#[test]
fn unbalanced_parentheses() {
    check_all_err(
        Syntax,
        &[
            "(1 + 2",
            "1 + 2)",
            "(",
            ")",
            "()",
            "((1)",
            "(1))",
            ")(",
            "(()",
            "2 * (3 + 4",
            "2 * 3 + 4)",
            "sqrt(4",
            "sqrt(4))",
            "max(1, 2",
            "(1 + (2 * 3)",
            "5 km to (m",
        ],
    );
}

#[test]
fn dangling_operators() {
    check_all_err(
        Syntax,
        &[
            "1 +", "1 -", "1 *", "1 /", "2 ^", "2 **", "1 <<", "1 >>", "1 &", "1 |", "1 xor", "1 mod", "5 per", "5 of",
            "* 2", "/ 2", "^ 2", "** 2", "& 1", "| 1", "<< 1", ">> 1", "mod 3", "xor 1", "of 5", "per 5",
            "-", "+", "~", "!", "%", "*", "/", "^",
            "1 + * 2", "1 * / 2", "1 +/ 2", "1 ^^ 2", "1 & & 2", "1 || 2", "1 <<< 2", "1 ** * 2", "1 + +", "!5", "(1 +)", "(* 2)",
            "sqrt(1 +)", "2 * (3 -)",
        ],
    );
}

#[test]
fn misplaced_commas() {
    check_all_err(Syntax, &[",", "1, 2", "1,", ",1", "(1, 2)", "max(1,)", "max(,1)", "max(1,,2)", "sqrt(,)", "1,000"]);
}

#[test]
fn misplaced_keywords() {
    check_all_err(
        Syntax,
        &["to", "as", "base", "of", "per", "mod", "xor", "5 to", "to 5", "5 as", "as 5", "in cm", "5 base 2", "base 2", "5 to to", "5 mod mod 2", "to to"],
    );
}

#[test]
fn adjacent_operands_without_operator() {
    check_all_err(Syntax, &["2 3", "5 ft 3 in", "1 2 3", "2 3 km", "5 km 3", "3.5 4.5", "0x10 0x20", "(1) 2", "1 (2) 3"]);
}

#[test]
fn unknown_identifiers() {
    check_all_err(
        UnknownIdentifier,
        &[
            "foo",
            "x",
            "foo + 1",
            "1 + bar",
            "2 * baz",
            "5 foos",
            "5 kmm",
            "2x",
            "abc(1)",
            "5 kilometerss",
            "ans",
            "sqrt(x)",
            "5 km + qq",
            "gbb",
            "1 lightyea",
            "(qux)",
            "-zzz",
            "max(1, nope)",
            "hello",
        ],
    );
}

#[test]
fn incompatible_units_in_addition_and_conversion() {
    check_all_err(
        UnitMismatch,
        &[
            "1 km + 1 hour",
            "1 hour + 1 km",
            "1 km - 1 hour",
            "1 km + 1",
            "1 + 1 km",
            "1 km - 5",
            "1 gb + 1 kg",
            "1 km to seconds",
            "1 second to km",
            "5 gb to meters",
            "1 kg to liters",
            "1 km/hr to km",
            "1 deg to m",
            "sum(1 km, 1 hr)",
            "max(1 km, 1 hr)",
            "1 km mod 1 hr",
        ],
    );
}

#[test]
fn units_where_dimensionless_is_required() {
    check_all_err(
        UnitMismatch,
        &[
            "2^(3 km)",
            "2 ** (1 hr)",
            "(2 m)^(2 m)",
            "(5 km)!",
            "(3 hr)!",
            "ln(1 km)",
            "log(1 km)",
            "log2(1 gb)",
            "exp(1 km)",
            "1 km & 1",
            "~(1 km)",
            "1 << 1 km",
            "gcd(4 m, 2)",
            "asin(1 m)",
            "round(2.5, 1 m)",
            "5 km to string",
        ],
    );
}

#[test]
fn division_and_modulo_by_zero() {
    check_all_err(
        Math,
        &[
            "1/0",
            "1 / 0",
            "0/0",
            "-1 / 0",
            "1 / 0.0",
            "1 / (1 - 1)",
            "10 / (5 - 5)",
            "5 % 0",
            "5 mod 0",
            "5.5 % 0",
            "1 km / 0",
            "1 km / 0 m",
            "1 / 0 km",
            "5 km % 0 km",
            "1 / sin(0)",
            "2 + 3 / 0",
            "sqrt(1 / 0)",
        ],
    );
}

#[test]
fn non_finite_results() {
    check_all_err(
        Math,
        &[
            "10^400",
            "2^1024",
            "1e308 * 10",
            "1e308 + 1e308",
            "-1e308 * 10",
            "-1e308 - 1e308",
            "1e200 * 1e200",
            "exp(1000)",
            "170! * 170!",
            "(-8)^0.5",
            "(-1)^0.5",
            "0^-1",
            "0^-0.5",
            "1e308 km * 10",
            "log(8, 1)",
        ],
    );
}

#[test]
fn domain_errors() {
    check_all_err(
        Math,
        &["sqrt(-1)", "ln(0)", "ln(-1)", "log(0)", "log2(-1)", "log10(0)", "asin(2)", "asin(-2)", "acos(2)", "acos(-1.0001)"],
    );
}

#[test]
fn factorial_errors() {
    check_err(&[
        ("171!", Math),
        ("1000!", Math),
        ("(-1)!", Math),
        ("2.5!", Math),
        ("(1/2)!", Math),
        ("0.5!", Math),
        ("(5 km)!", UnitMismatch),
    ]);
    check_out(&[("170!", "7.25741561531e306"), ("0!", "1"), ("10!", "3628800")]);
}

#[test]
fn bad_conversion_targets() {
    check_all_err(
        Syntax,
        &["5 km to 3", "5 km to 3.5", "5 to 3", "5 to base 1", "5 to base 37", "5 km to", "5 km as", "5 km ->", "5 to base", "5 km to )", "5 km to *"],
    );
}

#[test]
fn radix_literal_and_string_lexing_errors() {
    check_all_err(Syntax, &["0x", "0b2", "0xZ1", "0b", "0o", "0o9", r#""abc"#, "'abc", r#"1 + "abc"#]);
}

#[test]
fn errors_inside_nested_expressions_propagate() {
    check_err(&[
        ("1 + (2 * (3 / 0))", Math),
        ("sqrt(4) + sqrt(-4)", Math),
        ("max(1, 2, 1 km)", UnitMismatch),
        ("(1 km + 1 hr) to m", UnitMismatch),
        ("2 * (foo + 1)", UnknownIdentifier),
        ("sqrt((1 + 2)", Syntax),
        ("abs(sqrt(1, 2))", mathparser::ErrorKind::InvalidArguments),
        ("(1 usd + 1 eur) * 2", mathparser::ErrorKind::MissingRate),
    ]);
}
