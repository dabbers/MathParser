//! Lexical structure (§2): numbers, radix literals, strings, whitespace,
//! case-insensitivity, currency symbols, special identifier characters.

mod common;
use common::*;
use mathparser::ErrorKind;

#[test]
fn decimal_literals() {
    check_out(&[
        ("1", "1"),
        ("42", "42"),
        ("1.5", "1.5"),
        ("0.5", "0.5"),
        (".5", "0.5"),
        ("5.", "5"),
        ("5. + 1", "6"),
        (".5 + .5", "1"),
        ("1.50", "1.5"),
        ("3.14159", "3.14159"),
        ("0", "0"),
        ("0.0", "0"),
    ]);
}

#[test]
fn exponent_literals() {
    check_out(&[
        ("1e9", "1000000000"),
        ("1E3", "1000"),
        ("2e3", "2000"),
        ("2e+3", "2000"),
        ("2e+1", "20"),
        ("2e-1", "0.2"),
        ("2e-3", "0.002"),
        ("1.5E-3", "0.0015"),
        ("1.5e3", "1500"),
        ("1e0", "1"),
        (".5e1", "5"),
        ("1e3 + 1", "1001"),
    ]);
}

#[test]
fn e_without_exponent_digits_is_the_constant() {
    check_out(&[
        ("2e", "5.43656365692"),
        ("2E", "5.43656365692"),
        ("2 e", "5.43656365692"),
        ("2e + 1", "6.43656365692"),
        ("2e +1", "6.43656365692"),
        ("2e*2", "10.8731273138"),
        ("2e^2", "14.7781121979"),
    ]);
    check_err(&[
        ("2e 3", ErrorKind::Syntax),
        ("2e-", ErrorKind::Syntax),
        ("2ex", ErrorKind::UnknownIdentifier),
    ]);
}

#[test]
fn underscores_in_numbers() {
    check_out(&[
        ("1_000_000", "1000000"),
        ("1_000", "1000"),
        ("1_000.5", "1000.5"),
        ("1_0 + 1_0", "20"),
        ("12_34_56", "123456"),
        ("1_000 km to m", "1000000 Meters"),
    ]);
}

#[test]
fn malformed_numbers_and_commas() {
    check_all_err(ErrorKind::Syntax, &[".", "1..2", "1,000", "1.2.3", ". 5"]);
}

#[test]
fn radix_literals() {
    check_out(&[
        ("0x1F", "31"),
        ("0X1f", "31"),
        ("0xff", "255"),
        ("0xFF", "255"),
        ("0xfF", "255"),
        ("0x0", "0"),
        ("0xE", "14"),
        ("0x1e3", "483"),
        ("0xDEADBEEF", "3735928559"),
        ("0xdeadbeef", "3735928559"),
        ("0b1001", "9"),
        ("0B101", "5"),
        ("0b0", "0"),
        ("0b11111111", "255"),
        ("0o17", "15"),
        ("0o777", "511"),
        ("0o0", "0"),
    ]);
}

#[test]
fn radix_literals_in_arithmetic() {
    check_out(&[
        ("0xFF + 1", "256"),
        ("0x10 * 0b10", "32"),
        ("0o10 + 0x10 + 0b10 + 10", "36"),
        ("-0x10", "-16"),
        ("0xFF / 5", "51"),
        ("2^0b11", "8"),
        ("0x10 bytes", "16 Bytes"),
        ("0b1001 + 45", "54"),
        ("0xFF - 0b1", "254"),
        ("sqrt(0x10)", "4"),
        ("0b1010 | 0b0101", "15"),
        ("0xF0 & 0x3C", "48"),
        ("0x1F to binary", "0b11111"),
        ("0b1111 to hex", "0xF"),
        ("0o17 to hex", "0xF"),
        ("0xFF to octal", "0o377"),
        ("0xFF to decimal", "255"),
    ]);
}

