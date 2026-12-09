//! Unit conversions per dimension (§5, §6). Explicit conversions are never
//! auto-scaled, so the output is always in the target unit.
//!
//! Expected numbers were computed from the exact factors in SPEC §5 and
//! formatted per §7.1 (12 significant digits).

mod common;
use common::*;

#[test]
fn data_conversions() {
    check_out(&[
        ("100 gb to kilobytes", "104857600 Kilobytes"),
        ("1 kb to bytes", "1024 Bytes"),
        ("1 mb to kb", "1024 Kilobytes"),
        ("1 gb to mb", "1024 Megabytes"),
        ("1 tb to gb", "1024 Gigabytes"),
        ("1 pb to tb", "1024 Terabytes"),
        ("1 eb to pb", "1024 Petabytes"),
        ("1 zb to eb", "1024 Exabytes"),
        ("1 yb to zb", "1024 Zettabytes"),
        ("1 yb to bytes", "1.20892581961e24 Bytes"),
        ("1 gb to bytes", "1073741824 Bytes"),
        ("512 mb to gb", "0.5 Gigabytes"),
        ("1536 kb to mb", "1.5 Megabytes"),
        ("1 GiB to MiB", "1024 Megabytes"),
        ("1 gibibyte to mebibytes", "1024 Megabytes"),
        ("1 kibibyte to bytes", "1024 Bytes"),
        ("1 tebibyte to gibibytes", "1024 Gigabytes"),
        ("2 KiB to B", "2048 Bytes"),
    ]);
}

#[test]
fn bit_and_byte_conversions() {
    check_out(&[
        ("1 byte to bits", "8 Bits"),
        ("8 bits to bytes", "1 Byte"),
        ("1 bit to bytes", "0.125 Bytes"),
        ("1 b to B", "0.125 Bytes"),
        ("1 B to b", "8 Bits"),
        ("1 kbit to bits", "1000 Bits"),
        ("1 mbit to kbit", "1000 Kilobits"),
        ("1 gbit to mbit", "1000 Megabits"),
        ("1 Mb to Kb", "1000 Kilobits"),
        ("1 Tb to Gb", "1000 Gigabits"),
        ("1 mb to Mb", "8.388608 Megabits"),
        ("1 Gb to MB", "119.209289551 Megabytes"),
        ("1 kilobit to bytes", "125 Bytes"),
        ("1 megabyte to megabits", "8.388608 Megabits"),
        ("100 megabits to megabytes", "11.9209289551 Megabytes"),
    ]);
}

#[test]
fn time_conversions() {
    check_out(&[
        ("45 hours to minutes", "2700 Minutes"),
        ("1 month to hours", "730.485 Hours"),
        ("1 year to days", "365.2425 Days"),
        ("1 day to hours", "24 Hours"),
        ("1 week to days", "7 Days"),
        ("1 hr to s", "3600 Seconds"),
        ("1 min to sec", "60 Seconds"),
        ("90 s to min", "1.5 Minutes"),
        ("1 s to ms", "1000 Milliseconds"),
        ("1 ms to us", "1000 Microseconds"),
        ("1 us to ns", "1000 Nanoseconds"),
        ("1 s to ns", "1000000000 Nanoseconds"),
        ("1 decade to years", "10 Years"),
        ("1 century to decades", "10 Decades"),
        ("1 century to years", "100 Years"),
        ("1 yr to mo", "12 Months"),
        ("1 y to wk", "52.1775 Weeks"),
        ("2 weeks to hours", "336 Hours"),
        ("1 d to min", "1440 Minutes"),
        ("1 year to seconds", "31556952 Seconds"),
        ("500 ms to s", "0.5 Seconds"),
        ("1 mo to days", "30.436875 Days"),
        ("1 month to weeks", "4.348125 Weeks"),
        ("30 min to hr", "0.5 Hours"),
        ("3600 secs to hrs", "1 Hour"),
        ("1 day to seconds", "86400 Seconds"),
        ("1 hour to days", "0.0416666666667 Days"),
        ("36 hours to days", "1.5 Days"),
        ("1 year to hours", "8765.82 Hours"),
        ("1 year to months", "12 Months"),
        ("1 decade to months", "120 Months"),
    ]);
}

