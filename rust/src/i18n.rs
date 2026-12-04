//! Day names in other languages, with the `i18n` feature.
//!
//! The functions of this module take a locale: a BCP 47 language tag, such as
//! `"en"`, `"en-GB"` or `"fr"`. The caller gives the locale at each call, so
//! one program can show several languages at the same time.
//!
//! A locale selects one of the embedded languages, in this order:
//!
//! 1. the language with the same tag;
//! 2. the language with the same language subtag (`"en-GB"` selects `"en"`);
//! 3. French.
//!
//! French is always embedded, and gives the names of [`day_name`] and
//! [`day_name_with_article`]. Each other language has a Cargo feature, which
//! adds its names to the binary:
//!
//! | Feature   | Language |
//! | --------- | -------- |
//! | `i18n-en` | English  |
//! | `i18n-es` | Spanish  |
//!
//! The names come from the `locales` directory of the crate, and are compiled
//! into the binary as string literals by
//! [embedded-i18n](https://crates.io/crates/embedded-i18n).
//!
//! ```
//! use calendrier::{Month, day_name_in, day_name_with_article_in};
//!
//! assert_eq!(day_name_in(Month::Vendémiaire, 1, "fr"), "Raisin");
//! assert_eq!(day_name_with_article_in(Month::Vendémiaire, 1, "fr"), "du Raisin");
//!
//! // A language that is not embedded gives the French name.
//! assert_eq!(day_name_in(Month::Vendémiaire, 1, "tlh"), "Raisin");
//! ```

use crate::{Date, DateTime, Month, day_name, day_name_with_article};
use embedded_i18n::t;

// Defines `translated_day_name!(name | article, month, num, "locale")`.
include!(concat!(env!("OUT_DIR"), "/day_keys.rs"));

/// Returns the embedded locale that `locale` selects, for example `"en"`.
///
/// Each locale file contains its own tag in the `locale` key. The lookup of
/// this key therefore gives the locale that embedded-i18n selected.
fn embedded_locale(locale: &str) -> &'static str {
    t!("locale", locale = locale)
}

/// Returns the name of a day in the language of `locale`.
///
/// See the [module documentation](self) for how `locale` selects a language.
///
/// # Panics
///
/// Panics if `num` is not a day of `month`, as [`day_name`] does.
pub fn day_name_in(month: Month, num: i64, locale: &str) -> &'static str {
    match embedded_locale(locale) {
        #[cfg(feature = "i18n-en")]
        "en" => translated_day_name!(name, month, num, "en"),
        #[cfg(feature = "i18n-es")]
        "es" => translated_day_name!(name, month, num, "es"),
        _ => day_name(month, num),
    }
}

/// Returns the name of a day in the language of `locale`, in the form that
/// follows the word "day": `"du Raisin"` in French, `"of the Grape"` in
/// English.
///
/// See the [module documentation](self) for how `locale` selects a language.
///
/// # Panics
///
/// Panics if `num` is not a day of `month`, as [`day_name_with_article`]
/// does.
pub fn day_name_with_article_in(month: Month, num: i64, locale: &str) -> &'static str {
    match embedded_locale(locale) {
        #[cfg(feature = "i18n-en")]
        "en" => translated_day_name!(article, month, num, "en"),
        #[cfg(feature = "i18n-es")]
        "es" => translated_day_name!(article, month, num, "es"),
        _ => day_name_with_article(month, num),
    }
}

impl Date {
    /// Returns the name of the day in the language of `locale`, see
    /// [`day_name_in`].
    pub fn day_name_in(&self, locale: &str) -> &'static str {
        day_name_in(self.month(), self.day(), locale)
    }

    /// Returns the name of the day with its article in the language of
    /// `locale`, see [`day_name_with_article_in`].
    pub fn day_name_with_article_in(&self, locale: &str) -> &'static str {
        day_name_with_article_in(self.month(), self.day(), locale)
    }
}

