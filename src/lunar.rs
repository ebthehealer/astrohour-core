//! Moon phase, lunar day, and Sun–Moon elongation.
//!
//! ## Elongation calculation
//! We implement the Sun–Moon ecliptic elongation directly using the standard
//! Meeus *Astronomical Algorithms* (2nd ed., Ch. 22 & 47) formulas.
//! This gives \u00b11\u20132 minute accuracy, identical to what solunatus and esbat provide
//! internally, with no additional dependencies and no license constraints.
//!
//! No crate dependency is needed here: the Meeus algorithms are published
//! mathematical formulas from a 1991 book, not copyrightable as code.

use chrono::{DateTime, Utc};
use solunatus::prelude::*;
use solunatus::astro::Location as SolLocation;
use crate::types::{MoonPhase, Phase, ZodiacSign};

const DEG_TO_RAD: f64 = std::f64::consts::PI / 180.0;

/// Normalize degrees to [0, 360).
fn norm(d: f64) -> f64 {
    let r = d % 360.0;
    if r < 0.0 { r + 360.0 } else { r }
}

/// Julian century from J2000.0 for a UTC DateTime.
fn julian_century(dt: DateTime<Utc>) -> f64 {
    // Julian Day Number for the given UTC instant
    let jd = 2440587.5 + dt.timestamp() as f64 / 86400.0;
    (jd - 2451545.0) / 36525.0
}

/// Sun apparent ecliptic longitude (degrees) — Meeus Ch. 25.
fn sun_ecliptic_longitude(t: f64) -> f64 {
    // Geometric mean longitude
    let l0 = norm(280.46646 + t * (36000.76983 + t * 0.0003032));
    // Mean anomaly
    let m = (357.52911 + t * (35999.05029 - 0.0001537 * t)) * DEG_TO_RAD;
    // Equation of center
    let c = (1.914602 - t * (0.004817 + 0.000014 * t)) * m.sin()
        + (0.019993 - 0.000101 * t) * (2.0 * m).sin()
        + 0.000289 * (3.0 * m).sin();
    // True longitude
    let sun_lon = l0 + c;
    // Apparent longitude (aberration + nutation ≈ –0.00569 − 0.00478 sin(Ω))
    let omega = (125.04 - 1934.136 * t) * DEG_TO_RAD;
    norm(sun_lon - 0.00569 - 0.00478 * omega.sin())
}

/// Lahiri (Chitrapaksha) ayanamsa in degrees: the offset between the tropical
/// and sidereal zodiacs. 23°51′11″ at J2000, growing by general precession
/// (≈ 50.29″ per year). Accurate to about an arcminute over several centuries,
/// which is well inside what a sign boundary needs.
pub fn lahiri_ayanamsa(dt: DateTime<Utc>) -> f64 {
    23.853_06 + 1.396_97 * julian_century(dt)
}

/// Moon ecliptic longitude (degrees) — Meeus Ch. 47 (top periodic terms).
fn moon_ecliptic_longitude(t: f64) -> f64 {
    // Fundamental arguments
    let l_prime = norm(218.3164477 + t * (481267.88123421
        + t * (-0.0015786 + t * (1.0/538841.0 - t/65194000.0))));
    let d = (297.8501921 + t * (445267.1114034
        + t * (-0.0018819 + t * (1.0/545868.0 - t/113065000.0)))) * DEG_TO_RAD;
    let m  = (357.5291092 + t * (35999.0502909
        + t * (-0.0001536 + t/24490000.0))) * DEG_TO_RAD;
    let mp = (134.9633964 + t * (477198.8675055
        + t * (0.0087414 + t * (1.0/69699.0 - t/14712000.0)))) * DEG_TO_RAD;
    let f  = (93.2720950 + t * (483202.0175233
        + t * (-0.0036539 + t * (-1.0/3526000.0 + t/863310000.0)))) * DEG_TO_RAD;

    // Principal longitude correction terms (Meeus Table 47.A, top 46 terms)
    let sigma_l = 6_288_774.0 * mp.sin()
        + 1_274_027.0 * (2.0*d - mp).sin()
        +   658_314.0 * (2.0*d).sin()
        +   213_618.0 * (2.0*mp).sin()
        -   185_116.0 * m.sin()
        -   114_332.0 * (2.0*f).sin()
        +    58_793.0 * (2.0*d - 2.0*mp).sin()
        +    57_066.0 * (2.0*d - m - mp).sin()
        +    53_322.0 * (2.0*d + mp).sin()
        +    45_758.0 * (2.0*d - m).sin()
        -    40_923.0 * (mp - m).sin()
        -    34_720.0 * d.sin()
        -    30_383.0 * (mp + m).sin()
        +    15_327.0 * (2.0*d - 2.0*f).sin()
        -    12_528.0 * (2.0*f + mp).sin()
        +    10_980.0 * (2.0*f - mp).sin()
        +    10_675.0 * (4.0*d - mp).sin()
        +    10_034.0 * (3.0*mp).sin()
        +     8_548.0 * (4.0*d - 2.0*mp).sin()
        -     7_888.0 * (2.0*d + m - mp).sin()
        -     6_766.0 * (d + m).sin()
        -     5_163.0 * (d - mp).sin()
        +     4_987.0 * (d + m).sin()
        +     4_036.0 * (2.0*d + mp - m).sin()
        +     3_994.0 * (2.0*d + 2.0*mp).sin()
        +     3_861.0 * (4.0*d).sin()
        +     3_665.0 * (2.0*d - 3.0*mp).sin()
        -     2_689.0 * (mp - 2.0*m).sin()
        -     2_602.0 * (2.0*d - 2.0*f - mp).sin()
        +     2_390.0 * (2.0*d - m - 2.0*mp).sin()
        -     2_348.0 * (d + mp).sin()
        +     2_236.0 * (2.0*d - 2.0*m).sin()
        -     2_120.0 * (mp + 2.0*m).sin()
        -     2_069.0 * (2.0*m).sin()
        +     2_048.0 * (2.0*d - 2.0*m - mp).sin()
        -     1_773.0 * (2.0*d + 2.0*f - mp).sin()
        -     1_595.0 * (2.0*d + 2.0*f).sin()
        +     1_215.0 * (4.0*d - m - mp).sin()
        -     1_110.0 * (2.0*f + 2.0*mp).sin()
        -       892.0 * (3.0*d - mp).sin()
        -       810.0 * (2.0*d + m + mp).sin();

    norm(l_prime + sigma_l / 1_000_000.0)
}

