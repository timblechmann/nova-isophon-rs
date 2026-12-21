//! ISO 226:2023 normal equal-loudness-level contours.
//!
//! Formulae (1)–(2) from Table 1; pure tones, frontal free field, binaural, ages 18–25.
//! Interpolation between tabulated frequencies is a library estimate, not part of the standard.

use nova_sonometry::{Frequency, UnitScalar};

use crate::error::Error;
use crate::scalar::LookupScalar;
use crate::units::{Phon, Spl};

/// Lowest frequency covered by ISO 226:2023, in Hz.
pub const MIN_FREQUENCY_HZ: f64 = 20.0;

/// Highest frequency covered by ISO 226:2023, in Hz.
pub const MAX_FREQUENCY_HZ: f64 = 12_500.0;

/// ISO 266 preferred one-third-octave frequencies tabulated in ISO 226:2023, in Hz.
pub const PREFERRED_FREQUENCIES_HZ: [f64; 29] = [
    20.0, 25.0, 31.5, 40.0, 50.0, 63.0, 80.0, 100.0, 125.0, 160.0, 200.0, 250.0, 315.0, 400.0,
    500.0, 630.0, 800.0, 1000.0, 1250.0, 1600.0, 2000.0, 2500.0, 3150.0, 4000.0, 5000.0, 6300.0,
    8000.0, 10_000.0, 12_500.0,
];

const ALPHA_R: f64 = 0.30;
const THRESHOLD_R_DB: f64 = 2.4;
const REFERENCE_PRESSURE_RATIO_SQ: f64 = 4e-10;
const MIN_PHON: f64 = 20.0;
const MAX_PHON_LOW: f64 = 90.0;
const MAX_PHON_HIGH: f64 = 80.0;
const PHON_LIMIT_BREAK_HZ: f64 = 4_000.0;

/// (frequency Hz, α_f, L_U dB, T_f dB) per ISO 226:2023 Table 1.
const TABLE: [(f64, f64, f64, f64); 29] = [
    (20.0, 0.635, -31.5, 78.1),
    (25.0, 0.602, -27.2, 68.7),
    (31.5, 0.569, -23.1, 59.5),
    (40.0, 0.537, -19.3, 51.1),
    (50.0, 0.509, -16.1, 44.0),
    (63.0, 0.482, -13.1, 37.5),
    (80.0, 0.456, -10.4, 31.5),
    (100.0, 0.433, -8.2, 26.5),
    (125.0, 0.412, -6.3, 22.1),
    (160.0, 0.391, -4.6, 17.9),
    (200.0, 0.373, -3.2, 14.4),
    (250.0, 0.357, -2.1, 11.4),
    (315.0, 0.343, -1.2, 8.6),
    (400.0, 0.330, -0.5, 6.2),
    (500.0, 0.320, 0.0, 4.4),
    (630.0, 0.311, 0.4, 3.0),
    (800.0, 0.303, 0.5, 2.2),
    (1000.0, 0.300, 0.0, 2.4),
    (1250.0, 0.295, -2.7, 3.5),
    (1600.0, 0.292, -4.2, 1.7),
    (2000.0, 0.290, -1.2, -1.3),
    (2500.0, 0.290, 1.4, -4.2),
    (3150.0, 0.289, 2.3, -6.0),
    (4000.0, 0.289, 1.0, -5.4),
    (5000.0, 0.289, -2.3, -1.5),
    (6300.0, 0.293, -7.2, 6.0),
    (8000.0, 0.303, -11.2, 12.6),
    (10_000.0, 0.323, -10.9, 13.9),
    (12_500.0, 0.354, -3.5, 12.3),
];

/// The 29 ISO 266 preferred frequencies as [`Frequency`].
pub fn preferred_frequencies<T: LookupScalar>() -> [Frequency<T>; 29] {
    core::array::from_fn(|i| Frequency::hertz(T::from_f64(PREFERRED_FREQUENCIES_HZ[i])))
}

