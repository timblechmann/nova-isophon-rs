//! ITU-R BS.1770-5 K-weighting frequency response at the 48 kHz reference rate.
//!
//! Raw gain from the published Annex 1 coefficients: no LKFS offset, no 1 kHz normalization. DC is −∞ dB.

use nova_sonometry::{Decibel, Frequency, SampleRate, UnitScalar};

use crate::error::Error;
use crate::scalar::{LookupScalar, cos, sin};

/// Sample rate at which BS.1770-5 specifies the coefficients, in Hz.
pub const REFERENCE_SAMPLE_RATE_HZ: f64 = 48_000.0;
/// Highest frequency of the response (Nyquist at 48 kHz), in Hz.
pub const MAX_FREQUENCY_HZ: f64 = REFERENCE_SAMPLE_RATE_HZ / 2.0;

/// Stage 1 (head-effect shelving) coefficients `(b0, b1, b2, a1, a2)`.
const STAGE_1: ([f64; 3], [f64; 3]) = (
    [1.53512485958697, -2.69169618940638, 1.19839281085285],
    [1.0, -1.69065929318241, 0.73248077421585],
);

/// Stage 2 (RLB high-pass) coefficients `(b0, b1, b2, a1, a2)`.
const STAGE_2: ([f64; 3], [f64; 3]) =
    ([1.0, -2.0, 1.0], [1.0, -1.99004745483398, 0.99007225036621]);

/// K-weighting gain at `frequency` at the 48 kHz reference rate.
pub fn response<T: LookupScalar>(frequency: Frequency<T>) -> Result<Decibel<T>, Error> {
    if !frequency.get().is_finite() {
        return Err(Error::NonFiniteInput);
    }
    let freq_hz = frequency.get().to_f64();
    if !(0.0..=MAX_FREQUENCY_HZ).contains(&freq_hz) {
        return Err(Error::FrequencyOutOfRange);
    }
    if freq_hz == 0.0 {
        return Ok(Decibel::new(T::from_f64(f64::NEG_INFINITY)));
    }
    let omega = Frequency::hertz(freq_hz)
        .to_radians_per_sample(SampleRate::new(Frequency::hertz(REFERENCE_SAMPLE_RATE_HZ)))
        .get();
    let gain_db = 10.0
        * (stage_log10_magnitude_sq(STAGE_1, omega)? + stage_log10_magnitude_sq(STAGE_2, omega)?);
    if !gain_db.is_finite() {
        return Err(Error::InvalidDomain);
    }
    Ok(Decibel::new(T::from_f64(gain_db)))
}

fn stage_log10_magnitude_sq(stage: ([f64; 3], [f64; 3]), omega: f64) -> Result<f64, Error> {
    let (b, a) = stage;
    let numerator = magnitude_sq(b, omega);
    let denominator = magnitude_sq(a, omega);
    let ratio = numerator / denominator;
    if ratio <= 0.0 || !ratio.is_finite() {
        return Err(Error::InvalidDomain);
    }
    Ok(<f64 as UnitScalar>::log10(ratio))
}

/// Squared magnitude of `c0 + c1·z⁻¹ + c2·z⁻²` at `z = e^{jω}`.
fn magnitude_sq(coefficients: [f64; 3], omega: f64) -> f64 {
    let cos_w = cos(omega);
    let sin_w = sin(omega);
    let cos_2w = cos(2.0 * omega);
    let sin_2w = sin(2.0 * omega);
    let real = coefficients[0] + coefficients[1] * cos_w + coefficients[2] * cos_2w;
    let imag = -(coefficients[1] * sin_w + coefficients[2] * sin_2w);
    real * real + imag * imag
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hz(value: f64) -> Frequency<f64> {
        Frequency::hertz(value)
    }

    #[test]
    fn reference_response() {
        // Independent complex-transfer-function evaluation of the published
        // 48 kHz coefficients.
        for (freq, want) in [
            (20.0, -13.27537),
            (100.0, -1.13350),
            (997.0, 0.69101),
            (1000.0, 0.69770),
            (4000.0, 3.96800),
            (10_000.0, 4.04188),
            (24_000.0, 4.04312),
        ] {
            let got = response(hz(freq)).unwrap().get();
            assert!(
                (got - want).abs() < 1e-3,
                "{freq} Hz: got {got}, want {want}"
            );
        }
    }

    #[test]
    fn dc_is_negative_infinity() {
        let got = response(hz(0.0)).unwrap().get();
        assert!(got.is_infinite() && got < 0.0, "{got}");
    }

    #[test]
    fn out_of_range_is_error() {
        for freq in [-100.0, 24_000.1, 48_000.0] {
            assert_eq!(
                response(hz(freq)),
                Err(Error::FrequencyOutOfRange),
                "{freq} Hz"
            );
        }
        assert_eq!(response(hz(f64::NAN)), Err(Error::NonFiniteInput));
        assert_eq!(response(hz(f64::INFINITY)), Err(Error::NonFiniteInput));
    }

    #[test]
    fn f32_matches_f64() {
        let wide = response(hz(1000.0)).unwrap().get();
        let narrow = response(Frequency::hertz(1000.0_f32)).unwrap().get();
        assert!(
            (f64::from(narrow) - wide).abs() < 1e-3,
            "{narrow} vs {wide}"
        );
    }
}
