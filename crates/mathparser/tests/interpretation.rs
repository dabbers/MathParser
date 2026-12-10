//! Interpretation string (§8).

mod common;
use common::*;

#[test]
fn decimal_literals_use_number_formatting() {
    check_interp(&[
        ("1", "1"),
        ("100", "100"),
        ("1_000", "1000"),
        ("1_000_000", "1000000"),
        ("1.50", "1.5"),
        (".5", "0.5"),
        ("5.", "5"),
        ("0.1", "0.1"),
        ("1e3", "1000"),
        ("1e-3", "0.001"),
        ("1e21", "1e21"),
        ("1.5e-10", "1.5e-10"),
        ("2e3 + 1", "2000 + 1"),
        ("2.0 * 3.0", "2 * 3"),
    ]);
}

#[test]
fn radix_literals_are_normalized_in_their_own_base() {
    check_interp(&[
        ("0x1f", "0x1F"),
        ("0X1F", "0x1F"),
        ("0xff", "0xFF"),
        ("0B101", "0b101"),
        ("0b101", "0b101"),
        ("0o17", "0o17"),
        ("0xff + 0b1", "0xFF + 0b1"),
        ("0x123 as string", "(0x123) as string"),
    ]);
}

#[test]
fn strings_always_render_with_double_quotes() {
    check_interp(&[
        (r#""a""#, r#""a""#),
        ("'a'", r#""a""#),
        (r#""a" + 1"#, r#""a" + 1"#),
        ("'hi' to hex", r#"("hi") to hex"#),
        (r#""a" to binary"#, r#"("a") to binary"#),
        ("'hello world'", r#""hello world""#),
    ]);
}

#[test]
fn constants_render_lower_case() {
    check_interp(&[
        ("pi", "pi"),
        ("PI", "pi"),
        ("Pi", "pi"),
        ("π", "pi"),
        ("e", "e"),
        ("E", "e"),
        ("tau", "tau"),
        ("TAU", "tau"),
        ("2 pi", "2 * pi"),
        ("2π", "2 * pi"),
        ("2e", "2 * e"),
        ("pi * 2", "pi * 2"),
    ]);
}

#[test]
fn number_juxtaposed_with_unit_uses_name_form() {
    check_interp(&[
        ("45 gb", "45 Gigabytes"),
        ("45gb", "45 Gigabytes"),
        ("1024gb", "1024 Gigabytes"),
        ("1 gb", "1 Gigabyte"),
        ("1 month", "1 Month"),
        ("1.0 km", "1 Kilometer"),
        ("1.50 kg", "1.5 Kilograms"),
        ("1_000 m", "1000 Meters"),
        (".5 hr", "0.5 Hours"),
        ("1e3 m", "1000 Meters"),
        ("0 km", "0 Kilometers"),
        ("0x10 bytes", "0x10 Bytes"),
        ("0b101 bits", "0b101 Bits"),
        ("5 in", "5 Inches"),
        ("1 in", "1 Inch"),
        ("2 feet", "2 Feet"),
        ("1 foot", "1 Foot"),
        ("90 minutes", "90 Minutes"),
        ("5 h", "5 Hours"),
        ("3 Mb", "3 Megabits"),
        ("3 mb", "3 Megabytes"),
        ("60 f", "60 Degrees Fahrenheit"),
        ("1 c", "1 Degree Celsius"),
        ("5 k", "5 Kelvin"),
        ("90 deg", "90 Degrees"),
        ("15 usd", "15 United States Dollars"),
        ("1 usd", "1 United States Dollar"),
        ("$45", "45 United States Dollars"),
        ("45$", "45 United States Dollars"),
        ("€1", "1 Euro"),
        ("2 nmi", "2 Nautical Miles"),
        ("2 stone", "2 Stone"),
    ]);
}

#[test]
fn units_elsewhere_render_as_symbols() {
    check_interp(&[
        ("km", "km"),
        ("kilometers", "km"),
        ("km * 5", "km * 5"),
        ("5 * km", "5 * km"),
        ("(5) km", "(5) * km"),
        ("gb / hr", "GB / hr"),
        ("gigabytes per hour", "GB / hr"),
        ("pi rad", "pi * rad"),
        ("2 pi rad", "2 * pi * rad"),
        ("2^3 km", "2^3 * km"),
        ("sqrt(16) m", "Sqrt(16) * m"),
        ("5 km/h", "5 Kilometers / hr"),
        ("5 km / hour", "5 Kilometers / hr"),
        ("10 m/s^2", "10 Meters / s^2"),
        ("10 gb per hour", "10 Gigabytes / hr"),
        ("60 miles per hour", "60 Miles / hr"),
        ("2 km (3)", "2 Kilometers * (3)"),
        ("6 kg * m / s^2", "6 Kilograms * m / s^2"),
        ("1 / 2 hr", "1 / 2 Hours"),
        ("5 usd / hr", "5 United States Dollars / hr"),
        ("5 * celsius", "5 * °C"),
        ("3 * usd", "3 * USD"),
    ]);
}

#[test]
fn other_juxtaposition_renders_as_multiplication() {
    check_interp(&[
        ("2 pi", "2 * pi"),
        ("2(3)", "2 * (3)"),
        ("2(3+4)", "2 * (3 + 4)"),
        ("(1+2)(3+4)", "(1 + 2) * (3 + 4)"),
        ("3 sqrt(4)", "3 * Sqrt(4)"),
        ("1/2 pi", "1 / 2 * pi"),
        ("6/2(1+2)", "6 / 2 * (1 + 2)"),
        ("pi pi", "pi * pi"),
        ("2 pi^2", "2 * pi^2"),
    ]);
}

#[test]
fn function_calls() {
    check_interp(&[
        ("sqrt(4)", "Sqrt(4)"),
        ("SQRT(4)", "Sqrt(4)"),
        ("sQrT(4)", "Sqrt(4)"),
        ("max(1,2)", "Max(1, 2)"),
        ("max( 1 , 2 )", "Max(1, 2)"),
        ("MIN(1,2,3)", "Min(1, 2, 3)"),
        ("log10(100)", "Log10(100)"),
        ("LOG10(100)", "Log10(100)"),
        ("log2(8)", "Log2(8)"),
        ("log(8, 2)", "Log(8, 2)"),
        ("atan2(1,1)", "Atan2(1, 1)"),
        ("ATAN2(1,1)", "Atan2(1, 1)"),
        (r#"frombase("ff",16)"#, r#"Frombase("ff", 16)"#),
        ("FromBase('ff', 16)", r#"Frombase("ff", 16)"#),
        ("round(3.14159, 2)", "Round(3.14159, 2)"),
        ("sum(1,2,3)", "Sum(1, 2, 3)"),
        ("avg(1,2)", "Avg(1, 2)"),
        ("gcd(12,18)", "Gcd(12, 18)"),
        ("sqrt(sqrt(16))", "Sqrt(Sqrt(16))"),
        ("max(min(1, 2), 3)", "Max(Min(1, 2), 3)"),
        ("min(5 min, 2 hr)", "Min(5 Minutes, 2 Hours)"),
        ("sin(90 deg)", "Sin(90 Degrees)"),
        ("abs(5 km)", "Abs(5 Kilometers)"),
        ("sqrt(4)+24", "Sqrt(4) + 24"),
        ("sqrt(4) + 10", "Sqrt(4) + 10"),
        ("sqrt(2 + 2)", "Sqrt(2 + 2)"),
        ("cbrt(27)", "Cbrt(27)"),
        ("ln(e)", "Ln(e)"),
        ("exp(1)", "Exp(1)"),
        ("pow(2, 10)", "Pow(2, 10)"),
        ("floor(2.7)", "Floor(2.7)"),
        ("ceil(2.1)", "Ceil(2.1)"),
        ("trunc(2.7)", "Trunc(2.7)"),
        ("sign(5)", "Sign(5)"),
        ("lcm(4, 6)", "Lcm(4, 6)"),
        ("sinh(1)", "Sinh(1)"),
        ("acos(1)", "Acos(1)"),
    ]);
}

#[test]
fn binary_operators() {
    check_interp(&[
        ("1+1", "1 + 1"),
        ("  1   +   1  ", "1 + 1"),
        ("5-3", "5 - 3"),
        ("2*3", "2 * 3"),
        ("6/3", "6 / 3"),
        ("10 % 3", "10 % 3"),
        ("10%3", "10 % 3"),
        ("5&3", "5 & 3"),
        ("5|3", "5 | 3"),
        ("1<<4", "1 << 4"),
        ("16>>2", "16 >> 2"),
        ("2^3", "2^3"),
        ("2 ^ 3", "2^3"),
        ("2**3", "2^3"),
        ("2 ** 3", "2^3"),
        ("2^3^2", "2^3^2"),
        ("7 mod 4", "7 mod 4"),
        ("7 MOD 4", "7 mod 4"),
        ("5 xor 3", "5 xor 3"),
        ("5 XOR 3", "5 xor 3"),
        ("20% of 50", "20% * 50"),
        ("20% OF 50", "20% * 50"),
        ("6 per 3", "6 / 3"),
        ("2 + 3 * 4", "2 + 3 * 4"),
        ("1 + 2 << 3", "1 + 2 << 3"),
        ("6 | 3 & 5", "6 | 3 & 5"),
        ("10 - 4 - 3", "10 - 4 - 3"),
        ("45 gigabytes / 4 hours", "45 Gigabytes / 4 Hours"),
        ("45gb/4hours", "45 Gigabytes / 4 Hours"),
        ("1 km + 500 m", "1 Kilometer + 500 Meters"),
        ("2 in + 3 in", "2 Inches + 3 Inches"),
        ("3 in * 2", "3 Inches * 2"),
        ("$45 * 2", "45 United States Dollars * 2"),
    ]);
}

#[test]
fn unary_and_postfix_operators() {
    check_interp(&[
        ("-5", "-5"),
        ("- 5", "-5"),
        ("+5", "+5"),
        ("~5", "~5"),
        ("-pi", "-pi"),
        ("-(5)", "-(5)"),
        ("-2^2", "-2^2"),
        ("2^-3", "2^-3"),
        ("3 - -3", "3 - -3"),
        ("2 * -3", "2 * -3"),
        ("5!", "5!"),
        ("5 !", "5!"),
        ("-5!", "-5!"),
        ("2^3!", "2^3!"),
        ("50%", "50%"),
        ("50 %", "50%"),
        ("200 * 10%", "200 * 10%"),
        ("10% + 1", "10% + 1"),
        ("10 % -3", "10% - 3"),
        ("-sqrt(4)", "-Sqrt(4)"),
    ]);
}

#[test]
fn parentheses_are_preserved() {
    check_interp(&[
        ("(1)", "(1)"),
        ("((1))", "((1))"),
        ("(1 + 2) * 3", "(1 + 2) * 3"),
        ("(1+2)*3", "(1 + 2) * 3"),
        ("2 * (3 + (4 - 1))", "2 * (3 + (4 - 1))"),
        ("(2 m)^2", "(2 Meters)^2"),
        ("(-2)^2", "(-2)^2"),
        ("(1024 gb)", "(1024 Gigabytes)"),
        ("10 % (3)", "10 % (3)"),
        ("sqrt((4))", "Sqrt((4))"),
    ]);
}

#[test]
fn conversions_wrap_the_left_side_once() {
    check_interp(&[
        ("100 gb to kilobytes", "(100 Gigabytes) to KB"),
        ("45 hours to minutes", "(45 Hours) to min"),
        ("1 hour to minutes", "(1 Hour) to min"),
        ("1 + 1 to binary", "(1 + 1) to binary"),
        ("(1 + 1) to binary", "(1 + 1) to binary"),
        ("((1 + 1)) to hex", "((1 + 1)) to hex"),
        ("(5 km) to m", "(5 Kilometers) to m"),
        ("5 to km", "(5) to km"),
        ("pi to sci", "(pi) to scientific"),
        ("sqrt(4) to binary", "(Sqrt(4)) to binary"),
        ("asin(1) to deg", "(Asin(1)) to deg"),
        ("0b1001 + 45 as bytes", "(0b1001 + 45) as B"),
        ("1 mile to km to m", "((1 Mile) to km) to m"),
        (r#""a" to decimal to hex"#, r#"(("a") to decimal) to hex"#),
        ("1 km + 500 m to m", "(1 Kilometer + 500 Meters) to m"),
        ("2 * 3 km to m", "(2 * 3 Kilometers) to m"),
    ]);
}

#[test]
fn conversion_keyword_as_written() {
    check_interp(&[
        ("5 km to mi", "(5 Kilometers) to mi"),
        ("5 km TO mi", "(5 Kilometers) to mi"),
        ("5 km as mi", "(5 Kilometers) as mi"),
        ("5 km AS mi", "(5 Kilometers) as mi"),
        ("5 km in mi", "(5 Kilometers) in mi"),
        ("5 km IN miles", "(5 Kilometers) in mi"),
        ("5 km -> mi", "(5 Kilometers) to mi"),
        ("5 km->mi", "(5 Kilometers) to mi"),
        ("5 in in cm", "(5 Inches) in cm"),
        ("5 in to cm", "(5 Inches) to cm"),
        ("1 mile as km in m", "((1 Mile) as km) in m"),
    ]);
}

#[test]
fn unit_targets_render_as_symbol_unit_strings() {
    check_interp(&[
        ("1 km to meters", "(1 Kilometer) to m"),
        ("1 km to Meters", "(1 Kilometer) to m"),
        ("1 hr to mins", "(1 Hour) to min"),
        ("1 ms to us", "(1 Millisecond) to µs"),
        ("1 gb to megabits", "(1 Gigabyte) to Mbit"),
        ("60 f to c", "(60 Degrees Fahrenheit) to °C"),
        ("100 c to fahrenheit", "(100 Degrees Celsius) to °F"),
        ("0 c to k", "(0 Degrees Celsius) to K"),
        ("60 mi/hr to km/hr", "(60 Miles / hr) to km/hr"),
        ("60 mi/hr to km / hr", "(60 Miles / hr) to km/hr"),
        ("10 m/s to km per hour", "(10 Meters / s) to km/hr"),
        ("1 gb/hr to gb per day", "(1 Gigabyte / hr) to GB/day"),
        ("9.8 m/s^2 to ft/s^2", "(9.8 Meters / s^2) to ft/s^2"),
        ("10 m/s to (km/hr)", "(10 Meters / s) to km/hr"),
        ("1 km to 5 m", "(1 Kilometer) to m"),
        ("1 l to floz", "(1 Liter) to floz"),
        ("1 cup to ml", "(1 Cup) to mL"),
        ("180 deg to rad", "(180 Degrees) to rad"),
    ]);
}

#[test]
fn format_targets_render_canonically() {
    check_interp(&[
        ("255 to hex", "(255) to hex"),
        ("255 to hexadecimal", "(255) to hex"),
        ("255 TO HEX", "(255) to hex"),
        ("5 to binary", "(5) to binary"),
        ("5 to bin", "(5) to binary"),
        ("255 as Binary", "(255) as binary"),
        ("255 in hex", "(255) in hex"),
        ("8 to octal", "(8) to octal"),
        ("8 to oct", "(8) to octal"),
        ("0xFF to decimal", "(0xFF) to decimal"),
        ("0xFF to dec", "(0xFF) to decimal"),
        ("0xFF to number", "(0xFF) to decimal"),
        ("0xFF to num", "(0xFF) to decimal"),
        ("20/40 as fraction", "(20 / 40) as fraction"),
        ("0.5 to frac", "(0.5) to fraction"),
        ("12345 to scientific", "(12345) to scientific"),
        ("12345 to sci", "(12345) to scientific"),
        ("97 to string", "(97) to string"),
        ("97 to str", "(97) to string"),
        ("97 to text", "(97) to string"),
        ("97 to ascii", "(97) to string"),
        ("255 to base 12", "(255) to base 12"),
        ("255 to BASE 36", "(255) to base 36"),
        ("255 bytes to hex", "(255 Bytes) to hex"),
    ]);
}

#[test]
fn interpretation_does_not_depend_on_auto_scaling() {
    // The interpretation shows what was parsed, the output what was computed.
    check_full(&[
        ("1024 gb", "1024 Gigabytes", "1 Terabyte"),
        ("90 minutes", "90 Minutes", "1.5 Hours"),
        ("24 inches", "24 Inches", "2 Feet"),
        ("500 mb * 4", "500 Megabytes * 4", "1.953125 Gigabytes"),
        ("0.5 hours", "0.5 Hours", "30 Minutes"),
        ("1 gb + 1 mb", "1 Gigabyte + 1 Megabyte", "1.0009765625 Gigabytes"),
    ]);
}

#[test]
fn negated_literal_with_unit_keeps_name_form() {
    assert_eq!(common::interp("-5 km"), "-5 Kilometers");
    assert_eq!(common::interp("-1 km"), "-1 Kilometers");
    assert_eq!(common::interp("-2 pi"), "-2 * pi");
}
