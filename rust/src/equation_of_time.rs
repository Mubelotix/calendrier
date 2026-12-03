//! Equation of time from the apparent position of the Sun.
//!
//! The method comes from Jean Meeus, *Astronomical Algorithms*, second edition (1998):
//!
//! - heliocentric position of the Earth from the truncated VSOP87D series of Appendix III
//!   (chapter 32);
//! - geocentric position of the Sun with the FK5 correction, the nutation in longitude and the
//!   aberration (chapter 25);
//! - nutation and obliquity of the ecliptic (chapter 22);
//! - mean sidereal time at Greenwich (chapter 12).
//!
//! The equation of time is the hour angle of the true Sun minus the hour angle of the mean Sun.
//! The hour angle of the mean Sun is `GMST - 15 * (UT - 12 h)`, with the GMST (Greenwich mean
//! sidereal time) of equation 12.4. Meeus equation 28.3 uses the mean longitude of the Sun in
//! TT (Terrestrial Time) instead. That gives the same value when TT and UT (Universal Time) are
//! equal, but it moves the mean Sun by `0.9856 deg/day * delta_t`. For `delta_t` = 700 s (about
//! the year 2300), that is 1.9 s of time. The mean Sun of the GMST follows UT, as mean solar time
//! does, so this module uses the GMST.
//!
//! All the math functions come from `libm`, so the module works in `no_std`.

use core::f64::consts::PI;

/// Julian date of the J2000.0 epoch (2000-01-01 12:00 TT).
const J2000: f64 = 2451545.0;
const DEGREES_TO_RADIANS: f64 = PI / 180.0;
const ARCSECONDS_TO_RADIANS: f64 = PI / (180.0 * 3600.0);
/// The Earth turns 1 degree in 240 seconds of time.
const SECONDS_OF_TIME_PER_DEGREE: f64 = 240.0;

/// One term `A * cos(B + C * tau)` of a VSOP87 series.
/// `A` is in units of 1e-8 radian (or 1e-8 astronomical unit for the radius vector), `B` is in
/// radians and `C` is in radians per Julian millennium.
type Term = (f64, f64, f64);

// Truncated VSOP87D series for the Earth, from Meeus, Appendix III.
// The truncated series give the longitude to about 1 arcsecond.

const L0: [Term; 64] = [
    (175347046.0, 0.0, 0.0),
    (3341656.0, 4.6692568, 6283.0758500),
    (34894.0, 4.62610, 12566.15170),
    (3497.0, 2.7441, 5753.3849),
    (3418.0, 2.8289, 3.5231),
    (3136.0, 3.6277, 77713.7715),
    (2676.0, 4.4181, 7860.4194),
    (2343.0, 6.1352, 3930.2097),
    (1324.0, 0.7425, 11506.7698),
    (1273.0, 2.0371, 529.6910),
    (1199.0, 1.1096, 1577.3435),
    (990.0, 5.233, 5884.927),
    (902.0, 2.045, 26.298),
    (857.0, 3.508, 398.149),
    (780.0, 1.179, 5223.694),
    (753.0, 2.533, 5507.553),
    (505.0, 4.583, 18849.228),
    (492.0, 4.205, 775.523),
    (357.0, 2.920, 0.067),
    (317.0, 5.849, 11790.629),
    (284.0, 1.899, 796.298),
    (271.0, 0.315, 10977.079),
    (243.0, 0.345, 5486.778),
    (206.0, 4.806, 2544.314),
    (205.0, 1.869, 5573.143),
    (202.0, 2.458, 6069.777),
    (156.0, 0.833, 213.299),
    (132.0, 3.411, 2942.463),
    (126.0, 1.083, 20.775),
    (115.0, 0.645, 0.980),
    (103.0, 0.636, 4694.003),
    (102.0, 0.976, 15720.839),
    (102.0, 4.267, 7.114),
    (99.0, 6.21, 2146.17),
    (98.0, 0.68, 155.42),
    (86.0, 5.98, 161000.69),
    (85.0, 1.30, 6275.96),
    (85.0, 3.67, 71430.70),
    (80.0, 1.81, 17260.15),
    (79.0, 3.04, 12036.46),
    (75.0, 1.76, 5088.63),
    (74.0, 3.50, 3154.69),
    (74.0, 4.68, 801.82),
    (70.0, 0.83, 9437.76),
    (62.0, 3.98, 8827.39),
    (61.0, 1.82, 7084.90),
    (57.0, 2.78, 6286.60),
    (56.0, 4.39, 14143.50),
    (56.0, 3.47, 6279.55),
    (52.0, 0.19, 12139.55),
    (52.0, 1.33, 1748.02),
    (51.0, 0.28, 5856.48),
    (49.0, 0.49, 1194.45),
    (41.0, 5.37, 8429.24),
    (41.0, 2.40, 19651.05),
    (39.0, 6.17, 10447.39),
    (37.0, 6.04, 10213.29),
    (37.0, 2.57, 1059.38),
    (36.0, 1.71, 2352.87),
    (36.0, 1.78, 6812.77),
    (33.0, 0.59, 17789.85),
    (30.0, 0.44, 83996.85),
    (30.0, 2.74, 1349.87),
    (25.0, 3.16, 4690.48),
];

