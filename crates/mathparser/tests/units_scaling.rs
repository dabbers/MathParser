//! Automatic unit scaling (§7.2).

mod common;
use common::*;

#[test]
fn bytes_ladder() {
    check_out(&[
        ("1024 gb", "1 Terabyte"),
        ("1024 b to B", "128 Bytes"),
        ("1024 B", "1 Kilobyte"),
        ("1536 B", "1.5 Kilobytes"),
        ("2048 kb", "2 Megabytes"),
        ("1048576 kb", "1 Gigabyte"),
        ("1048576 B", "1 Megabyte"),
        ("1500 mb", "1.46484375 Gigabytes"),
        ("0.5 gb", "512 Megabytes"),
        ("0.5 kb", "512 Bytes"),
        ("0.25 mb", "256 Kilobytes"),
        ("2048 tb", "2 Petabytes"),
        ("2048 pb", "2 Exabytes"),
        ("2048 eb", "2 Zettabytes"),
        ("2048 zb", "2 Yottabytes"),
        ("2048 yb", "2048 Yottabytes"),
        // B is the smallest unit of the bytes ladder; bits are a separate ladder
        ("0.5 B", "0.5 Bytes"),
        ("500 mb * 4", "1.953125 Gigabytes"),
        ("1 gb + 1 mb", "1.0009765625 Gigabytes"),
    ]);
}

#[test]
fn bits_ladder() {
    check_out(&[
        ("8 bits", "8 Bits"),
        ("2000 bits", "2 Kilobits"),
        ("5000000 bits", "5 Megabits"),
        ("1500 kbit", "1.5 Megabits"),
        ("2000 Mb", "2 Gigabits"),
        ("2000 Gb", "2 Terabits"),
        ("0.5 Kb", "500 Bits"),
        ("0.5 Mb", "500 Kilobits"),
        ("0.5 bit", "0.5 Bits"),
        ("2000 Yb", "2000 Yottabits"),
        // bits never auto-scale into bytes
        ("16 bits", "16 Bits"),
    ]);
}

#[test]
fn time_ladder() {
    check_out(&[
        ("90 minutes", "1.5 Hours"),
        ("0.5 hours", "30 Minutes"),
        ("45 hours", "1.875 Days"),
        ("120 s", "2 Minutes"),
        ("3600 s", "1 Hour"),
        ("7200 s", "2 Hours"),
        ("86400 s", "1 Day"),
        ("48 hr", "2 Days"),
        ("7 days", "7 Days"),
        ("400 days", "1.0951628028 Years"),
        ("730 days", "1.9986721151 Years"),
        ("0.5 yr", "182.62125 Days"),
        ("0.5 day", "12 Hours"),
        ("0.5 min", "30 Seconds"),
        ("0.5 s", "500 Milliseconds"),
        ("0.5 ms", "500 Microseconds"),
        ("0.5 us", "500 Nanoseconds"),
        ("0.5 ns", "0.5 Nanoseconds"),
        ("1500 ns", "1.5 Microseconds"),
        ("1500 ms", "1.5 Seconds"),
        ("2000 years", "2000 Years"),
    ]);
}

#[test]
fn metric_length_ladder() {
    check_out(&[
        ("5000 m", "5 Kilometers"),
        ("1500 m", "1.5 Kilometers"),
        ("500 m", "500 Meters"),
        ("0.002 km", "2 Meters"),
        ("0.5 km", "500 Meters"),
        ("0.5 m", "500 Millimeters"),
        ("0.5 mm", "500 Micrometers"),
        ("0.5 um", "500 Nanometers"),
        ("0.5 nm", "0.5 Nanometers"),
        ("1500 um", "1.5 Millimeters"),
        ("2500 mm", "2.5 Meters"),
        ("1500 nm", "1.5 Micrometers"),
        ("5000 km", "5000 Kilometers"),
    ]);
}

#[test]
fn imperial_length_ladder() {
    check_out(&[
        ("24 inches", "2 Feet"),
        ("36 inches", "3 Feet"),
        ("18 in", "1.5 Feet"),
        ("6 inches", "6 Inches"),
        ("0.5 ft", "6 Inches"),
        ("10560 ft", "2 Miles"),
        ("100 ft", "100 Feet"),
        ("0.5 mi", "2640 Feet"),
        ("0.5 in", "0.5 Inches"),
        ("3 mi", "3 Miles"),
    ]);
}

#[test]
fn mass_ladders() {
    check_out(&[
        ("1500 g", "1.5 Kilograms"),
        ("0.5 kg", "500 Grams"),
        ("2000 kg", "2 Tonnes"),
        ("0.5 g", "500 Milligrams"),
        ("0.5 t", "500 Kilograms"),
        ("1500 mg", "1.5 Grams"),
        ("0.0005 mg", "0.0005 Milligrams"),
        ("5000 t", "5000 Tonnes"),
        ("32 oz", "2 Pounds"),
        ("24 oz", "1.5 Pounds"),
        ("0.5 lb", "8 Ounces"),
        ("8 oz", "8 Ounces"),
        ("0.5 oz", "0.5 Ounces"),
        ("5000 lb", "5000 Pounds"),
    ]);
}

#[test]
fn volume_ladder() {
    check_out(&[
        ("1500 ml", "1.5 Liters"),
        ("0.25 l", "250 Milliliters"),
        ("500 ml", "500 Milliliters"),
        ("0.5 ml", "0.5 Milliliters"),
        ("5000 l", "5000 Liters"),
    ]);
}

