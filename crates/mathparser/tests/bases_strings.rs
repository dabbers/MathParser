//! Number bases and strings (§4 "Strings in arithmetic", §6 format targets).

mod common;
use common::*;
use mathparser::ErrorKind::{Math, Syntax, UnitMismatch, UnknownIdentifier};

#[test]
fn to_binary_hex_octal() {
    check_out(&[
        ("5 to binary", "0b101"),
        ("5 to bin", "0b101"),
        ("255 to binary", "0b11111111"),
        ("1024 to binary", "0b10000000000"),
        ("1 to binary", "0b1"),
        ("255 to hex", "0xFF"),
        ("255 to hexadecimal", "0xFF"),
        ("255 as hex", "0xFF"),
        ("255 in hex", "0xFF"),
        ("255 -> hex", "0xFF"),
        ("10 to hex", "0xA"),
        ("1024 to hex", "0x400"),
        ("3735928559 to hex", "0xDEADBEEF"),
        ("3735928559 to binary", "0b11011110101011011011111011101111"),
        ("8 to octal", "0o10"),
        ("8 to oct", "0o10"),
        ("255 to octal", "0o377"),
        ("511 to octal", "0o777"),
        ("64 to octal", "0o100"),
        ("2^53 - 1 to hex", "0x1FFFFFFFFFFFFF"),
        ("2^10 to binary", "0b10000000000"),
        ("10 + 5 to hex", "0xF"),
        ("255.0 to hex", "0xFF"),
        ("1e3 to hex", "0x3E8"),
    ]);
}

#[test]
fn zero_and_negative_radix_output() {
    check_out(&[
        ("0 to hex", "0x0"),
        ("0 to binary", "0b0"),
        ("0 to octal", "0o0"),
        ("-255 to hex", "-0xFF"),
        ("-5 to binary", "-0b101"),
        ("-8 to octal", "-0o10"),
        ("5 - 10 to hex", "-0x5"),
        ("-1 to binary", "-0b1"),
    ]);
}

#[test]
fn to_base_n() {
    check_out(&[
        ("255 to base 12", "193 (base 12)"),
        ("255 as base 12", "193 (base 12)"),
        ("255 in base 12", "193 (base 12)"),
        ("255 to base 36", "73 (base 36)"),
        ("35 to base 36", "Z (base 36)"),
        ("123456789 to base 36", "21I3V9 (base 36)"),
        ("255 to base 20", "CF (base 20)"),
        ("255 to base 3", "100110 (base 3)"),
        ("5 to base 3", "12 (base 3)"),
        ("1000 to base 7", "2626 (base 7)"),
        ("100 to base 5", "400 (base 5)"),
        ("11 to base 11", "10 (base 11)"),
        ("0 to base 7", "0 (base 7)"),
        // base 2/8/16/10 are identical to binary/octal/hex/decimal
        ("255 to base 2", "0b11111111"),
        ("255 to base 8", "0o377"),
        ("255 to base 16", "0xFF"),
        ("255 to base 10", "255"),
        ("0xFF to base 10", "255"),
    ]);
}

#[test]
fn invalid_base_is_a_syntax_error() {
    check_all_err(
        Syntax,
        &[
            "5 to base 1",
            "5 to base 37",
            "5 to base 0",
            "5 to base 100",
            "5 to base",
            "5 to base x",
            "5 to base 2.5",
            "5 to base -2",
            "5 to base to",
        ],
    );
}

#[test]
fn to_decimal() {
    check_out(&[
        ("0xFF to decimal", "255"),
        ("0xFF to dec", "255"),
        ("0xFF to number", "255"),
        ("0xFF to num", "255"),
        ("0b1010 to decimal", "10"),
        ("0o17 to decimal", "15"),
        ("1.5 to decimal", "1.5"),
        ("5 km to decimal", "5 Kilometers"),
    ]);
}

#[test]
fn radix_output_requires_integer_below_2_pow_53() {
    check_all_err(
        Math,
        &[
            "1.5 to hex",
            "0.5 to binary",
            "2.5 to octal",
            "1.5 to base 12",
            "pi to hex",
            "1/3 to binary",
            "2^53 to hex",
            "2^53 to binary",
            "-2^53 to hex",
            "1e20 to hex",
            "2^60 to base 36",
            "1.5 km to hex",
        ],
    );
}

#[test]
fn radix_output_keeps_units() {
    check_out(&[
        ("255 bytes to hex", "0xFF Bytes"),
        ("54 bytes to binary", "0b110110 Bytes"),
        ("(0b1001 + 45 as bytes) to binary", "0b110110 Bytes"),
        ("16 gb to hex", "0x10 Gigabytes"),
        ("8 km to octal", "0o10 Kilometers"),
        ("10 km/hr to hex", "0xA km/hr"),
        // explicit conversion: no auto-scaling
        ("1024 gb to hex", "0x400 Gigabytes"),
        ("120 minutes to binary", "0b1111000 Minutes"),
    ]);
}

