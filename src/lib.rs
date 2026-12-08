#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-3.0-or-later
//! Physical unit conversion — GNU units-inspired dimensional analysis.
//!
//! Every [`Unit`] maps to a base SI-ish quantity through affine
//! transforms (`to_base`/`from_base`), so derived dimensions like
//! speed and pressure are handled uniformly. Temperature is the only
//! affine (offset) dimension.

use std::fmt;

/// Physical dimension a unit belongs to. Conversions are only legal
/// within the same dimension.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Dimension {
    Length,
    Mass,
    Temperature,
    Data,
    Time,
    Speed,
    Pressure,
    Energy,
    Angle,
}

impl Dimension {
    /// Human-readable dimension name.
    pub fn name(self) -> &'static str {
        match self {
            Dimension::Length => "length",
            Dimension::Mass => "mass",
            Dimension::Temperature => "temperature",
            Dimension::Data => "data",
            Dimension::Time => "time",
            Dimension::Speed => "speed",
            Dimension::Pressure => "pressure",
            Dimension::Energy => "energy",
            Dimension::Angle => "angle",
        }
    }
}

/// A named unit with affine conversion to its dimension's base.
#[derive(Debug, Clone, Copy)]
pub struct Unit {
    /// Canonical name.
    pub name: &'static str,
    /// Alternate spellings (already lowercase, no trailing 's').
    pub aliases: &'static [&'static str],
    /// Dimension this unit measures.
    pub dimension: Dimension,
    /// Convert a value in this unit to the dimension base unit.
    pub to_base: fn(f64) -> f64,
    /// Convert a value in the dimension base unit to this unit.
    pub from_base: fn(f64) -> f64,
}

/// Conversion error.
#[derive(Debug, Clone, PartialEq)]
pub enum UnitError {
    /// Unit name not found in the table.
    UnknownUnit(String),
    /// Units belong to different dimensions.
    Incompatible { from: Dimension, to: Dimension },
    /// Input value failed to parse as f64.
    BadValue(String),
}

impl fmt::Display for UnitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            UnitError::UnknownUnit(u) => write!(f, "unknown unit: {u}"),
            UnitError::Incompatible { from, to } => {
                write!(f, "cannot convert {} to {}", from.name(), to.name())
            }
            UnitError::BadValue(v) => write!(f, "bad numeric value: {v}"),
        }
    }
}
impl std::error::Error for UnitError {}

