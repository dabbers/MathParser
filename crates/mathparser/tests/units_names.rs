//! Unit lookup (§5): symbols, names, aliases, plurals, case rules; and the
//! singular/plural names used in output (§7.3).

mod common;
use common::*;
use mathparser::{Calculator, Value};

/// `(symbol, singular name, inputs)`: `1 <input>` must print `1 <singular>`
/// and expose `symbol` in `Value.unit` (a magnitude of 1 never auto-scales).
fn check_lookup(groups: &[(&str, &str, &[&str])]) {
    let calc = Calculator::new();
    let mut failures = Vec::new();
    let mut total = 0;
    for (symbol, singular, names) in groups {
        for name in *names {
            total += 1;
            let input = format!("1 {name}");
            let expected = format!("1 {singular}");
            match calc.evaluate(&input) {
                Ok(ev) => {
                    let value_ok = match &ev.value {
                        Value::Number { value, unit } => approx_eq(*value, 1.0) && unit.as_deref() == Some(*symbol),
                        Value::Text(_) => false,
                    };
                    if ev.output != expected || !value_ok {
                        failures.push(format!(
                            "{input:?}: expected output {expected:?} with unit {symbol:?}, got output {:?}, value {:?}",
                            ev.output, ev.value
                        ));
                    }
                }
                Err(e) => failures.push(format!(
                    "{input:?}: expected output {expected:?}, got Err({:?}: {})",
                    e.kind, e.message
                )),
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {} unit lookups failed:\n  {}\n",
        failures.len(),
        total,
        failures.join("\n  ")
    );
}

#[test]
fn lookup_data_bytes() {
    check_lookup(&[
        ("B", "Byte", &["B", "byte", "bytes", "Byte", "BYTES"]),
        ("KB", "Kilobyte", &["KB", "kb", "kB", "kilobyte", "kilobytes", "Kilobyte", "KILOBYTES", "KiB", "kib", "kibibyte", "kibibytes"]),
        ("MB", "Megabyte", &["MB", "mb", "mB", "megabyte", "megabytes", "MiB", "mebibyte", "mebibytes"]),
        ("GB", "Gigabyte", &["GB", "gb", "gB", "gigabyte", "gigabytes", "GiB", "gibibyte", "gibibytes"]),
        ("TB", "Terabyte", &["TB", "tb", "tB", "terabyte", "terabytes", "TiB", "tebibyte", "tebibytes"]),
        ("PB", "Petabyte", &["PB", "pb", "pB", "petabyte", "petabytes", "PiB", "pebibyte", "pebibytes"]),
        ("EB", "Exabyte", &["EB", "eb", "eB", "exabyte", "exabytes", "EiB", "exbibyte", "exbibytes"]),
        ("ZB", "Zettabyte", &["ZB", "zb", "zB", "zettabyte", "zettabytes", "ZiB", "zebibyte", "zebibytes"]),
        ("YB", "Yottabyte", &["YB", "yb", "yB", "yottabyte", "yottabytes", "YiB", "yobibyte", "yobibytes"]),
    ]);
}

#[test]
fn lookup_data_bits() {
    check_lookup(&[
        ("bit", "Bit", &["bit", "bits", "Bit", "BITS", "b"]),
        ("Kbit", "Kilobit", &["Kbit", "kbit", "KBIT", "Kb", "kilobit", "kilobits", "Kilobits"]),
        ("Mbit", "Megabit", &["Mbit", "mbit", "Mb", "megabit", "megabits"]),
        ("Gbit", "Gigabit", &["Gbit", "gbit", "Gb", "gigabit", "gigabits"]),
        ("Tbit", "Terabit", &["Tbit", "tbit", "Tb", "terabit", "terabits"]),
        ("Pbit", "Petabit", &["Pbit", "pbit", "Pb", "petabit", "petabits"]),
        ("Ebit", "Exabit", &["Ebit", "ebit", "Eb", "exabit", "exabits"]),
        ("Zbit", "Zettabit", &["Zbit", "zbit", "Zb", "zettabit", "zettabits"]),
        ("Ybit", "Yottabit", &["Ybit", "ybit", "Yb", "yottabit", "yottabits"]),
    ]);
}

/// "`b` alone (lower-case) is a bit; `B` is a byte; `mb`/`MB`/`mB` are megabytes; `Mb` is megabits."
#[test]
fn bit_byte_case_distinctions() {
    check_value(&[
        ("1 b", 1.0, Some("bit")),
        ("1 B", 1.0, Some("B")),
        ("1 mb", 1.0, Some("MB")),
        ("1 MB", 1.0, Some("MB")),
        ("1 mB", 1.0, Some("MB")),
        ("1 Mb", 1.0, Some("Mbit")),
        ("1 kb", 1.0, Some("KB")),
        ("1 KB", 1.0, Some("KB")),
        ("1 kB", 1.0, Some("KB")),
        ("1 Kb", 1.0, Some("Kbit")),
        ("1 gb", 1.0, Some("GB")),
        ("1 GB", 1.0, Some("GB")),
        ("1 Gb", 1.0, Some("Gbit")),
        ("1 tb", 1.0, Some("TB")),
        ("1 Tb", 1.0, Some("Tbit")),
    ]);
    check_out(&[
        ("8 Mb to MB", "0.953674316406 Megabytes"),
        ("8 mb to MB", "8 Megabytes"),
        ("8 b to B", "1 Byte"),
        ("8 B to b", "64 Bits"),
        ("1 MB to Mb", "8.388608 Megabits"),
    ]);
}

#[test]
fn lookup_time() {
    check_lookup(&[
        ("ns", "Nanosecond", &["ns", "NS", "nanosecond", "nanoseconds", "Nanoseconds"]),
        ("µs", "Microsecond", &["µs", "μs", "us", "microsecond", "microseconds"]),
        ("ms", "Millisecond", &["ms", "MS", "millisecond", "milliseconds"]),
        ("s", "Second", &["s", "S", "sec", "secs", "second", "seconds", "SECONDS"]),
        ("min", "Minute", &["min", "mins", "MIN", "minute", "minutes", "Minutes"]),
        ("hr", "Hour", &["hr", "h", "hrs", "H", "HR", "hour", "hours", "HOURS"]),
        ("day", "Day", &["day", "d", "D", "days", "Day", "DAYS"]),
        ("wk", "Week", &["wk", "wks", "week", "weeks", "WEEK"]),
        ("mo", "Month", &["mo", "mos", "month", "months", "Month"]),
        ("yr", "Year", &["yr", "y", "yrs", "year", "years", "YEARS"]),
        ("decade", "Decade", &["decade", "decades", "Decade"]),
        ("century", "Century", &["century", "centuries", "Century", "CENTURIES"]),
    ]);
}

#[test]
fn lookup_length() {
    check_lookup(&[
        ("nm", "Nanometer", &["nm", "nanometer", "nanometers", "nanometre", "nanometres"]),
        ("µm", "Micrometer", &["µm", "μm", "um", "micron", "microns", "micrometer", "micrometers", "micrometre", "micrometres"]),
        ("mm", "Millimeter", &["mm", "MM", "millimeter", "millimeters", "millimetre", "millimetres"]),
        ("cm", "Centimeter", &["cm", "CM", "centimeter", "centimeters", "centimetre", "centimetres"]),
        ("m", "Meter", &["m", "meter", "meters", "metre", "metres", "METERS"]),
        ("km", "Kilometer", &["km", "KM", "Km", "kM", "kilometer", "kilometers", "kilometre", "kilometres", "KILOMETRES"]),
        ("in", "Inch", &["in", "inch", "inches", "Inch", "INCHES"]),
        ("ft", "Foot", &["ft", "FT", "foot", "feet", "Feet"]),
        ("yd", "Yard", &["yd", "yds", "yard", "yards"]),
        ("mi", "Mile", &["mi", "mile", "miles", "MILES"]),
        ("nmi", "Nautical Mile", &["nmi", "nauticalmile", "nauticalmiles"]),
        ("ly", "Light Year", &["ly", "lightyear", "lightyears"]),
    ]);
}

#[test]
fn lookup_mass() {
    check_lookup(&[
        ("mg", "Milligram", &["mg", "MG", "milligram", "milligrams"]),
        ("g", "Gram", &["g", "G", "gram", "grams", "Grams"]),
        ("kg", "Kilogram", &["kg", "KG", "Kg", "kilogram", "kilograms", "kilo", "kilos"]),
        ("t", "Tonne", &["t", "T", "tonne", "tonnes", "mt"]),
        ("oz", "Ounce", &["oz", "OZ", "ounce", "ounces"]),
        ("lb", "Pound", &["lb", "lbs", "LB", "pound", "pounds", "Pounds"]),
        ("st", "Stone", &["st", "stone", "Stone"]),
    ]);
    // US short ton: only the symbol is asserted here.
    check_value(&[("1 ton", 1.0, Some("ton")), ("1 tons", 1.0, Some("ton"))]);
}

#[test]
fn lookup_volume() {
    check_lookup(&[
        ("mL", "Milliliter", &["mL", "ml", "ML", "milliliter", "milliliters", "millilitre", "millilitres"]),
        ("L", "Liter", &["L", "l", "liter", "liters", "litre", "litres", "LITERS"]),
        ("tsp", "Teaspoon", &["tsp", "TSP", "teaspoon", "teaspoons"]),
        ("tbsp", "Tablespoon", &["tbsp", "tablespoon", "tablespoons"]),
        ("floz", "Fluid Ounce", &["floz", "fluidounce", "fluidounces"]),
        ("cup", "Cup", &["cup", "cups", "Cup"]),
        ("pt", "Pint", &["pt", "PT", "pint", "pints"]),
        ("qt", "Quart", &["qt", "quart", "quarts"]),
        ("gal", "Gallon", &["gal", "gallon", "gallons", "GALLONS"]),
    ]);
}

#[test]
fn lookup_temperature_and_angle() {
    check_lookup(&[
        ("°C", "Degree Celsius", &["°C", "c", "C", "celsius", "Celsius", "centigrade", "degC", "degc"]),
        ("°F", "Degree Fahrenheit", &["°F", "f", "F", "fahrenheit", "Fahrenheit", "farenheit", "degF", "degf"]),
        ("K", "Kelvin", &["K", "k", "kelvin", "kelvins", "Kelvin"]),
        ("rad", "Radian", &["rad", "RAD", "radian", "radians"]),
        ("deg", "Degree", &["deg", "DEG", "degree", "degrees", "°"]),
    ]);
}

#[test]
fn lookup_builtin_currencies() {
    check_lookup(&[
        ("USD", "United States Dollar", &["usd", "USD", "Usd", "dollar", "dollars", "Dollars"]),
        ("EUR", "Euro", &["eur", "EUR", "euro", "euros"]),
        ("GBP", "British Pound", &["gbp", "GBP"]),
        ("JPY", "Japanese Yen", &["jpy", "JPY", "yen", "Yen"]),
        ("CAD", "Canadian Dollar", &["cad", "CAD"]),
        ("AUD", "Australian Dollar", &["aud", "AUD"]),
        ("NZD", "New Zealand Dollar", &["nzd"]),
        ("CHF", "Swiss Franc", &["chf"]),
        ("CNY", "Chinese Yuan", &["cny"]),
        ("INR", "Indian Rupee", &["inr"]),
        ("MXN", "Mexican Peso", &["mxn"]),
        ("BRL", "Brazilian Real", &["brl"]),
        ("KRW", "South Korean Won", &["krw"]),
        ("SEK", "Swedish Krona", &["sek"]),
        ("NOK", "Norwegian Krone", &["nok"]),
        ("DKK", "Danish Krone", &["dkk"]),
        ("PLN", "Polish Zloty", &["pln"]),
        ("CZK", "Czech Koruna", &["czk"]),
        ("HUF", "Hungarian Forint", &["huf"]),
        ("RUB", "Russian Ruble", &["rub"]),
        ("TRY", "Turkish Lira", &["try"]),
        ("ZAR", "South African Rand", &["zar"]),
        ("SGD", "Singapore Dollar", &["sgd"]),
        ("HKD", "Hong Kong Dollar", &["hkd"]),
        ("THB", "Thai Baht", &["thb"]),
        ("PHP", "Philippine Peso", &["php"]),
        ("IDR", "Indonesian Rupiah", &["idr"]),
        ("ILS", "Israeli Shekel", &["ils"]),
        ("AED", "UAE Dirham", &["aed"]),
        ("SAR", "Saudi Riyal", &["sar"]),
        ("BTC", "Bitcoin", &["btc", "BTC", "bitcoin", "bitcoins"]),
        ("ETH", "Ether", &["eth", "ETH"]),
    ]);
}

/// `2 <unit>` prints the plural name. 2 never crosses an auto-scaling boundary.
#[test]
fn plural_names_in_output() {
    check_out(&[
        ("2 bits", "2 Bits"),
        ("2 bytes", "2 Bytes"),
        ("2 kb", "2 Kilobytes"),
        ("2 mb", "2 Megabytes"),
        ("2 gb", "2 Gigabytes"),
        ("2 tb", "2 Terabytes"),
        ("2 pb", "2 Petabytes"),
        ("2 eb", "2 Exabytes"),
        ("2 zb", "2 Zettabytes"),
        ("2 yb", "2 Yottabytes"),
        ("2 kbit", "2 Kilobits"),
        ("2 Mb", "2 Megabits"),
        ("2 Gb", "2 Gigabits"),
        ("2 Tb", "2 Terabits"),
        ("2 Pb", "2 Petabits"),
        ("2 Eb", "2 Exabits"),
        ("2 Zb", "2 Zettabits"),
        ("2 Yb", "2 Yottabits"),
        ("2 ns", "2 Nanoseconds"),
        ("2 us", "2 Microseconds"),
        ("2 ms", "2 Milliseconds"),
        ("2 s", "2 Seconds"),
        ("2 min", "2 Minutes"),
        ("2 hr", "2 Hours"),
        ("2 days", "2 Days"),
        ("2 weeks", "2 Weeks"),
        ("2 months", "2 Months"),
        ("2 years", "2 Years"),
        ("2 decades", "2 Decades"),
        ("2 centuries", "2 Centuries"),
        ("2 nm", "2 Nanometers"),
        ("2 um", "2 Micrometers"),
        ("2 mm", "2 Millimeters"),
        ("2 cm", "2 Centimeters"),
        ("2 m", "2 Meters"),
        ("2 km", "2 Kilometers"),
        ("2 inches", "2 Inches"),
        ("2 feet", "2 Feet"),
        ("2 yards", "2 Yards"),
        ("2 miles", "2 Miles"),
        ("2 nmi", "2 Nautical Miles"),
        ("2 ly", "2 Light Years"),
        ("2 mg", "2 Milligrams"),
        ("2 g", "2 Grams"),
        ("2 kg", "2 Kilograms"),
        ("2 tonnes", "2 Tonnes"),
        ("2 oz", "2 Ounces"),
        ("2 lb", "2 Pounds"),
        ("2 stone", "2 Stone"),
        ("2 ml", "2 Milliliters"),
        ("2 l", "2 Liters"),
        ("2 tsp", "2 Teaspoons"),
        ("2 tbsp", "2 Tablespoons"),
        ("2 floz", "2 Fluid Ounces"),
        ("2 cups", "2 Cups"),
        ("2 pints", "2 Pints"),
        ("2 quarts", "2 Quarts"),
        ("2 gallons", "2 Gallons"),
        ("2 c", "2 Degrees Celsius"),
        ("2 f", "2 Degrees Fahrenheit"),
        ("2 k", "2 Kelvin"),
        ("2 rad", "2 Radians"),
        ("2 deg", "2 Degrees"),
    ]);
}

#[test]
fn plural_currency_names_in_output() {
    check_out(&[
        ("2 usd", "2 United States Dollars"),
        ("2 eur", "2 Euros"),
        ("2 gbp", "2 British Pounds"),
        ("2 jpy", "2 Japanese Yen"),
        ("2 cad", "2 Canadian Dollars"),
        ("2 aud", "2 Australian Dollars"),
        ("2 nzd", "2 New Zealand Dollars"),
        ("2 chf", "2 Swiss Francs"),
        ("2 cny", "2 Chinese Yuan"),
        ("2 inr", "2 Indian Rupees"),
        ("2 mxn", "2 Mexican Pesos"),
        ("2 brl", "2 Brazilian Reais"),
        ("2 krw", "2 South Korean Won"),
        ("2 sek", "2 Swedish Kronor"),
        ("2 nok", "2 Norwegian Kroner"),
        ("2 dkk", "2 Danish Kroner"),
        ("2 pln", "2 Polish Zlotys"),
        ("2 czk", "2 Czech Korunas"),
        ("2 huf", "2 Hungarian Forints"),
        ("2 rub", "2 Russian Rubles"),
        ("2 try", "2 Turkish Liras"),
        ("2 zar", "2 South African Rand"),
        ("2 sgd", "2 Singapore Dollars"),
        ("2 hkd", "2 Hong Kong Dollars"),
        ("2 thb", "2 Thai Baht"),
        ("2 php", "2 Philippine Pesos"),
        ("2 idr", "2 Indonesian Rupiah"),
        ("2 ils", "2 Israeli Shekels"),
        ("2 aed", "2 UAE Dirhams"),
        ("2 sar", "2 Saudi Riyals"),
        ("2 btc", "2 Bitcoins"),
        ("2 eth", "2 Ether"),
    ]);
}

/// Singular iff the formatted number text is exactly `1`.
#[test]
fn singular_only_when_number_text_is_exactly_one() {
    check_out(&[
        ("1 km", "1 Kilometer"),
        ("1.0 km", "1 Kilometer"),
        ("1.5 km", "1.5 Kilometers"),
        ("0.5 km to km", "0.5 Kilometers"),
        ("0 km", "0 Kilometers"),
        ("-1 km", "-1 Kilometers"),
        ("-1 m", "-1 Meters"),
        ("0.9999999999999 km to km", "1 Kilometer"),
        ("1.0000000000001 km to km", "1 Kilometer"),
        ("1 century", "1 Century"),
        ("1 foot", "1 Foot"),
        ("1 inch", "1 Inch"),
        ("1 stone", "1 Stone"),
        ("1 k", "1 Kelvin"),
        ("5 k", "5 Kelvin"),
        ("1 c", "1 Degree Celsius"),
        ("1 f", "1 Degree Fahrenheit"),
        ("1 hr + 0 hr", "1 Hour"),
        ("2 km / 2", "1 Kilometer"),
        ("1 km to fraction", "1 Kilometer"),
        ("0.5 km to fraction", "1/2 Kilometers"),
    ]);
}

#[test]
fn pounds_are_mass_not_currency() {
    check_value(&[("2 pounds", 2.0, Some("lb")), ("1 pound", 1.0, Some("lb"))]);
    check_out(&[("2 pounds", "2 Pounds"), ("1 pound to kg", "0.45359237 Kilograms"), ("£2", "2 British Pounds")]);
}

#[test]
fn min_is_a_unit_unless_called() {
    check_out(&[("5 min", "5 Minutes"), ("min(3, 5)", "3"), ("min(5 min, 2 hr)", "5 Minutes"), ("60 min to hr", "1 Hour")]);
}