#[test]
fn format_targets_do_not_change_the_value() {
    check_value(&[
        ("255 to hex", 255.0, None),
        ("5 to binary", 5.0, None),
        ("8 to octal", 8.0, None),
        ("255 to base 12", 255.0, None),
        ("-255 to hex", -255.0, None),
        ("255 bytes to hex", 255.0, Some("B")),
        ("1024 gb to hex", 1024.0, Some("GB")),
        ("0xFF to decimal", 255.0, None),
        ("0.5 to fraction", 0.5, None),
        ("12345 to scientific", 12345.0, None),
        ("1500 m to sci", 1500.0, Some("m")),
    ]);
}

#[test]
fn format_targets_are_not_identifiers_elsewhere() {
    check_all_err(UnknownIdentifier, &["hex", "binary + 1", "2 * octal", "fraction", "decimal(5)"]);
}

#[test]
fn strings_coerce_to_big_endian_integers() {
    check_out(&[
        (r#""a" + 1"#, "98"),
        (r#""a" + 0"#, "97"),
        (r#""a" * 2"#, "194"),
        (r#"1 + "a""#, "98"),
        (r#""hi" + 0"#, "26729"),
        (r#""AB" + 0"#, "16706"),
        (r#""Hello" + 0"#, "310939249775"),
        (r#""abcdef" + 0"#, "107075202213222"),
        (r#""é" + 0"#, "50089"),
        (r#""€" + 0"#, "14844588"),
        (r#""ééé" + 0"#, "215133899572137"),
        (r#""a" + "b""#, "195"),
        (r#"-"a""#, "-97"),
        (r#""a" ^ 2"#, "9409"),
        (r#"sqrt("d")"#, "10"),
        (r#""a" & 0x0F"#, "1"),
        (r#"'a' + 1"#, "98"),
        (r#"max("a", "b")"#, "98"),
        (r#""a" to decimal"#, "97"),
        (r#""a" to dec"#, "97"),
        (r#""hi" to number"#, "26729"),
        (r#""hi" to num"#, "26729"),
        (r#""a" + 1 to binary"#, "0b1100010"),
        (r#""a" as bytes"#, "97 Bytes"),
    ]);
    check_value(&[(r#""a" + 1"#, 98.0, None), (r#""a" to decimal"#, 97.0, None), (r#""hi" to number"#, 26729.0, None)]);
}

#[test]
fn strings_longer_than_six_bytes_do_not_coerce() {
    check_all_err(
        Math,
        &[
            r#""abcdefg" + 0"#,
            r#""abcdefg" * 1"#,
            r#"1 + "hello world""#,
            r#""abcdefg" to decimal"#,
            r#""abcdefg" to number"#,
            r#""éééé" + 0"#,
            r#"sqrt("abcdefgh")"#,
            r#""abcdefg" as bytes"#,
        ],
    );
}

#[test]
fn short_strings_to_radix_are_per_byte_and_numeric() {
    let cases: &[(&str, &str, f64)] = &[
        (r#""a" to binary"#, "0b01100001", 97.0),
        (r#"'a' to binary"#, "0b01100001", 97.0),
        (r#""a" to bin"#, "0b01100001", 97.0),
        (r#""a" to hex"#, "0x61", 97.0),
        (r#""a" to octal"#, "0o141", 97.0),
        (r#""a" to base 2"#, "0b01100001", 97.0),
        (r#""a" to base 16"#, "0x61", 97.0),
        (r#""a" to base 8"#, "0o141", 97.0),
        (r#""hi" to hex"#, "0x6869", 26729.0),
        (r#""hi" to binary"#, "0b0110100001101001", 26729.0),
        (r#""hi" to octal"#, "0o150151", 26729.0),
        (r#""AB" to hex"#, "0x4142", 16706.0),
        (r#""Hello" to hex"#, "0x48656C6C6F", 310939249775.0),
        (r#"" " to hex"#, "0x20", 32.0),
        (r#"" " to binary"#, "0b00100000", 32.0),
        (r#"" " to octal"#, "0o040", 32.0),
        (r#""0" to hex"#, "0x30", 48.0),
        (r#""0" to binary"#, "0b00110000", 48.0),
        ("\"\t\" to hex", "0x09", 9.0),
        ("\"\t\" to binary", "0b00001001", 9.0),
        ("\"\t\" to octal", "0o011", 9.0),
        (r#""é" to hex"#, "0xC3A9", 50089.0),
        (r#""é" to binary"#, "0b1100001110101001", 50089.0),
        (r#""é" to octal"#, "0o303251", 50089.0),
        (r#""€" to hex"#, "0xE282AC", 14844588.0),
        (r#""abcdef" to hex"#, "0x616263646566", 107075202213222.0),
        (r#""abcdef" to binary"#, "0b011000010110001001100011011001000110010101100110", 107075202213222.0),
        (r#""héllo" to hex"#, "0x68C3A96C6C6F", 115189570366575.0),
    ];
    let outs: Vec<(&str, &str)> = cases.iter().map(|(i, o, _)| (*i, *o)).collect();
    let vals: Vec<(&str, f64, Option<&str>)> = cases.iter().map(|(i, _, v)| (*i, *v, None)).collect();
    check_out(&outs);
    check_value(&vals);
}

#[test]
fn long_strings_to_radix_yield_text() {
    check_text(&[
        (r#""abcdefg" to hex"#, "0x61626364656667", "0x61626364656667"),
        (
            r#""abcdefg" to binary"#,
            "0b01100001011000100110001101100100011001010110011001100111",
            "0b01100001011000100110001101100100011001010110011001100111",
        ),
        (r#""abcdefg" to octal"#, "0o141142143144145146147", "0o141142143144145146147"),
        (r#""hello world" to hex"#, "0x68656C6C6F20776F726C64", "0x68656C6C6F20776F726C64"),
        (
            r#""hello world" to binary"#,
            "0b0110100001100101011011000110110001101111001000000111011101101111011100100110110001100100",
            "0b0110100001100101011011000110110001101111001000000111011101101111011100100110110001100100",
        ),
        (
            r#""hello world" to octal"#,
            "0o150145154154157040167157162154144",
            "0o150145154154157040167157162154144",
        ),
        (r#""hello world" to base 16"#, "0x68656C6C6F20776F726C64", "0x68656C6C6F20776F726C64"),
        (r#"'hello world' as hex"#, "0x68656C6C6F20776F726C64", "0x68656C6C6F20776F726C64"),
    ]);
}

#[test]
fn string_to_string_stays_itself() {
    check_text(&[
        (r#""hi" to string"#, "hi", r#""hi""#),
        (r#""hi" as text"#, "hi", r#""hi""#),
        (r#""hi" to str"#, "hi", r#""hi""#),
        (r#""hi" to ascii"#, "hi", r#""hi""#),
        (r#"'hello world' to string"#, "hello world", r#""hello world""#),
    ]);
}

#[test]
fn number_to_string() {
    check_text(&[
        ("0x6869 as string", "hi", r#""hi""#),
        ("26729 to string", "hi", r#""hi""#),
        ("1751477359 as string", "helo", r#""helo""#),
        ("97 to string", "a", r#""a""#),
        ("97 to str", "a", r#""a""#),
        ("97 to text", "a", r#""a""#),
        ("97 to ascii", "a", r#""a""#),
        ("97 as STRING", "a", r#""a""#),
        ("0x414243 to string", "ABC", r#""ABC""#),
        ("0x48656C6C6F as string", "Hello", r#""Hello""#),
        ("0xC3A9 to string", "é", r#""é""#),
        ("0xE282AC to string", "€", r#""€""#),
        ("0x616263646566 to string", "abcdef", r#""abcdef""#),
        ("0x20 to string", " ", r#"" ""#),
        ("0x123 as string", "\u{1}#", "\"\u{1}#\""),
        (r#""a" + 1 as string"#, "b", r#""b""#),
        ("96 + 1 as string", "a", r#""a""#),
        ("97.0 to string", "a", r#""a""#),
    ]);
}

/// "its minimal big-endian bytes (at least one byte)": 0 is the single byte 0x00.
#[test]
fn zero_to_string_is_one_nul_byte() {
    let ev = eval("0 to string").expect("0 to string must evaluate");
    assert_eq!(ev.value.as_text(), Some("\u{0}"));
}

#[test]
fn number_to_string_errors() {
    check_err(&[
        ("-1 to string", Math),
        ("-97 to string", Math),
        ("1.5 to string", Math),
        ("97.5 to string", Math),
        ("255 to string", Math),
        ("0x80 to string", Math),
        ("0xC3 to string", Math),
        ("0xFFFE to string", Math),
        ("2^53 to string", Math),
        ("1e20 to string", Math),
        ("5 km to string", UnitMismatch),
        ("97 bytes to string", UnitMismatch),
        ("1 usd as text", UnitMismatch),
    ]);
}

#[test]
fn chained_format_conversions() {
    check_out(&[
        ("(1 + 1) to binary", "0b10"),
        (r#""a" to decimal to hex"#, "0x61"),
        (r#""a" to decimal to binary"#, "0b1100001"),
        ("0x6869 as string to hex", "0x6869"),
        ("97 to string to binary", "0b01100001"),
        ("97 to string to decimal", "97"),
        (r#""hi" to hex to string"#, r#""hi""#),
        ("255 to hex to binary", "0b11111111"),
        ("255 to hex to decimal", "255"),
        ("5 to binary to hex", "0x5"),
        ("0b101 to binary", "0b101"),
        ("1 km to m to hex", "0x3E8 Meters"),
        ("255 bytes to bits to hex", "0x7F8 Bits"),
    ]);
}