#[test]
fn radix_prefix_without_valid_digits_is_syntax_error() {
    check_all_err(ErrorKind::Syntax, &["0x", "0b", "0o", "0b2", "0xZ1", "0o8", "0xG", "0x + 1"]);
}

#[test]
fn string_literals_both_quote_kinds() {
    check_text(&[
        (r#""a""#, "a", r#""a""#),
        ("'a'", "a", r#""a""#),
        (r#""hello world""#, "hello world", r#""hello world""#),
        ("'hello world'", "hello world", r#""hello world""#),
        (r#"'say "hi"'"#, r#"say "hi""#, r#""say "hi"""#),
        (r#""it's""#, "it's", r#""it's""#),
        (r#""""#, "", r#""""#),
        ("''", "", r#""""#),
        (r#""  spaced  ""#, "  spaced  ", r#""  spaced  ""#),
        (r#""1+1""#, "1+1", r#""1+1""#),
        (r#""héllo wörld""#, "héllo wörld", r#""héllo wörld""#),
        // no escape sequences: the backslash and the n are two ordinary characters
        (r#""a\nb""#, r"a\nb", r#""a\nb""#),
        (r#"  "padded"  "#, "padded", r#""padded""#),
    ]);
}

#[test]
fn unterminated_strings() {
    check_all_err(ErrorKind::Syntax, &[r#""abc"#, "'abc", r#""abc'"#, r#"'abc""#, r#"""#, "'", r#"1 + "a"#]);
}

#[test]
fn whitespace_is_insignificant() {
    check_out(&[
        ("1+1", "2"),
        (" 1 + 1 ", "2"),
        ("1    +    1", "2"),
        ("\t1\t+\t1\t", "2"),
        ("1\n+\n1", "2"),
        ("      1+1", "2"),
        ("2*(3+4)", "14"),
        (" 2 * ( 3 + 4 ) ", "14"),
        ("sqrt( 4 )", "2"),
        ("max( 1 , 2 )", "2"),
        ("max(1,2)", "2"),
        ("45gb", "45 Gigabytes"),
        ("45   gb", "45 Gigabytes"),
        ("5km to m", "5000 Meters"),
        ("5 km   to   m", "5000 Meters"),
        ("45gb/4hours", "11.25 GB/hr"),
        ("2^3", "8"),
        ("2 ^ 3", "8"),
        ("5 !", "120"),
        ("1<<4", "16"),
        ("1 << 4", "16"),
        ("7&3", "3"),
        ("7|8", "15"),
        ("1km->m", "1000 Meters"),
        ("1 km -> m", "1000 Meters"),
    ]);
}

#[test]
fn function_names_are_case_insensitive() {
    check_out(&[
        ("SQRT(16)", "4"),
        ("Sqrt(16)", "4"),
        ("sQrT(16)", "4"),
        ("MAX(1, 2)", "2"),
        ("Min(1, 2)", "1"),
        ("LOG10(100)", "2"),
        ("Log2(8)", "3"),
        ("ABS(-3)", "3"),
        ("ROUND(2.5)", "3"),
        ("ATAN2(1, 1) to deg", "45 Degrees"),
        (r#"FROMBASE("ff", 16)"#, "255"),
    ]);
}

#[test]
fn constants_are_case_insensitive() {
    check_out(&[
        ("pi", "3.14159265359"),
        ("PI", "3.14159265359"),
        ("Pi", "3.14159265359"),
        ("π", "3.14159265359"),
        ("2π", "6.28318530718"),
        ("e", "2.71828182846"),
        ("E", "2.71828182846"),
        ("tau", "6.28318530718"),
        ("TAU", "6.28318530718"),
        ("Tau", "6.28318530718"),
    ]);
}

#[test]
fn keywords_are_case_insensitive() {
    check_out(&[
        ("5 km TO m", "5000 Meters"),
        ("5 km To m", "5000 Meters"),
        ("5 km AS m", "5000 Meters"),
        ("5 km As m", "5000 Meters"),
        ("5 km IN m", "5000 Meters"),
        ("7 MOD 4", "3"),
        ("7 Mod 4", "3"),
        ("5 XOR 3", "6"),
        ("5 Xor 3", "6"),
        ("10 GB PER HOUR", "10 GB/hr"),
        ("20% OF 50", "10"),
        ("255 to BASE 2", "0b11111111"),
        ("255 TO HEX", "0xFF"),
        ("255 to Binary", "0b11111111"),
        ("0.5 to FRACTION", "1/2"),
    ]);
}

#[test]
fn currency_symbols_prefix_and_postfix() {
    check_full(&[
        ("$45", "45 United States Dollars", "45 United States Dollars"),
        ("$ 45", "45 United States Dollars", "45 United States Dollars"),
        ("45$", "45 United States Dollars", "45 United States Dollars"),
        ("45 $", "45 United States Dollars", "45 United States Dollars"),
        ("$1", "1 United States Dollar", "1 United States Dollar"),
        ("1$", "1 United States Dollar", "1 United States Dollar"),
        ("€45", "45 Euros", "45 Euros"),
        ("45€", "45 Euros", "45 Euros"),
        ("1€", "1 Euro", "1 Euro"),
        ("£45", "45 British Pounds", "45 British Pounds"),
        ("45£", "45 British Pounds", "45 British Pounds"),
        ("¥45", "45 Japanese Yen", "45 Japanese Yen"),
        ("45¥", "45 Japanese Yen", "45 Japanese Yen"),
        ("$45.5", "45.5 United States Dollars", "45.5 United States Dollars"),
    ]);
    check_value(&[
        ("$45", 45.0, Some("USD")),
        ("45€", 45.0, Some("EUR")),
        ("£45", 45.0, Some("GBP")),
        ("¥45", 45.0, Some("JPY")),
    ]);
}

#[test]
fn currency_symbols_in_expressions() {
    check_out(&[
        ("$45 * 2", "90 United States Dollars"),
        ("2 * $45", "90 United States Dollars"),
        ("$45 + $5", "50 United States Dollars"),
        ("$45 + 5$", "50 United States Dollars"),
        ("45$ + 5 usd", "50 United States Dollars"),
        ("$45 - 5 dollars", "40 United States Dollars"),
        ("-$5", "-5 United States Dollars"),
        ("$1.50 * 3", "4.5 United States Dollars"),
        ("$2^2", "4 United States Dollars"),
        ("$45 to usd", "45 United States Dollars"),
        ("$45 / 3 hours", "15 USD/hr"),
        ("€10 + €5", "15 Euros"),
        ("£10 / 4", "2.5 British Pounds"),
        ("¥100 * 3", "300 Japanese Yen"),
        ("$10 / $4", "2.5"),
    ]);
}

#[test]
fn special_identifier_start_characters() {
    check_out(&[
        ("5 µs", "5 Microseconds"),
        ("5 μs", "5 Microseconds"),
        ("5 µm", "5 Micrometers"),
        ("5 μm", "5 Micrometers"),
        ("25 °C", "25 Degrees Celsius"),
        ("25°C", "25 Degrees Celsius"),
        ("77 °F to °C", "25 Degrees Celsius"),
        ("90°", "90 Degrees"),
        ("90 °", "90 Degrees"),
        ("sin(90°)", "1"),
    ]);
    check_all_err(ErrorKind::UnknownIdentifier, &["_x", "x_1", "_", "°Q"]);
}

#[test]
fn unexpected_characters_are_syntax_errors() {
    check_all_err(
        ErrorKind::Syntax,
        &["1 # 2", "1 @ 2", "1 = 2", "{1}", "[1]", "1;", "1 ? 2", "\\", "1 < 2", "1 > 2", "1 ` 2", "#"],
    );
}
