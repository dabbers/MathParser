//! Arithmetic on quantities (§4): mixed units, the combination rule, compound
//! units, symbol-form unit strings (§7.3) and conversions of compound units.

mod common;
use common::*;
use mathparser::ErrorKind::{Syntax, UnitMismatch};

#[test]
fn addition_and_subtraction_use_the_left_unit() {
    check_out(&[
        ("1 km + 500 m", "1.5 Kilometers"),
        ("500 m + 1 km", "1.5 Kilometers"),
        ("1 hr + 30 min", "1.5 Hours"),
        ("30 min + 1 hr", "1.5 Hours"),
        ("1 ft + 6 in", "1.5 Feet"),
        ("6 in + 1 ft", "1.5 Feet"),
        ("1 kg - 500 g", "500 Grams"),
        ("2 hr - 30 min", "1.5 Hours"),
        ("1 mi + 1 km", "1.62137119224 Miles"),
        ("1 km + 1 mi", "2.609344 Kilometers"),
        ("1 gb - 512 mb", "512 Megabytes"),
        ("1 gb + 1 mb", "1.0009765625 Gigabytes"),
        ("1 lb + 8 oz", "1.5 Pounds"),
        ("1 l + 500 ml", "1.5 Liters"),
        ("1 gal + 1 qt", "1.25 Gallons"),
        ("1 week + 1 day", "1.14285714286 Weeks"),
        ("1 byte + 1 bit", "1.125 Bytes"),
        ("1 bit + 1 byte", "9 Bits"),
        ("5 km - 2 km", "3 Kilometers"),
        ("1 km - 1 km", "0 Kilometers"),
        ("1 m - 2 m", "-1 Meters"),
        ("1 km + 1 km + 1 km", "3 Kilometers"),
        ("180 deg + 3.14159265358979 rad", "360 Degrees"),
    ]);
    // Before auto-scaling / with an explicit conversion the left unit is visible.
    check_value(&[
        ("(500 m + 1 km) to m", 1500.0, Some("m")),
        ("1 cm + 1 m", 101.0, Some("cm")),
        ("1 m + 1 cm", 1.01, Some("m")),
        ("1 week + 1 day", 8.0 / 7.0, Some("wk")),
        ("1 cup + 1 pt", 3.0, Some("cup")),
        ("1 yd + 1 ft", 4.0 / 3.0, Some("yd")),
    ]);
}

#[test]
fn scalar_multiplication_and_division() {
    check_out(&[
        ("5 km * 2", "10 Kilometers"),
        ("2 * 5 km", "10 Kilometers"),
        ("10 km / 4", "2.5 Kilometers"),
        ("3 * 20 min", "1 Hour"),
        ("1 gb * 1024", "1 Terabyte"),
        ("500 mb * 4", "1.953125 Gigabytes"),
        ("100 / 4 km", "25 1/km"),
        ("km", "1 Kilometer"),
        ("km * 5", "5 Kilometers"),
        ("5 * km", "5 Kilometers"),
        ("gb / hr", "1 GB/hr"),
        ("-(5 km)", "-5 Kilometers"),
        ("+(5 km)", "5 Kilometers"),
    ]);
}

#[test]
fn incompatible_addition_and_subtraction() {
    check_all_err(
        UnitMismatch,
        &[
            "1 km + 1 hr",
            "1 km + 1 hour",
            "1 km - 1 kg",
            "1 km + 1",
            "1 + 1 km",
            "5 - 2 gb",
            "1 gb + 1 s",
            "1 l + 1 m",
            "1 deg + 1 c",
            "1 km/hr + 1 m",
            "1 m^2 + 1 m",
            "1 m + 1 m^2",
            "1 usd + 1 km",
            "1 usd + 1",
            "1 m^3 + 1 l",
            "5 km % 2 hr",
            "5 km % 2",
            "5 km mod 2 kg",
            "5 mod 2 km",
        ],
    );
}

#[test]
fn modulo_with_units() {
    check_out(&[
        ("7 m % 2 m", "1 Meter"),
        ("7 m mod 2 m", "1 Meter"),
        ("1 km % 300 m", "100 Meters"),
        ("90 min mod 1 hr", "30 Minutes"),
        ("-7 m % 2 m", "-1 Meters"),
    ]);
}

#[test]
fn same_dimension_division_cancels() {
    check_value(&[
        ("10 km / 2 m", 5000.0, None),
        ("10 km / 2 km", 5.0, None),
        ("1 hr / 30 min", 2.0, None),
        ("1 gb / 1 mb", 1024.0, None),
        ("1 mi / 1 km", 1.609344, None),
        ("1 day / 1 s", 86400.0, None),
        ("10 usd / 4 usd", 2.5, None),
        ("1 gal / 1 cup", 16.0, None),
        ("1 kg / 1 lb", 1000.0 / 453.59237, None),
    ]);
    check_out(&[
        ("10 km / 2 m", "5000"),
        ("1 hr / 30 min", "2"),
        ("1 gb / 1 mb", "1024"),
        ("1 mi / 1 km", "1.609344"),
    ]);
}