fn build_units() -> Vec<Unit> {
    let mut v: Vec<Unit> = Vec::new();
    macro_rules! add {
        ($name:literal, [$($alias:literal),*], $dim:ident, $to:expr, $from:expr) => {
            v.push(Unit {
                name: $name,
                aliases: &[$($alias),*],
                dimension: Dimension::$dim,
                to_base: $to,
                from_base: $from,
            })
        };
    }
    // --- length (base: metre) ---
    add!(
        "m",
        ["meter", "meters", "metre", "metres"],
        Length,
        |x| x,
        |x| x
    );
    add!(
        "km",
        ["kilometer", "kilometers", "kilometre", "kilometres"],
        Length,
        |x| x * 1000.0,
        |x| x / 1000.0
    );
    add!(
        "cm",
        ["centimeter", "centimeters", "centimetre", "centimetres"],
        Length,
        |x| x * 0.01,
        |x| x * 100.0
    );
    add!(
        "mm",
        ["millimeter", "millimeters", "millimetre", "millimetres"],
        Length,
        |x| x * 0.001,
        |x| x * 1000.0
    );
    add!(
        "um",
        [
            "micrometer",
            "micrometers",
            "micrometre",
            "micrometres",
            "micron"
        ],
        Length,
        |x| x * 1e-6,
        |x| x * 1e6
    );
    add!(
        "nm",
        ["nanometer", "nanometers", "nanometre", "nanometres"],
        Length,
        |x| x * 1e-9,
        |x| x * 1e9
    );
    add!(
        "in",
        ["inch", "inches", "\""],
        Length,
        |x| x * 0.0254,
        |x| x / 0.0254
    );
    add!("ft", ["foot", "feet", "'"], Length, |x| x * 0.3048, |x| x
        / 0.3048);
    add!("yd", ["yard", "yards"], Length, |x| x * 0.9144, |x| x
        / 0.9144);
    add!("mi", ["mile", "miles"], Length, |x| x * 1609.344, |x| x
        / 1609.344);
    add!(
        "nmi",
        ["nauticalmile", "nauticalmiles", "nmile"],
        Length,
        |x| x * 1852.0,
        |x| x / 1852.0
    );
    // --- mass (base: kilogram) ---
    add!("kg", ["kilogram", "kilograms"], Mass, |x| x, |x| x);
    add!("g", ["gram", "grams"], Mass, |x| x * 0.001, |x| x * 1000.0);
    add!("mg", ["milligram", "milligrams"], Mass, |x| x * 1e-6, |x| x
        * 1e6);
    add!(
        "ug",
        ["microgram", "micrograms", "mcg"],
        Mass,
        |x| x * 1e-9,
        |x| x * 1e9
    );
    add!(
        "lb",
        ["pound", "pounds", "lbs"],
        Mass,
        |x| x * 0.45359237,
        |x| x / 0.45359237
    );
    add!(
        "oz",
        ["ounce", "ounces"],
        Mass,
        |x| x * 0.028349523125,
        |x| x / 0.028349523125
    );
    add!(
        "tonne",
        ["tonnes", "metricton", "metrictons"],
        Mass,
        |x| x * 1000.0,
        |x| x / 1000.0
    );
    add!("stone", ["stones"], Mass, |x| x * 6.35029318, |x| x
        / 6.35029318);
    add!("ct", ["carat", "carats"], Mass, |x| x * 0.0002, |x| x
        / 0.0002);
    // --- temperature (base: kelvin) — affine ---
    add!("K", ["kelvin", "kelvins"], Temperature, |x| x, |x| x);
    add!(
        "C",
        [
            "celsius",
            "centigrade",
            "degc",
            "degrees celsius",
            "\u{2103}"
        ],
        Temperature,
        |x| x + 273.15,
        |x| x - 273.15
    );
    add!(
        "F",
        ["fahrenheit", "degf", "degrees fahrenheit", "\u{2109}"],
        Temperature,
        |x| (x - 32.0) * 5.0 / 9.0 + 273.15,
        |x| (x - 273.15) * 9.0 / 5.0 + 32.0
    );
    add!(
        "R",
        ["rankine", "rankines"],
        Temperature,
        |x| x * 5.0 / 9.0,
        |x| x * 9.0 / 5.0
    );
    // --- data (base: byte) ---
    add!("B", ["byte", "bytes"], Data, |x| x, |x| x);
    add!("bit", ["bits"], Data, |x| x / 8.0, |x| x * 8.0);
    add!("kB", ["kilobyte", "kilobytes"], Data, |x| x * 1e3, |x| x
        / 1e3);
    add!(
        "KiB",
        ["kibibyte", "kibibytes"],
        Data,
        |x| x * 1024.0,
        |x| x / 1024.0
    );
    add!("MB", ["megabyte", "megabytes"], Data, |x| x * 1e6, |x| x
        / 1e6);
    add!(
        "MiB",
        ["mebibyte", "mebibytes"],
        Data,
        |x| x * 1048576.0,
        |x| x / 1048576.0
    );
    add!("GB", ["gigabyte", "gigabytes"], Data, |x| x * 1e9, |x| x
        / 1e9);
    add!(
        "GiB",
        ["gibibyte", "gibibytes"],
        Data,
        |x| x * 1073741824.0,
        |x| x / 1073741824.0
    );
    add!("TB", ["terabyte", "terabytes"], Data, |x| x * 1e12, |x| x
        / 1e12);
    add!(
        "TiB",
        ["tebibyte", "tebibytes"],
        Data,
        |x| x * 1099511627776.0,
        |x| x / 1099511627776.0
    );
    add!("PB", ["petabyte", "petabytes"], Data, |x| x * 1e15, |x| x
        / 1e15);
    add!(
        "PiB",
        ["pebibyte", "pebibytes"],
        Data,
        |x| x * 1125899906842624.0,
        |x| x / 1125899906842624.0
    );
    // --- time (base: second) ---
    add!(
        "s",
        ["sec", "secs", "second", "seconds"],
        Time,
        |x| x,
        |x| x
    );
    add!(
        "ms",
        ["millisecond", "milliseconds"],
        Time,
        |x| x * 1e-3,
        |x| x * 1e3
    );
    add!(
        "us",
        ["microsecond", "microseconds", "usec"],
        Time,
        |x| x * 1e-6,
        |x| x * 1e6
    );
    add!(
        "ns",
        ["nanosecond", "nanoseconds"],
        Time,
        |x| x * 1e-9,
        |x| x * 1e9
    );
    add!("min", ["minute", "minutes"], Time, |x| x * 60.0, |x| x
        / 60.0);
    add!(
        "h",
        ["hr", "hrs", "hour", "hours"],
        Time,
        |x| x * 3600.0,
        |x| x / 3600.0
    );
    add!("d", ["day", "days"], Time, |x| x * 86400.0, |x| x / 86400.0);
    add!("wk", ["week", "weeks"], Time, |x| x * 604800.0, |x| x
        / 604800.0);
    add!("mo", ["month", "months"], Time, |x| x * 2629800.0, |x| x
        / 2629800.0);
    add!(
        "y",
        ["yr", "yrs", "year", "years"],
        Time,
        |x| x * 31557600.0,
        |x| x / 31557600.0
    );
    // --- speed (base: m/s) ---
    add!(
        "m/s",
        ["mps", "meters per second", "metres per second"],
        Speed,
        |x| x,
        |x| x
    );
    add!(
        "km/h",
        ["kmh", "kph", "kilometers per hour", "kilometres per hour"],
        Speed,
        |x| x * 1000.0 / 3600.0,
        |x| x * 3600.0 / 1000.0
    );
    add!(
        "mph",
        ["miles per hour"],
        Speed,
        |x| x * 1609.344 / 3600.0,
        |x| x * 3600.0 / 1609.344
    );
    add!(
        "kn",
        ["knot", "knots", "kt"],
        Speed,
        |x| x * 1852.0 / 3600.0,
        |x| x * 3600.0 / 1852.0
    );
    add!(
        "ft/s",
        ["fps", "feet per second"],
        Speed,
        |x| x * 0.3048,
        |x| x / 0.3048
    );
    // --- pressure (base: pascal) ---
    add!("Pa", ["pascal", "pascals"], Pressure, |x| x, |x| x);
    add!(
        "kPa",
        ["kilopascal", "kilopascals"],
        Pressure,
        |x| x * 1e3,
        |x| x / 1e3
    );
    add!(
        "MPa",
        ["megapascal", "megapascals"],
        Pressure,
        |x| x * 1e6,
        |x| x / 1e6
    );
    add!("bar", ["bars"], Pressure, |x| x * 1e5, |x| x / 1e5);
    add!(
        "mbar",
        ["millibar", "millibars"],
        Pressure,
        |x| x * 100.0,
        |x| x / 100.0
    );
    add!(
        "psi",
        ["psia", "psig"],
        Pressure,
        |x| x * 6894.757293,
        |x| x / 6894.757293
    );
    add!(
        "atm",
        ["atmosphere", "atmospheres"],
        Pressure,
        |x| x * 101325.0,
        |x| x / 101325.0
    );
    add!(
        "mmHg",
        ["torr", "millimeter of mercury", "millimetres of mercury"],
        Pressure,
        |x| x * 133.322387415,
        |x| x / 133.322387415
    );
    add!(
        "inHg",
        ["inches of mercury"],
        Pressure,
        |x| x * 3386.389,
        |x| x / 3386.389
    );
    // --- energy (base: joule) ---
    add!("J", ["joule", "joules"], Energy, |x| x, |x| x);
    add!(
        "kJ",
        ["kilojoule", "kilojoules"],
        Energy,
        |x| x * 1e3,
        |x| x / 1e3
    );
    add!(
        "MJ",
        ["megajoule", "megajoules"],
        Energy,
        |x| x * 1e6,
        |x| x / 1e6
    );
    add!("cal", ["calorie", "calories"], Energy, |x| x * 4.184, |x| x
        / 4.184);
    add!(
        "kcal",
        ["kilocalorie", "kilocalories"],
        Energy,
        |x| x * 4184.0,
        |x| x / 4184.0
    );
    add!(
        "Wh",
        ["watt hour", "watt hours", "watthour"],
        Energy,
        |x| x * 3600.0,
        |x| x / 3600.0
    );
    add!(
        "kWh",
        ["kilowatt hour", "kilowatt hours", "kilowatthour"],
        Energy,
        |x| x * 3.6e6,
        |x| x / 3.6e6
    );
    add!(
        "BTU",
        ["btu", "btus", "british thermal unit"],
        Energy,
        |x| x * 1055.05585262,
        |x| x / 1055.05585262
    );
    add!(
        "eV",
        ["electronvolt", "electronvolts"],
        Energy,
        |x| x * 1.602176634e-19,
        |x| x / 1.602176634e-19
    );
    // --- angle (base: radian) ---
    add!("rad", ["radian", "radians"], Angle, |x| x, |x| x);
    add!(
        "deg",
        ["degree", "degrees", "°"],
        Angle,
        |x| x * std::f64::consts::PI / 180.0,
        |x| x * 180.0 / std::f64::consts::PI
    );
    add!(
        "grad",
        ["gon", "gons"],
        Angle,
        |x| x * std::f64::consts::PI / 200.0,
        |x| x * 200.0 / std::f64::consts::PI
    );
    add!(
        "turn",
        ["revolution", "revolutions", "rev"],
        Angle,
        |x| x * std::f64::consts::TAU,
        |x| x / std::f64::consts::TAU
    );
    v
}

