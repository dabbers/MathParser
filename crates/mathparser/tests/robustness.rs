//! "Evaluation never panics, for any input" (§1).
//!
//! These tests assert nothing about the result of each evaluation, only that
//! `evaluate` returns. All inputs are generated deterministically.

use mathparser::Calculator;
use std::panic::{catch_unwind, AssertUnwindSafe};

/// Small fixed-seed LCG (Knuth MMIX constants); deterministic across runs.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0 >> 33
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn pick<'a>(&mut self, items: &[&'a str]) -> &'a str {
        items[self.below(items.len())]
    }
}

fn calc_with_rates() -> Calculator {
    let mut c = Calculator::new();
    c.set_rates("USD", [("EUR", 0.92), ("GBP", 0.8), ("JPY", 150.0), ("XYZ", 2.0)]);
    c
}

/// Evaluates every input with and without rates; panics once, listing every
/// input that made the library panic.
fn assert_no_panics(inputs: &[String]) {
    let plain = Calculator::new();
    let rated = calc_with_rates();
    let previous_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let mut panicked = Vec::new();
    for input in inputs {
        let ok = catch_unwind(AssertUnwindSafe(|| {
            let a = plain.evaluate(input);
            let b = rated.evaluate(input);
            // Touch the public surface of whatever came back.
            for r in [a, b] {
                match r {
                    Ok(ev) => {
                        let _ = ev.formatted();
                        let _ = (ev.value.as_f64(), ev.value.unit(), ev.value.as_text());
                    }
                    Err(e) => {
                        let _ = e.to_string();
                    }
                }
            }
        }))
        .is_ok();
        if !ok {
            panicked.push(input.clone());
        }
    }
    std::panic::set_hook(previous_hook);
    assert!(
        panicked.is_empty(),
        "evaluate panicked on {} of {} inputs:\n  {}\n",
        panicked.len(),
        inputs.len(),
        panicked.iter().map(|s| format!("{s:?}")).collect::<Vec<_>>().join("\n  ")
    );
}

const TOKENS: &[&str] = &[
    "0", "1", "2", "3", "7", "10", "45", "255", "1024", "0.5", ".5", "5.", "1e9", "1.5E-3", "1e309", "1e-400", "1_000",
    "2e", "9007199254740993", "99999999999999999999999999", "0x1F", "0b1001", "0o17", "0x", "0b2", "0xZ1",
    "\"a\"", "'hi'", "\"hello world\"", "\"\"", "\"", "'",
    "+", "-", "*", "/", "%", "^", "**", "!", "~", "&", "|", "<<", ">>", "(", ")", ",", "->", "=", "<", ">", ".", ";", "#", "@",
    "to", "as", "in", "mod", "xor", "per", "of", "base",
    "pi", "e", "tau", "π",
    "sqrt", "cbrt", "abs", "floor", "ceil", "round", "min", "max", "sum", "avg", "mean", "ln", "log", "log2", "log10", "exp",
    "pow", "sin", "cos", "tan", "asin", "acos", "atan", "atan2", "sinh", "gcd", "lcm", "frombase", "sign", "trunc",
    "b", "B", "kb", "Mb", "gb", "GiB", "bytes", "s", "min", "hours", "day", "month", "yr", "century", "µs", "μm", "m", "km",
    "ft", "mile", "ly", "g", "kg", "lb", "st", "ml", "L", "cup", "gal", "c", "f", "k", "°C", "°", "deg", "rad",
    "usd", "eur", "gbp", "jpy", "btc", "xyz", "dollars", "$", "€", "£", "¥",
    "binary", "hex", "octal", "decimal", "fraction", "scientific", "string", "bin", "frac", "sci", "text",
    "foo", "_x", "x1", "é", "日本", "🙂", "\u{0}", "\u{feff}", "\u{200b}", "\u{202e}", "\u{a0}", "\\", "`", "{", "}", "[", "]",
];

#[test]
fn random_token_soups_do_not_panic() {
    let mut rng = Lcg(0x5EED_CA1C_0FFE_E123);
    let mut inputs = Vec::new();
    for i in 0..400 {
        let len = 1 + rng.below(12);
        let sep = if i % 3 == 0 { "" } else { " " };
        let toks: Vec<&str> = (0..len).map(|_| rng.pick(TOKENS)).collect();
        inputs.push(toks.join(sep));
    }
    assert_eq!(inputs.len(), 400);
    assert_no_panics(&inputs);
}

