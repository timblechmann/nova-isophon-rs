//! Scalar float supported by the lookup functions; computed in `f64`.

use core::fmt::Debug;

use nova_sonometry::UnitScalar;

/// Scalar float accepted by [`crate::iso226`] and [`crate::k_weighting`].
pub trait LookupScalar: UnitScalar + Debug + PartialOrd {
    fn to_f64(self) -> f64;
    fn is_finite(self) -> bool;

    /// Tolerance at lookup-range boundaries; covers `f32` input rounding.
    fn range_tolerance(self) -> f64 {
        1e-9
    }
}

impl LookupScalar for f32 {
    #[inline]
    fn to_f64(self) -> f64 {
        f64::from(self)
    }

    #[inline]
    fn is_finite(self) -> bool {
        f32::is_finite(self)
    }

    #[inline]
    fn range_tolerance(self) -> f64 {
        1e-4
    }
}

impl LookupScalar for f64 {
    #[inline]
    fn to_f64(self) -> f64 {
        self
    }

    #[inline]
    fn is_finite(self) -> bool {
        f64::is_finite(self)
    }
}

#[cfg(feature = "std")]
#[inline]
pub(crate) fn cos(value: f64) -> f64 {
    value.cos()
}

#[cfg(all(not(feature = "std"), feature = "libm"))]
#[inline]
pub(crate) fn cos(value: f64) -> f64 {
    libm::cos(value)
}

#[cfg(feature = "std")]
#[inline]
pub(crate) fn sin(value: f64) -> f64 {
    value.sin()
}

#[cfg(all(not(feature = "std"), feature = "libm"))]
#[inline]
pub(crate) fn sin(value: f64) -> f64 {
    libm::sin(value)
}
