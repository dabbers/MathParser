//! Currency (§5.8) and currency rounding (§7.1).
//!
//! Fixture rates (base USD): EUR 0.92, GBP 0.8, JPY 150, CAD 1.36,
//! BTC 0.00002, XYZ 2.0. Conversion a → b multiplies by rate[b] / rate[a].

mod common;
use common::*;
use mathparser::Calculator;
use mathparser::ErrorKind::{MissingRate, UnitMismatch, UnknownIdentifier};

#[test]
fn same_currency_operations_need_no_rates() {
    check_out(&[
        ("45 usd", "45 United States Dollars"),
        ("1 usd", "1 United States Dollar"),
        ("45 usd + 5 usd", "50 United States Dollars"),
        ("45 usd - 50 usd", "-5 United States Dollars"),
        ("45 usd * 2", "90 United States Dollars"),
        ("45 usd / 2", "22.5 United States Dollars"),
        ("10 usd / 4 usd", "2.5"),
        ("45 usd to usd", "45 United States Dollars"),
        ("45 eur as eur", "45 Euros"),
        ("45 usd / 3 hours", "15 USD/hr"),
        ("100 usd/hr * 8 hr", "800 United States Dollars"),
        ("max(5 usd, 7 usd)", "7 United States Dollars"),
        ("sum(1 eur, 2 eur, 3 eur)", "6 Euros"),
        ("5 dollars + 5 usd", "10 United States Dollars"),
        ("10 euros / 4", "2.5 Euros"),
        ("3 bitcoin * 2", "6 Bitcoins"),
        ("100 yen + 50 jpy", "150 Japanese Yen"),
        ("20% of 50 usd", "10 United States Dollars"),
        ("45 usd to hex", "0x2D United States Dollars"),
    ]);
}

#[test]
fn cross_currency_without_rates_is_missing_rate() {
    check_all_err(
        MissingRate,
        &[
            "45 USD to EUR",
            "1 usd to eur",
            "1 eur to usd",
            "1 usd + 1 eur",
            "1 usd - 1 gbp",
            "(45 usd + 25 eur) as eur",
            "$45 to €",
            "1 usd / 1 eur",
            "1 usd * 1 eur",
            "min(1 usd, 1 eur)",
            "max(1 jpy, 1 btc)",
            "sum(1 usd, 1 cad)",
            "10 usd/hr to eur/hr",
            "1 btc to eth",
        ],
    );
}

#[test]
fn rate_table_codes_are_unknown_without_rates() {
    check_all_err(UnknownIdentifier, &["1 xyz", "5 XYZ to usd", "5 xyz + 1", "2 * xyz"]);
}

#[test]
fn conversions_with_rates() {
    check_out_with(
        &calc_with_rates(),
        &[
            ("45 USD to EUR", "41.4 Euros"),
            ("45 usd to eur", "41.4 Euros"),
            ("100 eur to usd", "108.7 United States Dollars"),
            ("100 eur to gbp", "86.96 British Pounds"),
            ("100 usd to gbp", "80 British Pounds"),
            ("80 gbp to usd", "100 United States Dollars"),
            ("1 usd to jpy", "150 Japanese Yen"),
            ("1500 jpy to usd", "10 United States Dollars"),
            ("100 usd to cad", "136 Canadian Dollars"),
            ("100 cad to eur", "67.65 Euros"),
            ("1 btc to usd", "50000 United States Dollars"),
            ("1 bitcoin to eur", "46000 Euros"),
            ("0.5 btc to gbp", "20000 British Pounds"),
            ("1 dollar to euros", "0.92 Euros"),
            ("$100 to £", "80 British Pounds"),
            ("€50 to $", "54.35 United States Dollars"),
            ("¥1500 to usd", "10 United States Dollars"),
            ("100$ to ¥", "15000 Japanese Yen"),
            ("45 usd in eur", "41.4 Euros"),
            ("45 usd as eur", "41.4 Euros"),
            ("45 usd -> eur", "41.4 Euros"),
            ("45 usd to eur to usd", "45 United States Dollars"),
            ("100 usd to eur to gbp", "80 British Pounds"),
        ],
    );
}

