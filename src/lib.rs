//! ISO 226:2023 equal-loudness contours and the ITU-R BS.1770-5 K-weighting response.
//!
//! Interpolation between ISO 226 tabulated frequencies is a library estimate, not part of the standard.
//! K-weighting returns raw 48 kHz filter gain, without LKFS offset or 1 kHz normalization.
//!
//! ```
//! use nova_isophon::{iso226, k_weighting, Phon};
//! use nova_sonometry::Frequency;
//!
//! let spl = iso226::spl(Frequency::hertz(100.0_f64), Phon::new(40.0)).unwrap();
//! assert!((spl.get() - 64.2).abs() < 0.05);
//!
//! let back = iso226::phon(Frequency::hertz(100.0_f64), spl).unwrap();
//! assert!((back.get() - 40.0).abs() < 1e-6);
//!
//! let gain = k_weighting::response(Frequency::hertz(1_000.0_f64)).unwrap();
//! assert!((gain.get() - 0.6977).abs() < 1e-3);
//! ```

#![no_std]
#![warn(clippy::cognitive_complexity)]

#[cfg(not(any(feature = "std", feature = "libm")))]
compile_error!("enable either the `std` or `libm` feature for math operations");

#[cfg(feature = "std")]
extern crate std;

pub mod iso226;
pub mod k_weighting;
pub mod scalar;
pub mod units;

mod error;

pub use error::Error;
pub use scalar::LookupScalar;
pub use units::{Phon, Spl};
