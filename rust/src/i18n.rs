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
//! The Chinese names are in simplified characters. A locale with the
//! traditional script, such as `"zh-Hant"` or `"zh-TW"`, selects them too,
//! because the crate has no traditional Chinese locale.
//!
//! French is always embedded, and gives the names of [`day_name`] and
//! [`day_name_with_article`]. Each other language has a Cargo feature, which
//! adds its names to the binary:
//!
//! | Feature   | Language |
//! | --------- | -------- |
//! | `i18n-en` | English  |
//! | `i18n-zh` | Chinese  |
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
        #[cfg(feature = "i18n-zh")]
        "zh" => translated_day_name!(name, month, num, "zh"),
        _ => day_name(month, num),
    }
}

/// Returns the name of a day in the language of `locale`, in the form that
/// follows the word "day": `"du Raisin"` in French, `"of the Grape"` in
/// English. Chinese has no article, so the form is the name itself.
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
        #[cfg(feature = "i18n-zh")]
        "zh" => translated_day_name!(article, month, num, "zh"),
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
    #[cfg(not(feature = "i18n-zh"))]
    fn chinese_without_its_feature_gives_french() {
        assert_eq!(day_name_in(Month::Brumaire, 1, "zh"), "Pomme");
        assert_eq!(day_name_in(Month::Brumaire, 1, "zh-CN"), "Pomme");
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
    #[cfg(feature = "i18n-zh")]
    fn chinese() {
        assert_eq!(day_name_in(Month::Vendémiaire, 1, "zh"), "葡萄");
        assert_eq!(day_name_in(Month::Vendémiaire, 5, "zh"), "马");
        assert_eq!(day_name_in(Month::Brumaire, 1, "zh"), "苹果");
        assert_eq!(day_name_in(Month::Nivôse, 5, "zh"), "犬");
        // Couvoir (incubator) and Greffoir (grafting knife).
        assert_eq!(day_name_in(Month::Germinal, 10, "zh"), "孵蛋器");
        assert_eq!(day_name_in(Month::Germinal, 30, "zh"), "嫁接刀");
        assert_eq!(day_name_in(Month::Messidor, 10, "zh"), "镰刀");
        assert_eq!(day_name_in(Month::Sansculotides, 6, "zh"), "革命");
        // The script and the region select the same Chinese names.
        for locale in ["zh-CN", "zh-Hans", "zh-Hans-CN", "zh_cn", "zh-Hant", "zh-TW"] {
            assert_eq!(day_name_in(Month::Vendémiaire, 1, locale), "葡萄");
        }
        assert_eq!(DateTime::from_ymd(1, 1, 1).day_name_in("zh"), "葡萄");
        for (month, day) in days() {
            let name = day_name_in(month, day, "zh");
            assert!(!name.is_empty());
            // Chinese has no article: the two forms are equal.
            assert_eq!(day_name_with_article_in(month, day, "zh"), name);
        }
    }
}