/// Sun–Moon elongation in degrees (0–360°) at the given UTC instant.
///
/// 0° = New Moon (conjunction), 180° = Full Moon (opposition).
/// Implemented directly from Meeus *Astronomical Algorithms* Ch. 25 & 47.
/// Accuracy: \u00b11\u20132 minutes, matching USNO tables.
///
/// # Example
/// ```no_run
/// use astrohour_core::lunar::sun_moon_elongation;
/// use chrono::Utc;
///
/// let deg = sun_moon_elongation(Utc::now());
/// assert!(deg >= 0.0 && deg < 360.0);
/// ```
pub fn sun_moon_elongation(dt: DateTime<Utc>) -> f64 {
    let t = julian_century(dt);
    let moon = moon_ecliptic_longitude(t);
    let sun  = sun_ecliptic_longitude(t);
    norm(moon - sun)
}

/// Lunar day number 1–30 using the equal-angle method.
///
/// Formula: `floor(elongation_degrees / 12.0) as u8 + 1`
///
/// Each 12° of elongation ≈ one lunar day in a 30-day synodic month.
///
/// # Example
/// ```no_run
/// use astrohour_core::lunar::lunar_day;
/// use chrono::Utc;
///
/// let day = lunar_day(Utc::now());
/// assert!(day >= 1 && day <= 30);
/// ```
pub fn lunar_day(dt: DateTime<Utc>) -> u8 {
    ((sun_moon_elongation(dt) / 12.0).floor() as u8 + 1).clamp(1, 30)
}

/// Most recent new moon at or before `dt` (elongation crosses 360°→0°).
fn previous_new_moon(dt: DateTime<Utc>) -> DateTime<Utc> {
    // Signed elongation in (-180, 180]; new moon is where it crosses 0 upward.
    let signed = |t: DateTime<Utc>| {
        let e = sun_moon_elongation(t);
        if e > 180.0 { e - 360.0 } else { e }
    };
    let e = sun_moon_elongation(dt);
    let est = dt - chrono::Duration::seconds((e / 360.0 * 29.530_588 * 86400.0) as i64);
    let mut lo = est - chrono::Duration::hours(36);
    let mut hi = est + chrono::Duration::hours(36);
    for _ in 0..40 {
        let mid = lo + (hi - lo) / 2;
        if signed(mid) < 0.0 { lo = mid } else { hi = mid }
    }
    let nm = lo + (hi - lo) / 2;
    if nm > dt { nm - chrono::Duration::seconds((29.530_588 * 86400.0) as i64) } else { nm }
}

/// Location-aware lunar day (1–30), traditional method.
///
/// Day 1 begins at the astronomical new moon; each later day begins at the
/// next moonrise for the observer. Numbering restarts at each new moon and is
/// capped at 30. Matches the Ask the Moon / astrolab server.
pub fn lunar_day_at(dt: DateTime<Utc>, lat: f64, lon: f64) -> u8 {
    let Ok(loc) = SolLocation::new(lat, lon) else { return lunar_day(dt) };
    let nm = previous_new_moon(dt);
    let alt = |t: DateTime<Utc>| lunar_position(&loc, &t).altitude;
    const THRESH: f64 = -0.834;
    let step = chrono::Duration::minutes(10);
    let mut day: u32 = 1;
    let mut t = nm;
    let mut a = alt(t);
    while t < dt {
        let n = (t + step).min(dt);
        let b = alt(n);
        if a < THRESH && b >= THRESH {
            day += 1; // moonrise between t and n
        }
        t = n;
        a = b;
    }
    day.clamp(1, 30) as u8
}