impl DateTime {
    /// Returns the name of the day in the language of `locale`, see
    /// [`day_name_in`].
    pub fn day_name_in(&self, locale: &str) -> &'static str {
        day_name_in(self.month(), self.day(), locale)
    }

    /// Returns the name of the day with its article in the language of
    /// `locale`, see [`day_name_with_article_in`].
    pub fn day_name_with_article_in(&self, locale: &str) -> &'static str {
        day_name_with_article_in(self.month(), self.day(), locale)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every day of the calendar, complementary days included.
    fn days() -> impl Iterator<Item = (Month, i64)> {
        (1..=13).flat_map(|num| {
            let month = Month::from_num(num);
            let days = if month == Month::Sansculotides { 6 } else { 30 };
            (1..=days).map(move |day| (month, day))
        })
    }

    #[test]
    fn french_gives_the_existing_names() {
        for (month, day) in days() {
            for locale in ["fr", "fr-FR", "FR_ca"] {
                assert_eq!(day_name_in(month, day, locale), day_name(month, day));
                assert_eq!(
                    day_name_with_article_in(month, day, locale),
                    day_name_with_article(month, day)
                );
            }
        }
    }

    #[test]
    fn other_languages_give_french() {
        for locale in ["", "tlh", "x-unknown"] {
            assert_eq!(day_name_in(Month::Brumaire, 1, locale), "Pomme");
            assert_eq!(
                day_name_with_article_in(Month::Brumaire, 1, locale),
                "de la Pomme"
            );
        }
    }

    #[test]
    #[cfg(not(feature = "i18n-en"))]
    fn english_without_its_feature_gives_french() {
        assert_eq!(day_name_in(Month::Brumaire, 1, "en"), "Pomme");
    }

    #[test]
    #[cfg(not(feature = "i18n-es"))]
    fn spanish_without_its_feature_gives_french() {
        assert_eq!(day_name_in(Month::Brumaire, 1, "es"), "Pomme");
        assert_eq!(day_name_in(Month::Brumaire, 1, "es-MX"), "Pomme");
    }

    #[test]
    fn date_methods() {
        let date = Date::from_ymd(1, 1, 1);
        assert_eq!(date.day_name_in("fr"), "Raisin");
        assert_eq!(date.day_name_with_article_in("fr"), "du Raisin");
        let datetime = DateTime::from_ymd(1, 1, 1);
        assert_eq!(datetime.day_name_in("fr"), "Raisin");
        assert_eq!(datetime.day_name_with_article_in("fr"), "du Raisin");
    }

    #[test]
    #[should_panic(expected = "Invalid day number: 31")]
    #[cfg(feature = "i18n-en")]
    fn invalid_day() {
        day_name_in(Month::Brumaire, 31, "en");
    }

    #[test]
    #[should_panic(expected = "Invalid day number: 31")]
    #[cfg(feature = "i18n-es")]
    fn invalid_day_in_spanish() {
        day_name_in(Month::Brumaire, 31, "es");
    }

    #[test]
    #[cfg(feature = "i18n-en")]
    fn english() {
        assert_eq!(day_name_in(Month::Vendémiaire, 1, "en"), "Grape");
        assert_eq!(day_name_in(Month::Vendémiaire, 1, "en-GB"), "Grape");
        assert_eq!(
            day_name_with_article_in(Month::Sansculotides, 6, "en-US"),
            "of the Revolution"
        );
        assert_eq!(DateTime::from_ymd(1, 1, 1).day_name_in("en"), "Grape");
        assert_eq!(
            day_name_with_article_in(Month::Sansculotides, 1, "en"),
            "of Virtue"
        );
        for (month, day) in days() {
            let name = day_name_in(month, day, "en");
            assert!(!name.is_empty());
            // The abstract complementary days take "of" without "the".
            let article = if month == Month::Sansculotides && day <= 5 {
                "of"
            } else {
                "of the"
            };
            assert_eq!(
                day_name_with_article_in(month, day, "en"),
                format!("{article} {name}")
            );
        }
    }

    #[test]
    #[cfg(feature = "i18n-es")]
    fn spanish() {
        assert_eq!(day_name_in(Month::Vendémiaire, 1, "es"), "Uva");
        assert_eq!(day_name_in(Month::Vendémiaire, 1, "es-MX"), "Uva");
        assert_eq!(
            day_name_with_article_in(Month::Vendémiaire, 1, "es-MX"),
            "de la Uva"
        );
        assert_eq!(
            day_name_with_article_in(Month::Vendémiaire, 5, "es"),
            "del Caballo"
        );
        assert_eq!(
            day_name_with_article_in(Month::Sansculotides, 5, "es-ES"),
            "de las Recompensas"
        );
        assert_eq!(DateTime::from_ymd(1, 1, 1).day_name_in("es"), "Uva");
        for (month, day) in days() {
            let name = day_name_in(month, day, "es");
            assert!(!name.is_empty());
            let article = day_name_with_article_in(month, day, "es");
            let prefix = ["de la ", "del ", "de las "]
                .into_iter()
                .find(|prefix| article.starts_with(prefix))
                .expect("The article must start with de la, del or de las");
            assert_eq!(&article[prefix.len()..], name);
        }
    }
}