const L1: [Term; 34] = [
    (628331966747.0, 0.0, 0.0),
    (206059.0, 2.678235, 6283.075850),
    (4303.0, 2.6351, 12566.1517),
    (425.0, 1.590, 3.523),
    (119.0, 5.796, 26.298),
    (109.0, 2.966, 1577.344),
    (93.0, 2.59, 18849.23),
    (72.0, 1.14, 529.69),
    (68.0, 1.87, 398.15),
    (67.0, 4.41, 5507.55),
    (59.0, 2.89, 5223.69),
    (56.0, 2.17, 155.42),
    (45.0, 0.40, 796.30),
    (36.0, 0.47, 775.52),
    (29.0, 2.65, 7.11),
    (21.0, 5.34, 0.98),
    (19.0, 1.85, 5486.78),
    (19.0, 4.97, 213.30),
    (17.0, 2.99, 6275.96),
    (16.0, 0.03, 2544.31),
    (16.0, 1.43, 2146.17),
    (15.0, 1.21, 10977.08),
    (12.0, 2.83, 1748.02),
    (12.0, 3.26, 5088.63),
    (12.0, 5.27, 1194.45),
    (12.0, 2.08, 4694.00),
    (11.0, 0.77, 553.57),
    (10.0, 1.30, 6286.60),
    (10.0, 4.24, 1349.87),
    (9.0, 2.70, 242.73),
    (9.0, 5.64, 951.72),
    (8.0, 5.30, 2352.87),
    (6.0, 2.65, 9437.76),
    (6.0, 4.67, 4690.48),
];

const L2: [Term; 20] = [
    (52919.0, 0.0, 0.0),
    (8720.0, 1.0721, 6283.0758),
    (309.0, 0.867, 12566.152),
    (27.0, 0.05, 3.52),
    (16.0, 5.19, 26.30),
    (16.0, 3.68, 155.42),
    (10.0, 0.76, 18849.23),
    (9.0, 2.06, 77713.77),
    (7.0, 0.83, 775.52),
    (5.0, 4.66, 1577.34),
    (4.0, 1.03, 7.11),
    (4.0, 3.44, 5573.14),
    (3.0, 5.14, 796.30),
    (3.0, 6.05, 5507.55),
    (3.0, 1.19, 242.73),
    (3.0, 6.12, 529.69),
    (3.0, 0.31, 398.15),
    (3.0, 2.28, 553.57),
    (2.0, 4.38, 5223.69),
    (2.0, 3.75, 0.98),
];

const L3: [Term; 7] = [
    (289.0, 5.844, 6283.076),
    (35.0, 0.0, 0.0),
    (17.0, 5.49, 12566.15),
    (3.0, 5.20, 155.42),
    (1.0, 4.72, 3.52),
    (1.0, 5.30, 18849.23),
    (1.0, 5.97, 242.73),
];

// Meeus gives the phase of the first term of L4 and of L5 as 3.142 and 3.14. VSOP87 gives PI.
const L4: [Term; 3] = [(114.0, PI, 0.0), (8.0, 4.13, 6283.08), (1.0, 3.84, 12566.15)];

const L5: [Term; 1] = [(1.0, PI, 0.0)];

