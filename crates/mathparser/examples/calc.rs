//! `cargo run -p mathparser --example calc -- "45 gb / 4 hours"`
//! Demo rates only (USD base): EUR 0.92, GBP 0.8, JPY 150.
fn main() {
    let mut calc = mathparser::Calculator::new();
    calc.set_rates("USD", [("EUR", 0.92), ("GBP", 0.8), ("JPY", 150.0)]);
    for arg in std::env::args().skip(1) {
        match calc.evaluate(&arg) {
            Ok(r) => println!("[calc] {}", r.formatted()),
            Err(e) => println!("[calc] error ({:?}): {}", e.kind, e),
        }
    }
}