/// Token soups biased towards well-formed `<number> <unit> <op> ...` shapes, so
/// that evaluation (not just parsing) is exercised with odd combinations.
#[test]
fn random_plausible_expressions_do_not_panic() {
    const NUMS: &[&str] = &["0", "1", "2", "3", "0.5", "10", "255", "1e3", "1e300", "1e-300", "0x10", "0b11", "-1", "(1+2)", "\"a\"", "pi", "170", "171", "2^53", "1e15"];
    const UNITS: &[&str] = &["", "", "", " km", " m", " in", " hr", " min", " s", " gb", " Mb", " b", " usd", " eur", " xyz", " c", " f", " k", " deg", " kg", " cup", " m^2", " km/hr", "%", "!"];
    const OPS: &[&str] = &[" + ", " - ", " * ", " / ", " % ", " mod ", " ^ ", " ** ", " & ", " | ", " xor ", " << ", " >> ", " per ", " of ", " "];
    const TAILS: &[&str] = &[
        "", "", "", " to km", " to m", " to s", " to hr", " in in", " in cm", " as bytes", " to usd", " to eur", " to c", " to k",
        " to binary", " to hex", " to octal", " to base 2", " to base 36", " to base 37", " to base 1", " to decimal",
        " to fraction", " to scientific", " to string", " to m/s", " to 3", " to", " -> gb", " to hex to binary", " as string to hex",
    ];
    const FUNCS: &[&str] = &["sqrt", "cbrt", "abs", "floor", "round", "ln", "log", "exp", "sin", "asin", "acos", "min", "max", "sum", "avg", "gcd", "sign", "atan2", "pow"];

    let mut rng = Lcg(0x0DDB_A11_CAFE_F00D);
    let mut inputs = Vec::new();
    for _ in 0..400 {
        let terms = 1 + rng.below(4);
        let mut s = String::new();
        for t in 0..terms {
            if t > 0 {
                s.push_str(rng.pick(OPS));
            }
            let wrap = rng.below(5) == 0;
            if wrap {
                s.push_str(rng.pick(FUNCS));
                s.push('(');
            }
            s.push_str(rng.pick(NUMS));
            s.push_str(rng.pick(UNITS));
            if wrap {
                if rng.below(3) == 0 {
                    s.push_str(", ");
                    s.push_str(rng.pick(NUMS));
                    s.push_str(rng.pick(UNITS));
                }
                s.push(')');
            }
        }
        s.push_str(rng.pick(TAILS));
        inputs.push(s);
    }
    assert_no_panics(&inputs);
}

#[test]
fn random_bytes_as_text_do_not_panic() {
    // Printable ASCII plus a few multi-byte characters, 1..=40 chars each.
    const ALPHABET: &[char] = &[
        ' ', '!', '"', '#', '$', '%', '&', '\'', '(', ')', '*', '+', ',', '-', '.', '/', '0', '1', '2', '5', '9', ':', ';', '<', '=',
        '>', '?', '@', 'A', 'B', 'E', 'K', 'M', 'X', '[', '\\', ']', '^', '_', '`', 'a', 'b', 'c', 'e', 'f', 'i', 'k', 'm', 'n',
        'o', 's', 't', 'x', '{', '|', '}', '~', '°', 'µ', 'μ', 'π', '€', '£', '¥', 'é', '\t', '\n', '\r', '\u{0}', '\u{7f}', '中', '😀',
    ];
    let mut rng = Lcg(42);
    let mut inputs = Vec::new();
    for _ in 0..300 {
        let len = 1 + rng.below(40);
        let s: String = (0..len).map(|_| ALPHABET[rng.below(ALPHABET.len())]).collect();
        inputs.push(s);
    }
    assert_no_panics(&inputs);
}

/// Operator chains of a few hundred terms. (Chains of thousands of terms live
/// in `extreme_depth.rs`, a separate binary, because a stack overflow there
/// would abort the process and hide every other result in this file.)
#[test]
fn long_operator_chains_do_not_panic() {
    const N: usize = 300;
    let mut inputs = Vec::new();
    for op in ["+", "-", "*", "/", "^", "**", "%", "&", "|", "<<", ">>", " xor ", " mod ", " per ", " of ", ","] {
        inputs.push(vec!["1"; N].join(op));
        inputs.push(vec!["2 km"; N].join(op));
        inputs.push(op.repeat(N));
        inputs.push(format!("1{}", op.repeat(N)));
        inputs.push(format!("{}1", op.repeat(N)));
    }
    inputs.push("1".to_string() + &"!".repeat(N));
    inputs.push("1".to_string() + &"%".repeat(N));
    inputs.push("1".to_string() + &" to km".repeat(N));
    inputs.push("1 km".to_string() + &" to m to km".repeat(N));
    inputs.push("255".to_string() + &" to hex".repeat(N));
    inputs.push("pi ".repeat(N));
    inputs.push("km ".repeat(N));
    inputs.push("$".repeat(N));
    inputs.push("1 ".repeat(N));
    inputs.push("sqrt ".repeat(N));
    inputs.push("in ".repeat(N));
    inputs.push("to ".repeat(N));
    assert_no_panics(&inputs);
}

