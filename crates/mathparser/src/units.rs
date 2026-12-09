//! Unit tables and lookup (SPEC §5).

use std::borrow::Cow;
use std::f64::consts::PI;

use crate::Calculator;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Dim {
    Data,
    Time,
    Length,
    Mass,
    Volume,
    Temperature,
    Angle,
    Currency,
}

/// A resolved unit. The factor to the dimension's base unit is `num / den`,
/// kept as a ratio so that conversions between "round" units stay exact.
/// (Unused for currencies, whose rates live in the `Calculator`.)
#[derive(Debug, Clone)]
pub(crate) struct Unit {
    pub sym: Cow<'static, str>,
    pub sing: Cow<'static, str>,
    pub plur: Cow<'static, str>,
    pub dim: Dim,
    pub num: f64,
    pub den: f64,
}

struct Def {
    sym: &'static str,
    sing: &'static str,
    plur: &'static str,
    dim: Dim,
    num: f64,
    den: f64,
    /// aliases matched exactly, then case-insensitively
    ci: &'static [&'static str],
    /// aliases matched only case-sensitively
    cs: &'static [&'static str],
}

impl Def {
    fn unit(&self) -> Unit {
        Unit {
            sym: Cow::Borrowed(self.sym),
            sing: Cow::Borrowed(self.sing),
            plur: Cow::Borrowed(self.plur),
            dim: self.dim,
            num: self.num,
            den: self.den,
        }
    }
}

macro_rules! u {
    ($sym:expr, $sing:expr, $plur:expr, $dim:ident, $num:expr, $den:expr, [$($ci:expr),*], [$($cs:expr),*]) => {
        Def { sym: $sym, sing: $sing, plur: $plur, dim: Dim::$dim, num: $num, den: $den, ci: &[$($ci),*], cs: &[$($cs),*] }
    };
}

const K1: f64 = 1024.0;
const K2: f64 = K1 * K1;
const K3: f64 = K2 * K1;
const K4: f64 = K3 * K1;
const K5: f64 = K4 * K1;
const K6: f64 = K5 * K1;
const K7: f64 = K6 * K1;
const K8: f64 = K7 * K1;

const YEAR: f64 = 31556952.0;