#[test]
fn mixed_currency_arithmetic_with_rates() {
    check_out_with(
        &calc_with_rates(),
        &[
            ("(45 usd + 25 eur) as eur", "66.4 Euros"),
            ("45 usd + 25 eur", "72.17 United States Dollars"),
            ("25 eur + 45 usd", "66.4 Euros"),
            ("100 usd - 46 eur", "50 United States Dollars"),
            ("$10 + €9.20", "20 United States Dollars"),
            ("92 eur / 50 usd", "2"),
            ("max(1 usd, 1 eur)", "1.09 United States Dollars"),
            ("min(1 usd, 1 eur)", "1 United States Dollar"),
            ("sum(10 usd, 9.2 eur, 8 gbp)", "30 United States Dollars"),
            ("2 * 45 usd to eur", "82.8 Euros"),
        ],
    );
    check_value_with(
        &calc_with_rates(),
        &[
            ("45 USD to EUR", 41.4, Some("EUR")),
            ("100 eur to usd", 100.0 / 0.92, Some("USD")),
            ("100 eur to gbp", 100.0 * 0.8 / 0.92, Some("GBP")),
            ("45 usd + 25 eur", 45.0 + 25.0 / 0.92, Some("USD")),
            ("1 btc to usd", 50000.0, Some("USD")),
            ("1 usd to btc", 0.00002, Some("BTC")),
            ("92 eur / 50 usd", 2.0, None),
        ],
    );
}

#[test]
fn interpretation_of_currency_expressions() {
    check_interp_with(
        &calc_with_rates(),
        &[
            ("45 USD to EUR", "(45 United States Dollars) to EUR"),
            ("$45 to €", "(45 United States Dollars) to EUR"),
            ("1 dollar to euros", "(1 United States Dollar) to EUR"),
            ("(45 usd + 25 eur) as eur", "(45 United States Dollars + 25 Euros) as EUR"),
            ("100 yen to gbp", "(100 Japanese Yen) to GBP"),
            ("1 btc in usd", "(1 Bitcoin) in USD"),
            ("60 usd/hr to eur/min", "(60 United States Dollars / hr) to EUR/min"),
            ("3 usd to xyz", "(3 United States Dollars) to XYZ"),
            ("10 xyz to usd", "(10 XYZ) to USD"),
        ],
    );
}

#[test]
fn rate_table_only_codes() {
    let calc = calc_with_rates();
    check_out_with(
        &calc,
        &[
            ("1 xyz", "1 XYZ"),
            ("5 xyz", "5 XYZ"),
            ("5 XYZ", "5 XYZ"),
            ("5 Xyz", "5 XYZ"),
            ("10 xyz to usd", "5 United States Dollars"),
            ("3 usd to xyz", "6 XYZ"),
            ("5 xyz + 5 XYZ", "10 XYZ"),
            ("10 xyz to eur", "4.6 Euros"),
            ("1 eur to xyz", "2.17 XYZ"),
            ("10 xyz / 2 hours", "5 XYZ/hr"),
        ],
    );
    check_value_with(&calc, &[("3 usd to xyz", 6.0, Some("XYZ")), ("1 xyz", 1.0, Some("XYZ"))]);
}

#[test]
fn missing_rate_for_builtin_code_absent_from_table() {
    check_err_with(
        &calc_with_rates(),
        &[
            ("1 usd to aud", MissingRate),
            ("1 aud to usd", MissingRate),
            ("1 eur + 1 chf", MissingRate),
            ("1 eth to btc", MissingRate),
            ("1 abc", UnknownIdentifier),
            ("1 usd to km", UnitMismatch),
            ("1 km to eur", UnitMismatch),
            ("1 usd + 1", UnitMismatch),
        ],
    );
    // Same-currency operations on a code absent from the table still work.
    check_out_with(&calc_with_rates(), &[("1 aud + 2 aud", "3 Australian Dollars"), ("5 chf to chf", "5 Swiss Francs")]);
}