/// Very long single tokens and flat argument lists (no nesting involved).
#[test]
fn very_long_tokens_do_not_panic() {
    let mut inputs = Vec::new();
    inputs.push("9".repeat(5000));
    inputs.push("0.".to_string() + &"0".repeat(5000) + "1");
    inputs.push("1e".to_string() + &"9".repeat(500));
    inputs.push("1e-".to_string() + &"9".repeat(500));
    inputs.push("0x".to_string() + &"F".repeat(5000));
    inputs.push("0b".to_string() + &"1".repeat(5000));
    inputs.push("0o".to_string() + &"7".repeat(5000));
    inputs.push("1".to_string() + &"_".repeat(5000) + "1");
    inputs.push(format!("\"{}\"", "a".repeat(10000)));
    inputs.push(format!("\"{}\" to binary", "é".repeat(2000)));
    inputs.push(format!("\"{}\" to hex", "a".repeat(10000)));
    inputs.push(format!("\"{}\" + 1", "a".repeat(10000)));
    inputs.push(format!("\"{}", "a".repeat(10000)));
    inputs.push("a".repeat(10000));
    inputs.push(" ".repeat(10000));
    inputs.push(format!("{}1+1{}", " ".repeat(5000), " ".repeat(5000)));
    inputs.push(format!("max({})", vec!["1"; 3000].join(",")));
    inputs.push(format!("sum({})", vec!["1 km"; 1000].join(", ")));
    inputs.push(format!("sqrt({})", vec!["1"; 3000].join(",")));
    assert_no_panics(&inputs);
}