static UNITS: &[Def] = &[
    // --- data (base: byte)
    u!("bit", "Bit", "Bits", Data, 1.0, 8.0, [], ["b"]),
    u!("B", "Byte", "Bytes", Data, 1.0, 1.0, [], ["B"]),
    u!("KB", "Kilobyte", "Kilobytes", Data, K1, 1.0, ["kb", "KiB", "kibibyte", "kibibytes"], []),
    u!("MB", "Megabyte", "Megabytes", Data, K2, 1.0, ["mb", "MiB", "mebibyte", "mebibytes"], []),
    u!("GB", "Gigabyte", "Gigabytes", Data, K3, 1.0, ["gb", "GiB", "gibibyte", "gibibytes"], []),
    u!("TB", "Terabyte", "Terabytes", Data, K4, 1.0, ["tb", "TiB", "tebibyte", "tebibytes"], []),
    u!("PB", "Petabyte", "Petabytes", Data, K5, 1.0, ["pb", "PiB", "pebibyte", "pebibytes"], []),
    u!("EB", "Exabyte", "Exabytes", Data, K6, 1.0, ["eb", "EiB", "exbibyte", "exbibytes"], []),
    u!("ZB", "Zettabyte", "Zettabytes", Data, K7, 1.0, ["zb", "ZiB", "zebibyte", "zebibytes"], []),
    u!("YB", "Yottabyte", "Yottabytes", Data, K8, 1.0, ["yb", "YiB", "yobibyte", "yobibytes"], []),
    u!("Kbit", "Kilobit", "Kilobits", Data, 1e3, 8.0, ["kbit"], ["Kb"]),
    u!("Mbit", "Megabit", "Megabits", Data, 1e6, 8.0, ["mbit"], ["Mb"]),
    u!("Gbit", "Gigabit", "Gigabits", Data, 1e9, 8.0, ["gbit"], ["Gb"]),
    u!("Tbit", "Terabit", "Terabits", Data, 1e12, 8.0, ["tbit"], ["Tb"]),
    u!("Pbit", "Petabit", "Petabits", Data, 1e15, 8.0, ["pbit"], ["Pb"]),
    u!("Ebit", "Exabit", "Exabits", Data, 1e18, 8.0, ["ebit"], ["Eb"]),
    u!("Zbit", "Zettabit", "Zettabits", Data, 1e21, 8.0, ["zbit"], ["Zb"]),
    u!("Ybit", "Yottabit", "Yottabits", Data, 1e24, 8.0, ["ybit"], ["Yb"]),
    // --- time (base: second)
    u!("ns", "Nanosecond", "Nanoseconds", Time, 1.0, 1e9, [], []),
    u!("µs", "Microsecond", "Microseconds", Time, 1.0, 1e6, ["μs", "us"], []),
    u!("ms", "Millisecond", "Milliseconds", Time, 1.0, 1e3, [], []),
    u!("s", "Second", "Seconds", Time, 1.0, 1.0, ["sec", "secs"], []),
    u!("min", "Minute", "Minutes", Time, 60.0, 1.0, ["mins"], []),
    u!("hr", "Hour", "Hours", Time, 3600.0, 1.0, ["h", "hrs"], []),
    u!("day", "Day", "Days", Time, 86400.0, 1.0, ["d"], []),
    u!("wk", "Week", "Weeks", Time, 604800.0, 1.0, ["wks"], []),
    u!("mo", "Month", "Months", Time, 2629746.0, 1.0, ["mos"], []),
    u!("yr", "Year", "Years", Time, YEAR, 1.0, ["y", "yrs"], []),
    u!("decade", "Decade", "Decades", Time, YEAR * 10.0, 1.0, [], []),
    u!("century", "Century", "Centuries", Time, YEAR * 100.0, 1.0, [], []),
    // --- length (base: meter)
    u!("nm", "Nanometer", "Nanometers", Length, 1.0, 1e9, ["nanometre", "nanometres"], []),
    u!("µm", "Micrometer", "Micrometers", Length, 1.0, 1e6, ["μm", "um", "micron", "microns", "micrometre", "micrometres"], []),
    u!("mm", "Millimeter", "Millimeters", Length, 1.0, 1e3, ["millimetre", "millimetres"], []),
    u!("cm", "Centimeter", "Centimeters", Length, 1.0, 100.0, ["centimetre", "centimetres"], []),
    u!("m", "Meter", "Meters", Length, 1.0, 1.0, ["metre", "metres"], []),
    u!("km", "Kilometer", "Kilometers", Length, 1000.0, 1.0, ["kilometre", "kilometres"], []),
    u!("in", "Inch", "Inches", Length, 254.0, 10000.0, ["inch"], []),
    u!("ft", "Foot", "Feet", Length, 3048.0, 10000.0, [], []),
    u!("yd", "Yard", "Yards", Length, 9144.0, 10000.0, ["yds"], []),
    u!("mi", "Mile", "Miles", Length, 1609344.0, 1000.0, [], []),
    u!("nmi", "Nautical Mile", "Nautical Miles", Length, 1852.0, 1.0, ["nauticalmile", "nauticalmiles"], []),
    u!("ly", "Light Year", "Light Years", Length, 9460730472580800.0, 1.0, ["lightyear", "lightyears"], []),
    // --- mass (base: gram)
    u!("mg", "Milligram", "Milligrams", Mass, 1.0, 1e3, [], []),
    u!("g", "Gram", "Grams", Mass, 1.0, 1.0, [], []),
    u!("kg", "Kilogram", "Kilograms", Mass, 1000.0, 1.0, ["kilo", "kilos"], []),
    u!("t", "Tonne", "Tonnes", Mass, 1e6, 1.0, ["mt"], []),
    u!("oz", "Ounce", "Ounces", Mass, 28349523125.0, 1e9, [], []),
    u!("lb", "Pound", "Pounds", Mass, 45359237.0, 1e5, ["lbs"], []),
    u!("st", "Stone", "Stone", Mass, 635029318.0, 1e5, [], []),
    u!("ton", "Ton", "Tons", Mass, 90718474.0, 100.0, [], []),
    // --- volume (base: liter)
    u!("mL", "Milliliter", "Milliliters", Volume, 1.0, 1e3, ["ml", "millilitre", "millilitres"], []),
    u!("L", "Liter", "Liters", Volume, 1.0, 1.0, ["l", "litre", "litres"], []),
    u!("tsp", "Teaspoon", "Teaspoons", Volume, 492892159375.0, 1e14, [], []),
    u!("tbsp", "Tablespoon", "Tablespoons", Volume, 1478676478125.0, 1e14, [], []),
    u!("floz", "Fluid Ounce", "Fluid Ounces", Volume, 295735295625.0, 1e13, ["fluidounce", "fluidounces"], []),
    u!("cup", "Cup", "Cups", Volume, 2365882365.0, 1e10, [], []),
    u!("pt", "Pint", "Pints", Volume, 473176473.0, 1e9, [], []),
    u!("qt", "Quart", "Quarts", Volume, 946352946.0, 1e9, [], []),
    u!("gal", "Gallon", "Gallons", Volume, 3785411784.0, 1e9, [], []),
    // --- temperature (factor = scale only; offsets handled in eval)
    u!("°C", "Degree Celsius", "Degrees Celsius", Temperature, 1.0, 1.0, ["c", "celsius", "centigrade", "degC"], []),
    u!("°F", "Degree Fahrenheit", "Degrees Fahrenheit", Temperature, 5.0, 9.0, ["f", "fahrenheit", "farenheit", "degF"], []),
    u!("K", "Kelvin", "Kelvin", Temperature, 1.0, 1.0, ["k", "kelvin", "kelvins"], []),
    // --- angle (base: radian)
    u!("rad", "Radian", "Radians", Angle, 1.0, 1.0, [], []),
    u!("deg", "Degree", "Degrees", Angle, PI, 180.0, ["°"], []),
];

