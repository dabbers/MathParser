MathParser
==========

A small calculator library: arithmetic, functions, unit conversion, currency
conversion and number bases, from a plain string. Written in Rust with no runtime
dependencies, so it embeds anywhere — native Rust, or WebAssembly for browsers,
Node.js and TypeScript.

```
sqrt(4) + 10                 Sqrt(4) + 10 = 12
15 usd to eur                (15 United States Dollars) to EUR = 13.8 Euros
1024gb                       1024 Gigabytes = 1 Terabyte
45 gigabytes / 4 hours       45 Gigabytes / 4 Hours = 11.25 GB/hr
1 month to hours             (1 Month) to hr = 730.485 Hours
60 f to c                    (60 Degrees Fahrenheit) to °C = 15.5555555556 Degrees Celsius
"a" to binary                ("a") to binary = 0b01100001
0b1001 + 45 as bytes         (0b1001 + 45) as B = 54 Bytes
(45 usd + 25 eur) as eur     (45 United States Dollars + 25 Euros) as EUR = 66.4 Euros
20/40 as fraction            (20 / 40) as fraction = 1/2
```

Every evaluation returns the raw input, an *interpretation* (how the input was
understood), a formatted output string, and the value itself (a double plus its
unit, or a string). The full language — precedence, units, formatting rules — is in
[docs/SPEC.md](docs/SPEC.md).

## Layout

| Path | What |
|---|---|
| `crates/mathparser` | the library (pure Rust, no dependencies) |
| `crates/mathparser/tests` | the integration test suite, written from the spec |
| `crates/mathparser-wasm` | `wasm-bindgen` bindings |
| `js/` | npm package wrapping the wasm build, with TypeScript types |
| `demo/` | single-page browser demo (serve the folder with any static server) |
| `docs/SPEC.md` | language and API specification |
| `MathParser*/` | the original C# implementation (legacy) |

## Rust

```rust
use mathparser::{Calculator, Value};

let mut calc = Calculator::new();
// 1 USD == 0.92 EUR; same shape as openexchangerates.org's `rates`
calc.set_rates("USD", [("EUR", 0.92), ("GBP", 0.8)]);

let r = calc.evaluate("15 usd to eur")?;
assert_eq!(r.formatted(), "(15 United States Dollars) to EUR = 13.8 Euros");
match r.value {
    Value::Number { value, unit } => println!("{value} {unit:?}"), // 13.8 Some("EUR")
    Value::Text(s) => println!("{s}"),
}
```

Errors are a `CalcError { kind, message, position }`; evaluation never panics.

```bash
cargo test -p mathparser
```

## WebAssembly / Node.js / TypeScript

```bash
rustup target add wasm32-unknown-unknown
```

```bash
cargo install wasm-bindgen-cli --version 0.2.130
```

```bash
./scripts/build-wasm.sh
```

```bash
cd js && npm test
```

This produces `js/dist/node` (CommonJS, loads the wasm synchronously) and
`js/dist/web` (ES module; call the default-exported `init()` once before use).

```ts
import { Calculator, type CalcResult } from "@dabbers/mathparser";

const calc = new Calculator();
calc.setRates("USD", { EUR: 0.92 });

const r: CalcResult = calc.evaluate("15 usd to eur");
if (r.ok) {
  console.log(`[calc] ${r.formatted}`);   // [calc] (15 United States Dollars) to EUR = 13.8 Euros
  console.log(r.value);                   // { type: "number", value: 13.8, unit: "EUR" }
} else {
  console.log(`[calc] ${r.error.message}`); // r.error.kind: "Syntax" | "UnitMismatch" | ...
}
```

`evaluate` never throws; check `ok`.

In a browser:

```js
import init, { evaluate } from "./dist/web/mathparser_wasm.js";
await init();
evaluate("1024gb").output; // "1 Terabyte"
```

### Discord slash command

```ts
client.on("interactionCreate", async (i) => {
  if (!i.isChatInputCommand() || i.commandName !== "calc") return;
  const r = calc.evaluate(i.options.getString("arguments", true));
  await i.reply(r.ok ? `[calc] ${r.formatted}` : `[calc] ${r.error.message}`);
});
```

Currency rates are supplied by the host — the library does no network I/O. Fetch
them however you like (for example openexchangerates.org's `latest.json`) and pass
the `base` and `rates` fields to `setRates`, refreshing on whatever schedule suits you.

## Releases

Every merge to `master` runs `.github/workflows/release.yml`. It cuts a release only
when the version in `crates/mathparser/Cargo.toml` has no `v<version>` tag yet, so to
release, bump the version in `crates/mathparser/Cargo.toml`,
`crates/mathparser-wasm/Cargo.toml` and `js/package.json` (they must match) in the
pull request.

A release creates a GitHub release `v<version>` with three files attached: the web
wasm build, the Node wasm build, and an npm-installable tarball. Nothing is published
to npm or crates.io.

Consumers can install straight from the release:

```bash
npm install https://github.com/dabbers/MathParser/releases/download/v0.1.0/dabbers-mathparser-0.1.0.tgz
```

Rust projects can depend on the repository directly:

```toml
mathparser = { git = "https://github.com/dabbers/MathParser", tag = "v0.1.0" }
```