/// §7.1: displayed unit is exactly one currency^1 and |x| >= 1 → 2 decimals,
/// half away from zero. Halves below are exactly representable in binary.
#[test]
fn currency_rounding_to_two_decimals() {
    check_out(&[
        ("10 usd / 3", "3.33 United States Dollars"),
        ("20 usd / 3", "6.67 United States Dollars"),
        ("1.125 usd", "1.13 United States Dollars"),
        ("2.375 usd", "2.38 United States Dollars"),
        ("-1.125 usd", "-1.13 United States Dollars"),
        ("1.124 usd", "1.12 United States Dollars"),
        ("1.126 usd", "1.13 United States Dollars"),
        ("13.80 eur", "13.8 Euros"),
        ("13.999 eur", "14 Euros"),
        ("1234567.891 usd", "1234567.89 United States Dollars"),
        ("99.999 gbp", "100 British Pounds"),
        ("1.004 usd", "1 United States Dollar"),
        ("0.999 usd + 0.004 usd", "1 United States Dollar"),
        ("100 btc / 3", "33.33 Bitcoins"),
        ("1000 jpy / 3", "333.33 Japanese Yen"),
        ("$10 / 3", "3.33 United States Dollars"),
        ("-10 usd / 3", "-3.33 United States Dollars"),
    ]);
}

#[test]
fn currency_below_one_is_not_rounded() {
    check_out(&[
        ("0.005 usd", "0.005 United States Dollars"),
        ("0.125 usd", "0.125 United States Dollars"),
        ("0.123456 usd", "0.123456 United States Dollars"),
        ("0.999 usd", "0.999 United States Dollars"),
        ("-0.125 usd", "-0.125 United States Dollars"),
        ("1 usd / 3", "0.333333333333 United States Dollars"),
        ("1 btc / 3", "0.333333333333 Bitcoins"),
        ("0.00002 btc", "0.00002 Bitcoins"),
    ]);
    check_out_with(
        &calc_with_rates(),
        &[
            ("1 usd to btc", "0.00002 Bitcoins"),
            ("1 jpy to usd", "0.00666666666667 United States Dollars"),
            ("1 usd to eur", "0.92 Euros"),
        ],
    );
}

#[test]
fn currency_rounding_does_not_apply_to_compound_or_dimensionless() {
    check_out(&[
        ("10 usd / 3 hours", "3.33333333333 USD/hr"),
        ("1.234 usd * 1 usd", "1.234 USD^2"),
        ("10 usd / 3 usd", "3.33333333333"),
        ("1 / 3 usd", "0.333333333333 1/USD"),
        ("10 usd / 3 kg", "3.33333333333 USD/kg"),
    ]);
}

#[test]
fn value_keeps_full_precision() {
    check_value(&[
        ("10 usd / 3", 10.0 / 3.0, Some("USD")),
        ("1.125 usd", 1.125, Some("USD")),
        ("1234567.891 usd", 1234567.891, Some("USD")),
        ("0.123456 usd", 0.123456, Some("USD")),
    ]);
    check_value_with(
        &calc_with_rates(),
        &[("100 eur to gbp", 86.95652173913044, Some("GBP")), ("100 cad to eur", 67.6470588235294, Some("EUR"))],
    );
}

