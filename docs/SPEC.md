# MathParser language & API specification

This is the contract for the Rust rewrite. Tests are written from this document;
the implementation must satisfy it. Where this document is silent, behaviour is
unspecified and must not be asserted by tests.

## 1. Public Rust API (`crates/mathparser`)

```rust
pub struct Calculator;                    // holds currency rates; cheap to create
impl Calculator {
    pub fn new() -> Self;                 // no rates loaded
    /// Replace all rates. `1 base == rate * code` (openexchangerates.org shape).
    /// Codes are case-insensitive. The base itself implicitly has rate 1.
    pub fn set_rates<I, S>(&mut self, base: &str, rates: I)
        where I: IntoIterator<Item = (S, f64)>, S: AsRef<str>;
    pub fn clear_rates(&mut self);
    pub fn evaluate(&self, input: &str) -> Result<Evaluation, CalcError>;
}
pub fn evaluate(input: &str) -> Result<Evaluation, CalcError>; // Calculator::new().evaluate

pub struct Evaluation {
    pub input: String,           // raw input, unchanged
    pub interpretation: String,  // canonical rendering of what was parsed (§8)
    pub output: String,          // formatted result (§7)
    pub value: Value,
}
impl Evaluation { pub fn formatted(&self) -> String; } // "{interpretation} = {output}"

pub enum Value {
    /// `value` is the magnitude in the *displayed* unit at full f64 precision.
    /// `unit` is the displayed unit in symbol form (§7.3), None if dimensionless.
    Number { value: f64, unit: Option<String> },
    Text(String),                // string content, without quotes
}
impl Value { pub fn as_f64(&self) -> Option<f64>; pub fn unit(&self) -> Option<&str>;
             pub fn as_text(&self) -> Option<&str>; }

pub struct CalcError { pub kind: ErrorKind, pub message: String, pub position: Option<usize> }
pub enum ErrorKind { Syntax, UnknownIdentifier, InvalidArguments, UnitMismatch, Math, MissingRate }
```

`CalcError` implements `Display` and `std::error::Error`. Evaluation never panics,
for any input. All arithmetic is IEEE f64.

Error kinds:

| Kind | When |
|---|---|
| `Syntax` | empty/whitespace-only input, unbalanced parentheses, dangling operator, malformed number, unterminated string, unexpected token, invalid conversion target |
| `UnknownIdentifier` | a name that is not a function, constant, unit, or keyword; a call to an unknown function |
| `InvalidArguments` | wrong number of arguments to a function |
| `UnitMismatch` | incompatible dimensions in `+ - % mod`, conversion, `min/max`; units where a dimensionless value is required (exponent, bitwise ops, `ln`, `exp`, factorial, …); non-integer resulting unit power |
| `Math` | division/modulo by zero, domain errors (`sqrt(-1)`, `ln(0)`, `asin(2)`), non-finite result, non-integer or out-of-range value where an integer is required (bitwise, factorial, hex/binary/octal/base output, number→string), string too long for a number, no fraction found |
| `MissingRate` | a conversion between two different currencies is needed and a rate is missing |

Tests assert on `kind` only, never on `message` or `position`.

## 2. Lexical structure

Whitespace separates tokens and is otherwise insignificant.

* **Decimal numbers**: `1`, `1.5`, `.5`, `5.`, `1e9`, `1.5E-3`, `1_000_000` (underscores between digits ignored). No thousands commas (comma is the argument separator). An `e`/`E` directly after digits starts an exponent only if followed by a digit, or by `+`/`-` and a digit; otherwise it is the start of an identifier (`2e` = `2 * e`).
* **Radix literals**: `0x1F` / `0X1f` (hex), `0b1001` (binary), `0o17` (octal). Integers only. A prefix with no valid digits (`0x`, `0b2`, `0xZ1`) is a `Syntax` error.
* **Strings**: `"..."` or `'...'`; no escape sequences; the other quote kind may appear inside. Unterminated → `Syntax`.
* **Identifiers**: start with a letter, `_`, `°`, `µ` or `μ`; continue with letters, digits, `_`. Identifiers are how functions, constants, units and keywords are written.
* **Currency symbols**: `$` `€` `£` `¥` are single-character tokens meaning the units USD, EUR, GBP, JPY. They may appear before the number (`$45`, `$ 45`) or after it (`45$`).
* **Operators/punctuation**: `+ - * / % ^ ** ! ~ & | << >> ( ) , ->`
* **Keywords** (case-insensitive, never usable as unit/constant names except `in`, see §3.3): `to`, `as`, `in`, `mod`, `xor`, `per`, `of`, `base`.

