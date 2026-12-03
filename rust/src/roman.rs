/// Largest year that has a standard Roman numeral (`MMMCMXCIX`).
const MAXIMUM_ROMAN_YEAR: i64 = 3999;

const ROMAN_SYMBOLS: [(i64, &str); 13] = [
    (1000, "M"),
    (900, "CM"),
    (500, "D"),
    (400, "CD"),
    (100, "C"),
    (90, "XC"),
    (50, "L"),
    (40, "XL"),
    (10, "X"),
    (9, "IX"),
    (5, "V"),
    (4, "IV"),
    (1, "I"),
];

/// Writes `year` as a Roman numeral.
///
/// Roman numerals have no zero, no negative numbers and no standard form above 3999.
/// For a year outside the range `1..=3999`, this function writes the year in Arabic digits.
pub(crate) fn write_roman_year(f: &mut impl std::io::Write, year: i64) -> std::io::Result<()> {
    if !(1..=MAXIMUM_ROMAN_YEAR).contains(&year) {
        return write!(f, "{year}");
    }
    let mut remaining = year;
    for (value, symbol) in ROMAN_SYMBOLS {
        while remaining >= value {
            f.write_all(symbol.as_bytes())?;
            remaining -= value;
        }
    }
    Ok(())
}
