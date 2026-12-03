//! The reduced-accuracy, geocentric solar path from USNO NOVAS C3.1.

use super::{ephemeris, nutation};

pub(super) const J2000: f64 = 2451545.0;
pub(super) const DAYS_PER_CENTURY: f64 = 36525.0;
pub(super) const ARCSEC_TO_RAD: f64 = 4.84813681109536e-6;
pub(super) const J2000_OBLIQUITY: f64 = 84381.406; // arcseconds

pub(super) fn gregorian_year_month(jd: f64) -> (isize, usize) {
    // NOVAS cal_date (Fliegel–Van Flandern). Preserve its signed-short outputs.
    let mut k = (jd + 0.5) as i64 + 68569;
    let n = 4 * k / 146097;
    k -= (146097 * n + 3) / 4;
    let m = 4000 * (k + 1) / 1461001;
    k = k - 1461 * m / 4 + 31;
    let month = 80 * k / 2447;
    let year_adjustment = month / 11;
    let year = 100 * (n - 49) + m + year_adjustment;
    let month = month + 2 - 12 * year_adjustment;
    (year as i16 as isize, month as i16 as usize)
}

pub(super) fn sidereal_time_and_sun_ra(jd_ut1: f64, jd_tt: f64) -> (f64, f64) {
    // Approximate TDB − TT in seconds (USNO Circular 179, eq. 2.6).
    let t = (jd_tt - J2000) / DAYS_PER_CENTURY;
    let tdb_offset = 0.001657 * (628.3076 * t + 6.2401).sin()
        + 0.000022 * (575.3385 * t + 4.2970).sin()
        + 0.000014 * (1256.6152 * t + 6.1969).sin()
        + 0.000005 * (606.9777 * t + 4.0212).sin()
        + 0.000005 * (52.9691 * t + 0.4444).sin()
        + 0.000002 * (21.3299 * t + 5.5431).sin()
        + 0.000010 * t * (628.3076 * t + 4.2490).sin();
    let jd_tdb = jd_tt + tdb_offset / 86400.0;
    let t = (jd_tdb - J2000) / DAYS_PER_CENTURY;

    let (nutation_longitude, nutation_obliquity, complementary_terms) = nutation::angles(t);
    let mean_obliquity =
        ((((-0.0000000434 * t - 0.000000576) * t + 0.00200340) * t - 0.0001831) * t - 46.836769)
            * t
            + J2000_OBLIQUITY;
    let equation_of_equinoxes =
        nutation_longitude * (mean_obliquity * ARCSEC_TO_RAD).cos() + complementary_terms;

    // Earth rotation angle in degrees. Splitting UT1 preserves precision.
    let whole = jd_ut1.floor();
    let fraction = jd_ut1 - whole;
    let rotation = 0.7790572732640 + 0.00273781191135448 * (whole - J2000);
    let rotation = (rotation + 0.00273781191135448 * fraction + fraction).rem_euclid(1.0) * 360.0;
    let precession_in_ra =
        ((((-0.0000000368 * t - 0.000029956) * t - 0.00000044) * t + 1.3915817) * t + 4612.156534)
            * t
            + 0.014506;
    let gast =
        (rotation + (precession_in_ra + equation_of_equinoxes) / 3600.0).rem_euclid(360.0) / 15.0;

    // Outside the analytic ephemeris, the old fallback used the heliocentric
    // Sun vector [0, 0, 0], for which NOVAS returned zero right ascension.
    let sun_ra = ephemeris::sun_with_aberration(jd_tdb).map_or(0.0, |sun| {
        let sun = from_j2000(apply_frame_bias(sun), t);
        let sun = rotate_x(sun, -mean_obliquity * ARCSEC_TO_RAD);
        let sun = rotate_z(sun, nutation_longitude * ARCSEC_TO_RAD);
        let [x, y, _] = rotate_x(sun, (mean_obliquity + nutation_obliquity) * ARCSEC_TO_RAD);
        (y.atan2(x) / ARCSEC_TO_RAD / 54000.0).rem_euclid(24.0)
    });

    (gast, sun_ra)
}

pub(super) fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(super) fn rotate_x([x, y, z]: [f64; 3], angle: f64) -> [f64; 3] {
    let (sin, cos) = angle.sin_cos();
    [x, cos * y - sin * z, sin * y + cos * z]
}

fn rotate_z([x, y, z]: [f64; 3], angle: f64) -> [f64; 3] {
    let (sin, cos) = angle.sin_cos();
    [cos * x - sin * y, sin * x + cos * y, z]
}

// IAU 2006 P03 precession, in the four-angle formulation used by NOVAS.
fn precession_angles(t: f64) -> (f64, f64, f64) {
    let psi = ((((-0.0000000951 * t + 0.000132851) * t - 0.00114045) * t - 1.0790069) * t
        + 5038.481507)
        * t;
    let omega =
        ((((0.0000003337 * t - 0.000000467) * t - 0.00772503) * t + 0.0512623) * t - 0.025754) * t
            + J2000_OBLIQUITY;
    let chi = ((((-0.0000000560 * t + 0.000170663) * t - 0.00121197) * t - 2.3814292) * t
        + 10.556403)
        * t;
    (
        psi * ARCSEC_TO_RAD,
        omega * ARCSEC_TO_RAD,
        chi * ARCSEC_TO_RAD,
    )
}

fn from_j2000(vector: [f64; 3], t: f64) -> [f64; 3] {
    let (psi, omega, chi) = precession_angles(t);
    let vector = rotate_x(vector, -J2000_OBLIQUITY * ARCSEC_TO_RAD);
    let vector = rotate_z(vector, psi);
    let vector = rotate_x(vector, omega);
    rotate_z(vector, -chi)
}

pub(super) fn to_j2000(vector: [f64; 3], t: f64) -> [f64; 3] {
    let (psi, omega, chi) = precession_angles(t);
    let vector = rotate_z(vector, chi);
    let vector = rotate_x(vector, -omega);
    let vector = rotate_z(vector, -psi);
    rotate_x(vector, J2000_OBLIQUITY * ARCSEC_TO_RAD)
}

fn apply_frame_bias(vector: [f64; 3]) -> [f64; 3] {
    // ICRS to dynamical J2000 frame bias (IERS 2003, chapter 5).
    let xi = -0.0166170 * ARCSEC_TO_RAD;
    let eta = -0.0068192 * ARCSEC_TO_RAD;
    let da = -0.01460 * ARCSEC_TO_RAD;
    [
        dot([1.0 - 0.5 * (da * da + xi * xi), da, -xi], vector),
        dot([-da, 1.0 - 0.5 * (da * da + eta * eta), -eta], vector),
        dot([xi, eta, 1.0 - 0.5 * (eta * eta + xi * xi)], vector),
    ]
}
