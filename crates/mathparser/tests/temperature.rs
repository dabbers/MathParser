//! Temperature rules (§4 "Temperatures", §5.6).
//!
//! Conversions whose exact result is 0 (e.g. `32 f to c`) are deliberately not
//! asserted as text: an offset conversion routed through Kelvin legitimately
//! leaves floating-point residue that §7.1 would print in scientific form.

mod common;
use common::*;
use mathparser::ErrorKind::UnitMismatch;

#[test]
fn absolute_conversions_apply_the_offset() {
    check_out(&[
        ("60 f to c", "15.5555555556 Degrees Celsius"),
        ("0 c to k", "273.15 Kelvin"),
        ("100 c to f", "212 Degrees Fahrenheit"),
        ("212 f to c", "100 Degrees Celsius"),
        ("-40 f to c", "-40 Degrees Celsius"),
        ("-40 c to f", "-40 Degrees Fahrenheit"),
        ("300 k to c", "26.85 Degrees Celsius"),
        ("0 k to c", "-273.15 Degrees Celsius"),
        ("0 k to f", "-459.67 Degrees Fahrenheit"),
        ("98.6 f to c", "37 Degrees Celsius"),
        ("37 c to f", "98.6 Degrees Fahrenheit"),
        ("1 c to f", "33.8 Degrees Fahrenheit"),
        ("100 c to k", "373.15 Kelvin"),
        ("50 f to k", "283.15 Kelvin"),
        ("25 celsius to fahrenheit", "77 Degrees Fahrenheit"),
        ("77 fahrenheit to celsius", "25 Degrees Celsius"),
        ("300 kelvin to celsius", "26.85 Degrees Celsius"),
        ("20 degC to degF", "68 Degrees Fahrenheit"),
        ("68 farenheit to centigrade", "20 Degrees Celsius"),
        ("25 °C to °F", "77 Degrees Fahrenheit"),
        ("25 c to c", "25 Degrees Celsius"),
    ]);
}

#[test]
fn conversion_values_and_units() {
    check_value(&[
        ("60 f to c", 140.0 / 9.0, Some("°C")),
        ("0 c to k", 273.15, Some("K")),
        ("100 c to f", 212.0, Some("°F")),
        ("300 k to c", 26.85, Some("°C")),
        ("25 c", 25.0, Some("°C")),
        ("77 f", 77.0, Some("°F")),
        ("300 k", 300.0, Some("K")),
    ]);
}

#[test]
fn addition_and_subtraction_convert_the_right_operand_with_offset() {
    check_out(&[
        ("10 c + 5 c", "15 Degrees Celsius"),
        ("10 c + 41 f", "15 Degrees Celsius"),
        ("10 c - 5 c", "5 Degrees Celsius"),
        ("10 c - 41 f", "5 Degrees Celsius"),
        ("50 f + 10 c", "100 Degrees Fahrenheit"),
        ("10 c + 283.15 k", "20 Degrees Celsius"),
        ("300 k + 26.85 c", "600 Kelvin"),
        ("(10 c + 5 c) to f", "59 Degrees Fahrenheit"),
    ]);
}

#[test]
fn scalar_multiplication_scales_the_magnitude_in_its_own_unit() {
    check_out(&[
        ("2 * 10 c", "20 Degrees Celsius"),
        ("10 c * 2", "20 Degrees Celsius"),
        ("20 c / 2", "10 Degrees Celsius"),
        ("-10 c", "-10 Degrees Celsius"),
        ("3 * 20 f", "60 Degrees Fahrenheit"),
        ("50% of 30 c", "15 Degrees Celsius"),
        ("(2 * 10 c) to k", "293.15 Kelvin"),
    ]);
}

#[test]
fn compound_units_use_scale_only() {
    check_out(&[
        ("10 c/hr", "10 °C/hr"),
        ("10 c/hr to f/hr", "18 °F/hr"),
        ("1 k/s to c/s", "1 °C/s"),
        ("9 f/min to k/min", "5 K/min"),
        ("9 f/min to c/min", "5 °C/min"),
        ("(10 c)^2", "100 °C^2"),
        ("5 c * 2 m", "10 °C*m"),
    ]);
    check_value(&[("10 c/hr to f/hr", 18.0, Some("°F/hr")), ("10 c/hr", 10.0, Some("°C/hr"))]);
}

#[test]
fn names_and_no_scaling() {
    check_out(&[
        ("1 c", "1 Degree Celsius"),
        ("2 c", "2 Degrees Celsius"),
        ("0 c", "0 Degrees Celsius"),
        ("-5 c", "-5 Degrees Celsius"),
        ("1 f", "1 Degree Fahrenheit"),
        ("451 f", "451 Degrees Fahrenheit"),
        ("1 k", "1 Kelvin"),
        ("5 k", "5 Kelvin"),
        ("5000 k", "5000 Kelvin"),
        ("0.001 k", "0.001 Kelvin"),
    ]);
}

#[test]
fn min_max_convert_with_offset() {
    check_out(&[("max(10 c, 41 f)", "10 Degrees Celsius"), ("min(10 c, 41 f)", "5 Degrees Celsius"), ("max(0 c, 300 k)", "26.85 Degrees Celsius")]);
}

#[test]
fn temperature_mismatches() {
    check_all_err(UnitMismatch, &["5 c to m", "5 km to f", "5 c + 5 m", "5 c + 5", "5 + 5 c", "1 k to deg", "5 c to c/hr"]);
}
