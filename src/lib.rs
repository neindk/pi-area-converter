//! Core conversion logic for the PI Area Converter application.
//!
//! Conversions follow the Nepal standard customary land-measurement table
//! (see <https://en.wikipedia.org/wiki/Nepalese_customary_units_of_measurement>):
//!
//! - 1 Ropani = 16 Ana = 64 Paisa = 256 Dam = 5,476 sq ft = 508.73704704 m²
//! - 1 Bigha = 20 Kattha = 400 Dhur = 8,000 Durkhi (Dhurki)
//!   = 72,900 sq ft = 6,772.631616 m²
//! - 1 Kattha = 20 Dhur = 3,645 sq ft = 338.6315808 m²
//! - 1 Dhur = 20 Durkhi = 182.25 sq ft = 16.93157904 m²
//! - 1 Durkhi = 1/20 Dhur = 9.1125 sq ft = 0.846578952 m²

/// Square metres in one Ropani (1 Ropani = 16 Ana = 64 Paisa = 256 Dam = 5,476 sq ft).
pub const ROPANI_TO_SQ_METER: f64 = 508.737_047_04;

/// Square metres in one Bigha (1 Bigha = 20 Kattha = 400 Dhur = 8,000 Durkhi = 72,900 sq ft).
pub const BIGHA_TO_SQ_METER: f64 = 6_772.631_616;

/// Square metres in one square foot (exact international definition).
pub const SQ_FOOT_TO_SQ_METER: f64 = 0.092_903_04;

/// Square feet in one square metre (1 / 0.09290304).
pub const SQ_METER_TO_SQFT: f64 = 10.763_910_416_709_722;

/// Tsubo in one square metre (1 Tsubo = 3.30579 m²).
pub const SQ_METER_TO_TSUBO: f64 = 0.3025;

/// The two Nepalese land-measurement systems supported by the converter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum UnitSystem {
    /// Ropani, Ana, Paisa, Dam.
    #[default]
    Ropani,
    /// Bigha, Kattha, Dhur, Durkhi.
    Bigha,
}

impl UnitSystem {
    /// Both systems, in display order.
    pub const ALL: [UnitSystem; 2] = [UnitSystem::Ropani, UnitSystem::Bigha];

    /// The other system, used by the keyboard toggle shortcut.
    pub const fn toggle(self) -> Self {
        match self {
            UnitSystem::Ropani => UnitSystem::Bigha,
            UnitSystem::Bigha => UnitSystem::Ropani,
        }
    }

    /// Name of the system, as shown on the radio button.
    pub const fn name(self) -> &'static str {
        match self {
            UnitSystem::Ropani => "Ropani",
            UnitSystem::Bigha => "Bigha",
        }
    }

    /// Labels for the four input fields, from largest to smallest unit.
    pub const fn input_labels(self) -> [&'static str; 4] {
        match self {
            UnitSystem::Ropani => ["Ropani", "Ana", "Paisa", "Dam"],
            UnitSystem::Bigha => ["Bigha", "Kattha", "Dhur", "Durkhi"],
        }
    }

    /// Converts four unit values into square metres.
    ///
    /// Ropani system: 1 Ropani = 16 Ana = 64 Paisa = 256 Dam.
    /// Bigha system: 1 Bigha = 20 Kattha = 400 Dhur = 8,000 Durkhi.
    pub fn square_meters(self, values: [f64; 4]) -> f64 {
        let [v0, v1, v2, v3] = values;
        match self {
            UnitSystem::Ropani => {
                v0 * ROPANI_TO_SQ_METER
                    + (v1 / 16.0 * ROPANI_TO_SQ_METER)
                    + (v2 / 64.0 * ROPANI_TO_SQ_METER)
                    + (v3 / 256.0 * ROPANI_TO_SQ_METER)
            }
            UnitSystem::Bigha => {
                v0 * BIGHA_TO_SQ_METER
                    + (v1 / 20.0 * BIGHA_TO_SQ_METER)
                    + (v2 / 400.0 * BIGHA_TO_SQ_METER)
                    + (v3 / 8_000.0 * BIGHA_TO_SQ_METER)
            }
        }
    }
}

/// Converted area values shown in the three output columns.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Conversion {
    /// Square metres (`M²`), unrounded; format with [`format_number`].
    pub square_meters: f64,
    /// Square feet (`Ft²`), rounded to two decimals.
    pub square_feet: f64,
    /// Tsubo, rounded to two decimals.
    pub tsubo: f64,
}

