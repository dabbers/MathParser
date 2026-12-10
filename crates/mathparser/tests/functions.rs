//! Functions and constants (§4.1).

mod common;
use common::*;
use mathparser::ErrorKind::{InvalidArguments, Math, UnitMismatch, UnknownIdentifier};

#[test]
fn sqrt_and_cbrt() {
    check_out(&[
        ("sqrt(4)", "2"),
        ("sqrt(0)", "0"),
        ("sqrt(100)", "10"),
        ("sqrt(2.25)", "1.5"),
        ("sqrt(2)", "1.41421356237"),
        ("sqrt(3)", "1.73205080757"),
        ("cbrt(27)", "3"),
        ("cbrt(1000)", "10"),
        ("cbrt(-8)", "-2"),
        ("cbrt(0)", "0"),
    ]);
    check_err(&[("sqrt(-1)", Math), ("sqrt(-0.0001)", Math), ("sqrt(-4 m^2)", Math)]);
}

#[test]
fn sqrt_and_cbrt_with_units() {
    check_out(&[
        ("sqrt(16 m^2)", "4 Meters"),
        ("sqrt(9 km^2)", "3 Kilometers"),
        ("sqrt(1 hr^2)", "1 Hour"),
        ("sqrt(16 m^4)", "4 m^2"),
        ("sqrt(4 m^2 / 1 s^2)", "2 m/s"),
        ("sqrt(3 m * 12 m)", "6 Meters"),
        ("cbrt(8 m^3)", "2 Meters"),
        ("cbrt(27 m^6)", "3 m^2"),
    ]);
    check_all_err(UnitMismatch, &["sqrt(4 m)", "sqrt(8 m^3)", "cbrt(8 m^2)", "cbrt(8 m)", "sqrt(4 m^2/s)"]);
}

#[test]
fn abs_floor_ceil_trunc_sign() {
    check_out(&[
        ("abs(-3)", "3"),
        ("abs(5)", "5"),
        ("abs(-3.5)", "3.5"),
        ("abs(0)", "0"),
        ("floor(2.7)", "2"),
        ("floor(-2.5)", "-3"),
        ("floor(3)", "3"),
        ("ceil(2.1)", "3"),
        ("ceil(-2.5)", "-2"),
        ("ceil(3)", "3"),
        ("trunc(2.7)", "2"),
        ("trunc(-2.7)", "-2"),
        ("sign(-5)", "-1"),
        ("sign(0)", "0"),
        ("sign(5)", "1"),
        ("sign(0.001)", "1"),
        // results that are negative zero print as 0
        ("ceil(-0.5)", "0"),
        ("trunc(-0.5)", "0"),
    ]);
}

#[test]
fn abs_floor_ceil_trunc_keep_units_sign_drops_them() {
    check_out(&[
        ("abs(-5 km)", "5 Kilometers"),
        ("abs(-2 hr)", "2 Hours"),
        ("floor(2.7 m)", "2 Meters"),
        ("floor(1.5 hr)", "1 Hour"),
        ("ceil(1.2 km)", "2 Kilometers"),
        ("trunc(2.7 kg)", "2 Kilograms"),
        ("abs(-5 km/hr)", "5 km/hr"),
        // operates on the magnitude in its own unit (90 min), then auto-scales
        ("floor(90.5 min)", "1.5 Hours"),
        ("sign(3 km)", "1"),
        ("sign(-3 km)", "-1"),
    ]);
    check_value(&[
        ("abs(-5 km)", 5.0, Some("km")),
        ("sign(3 km)", 1.0, None),
        ("sign(-2 hr)", -1.0, None),
    ]);
}

#[test]
fn round_half_away_from_zero() {
    check_out(&[
        ("round(2.5)", "3"),
        ("round(-2.5)", "-3"),
        ("round(0.5)", "1"),
        ("round(-0.5)", "-1"),
        ("round(1.5)", "2"),
        ("round(3.5)", "4"),
        ("round(2.4)", "2"),
        ("round(2.6)", "3"),
        ("round(-3.7)", "-4"),
        ("round(7)", "7"),
        ("round(-0.4)", "0"),
    ]);
}

