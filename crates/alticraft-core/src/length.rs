//! Lengths as whole nanometres, with exact conversion to and from text.

use std::fmt;
use std::str::FromStr;

/// A unit a [`Length`] can be read from or shown in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Unit {
    /// Millimetre, `mm`.
    Millimetre,
    /// Micrometre, `um`.
    Micrometre,
    /// Mil, one thousandth of an inch, `mil`.
    Mil,
    /// Inch, `in`.
    Inch,
}

impl Unit {
    /// All units, in the order their symbols are tried when parsing.
    pub const ALL: [Unit; 4] = [Unit::Millimetre, Unit::Micrometre, Unit::Mil, Unit::Inch];

    /// How many nanometres one of this unit is. Exact for every unit.
    pub const fn nanometres(self) -> i64 {
        match self {
            Unit::Millimetre => 1_000_000,
            Unit::Micrometre => 1_000,
            Unit::Mil => 25_400,
            Unit::Inch => 25_400_000,
        }
    }

    /// How many decimals show a length in this unit to better than half a nanometre.
    const fn decimals(self) -> u32 {
        match self {
            Unit::Millimetre | Unit::Mil => 6,
            Unit::Micrometre => 3,
            Unit::Inch => 9,
        }
    }

    /// The symbol written after a number, such as `mm`.
    pub const fn symbol(self) -> &'static str {
        match self {
            Unit::Millimetre => "mm",
            Unit::Micrometre => "um",
            Unit::Mil => "mil",
            Unit::Inch => "in",
        }
    }
}

/// Why a value could not become a [`Length`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LengthError {
    /// The text was empty or had no digits.
    MissingNumber,
    /// The number had a character that is not a digit, a sign or one decimal point.
    InvalidNumber,
    /// The text had no unit, or a unit this crate does not know.
    UnknownUnit,
    /// The number was NaN or infinite.
    NotFinite,
    /// The length does not fit in the range of [`Length`].
    OutOfRange,
}

impl fmt::Display for LengthError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            LengthError::MissingNumber => "the length has no number",
            LengthError::InvalidNumber => "the number in the length is not a plain decimal number",
            LengthError::UnknownUnit => "the length needs a unit: mm, um, mil or in",
            LengthError::NotFinite => "the length is not a finite number",
            LengthError::OutOfRange => "the length is too large",
        })
    }
}

impl std::error::Error for LengthError {}

/// A distance, stored as a whole number of nanometres.
///
/// The range is about ±9.2 million kilometres. Addition and the other operations that can leave
/// that range are `checked_*` methods and return `None` when they do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Length(i64);

impl Length {
    /// No distance.
    pub const ZERO: Length = Length(0);
    /// The smallest (most negative) length.
    pub const MIN: Length = Length(i64::MIN);
    /// The largest length.
    pub const MAX: Length = Length(i64::MAX);

    /// A length of `nm` nanometres.
    pub const fn from_nm(nm: i64) -> Length {
        Length(nm)
    }

    /// The length in nanometres.
    pub const fn nm(self) -> i64 {
        self.0
    }

    /// A length of `value` in `unit`, rounded to the nearest nanometre.
    ///
    /// Use [`str::parse`] when the value comes from text: parsing is exact, and a float is not.
    pub fn from_unit(value: f64, unit: Unit) -> Result<Length, LengthError> {
        // The first float at or beyond the range of i64 in each direction.
        const LIMIT: f64 = 9_223_372_036_854_775_808.0;
        if !value.is_finite() {
            return Err(LengthError::NotFinite);
        }
        let nm = (value * unit.nanometres() as f64).round();
        if !(-LIMIT..LIMIT).contains(&nm) {
            return Err(LengthError::OutOfRange);
        }
        Ok(Length(nm as i64))
    }

    /// A length in millimetres, rounded to the nearest nanometre.
    pub fn from_mm(value: f64) -> Result<Length, LengthError> {
        Length::from_unit(value, Unit::Millimetre)
    }