struct Cur {
    code: &'static str,
    sing: &'static str,
    plur: &'static str,
    aliases: &'static [&'static str],
}

macro_rules! c {
    ($code:expr, $sing:expr, $plur:expr) => {
        Cur { code: $code, sing: $sing, plur: $plur, aliases: &[] }
    };
    ($code:expr, $sing:expr, $plur:expr, [$($a:expr),*]) => {
        Cur { code: $code, sing: $sing, plur: $plur, aliases: &[$($a),*] }
    };
}

static CURRENCIES: &[Cur] = &[
    c!("USD", "United States Dollar", "United States Dollars", ["dollar", "dollars"]),
    c!("EUR", "Euro", "Euros", ["euro", "euros"]),
    c!("GBP", "British Pound", "British Pounds"),
    c!("JPY", "Japanese Yen", "Japanese Yen", ["yen"]),
    c!("CAD", "Canadian Dollar", "Canadian Dollars"),
    c!("AUD", "Australian Dollar", "Australian Dollars"),
    c!("NZD", "New Zealand Dollar", "New Zealand Dollars"),
    c!("CHF", "Swiss Franc", "Swiss Francs"),
    c!("CNY", "Chinese Yuan", "Chinese Yuan"),
    c!("INR", "Indian Rupee", "Indian Rupees"),
    c!("MXN", "Mexican Peso", "Mexican Pesos"),
    c!("BRL", "Brazilian Real", "Brazilian Reais"),
    c!("KRW", "South Korean Won", "South Korean Won"),
    c!("SEK", "Swedish Krona", "Swedish Kronor"),
    c!("NOK", "Norwegian Krone", "Norwegian Kroner"),
    c!("DKK", "Danish Krone", "Danish Kroner"),
    c!("PLN", "Polish Zloty", "Polish Zlotys"),
    c!("CZK", "Czech Koruna", "Czech Korunas"),
    c!("HUF", "Hungarian Forint", "Hungarian Forints"),
    c!("RUB", "Russian Ruble", "Russian Rubles"),
    c!("TRY", "Turkish Lira", "Turkish Liras"),
    c!("ZAR", "South African Rand", "South African Rand"),
    c!("SGD", "Singapore Dollar", "Singapore Dollars"),
    c!("HKD", "Hong Kong Dollar", "Hong Kong Dollars"),
    c!("THB", "Thai Baht", "Thai Baht"),
    c!("PHP", "Philippine Peso", "Philippine Pesos"),
    c!("IDR", "Indonesian Rupiah", "Indonesian Rupiah"),
    c!("ILS", "Israeli Shekel", "Israeli Shekels"),
    c!("AED", "UAE Dirham", "UAE Dirhams"),
    c!("SAR", "Saudi Riyal", "Saudi Riyals"),
    c!("BTC", "Bitcoin", "Bitcoins", ["bitcoin", "bitcoins"]),
    c!("ETH", "Ether", "Ether"),
];

