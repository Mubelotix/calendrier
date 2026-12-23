use std::collections::HashMap;
use chrono::prelude::*;

const REPUBLICAN_EPOCH_GREGORIAN_SECONDS: i64 = -5594228280;
const REPUBLICAN_SECONDS_PER_DAY: i64 = 100000;
const GREGORIAN_SECONDS_PER_DAY: i64 = 86400;
pub fn ts_from_unix(unix_timestamp: i64) -> i64 {
    let gregorian_seconds = unix_timestamp - REPUBLICAN_EPOCH_GREGORIAN_SECONDS;
    gregorian_seconds * REPUBLICAN_SECONDS_PER_DAY / GREGORIAN_SECONDS_PER_DAY
}

fn parse_equinoxe(line: &str) -> (i32, i64) {
    let numbers = line
        .split(|c: char| !c.is_numeric())
        .filter(|s| !s.is_empty())
        .map(|s| s.parse::<u32>().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(numbers.len(), 11);
    let day = numbers[0];
    let month = numbers[1];
    let gregorian_year = numbers[2] as i32;
    let hour = numbers[3];
    let minute = numbers[4];
    let second = numbers[5];
    let datetime = Utc
        .with_ymd_and_hms(gregorian_year, month, day, hour, minute, second)
        .single()
        .unwrap();
    (gregorian_year, ts_from_unix(datetime.timestamp()))
}

fn main() {
    println!("cargo:rerun-if-changed=data/equinoxes.txt");

    // Read equinoxes.txt
    let data = std::fs::read_to_string("data/equinoxes.txt").expect("Could not read equinoxes.txt");
    let equinoxes: HashMap<_, _> = data
        .lines()
        .filter(|l| !l.is_empty())
        .map(parse_equinoxe)
        .collect();

    // Generate equinoxes.rs
    let timestamps = (1583..=2999)
        .map(|gregorian_year| {
            equinoxes.get(&gregorian_year).unwrap_or_else(|| {
                panic!("Could not find equinox for year (gregorian {gregorian_year})")
            })
        })
        .map(|ts| format!("    {ts},"))
        .collect::<Vec<_>>();

    let outdir = std::env::var("OUT_DIR").expect("Could not get OUT_DIR");
    let timestamps_as_string = timestamps.join("\n");
    let path = format!("{outdir}/equinoxes.rs");
    std::fs::write(
        path,
        format!("pub const TIMESTAMPS: &[i64] = &[\n{timestamps_as_string}\n];"),
    )
    .expect("Could not write {path}");

    if std::env::var_os("CARGO_FEATURE_I18N").is_some() {
        generate_i18n(&outdir);
    }
}

/// Months of the calendar: the `Month` variant, the key in the locale files
/// and the number of days.
const MONTHS: [(&str, &str, u32); 13] = [
    ("Vendémiaire", "vendemiaire", 30),
    ("Brumaire", "brumaire", 30),
    ("Frimaire", "frimaire", 30),
    ("Nivôse", "nivose", 30),
    ("Pluviôse", "pluviose", 30),
    ("Ventôse", "ventose", 30),
    ("Germinal", "germinal", 30),
    ("Floréal", "floreal", 30),
    ("Prairial", "prairial", 30),
    ("Messidor", "messidor", 30),
    ("Thermidor", "thermidor", 30),
    ("Fructidor", "fructidor", 30),
    ("Sansculotides", "sansculotides", 6),
];

/// Generates the code of the `i18n` feature.
///
/// - `i18n_configuration.rs` holds the `i18n!` call. French is always
///   embedded, and each `i18n-<locale>` feature embeds one more locale.
///   `i18n!` only accepts literals, so the list of locales is written here.
///   The fallback is French, whose file has no day names: a day name that is
///   missing from a language file is thus a compile error.
/// - `day_keys.rs` holds the `translated_day_name!` macro. `t!` only accepts
///   literal keys, so the macro contains one `t!` call for each day and form.
fn generate_i18n(outdir: &str) {
    println!("cargo:rerun-if-changed=locales");

    let mut locales: Vec<String> = std::env::vars()
        .filter_map(|(name, _)| {
            let locale = name.strip_prefix("CARGO_FEATURE_I18N_")?;
            Some(locale.to_lowercase().replace('_', "-"))
        })
        .collect();
    locales.sort();
    locales.insert(0, String::from("fr"));
    let locales = locales
        .iter()
        .map(|locale| format!("{locale:?}"))
        .collect::<Vec<_>>()
        .join(", ");
    let path = format!("{outdir}/i18n_configuration.rs");
    std::fs::write(
        &path,
        format!(
            "embedded_i18n::i18n!(\"locales\", default_locale = \"fr\", \
             available_locales = [{locales}], fallback = \"fr\");\n"
        ),
    )
    .unwrap_or_else(|_| panic!("Could not write {path}"));

    // The macro is unused when no language feature is enabled.
    let mut code = String::from("#[allow(unused_macros)]\nmacro_rules! translated_day_name {\n");
    for form in ["name", "article"] {
        code += &format!(
            "    ({form}, $month:expr, $num:expr, $locale:tt) => {{\n        match ($month, $num) {{\n"
        );
        for (variant, key, days) in MONTHS {
            for day in 1..=days {
                code += &format!(
                    "            (crate::Month::{variant}, {day}) => \
                     embedded_i18n::t!(\"{key}.{day}.{form}\", locale = $locale),\n"
                );
            }
        }
        code +=
            "            (_, num) => panic!(\"Invalid day number: {}\", num),\n        }\n    };\n";
    }
    code += "}\n";
    let path = format!("{outdir}/day_keys.rs");
    std::fs::write(&path, code).unwrap_or_else(|_| panic!("Could not write {path}"));
}