    /// A length in mils, rounded to the nearest nanometre.
    pub fn from_mils(value: f64) -> Result<Length, LengthError> {
        Length::from_unit(value, Unit::Mil)
    }

    /// The length in `unit` as a float. Use [`Length::display_in`] for text.
    pub fn to_unit(self, unit: Unit) -> f64 {
        self.0 as f64 / unit.nanometres() as f64
    }

    /// The length in millimetres as a float.
    pub fn mm(self) -> f64 {
        self.to_unit(Unit::Millimetre)
    }

    /// The length in mils as a float.
    pub fn mils(self) -> f64 {
        self.to_unit(Unit::Mil)
    }

    /// The sum, or `None` if it leaves the range.
    pub const fn checked_add(self, other: Length) -> Option<Length> {
        match self.0.checked_add(other.0) {
            Some(nm) => Some(Length(nm)),
            None => None,
        }
    }

    /// The difference, or `None` if it leaves the range.
    pub const fn checked_sub(self, other: Length) -> Option<Length> {
        match self.0.checked_sub(other.0) {
            Some(nm) => Some(Length(nm)),
            None => None,
        }
    }

    /// The length times a whole number, or `None` if it leaves the range.
    pub const fn checked_mul(self, factor: i64) -> Option<Length> {
        match self.0.checked_mul(factor) {
            Some(nm) => Some(Length(nm)),
            None => None,
        }
    }

    /// The opposite length, or `None` for [`Length::MIN`], which has no opposite in range.
    pub const fn checked_neg(self) -> Option<Length> {
        match self.0.checked_neg() {
            Some(nm) => Some(Length(nm)),
            None => None,
        }
    }

    /// The length as text in `unit`, such as `100mil`. Parsing the text gives this length back.
    pub const fn display_in(self, unit: Unit) -> LengthDisplay {
        LengthDisplay { length: self, unit }
    }
}

/// Text for a [`Length`] in one [`Unit`]. Made by [`Length::display_in`].
///
/// Millimetres and micrometres are exact. One nanometre is not a finite decimal in mils or
/// inches, so those are rounded to 6 and 9 decimals, which is finer than a nanometre. In every
/// unit, trailing zeros are left out and parsing the text gives the same length back.
#[derive(Debug, Clone, Copy)]
pub struct LengthDisplay {
    length: Length,
    unit: Unit,
}

impl fmt::Display for LengthDisplay {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let decimals = self.unit.decimals();
        let per_unit = u128::from(self.unit.nanometres().unsigned_abs());
        let one = 10u128.pow(decimals);
        // The value in steps of 10^-decimals of the unit, rounded half up. The largest length
        // times 10^9 is below 10^28, far inside u128.
        let steps = (u128::from(self.length.0.unsigned_abs()) * one + per_unit / 2) / per_unit;
        let whole = steps / one;
        let fraction = steps % one;
        if self.length.0 < 0 && steps != 0 {
            f.write_str("-")?;
        }
        write!(f, "{whole}")?;
        if fraction != 0 {
            let digits = format!("{fraction:0width$}", width = decimals as usize);
            write!(f, ".{}", digits.trim_end_matches('0'))?;
        }
        f.write_str(self.unit.symbol())
    }
}

/// Shows the length in millimetres, exactly: `2.54mm`.
impl fmt::Display for Length {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.display_in(Unit::Millimetre).fmt(f)
    }
}

/// Reads a decimal number followed by a unit: `0.254mm`, `-10 mil`, `1in`, `35um`.
///
/// The number is read exactly, without passing through a float. A value between two nanometres
/// is rounded to the nearest one, and a half rounds away from zero.
impl FromStr for Length {
    type Err = LengthError;