/// Sound pressure level of a pure tone at `frequency` perceived at `loudness` phon.
///
/// At 1 kHz the result equals `loudness`.
pub fn spl<T: LookupScalar>(frequency: Frequency<T>, loudness: Phon<T>) -> Result<Spl<T>, Error> {
    let freq_hz = checked_frequency(frequency)?;
    if !loudness.get().is_finite() {
        return Err(Error::NonFiniteInput);
    }
    let tolerance = loudness.get().range_tolerance();
    let loudness = loudness.get().to_f64();
    if loudness < MIN_PHON - tolerance || loudness > upper_phon(freq_hz) + tolerance {
        return Err(Error::LoudnessOutOfRange);
    }
    let (alpha_f, l_u, t_f) = params(freq_hz);
    let a_f = pressure_factor(alpha_f)
        * (pow10(ALPHA_R * loudness / 10.0) - pow10(ALPHA_R * THRESHOLD_R_DB / 10.0))
        + pow10(alpha_f * (t_f + l_u) / 10.0);
    if a_f <= 0.0 || !a_f.is_finite() {
        return Err(Error::InvalidDomain);
    }
    let level = 10.0 / alpha_f * a_f.log10() - l_u;
    if !level.is_finite() {
        return Err(Error::InvalidDomain);
    }
    Ok(Spl::new(T::from_f64(level)))
}

/// Loudness level in phon of a pure tone at `frequency` and sound pressure `level`.
///
/// This is the algebraic inverse of [`spl`].
pub fn phon<T: LookupScalar>(frequency: Frequency<T>, level: Spl<T>) -> Result<Phon<T>, Error> {
    let freq_hz = checked_frequency(frequency)?;
    if !level.get().is_finite() {
        return Err(Error::NonFiniteInput);
    }
    let tolerance = level.get().range_tolerance();
    let level = level.get().to_f64();
    let (alpha_f, l_u, t_f) = params(freq_hz);
    let argument = (pow10(alpha_f * (level + l_u) / 10.0) - pow10(alpha_f * (t_f + l_u) / 10.0))
        / pressure_factor(alpha_f)
        + pow10(ALPHA_R * THRESHOLD_R_DB / 10.0);
    if argument <= 0.0 || !argument.is_finite() {
        return Err(Error::InvalidDomain);
    }
    let loudness = 10.0 / ALPHA_R * argument.log10();
    if !loudness.is_finite() {
        return Err(Error::InvalidDomain);
    }
    if loudness < MIN_PHON - tolerance || loudness > upper_phon(freq_hz) + tolerance {
        return Err(Error::LoudnessOutOfRange);
    }
    Ok(Phon::new(T::from_f64(loudness)))
}

/// Hearing threshold `T_f` in dB SPL; not a 0 phon contour.
pub fn threshold<T: LookupScalar>(frequency: Frequency<T>) -> Result<Spl<T>, Error> {
    let freq_hz = checked_frequency(frequency)?;
    Ok(Spl::new(T::from_f64(params(freq_hz).2)))
}

fn checked_frequency<T: LookupScalar>(frequency: Frequency<T>) -> Result<f64, Error> {
    if !frequency.get().is_finite() {
        return Err(Error::NonFiniteInput);
    }
    let freq_hz = frequency.get().to_f64();
    if !(MIN_FREQUENCY_HZ..=MAX_FREQUENCY_HZ).contains(&freq_hz) {
        return Err(Error::FrequencyOutOfRange);
    }
    Ok(freq_hz)
}

fn upper_phon(freq_hz: f64) -> f64 {
    if freq_hz <= PHON_LIMIT_BREAK_HZ {
        MAX_PHON_LOW
    } else {
        MAX_PHON_HIGH
    }
}

/// `(p_0 / 1 Pa)^(2(α_r − α_f))` from ISO 226:2023 Formula (1).
fn pressure_factor(alpha_f: f64) -> f64 {
    powf(REFERENCE_PRESSURE_RATIO_SQ, ALPHA_R - alpha_f)
}

