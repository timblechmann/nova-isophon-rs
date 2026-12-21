//! Loudness-level and sound-pressure-level units.

use nova_sonometry::Decibel;

/// Loudness level in phon; equals dB SPL of an equally loud 1 kHz tone.
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct Phon<T>(pub T);

/// Sound pressure level in dB SPL, relative to 20 µPa.
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct Spl<T>(pub T);

impl<T: Copy> Phon<T> {
    #[inline]
    pub const fn new(value: T) -> Self {
        Self(value)
    }

    #[inline]
    pub const fn get(self) -> T {
        self.0
    }
}

impl<T: Copy> Spl<T> {
    #[inline]
    pub const fn new(value: T) -> Self {
        Self(value)
    }

    #[inline]
    pub const fn get(self) -> T {
        self.0
    }

    /// Same numeric value as `Decibel`; caller asserts dB SPL re 20 µPa context.
    #[inline]
    pub fn to_decibel(self) -> Decibel<T> {
        Decibel(self.0)
    }

    /// Same numeric value; caller asserts `db` is dB SPL re 20 µPa.
    #[inline]
    pub fn from_decibel(db: Decibel<T>) -> Self {
        Self(db.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spl_decibel_roundtrip() {
        let spl = Spl::new(64.2_f64);
        assert_eq!(spl.to_decibel().get(), 64.2);
        assert_eq!(Spl::from_decibel(spl.to_decibel()), spl);
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde_round_trips() {
        use nova_sonometry::{Decibel, Frequency};

        let phon = Phon::new(40.0_f64);
        assert_eq!(serde_json::to_string(&phon).unwrap(), "40.0");
        assert_eq!(serde_json::from_str::<Phon<f64>>("40.0").unwrap(), phon);

        let spl = Spl::new(64.2_f32);
        assert_eq!(
            serde_json::from_str::<Spl<f32>>(&serde_json::to_string(&spl).unwrap()).unwrap(),
            spl
        );

        assert!(serde_json::from_str::<Phon<f64>>("\"loud\"").is_err());
        assert!(serde_json::from_str::<Spl<f64>>("{\"value\":64.2}").is_err());

        let freq = Frequency::hertz(440.0_f64);
        assert_eq!(serde_json::to_string(&freq).unwrap(), "440.0");
        assert_eq!(
            serde_json::from_str::<Frequency<f64>>("440.0").unwrap(),
            freq
        );

        let db = Decibel::new(-6.5_f32);
        assert_eq!(
            serde_json::from_str::<Decibel<f32>>(&serde_json::to_string(&db).unwrap()).unwrap(),
            db
        );
    }
}
