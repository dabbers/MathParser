//! Order of operations (§3): precedence levels, associativity, juxtaposition,
//! `%` and `in` disambiguation.

mod common;
use common::*;
use mathparser::ErrorKind;

#[test]
fn additive_vs_multiplicative() {
    check_out(&[
        ("2 + 3 * 4", "14"),
        ("2 * 3 + 4", "10"),
        ("2 + 12 / 4", "5"),
        ("12 / 4 + 2", "5"),
        ("10 - 2 * 3", "4"),
        ("2 * 3 - 10", "-4"),
        ("1 + 2 * 3 + 4", "11"),
        ("1 + 7 mod 4", "4"),
        ("2 + 10 % 3", "3"),
        ("10 % 3 + 1", "2"),
        ("(2 + 3) * 4", "20"),
        ("2 * (3 + 4)", "14"),
    ]);
}

#[test]
fn left_associativity_of_additive_and_multiplicative() {
    check_out(&[
        ("10 - 4 - 3", "3"),
        ("10 - (4 - 3)", "9"),
        ("2 - 3 + 4", "3"),
        ("100 / 10 / 2", "5"),
        ("100 / (10 / 2)", "20"),
        ("8 / 4 * 2", "4"),
        ("8 * 4 / 2", "16"),
        ("2 * 3 % 4", "2"),
        ("10 % 4 * 2", "4"),
        ("7 mod 4 * 2", "6"),
        ("2 * 7 mod 4", "2"),
        ("100 / 5 % 7", "6"),
        ("20 mod 7 mod 4", "2"),
    ]);
}

#[test]
fn power_is_right_associative() {
    check_out(&[
        ("2^3^2", "512"),
        ("(2^3)^2", "64"),
        ("2^2^3", "256"),
        ("4^3^2", "262144"),
        ("2**3**2", "512"),
        ("2 ** 3", "8"),
        ("2 ^ 3 ** 2", "512"),
    ]);
}

#[test]
fn power_vs_multiplicative() {
    check_out(&[
        ("2 * 3^2", "18"),
        ("2^2 * 3", "12"),
        ("18 / 3^2", "2"),
        ("2^3 % 5", "3"),
        ("10 % 3^2", "1"),
        ("(2 * 3)^2", "36"),
    ]);
}

#[test]
fn unary_minus_vs_power() {
    check_out(&[
        ("-2^2", "-4"),
        ("(-2)^2", "4"),
        ("2^-3", "0.125"),
        ("2^-2", "0.25"),
        ("-2^-2", "-0.25"),
        ("2^-2^2", "0.0625"),
        ("10 - -2^2", "14"),
        ("2^+3", "8"),
        ("~2^2", "-5"),
    ]);
}

#[test]
fn unary_operators() {
    check_out(&[
        ("-5", "-5"),
        ("- 5", "-5"),
        ("+5", "5"),
        ("-(5)", "-5"),
        ("-(-5)", "5"),
        ("-5 + 3", "-2"),
        ("-5 * -3", "15"),
        ("3 - -3", "6"),
        ("2 - +3", "-1"),
        ("2 * -3", "-6"),
        ("2 / -4", "-0.5"),
        ("-pi", "-3.14159265359"),
        ("-sqrt(4)", "-2"),
        ("~5", "-6"),
        ("~0", "-1"),
        ("~(-1)", "0"),
        ("~5 + 1", "-5"),
        ("-5 km", "-5 Kilometers"),
        ("+5 km", "5 Kilometers"),
    ]);
}

#[test]
fn postfix_factorial_binds_tightest() {
    check_out(&[
        ("5!", "120"),
        ("0!", "1"),
        ("1!", "1"),
        ("-5!", "-120"),
        ("2^3!", "64"),
        ("3!^2", "36"),
        ("5! / 3!", "20"),
        ("2 * 3!", "12"),
        ("3! + 1", "7"),
        ("(2 + 1)!", "6"),
        ("5 !", "120"),
    ]);
}

