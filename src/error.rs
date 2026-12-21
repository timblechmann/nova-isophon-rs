use thiserror::Error;

/// Why a lookup failed.
#[derive(Error, Copy, Clone, Debug, Eq, PartialEq)]
pub enum Error {
    /// An input was NaN or infinite.
    #[error("input must be finite")]
    NonFiniteInput,
    /// Frequency lies outside the range covered by the lookup.
    #[error("frequency out of range")]
    FrequencyOutOfRange,
    /// Loudness level lies outside the range covered by the lookup.
    #[error("loudness level out of range")]
    LoudnessOutOfRange,
    /// Result outside the domain of the defining equation.
    #[error("input outside the domain of the defining equation")]
    InvalidDomain,
}