Function names, constants and keywords are case-insensitive (`SQRT(4)`, `PI`, `TO`).

## 3. Grammar and precedence

From lowest to highest binding:

| # | Operators | Assoc | Notes |
|---|---|---|---|
| 1 | `to` `as` `in` `->` | left | conversion (§6); all four are synonyms |
| 2 | `\|` | left | bitwise or |
| 3 | `xor` | left | bitwise xor |
| 4 | `&` | left | bitwise and |
| 5 | `<<` `>>` | left | shifts |
| 6 | `+` `-` | left | |
| 7 | `*` `/` `%` `mod` `per` `of` | left | `per` ≡ `/`, `of` ≡ `*`, `mod` ≡ `%` |
| 8 | juxtaposition | left | implicit multiplication (§3.1) |
| 9 | unary `-` `+` `~` | prefix | |
| 10 | `^` `**` | right | exponent may itself start with a unary operator: `2^-3` |
| 11 | postfix `!` `%` | | factorial, percent (§3.2) |
| 12 | literals, identifiers, calls `f(a, b)`, `( expr )` | | |

So `-2^2 = -4`, `2^3^2 = 512`, `2 + 3 * 4 = 14`, `1 + 2 << 3 = 24`, `6 | 3 & 5 = 7`,
`-5! = -120`, `2^3! = 64`.

### 3.1 Juxtaposition (implicit multiplication)

Two adjacent operands with no operator between them are multiplied, **provided the
right-hand operand does not start with a number literal or a string** (so `5 ft 3 in`
and `2 3` are `Syntax` errors). The right operand may start with an identifier, a
currency symbol or `(`. The left operand is a level-9 expression; the right operand
is a level-10 expression (no leading unary operator: `2 -3` is subtraction).

This is how units attach to numbers: a unit name is an identifier whose value is
"1 of that unit", so `45 gb` is `45 * gb`. Because juxtaposition binds tighter than
`*` and `/`:

* `45 gigabytes / 4 hours` = `(45 GB) / (4 hr)`
* `1/2 pi` = `1 / (2π)`; `6/2(1+2)` = `1`
* `10 m/s^2` = `(10 m) / (s^2)`; `2 km^2` = `2 * (km^2)`
* `2(3+4)` = 14, `(1+2)(3+4)` = 21, `2 pi` = 2π, `3 sqrt(4)` = 6, `2^3 km` = 8 km

An identifier directly followed by `(` is a function call if it names a function;
otherwise it is juxtaposition (`2 km (3)` = 6 km). A prefix currency symbol binds to
the level-10 operand that follows it: `$45` = `45 USD`, `$45 * 2` = 90 USD.

### 3.2 `%`

After an operand, `%` is the **modulo** operator if the next token can start an
operand without a sign (number, string, identifier that is not a keyword, currency
symbol, `(`, or `~`); otherwise (end of input, `)`, `,`, any other operator including
`+`/`-`, a keyword) it is **postfix percent**: `x% = x / 100`. So `10 % 3 = 1`,
`10 % (3) = 1`, `20% of 50 = 10`, `50% = 0.5`, `200 * 10% = 20`, `10% + 1 = 1.1`,
`10 % -3` = `10% - 3` = -2.9.

### 3.3 `in`

`in` is the conversion keyword if the token after it can start a conversion target
(an identifier other than a keyword, a currency symbol, `(`, or the keyword `base`).
Otherwise it is the unit *inch*. `5 km in miles` converts; `5 in`, `5 in to cm`,
`3 in * 2`, `2 in + 3 in`, `5 in in cm` use inches.

### 3.4 Identifier resolution

1. followed by `(` and names a function → call
2. constant: `pi` (also `π`), `e`, `tau`
3. unit (§5): exact case-sensitive match on any name/alias first, then a
   case-insensitive match
4. otherwise `UnknownIdentifier`

## 4. Values and operators

A value is either a **string** or a **quantity**: an f64 magnitude plus a unit made of
(unit, integer power) factors. A quantity with no factors is *dimensionless*.