impl Cur {
    fn unit(&self) -> Unit {
        Unit {
            sym: Cow::Borrowed(self.code),
            sing: Cow::Borrowed(self.sing),
            plur: Cow::Borrowed(self.plur),
            dim: Dim::Currency,
            num: 1.0,
            den: 1.0,
        }
    }
}

/// Resolve a unit name: exact match first, then case-insensitive, then
/// currency codes from the loaded rate table.
pub(crate) fn lookup(name: &str, calc: &Calculator) -> Option<Unit> {
    for d in UNITS {
        if d.sym == name || d.sing == name || d.plur == name || d.ci.contains(&name) || d.cs.contains(&name) {
            return Some(d.unit());
        }
    }
    let eq = |s: &str| s.eq_ignore_ascii_case(name);
    for d in UNITS {
        if eq(d.sym) || eq(d.sing) || eq(d.plur) || d.ci.iter().any(|a| eq(a)) {
            return Some(d.unit());
        }
    }
    for c in CURRENCIES {
        if eq(c.code) || eq(c.sing) || eq(c.plur) || c.aliases.iter().any(|a| eq(a)) {
            return Some(c.unit());
        }
    }
    if (3..=5).contains(&name.len()) && name.bytes().all(|b| b.is_ascii_alphabetic()) {
        let code = name.to_ascii_uppercase();
        if calc.rate(&code).is_some() {
            return Some(Unit {
                sym: Cow::Owned(code.clone()),
                sing: Cow::Owned(code.clone()),
                plur: Cow::Owned(code),
                dim: Dim::Currency,
                num: 1.0,
                den: 1.0,
            });
        }
    }
    None
}

pub(crate) fn currency_symbol(c: char) -> Option<Unit> {
    let code = match c {
        '$' => "USD",
        '€' => "EUR",
        '£' => "GBP",
        '¥' => "JPY",
        _ => return None,
    };
    CURRENCIES.iter().find(|cur| cur.code == code).map(Cur::unit)
}

fn by_symbol(sym: &str) -> Option<Unit> {
    UNITS.iter().find(|d| d.sym == sym).map(Def::unit)
}

static LADDERS: &[&[&str]] = &[
    &["B", "KB", "MB", "GB", "TB", "PB", "EB", "ZB", "YB"],
    &["bit", "Kbit", "Mbit", "Gbit", "Tbit", "Pbit", "Ebit", "Zbit", "Ybit"],
    &["ns", "µs", "ms", "s", "min", "hr", "day", "yr"],
    &["nm", "µm", "mm", "m", "km"],
    &["in", "ft", "mi"],
    &["mg", "g", "kg", "t"],
    &["oz", "lb"],
    &["mL", "L"],
];

/// The auto-scaling ladder (small → large) containing the unit, if any.
pub(crate) fn ladder(sym: &str) -> Option<Vec<Unit>> {
    let l = LADDERS.iter().find(|l| l.contains(&sym))?;
    Some(l.iter().filter_map(|s| by_symbol(s)).collect())
}
