//! Internal smoke tests (the main suite lives in `tests/`).

use crate::{evaluate, Calculator, ErrorKind};

fn out(s: &str) -> String {
    match evaluate(s) {
        Ok(e) => e.output,
        Err(e) => format!("ERR {:?}", e.kind),
    }
}

#[test]
fn no_panic_on_hostile_input() {
    let n = 5000;
    let cases = [
        "(".repeat(n),
        format!("{}1{}", "(".repeat(200), ")".repeat(200)),
        format!("{}1{}", "(".repeat(127), ")".repeat(127)),
        "-".repeat(n) + "1",
        "2^".repeat(n) + "2",
        "$".repeat(n) + "1",
        "sqrt(".repeat(n),
        format!("{}1{}", "abs(-(".repeat(60), "))".repeat(60)),
        "1+".repeat(50_000) + "1",
        "1 to m ".repeat(20_000),
        "m ".repeat(50_000),
        "5".to_string() + &"!".repeat(50_000),
        "5".to_string() + &"%".repeat(50_000),
        "~".repeat(n) + "1",
        "max(".to_string() + &"1,".repeat(50_000) + "1)",
        "\u{0}\u{ffff}💥 1e999999 0x 0b2 ..  'abc".to_string(),
        "9".repeat(5000),
        "0x".to_string() + &"F".repeat(5000),
        "\"".to_string() + &"é".repeat(5000) + "\" to hex",
        "(2 m)^2147483647 ^ 2".to_string(),
        "m^2147483647 * m^2147483647".to_string(),
        "1 << 63 >> 63".to_string(),
        "170! * 170!".to_string(),
    ];
    for c in &cases {
        let _ = evaluate(c);
    }
    assert_eq!(out(&("1+".repeat(50_000) + "1")), "50001");
    assert_eq!(out(&format!("{}1{}", "(".repeat(100), ")".repeat(100))), "1");
}

