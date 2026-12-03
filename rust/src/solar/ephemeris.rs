//! Analytic Sun–Earth ephemeris from USNO NOVAS C3.1 (solsys3.c).

use super::astrometry::{
    ARCSEC_TO_RAD, DAYS_PER_CENTURY, J2000, J2000_OBLIQUITY, dot, rotate_x, to_j2000,
};
use std::f64::consts::TAU;

const EPHEMERIS_DATES: std::ops::RangeInclusive<f64> = 2340000.5..=2560000.5;
const LIGHT_SPEED: f64 = 173.1446326846693; // AU/day

/// Geocentric apparent Sun vector, still in ICRS (before frame bias, precession and nutation).
pub(super) fn sun_with_aberration(jd: f64) -> Option<[f64; 3]> {
    if !EPHEMERIS_DATES.contains(&jd) {
        return None;
    }

    let sun = sun_barycentric_position_and_velocity(jd);
    let earth_heliocentric = earth_position(jd);
    let before = earth_position(jd - 0.1);
    let after = earth_position(jd + 0.1);
    let earth: [f64; 3] = std::array::from_fn(|i| earth_heliocentric[i] + sun[i][0]);
    let earth_velocity = std::array::from_fn(|i| (after[i] - before[i]) / 0.2 + sun[i][1]);

    // Iterate the Sun's emission time using the Earth at observation time.
    let mut emission = jd - norm(earth_heliocentric) / LIGHT_SPEED;
    for _ in 0..11 {
        if !EPHEMERIS_DATES.contains(&emission) {
            return None;
        }
        let emitted_sun = sun_barycentric_position_and_velocity(emission);
        let ray = std::array::from_fn(|i| emitted_sun[i][0] - earth[i]);
        let light_time = norm(ray) / LIGHT_SPEED;
        let next_emission = jd - light_time;

        if (next_emission - emission).abs() <= 1e-9 {
            // In reduced-accuracy mode the Sun is the only deflecting body.
            // NOVAS skips self-deflection because the ray and the Sun's
            // direction align within its collinearity threshold.
            return Some(aberration(ray, earth_velocity, light_time));
        }
        emission = next_emission;
    }
    None
}

fn norm(vector: [f64; 3]) -> f64 {
    dot(vector, vector).sqrt()
}

fn aberration(ray: [f64; 3], velocity: [f64; 3], light_time: f64) -> [f64; 3] {
    let speed = norm(velocity);
    let beta = speed / LIGHT_SPEED;
    let cos_angle = dot(ray, velocity) / (light_time * LIGHT_SPEED * speed);
    let inverse_gamma = (1.0 - beta * beta).sqrt();
    let p = beta * cos_angle;
    let q = (1.0 + p / (1.0 + inverse_gamma)) * light_time;
    std::array::from_fn(|i| (inverse_gamma * ray[i] + q * velocity[i]) / (1.0 + p))
}

fn earth_position(jd: f64) -> [f64; 3] {
    let u = (jd - J2000) / 3652500.0; // units of 10,000 Julian years
    let t = u * 100.0;
    let mut longitude = 0.0;
    let mut radius = 0.0;
    for [lon_amplitude, radius_amplitude, phase, frequency] in SOLAR_TERMS {
        let (sin, cos) = (phase + frequency * u).sin_cos();
        longitude += lon_amplitude * sin;
        radius += radius_amplitude * cos;
    }

    let longitude = 4.9353929
        + 62833.1961680 * u
        + 1e-7 * longitude
        + (-0.1371679461 - 0.2918293271 * t) * ARCSEC_TO_RAD;
    let distance = 1.0001026 + 1e-7 * radius;
    let obliquity =
        (J2000_OBLIQUITY + (-46.836769 + (-0.0001831 + 0.00200340 * t) * t) * t) * ARCSEC_TO_RAD;
    let (sin, cos) = longitude.rem_euclid(TAU).sin_cos();

    // The heliocentric Earth vector is the negative of the geocentric Sun vector.
    let earth = rotate_x([-distance * cos, -distance * sin, 0.0], obliquity);
    to_j2000(earth, (jd - J2000) / DAYS_PER_CENTURY)
}