#[test]
fn currency_per_time() {
    check_out(&[
        ("45 usd / 3 hours", "15 USD/hr"),
        ("100 usd per hour", "100 USD/hr"),
        ("$20/hr * 40 hr", "800 United States Dollars"),
        ("30 usd/hr to usd/min", "0.5 USD/min"),
        ("120000 usd/yr to usd/mo", "10000 USD/mo"),
        ("15 usd/hr * 30 min", "7.5 United States Dollars"),
        ("1000 usd / 8 hr", "125 USD/hr"),
        ("52 usd/wk to usd/day", "7.42857142857 USD/day"),
    ]);
    check_out_with(
        &calc_with_rates(),
        &[
            ("60 usd/hr to eur/min", "0.92 EUR/min"),
            ("100 usd/hr to eur/hr", "92 EUR/hr"),
            ("45 usd / 3 hours to gbp/hr", "12 GBP/hr"),
        ],
    );
    check_value_with(&calc_with_rates(), &[("60 usd/hr to eur/min", 0.92, Some("EUR/min"))]);
}

#[test]
fn set_rates_replaces_all_previous_rates() {
    let mut calc = calc_with_rates();
    check_out_with(&calc, &[("100 usd to gbp", "80 British Pounds"), ("3 usd to xyz", "6 XYZ")]);

    calc.set_rates("EUR", [("USD", 1.25)]);
    check_out_with(
        &calc,
        &[
            ("1 eur to usd", "1.25 United States Dollars"),
            ("100 usd to eur", "80 Euros"),
            ("4 eur + 5 usd", "8 Euros"),
        ],
    );
    check_err_with(
        &calc,
        &[
            ("1 usd to gbp", MissingRate),
            ("1 eur to jpy", MissingRate),
            ("1 xyz", UnknownIdentifier),
            ("3 xyz to usd", UnknownIdentifier),
        ],
    );
}

#[test]
fn clear_rates_removes_everything() {
    let mut calc = calc_with_rates();
    calc.clear_rates();
    check_err_with(
        &calc,
        &[("45 usd to eur", MissingRate), ("1 usd + 1 gbp", MissingRate), ("1 xyz", UnknownIdentifier)],
    );
    check_out_with(&calc, &[("45 usd + 5 usd", "50 United States Dollars"), ("1 + 1", "2")]);

    // Rates can be loaded again afterwards.
    calc.set_rates("USD", [("EUR", 0.5)]);
    check_out_with(&calc, &[("10 usd to eur", "5 Euros")]);
}

#[test]
fn rate_codes_and_base_are_case_insensitive() {
    let mut calc = Calculator::new();
    calc.set_rates("usd", [("eur", 0.92), ("Gbp", 0.8), ("qqq", 4.0)]);
    check_out_with(
        &calc,
        &[
            ("45 USD to EUR", "41.4 Euros"),
            ("100 usd to gbp", "80 British Pounds"),
            ("92 eur to gbp", "80 British Pounds"),
            ("1 usd to qqq", "4 QQQ"),
            ("8 QQQ to usd", "2 United States Dollars"),
        ],
    );
}

#[test]
fn non_usd_base() {
    let mut calc = Calculator::new();
    calc.set_rates("GBP", [("USD", 1.25), ("EUR", 1.2)]);
    check_out_with(
        &calc,
        &[
            ("1 gbp to usd", "1.25 United States Dollars"),
            ("10 usd to gbp", "8 British Pounds"),
            ("12 eur to usd", "12.5 United States Dollars"),
            ("5 usd to eur", "4.8 Euros"),
            ("1 gbp + 1.25 usd", "2 British Pounds"),
        ],
    );
}

/// "Built-in units win over rate-table codes on a name clash."
#[test]
fn builtin_units_win_over_rate_table_codes() {
    let mut calc = Calculator::new();
    calc.set_rates("USD", [("TON", 5.0), ("MIN", 3.0), ("EUR", 0.5)]);
    check_out_with(
        &calc,
        &[
            ("1 ton to kg", "907.18474 Kilograms"),
            ("5 min", "5 Minutes"),
            ("90 min", "1.5 Hours"),
            ("10 usd to eur", "5 Euros"),
        ],
    );
    check_err_with(&calc, &[("1 usd to ton", UnitMismatch), ("1 usd to min", UnitMismatch)]);
}