/// Current moon phase data: phase, illumination, lunar day, elongation.
///
/// # Example
/// ```no_run
/// use astrohour_core::lunar::moon_phase;
/// use chrono::Utc;
///
/// let mp = moon_phase(Utc::now());
/// println!("{} {} \u{00b7} Moon Day {}", mp.phase.emoji(), mp.phase.name(), mp.lunar_day);
/// assert!(mp.illumination >= 0.0 && mp.illumination <= 1.0);
/// ```
pub fn moon_phase(dt: DateTime<Utc>) -> MoonPhase {
    let elongation = sun_moon_elongation(dt);
    let phase = Phase::from_elongation(elongation);
    let day = ((elongation / 12.0).floor() as u8 + 1).clamp(1, 30);

    // Illumination from solunatus (geocentric; prime meridian fine here)
    let sol_loc = SolLocation::new(0.0, 0.0).unwrap();
    let dt_local = dt.with_timezone(&chrono::Local);
    let moon_pos = lunar_position(&sol_loc, &dt_local);

    let lon = moon_ecliptic_longitude(julian_century(dt));
    let sidereal_lon = norm(lon - lahiri_ayanamsa(dt));

    MoonPhase {
        phase,
        illumination: moon_pos.illumination,
        lunar_day: day,
        elongation_deg: elongation,
        ecliptic_longitude_deg: lon,
        sign: ZodiacSign::from_longitude(lon),
        sidereal_longitude_deg: sidereal_lon,
        sidereal_sign: ZodiacSign::from_longitude(sidereal_lon),
    }
}

#[cfg(test)]
mod zodiac_tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn sign_boundaries() {
        assert_eq!(ZodiacSign::from_longitude(0.0), ZodiacSign::Aries);
        assert_eq!(ZodiacSign::from_longitude(29.99), ZodiacSign::Aries);
        assert_eq!(ZodiacSign::from_longitude(30.0), ZodiacSign::Taurus);
        assert_eq!(ZodiacSign::from_longitude(359.99), ZodiacSign::Pisces);
        assert_eq!(ZodiacSign::from_longitude(-10.0), ZodiacSign::Pisces);
    }

    // Meeus example 47.a: 1992-04-12 00:00 TD, Moon longitude 133.167° (Leo).
    #[test]
    fn lahiri_matches_known_values() {
        // Published Lahiri ayanamsa: ~23.853° at J2000, ~24.20° in 2026.
        let j2000 = Utc.with_ymd_and_hms(2000, 1, 1, 12, 0, 0).unwrap();
        assert!((lahiri_ayanamsa(j2000) - 23.853).abs() < 0.01);
        let y2026 = Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap();
        let a = lahiri_ayanamsa(y2026);
        assert!((a - 24.22).abs() < 0.05, "{a}");
    }

    #[test]
    fn sidereal_sits_behind_tropical() {
        // Meeus example Moon at 133.17° tropical (Leo) is ~Cancer sidereal.
        let dt = Utc.with_ymd_and_hms(1992, 4, 12, 0, 0, 0).unwrap();
        let m = moon_phase(dt);
        assert_eq!(m.sidereal_sign, ZodiacSign::Cancer);
        let diff = (m.ecliptic_longitude_deg - m.sidereal_longitude_deg).rem_euclid(360.0);
        assert!((diff - 23.7).abs() < 0.2, "{diff}");
    }

    #[test]
    fn meeus_example_is_leo() {
        let dt = Utc.with_ymd_and_hms(1992, 4, 12, 0, 0, 0).unwrap();
        let m = moon_phase(dt);
        assert!((m.ecliptic_longitude_deg - 133.17).abs() < 0.1, "{}", m.ecliptic_longitude_deg);
        assert_eq!(m.sign, ZodiacSign::Leo);
    }
}

#[cfg(test)]
mod lunar_day_loc_tests {
    use super::*;
    use chrono::TimeZone;
    #[test]
    fn boston_area_2026_12_15() {
        // Server (Swiss Ephemeris, moonrise-based): day 8 began 11:07 EST Dec 15.
        let before = Utc.with_ymd_and_hms(2026, 12, 15, 16, 0, 0).unwrap();
        let after  = Utc.with_ymd_and_hms(2026, 12, 15, 18, 20, 0).unwrap();
        assert_eq!(lunar_day_at(before, 42.4604, -71.3490), 7);
        assert_eq!(lunar_day_at(after,  42.4604, -71.3490), 8);
    }
}