#[test]
fn same_dimension_multiplication_adds_powers_in_left_unit() {
    check_out(&[
        ("2 hours * 30 minutes", "1 hr^2"),
        ("3 m * 2 m", "6 m^2"),
        ("1 km * 1 m", "0.001 km^2"),
        ("1 m * 1 km", "1000 m^2"),
        ("1 kb * 1 mb", "1024 KB^2"),
        ("2 m * 3 m * 4 m", "24 m^3"),
        ("2 ft * 6 in", "1 ft^2"),
        ("2 usd * 3 usd", "6 USD^2"),
    ]);
}

#[test]
fn powers_of_quantities() {
    check_out(&[
        ("(2 m)^2", "4 m^2"),
        ("(2 m)^3", "8 m^3"),
        ("(2 m)^-1", "0.5 1/m"),
        ("(3 m/s)^2", "9 m^2/s^2"),
        ("2 km^2", "2 km^2"),
        ("(2 km)^2", "4 km^2"),
        ("2 m^2 * 3", "6 m^2"),
        ("(2 m)**2", "4 m^2"),
        ("(2 m)^1", "2 Meters"),
        ("(10 m/s)^-1", "0.1 s/m"),
    ]);
    check_all_err(UnitMismatch, &["2^(3 km)", "2^(1 hr)", "(2 m)^(1 s)", "pow(2, 3 km)", "10^(1 usd)"]);
}

#[test]
fn compound_unit_creation() {
    check_out(&[
        ("45 gigabytes / 4 hours", "11.25 GB/hr"),
        ("100 km / 2 hr", "50 km/hr"),
        ("5 km/h", "5 km/hr"),
        ("10 gb per hour", "10 GB/hr"),
        ("60 miles per hour", "60 mi/hr"),
        ("10 m/s^2", "10 m/s^2"),
        ("9.8 m/s^2", "9.8 m/s^2"),
        ("2 m * 3 s", "6 m*s"),
        ("2 s * 3 m", "6 s*m"),
        ("6 kg * m / s^2", "6 kg*m/s^2"),
        ("1 kg * 1 m / 1 s^2", "1 kg*m/s^2"),
        ("2 m/(s*kg)", "2 m/(s*kg)"),
        ("10 km / 2 hr / 5 kg", "1 km/(hr*kg)"),
        ("2 m * 3 s / 4 kg", "1.5 m*s/kg"),
        ("1 / 2 hr", "0.5 1/hr"),
        ("1 / 1 s", "1 1/s"),
        ("3 / s^2", "3 1/s^2"),
        ("5 / 2 m^2", "2.5 1/m^2"),
        ("1 / (1 m * 1 s)", "1 1/(m*s)"),
        ("1 / (2 s * 3 kg)", "0.166666666667 1/(s*kg)"),
        ("1 / 2 s * 3 m", "1.5 m/s"),
        ("10 m / 5 s / 2 s", "1 m/s^2"),
        ("2 kg * 3 m / (1 s * 2 s)", "3 kg*m/s^2"),
        ("1 gb / 1 day", "1 GB/day"),
        ("3 cups / 2 days", "1.5 cup/day"),
        // compound units are never auto-scaled
        ("2000 m/s", "2000 m/s"),
        ("5000 m^2", "5000 m^2"),
        ("0.001 km/hr", "0.001 km/hr"),
        ("2048 mb/s", "2048 MB/s"),
    ]);
}

#[test]
fn compound_unit_cancellation() {
    check_out(&[
        ("45 gb / 4 hours * 2 hours", "22.5 Gigabytes"),
        ("50 km/hr * 2 hr", "100 Kilometers"),
        ("50 km/hr * 30 min", "25 Kilometers"),
        ("60 km/hr * 30 min", "30 Kilometers"),
        ("10 m/s * 5 s", "50 Meters"),
        ("10 m/s * 1 min", "600 Meters"),
        ("6 m^2 / 2 m", "3 Meters"),
        ("1 hr * 1 km / 1 hr", "1 Kilometer"),
        ("100 km / 10 km * 1 hr", "10 Hours"),
        ("100 mb / (10 mb/s)", "10 Seconds"),
        ("1 gb / (100 mb/s)", "10.24 Seconds"),
        ("500 km / (100 km/hr)", "5 Hours"),
        ("2 m/s * 3 s/m", "6"),
        ("(4 m^2) / (2 m) / (2 m)", "1"),
    ]);
    check_value(&[
        ("45 gb / 4 hours * 2 hours", 22.5, Some("GB")),
        ("2 m/s * 3 s/m", 6.0, None),
        ("500 km / (100 km/hr)", 5.0, Some("hr")),
    ]);
}