/// All registered units (built once, read-only afterwards).
pub fn units() -> &'static [Unit] {
    static CACHE: std::sync::OnceLock<Vec<Unit>> = std::sync::OnceLock::new();
    CACHE.get_or_init(build_units)
}

/// Normalize a unit spelling for lookup: lowercase, collapse spaces,
/// strip a trailing plural 's' when the base isn't already plural-only.
fn normalize(name: &str) -> String {
    let mut s = name.trim().to_lowercase();
    s = s.replace("°c", "c").replace("°f", "f");
    // "meters per second" style phrases keep spaces; collapse runs.
    while s.contains("  ") {
        s = s.replace("  ", " ");
    }
    // strip trailing 's' for simple words (not "ms","us","ns","Pa","B","R","K")
    let short = ["ms", "us", "ns", "pa", "b", "r", "k", "kn", "oz", "ct"];
    if s.len() > 2 && s.ends_with('s') && !short.contains(&s.as_str()) {
        s.pop();
    }
    s
}

/// Look up a unit by canonical name or alias.
pub fn lookup(name: &str) -> Result<&'static Unit, UnitError> {
    let want = normalize(name);
    for u in units() {
        if normalize(u.name) == want || u.aliases.iter().any(|a| normalize(a) == want) {
            return Ok(u);
        }
    }
    Err(UnitError::UnknownUnit(name.to_string()))
}