#[test]
fn round_with_digits() {
    check_out(&[
        ("round(3.14159, 2)", "3.14"),
        ("round(3.14159, 4)", "3.1416"),
        ("round(3.14159, 0)", "3"),
        ("round(2.5, 0)", "3"),
        ("round(1234.5678, 2)", "1234.57"),
        ("round(1234.5678, -2)", "1200"),
        ("round(15, -1)", "20"),
        ("round(-15, -1)", "-20"),
        ("round(1/3, 4)", "0.3333"),
        ("round(pi, 4)", "3.1416"),
        ("round(e, 2)", "2.72"),
        ("round(2.5 m)", "3 Meters"),
        ("round(2.567 km, 1)", "2.6 Kilometers"),
    ]);
    check_err(&[
        ("round()", InvalidArguments),
        ("round(1, 2, 3)", InvalidArguments),
        ("round(2.5, 1.5)", Math),
        ("round(2.5, 1 m)", UnitMismatch),
    ]);
}

#[test]
fn min_and_max() {
    check_out(&[
        ("min(1, 2)", "1"),
        ("max(1, 2)", "2"),
        ("max(1, 2, 3)", "3"),
        ("min(3, 1, 2)", "1"),
        ("min(5)", "5"),
        ("max(5)", "5"),
        ("max(-1, -2)", "-1"),
        ("min(-1, -2)", "-2"),
        ("max(1.5, 1.25)", "1.5"),
        ("max(1, 2, 3, 4, 5, 6, 7, 8, 9, 10)", "10"),
    ]);
}

#[test]
fn min_and_max_with_compatible_units() {
    check_out(&[
        ("max(1 km, 500 m)", "1 Kilometer"),
        ("min(1 km, 500 m)", "500 Meters"),
        ("max(500 m, 1 km)", "1 Kilometer"),
        ("min(500 m, 1 km)", "500 Meters"),
        ("max(1 hr, 90 min)", "1.5 Hours"),
        ("min(1 gb, 1 mb)", "1 Megabyte"),
        ("min(5 min, 2 hr)", "5 Minutes"),
        ("max(1 km, 500 m) to m", "1000 Meters"),
        ("min(1 km, 500 m) to km", "0.5 Kilometers"),
        ("max(3 km/hr, 1 m/s)", "3.6 km/hr"),
    ]);
    check_all_err(
        UnitMismatch,
        &["min(1 km, 1 hr)", "max(1 km, 5)", "max(5, 1 km)", "min(1 kg, 1 m, 1 s)", "max(1 gb, 1 hr)"],
    );
}

#[test]
fn sum_avg_mean() {
    check_out(&[
        ("sum(1, 2, 3)", "6"),
        ("sum(5)", "5"),
        ("sum(0.1, 0.2)", "0.3"),
        ("avg(1, 2, 3)", "2"),
        ("avg(4)", "4"),
        ("avg(1, 2)", "1.5"),
        ("mean(2, 4)", "3"),
        ("mean(1, 2, 3, 4)", "2.5"),
        ("sum(1 km, 500 m)", "1.5 Kilometers"),
        ("avg(1 km, 500 m)", "750 Meters"),
        ("sum(1 hr, 30 min, 30 min)", "2 Hours"),
        ("mean(1 hr, 2 hr)", "1.5 Hours"),
    ]);
    check_all_err(UnitMismatch, &["sum(1 km, 1)", "sum(1, 1 km)", "avg(1 km, 1 s)", "mean(1 kg, 1 m)"]);
}