#[test]
fn postfix_percent() {
    check_out(&[
        ("50%", "0.5"),
        ("50 %", "0.5"),
        ("(50%)", "0.5"),
        ("-50%", "-0.5"),
        ("50% * 10", "5"),
        ("200 * 10%", "20"),
        ("10% + 1", "1.1"),
        ("100 - 10%", "99.9"),
        ("50% + 50%", "1"),
        ("50%^2", "0.25"),
        ("2^50%", "1.41421356237"),
        ("20% of 50", "10"),
        ("50% of 80", "40"),
        ("10 % of 50", "5"),
        ("max(50%, 0.2)", "0.5"),
        ("50% to fraction", "1/2"),
        ("50% as fraction", "1/2"),
    ]);
}

#[test]
fn percent_is_modulo_before_an_unsigned_operand() {
    check_out(&[
        ("10 % 3", "1"),
        ("10%3", "1"),
        ("10 %3", "1"),
        ("10 % (3)", "1"),
        ("(10) % (3)", "1"),
        ("10 % pi", "0.575222039231"),
        ("10 % sqrt(9)", "1"),
        ("10 % ~3", "2"),
        (r#"10 % "a""#, "10"),
        ("-7 % 3", "-1"),
        ("5.5 % 2", "1.5"),
        ("7 m % 2 m", "1 Meter"),
    ]);
}

#[test]
fn percent_is_postfix_before_operators_and_keywords() {
    check_out(&[
        ("10 % -3", "-2.9"),
        ("7 % -3", "-2.93"),
        ("10 % + 3", "3.1"),
        ("10% % 3", "0.1"),
        ("10 % * 3", "0.3"),
        ("10 % / 4", "0.025"),
        ("(10 %)", "0.1"),
        ("sum(10 %, 1)", "1.1"),
    ]);
}

#[test]
fn percent_keeps_units() {
    check_out(&[
        ("(50 km)%", "500 Meters"),
        ("20% of 50 km", "10 Kilometers"),
        ("10% of 200 usd", "20 United States Dollars"),
    ]);
}

#[test]
fn bitwise_precedence_levels() {
    check_out(&[
        // | is lower than xor
        ("1 | 2 xor 3", "1"),
        ("3 xor 2 | 1", "1"),
        // xor is lower than &
        ("6 xor 3 & 5", "7"),
        ("12 & 10 xor 5", "13"),
        // | is lower than &
        ("6 | 3 & 5", "7"),
        ("5 & 3 | 6", "7"),
        // & is lower than shifts
        ("6 & 3 << 1", "6"),
        ("1 << 2 & 4", "4"),
        // shifts are lower than + -
        ("1 + 2 << 3", "24"),
        ("1 << 2 + 3", "32"),
        ("16 >> 1 + 1", "4"),
        ("1 << 2 * 3", "64"),
        // arithmetic binds tighter than every bitwise operator
        ("2 * 3 & 5", "4"),
        ("1 | 2 + 4", "7"),
        ("7 & 3 + 1", "4"),
        ("1 xor 1 + 1", "3"),
        // unary binds tighter than bitwise
        ("-5 & 3", "3"),
        ("~5 & 7", "2"),
    ]);
}

#[test]
fn bitwise_left_associativity() {
    check_out(&[
        ("1 << 3 >> 1", "4"),
        ("256 >> 2 << 1", "128"),
        ("1 << 2 << 3", "32"),
        ("7 & 3 & 1", "1"),
        ("1 | 2 | 4", "7"),
        ("7 xor 2 xor 1", "4"),
    ]);
}

#[test]
fn conversion_binds_loosest() {
    check_out(&[
        ("1 + 1 to binary", "0b10"),
        ("5 | 2 to hex", "0x7"),
        ("1 << 4 to hex", "0x10"),
        ("0xF0 | 0x0F to hex", "0xFF"),
        ("5 & 3 to binary", "0b1"),
        ("1 km + 500 m to m", "1500 Meters"),
        ("2 * 3 km to m", "6000 Meters"),
        ("1 mile to km to m", "1609.344 Meters"),
        ("2 ^ 4 as hex", "0x10"),
    ]);
}

#[test]
fn nested_parentheses() {
    check_out(&[
        ("((((1))))", "1"),
        ("(1 + 2) * (3 + 4)", "21"),
        ("2 * (3 + (4 - 1))^2", "72"),
        ("((2 + 3) * (4 - 1)) / 5", "3"),
        ("(((1 + 2) * 3) + 4) * 5", "65"),
        ("-(2 + 3)", "-5"),
        ("(2)", "2"),
        ("((2 + 3))", "5"),
        ("2 * ((3))", "6"),
    ]);
}

#[test]
fn juxtaposition_multiplies() {
    check_out(&[
        ("2(3+4)", "14"),
        ("2 (3+4)", "14"),
        ("(1+2)(3+4)", "21"),
        ("(1+2) (3+4)", "21"),
        ("2 pi", "6.28318530718"),
        ("2pi", "6.28318530718"),
        ("3 sqrt(4)", "6"),
        ("pi pi", "9.86960440109"),
        ("2 (-3)", "-6"),
        ("-2 pi", "-6.28318530718"),
        ("(2)(3)(4)", "24"),
        ("2 km (3)", "6 Kilometers"),
    ]);
}

#[test]
fn juxtaposition_binds_tighter_than_mul_div() {
    check_out(&[
        ("1/2 pi", "0.159154943092"),
        ("1/2 * pi", "1.57079632679"),
        ("6/2(1+2)", "1"),
        ("6/2*(1+2)", "9"),
        ("4 pi / 2 pi", "2"),
        ("2 pi * 3", "18.8495559215"),
        ("2 * 3 pi", "18.8495559215"),
        ("45 gigabytes / 4 hours", "11.25 GB/hr"),
        ("100 km / 2 hr", "50 km/hr"),
        ("10 km / 2 m", "5000"),
    ]);
}

#[test]
fn juxtaposition_binds_looser_than_power() {
    check_out(&[
        ("2 pi^2", "19.7392088022"),
        ("2^3 km", "8 Kilometers"),
        ("2 km^2", "2 km^2"),
        ("(2 km)^2", "4 km^2"),
        ("10 m/s^2", "10 m/s^2"),
        ("2 (3)^2", "18"),
    ]);
}

#[test]
fn juxtaposition_right_operand_cannot_be_a_number_or_string() {
    check_all_err(
        ErrorKind::Syntax,
        &["2 3", "5 ft 3 in", "(2) 3", "pi 2", "5 km 2", r#"2 "a""#, r#""a" "b""#, "1.2.3"],
    );
}

#[test]
fn space_minus_is_subtraction_not_juxtaposed_negation() {
    check_out(&[("2 -3", "-1"), ("2 - 3", "-1"), ("2-3", "-1"), ("pi -pi", "0"), ("5 km -2 km", "3 Kilometers")]);
}

#[test]
fn in_as_conversion_keyword() {
    check_out(&[
        ("5 km in miles", "3.10685596119 Miles"),
        ("5 km in m", "5000 Meters"),
        ("5 km IN m", "5000 Meters"),
        ("5 in in cm", "12.7 Centimeters"),
        ("255 in hex", "0xFF"),
        ("255 in base 2", "0b11111111"),
        ("5 in (cm)", "5 Centimeters"),
    ]);
    check_out_with(&calc_with_rates(), &[("45 usd in €", "41.4 Euros")]);
}

#[test]
fn in_as_inch() {
    check_out(&[
        ("5 in", "5 Inches"),
        ("1 in", "1 Inch"),
        ("5 in to cm", "12.7 Centimeters"),
        ("3 in * 2", "6 Inches"),
        ("2 in + 3 in", "5 Inches"),
        ("(5 in)", "5 Inches"),
        ("24 in", "2 Feet"),
        ("12 in to ft", "1 Foot"),
        ("10 in / 4", "2.5 Inches"),
        ("max(2 in, 3 in)", "3 Inches"),
        ("1 ft to in", "12 Inches"),
    ]);
    check_err(&[("5 in + 2", ErrorKind::UnitMismatch)]);
}