#[test]
fn assorted() {
    let t: &[(&str, &str)] = &[
        ("-2^2", "-4"),
        ("2^3^2", "512"),
        ("1 + 2 << 3", "24"),
        ("6 | 3 & 5", "7"),
        ("-5!", "-120"),
        ("2^3!", "64"),
        ("1/2 pi", "0.159154943092"),
        ("6/2(1+2)", "1"),
        ("10 m/s^2", "10 m/s^2"),
        ("2 km^2", "2 km^2"),
        ("(1+2)(3+4)", "21"),
        ("3 sqrt(4)", "6"),
        ("2^3 km", "8 Kilometers"),
        ("2 km (3)", "6 Kilometers"),
        ("$45 * 2", "90 United States Dollars"),
        ("45$", "45 United States Dollars"),
        ("10 % 3", "1"),
        ("20% of 50", "10"),
        ("200 * 10%", "20"),
        ("10 % -3", "-2.9"),
        ("5 in", "5 Inches"),
        ("5 in to cm", "12.7 Centimeters"),
        ("5 in in cm", "12.7 Centimeters"),
        ("2 in + 3 in", "5 Inches"),
        ("5 km in miles", "3.10685596119 Miles"),
        ("5 ft 3 in", "ERR Syntax"),
        ("2 3", "ERR Syntax"),
        ("\"a\" + 1", "98"),
        ("2 hours * 30 minutes", "1 hr^2"),
        ("10 km / 2 m", "5000"),
        ("45 gb / 4 hours * 2 hours", "22.5 Gigabytes"),
        ("10 usd / 4 usd", "2.5"),
        ("1 km + 500 m", "1.5 Kilometers"),
        ("-7 % 3", "-1"),
        ("5.5 % 2", "1.5"),
        ("(2 m)^2", "4 m^2"),
        ("0^0", "1"),
        ("(-8)^0.5", "ERR Math"),
        ("~5", "-6"),
        ("0 c to k", "273.15 Kelvin"),
        ("100 c to f", "212 Degrees Fahrenheit"),
        ("10 c + 41 f", "15 Degrees Celsius"),
        ("2 * 10 c", "20 Degrees Celsius"),
        ("sqrt(16 m^2)", "4 Meters"),
        ("cbrt(-8)", "-2"),
        ("round(-2.5)", "-3"),
        ("round(3.14159, 2)", "3.14"),
        ("sin(90 deg)", "1"),
        ("asin(1) to deg", "90 Degrees"),
        ("frombase(\"193\", 12)", "255"),
        ("1 month to hours", "730.485 Hours"),
        ("1 year to days", "365.2425 Days"),
        ("0b1001 + 45 as bytes", "54 Bytes"),
        ("5 km to 3", "ERR Syntax"),
        ("255 to base 12", "193 (base 12)"),
        ("255 bytes to hex", "0xFF Bytes"),
        ("-255 to hex", "-0xFF"),
        ("\"hi\" to hex", "0x6869"),
        ("1751477359 as string", "\"helo\""),
        ("\"a\" to decimal to hex", "0x61"),
        ("1125899906842624", "1125899906842624"),
        ("0.1 + 0.2", "0.3"),
        ("2/3", "0.666666666667"),
        ("1e21", "1e21"),
        ("1.5e-10", "1.5e-10"),
        ("2^70", "1.18059162072e21"),
        ("0.9999999999999", "1"),
        ("1024 gb", "1 Terabyte"),
        ("90 minutes", "1.5 Hours"),
        ("24 inches", "2 Feet"),
        ("500 mb * 4", "1.953125 Gigabytes"),
        ("150 cm", "150 Centimeters"),
        ("0.5 hours", "30 Minutes"),
        ("1 gb + 1 mb", "1.0009765625 Gigabytes"),
        ("9.8 m/s^2", "9.8 m/s^2"),
        ("6 kg m/s^2", "6 kg*m/s^2"),
        ("2 m/(s kg)", "2 m/(s*kg)"),
        ("0.5/hr", "0.5 1/hr"),
        ("3/s^2", "3 1/s^2"),
        ("1.5 as fraction", "3/2"),
        ("4/2 as fraction", "2"),
        ("-0.25 as fraction", "-1/4"),
        ("12345 to scientific", "1.2345e4"),
        ("0.00012 to sci", "1.2e-4"),
        ("0 to sci", "0e0"),
        ("1/3 as fraction", "1/3"),
        ("2e", "5.43656365692"),
        ("1 Mb to b", "1000000 Bits"),
        ("1 mB to B", "1048576 Bytes"),
        ("sqrt()", "ERR InvalidArguments"),
        ("foo(1)", "ERR UnknownIdentifier"),
        ("5 usd to eur", "ERR MissingRate"),
        ("1 m + 1 s", "ERR UnitMismatch"),
        ("1 m + 1", "ERR UnitMismatch"),
        ("", "ERR Syntax"),
        ("1 +", "ERR Syntax"),
        ("(1", "ERR Syntax"),
        ("1/0", "ERR Math"),
        ("171!", "ERR Math"),
        ("\"abcdefg\" + 1", "ERR Math"),
        ("\"abcdefg\" to binary", "0b01100001011000100110001101100100011001010110011001100111"),
    ];
    let mut bad = Vec::new();
    for (i, o) in t {
        let got = out(i);
        if &got != o {
            bad.push(format!("{i:?}: got {got:?}, want {o:?}"));
        }
    }
    assert!(bad.is_empty(), "\n{}", bad.join("\n"));
}

#[test]
fn currency_and_interp() {
    let mut c = Calculator::new();
    c.set_rates("usd", [("eur", 0.92), ("xyz", 2.0)]);
    let e = c.evaluate("45 USD to EUR").unwrap();
    assert_eq!(e.formatted(), "(45 United States Dollars) to EUR = 41.4 Euros");
    let e = c.evaluate("(45 usd + 25 eur) as eur").unwrap();
    assert_eq!(e.formatted(), "(45 United States Dollars + 25 Euros) as EUR = 66.4 Euros");
    assert_eq!(c.evaluate("3 xyz to usd").unwrap().output, "1.5 United States Dollars");
    assert_eq!(c.evaluate("1 usd to xyz").unwrap().output, "2 XYZ");
    assert_eq!(c.evaluate("5 gbp to usd").unwrap_err().kind, ErrorKind::MissingRate);
    let e = evaluate("1 mile to km to m").unwrap();
    assert_eq!(e.formatted(), "((1 Mile) to km) to m = 1609.344 Meters");
    let e = evaluate("5 km/h").unwrap();
    assert_eq!(e.formatted(), "5 Kilometers / hr = 5 km/hr");
    let e = evaluate("0x123 as string").unwrap();
    assert_eq!(e.formatted(), "(0x123) as string = \"\u{1}#\"");
}