#[test]
fn length_conversions() {
    check_out(&[
        ("1 mile to km", "1.609344 Kilometers"),
        ("1 km to miles", "0.621371192237 Miles"),
        ("1 ft to in", "12 Inches"),
        ("1 yd to ft", "3 Feet"),
        ("1 in to cm", "2.54 Centimeters"),
        ("1 m to cm", "100 Centimeters"),
        ("1 km to m", "1000 Meters"),
        ("1 cm to mm", "10 Millimeters"),
        ("1 mm to um", "1000 Micrometers"),
        ("1 um to nm", "1000 Nanometers"),
        ("1 nmi to km", "1.852 Kilometers"),
        ("1 ly to km", "9460730472580 Kilometers"),
        ("1 ly to m", "9.46073047258e15 Meters"),
        ("1 mi to ft", "5280 Feet"),
        ("1 mi to yd", "1760 Yards"),
        ("100 m to ft", "328.083989501 Feet"),
        ("6 ft to cm", "182.88 Centimeters"),
        ("1 metre to centimetres", "100 Centimeters"),
        ("1 micron to nm", "1000 Nanometers"),
        ("1 nauticalmile to m", "1852 Meters"),
        ("1 foot to meters", "0.3048 Meters"),
        ("1 inch to mm", "25.4 Millimeters"),
        ("1 yard to meters", "0.9144 Meters"),
        ("100 yards to meters", "91.44 Meters"),
        ("26.2 miles to km", "42.1648128 Kilometers"),
        ("10 km to mi", "6.21371192237 Miles"),
        ("1 m to ft", "3.28083989501 Feet"),
        ("1 m to inches", "39.3700787402 Inches"),
        ("1 kilometre to metres", "1000 Meters"),
        ("5 cm to inches", "1.96850393701 Inches"),
        ("1 mm to nanometres", "1000000 Nanometers"),
        ("2 nmi to mi", "2.30155889605 Miles"),
    ]);
}

#[test]
fn mass_conversions() {
    check_out(&[
        ("1 kg to lb", "2.20462262185 Pounds"),
        ("1 lb to oz", "16 Ounces"),
        ("1 lb to g", "453.59237 Grams"),
        ("1 oz to g", "28.349523125 Grams"),
        ("1 t to kg", "1000 Kilograms"),
        ("1 ton to lb", "2000 Pounds"),
        ("1 st to lb", "14 Pounds"),
        ("1 kg to g", "1000 Grams"),
        ("1 g to mg", "1000 Milligrams"),
        ("1 kilo to grams", "1000 Grams"),
        ("1 mt to kg", "1000 Kilograms"),
        ("1 stone to kg", "6.35029318 Kilograms"),
        ("1 ton to kg", "907.18474 Kilograms"),
        ("1 pound to kg", "0.45359237 Kilograms"),
        ("2 pounds to ounces", "32 Ounces"),
        ("100 g to oz", "3.52739619496 Ounces"),
        ("5 lbs to kilograms", "2.26796185 Kilograms"),
        ("70 kg to stone", "11.0231131092 Stone"),
        ("500 mg to g", "0.5 Grams"),
        ("2 kilos to lbs", "4.4092452437 Pounds"),
        ("1 oz to mg", "28349.523125 Milligrams"),
    ]);
}