**Strings in arithmetic**: wherever a quantity is needed, a string is converted to the
dimensionless integer formed by its UTF-8 bytes, big-endian (`"a"` → 97, `"hi"` →
0x6869 = 26729). Strings longer than 6 bytes → `Math` error. `"a" + 1 = 98`.

**Unit combination rule**: a compound unit holds at most one unit per dimension. When
`*` or `/` combines operands whose units share a dimension, the right operand's unit
of that dimension is converted to the left operand's unit and the powers are added
(or subtracted). Factors whose power becomes 0 disappear. Order of factors is order
of first appearance, left to right.

* `2 hours * 30 minutes` = `1 hr^2`; `10 km / 2 m` = `5000` (dimensionless)
* `45 gb / 4 hours * 2 hours` = `22.5 GB`; `10 usd / 4 usd` = `2.5`

| Operator | Rule |
|---|---|
| `a + b`, `a - b` | dimensions must match, else `UnitMismatch` (a dimensionless number and a quantity with units do not match). `b` is converted to `a`'s unit; result is in `a`'s unit. `1 km + 500 m` = 1.5 km. |
| `a * b`, `a / b` | combination rule above. Division by zero → `Math`. |
| `a % b` | truncated remainder (sign of `a`, like C/Rust `%`): `-7 % 3 = -1`, `5.5 % 2 = 1.5`. Units as for `+`. Zero divisor → `Math`. |
| `a ^ b` | `b` must be dimensionless. If `a` has units, `b` must be an integer; unit powers are multiplied. `(2 m)^2` = `4 m^2`. `0^0 = 1`. A NaN/infinite result → `Math` (`(-8)^0.5`, `0^-1`). |
| `-a`, `+a` | keeps units |
| `~a`, `&`, `\|`, `xor`, `<<`, `>>` | operands must be dimensionless (`UnitMismatch`) integers with magnitude < 2^53 (`Math`). Computed on 64-bit two's-complement signed integers. `~5 = -6`. Shift counts must be 0..=63 (`Math`); `>>` is arithmetic. |
| `a!` | dimensionless integer 0..=170, else `Math` (units → `UnitMismatch`) |
| `a%` | `a / 100`, keeps units |

Any operation producing NaN or ±infinity is a `Math` error.

**Temperatures** (°C, °F, K) are absolute when a value's unit is exactly one
temperature unit to the power 1: converting such a value applies the offset
(`60 f to c` = 15.5555555556 °C, `0 c to k` = 273.15, `100 c to f` = 212). For
`+`/`-` the right operand is fully converted (with offset) to the left's unit and
magnitudes are added: `10 c + 5 c` = 15 °C, `10 c + 41 f` = 15 °C. Scalar
multiplication scales the magnitude in its own unit (`2 * 10 c` = 20 °C). Inside
compound units only the scale applies (no offset).

### 4.1 Functions

Arguments are separated by `,`. Wrong count → `InvalidArguments`.

| Function | Notes |
|---|---|
| `sqrt(x)`, `cbrt(x)` | unit powers must divide evenly (`sqrt(16 m^2)` = 4 m), else `UnitMismatch`. `sqrt` of negative → `Math`. `cbrt(-8) = -2`. |
| `abs`, `floor`, `ceil`, `trunc`, `sign` | keep units (operate on the magnitude); `sign` returns dimensionless -1, 0, 1 |
| `round(x)`, `round(x, digits)` | half away from zero; `digits` dimensionless integer (may be negative); keeps units. `round(2.5) = 3`, `round(-2.5) = -3`, `round(3.14159, 2) = 3.14` |
| `min(a, b, …)`, `max(a, b, …)` | ≥ 1 argument; all converted to the first argument's unit (`UnitMismatch` if impossible); result in that unit |
| `sum(a, …)`, `avg(a, …)` (alias `mean`) | ≥ 1 argument; like repeated `+` |
| `ln(x)`, `log(x)` = `log10(x)`, `log2(x)`, `log(x, base)` | dimensionless; `x <= 0` → `Math` |
| `exp(x)`, `pow(x, y)` | `pow` ≡ `x ^ y` |
| `sin cos tan sinh cosh tanh` | argument dimensionless (radians) or an angle (converted to radians); result dimensionless. `sin(90 deg) = 1` |
| `asin acos atan`, `atan2(y, x)` | dimensionless arguments; result is an angle in **radians** (unit `rad`). `asin(1) to deg` = 90 Degrees. Out of domain → `Math` |
| `gcd(a, b)`, `lcm(a, b)` | dimensionless integers |
| `frombase("digits", n)` | parse the string as an integer in base `n` (2..=36, case-insensitive digits). Invalid → `Math`. `frombase("193", 12) = 255` |

