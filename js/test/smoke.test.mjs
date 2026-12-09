// Smoke test for the Node build of the wasm package. Run `npm run build` first.
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { test } from "node:test";

const require = createRequire(import.meta.url);
const { Calculator, evaluate } = require("../dist/node/mathparser_wasm.js");

test("plain arithmetic", () => {
  const r = evaluate("sqrt(4) + 10");
  assert.equal(r.ok, true);
  assert.equal(r.formatted, "Sqrt(4) + 10 = 12");
  assert.deepEqual(r.value, { type: "number", value: 12, unit: null });
});

test("units", () => {
  const r = evaluate("45 gigabytes / 4 hours");
  assert.equal(r.output, "11.25 GB/hr");
  assert.deepEqual(r.value, { type: "number", value: 11.25, unit: "GB/hr" });
  assert.equal(evaluate("1024gb").output, "1 Terabyte");
});

test("strings", () => {
  const r = evaluate("0x6869 as string");
  assert.deepEqual(r.value, { type: "text", text: "hi" });
});

test("errors are returned, not thrown", () => {
  const r = evaluate("1 +");
  assert.equal(r.ok, false);
  assert.equal(r.input, "1 +");
  assert.equal(r.error.kind, "Syntax");
  assert.equal(typeof r.error.message, "string");
});

test("currency rates", () => {
  const calc = new Calculator();
  assert.equal(calc.evaluate("15 usd to eur").error.kind, "MissingRate");
  calc.setRates("USD", { EUR: 0.92, GBP: 0.8 });
  const r = calc.evaluate("15 usd to eur");
  assert.equal(r.formatted, "(15 United States Dollars) to EUR = 13.8 Euros");
  calc.clearRates();
  assert.equal(calc.evaluate("15 usd to eur").ok, false);
});