/// Converts four unit values in the selected system to all output units.
pub fn convert(system: UnitSystem, values: [f64; 4]) -> Conversion {
    let square_meters = system.square_meters(values);
    Conversion {
        square_meters,
        square_feet: round2(square_meters * SQ_METER_TO_SQFT),
        tsubo: round2(square_meters * SQ_METER_TO_TSUBO),
    }
}

/// Parses text from an input box using the same rules as the original app:
/// invariant-culture numbers (optional thousands separators, leading/trailing
/// whitespace, decimal point, sign, exponent). Anything invalid counts as `0`.
pub fn parse_input(text: &str) -> f64 {
    let cleaned: String = text.trim().chars().filter(|&c| c != ',').collect();
    match cleaned.parse::<f64>() {
        Ok(value) if value.is_finite() => value,
        _ => 0.0,
    }
}

/// Keeps characters allowed in a numeric input field: digits, thousands
/// separators, an optional leading minus sign, and a single decimal point.
/// Letters (including exponent markers), spaces and other characters are
/// dropped so non-numeric text cannot be entered.
pub fn sanitize_numeric_input(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut has_decimal = false;
    for ch in text.chars() {
        match ch {
            '0'..='9' | ',' => out.push(ch),
            '-' if out.is_empty() => out.push(ch),
            '.' if !has_decimal => {
                has_decimal = true;
                out.push(ch);
            }
            _ => {}
        }
    }
    out
}

/// Returns the part of `incoming` that can be appended to `current` without
/// introducing invalid characters, a second decimal point or a misplaced sign.
pub fn filter_numeric_input(current: &str, incoming: &str) -> String {
    let base = sanitize_numeric_input(current);
    let combined = sanitize_numeric_input(&format!("{current}{incoming}"));
    combined.strip_prefix(&base).unwrap_or("").to_owned()
}

/// Rounds to two decimal places using banker's rounding, matching
/// `Math.Round(value, 2)` from .NET.
pub fn round2(value: f64) -> f64 {
    (value * 100.0).round_ties_even() / 100.0
}