#[test]
fn unicode_junk_does_not_panic() {
    let inputs: Vec<String> = [
        "🙂", "🙂 + 1", "1 + 🙂", "日本語", "5 日本", "٣ + ٤", "１ + １", "½", "5²", "√4", "2 × 3", "6 ÷ 2", "5 − 3", "1 ≤ 2",
        "\u{0}", "1\u{0}+1", "\u{feff}1+1", "1\u{200b}+\u{200b}1", "\u{202e}1+1", "1\u{a0}+\u{a0}1", "1\u{2003}+ 1", "\u{1}\u{2}\u{3}",
        "é", "5 é", "ß", "İ", "ı", "ǅ", "K", "5 Kg", "5 ㎏", "5 ℃", "5 ℉", "5 °", "°", "°°", "°C", "° C", "µ", "μ", "5 µ", "5 μ",
        "$", "€", "£", "¥", "$$", "$€", "5 $ €", "$ to €", "₿5", "5 ₹", "¢5",
        "\"🙂\"", "\"🙂\" to hex", "\"🙂\" to binary", "\"🙂🙂\" + 0", "\"日本\" + 1", "\"é\" to string", "'\u{0}' to hex",
        "\"\u{feff}\" + 0", "0xC0 to string", "0xF8888080 to string", "0xEDA080 to string", "0xF4908080 to string",
        "0xFFFFFFFFFFFF to string", "0xC080 to string", "0xE2828 to string",
        "a\u{301}", "5 km\u{301}", "pi\u{301}", "ｓｑｒｔ(4)", "sqrt（4）", "1，2", "“a”", "‘a’", "1 → km", "5 km → m",
        "\u{d7ff}", "\u{e000}", "\u{10ffff}", "\u{fffd}", "1 + \u{fffd}",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    assert_no_panics(&inputs);
}

#[test]
fn numeric_edge_cases_do_not_panic() {
    let inputs: Vec<String> = [
        "1e308 * 10", "1e309", "-1e309", "1e-400", "5e-324", "5e-324 / 2", "1.7976931348623157e308", "1.7976931348623157e308 + 1e292",
        "2^1024", "2^-1075", "0^0", "0^-1", "(-8)^(1/3)", "(-1)^0.5", "1/0", "0/0", "-1/0", "0 % 0", "1e308 % 1e-308",
        "170!", "171!", "1e10!", "(-1)!", "0.5!", "1 << 63", "1 << 64", "-1 >> 63", "~(2^53 - 1)", "2^53 & 1", "-2^63 >> 1",
        "9007199254740991 + 2", "9007199254740993", "18446744073709551616", "-9223372036854775808", "9223372036854775807 & 1",
        "1e400 to hex", "2^53 to hex", "-2^53 to binary", "1e308 to fraction", "1e-308 to fraction", "pi to fraction", "sqrt(2) to fraction",
        "1e308 to scientific", "5e-324 to scientific", "1e308 to string", "2^53 - 1 to string", "1e308 km to m", "1e308 yb to bits",
        "1e308 ly to nm", "1e-308 nm to ly", "1e308 usd to eur", "1e308 c to f", "-1e308 f to c", "1e308 km * 1e308 km", "(1e200 m)^2",
        "(2 m)^1e10", "(2 m)^-1e10", "(2 m)^0.5", "(2 m)^(2^40)", "(2 m)^9223372036854775807", "(2 m)^9223372036854775808",
        "sqrt(1 m^9223372036854775807)", "round(1, 1e10)", "round(1, -1e10)", "round(1e308, 308)", "round(1, 400)", "round(1.5, -400)",
        "frombase(\"zzzzzzzzzzzzzzzzzzzzzzzz\", 36)", "frombase(\"\", 10)", "frombase(\"-1\", 10)", "frombase(\"1\", 1e10)",
        "frombase(\"1\", 2.5)", "frombase(5, 10)", "frombase(\"1\", \"2\")", "gcd(0, 0)", "lcm(0, 0)", "gcd(2^53, 2)", "lcm(2^52, 2^52 - 1)",
        "gcd(-4, 6)", "log(1, 1)", "log(0, 0)", "log(2, -2)", "atan2(0, 0)", "tan(pi/2)", "sin(1e308)", "sinh(1000)", "cosh(-1000)",
        "exp(709)", "exp(710)", "ln(1e-320)", "1 to base 36", "-1 to base 36", "2^52 to base 2", "0 to base 36", "1e3 to base 37",
        "1 to base 99999999999999999999", "1 to base 2e0", "1 to base 0x10",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    assert_no_panics(&inputs);
}

#[test]
fn rate_table_edge_cases_do_not_panic() {
    let weird: Vec<Calculator> = {
        let mut v = Vec::new();
        let mut c = Calculator::new();
        c.set_rates("USD", [("EUR", 0.0), ("GBP", -1.0), ("JPY", f64::NAN), ("CAD", f64::INFINITY), ("XYZ", 1e-320)]);
        v.push(c);
        let mut c = Calculator::new();
        c.set_rates("", [("", 1.0), ("A", 2.0), ("TOOLONGCODE", 3.0), ("12", 4.0), ("é€", 5.0), ("to", 6.0), ("pi", 7.0), ("km", 8.0)]);
        v.push(c);
        let mut c = Calculator::new();
        c.set_rates("USD", [("USD", 2.0), ("usd", 3.0), ("EUR", 0.92), ("eur", 0.5)]);
        v.push(c);
        let mut c = Calculator::new();
        c.set_rates("USD", Vec::<(String, f64)>::new());
        v.push(c);
        v
    };
    let inputs = [
        "1 usd to eur", "1 eur to usd", "1 gbp to usd", "1 usd to gbp", "1 jpy to usd", "1 usd to jpy", "1 cad to eur", "1 xyz to usd",
        "1 usd to xyz", "1 usd + 1 eur", "1 eur / 1 usd", "max(1 usd, 1 eur, 1 gbp)", "1 a", "1 toolongcode", "1 to", "pi", "1 km",
        "1 km to m", "1 usd", "$1 to €", "1 usd to usd", "1 eur to eur",
    ];
    let previous_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let mut panicked = Vec::new();
    for (i, calc) in weird.iter().enumerate() {
        for input in inputs {
            if catch_unwind(AssertUnwindSafe(|| {
                let _ = calc.evaluate(input);
            }))
            .is_err()
            {
                panicked.push(format!("rate table #{i}: {input:?}"));
            }
        }
    }
    std::panic::set_hook(previous_hook);
    assert!(panicked.is_empty(), "evaluate panicked:\n  {}\n", panicked.join("\n  "));
}
