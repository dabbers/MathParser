//! Every worked example that appears literally in docs/SPEC.md.

mod common;
use common::*;
use mathparser::{ErrorKind, Value};

/// §8 examples table: input → interpretation → output (rows that need no rates).
#[test]
fn section_8_examples_table() {
    check_full(&[
        ("1+1", "1 + 1", "2"),
        ("sqrt(4)+24", "Sqrt(4) + 24", "26"),
        ("100 gb to kilobytes", "(100 Gigabytes) to KB", "104857600 Kilobytes"),
        ("1024gb", "1024 Gigabytes", "1 Terabyte"),
        ("45 gigabytes / 4 hours", "45 Gigabytes / 4 Hours", "11.25 GB/hr"),
        ("45 hours to minutes", "(45 Hours) to min", "2700 Minutes"),
        ("1 month to hours", "(1 Month) to hr", "730.485 Hours"),
        ("60 f to c", "(60 Degrees Fahrenheit) to °C", "15.5555555556 Degrees Celsius"),
        (r#""a" to binary"#, r#"("a") to binary"#, "0b01100001"),
        ("0x123 as string", "(0x123) as string", "\"\u{1}#\""),
        ("0b1001 + 45 as bytes", "(0b1001 + 45) as B", "54 Bytes"),
        ("45 usd / 3 hours", "45 United States Dollars / 3 Hours", "15 USD/hr"),
        ("20/40 as fraction", "(20 / 40) as fraction", "1/2"),
        ("5 km/h", "5 Kilometers / hr", "5 km/hr"),
        ("2 pi", "2 * pi", "6.28318530718"),
        ("1 mile to km to m", "((1 Mile) to km) to m", "1609.344 Meters"),
    ]);
}

/// §8 examples table: the rows that need exchange rates (EUR 0.92 per USD).
#[test]
fn section_8_examples_table_currency_rows() {
    check_full_with(
        &calc_with_rates(),
        &[
            ("45 USD to EUR", "(45 United States Dollars) to EUR", "41.4 Euros"),
            (
                "(45 usd + 25 eur) as eur",
                "(45 United States Dollars + 25 Euros) as EUR",
                "66.4 Euros",
            ),
        ],
    );
}

/// The user-facing queries, values and units as exposed through `Value`.
#[test]
fn user_queries_values() {
    check_value(&[
        ("1+1", 2.0, None),
        ("sqrt(4)+24", 26.0, None),
        ("100 gb to kilobytes", 104857600.0, Some("KB")),
        ("1024gb", 1.0, Some("TB")),
        ("45 gigabytes / 4 hours", 11.25, Some("GB/hr")),
        ("45 hours to minutes", 2700.0, Some("min")),
        ("1 month to hours", 730.485, Some("hr")),
        ("60 f to c", 140.0 / 9.0, Some("°C")),
        (r#""a" to binary"#, 97.0, None),
        ("0b1001 + 45 as bytes", 54.0, Some("B")),
        ("45 usd / 3 hours", 15.0, Some("USD/hr")),
        ("20/40 as fraction", 0.5, None),
    ]);
    check_value_with(
        &calc_with_rates(),
        &[
            ("45 USD to EUR", 41.4, Some("EUR")),
            ("(45 usd + 25 eur) as eur", 66.4, Some("EUR")),
        ],
    );
}

#[test]
fn user_query_hex_as_string_is_text() {
    check_text(&[("0x123 as string", "\u{1}#", "\"\u{1}#\"")]);
}

#[test]
fn formatted_joins_interpretation_and_output() {
    let ev = eval("sqrt(4) + 10").expect("sqrt(4) + 10 must evaluate");
    assert_eq!(ev.formatted(), "Sqrt(4) + 10 = 12");
    let ev = eval("1024gb").expect("1024gb must evaluate");
    assert_eq!(ev.formatted(), "1024 Gigabytes = 1 Terabyte");
    let ev = eval("45 hours to minutes").expect("45 hours to minutes must evaluate");
    assert_eq!(ev.formatted(), "(45 Hours) to min = 2700 Minutes");
}

/// §3 precedence examples.
#[test]
fn section_3_precedence_examples() {
    check_out(&[
        ("-2^2", "-4"),
        ("2^3^2", "512"),
        ("2 + 3 * 4", "14"),
        ("1 + 2 << 3", "24"),
        ("6 | 3 & 5", "7"),
        ("-5!", "-120"),
        ("2^3!", "64"),
        ("2^-3", "0.125"),
    ]);
}

/// §3.1 juxtaposition examples.
#[test]
fn section_3_1_juxtaposition_examples() {
    check_out(&[
        ("45 gigabytes / 4 hours", "11.25 GB/hr"),
        ("1/2 pi", "0.159154943092"),
        ("6/2(1+2)", "1"),
        ("10 m/s^2", "10 m/s^2"),
        ("2 km^2", "2 km^2"),
        ("2(3+4)", "14"),
        ("(1+2)(3+4)", "21"),
        ("2 pi", "6.28318530718"),
        ("3 sqrt(4)", "6"),
        ("2^3 km", "8 Kilometers"),
        ("2 km (3)", "6 Kilometers"),
        ("$45", "45 United States Dollars"),
        ("$45 * 2", "90 United States Dollars"),
        ("2 -3", "-1"),
    ]);
    check_all_err(ErrorKind::Syntax, &["5 ft 3 in", "2 3"]);
}

/// §3.2 `%` examples.
#[test]
fn section_3_2_percent_examples() {
    check_out(&[
        ("10 % 3", "1"),
        ("10 % (3)", "1"),
        ("20% of 50", "10"),
        ("50%", "0.5"),
        ("200 * 10%", "20"),
        ("10% + 1", "1.1"),
        ("10 % -3", "-2.9"),
    ]);
}

/// §3.3 `in` examples.
#[test]
fn section_3_3_in_examples() {
    check_out(&[
        ("5 km in miles", "3.10685596119 Miles"),
        ("5 in", "5 Inches"),
        ("5 in to cm", "12.7 Centimeters"),
        ("3 in * 2", "6 Inches"),
        ("2 in + 3 in", "5 Inches"),
        ("5 in in cm", "12.7 Centimeters"),
    ]);
}

/// §4 examples: strings in arithmetic, combination rule, operator table.
#[test]
fn section_4_value_examples() {
    check_out(&[
        (r#""a" + 1"#, "98"),
        (r#""a" + 0"#, "97"),
        (r#""hi" + 0"#, "26729"),
        ("2 hours * 30 minutes", "1 hr^2"),
        ("10 km / 2 m", "5000"),
        ("45 gb / 4 hours * 2 hours", "22.5 Gigabytes"),
        ("10 usd / 4 usd", "2.5"),
        ("1 km + 500 m", "1.5 Kilometers"),
        ("-7 % 3", "-1"),
        ("5.5 % 2", "1.5"),
        ("(2 m)^2", "4 m^2"),
        ("0^0", "1"),
        ("~5", "-6"),
    ]);
    check_all_err(ErrorKind::Math, &["(-8)^0.5", "0^-1"]);
}

/// §4 temperature examples.
#[test]
fn section_4_temperature_examples() {
    check_out(&[
        ("60 f to c", "15.5555555556 Degrees Celsius"),
        ("0 c to k", "273.15 Kelvin"),
        ("100 c to f", "212 Degrees Fahrenheit"),
        ("10 c + 5 c", "15 Degrees Celsius"),
        ("10 c + 41 f", "15 Degrees Celsius"),
        ("2 * 10 c", "20 Degrees Celsius"),
    ]);
}

/// §4.1 function examples.
#[test]
fn section_4_1_function_examples() {
    check_out(&[
        ("sqrt(16 m^2)", "4 Meters"),
        ("cbrt(-8)", "-2"),
        ("round(2.5)", "3"),
        ("round(-2.5)", "-3"),
        ("round(3.14159, 2)", "3.14"),
        ("sin(90 deg)", "1"),
        ("asin(1) to deg", "90 Degrees"),
        (r#"frombase("193", 12)"#, "255"),
    ]);
    check_all_err(ErrorKind::Math, &["sqrt(-1)", "ln(0)", "asin(2)"]);
}

/// §5 examples.
#[test]
fn section_5_unit_examples() {
    check_out(&[
        ("1 month to hours", "730.485 Hours"),
        ("1 year to days", "365.2425 Days"),
    ]);
}

/// §6 examples.
#[test]
fn section_6_conversion_examples() {
    check_out(&[
        ("0b1001 + 45 as bytes", "54 Bytes"),
        ("255 to base 12", "193 (base 12)"),
        ("5 to binary", "0b101"),
        ("255 to hex", "0xFF"),
        ("0 to hex", "0x0"),
        ("255 bytes to hex", "0xFF Bytes"),
        (r#""a" to binary"#, "0b01100001"),
        (r#""hi" to hex"#, "0x6869"),
        ("0x6869 as string", r#""hi""#),
        ("1751477359 as string", r#""helo""#),
        ("1 mile to km to m", "1609.344 Meters"),
        ("(1 + 1) to binary", "0b10"),
        (r#""a" to decimal to hex"#, "0x61"),
    ]);
    check_err(&[("5 km to 3", ErrorKind::Syntax)]);
}

/// §7.1 number examples.
#[test]
fn section_7_1_number_examples() {
    check_out(&[
        ("2^50", "1125899906842624"),
        ("0.1 + 0.2", "0.3"),
        ("1/3", "0.333333333333"),
        ("2/3", "0.666666666667"),
        ("1e21", "1e21"),
        ("1.5e-10", "1.5e-10"),
        ("2^70", "1.18059162072e21"),
        ("0.9999999999999", "1"),
    ]);
}

/// §7.2 auto-scaling examples.
#[test]
fn section_7_2_scaling_examples() {
    check_out(&[
        ("1024 gb", "1 Terabyte"),
        ("90 minutes", "1.5 Hours"),
        ("24 inches", "2 Feet"),
        ("500 mb * 4", "1.953125 Gigabytes"),
        ("45 hours to minutes", "2700 Minutes"),
        ("150 cm", "150 Centimeters"),
        ("0.5 hours", "30 Minutes"),
        ("1 gb + 1 mb", "1.0009765625 Gigabytes"),
    ]);
}

/// §7.3 unit-string examples, produced by expressions that yield those units.
#[test]
fn section_7_3_unit_string_examples() {
    check_out(&[
        ("45 gb / 4 hr", "11.25 GB/hr"),
        ("45 usd / 3 hr", "15 USD/hr"),
        ("(2 m)^2", "4 m^2"),
        ("9.8 m/s^2", "9.8 m/s^2"),
        ("6 kg * m / s^2", "6 kg*m/s^2"),
        ("2 m/(s*kg)", "2 m/(s*kg)"),
        ("1 / 2 hr", "0.5 1/hr"),
        ("3 / s^2", "3 1/s^2"),
        ("-1 m", "-1 Meters"),
        ("0.5 m to m", "0.5 Meters"),
    ]);
}

/// §7.4 format-target examples.
#[test]
fn section_7_4_format_examples() {
    check_out(&[
        ("54 bytes to binary", "0b110110 Bytes"),
        ("20/40 as fraction", "1/2"),
        ("1.5 as fraction", "3/2"),
        ("0.75 to fraction", "3/4"),
        ("4/2 as fraction", "2"),
        ("-0.25 as fraction", "-1/4"),
        ("12345 to scientific", "1.2345e4"),
        ("0.00012 to sci", "1.2e-4"),
        ("0 to scientific", "0e0"),
        (r#""hi""#, r#""hi""#),
    ]);
}

#[test]
fn string_literal_value_is_text() {
    let ev = eval(r#""hi""#).expect("string literal must evaluate");
    assert_eq!(ev.value, Value::Text("hi".to_string()));
}
