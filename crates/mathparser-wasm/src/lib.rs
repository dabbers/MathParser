//! WebAssembly bindings for `mathparser`. Results are plain JS objects; see the
//! TypeScript section below for their shape.

use js_sys::{Array, Object, Reflect};
use mathparser::{CalcError, ErrorKind, Evaluation, Value};
use wasm_bindgen::prelude::*;

#[wasm_bindgen(typescript_custom_section)]
const TS_TYPES: &'static str = r#"
export type CalcValue =
  | { type: "number"; value: number; unit: string | null }
  | { type: "text"; text: string };

export type CalcErrorKind =
  | "Syntax"
  | "UnknownIdentifier"
  | "InvalidArguments"
  | "UnitMismatch"
  | "Math"
  | "MissingRate";

export interface CalcSuccess {
  ok: true;
  /** Raw input, unchanged. */
  input: string;
  /** Canonical rendering of what was parsed, e.g. `(15 United States Dollars) as EUR`. */
  interpretation: string;
  /** Formatted result, e.g. `13.8 Euros`. */
  output: string;
  /** `${interpretation} = ${output}` */
  formatted: string;
  value: CalcValue;
}

export interface CalcFailure {
  ok: false;
  input: string;
  error: { kind: CalcErrorKind; message: string; position: number | null };
}

export type CalcResult = CalcSuccess | CalcFailure;

/** Exchange rates relative to a base currency: `1 base == rates[code] * code`. */
export type Rates = Record<string, number>;
"#;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(typescript_type = "CalcResult")]
    pub type CalcResult;
    #[wasm_bindgen(typescript_type = "Rates")]
    pub type Rates;
}

fn set(obj: &Object, key: &str, value: impl Into<JsValue>) {
    // Setting a string key on a fresh plain object cannot fail.
    let _ = Reflect::set(obj, &JsValue::from_str(key), &value.into());
}

fn kind_name(kind: ErrorKind) -> &'static str {
    match kind {
        ErrorKind::Syntax => "Syntax",
        ErrorKind::UnknownIdentifier => "UnknownIdentifier",
        ErrorKind::InvalidArguments => "InvalidArguments",
        ErrorKind::UnitMismatch => "UnitMismatch",
        ErrorKind::Math => "Math",
        ErrorKind::MissingRate => "MissingRate",
    }
}

fn to_js(input: &str, result: Result<Evaluation, CalcError>) -> CalcResult {
    let obj = Object::new();
    match result {
        Ok(ev) => {
            set(&obj, "ok", true);
            set(&obj, "input", ev.input.as_str());
            set(&obj, "interpretation", ev.interpretation.as_str());
            set(&obj, "output", ev.output.as_str());
            set(&obj, "formatted", ev.formatted());
            let value = Object::new();
            match &ev.value {
                Value::Number { value: v, unit } => {
                    set(&value, "type", "number");
                    set(&value, "value", *v);
                    set(
                        &value,
                        "unit",
                        unit.as_deref().map(JsValue::from_str).unwrap_or(JsValue::NULL),
                    );
                }
                Value::Text(text) => {
                    set(&value, "type", "text");
                    set(&value, "text", text.as_str());
                }
            }
            set(&obj, "value", value);
        }
        Err(err) => {
            set(&obj, "ok", false);
            set(&obj, "input", input);
            let error = Object::new();
            set(&error, "kind", kind_name(err.kind));
            set(&error, "message", err.message.as_str());
            set(
                &error,
                "position",
                err.position.map(|p| JsValue::from_f64(p as f64)).unwrap_or(JsValue::NULL),
            );
            set(&obj, "error", error);
        }
    }
    JsValue::from(obj).unchecked_into()
}

/// Evaluate an expression with no currency rates loaded. Never throws.
#[wasm_bindgen]
pub fn evaluate(input: &str) -> CalcResult {
    to_js(input, mathparser::evaluate(input))
}

/// A calculator that remembers currency exchange rates between calls.
#[wasm_bindgen]
#[derive(Default)]
pub struct Calculator {
    inner: mathparser::Calculator,
}

#[wasm_bindgen]
impl Calculator {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Calculator {
        Calculator::default()
    }

    /// Replace all exchange rates. `rates` maps currency code to units per one
    /// `base` (the shape of openexchangerates.org's `rates` field). Entries whose
    /// value is not a finite number are ignored.
    #[wasm_bindgen(js_name = setRates)]
    pub fn set_rates(&mut self, base: &str, rates: Rates) {
        let value: JsValue = rates.into();
        let mut pairs: Vec<(String, f64)> = Vec::new();
        if value.is_object() {
            let entries = Object::entries(value.unchecked_ref::<Object>());
            for entry in entries.iter() {
                let entry: Array = entry.unchecked_into();
                if let (Some(code), Some(rate)) = (entry.get(0).as_string(), entry.get(1).as_f64())
                {
                    if rate.is_finite() {
                        pairs.push((code, rate));
                    }
                }
            }
        }
        self.inner.set_rates(base, pairs);
    }

    #[wasm_bindgen(js_name = clearRates)]
    pub fn clear_rates(&mut self) {
        self.inner.clear_rates();
    }

    /// Evaluate an expression. Never throws; check `ok` on the result.
    pub fn evaluate(&self, input: &str) -> CalcResult {
        to_js(input, self.inner.evaluate(input))
    }
}