Constants: `pi` = π, `e`, `tau` = 2π.

## 5. Units

Lookup: exact case-sensitive match against symbol, names, and aliases; then
case-insensitive. Singular and plural names are always accepted (any case). In the
tables, **Symbol** is the canonical symbol used in symbol-form output; aliases marked
`(cs)` only match case-sensitively.

### 5.1 Digital storage (dimension *data*; base = byte)

Byte multiples are **binary** (1 KB = 1024 B), bit multiples are **decimal**
(1 Kbit = 1000 bit); 1 byte = 8 bits.

| Symbol | Singular / Plural | Aliases | Bytes |
|---|---|---|---|
| `bit` | Bit / Bits | `b`(cs) | 1/8 |
| `B` | Byte / Bytes | `B`(cs) | 1 |
| `KB` `MB` `GB` `TB` `PB` `EB` `ZB` `YB` | Kilobyte(s), Megabyte(s), Gigabyte(s), Terabyte(s), Petabyte(s), Exabyte(s), Zettabyte(s), Yottabyte(s) | `kb`, `mb`, … (case-insensitive), and `KiB` `MiB` … `kibibyte(s)` `mebibyte(s)` `gibibyte(s)` `tebibyte(s)` `pebibyte(s)` `exbibyte(s)` `zebibyte(s)` `yobibyte(s)` | 1024^1 … 1024^8 |
| `Kbit` `Mbit` `Gbit` `Tbit` `Pbit` `Ebit` `Zbit` `Ybit` | Kilobit(s), Megabit(s), … Yottabit(s) | `kbit`…, and `Kb` `Mb` `Gb` `Tb` `Pb` `Eb` `Zb` `Yb` (cs) | 1000^n / 8 |

`b` alone (lower-case) is a bit; `B` is a byte; `mb`/`MB`/`mB` are megabytes; `Mb` is megabits.

### 5.2 Time (dimension *time*; base = second)

| Symbol | Singular / Plural | Aliases | Seconds |
|---|---|---|---|
| `ns` | Nanosecond(s) | | 1e-9 |
| `µs` | Microsecond(s) | `μs`, `us` | 1e-6 |
| `ms` | Millisecond(s) | | 1e-3 |
| `s` | Second(s) | `sec`, `secs` | 1 |
| `min` | Minute(s) | `mins` | 60 |
| `hr` | Hour(s) | `h`, `hrs` | 3600 |
| `day` | Day(s) | `d` | 86400 |
| `wk` | Week(s) | `wks` | 604800 |
| `mo` | Month(s) | `mos` | 2629746 (= 365.2425 days / 12) |
| `yr` | Year(s) | `y`, `yrs` | 31556952 (= 365.2425 days) |
| `decade` | Decade(s) | | 10 years |
| `century` | Century / Centuries | | 100 years |

`1 month to hours` = 730.485, `1 year to days` = 365.2425.

### 5.3 Length (dimension *length*; base = meter)

| Symbol | Singular / Plural | Aliases | Meters |
|---|---|---|---|
| `nm` | Nanometer(s) | `nanometre(s)` | 1e-9 |
| `µm` | Micrometer(s) | `μm`, `um`, `micron(s)`, `micrometre(s)` | 1e-6 |
| `mm` | Millimeter(s) | `millimetre(s)` | 1e-3 |
| `cm` | Centimeter(s) | `centimetre(s)` | 1e-2 |
| `m` | Meter(s) | `metre(s)` | 1 |
| `km` | Kilometer(s) | `kilometre(s)` | 1000 |
| `in` | Inch / Inches | `inch` (see §3.3) | 0.0254 |
| `ft` | Foot / Feet | | 0.3048 |
| `yd` | Yard(s) | `yds` | 0.9144 |
| `mi` | Mile(s) | | 1609.344 |
| `nmi` | Nautical Mile(s) | `nauticalmile(s)` | 1852 |
| `ly` | Light Year(s) | `lightyear(s)` | 9460730472580800 |

### 5.4 Mass (dimension *mass*; base = gram)