const B0: [Term; 5] = [
    (280.0, 3.199, 84334.662),
    (102.0, 5.422, 5507.553),
    (80.0, 3.88, 5223.69),
    (44.0, 3.70, 2352.87),
    (32.0, 4.00, 1577.34),
];

const B1: [Term; 2] = [(9.0, 3.90, 5507.55), (6.0, 1.73, 5223.69)];

// The radius vector is only necessary for the aberration (20.4898" / R). These largest terms of
// Meeus's series give R to about 1e-4 astronomical unit, which changes the aberration by less
// than 0.003 arcsecond.

const R0: [Term; 5] = [
    (100013989.0, 0.0, 0.0),
    (1670700.0, 3.0984635, 6283.0758500),
    (13956.0, 3.05525, 12566.15170),
    (3084.0, 5.1985, 77713.7715),
    (1628.0, 1.1739, 5753.3849),
];

const R1: [Term; 2] = [(103019.0, 1.107490, 6283.075850), (1721.0, 1.0644, 12566.1517)];

const R2: [Term; 1] = [(4359.0, 5.7846, 6283.0758)];

/// Sums the terms of one VSOP87 series. The result is in radians (or astronomical units).
fn series(terms: &[Term], tau: f64) -> f64 {
    terms.iter().map(|&(a, b, c)| a * libm::cos(b + c * tau)).sum::<f64>() * 1e-8
}

/// Evaluates `s[0] + s[1] * tau + s[2] * tau^2 + ...` with Horner's method.
fn polynomial(series_values: &[f64], tau: f64) -> f64 {
    series_values.iter().rev().fold(0.0, |sum, value| sum * tau + value)
}

/// Nutation in longitude and in obliquity, in radians.
///
/// This is the short series of Meeus, chapter 22, without the 63 terms of the IAU 1980 theory.
/// Its error is less than 0.5" in longitude and 0.1" in obliquity. The equation of time contains
/// the nutation in longitude twice, in the right ascension of the Sun and in the equation of the
/// equinoxes, and the two nearly cancel. These errors change the equation of time by less than
/// 0.01 second.
fn nutation(t: f64) -> (f64, f64) {
    let moon_node = (125.04452 - 1934.136261 * t + 0.0020708 * t * t + t * t * t / 450000.0)
        * DEGREES_TO_RADIANS;
    let sun_longitude = (280.4665 + 36000.7698 * t) * DEGREES_TO_RADIANS;
    let moon_longitude = (218.3165 + 481267.8813 * t) * DEGREES_TO_RADIANS;

    let longitude = -17.20 * libm::sin(moon_node) - 1.32 * libm::sin(2.0 * sun_longitude)
        - 0.23 * libm::sin(2.0 * moon_longitude)
        + 0.21 * libm::sin(2.0 * moon_node);
    let obliquity = 9.20 * libm::cos(moon_node)
        + 0.57 * libm::cos(2.0 * sun_longitude)
        + 0.10 * libm::cos(2.0 * moon_longitude)
        - 0.09 * libm::cos(2.0 * moon_node);

    (longitude * ARCSECONDS_TO_RADIANS, obliquity * ARCSECONDS_TO_RADIANS)
}

/// Mean obliquity of the ecliptic in radians (Meeus, equation 22.2).
/// The error is less than 1" from 1000 to 3000.
fn mean_obliquity(t: f64) -> f64 {
    let arcseconds = 84381.448 - 46.8150 * t - 0.00059 * t * t + 0.001813 * t * t * t;
    arcseconds * ARCSECONDS_TO_RADIANS
}