/// Interpolated `(α_f, L_U, T_f)`, linear in `log10(freq_hz)`; caller guarantees in-range finite `freq_hz`.
fn params(freq_hz: f64) -> (f64, f64, f64) {
    let log_f = freq_hz.log10();
    for window in TABLE.windows(2) {
        let (f0, alpha0, l_u0, t0) = window[0];
        let (f1, alpha1, l_u1, t1) = window[1];
        if freq_hz <= f1 {
            let t = (log_f - f0.log10()) / (f1.log10() - f0.log10());
            return (
                alpha0 + t * (alpha1 - alpha0),
                l_u0 + t * (l_u1 - l_u0),
                t0 + t * (t1 - t0),
            );
        }
    }
    let last = TABLE[TABLE.len() - 1];
    (last.1, last.2, last.3)
}

#[inline]
fn pow10(exponent: f64) -> f64 {
    exponent.exp10()
}

#[inline]
fn powf(base: f64, exponent: f64) -> f64 {
    (base.log10() * exponent).exp10()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hz(value: f64) -> Frequency<f64> {
        Frequency::hertz(value)
    }

    #[test]
    fn annex_b_forward_40_phon() {
        // ISO 226:2023 Annex B Table B.1, 40 phon row (printed to 0.1 dB).
        let expected = [
            99.7, 93.9, 88.2, 82.7, 77.8, 73.0, 68.3, 64.2, 60.4, 56.6, 53.3, 50.3, 47.6, 45.1,
            43.1, 41.4, 40.0, 40.0, 41.8, 42.6, 39.2, 36.6, 35.5, 36.7, 40.1, 45.8, 51.6, 54.4,
            51.3,
        ];
        for (&freq, &want) in PREFERRED_FREQUENCIES_HZ.iter().zip(&expected) {
            let got = spl(hz(freq), Phon::new(40.0)).unwrap().get();
            assert!(
                (got - want).abs() <= 0.051,
                "{freq} Hz: got {got}, want {want}"
            );
        }
    }

    #[test]
    fn annex_b_inverse_spots() {
        // ISO 226:2023 Annex B Table B.2 spots within the specified range.
        for (freq, level, want) in [
            (20.0, 90.0, 20.8),
            (200.0, 40.0, 24.7),
            (1000.0, 60.0, 60.0),
            (3150.0, 40.0, 44.3),
            (4000.0, 80.0, 81.5),
            (12_500.0, 50.0, 38.5),
        ] {
            let got = phon(hz(freq), Spl::new(level)).unwrap().get();
            assert!(
                (got - want).abs() <= 0.051,
                "{freq} Hz {level} dB: got {got}, want {want}"
            );
        }
    }

    #[test]
    fn spl_equals_phon_at_1khz() {
        for level in [20.0, 40.0, 60.0, 80.0, 90.0] {
            let got = spl(hz(1000.0), Phon::new(level)).unwrap().get();
            assert!((got - level).abs() < 1e-9, "{level} phon -> {got}");
        }
    }

    #[test]
    fn threshold_table_values() {
        assert!((threshold(hz(20.0)).unwrap().get() - 78.1).abs() < 1e-9);
        assert!((threshold(hz(1000.0)).unwrap().get() - 2.4).abs() < 1e-9);
        assert!((threshold(hz(3150.0)).unwrap().get() - (-6.0)).abs() < 1e-9);
        assert!((threshold(hz(12_500.0)).unwrap().get() - 12.3).abs() < 1e-9);
    }

    #[test]
    fn inverse_roundtrip() {
        for &freq in &PREFERRED_FREQUENCIES_HZ {
            for level in [20.0, 40.0, 60.0, 80.0] {
                let level_spl = spl(hz(freq), Phon::new(level)).unwrap();
                let back = phon(hz(freq), level_spl).unwrap().get();
                assert!(
                    (back - level).abs() < 1e-6,
                    "{freq} Hz {level} phon -> {back}"
                );
            }
            if freq <= 4000.0 {
                let level_spl = spl(hz(freq), Phon::new(90.0)).unwrap();
                let back = phon(hz(freq), level_spl).unwrap().get();
                assert!((back - 90.0).abs() < 1e-6, "{freq} Hz 90 phon -> {back}");
            }
        }
    }

    #[test]
    fn interpolation_is_linear_in_log_frequency() {
        let mid = (1000.0_f64 * 1250.0).sqrt();
        let (alpha, l_u, t_f) = params(mid);
        assert!((alpha - 0.2975).abs() < 1e-12, "alpha {alpha}");
        assert!((l_u - (-1.35)).abs() < 1e-12, "L_U {l_u}");
        assert!((t_f - 2.95).abs() < 1e-12, "T_f {t_f}");
        assert_eq!(params(1000.0), (0.300, 0.0, 2.4));
        assert_eq!(params(20.0), (0.635, -31.5, 78.1));
    }

    #[test]
    fn out_of_range_is_error() {
        for freq in [0.0, 19.9, 12_500.1, 20_000.0, -100.0] {
            assert_eq!(
                spl(hz(freq), Phon::new(40.0)),
                Err(Error::FrequencyOutOfRange),
                "{freq} Hz"
            );
            assert_eq!(
                threshold(hz(freq)),
                Err(Error::FrequencyOutOfRange),
                "{freq} Hz"
            );
        }
        assert_eq!(
            spl(hz(1000.0), Phon::new(19.9)),
            Err(Error::LoudnessOutOfRange)
        );
        assert_eq!(
            spl(hz(1000.0), Phon::new(90.1)),
            Err(Error::LoudnessOutOfRange)
        );
        // 80 phon ceiling above 4 kHz, including the 4–5 kHz gap.
        assert_eq!(
            spl(hz(5000.0), Phon::new(80.1)),
            Err(Error::LoudnessOutOfRange)
        );
        assert_eq!(
            spl(hz(4500.0), Phon::new(90.0)),
            Err(Error::LoudnessOutOfRange)
        );
        assert!(spl(hz(4000.0), Phon::new(90.0)).is_ok());
        // Inverse: 10 dB SPL at 1 kHz is 10 phon, below the specified range.
        assert_eq!(
            phon(hz(1000.0), Spl::new(10.0)),
            Err(Error::LoudnessOutOfRange)
        );
    }

    #[test]
    fn non_finite_is_error() {
        assert_eq!(
            spl(hz(f64::NAN), Phon::new(40.0)),
            Err(Error::NonFiniteInput)
        );
        assert_eq!(
            spl(hz(1000.0), Phon::new(f64::INFINITY)),
            Err(Error::NonFiniteInput)
        );
        assert_eq!(
            phon(hz(1000.0), Spl::new(f64::NAN)),
            Err(Error::NonFiniteInput)
        );
    }

    #[test]
    fn f32_matches_f64() {
        let wide = spl(hz(100.0), Phon::new(40.0)).unwrap().get();
        let narrow = spl(Frequency::hertz(100.0_f32), Phon::new(40.0_f32))
            .unwrap()
            .get();
        assert!(
            (f64::from(narrow) - wide).abs() < 1e-3,
            "{narrow} vs {wide}"
        );
        let back = phon(Frequency::hertz(100.0_f32), Spl::new(narrow))
            .unwrap()
            .get();
        assert!((back - 40.0).abs() < 1e-3, "{back}");
    }

    #[test]
    fn preferred_frequencies_match_table() {
        let frequencies = preferred_frequencies::<f64>();
        assert_eq!(frequencies.len(), 29);
        assert_eq!(frequencies[0].get(), MIN_FREQUENCY_HZ);
        assert_eq!(frequencies[28].get(), MAX_FREQUENCY_HZ);
    }
}