| Symbol | Singular / Plural | Aliases | Grams |
|---|---|---|---|
| `mg` | Milligram(s) | | 1e-3 |
| `g` | Gram(s) | | 1 |
| `kg` | Kilogram(s) | `kilo`, `kilos` | 1000 |
| `t` | Tonne(s) | `mt` | 1e6 |
| `oz` | Ounce(s) | | 28.349523125 |
| `lb` | Pound(s) | `lbs` | 453.59237 |
| `st` | Stone / Stone | | 6350.29318 |
| `ton` | Ton(s) (US short) | | 907184.74 |

`pounds` is mass, not currency (use `gbp` or `£`).

### 5.5 Volume (dimension *volume*; base = liter). US customary.

| Symbol | Singular / Plural | Aliases | Liters |
|---|---|---|---|
| `mL` | Milliliter(s) | `ml`, `millilitre(s)` | 1e-3 |
| `L` | Liter(s) | `l`, `litre(s)` | 1 |
| `tsp` | Teaspoon(s) | | 0.00492892159375 |
| `tbsp` | Tablespoon(s) | | 0.01478676478125 |
| `floz` | Fluid Ounce(s) | `fluidounce(s)` | 0.0295735295625 |
| `cup` | Cup(s) | | 0.2365882365 |
| `pt` | Pint(s) | | 0.473176473 |
| `qt` | Quart(s) | | 0.946352946 |
| `gal` | Gallon(s) | | 3.785411784 |

Volume and length³ are distinct dimensions (no `m^3` ↔ liter conversion).

### 5.6 Temperature (dimension *temperature*; see §4)

| Symbol | Singular / Plural | Aliases |
|---|---|---|
| `°C` | Degree Celsius / Degrees Celsius | `c`, `celsius`, `centigrade`, `degC` |
| `°F` | Degree Fahrenheit / Degrees Fahrenheit | `f`, `fahrenheit`, `farenheit`, `degF` |
| `K` | Kelvin / Kelvin | `k`, `kelvin`, `kelvins` |

### 5.7 Angle (dimension *angle*; base = radian)

| Symbol | Singular / Plural | Aliases | Radians |
|---|---|---|---|
| `rad` | Radian(s) | | 1 |
| `deg` | Degree(s) | `°` | π/180 |

### 5.8 Currency (dimension *currency*)

Symbol is the upper-case ISO code. Codes match case-insensitively. Built-in codes
and names (singular / plural):

USD United States Dollar(s) · EUR Euro(s) · GBP British Pound(s) · JPY Japanese Yen / Japanese Yen ·
CAD Canadian Dollar(s) · AUD Australian Dollar(s) · NZD New Zealand Dollar(s) · CHF Swiss Franc(s) ·
CNY Chinese Yuan / Chinese Yuan · INR Indian Rupee(s) · MXN Mexican Peso(s) · BRL Brazilian Real / Brazilian Reais ·
KRW South Korean Won / South Korean Won · SEK Swedish Krona / Swedish Kronor · NOK Norwegian Krone / Norwegian Kroner ·
DKK Danish Krone / Danish Kroner · PLN Polish Zloty / Polish Zlotys · CZK Czech Koruna / Czech Korunas ·
HUF Hungarian Forint(s) · RUB Russian Ruble(s) · TRY Turkish Lira / Turkish Liras · ZAR South African Rand / South African Rand ·
SGD Singapore Dollar(s) · HKD Hong Kong Dollar(s) · THB Thai Baht / Thai Baht · PHP Philippine Peso(s) ·
IDR Indonesian Rupiah / Indonesian Rupiah · ILS Israeli Shekel(s) · AED UAE Dirham(s) · SAR Saudi Riyal(s) ·
BTC Bitcoin(s) · ETH Ether / Ether

Extra name aliases: `dollar(s)` → USD, `euro(s)` → EUR, `yen` → JPY, `bitcoin(s)` → BTC.

Any other code present in the loaded rate table is also a unit (3–5 letters,
case-insensitive); its singular and plural names are the upper-case code. Built-in
units win over rate-table codes on a name clash.

Conversion `a → b` multiplies by `rate[b] / rate[a]`. Operations within one currency
never need rates. Any operation needing a cross-currency conversion without both
rates → `MissingRate`.

## 6. Conversion (`to` / `as` / `in` / `->`)

`<expr> to <target>`; the target is one of:

**Unit target** — a level-2 expression (anything binding tighter than conversion)
that evaluates to a quantity with units; only its unit is used (its magnitude is
ignored; conventionally 1): `km`, `m/s`, `usd/hr`, `gb per day`.