#[test]
fn logarithms() {
    check_out(&[
        ("ln(e)", "1"),
        ("ln(1)", "0"),
        ("ln(e^2)", "2"),
        ("ln(10)", "2.30258509299"),
        ("ln(2)", "0.69314718056"),
        ("log(100)", "2"),
        ("log(1000)", "3"),
        ("log(1)", "0"),
        ("log(2)", "0.301029995664"),
        ("log10(1000)", "3"),
        ("log10(0.001)", "-3"),
        ("log2(8)", "3"),
        ("log2(1024)", "10"),
        ("log2(0.5)", "-1"),
        ("log2(10)", "3.32192809489"),
        ("log(8, 2)", "3"),
        ("log(81, 3)", "4"),
        ("log(100, 10)", "2"),
    ]);
}

#[test]
fn logarithm_errors() {
    check_all_err(
        Math,
        &["ln(0)", "ln(-1)", "log(0)", "log(-5)", "log2(0)", "log2(-2)", "log10(0)", "log10(-1)", "log(-8, 2)", "log(0, 2)"],
    );
    check_all_err(UnitMismatch, &["ln(5 m)", "log(5 km)", "log2(1 hr)", "log10(2 kg)"]);
    check_all_err(InvalidArguments, &["ln(1, 2)", "log(1, 2, 3)", "log2(1, 2)", "log10(1, 2)"]);
}

#[test]
fn exp_and_pow() {
    check_out(&[
        ("exp(0)", "1"),
        ("exp(1)", "2.71828182846"),
        ("exp(-1)", "0.367879441171"),
        ("exp(ln(5))", "5"),
        ("ln(exp(3))", "3"),
        ("pow(2, 10)", "1024"),
        ("pow(2, -1)", "0.5"),
        ("pow(2, 0.5)", "1.41421356237"),
        ("pow(0, 0)", "1"),
        ("pow(-2, 3)", "-8"),
        ("pow(2 m, 2)", "4 m^2"),
        ("pow(2 m, 3)", "8 m^3"),
    ]);
    check_err(&[
        ("exp(1 m)", UnitMismatch),
        ("exp(1000)", Math),
        ("pow(2)", InvalidArguments),
        ("pow(1, 2, 3)", InvalidArguments),
        ("exp(1, 2)", InvalidArguments),
        ("pow(2, 1 m)", UnitMismatch),
        ("pow(-8, 0.5)", Math),
        ("pow(0, -1)", Math),
        ("pow(10, 400)", Math),
    ]);
}

#[test]
fn trig_in_radians() {
    check_out(&[
        ("sin(0)", "0"),
        ("cos(0)", "1"),
        ("tan(0)", "0"),
        ("cos(pi)", "-1"),
        ("sin(pi/2)", "1"),
        ("sin(1)", "0.841470984808"),
        ("cos(1)", "0.540302305868"),
        ("tan(1)", "1.55740772465"),
        ("sin(1 rad)", "0.841470984808"),
        ("sinh(0)", "0"),
        ("cosh(0)", "1"),
        ("tanh(0)", "0"),
        ("sinh(1)", "1.17520119364"),
        ("cosh(1)", "1.54308063482"),
        ("tanh(1)", "0.761594155956"),
    ]);
}

#[test]
fn trig_with_angle_units() {
    check_out(&[
        ("sin(90 deg)", "1"),
        ("sin(-90 deg)", "-1"),
        ("sin(30 deg)", "0.5"),
        ("cos(180 deg)", "-1"),
        ("cos(60 deg)", "0.5"),
        ("cos(0 deg)", "1"),
        ("tan(45 deg)", "1"),
        ("sin(90 degrees)", "1"),
        ("sin(90°)", "1"),
        ("cos(pi rad)", "-1"),
    ]);
    check_value(&[("sin(90 deg)", 1.0, None), ("cos(180 deg)", -1.0, None)]);
    check_err(&[
        ("sin(5 m)", UnitMismatch),
        ("cos(1 hr)", UnitMismatch),
        ("tan(1 kg)", UnitMismatch),
        ("sinh(1 kg)", UnitMismatch),
        ("sin(1, 2)", InvalidArguments),
        ("cos(1, 2)", InvalidArguments),
        ("tanh(1, 2, 3)", InvalidArguments),
    ]);
}

