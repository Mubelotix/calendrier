//! USNO NOVAS C3.1 reduced-accuracy Earth orientation (NU2000K and ee_ct).

use super::astrometry::{ARCSEC_TO_RAD, DAYS_PER_CENTURY};
use std::f64::consts::TAU;

mod terms;
use terms::{LUNI_SOLAR_TERMS, PLANETARY_TERMS};

/// Longitude, obliquity and complementary terms of the equation of the equinoxes, in arcseconds.
pub(super) fn angles(t: f64) -> (f64, f64, f64) {
    let arguments = fundamental_arguments(t);
    let [_, _, f, d, node] = arguments;
    let complementary_terms = 2640.96e-6 * node.sin()
        + 63.52e-6 * (2.0 * node).sin()
        + 11.75e-6 * (2.0 * f - 2.0 * d + 3.0 * node).sin()
        + 11.21e-6 * (2.0 * f - 2.0 * d + node).sin()
        - 4.55e-6 * (2.0 * f - 2.0 * d + 2.0 * node).sin()
        + 2.02e-6 * (2.0 * f + 3.0 * node).sin()
        + 1.98e-6 * (2.0 * f + node).sin()
        - 1.72e-6 * (3.0 * node).sin()
        - 0.87e-6 * t * node.sin();

    // NOVAS passes the date to NU2000K as J2000 plus a day offset.
    let t = (t * DAYS_PER_CENTURY) / DAYS_PER_CENTURY;
    let arguments = fundamental_arguments(t);
    let mut lunar_longitude = 0.0;
    let mut lunar_obliquity = 0.0;
    for &(multipliers, [ps, pst, pc, ec, ect, es]) in LUNI_SOLAR_TERMS.iter().rev() {
        let (sin, cos) = term_angle(multipliers, arguments).sin_cos();
        lunar_longitude += (f64::from(ps) + f64::from(pst) * t) * sin + f64::from(pc) * cos;
        lunar_obliquity += (f64::from(ec) + f64::from(ect) * t) * cos + f64::from(es) * sin;
    }

    let [l, lp, f, d, node] = arguments;
    let planetary_arguments = [
        l,
        lp,
        f,
        d,
        node,
        (4.402608842461 + 2608.790314157421 * t) % TAU, // Mercury
        (3.176146696956 + 1021.328554621099 * t) % TAU,
        (1.753470459496 + 628.307584999142 * t) % TAU,
        (6.203476112911 + 334.061242669982 * t) % TAU,
        (0.599547105074 + 52.969096264064 * t) % TAU,
        (0.874016284019 + 21.329910496032 * t) % TAU,
        (5.481293871537 + 7.478159856729 * t) % TAU,
        (5.311886286677 + 3.813303563778 * t) % TAU, // Neptune
        (0.024380407358 + 0.000005391235 * t) * t,   // general precession in longitude
    ];
    let mut planetary_longitude = 0.0;
    let mut planetary_obliquity = 0.0;
    for &(multipliers, [ps, pc, es, ec]) in PLANETARY_TERMS.iter().rev() {
        let (sin, cos) = term_angle(multipliers, planetary_arguments).sin_cos();
        planetary_longitude += f64::from(ps) * sin + f64::from(pc) * cos;
        planetary_obliquity += f64::from(es) * sin + f64::from(ec) * cos;
    }

    (
        (lunar_longitude + planetary_longitude) * 1e-7,
        (lunar_obliquity + planetary_obliquity) * 1e-7,
        complementary_terms,
    )
}

fn term_angle<const N: usize>(multipliers: [i8; N], arguments: [f64; N]) -> f64 {
    multipliers
        .iter()
        .zip(arguments)
        .map(|(&m, a)| f64::from(m) * a)
        .sum::<f64>()
        % TAU
}

fn fundamental_arguments(t: f64) -> [f64; 5] {
    // Simon et al. (1994): lunar and solar mean anomalies, lunar latitude
    // argument, lunar elongation, and longitude of the ascending node.
    [
        485868.249036 + t * (1717915923.2178 + t * (31.8792 + t * (0.051635 - t * 0.00024470))),
        1287104.79305 + t * (129596581.0481 + t * (-0.5532 + t * (0.000136 - t * 0.00001149))),
        335779.526232 + t * (1739527262.8478 + t * (-12.7512 + t * (-0.001037 + t * 0.00000417))),
        1072260.70369 + t * (1602961601.2090 + t * (-6.3706 + t * (0.006593 - t * 0.00003169))),
        450160.398036 + t * (-6962890.5431 + t * (7.4722 + t * (0.007702 - t * 0.00005939))),
    ]
    .map(|angle| (angle % 1296000.0) * ARCSEC_TO_RAD)
}