/// Convert `value` from unit `from` to unit `to`.
pub fn convert(value: f64, from: &str, to: &str) -> Result<f64, UnitError> {
    let f = lookup(from)?;
    let t = lookup(to)?;
    if f.dimension != t.dimension {
        return Err(UnitError::Incompatible {
            from: f.dimension,
            to: t.dimension,
        });
    }
    Ok((t.from_base)((f.to_base)(value)))
}

/// Parse a `<number> <unit...>` quantity string like "5 km" or "100 F".
/// Returns (value, unit-name-with-spaces).
pub fn parse_quantity(s: &str) -> Result<(f64, String), UnitError> {
    let s = s.trim();
    let mut split = s.len();
    for (i, c) in s.char_indices() {
        if c.is_whitespace() {
            split = i;
            break;
        }
    }
    if split == s.len() {
        return Err(UnitError::BadValue(s.to_string()));
    }
    let v: f64 = s[..split]
        .parse()
        .map_err(|_| UnitError::BadValue(s[..split].to_string()))?;
    Ok((v, s[split..].trim().to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn length_km_to_mi_aaa() {
        let v = convert(1.0, "km", "mi").unwrap();
        assert!((v - 0.621371).abs() < 1e-4);
    }

    #[test]
    fn temperature_freezing_aaa() {
        let f = convert(0.0, "C", "F").unwrap();
        assert!((f - 32.0).abs() < 1e-9);
        let k = convert(100.0, "C", "K").unwrap();
        assert!((k - 373.15).abs() < 1e-9);
    }

    #[test]
    fn data_iec_vs_si_aaa() {
        // 1 GiB = 1.073741824 GB
        let gb = convert(1.0, "GiB", "GB").unwrap();
        assert!((gb - 1.073741824).abs() < 1e-9);
        let mib = convert(1.0, "MB", "MiB").unwrap();
        assert!((mib - 0.953674316).abs() < 1e-6);
    }

    #[test]
    fn incompatible_rejected_aaa() {
        assert!(matches!(
            convert(1.0, "km", "kg"),
            Err(UnitError::Incompatible { .. })
        ));
    }

    #[test]
    fn aliases_and_plural_aaa() {
        assert_eq!(lookup("Miles").unwrap().name, "mi");
        assert_eq!(lookup("kilometres").unwrap().name, "km");
        assert_eq!(lookup("celsius").unwrap().name, "C");
        assert_eq!(lookup("watthour").unwrap().name, "Wh");
    }

    #[test]
    fn pressure_psi_atm_aaa() {
        let atm = convert(14.6959, "psi", "atm").unwrap();
        assert!((atm - 1.0).abs() < 0.001);
    }

    #[test]
    fn energy_kwh_joule_aaa() {
        let j = convert(1.0, "kWh", "J").unwrap();
        assert!((j - 3.6e6).abs() < 1.0);
    }

    #[test]
    fn speed_kmh_mps_aaa() {
        let mps = convert(100.0, "km/h", "m/s").unwrap();
        assert!((mps - 27.7778).abs() < 0.001);
    }
}