#[test]
fn inverse_trig_returns_radians() {
    check_out(&[
        ("asin(1)", "1.57079632679 Radians"),
        ("asin(0)", "0 Radians"),
        ("acos(1)", "0 Radians"),
        ("acos(0)", "1.57079632679 Radians"),
        ("acos(-1)", "3.14159265359 Radians"),
        ("atan(0)", "0 Radians"),
        ("atan(1)", "0.785398163397 Radians"),
        ("atan2(0, 1)", "0 Radians"),
        ("atan2(1, 1)", "0.785398163397 Radians"),
        ("asin(1) to deg", "90 Degrees"),
        ("asin(-1) to deg", "-90 Degrees"),
        ("asin(0.5) to deg", "30 Degrees"),
        ("acos(0) to deg", "90 Degrees"),
        ("acos(-1) to deg", "180 Degrees"),
        ("atan(1) to deg", "45 Degrees"),
        ("atan2(1, 1) to deg", "45 Degrees"),
        ("atan2(1, -1) to deg", "135 Degrees"),
        ("atan2(-1, -1) to deg", "-135 Degrees"),
        ("atan2(1, 0) to deg", "90 Degrees"),
        ("sin(asin(0.5))", "0.5"),
        ("cos(acos(0.5))", "0.5"),
    ]);
    check_value(&[
        ("asin(1)", std::f64::consts::FRAC_PI_2, Some("rad")),
        ("atan(1)", std::f64::consts::FRAC_PI_4, Some("rad")),
        ("asin(1) to deg", 90.0, Some("deg")),
    ]);
    check_err(&[
        ("asin(2)", Math),
        ("asin(-1.5)", Math),
        ("acos(2)", Math),
        ("acos(-2)", Math),
        ("asin(1 m)", UnitMismatch),
        ("acos(1 hr)", UnitMismatch),
        ("atan(1 kg)", UnitMismatch),
        ("atan2(1 m, 1)", UnitMismatch),
        ("atan2(1)", InvalidArguments),
        ("atan2(1, 2, 3)", InvalidArguments),
        ("atan(1, 2)", InvalidArguments),
        ("asin(1, 2)", InvalidArguments),
    ]);
}

#[test]
fn gcd_and_lcm() {
    check_out(&[
        ("gcd(12, 18)", "6"),
        ("gcd(18, 12)", "6"),
        ("gcd(17, 5)", "1"),
        ("gcd(0, 5)", "5"),
        ("gcd(100, 75)", "25"),
        ("lcm(4, 6)", "12"),
        ("lcm(3, 5)", "15"),
        ("lcm(6, 6)", "6"),
        ("lcm(1, 7)", "7"),
    ]);
    check_err(&[
        ("gcd(1.5, 3)", Math),
        ("lcm(2, 2.5)", Math),
        ("gcd(4 m, 2)", UnitMismatch),
        ("lcm(4, 2 s)", UnitMismatch),
        ("gcd(12)", InvalidArguments),
        ("gcd(1, 2, 3)", InvalidArguments),
        ("lcm(4)", InvalidArguments),
    ]);
}