#[test]
fn compound_unit_conversion() {
    check_out(&[
        ("60 mi/hr to km/hr", "96.56064 km/hr"),
        ("10 m/s to km/hr", "36 km/hr"),
        ("100 km/hr to m/s", "27.7777777778 m/s"),
        ("60 mi/hr to m/s", "26.8224 m/s"),
        ("1 km/s to mi/hr", "2236.93629205 mi/hr"),
        ("60 mi/hr to mi/min", "1 mi/min"),
        ("1 m/s to m/s", "1 m/s"),
        ("1 gb/s to mb/min", "61440 MB/min"),
        ("1 mb/s to gb/hr", "3.515625 GB/hr"),
        ("8 Mb/s to MB/s", "0.953674316406 MB/s"),
        ("1 gb/hr to gb per day", "24 GB/day"),
        ("60 miles per hour to km per hour", "96.56064 km/hr"),
        ("2 km^2 to m^2", "2000000 m^2"),
        ("1 km^2 to m^2", "1000000 m^2"),
        ("1 hr^2 to min^2", "3600 min^2"),
        ("1 m^2 to ft^2", "10.7639104167 ft^2"),
        ("1 ft^2 to in^2", "144 in^2"),
        ("1 m^3 to cm^3", "1000000 cm^3"),
        ("9.8 m/s^2 to ft/s^2", "32.1522309711 ft/s^2"),
        ("1 kg/m to g/cm", "10 g/cm"),
        ("10 m/s to (km/hr)", "36 km/hr"),
        ("1 km/hr + 1 m/s", "4.6 km/hr"),
        ("(1 km/hr + 1 m/s) to m/s", "1.27777777778 m/s"),
    ]);
    check_value(&[
        ("60 mi/hr to km/hr", 96.56064, Some("km/hr")),
        ("10 m/s to km/hr", 36.0, Some("km/hr")),
        ("2 km^2 to m^2", 2000000.0, Some("m^2")),
        ("1 gb/s to mb/min", 61440.0, Some("MB/min")),
    ]);
}

#[test]
fn symbol_form_unit_strings_in_value() {
    check_value(&[
        ("45 gb / 4 hr", 11.25, Some("GB/hr")),
        ("(2 m)^2", 4.0, Some("m^2")),
        ("9.8 m/s^2", 9.8, Some("m/s^2")),
        ("6 kg * m / s^2", 6.0, Some("kg*m/s^2")),
        ("2 m/(s*kg)", 2.0, Some("m/(s*kg)")),
        ("1 / 2 hr", 0.5, Some("1/hr")),
        ("3 / s^2", 3.0, Some("1/s^2")),
        ("1 / (1 m * 1 s)", 1.0, Some("1/(m*s)")),
        ("2 s * 3 m", 6.0, Some("s*m")),
        ("45 usd / 3 hours", 15.0, Some("USD/hr")),
        ("5 km/h", 5.0, Some("km/hr")),
        ("10 km / 2 m", 5000.0, None),
    ]);
}

#[test]
fn unit_targets() {
    check_out(&[
        // dimensionless source: the unit is attached
        ("5 to km", "5 Kilometers"),
        ("5 as km", "5 Kilometers"),
        ("5 to km/hr", "5 km/hr"),
        ("1 + 1 to gb", "2 Gigabytes"),
        ("0b1001 + 45 as bytes", "54 Bytes"),
        ("1 as hour", "1 Hour"),
        (r#""a" as bytes"#, "97 Bytes"),
        // only the target's unit is used
        ("1 km to 5 m", "1000 Meters"),
        // attaching by conversion is explicit: no auto-scaling
        ("2048 as mb", "2048 Megabytes"),
        ("90 to minutes", "90 Minutes"),
    ]);
}

#[test]
fn incompatible_conversions() {
    check_all_err(
        UnitMismatch,
        &[
            "5 km to s",
            "5 km to seconds",
            "5 km to kg",
            "5 km to gb",
            "1 hr to m",
            "1 gb to hours",
            "5 km/hr to m",
            "5 km to m/s",
            "5 km/hr to m/kg",
            "5 km to mi/hr",
            "1 m^2 to m",
            "1 m to m^2",
            "1 m^3 to l",
            "1 l to m^3",
            "1 gal to kg",
            "1 deg to c",
            "5 km to usd",
            "5 usd to km",
            "5 c to m",
        ],
    );
}

#[test]
fn dimensionless_conversion_target_is_a_syntax_error() {
    check_all_err(Syntax, &["5 km to 3", "5 km to pi", "5 km to", "5 to", "to km", "5 km to to m", "5 km as", "5 km ->"]);
}
