# calendrier

Crate for handling dates in the french Revolutionary calendar.

This is the most precise and correct implementation of the Republican calendar in the world. While most libraries approximate dates using the never-adopted Romme reform or fixed leap-year rules, this crate uses high-precision astronomical calculations to adhere strictly to the original law of the Convention.

## Unrivaled Technical Precision

Paris Apparent Solar Time uses a Rust implementation of the NOVAS 3.1 solar-position and sidereal-time calculations from the U.S. Naval Observatory's Astronomical Applications Department. The solar ephemeris covers approximately 1694–2296; use mean time for dates outside that span.

Without accounting for the Equation of Time, errors in equinox transitions can exceed 20 minutes, leading to incorrect date rollovers. Because apparent solar time is based on the actual position of the sun, the length of a "day" varies slightly throughout the year; consequently, **not every Republican second contains the same amount of SI time when this mode is active**.

Due to the complexity of non-linear time, the solar time implementation is provided as an opt-in via the `solar` Rust feature. By default, the crate uses Mean Time to ensure consistent second durations for applications that prioritize stable time intervals over strict astronomical adherence.

Our implementation has been rigorously validated against historical records:
- **Accuracy**: Our results match precise event timings from the pivotal years 1792 and 1793 with an accuracy better than 90 seconds, far better than alernatives, most of which are off by a day, and the best of them being off by 15 minutes.
- **Range**: It provides correct dates from 1583 to 2999 (years whose equinoxes are astronomically verified). Outside of this range, years will begin to shift by one day every few years because it's impossible to predict where the sun will be.