/// Formats a number the way the original app's `{value:n}` did: two decimal
/// places with `,` thousands separators (for example `1,234.56`).
pub fn format_number(value: f64) -> String {
    let value = if value.is_finite() { value } else { 0.0 };
    let rounded = round2(value);
    let magnitude = format!("{:.2}", rounded.abs());
    let (integer_part, fraction_part) = magnitude
        .split_once('.')
        .expect("formatting with two decimals always produces a decimal point");

    let mut out = String::new();
    if rounded < 0.0 {
        out.push('-');
    }

    let first_group = integer_part.len() % 3;
    if first_group > 0 {
        out.push_str(&integer_part[..first_group]);
    }
    for (index, chunk) in integer_part.as_bytes()[first_group..].chunks(3).enumerate() {
        if first_group > 0 || index > 0 {
            out.push(',');
        }
        out.push_str(std::str::from_utf8(chunk).expect("digits are valid UTF-8"));
    }

    out.push('.');
    out.push_str(fraction_part);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() < 1e-9,
            "expected {expected}, got {actual}"
        );
    }

    #[test]
    fn standard_constants_match_square_feet() {
        approx(ROPANI_TO_SQ_METER, 5_476.0 * SQ_FOOT_TO_SQ_METER);
        approx(BIGHA_TO_SQ_METER, 72_900.0 * SQ_FOOT_TO_SQ_METER);
        approx(SQ_METER_TO_SQFT, 1.0 / SQ_FOOT_TO_SQ_METER);
        approx(ROPANI_TO_SQ_METER, 508.737_047_04);
        approx(BIGHA_TO_SQ_METER, 6_772.631_616);
    }

    #[test]
    fn ropani_system_converts() {
        // 1 Ropani = 508.73704704 m² (5,476 sq ft).
        approx(
            UnitSystem::Ropani.square_meters([1.0, 0.0, 0.0, 0.0]),
            ROPANI_TO_SQ_METER,
        );
        // 16 Ana = 1 Ropani.
        approx(
            UnitSystem::Ropani.square_meters([0.0, 16.0, 0.0, 0.0]),
            ROPANI_TO_SQ_METER,
        );
        // 64 Paisa = 1 Ropani.
        approx(
            UnitSystem::Ropani.square_meters([0.0, 0.0, 64.0, 0.0]),
            ROPANI_TO_SQ_METER,
        );
        // 256 Dam = 1 Ropani.
        approx(
            UnitSystem::Ropani.square_meters([0.0, 0.0, 0.0, 256.0]),
            ROPANI_TO_SQ_METER,
        );
        // Individual units.
        approx(
            UnitSystem::Ropani.square_meters([0.0, 1.0, 0.0, 0.0]),
            31.796_065_44,
        );
        approx(
            UnitSystem::Ropani.square_meters([0.0, 0.0, 1.0, 0.0]),
            7.949_016_36,
        );
        approx(
            UnitSystem::Ropani.square_meters([0.0, 0.0, 0.0, 1.0]),
            1.987_254_09,
        );
        // Mixed units: 2 Ropani + 8 Ana + 2 Paisa + 1 Dam.
        let expected = 2.0 * ROPANI_TO_SQ_METER
            + (8.0 / 16.0) * ROPANI_TO_SQ_METER
            + (2.0 / 64.0) * ROPANI_TO_SQ_METER
            + (1.0 / 256.0) * ROPANI_TO_SQ_METER;
        approx(
            UnitSystem::Ropani.square_meters([2.0, 8.0, 2.0, 1.0]),
            expected,
        );
    }

    #[test]
    fn bigha_system_converts() {
        // 1 Bigha = 6,772.631616 m² (72,900 sq ft).
        approx(
            UnitSystem::Bigha.square_meters([1.0, 0.0, 0.0, 0.0]),
            BIGHA_TO_SQ_METER,
        );
        // 20 Kattha = 1 Bigha.
        approx(
            UnitSystem::Bigha.square_meters([0.0, 20.0, 0.0, 0.0]),
            BIGHA_TO_SQ_METER,
        );
        // 400 Dhur = 1 Bigha (1 Dhur = 16.93157904 m²).
        approx(
            UnitSystem::Bigha.square_meters([0.0, 0.0, 400.0, 0.0]),
            BIGHA_TO_SQ_METER,
        );
        // 8,000 Durkhi = 1 Bigha (1 Durkhi = 1/20 Dhur = 0.846578952 m²).
        approx(
            UnitSystem::Bigha.square_meters([0.0, 0.0, 0.0, 8_000.0]),
            BIGHA_TO_SQ_METER,
        );
        // Individual units.
        approx(
            UnitSystem::Bigha.square_meters([0.0, 1.0, 0.0, 0.0]),
            338.631_580_8,
        );
        approx(
            UnitSystem::Bigha.square_meters([0.0, 0.0, 1.0, 0.0]),
            16.931_579_04,
        );
        approx(
            UnitSystem::Bigha.square_meters([0.0, 0.0, 0.0, 1.0]),
            0.846_578_952,
        );
        // Mixed units: 1 Bigha + 10 Kattha + 5 Dhur + 4 Durkhi.
        let expected = BIGHA_TO_SQ_METER
            + (10.0 / 20.0) * BIGHA_TO_SQ_METER
            + (5.0 / 400.0) * BIGHA_TO_SQ_METER
            + (4.0 / 8_000.0) * BIGHA_TO_SQ_METER;
        approx(
            UnitSystem::Bigha.square_meters([1.0, 10.0, 5.0, 4.0]),
            expected,
        );
    }

    #[test]
    fn conversion_outputs_all_units() {
        let ropani = convert(UnitSystem::Ropani, [1.0, 0.0, 0.0, 0.0]);
        approx(ropani.square_meters, 508.737_047_04);
        approx(ropani.square_feet, 5476.0);
        approx(ropani.tsubo, 153.89);
        assert_eq!(format_number(ropani.square_meters), "508.74");
        assert_eq!(format_number(ropani.square_feet), "5,476.00");
        assert_eq!(format_number(ropani.tsubo), "153.89");

        let bigha = convert(UnitSystem::Bigha, [1.0, 0.0, 0.0, 0.0]);
        approx(bigha.square_meters, 6_772.631_616);
        approx(bigha.square_feet, 72_900.0);
        approx(bigha.tsubo, 2048.72);
        assert_eq!(format_number(bigha.square_meters), "6,772.63");
        assert_eq!(format_number(bigha.square_feet), "72,900.00");
        assert_eq!(format_number(bigha.tsubo), "2,048.72");

        let kattha = convert(UnitSystem::Bigha, [0.0, 1.0, 0.0, 0.0]);
        approx(kattha.square_meters, 338.631_580_8);
        approx(kattha.square_feet, 3645.0);
        approx(kattha.tsubo, 102.44);

        let dhur = convert(UnitSystem::Bigha, [0.0, 0.0, 1.0, 0.0]);
        approx(dhur.square_meters, 16.931_579_04);
        approx(dhur.square_feet, 182.25);
        approx(dhur.tsubo, 5.12);

        let durkhi = convert(UnitSystem::Bigha, [0.0, 0.0, 0.0, 1.0]);
        approx(durkhi.square_meters, 0.846_578_952);
        approx(durkhi.square_feet, 9.11);
        approx(durkhi.tsubo, 0.26);

        let zero = convert(UnitSystem::Ropani, [0.0; 4]);
        assert_eq!(zero.square_meters, 0.0);
        assert_eq!(zero.square_feet, 0.0);
        assert_eq!(zero.tsubo, 0.0);
    }

    #[test]
    fn parse_input_matches_original_rules() {
        assert_eq!(parse_input("12"), 12.0);
        assert_eq!(parse_input("  12.5 "), 12.5);
        assert_eq!(parse_input("1,234.5"), 1234.5);
        assert_eq!(parse_input("-3"), -3.0);
        assert_eq!(parse_input("1e2"), 100.0);
        assert_eq!(parse_input(""), 0.0);
        assert_eq!(parse_input("abc"), 0.0);
        assert_eq!(parse_input("12abc"), 0.0);
        assert_eq!(parse_input("NaN"), 0.0);
        assert_eq!(parse_input("inf"), 0.0);
    }

    #[test]
    fn formats_numbers_like_dotnet() {
        assert_eq!(format_number(0.0), "0.00");
        assert_eq!(format_number(508.74), "508.74");
        assert_eq!(format_number(1234.5), "1,234.50");
        assert_eq!(format_number(1_234_567.891), "1,234,567.89");
        assert_eq!(format_number(-1234.5), "-1,234.50");
        assert_eq!(format_number(-0.001), "0.00");
        // Banker's rounding: 0.5 -> 0, 1.5 -> 2 at the hundredths place.
        assert_eq!(format_number(0.005), "0.00");
        assert_eq!(format_number(0.015), "0.02");
        // Binary floating point: 1.005 is slightly below the midpoint.
        assert_eq!(format_number(1.005), "1.00");
    }

    #[test]
    fn numeric_input_filtering() {
        assert_eq!(sanitize_numeric_input("12.5"), "12.5");
        assert_eq!(sanitize_numeric_input("-1,234.56"), "-1,234.56");
        assert_eq!(sanitize_numeric_input("1.2.3"), "1.23");
        assert_eq!(sanitize_numeric_input("ab12e3 4-5.6"), "12345.6");
        assert_eq!(sanitize_numeric_input("--.5"), "-.5");

        assert_eq!(filter_numeric_input("", "12.5"), "12.5");
        assert_eq!(filter_numeric_input("12", ".50"), ".50");
        assert_eq!(filter_numeric_input("12.5", "3"), "3");
        assert_eq!(filter_numeric_input("12.5", ".3"), "3");
        assert_eq!(filter_numeric_input("", "-2,000.25"), "-2,000.25");
        assert_eq!(filter_numeric_input("12", "-3"), "3");
        assert_eq!(filter_numeric_input("12.5", "abc"), "");
        assert_eq!(filter_numeric_input("1,234.56", " 1e2"), "12");
    }

    #[test]
    fn unit_system_toggles() {
        assert_eq!(UnitSystem::Ropani.toggle(), UnitSystem::Bigha);
        assert_eq!(UnitSystem::Bigha.toggle(), UnitSystem::Ropani);
    }

    #[test]
    fn unit_labels_match_original() {
        assert_eq!(
            UnitSystem::Ropani.input_labels(),
            ["Ropani", "Ana", "Paisa", "Dam"]
        );
        assert_eq!(
            UnitSystem::Bigha.input_labels(),
            ["Bigha", "Kattha", "Dhur", "Durkhi"]
        );
    }
}