#[test]
fn volume_conversions() {
    check_out(&[
        ("1 gal to L", "3.785411784 Liters"),
        ("1 L to mL", "1000 Milliliters"),
        ("1 cup to floz", "8 Fluid Ounces"),
        ("1 pt to cup", "2 Cups"),
        ("1 qt to pt", "2 Pints"),
        ("1 gal to qt", "4 Quarts"),
        ("1 tbsp to tsp", "3 Teaspoons"),
        ("1 floz to tbsp", "2 Tablespoons"),
        ("1 cup to ml", "236.5882365 Milliliters"),
        ("1 litre to millilitres", "1000 Milliliters"),
        ("1 gallon to liters", "3.785411784 Liters"),
        ("2 l to gal", "0.528344104716 Gallons"),
        ("1 fluidounce to ml", "29.5735295625 Milliliters"),
        ("1 gallon to cups", "16 Cups"),
        ("1 gallon to pints", "8 Pints"),
        ("500 ml to l", "0.5 Liters"),
        ("1 liter to cups", "4.22675283773 Cups"),
        ("1 quart to liters", "0.946352946 Liters"),
        ("3 teaspoons to tablespoons", "1 Tablespoon"),
        ("1 pint to ml", "473.176473 Milliliters"),
        ("1 l to floz", "33.8140227018 Fluid Ounces"),
        ("1 tsp to ml", "4.92892159375 Milliliters"),
    ]);
}

#[test]
fn angle_conversions() {
    check_out(&[
        ("180 deg to rad", "3.14159265359 Radians"),
        ("90 degrees to radians", "1.57079632679 Radians"),
        ("1 rad to deg", "57.2957795131 Degrees"),
        ("pi rad to deg", "180 Degrees"),
        ("2 pi rad to deg", "360 Degrees"),
        ("180° to rad", "3.14159265359 Radians"),
        ("360 deg to deg", "360 Degrees"),
        ("1 radian to degrees", "57.2957795131 Degrees"),
    ]);
}

#[test]
fn conversion_values_and_units() {
    check_value(&[
        ("100 gb to kilobytes", 104857600.0, Some("KB")),
        ("1 mile to km", 1.609344, Some("km")),
        ("1 km to miles", 1.0 / 1.609344, Some("mi")),
        ("1 kg to lb", 1000.0 / 453.59237, Some("lb")),
        ("1 gal to L", 3.785411784, Some("L")),
        ("1 cup to ml", 236.5882365, Some("mL")),
        ("1 month to hours", 730.485, Some("hr")),
        ("1 ms to us", 1000.0, Some("µs")),
        ("1 mm to um", 1000.0, Some("µm")),
        ("1 mb to Mb", 8.388608, Some("Mbit")),
        ("8 bits to bytes", 1.0, Some("B")),
        ("1 B to b", 8.0, Some("bit")),
        ("180 deg to rad", std::f64::consts::PI, Some("rad")),
        ("1 rad to deg", 180.0 / std::f64::consts::PI, Some("deg")),
        ("1 ly to m", 9460730472580800.0, Some("m")),
        ("1 yb to bytes", 1208925819614629174706176.0, Some("B")),
        ("1 century to years", 100.0, Some("yr")),
        ("1 day to hours", 24.0, Some("hr")),
        ("1 week to days", 7.0, Some("day")),
        ("1 y to wk", 52.1775, Some("wk")),
        ("1 yr to mo", 12.0, Some("mo")),
        ("1 st to lb", 14.0, Some("lb")),
        ("1 nmi to km", 1.852, Some("km")),
        ("1 floz to tbsp", 2.0, Some("tbsp")),
    ]);
}

#[test]
fn round_trip_conversions_are_identity() {
    check_num(&[
        ("5 km to mi to km", 5.0),
        ("72 f to c to f", 72.0),
        ("3 gal to l to gal", 3.0),
        ("150 lb to kg to lb", 150.0),
        ("1 yr to s to yr", 1.0),
        ("7 gb to bits to gb", 7.0),
        ("2 cup to tsp to cup", 2.0),
        ("9 nmi to ft to nmi", 9.0),
    ]);
}

#[test]
fn chained_conversions() {
    check_full(&[
        ("1 mile to km to m", "((1 Mile) to km) to m", "1609.344 Meters"),
        ("1 day to hr to min", "((1 Day) to hr) to min", "1440 Minutes"),
        ("1 gb to mb to kb", "((1 Gigabyte) to MB) to KB", "1048576 Kilobytes"),
        ("1 km -> m -> cm", "((1 Kilometer) to m) to cm", "100000 Centimeters"),
        ("1 mile as km in m", "((1 Mile) as km) in m", "1609.344 Meters"),
    ]);
}