#[test]
fn frombase() {
    check_out(&[
        (r#"frombase("193", 12)"#, "255"),
        (r#"frombase("ff", 16)"#, "255"),
        (r#"frombase("FF", 16)"#, "255"),
        (r#"frombase("fF", 16)"#, "255"),
        (r#"frombase("101", 2)"#, "5"),
        (r#"frombase("777", 8)"#, "511"),
        (r#"frombase("10", 10)"#, "10"),
        (r#"frombase("z", 36)"#, "35"),
        (r#"frombase("zz", 36)"#, "1295"),
        (r#"frombase("ZZ", 36)"#, "1295"),
        (r#"frombase('ff', 16)"#, "255"),
        (r#"frombase("ff", 16) + 1"#, "256"),
        (r#"frombase("ff", 16) to binary"#, "0b11111111"),
        (r#"frombase("0", 2)"#, "0"),
    ]);
    check_err(&[
        (r#"frombase("12", 2)"#, Math),
        (r#"frombase("xyz", 10)"#, Math),
        (r#"frombase("g", 16)"#, Math),
        (r#"frombase("ff", 37)"#, Math),
        (r#"frombase("ff", 1)"#, Math),
        (r#"frombase("ff", 0)"#, Math),
        (r#"frombase("ff")"#, InvalidArguments),
        (r#"frombase("ff", 16, 2)"#, InvalidArguments),
    ]);
}

#[test]
fn wrong_argument_counts() {
    check_all_err(
        InvalidArguments,
        &[
            "sqrt(1, 2)",
            "cbrt(1, 2)",
            "abs(1, 2)",
            "floor(1, 2)",
            "ceil(1, 2)",
            "trunc(1, 2)",
            "sign(1, 2)",
            "ln(1, 2)",
            "exp(1, 2)",
            "sin(1, 2)",
            "cos(1, 2)",
            "tan(1, 2)",
            "sinh(1, 2)",
            "cosh(1, 2)",
            "tanh(1, 2)",
            "asin(1, 2)",
            "acos(1, 2)",
            "atan(1, 2)",
            "atan2(1)",
            "pow(1)",
            "gcd(1)",
            "lcm(1)",
            "log(1, 2, 3)",
            "round(1, 2, 3)",
        ],
    );
}

/// "Wrong count → InvalidArguments" applied to empty argument lists.
#[test]
fn zero_argument_calls() {
    check_all_err(
        InvalidArguments,
        &["sqrt()", "abs()", "round()", "min()", "max()", "sum()", "avg()", "mean()", "ln()", "pow()", "gcd()", "atan2()", "frombase()", "sin()"],
    );
}

#[test]
fn nested_calls() {
    check_out(&[
        ("sqrt(sqrt(16))", "2"),
        ("max(min(1, 2), 3)", "3"),
        ("min(max(1, 5), max(2, 3))", "3"),
        ("sqrt(abs(-16))", "4"),
        ("round(sqrt(2), 3)", "1.414"),
        ("abs(floor(-2.5))", "3"),
        ("max(sqrt(16), cbrt(27), 2^2)", "4"),
        ("sum(max(1, 2), min(3, 4))", "5"),
        ("sqrt(3^2 + 4^2)", "5"),
        ("2 * max(3, 4) + 1", "9"),
        ("floor(log2(1000))", "9"),
        ("pow(sqrt(2), 2)", "2"),
        ("gcd(lcm(4, 6), 18)", "6"),
        ("sqrt(max(4, 9)) * min(2, 3)", "6"),
        ("abs(min(-1 km, -2000 m)) to m", "2000 Meters"),
        ("round(avg(1, 2, 2), 2)", "1.67"),
    ]);
}

#[test]
fn constants() {
    check_out(&[
        ("pi", "3.14159265359"),
        ("e", "2.71828182846"),
        ("tau", "6.28318530718"),
        ("tau / pi", "2"),
        ("pi * 2 - tau", "0"),
        ("pi^2", "9.86960440109"),
        ("e^pi", "23.1406926328"),
        ("pi + e", "5.85987448205"),
        ("e^2", "7.38905609893"),
        ("ln(e)", "1"),
    ]);
    check_num(&[
        ("pi", std::f64::consts::PI),
        ("e", std::f64::consts::E),
        ("tau", std::f64::consts::TAU),
    ]);
}

#[test]
fn unknown_functions_and_bare_function_names() {
    check_all_err(
        UnknownIdentifier,
        &["foo(2)", "foo(1, 2)", "sine(1)", "sqr(4)", "sqrt", "sqrt + 1", "1 + nosuch(2)", "sqrt(nosuch(2))"],
    );
}