The equinoxe dates [were collected and computed](https://www.imcce.fr/newsletter/docs/Equinoxe_automne_1583_2999.pdf) by the Observatoire de Paris.

[See this crate in action](https://calendrier.dera.page)

## Usage

Run `cargo run --example today` to know what day it is.

To use it in a library, here is an example:

```rust
use calendrier::*;

let date = DateTime::from_ymd(1, 1, 1); // Calendar starts on september 22nd, 1792
let date_fmt = date.to_string();
assert_eq!(date_fmt.as_str(), "1 Vendémiaire 1");

let ts = date.timestamp(); // Convert to timestamp, number of seconds since republican epoch
assert_eq!(ts, Timestamp { seconds: 0 }); // Timestamps are encapsulated in a struct so that you don't confuse them with unix timestamps

let ts_unix = ts.to_unix(); // Convert to unix timestamp
assert_eq!(ts_unix, -5594228280);
```

## Day names in other languages

Each day of the calendar has a name, such as "Raisin" (grape). The `i18n` feature gives these names in other languages, for a locale that you choose at each call. Each language has its own feature, so your binary only contains the languages that you enable:

| Feature   | Language |
| --------- | -------- |
| `i18n`    | French only |
| `i18n-en` | English |
| `i18n-zh` | Chinese (simplified characters) |

```rust
use calendrier::*;

let date = DateTime::from_ymd(1, 1, 1);
assert_eq!(date.day_name_in("en"), "Grape");
assert_eq!(date.day_name_with_article_in("en-GB"), "of the Grape"); // As in "Day of the Grape"
assert_eq!(date.day_name_in("fr"), "Raisin");
assert_eq!(date.day_name_in("tlh"), "Raisin"); // Languages that are not enabled fall back to French
```

Each file in [`locales/`](locales) names its sources. Most names come from the Wikipedia article of the language. When that article translates a name that differs from the French name of this crate, the file uses the plant or object that Romme describes in the *Annuaire du cultivateur* (1794), and lists these days in its header.

## Calendar specification

> Article premier.
> L’ère des Français compte de la fondation de la république, qui a eu lieu le 22 septembre 1792 de l’ère vulgaire, jour où le soleil est arrivé à l’équinoxe vrai d’automne, en entrant dans le signe de la Balance, à 9 heures 18 minutes 30 secondes du matin pour l’observatoire de Paris.
> 
> II.
> L’ère vulgaire est abolie pour les usages civils.
> 
> III.
> Chaque année commence à minuit, avec le jour où tombe l’équinoxe vrai d’automne pour l’observatoire de Paris.
> 
> IV.
> La première année de la République française a commencé à minuit le 22 septembre 1792, et a fini à minuit, séparant le 21 du 22 septembre 1793.
> 
> V.
> La seconde année a commencé le 22 septembre 1793 à minuit, l’équinoxe vrai d’automne étant arrivé ce jour là, pour l’observatoire de Paris, à 3 heures 11 minutes et 38 secondes du soir.
> 
> VI.
> Le décret qui fixait le commencement de la seconde année au Ier janvier 1793, est rapporté ; tous les actes datés l’an second de la République, passés dans le courant du Ier janvier au 21 septembre inclusivement, sont regardés comme appartenant à la première année de la République.
> 
> VII.
> L’année est divisée en douze mois égaux, de trente jours chacun : après les douze mois suivent cinq jours pour compléter l’année ordinaire ; ces 5 jours n’appartiennent à aucun mois.
> 
> VIII.
> Chaque mois est divisé en trois parties égales, de dix jours chacune, qui sont appelées décades.
> 
> IX.
> Les noms des jours de la décade sont :
> 
> Primedi,
> Duodi,
> Tridi,
> Quartidi,
> Quintidi,
> Sextidi,
> Septidi,
> Octidi,
> Nonidi,
> Décadi.
> 
> Les noms des mois sont :
> 
> Pour l’Automne :
> Vendémiaire,
> Brumaire,
> Frimaire ;
> 
> Pour l’Hiver :
> Nivôse,
> Pluviôse,
> Ventôse ;
> 
> Pour le Printemps :
> Germinal,
> Floréal,
> Prairial ;
> 
> Pour l’Été :
> Messidor,
> Thermidor,
> Fructidor.
> 
> Les cinq derniers jours s’appellent les Sansculotides.
> 
> X.
> L’année ordinaire reçoit un jour de plus, selon que la position de l’équinoxe le comporte, afin de maintenir la coïncidence de l’année civile avec les mouvements célestes. Ce jour, appelé jour de la Révolution, est placé à la fin de l’année et forme le sixième des Sansculotides.
> La période de quatre ans, au bout de laquelle cette addition d’un jour est ordinairement nécessaire, est appelée la Franciade, en mémoire de la révolution qui, après quatre ans d’efforts, a conduit la France au gouvernement républicain. La quatrième année de la Franciade est appelée Sextile.
> 
> XI.
> Le jour, de minuit à minuit, est divisé en 10 parties ou heures, chaque partie en dix autres ; ainsi de suite jusqu’à la plus petite portion commensurable de la durée. La 100e partie de l’heure est appelée minute décimale ; la 100e partie de la minute est appelée seconde décimale. Cet article ne sera de rigueur pour les actes publics, qu’à compter du Ier Vendémiaire, l’an trois de la République.
> 
> XII.
> Le comité d’instruction publique est chargé de faire imprimer en différens formats le nouveau calendrier, avec une instruction simple pour en expliquer les principes et l’usage.
> 
> XIII.
> Le calendrier, ainsi que l’instruction, seront envoyés aux corps administratifs, aux municipalités, aux tribunaux, aux juges-de-paix et à tous les officiers publics, aux armées, aux sociétés populaires et à tous les colléges et écoles. Le conseil exécutif provisoire le fera passer aux ministres, consuls et autres agens de France dans les pays étrangers.
> 
> XIV.
> Tous les actes publics seront datés suivant la nouvelle organisation de l’année.
> 
> XV.
> Les professeurs, les instituteurs et institutrices, les pères et mères de famille, et tous ceux qui dirigent l’éducation des enfans, s’empresseront à leur expliquer le nouveau calendrier, conformément à l’instruction qui y est annexée.
> 
> XVI.
> Tous les quatre ans, ou toutes les franciades, au jour de la révolution, il sera célébré des jeux républicains, en mémoire de la révolution française.

The contradiction between article III and IX is resolved by prioritizing article III, as decided in year 79 by the Commune de Paris.
Indeed, a year isn't exactly 365.25 days long, so Franciades will not always be 365*4+1 days long.

Also as a reminder: Romme's WIP reform was never adopted. It wasn't a good idea anyway. This crate will never implement the reform.