* source has the same dimensions (per §4 combination; each dimension's unit is converted) → converted value
* source is dimensionless (or a string, coerced per §4) → the unit is attached: `0b1001 + 45 as bytes` = 54 Bytes
* otherwise → `UnitMismatch`
* a target that is dimensionless (`5 km to 3`) → `Syntax`

**Format target** — recognised only in target position, case-insensitive:

| Target | Effect on output |
|---|---|
| `binary` / `bin` | magnitude printed as `0b…` |
| `hex` / `hexadecimal` | `0x…`, upper-case digits |
| `octal` / `oct` | `0o…` |
| `base N` | N a decimal literal 2..=36 (else `Syntax`). `base 2/8/16` are identical to binary/octal/hex; `base 10` identical to `decimal`. Otherwise digits (upper-case) followed by ` (base N)`: `255 to base 12` → `193 (base 12)` |
| `decimal` / `dec` / `number` / `num` | default decimal formatting; a string becomes its number |
| `fraction` / `frac` | reduced `n/d` (§7.4) |
| `scientific` / `sci` | `d.ddde±x` form (§7.4) |
| `string` / `str` / `text` / `ascii` | number → string (below); a string stays itself |

Radix formats require an integer magnitude with |x| < 2^53 (`Math` otherwise);
negatives print as `-0xFF`. No zero padding: `5 to binary` → `0b101`, `255 to hex` → `0xFF`, `0 to hex` → `0x0`.
A format target keeps the value's unit: `255 bytes to hex` → `0xFF Bytes`.
The numeric `Value` is unchanged by a format target.

**Strings and formats**

* `<string> to binary|hex|octal|base 2/8/16`: the output is the per-byte encoding of the
  UTF-8 bytes — binary 8 digits per byte, hex 2 per byte, octal 3 per byte — with the
  usual prefix: `"a" to binary` → `0b01100001`, `"hi" to hex` → `0x6869`. Any length
  is allowed. `Value` is `Number` (the big-endian integer) when the string is ≤ 6 bytes,
  otherwise `Text` holding the output string.
* `<number> to string`: the value must be a dimensionless non-negative integer < 2^53
  (`UnitMismatch` if it has units, `Math` otherwise); its minimal big-endian bytes
  (at least one byte) must be valid UTF-8 (`Math` otherwise). `0x6869 as string` → `"hi"`,
  `1751477359 as string` → `"helo"`.

Conversions chain left to right: `1 mile to km to m`, `(1 + 1) to binary`,
`"a" to decimal to hex`.

## 7. Output formatting

### 7.1 Numbers

Let x be the magnitude (−0 is treated as 0).

1. x is an integer and |x| < 2^53 → all digits, no exponent (`1125899906842624`).
2. otherwise if 1e-9 ≤ |x| < 1e15 → rounded to 12 significant digits, plain decimal,
   trailing zeros (and a trailing `.`) removed: `0.1 + 0.2` → `0.3`, `1/3` →
   `0.333333333333`, `2/3` → `0.666666666667`.
3. otherwise scientific: mantissa rounded to 12 significant digits with trailing zeros
   removed, then `e`, then the exponent with a `-` if negative and no `+`: `1e21`,
   `1.5e-10`, `2^70` → `1.18059162072e21`.

If rounding in rule 2 yields an integer it prints as an integer (`0.9999999999999` → `1`).
No thousands separators.

**Currency rounding**: when the displayed unit is exactly one currency to the power 1
and |x| ≥ 1, the number is first rounded to 2 decimal places (half away from zero),
then formatted by the rules above (`13.80` → `13.8`). `Value` keeps full precision.

### 7.2 Automatic unit scaling

Applied to the final result only when **all** hold:

* the top-level expression (ignoring enclosing parentheses) is **not** a conversion;
* the result's unit is exactly one unit to the power 1;
* that unit is a member of one of the ladders below.

The result is converted to the largest unit of the same ladder for which |magnitude| ≥ 1;
if none qualifies, the smallest unit of the ladder. Zero stays in its unit.

| Ladder | Units, small → large |
|---|---|
| bytes | B, KB, MB, GB, TB, PB, EB, ZB, YB |
| bits | bit, Kbit, Mbit, Gbit, Tbit, Pbit, Ebit, Zbit, Ybit |
| time | ns, µs, ms, s, min, hr, day, yr |
| metric length | nm, µm, mm, m, km |
| imperial length | in, ft, mi |
| metric mass | mg, g, kg, t |
| imperial mass | oz, lb |
| metric volume | mL, L |

Units not in a ladder (cm, yd, wk, mo, cup, temperatures, currencies, angles, …) are never rescaled.
`1024 gb` → `1 Terabyte`; `90 minutes` → `1.5 Hours`; `24 inches` → `2 Feet`;
`500 mb * 4` → `1.953125 Gigabytes`; `45 hours to minutes` → `2700 Minutes` (explicit);
`150 cm` → `150 Centimeters`; `0.5 hours` → `30 Minutes`; `1 gb + 1 mb` → `1.0009765625 Gigabytes`.

### 7.3 Units in output

* Dimensionless: just the number.
* Exactly one unit, power 1 (**name form**): `<number> <Name>` using the singular name
  when the *formatted number text* is exactly `1`, else the plural: `1 Terabyte`,
  `2700 Minutes`, `13.8 Euros`, `0.5 Meters`, `-1 Meters`, `15.5555555556 Degrees Celsius`.
  `Value.unit` still holds the symbol (`TB`, `min`, `EUR`, `°C`).
* Anything else (**symbol form**): `<number> <unit-string>`, where the unit-string is:
  numerator factors (positive powers) joined by `*`, each `sym` or `sym^p`; then, if
  there are negative-power factors, `/` followed by those factors written with positive
  powers, joined by `*`, and wrapped in parentheses when there are two or more. With no
  numerator factors the string starts with `1/`. Factor order is order of first appearance.
  Examples: `11.25 GB/hr`, `15 USD/hr`, `4 m^2`, `9.8 m/s^2`, `6 kg*m/s^2`,
  `2 m/(s*kg)`, `0.5 1/hr`, `3 1/s^2`.
  `Value.unit` is this same unit-string.

### 7.4 Format targets

* Radix: prefix + digits (+ unit in name/symbol form): `0b110110 Bytes`.
* `fraction`: the magnitude is approximated by continued fractions to the fraction
  `n/d` with the smallest `d ≤ 1_000_000` such that |x − n/d| ≤ 1e-12·max(1,|x|);
  none → `Math`. Printed `n/d` in lowest terms, sign on the numerator; an integer prints
  without `/1`. Improper fractions stay improper: `20/40 as fraction` → `1/2`,
  `1.5 as fraction` → `3/2`, `0.75 to fraction` → `3/4`, `4/2 as fraction` → `2`,
  `-0.25 as fraction` → `-1/4`. Units follow, plural unless the text is exactly `1`.
* `scientific`: mantissa (1 ≤ |m| < 10, 12 significant digits, trailing zeros removed)
  `e` exponent: `12345 to scientific` → `1.2345e4`, `0.00012 to sci` → `1.2e-4`, `0` → `0e0`.
* Strings print wrapped in double quotes, content verbatim: `"hi"`.

## 8. Interpretation string

A canonical rendering of the parsed expression, built recursively:

| Node | Rendering |
|---|---|
| decimal literal | §7.1 formatting of its value (`1_000` → `1000`, `1.50` → `1.5`, `.5` → `0.5`) |
| radix literal | normalized in its own base: `0x1f` → `0x1F`, `0B101` → `0b101`, `0o17` → `0o17` |
| string | `"content"` (always double quotes) |
| constant | lower-case: `pi`, `e`, `tau` |
| **number literal directly juxtaposed with a unit identifier or currency symbol** (`45 gb`, `$45`, `45$`) | `<literal> <Name>` — unit in **name form**, singular iff the literal renders exactly as `1`: `45 Gigabytes`, `1 Month`, `15 United States Dollars`, `0x10 Bytes`. A literal negated with unary `-` keeps name form: `-5 km` → `-5 Kilometers` |
| unit anywhere else | its symbol: `km`, `hr`, `EUR` |
| other juxtaposition | `<a> * <b>` (`2 pi` → `2 * pi`, `2(3)` → `2 * (3)`) |
| function call | name with first letter upper-cased, rest lower-case; args joined by `, `: `Sqrt(4)`, `Max(1, 2)`, `Log10(100)`, `Atan2(1, 1)`, `Frombase("ff", 16)` |
| binary operators | `<a> <op> <b>` with single spaces, for `+ - * / % & \| << >>`; `**` and `^` render as `<a>^<b>` (no spaces); `per` → ` / `; `of` → ` * `; `mod` → ` mod `; `xor` → ` xor ` |
| unary | `-<a>`, `+<a>`, `~<a>` |
| postfix | `<a>!`, `<a>%` |
| parentheses | preserved wherever written: `(<a>)` |
| conversion | `(<left>) <kw> <target>`: the left side is wrapped in parentheses unless it already is a parenthesised group. `<kw>` is `to`, `as` or `in` as written (lower-cased); `->` renders `to`. |
| conversion target | unit target: the target's unit-string in symbol form (§7.3) — `EUR`, `min`, `km/hr`, `°C`; format target: `binary`, `hex`, `octal`, `decimal`, `fraction`, `scientific`, `string`, `base N` |

Examples (input → interpretation → output):

| Input | Interpretation | Output |
|---|---|---|
| `1+1` | `1 + 1` | `2` |
| `sqrt(4)+24` | `Sqrt(4) + 24` | `26` |
| `45 USD to EUR` (EUR rate 0.92) | `(45 United States Dollars) to EUR` | `41.4 Euros` |
| `100 gb to kilobytes` | `(100 Gigabytes) to KB` | `104857600 Kilobytes` |
| `1024gb` | `1024 Gigabytes` | `1 Terabyte` |
| `45 gigabytes / 4 hours` | `45 Gigabytes / 4 Hours` | `11.25 GB/hr` |
| `45 hours to minutes` | `(45 Hours) to min` | `2700 Minutes` |
| `1 month to hours` | `(1 Month) to hr` | `730.485 Hours` |
| `60 f to c` | `(60 Degrees Fahrenheit) to °C` | `15.5555555556 Degrees Celsius` |
| `"a" to binary` | `("a") to binary` | `0b01100001` |
| `0x123 as string` | `(0x123) as string` | `"` + U+0001 + `#"` |
| `0b1001 + 45 as bytes` | `(0b1001 + 45) as B` | `54 Bytes` |
| `(45 usd + 25 eur) as eur` (EUR 0.92) | `(45 United States Dollars + 25 Euros) as EUR` | `66.4 Euros` |
| `45 usd / 3 hours` | `45 United States Dollars / 3 Hours` | `15 USD/hr` |
| `20/40 as fraction` | `(20 / 40) as fraction` | `1/2` |
| `5 km/h` | `5 Kilometers / hr` | `5 km/hr` |
| `2 pi` | `2 * pi` | `6.28318530718` |
| `1 mile to km to m` | `((1 Mile) to km) to m` | `1609.344 Meters` |

## 9. Clarifications

Readings adopted where the sections above were not explicit:

* Whitespace is allowed between a function name and `(`: `sqrt (4)` is a call.
* Nesting (parentheses, calls, prefix operators, `^` exponents) deeper than 128 levels is a `Syntax` error. Left-associative chains are unbounded.
* An unknown name in conversion-target position (`5 km to foo`) is `UnknownIdentifier`.
* A decimal literal too large for an f64 (`1e400`) is a `Math` error.
* A call with no arguments (`sqrt()`) is `InvalidArguments`. Arity is checked before arguments are evaluated.
* A non-integer exponent on a quantity with units is `UnitMismatch`.
* `base N` in the interpretation is rendered as written (`base 16`, not `hex`); aliases of functions likewise (`Mean(2, 4)`).
* `base N` output with a unit: digits, suffix, unit — `193 (base 12) Bytes`. Negatives: `-101 (base 3)`.
* The singular name is used only when the number text is exactly `1`; `0x1`, `1e0` take the plural.
* A format target stays in effect across a later unit target: `255 to hex to bytes` → `0xFF Bytes`. Between two format targets the last wins.
* Currency rounding applies to default decimal output only.
* `fraction` considers semiconvergents as well as convergents, so `pi as fraction` succeeds.
* A radix literal ends at its last valid digit; following letters are an identifier (`0b101kb` = 5 KB).
* `set_rates` ignores non-finite and non-positive rates.
* Auto-scaling picks ladder units by exact rational factors, so `12 inches` → `1 Foot` and `16 oz` → `1 Pound`; `32 f to c` is exactly `0`.
* `in` followed by `(` is a conversion (`5 in (cm)` = 5 cm); `2^-2^2` is `2^(-(2^2))`.