/// For each equatorial coordinate, return the Sun's position (AU) and velocity (AU/day).
fn sun_barycentric_position_and_velocity(jd: f64) -> [[f64; 2]; 3] {
    let total_mass = ORBITS
        .iter()
        .fold(1.0 + 5.977e-6, |mass, orbit| mass + 1.0 / orbit[0]);
    let mut position = [0.0; 3];
    let mut velocity = [0.0; 3];
    for [
        inverse_mass,
        axis,
        eccentricity,
        inclination,
        node,
        perihelion,
        lon,
        motion,
    ] in ORBITS
    {
        let (si, ci) = inclination.sin_cos();
        let (sn, cn) = node.sin_cos();
        let (sw, cw) = (perihelion - node).sin_cos();
        let p = [cw * cn - sw * sn * ci, cw * sn + sw * cn * ci, sw * si];
        let q = [-sw * cn - cw * sn * ci, -sw * sn + cw * cn * ci, cw * si];

        let anomaly = (lon + motion * (jd - J2000) - perihelion) % TAU;
        let eccentric_anomaly = anomaly
            + eccentricity * anomaly.sin()
            + 0.5 * eccentricity * eccentricity * (2.0 * anomaly).sin();
        let (sin, cos) = eccentric_anomaly.sin_cos();
        let velocity_factor = motion / (1.0 - eccentricity * cos);
        let minor_axis = axis * (1.0 - eccentricity * eccentricity).sqrt();
        let mass_fraction = 1.0 / (inverse_mass * total_mass);

        for i in 0..3 {
            let a = axis * p[i];
            let b = minor_axis * q[i];
            position[i] -= (a * (cos - eccentricity) + b * sin) * mass_fraction;
            velocity[i] -= velocity_factor * (-a * sin + b * cos) * mass_fraction;
        }
    }

    let obliquity = 23.4392794444_f64.to_radians();
    let position = rotate_x(position, obliquity);
    let velocity = rotate_x(velocity, obliquity);
    std::array::from_fn(|i| [position[i], velocity[i]])
}

// Jupiter, Saturn, Uranus and Neptune (Explanatory Supplement, 1992, p. 316).
// Inverse mass, semi-major axis, eccentricity, inclination, ascending node,
// longitude of perihelion, mean longitude at J2000, and mean daily motion.
#[rustfmt::skip]
const ORBITS: [[f64; 8]; 4] = [
    [1047.349, 5.203363, 0.048393, 0.022782, 1.755036, 0.257503, 0.600470, 1.450138e-3],
    [3497.898, 9.537070, 0.054151, 0.043362, 1.984702, 1.613242, 0.871693, 5.841727e-4],
    [22903.0, 19.191264, 0.047168, 0.013437, 1.295556, 2.983889, 5.466933, 2.047497e-4],
    [19412.2, 30.068963, 0.008586, 0.030878, 2.298977, 0.784898, 5.321160, 1.043891e-4],
];

// Bretagnon & Simon (1986), as used in NOVAS sun_eph.
// Longitude amplitude, radius amplitude, phase, frequency.
#[rustfmt::skip]
const SOLAR_TERMS: [[f64; 4]; 50] = [
    [403406.0, 0.0, 4.721964, 1.621043],
    [195207.0, -97597.0, 5.937458, 62830.348067],
    [119433.0, -59715.0, 1.115589, 62830.821524],
    [112392.0, -56188.0, 5.781616, 62829.634302],
    [3891.0, -1556.0, 5.5474, 125660.5691],
    [2819.0, -1126.0, 1.5120, 125660.9845],
    [1721.0, -861.0, 4.1897, 62832.4766],
    [0.0, 941.0, 1.163, 0.813],
    [660.0, -264.0, 5.415, 125659.310],
    [350.0, -163.0, 4.315, 57533.850],
    [334.0, 0.0, 4.553, -33.931],
    [314.0, 309.0, 5.198, 777137.715],
    [268.0, -158.0, 5.989, 78604.191],
    [242.0, 0.0, 2.911, 5.412],
    [234.0, -54.0, 1.423, 39302.098],
    [158.0, 0.0, 0.061, -34.861],
    [132.0, -93.0, 2.317, 115067.698],
    [129.0, -20.0, 3.193, 15774.337],
    [114.0, 0.0, 2.828, 5296.670],
    [99.0, -47.0, 0.52, 58849.27],
    [93.0, 0.0, 4.65, 5296.11],
    [86.0, 0.0, 4.35, -3980.70],
    [78.0, -33.0, 2.75, 52237.69],
    [72.0, -32.0, 4.50, 55076.47],
    [68.0, 0.0, 3.23, 261.08],
    [64.0, -10.0, 1.22, 15773.85],
    [46.0, -16.0, 0.14, 188491.03],
    [38.0, 0.0, 3.44, -7756.55],
    [37.0, 0.0, 4.37, 264.89],
    [32.0, -24.0, 1.14, 117906.27],
    [29.0, -13.0, 2.84, 55075.75],
    [28.0, 0.0, 5.96, -7961.39],
    [27.0, -9.0, 5.09, 188489.81],
    [27.0, 0.0, 1.72, 2132.19],
    [25.0, -17.0, 2.56, 109771.03],
    [24.0, -11.0, 1.92, 54868.56],
    [21.0, 0.0, 0.09, 25443.93],
    [21.0, 31.0, 5.98, -55731.43],
    [20.0, -10.0, 4.03, 60697.74],
    [18.0, 0.0, 4.27, 2132.79],
    [17.0, -12.0, 0.79, 109771.63],
    [14.0, 0.0, 4.24, -7752.82],
    [13.0, -5.0, 2.01, 188491.91],
    [13.0, 0.0, 2.65, 207.81],
    [13.0, 0.0, 4.98, 29424.63],
    [12.0, 0.0, 0.93, -7.99],
    [10.0, 0.0, 2.21, 46941.14],
    [10.0, 0.0, 3.59, -68.29],
    [10.0, 0.0, 1.50, 21463.25],
    [10.0, -9.0, 2.55, 157208.40],
];