    fn from_str(text: &str) -> Result<Length, LengthError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(LengthError::MissingNumber);
        }
        let number_end =
            text.find(|c: char| !(c.is_ascii_digit() || matches!(c, '+' | '-' | '.'))).unwrap_or(text.len());
        let (number, unit_text) = text.split_at(number_end);
        let unit_text = unit_text.trim_start();
        let unit = Unit::ALL.into_iter().find(|unit| unit.symbol().eq_ignore_ascii_case(unit_text));
        let Some(unit) = unit else {
            // Text such as "1e3mm" stops at the "e": report the number, not the unit.
            let unit_is_word = !unit_text.is_empty() && unit_text.chars().all(|c| c.is_ascii_alphabetic());
            return Err(if unit_text.is_empty() || unit_is_word {
                LengthError::UnknownUnit
            } else {
                LengthError::InvalidNumber
            });
        };
        parse_decimal(number, unit.nanometres()).map(Length)
    }
}

/// `number` times `per_unit`, rounded to the nearest whole number, half away from zero.
fn parse_decimal(number: &str, per_unit: i64) -> Result<i64, LengthError> {
    let (negative, digits) = match number.as_bytes().first() {
        Some(b'-') => (true, &number[1..]),
        Some(b'+') => (false, &number[1..]),
        _ => (false, number),
    };
    let mut mantissa: i128 = 0;
    let mut scale: i128 = 1;
    let mut seen_point = false;
    let mut seen_digit = false;
    for c in digits.chars() {
        match c.to_digit(10) {
            Some(digit) => {
                seen_digit = true;
                mantissa = mantissa
                    .checked_mul(10)
                    .and_then(|m| m.checked_add(i128::from(digit)))
                    .ok_or(LengthError::OutOfRange)?;
                if seen_point {
                    scale = scale.checked_mul(10).ok_or(LengthError::OutOfRange)?;
                }
            }
            None if c == '.' && !seen_point => seen_point = true,
            None => return Err(LengthError::InvalidNumber),
        }
    }
    if !seen_digit {
        return Err(LengthError::MissingNumber);
    }
    let scaled = mantissa.checked_mul(i128::from(per_unit)).ok_or(LengthError::OutOfRange)?;
    let mut rounded = scaled / scale;
    // `scale` is at least 1, so the remainder is in 0..scale and doubling it cannot overflow
    // after the multiplication above succeeded for a larger value.
    if (scaled % scale).checked_mul(2).ok_or(LengthError::OutOfRange)? >= scale {
        rounded += 1;
    }
    let signed = if negative { -rounded } else { rounded };
    i64::try_from(signed).map_err(|_| LengthError::OutOfRange)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(text: &str) -> Result<Length, LengthError> {
        text.parse()
    }

    #[test]
    fn imperial_and_metric_text_for_the_same_distance_are_equal() {
        assert_eq!(parse("100mil"), parse("2.54mm"));
        assert_eq!(parse("1in"), parse("25.4mm"));
        assert_eq!(parse("1in"), parse("1000 mil"));
        assert_eq!(parse("35um"), parse("0.035mm"));
        assert_eq!(parse("1mil"), Ok(Length::from_nm(25_400)));
    }

    #[test]
    fn parsing_accepts_signs_spaces_and_upper_case_units() {
        assert_eq!(parse("  -0.5 MM "), Ok(Length::from_nm(-500_000)));
        assert_eq!(parse("+10Mil"), Ok(Length::from_nm(254_000)));
        assert_eq!(parse(".5mm"), Ok(Length::from_nm(500_000)));
        assert_eq!(parse("5.mm"), Ok(Length::from_nm(5_000_000)));
    }

    #[test]
    fn a_value_between_two_nanometres_rounds_to_the_nearest_half_away_from_zero() {
        assert_eq!(parse("0.0000004mm"), Ok(Length::ZERO));
        assert_eq!(parse("0.0000005mm"), Ok(Length::from_nm(1)));
        assert_eq!(parse("-0.0000005mm"), Ok(Length::from_nm(-1)));
        assert_eq!(parse("0.0000014mm"), Ok(Length::from_nm(1)));
    }

    #[test]
    fn text_that_is_not_a_length_is_refused_with_the_reason() {
        assert_eq!(parse(""), Err(LengthError::MissingNumber));
        assert_eq!(parse("mm"), Err(LengthError::MissingNumber));
        assert_eq!(parse("-.mm"), Err(LengthError::MissingNumber));
        assert_eq!(parse("12"), Err(LengthError::UnknownUnit));
        assert_eq!(parse("12 furlong"), Err(LengthError::UnknownUnit));
        assert_eq!(parse("1.2.3mm"), Err(LengthError::InvalidNumber));
        assert_eq!(parse("1-2mm"), Err(LengthError::InvalidNumber));
        assert_eq!(parse("1e3mm"), Err(LengthError::InvalidNumber));
        assert_eq!(parse("1,5mm"), Err(LengthError::InvalidNumber));
    }

    #[test]
    fn a_length_outside_the_range_is_refused_not_wrapped() {
        assert_eq!(parse("99999999999999999999mm"), Err(LengthError::OutOfRange));
        assert_eq!(parse(&format!("{}mm", "9".repeat(60))), Err(LengthError::OutOfRange));
        assert_eq!(parse(&format!("0.{}1mm", "0".repeat(60))), Err(LengthError::OutOfRange));
        assert_eq!(Length::from_mm(1e30), Err(LengthError::OutOfRange));
        assert_eq!(Length::from_mm(f64::NAN), Err(LengthError::NotFinite));
        assert_eq!(Length::from_mils(f64::INFINITY), Err(LengthError::NotFinite));
        assert_eq!(Length::MAX.checked_add(Length::from_nm(1)), None);
        assert_eq!(Length::MIN.checked_sub(Length::from_nm(1)), None);
        assert_eq!(Length::MIN.checked_neg(), None);
        assert_eq!(Length::MAX.checked_mul(2), None);
    }

    #[test]
    fn text_shows_only_the_decimals_the_value_needs() {
        assert_eq!(Length::from_nm(2_540_000).to_string(), "2.54mm");
        assert_eq!(Length::from_nm(1_000_000).to_string(), "1mm");
        assert_eq!(Length::from_nm(-1).to_string(), "-0.000001mm");
        assert_eq!(Length::ZERO.to_string(), "0mm");
        assert_eq!(Length::from_nm(2_540_000).display_in(Unit::Mil).to_string(), "100mil");
        assert_eq!(Length::from_nm(12_700).display_in(Unit::Mil).to_string(), "0.5mil");
        assert_eq!(Length::from_nm(1).display_in(Unit::Mil).to_string(), "0.000039mil");
        assert_eq!(Length::from_nm(-1).display_in(Unit::Inch).to_string(), "-0.000000039in");
        assert_eq!(Length::from_nm(25_400_000).display_in(Unit::Inch).to_string(), "1in");
    }

    #[test]
    fn text_in_every_unit_parses_back_to_the_same_length() {
        let samples = [
            0,
            1,
            -1,
            25_400,
            2_540_000,
            -123_456_789,
            999_999_999_999,
            i64::MAX,
            i64::MIN,
            i64::MAX - 1,
            i64::MIN + 1,
        ];
        for nm in samples {
            let length = Length::from_nm(nm);
            assert_eq!(parse(&length.to_string()), Ok(length), "{nm} nm in mm");
            for unit in Unit::ALL {
                let text = length.display_in(unit).to_string();
                assert_eq!(parse(&text), Ok(length), "{nm} nm as {text}");
            }
        }
    }

    #[test]
    fn floats_convert_through_the_same_exact_factors() {
        assert_eq!(Length::from_mils(100.0), Ok(Length::from_nm(2_540_000)));
        assert_eq!(Length::from_mm(0.2), Ok(Length::from_nm(200_000)));
        assert_eq!(Length::from_unit(1.0, Unit::Inch), Ok(Length::from_nm(25_400_000)));
        let pitch = Length::from_nm(1_270_000);
        assert!((pitch.mm() - 1.27).abs() < 1e-12);
        assert!((pitch.mils() - 50.0).abs() < 1e-9);
    }
}