/// Apparent right ascension of the Sun, in radians.
///
/// - `jd_tt`: Julian date in Terrestrial Time.
/// - `nutation_longitude` and `true_obliquity`: in radians.
fn sun_apparent_right_ascension(jd_tt: f64, nutation_longitude: f64, true_obliquity: f64) -> f64 {
    // Julian millennia and centuries since J2000.0.
    let tau = (jd_tt - J2000) / 365250.0;
    let t = tau * 10.0;

    let earth_longitude = polynomial(
        &[
            series(&L0, tau),
            series(&L1, tau),
            series(&L2, tau),
            series(&L3, tau),
            series(&L4, tau),
            series(&L5, tau),
        ],
        tau,
    );
    let earth_latitude = polynomial(&[series(&B0, tau), series(&B1, tau)], tau);
    let radius = polynomial(&[series(&R0, tau), series(&R1, tau), series(&R2, tau)], tau);

    // Geometric geocentric position of the Sun, in the dynamical frame of VSOP87.
    let longitude = earth_longitude + PI;
    let latitude = -earth_latitude;

    // Conversion to the FK5 frame (Meeus, equation 32.3).
    let lambda = longitude - (1.397 * t + 0.00031 * t * t) * DEGREES_TO_RADIANS;
    let longitude = longitude - 0.09033 * ARCSECONDS_TO_RADIANS;
    let latitude = latitude
        + 0.03916 * (libm::cos(lambda) - libm::sin(lambda)) * ARCSECONDS_TO_RADIANS;

    // Nutation and aberration (Meeus, chapter 25).
    let apparent_longitude =
        longitude + nutation_longitude - 20.4898 / radius * ARCSECONDS_TO_RADIANS;

    // Conversion to equatorial coordinates (Meeus, equation 13.3).
    libm::atan2(
        libm::sin(apparent_longitude) * libm::cos(true_obliquity)
            - libm::tan(latitude) * libm::sin(true_obliquity),
        libm::cos(apparent_longitude),
    )
}

/// Returns the equation of time in seconds: apparent solar time minus mean solar time.
///
/// - `jd_ut`: Julian date in Universal Time (UT1).
/// - `delta_t`: TT - UT1 in seconds.
pub(crate) fn equation_of_time(jd_ut: f64, delta_t: f64) -> f64 {
    let jd_tt = jd_ut + delta_t / 86400.0;
    let t = (jd_tt - J2000) / 36525.0;

    let (nutation_longitude, nutation_obliquity) = nutation(t);
    let true_obliquity = mean_obliquity(t) + nutation_obliquity;
    let right_ascension =
        sun_apparent_right_ascension(jd_tt, nutation_longitude, true_obliquity);

    // Right ascension of the mean Sun: GMST (Meeus, equation 12.4) minus the hour angle of the
    // mean Sun, 15 * (UT - 12 h). J2000.0 is at 12:00, so the hour angle is 360 degrees times
    // the fraction of the day in `days`. Only the remaining part of the daily rate stays.
    let days = jd_ut - J2000;
    let t_ut = days / 36525.0;
    let mean_sun = (280.46061837 + 0.98564736629 * days + 0.000387933 * t_ut * t_ut
        - t_ut * t_ut * t_ut / 38710000.0)
        * DEGREES_TO_RADIANS;

    // The equation of the equinoxes converts the mean sidereal time to the apparent one.
    let equation_of_equinoxes = nutation_longitude * libm::cos(true_obliquity);

    let angle = mean_sun + equation_of_equinoxes - right_ascension;
    // Keep the angle in [-PI, PI).
    let angle = angle - 2.0 * PI * libm::floor((angle + PI) / (2.0 * PI));
    angle / DEGREES_TO_RADIANS * SECONDS_OF_TIME_PER_DEGREE
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Meeus, example 28.a: 1992-10-13 00:00 TD. The result is 13 min 42.6 s (822.6 s) with
    /// the complete VSOP87. With `delta_t` = 0, the mean Sun of the GMST and the mean Sun of
    /// equation 28.3 differ by 0.03 s.
    #[test]
    fn test_meeus_example() {
        let equation = equation_of_time(2448908.5, 0.0);
        assert!((equation - 822.6).abs() < 0.5, "Equation of time: {equation} s");
    }

    /// Meeus, example 25.b: 1992-10-13 00:00 TD. The apparent right ascension of the Sun is
    /// 13h 13m 30.749s (198.378178 degrees) with the complete VSOP87.
    #[test]
    fn test_meeus_right_ascension() {
        let t = (2448908.5 - J2000) / 36525.0;
        let (nutation_longitude, nutation_obliquity) = nutation(t);
        let right_ascension = sun_apparent_right_ascension(
            2448908.5,
            nutation_longitude,
            mean_obliquity(t) + nutation_obliquity,
        ) / DEGREES_TO_RADIANS;
        let right_ascension = right_ascension.rem_euclid(360.0);
        // 0.0002 degree is 0.05 second of time.
        assert!((right_ascension - 198.378178).abs() < 0.0002, "Right ascension: {right_ascension}");
    }
}