#[test]
fn units_outside_ladders_are_never_rescaled() {
    check_out(&[
        ("150 cm", "150 Centimeters"),
        ("0.5 cm", "0.5 Centimeters"),
        ("100000 cm", "100000 Centimeters"),
        ("5000 yd", "5000 Yards"),
        ("0.01 yd", "0.01 Yards"),
        ("2 weeks", "2 Weeks"),
        ("100 weeks", "100 Weeks"),
        ("0.5 week", "0.5 Weeks"),
        ("18 months", "18 Months"),
        ("1 month", "1 Month"),
        ("0.5 decade", "0.5 Decades"),
        ("20 decades", "20 Decades"),
        ("2 centuries", "2 Centuries"),
        ("100 cups", "100 Cups"),
        ("0.5 cup", "0.5 Cups"),
        ("1000 tsp", "1000 Teaspoons"),
        ("100 gal", "100 Gallons"),
        ("100 st", "100 Stone"),
        ("5000 nmi", "5000 Nautical Miles"),
        ("0.5 ly", "0.5 Light Years"),
        ("5000 k", "5000 Kelvin"),
        ("0.5 c", "0.5 Degrees Celsius"),
        ("720 deg", "720 Degrees"),
        ("0.001 rad", "0.001 Radians"),
        ("5000 usd", "5000 United States Dollars"),
        ("0.5 usd", "0.5 United States Dollars"),
    ]);
}

#[test]
fn explicit_conversion_suppresses_scaling() {
    check_out(&[
        ("45 hours to minutes", "2700 Minutes"),
        ("1024 gb to gb", "1024 Gigabytes"),
        ("90 minutes to minutes", "90 Minutes"),
        ("0.5 m to m", "0.5 Meters"),
        ("1 km to mm", "1000000 Millimeters"),
        ("1 tb to kb", "1073741824 Kilobytes"),
        ("(45 hours to minutes)", "2700 Minutes"),
        ("((1024 gb to gb))", "1024 Gigabytes"),
        ("100000 s as s", "100000 Seconds"),
        ("5000 m in m", "5000 Meters"),
        ("5000 m -> m", "5000 Meters"),
        ("0.001 km to km", "0.001 Kilometers"),
    ]);
}

/// Scaling looks at the top-level expression only: a conversion nested inside
/// arithmetic does not suppress it.
#[test]
fn nested_conversion_does_not_suppress_scaling() {
    check_out(&[
        ("(45 hours to minutes) * 1", "1.875 Days"),
        ("(90 minutes to seconds) + 0 s", "1.5 Hours"),
        ("(1 gb to kb) * 1024", "1 Terabyte"),
        ("2 * (1 km to m)", "2 Kilometers"),
        ("max(1 km to m, 1 m)", "1 Kilometer"),
        ("-(5000 m to m)", "-5 Kilometers"),
    ]);
}

#[test]
fn parentheses_around_the_result_still_scale() {
    check_out(&[("(1024 gb)", "1 Terabyte"), ("((90 minutes))", "1.5 Hours"), ("(500 mb * 4)", "1.953125 Gigabytes")]);
}

#[test]
fn zero_stays_in_its_unit() {
    check_out(&[
        ("0 gb", "0 Gigabytes"),
        ("0 m", "0 Meters"),
        ("0 km", "0 Kilometers"),
        ("0 hours", "0 Hours"),
        ("0 yb", "0 Yottabytes"),
        ("1 km - 1000 m", "0 Kilometers"),
        ("5 gb * 0", "0 Gigabytes"),
        ("0 oz", "0 Ounces"),
    ]);
    check_value(&[("0 gb", 0.0, Some("GB")), ("1 km - 1000 m", 0.0, Some("km"))]);
}

#[test]
fn negative_magnitudes_scale_by_absolute_value() {
    check_out(&[
        ("-90 minutes", "-1.5 Hours"),
        ("-500 m", "-500 Meters"),
        ("-0.5 km", "-500 Meters"),
        ("-5000 m", "-5 Kilometers"),
        ("-2048 mb", "-2 Gigabytes"),
        ("1 hr - 150 min", "-1.5 Hours"),
        ("-24 inches", "-2 Feet"),
    ]);
}

#[test]
fn value_follows_the_displayed_unit() {
    check_value(&[
        ("1024 gb", 1.0, Some("TB")),
        ("90 minutes", 1.5, Some("hr")),
        ("0.5 hours", 30.0, Some("min")),
        ("45 hours", 1.875, Some("day")),
        ("5000 m", 5.0, Some("km")),
        ("0.5 m", 500.0, Some("mm")),
        ("24 inches", 2.0, Some("ft")),
        ("1500 g", 1.5, Some("kg")),
        ("32 oz", 2.0, Some("lb")),
        ("1500 ml", 1.5, Some("L")),
        ("2000 bits", 2.0, Some("Kbit")),
        ("0.5 s", 500.0, Some("ms")),
        ("0.5 ms", 500.0, Some("µs")),
        ("0.5 mm", 500.0, Some("µm")),
        ("150 cm", 150.0, Some("cm")),
        ("45 hours to minutes", 2700.0, Some("min")),
        ("1024 gb to gb", 1024.0, Some("GB")),
        ("-0.5 km", -500.0, Some("m")),
    ]);
}
