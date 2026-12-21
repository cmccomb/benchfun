#![warn(missing_docs)]
#![warn(clippy::pedantic)]

//! The `benchfun` crate provides several common ***bench***marking ***fun***ctions that are commonly
//! used to test new optimization algorithms. More specifically, the function is part of a struct
//! that contains the objective function as well as other important information. Currently a variety
//! of single-objective and multi-objective functions are implemented.

pub mod multi;
pub use multi::*;
pub mod single;
pub use single::*;

/// This is a trait that ensures consistent implementation of single objective benchmark functions
pub trait SingleObjective {
    /// The global minimum on the documented search domain.
    const MINIMUM: f64;

    /// Evaluate the objective function.
    ///
    /// # Panics
    /// Panics for non-finite coordinates or an unsupported dimension. Variable-
    /// dimensional functions require at least one coordinate (Rosenbrock: two).
    fn f(x: Vec<f64>) -> f64;

    /// Return a minimizer for a supported dimension.
    ///
    /// # Panics
    /// Panics when `n` is not a supported dimension. Fixed-dimensional functions
    /// require their exact dimension.
    fn minimizer(n: usize) -> Vec<f64>;

    /// Check the minimizer against `MINIMUM` with a scaled floating-point tolerance.
    ///
    /// # Panics
    /// Panics when the dimension is invalid or the value differs from `MINIMUM`.
    fn check_minimizer(d: usize) {
        assert!(
            (Self::f(Self::minimizer(d)) - Self::MINIMUM).abs()
                <= 1e-12 * Self::MINIMUM.abs().max(1.0)
        );
    }
}

/// This is a trait that ensures consistent implementation of multi-objective benchmark functions
pub trait MultiObjective {
    /// This constant indicates the number of objectives
    const NF: usize;

    /// Evaluate all objectives.
    ///
    /// # Panics
    /// Panics for non-finite coordinates or an unsupported dimension.
    fn f(x: Vec<f64>) -> Vec<f64>;
}

/// This is a trait that ensures consistent implementation of bounded benchmark functions
pub trait Bounded {
    /// The bounds of the canonical optimization problem
    const BOUNDS: (f64, f64);

    /// Check that a nonempty point has finite coordinates inside the bounds.
    #[must_use]
    fn in_bounds(x: Vec<f64>) -> bool {
        !x.is_empty()
            && x.iter().all(|value| {
                value.is_finite() && *value >= Self::BOUNDS.0 && *value <= Self::BOUNDS.1
            })
    }
}

/// This is a trait that ensures consistent implementation of unbounded benchmark functions
pub trait UnBounded {
    /// The bounds of the canonical optimization problem
    const BOUNDS: (f64, f64) = (f64::NEG_INFINITY, f64::INFINITY);

    /// Check that a nonempty point has finite coordinates inside the bounds.
    #[must_use]
    fn in_bounds(x: Vec<f64>) -> bool {
        !x.is_empty() && x.iter().all(|value| value.is_finite())
    }
}

/// This is a trait that ensures consistent implementation of constrained benchmark functions
pub trait Constrained {
    /// This constant indicates a constrained function
    const CONSTRAINED: bool = true;

    /// This constant indicates the number of equality functions
    const NH: usize;

    /// This constant indicates the number of inequality functions
    const NG: usize;

    /// Return equality residuals (`h(x) = 0` is feasible).
    ///
    /// # Panics
    /// Panics for non-finite coordinates or an unsupported dimension.
    fn equality_constraints(x: Vec<f64>) -> Vec<f64>;

    /// Return inequality residuals (`g(x) <= 0` is feasible).
    ///
    /// # Panics
    /// Panics for non-finite coordinates or an unsupported dimension.
    fn inequality_constraints(x: Vec<f64>) -> Vec<f64>;

    /// This is an alias for the equality constraint function
    #[must_use]
    fn h(x: Vec<f64>) -> Vec<f64> {
        Self::equality_constraints(x)
    }

    /// This is an alias for the inequality constraint function
    #[must_use]
    fn g(x: Vec<f64>) -> Vec<f64> {
        Self::inequality_constraints(x)
    }
}

/// This is a trait that ensures consistent implementation of unconstrained benchmark functions
pub trait UnConstrained {
    /// This trait indicates that the function is unconstrained
    const CONSTRAINED: bool = false;
}

/// This is a trait that ensures consistent implementation of N-dimensional benchmark functions
pub trait NDimensional {
    /// This is a constant containing the correct dimensionality for the function
    const D: usize = usize::MAX;

    /// This constant describes a low value to use for testing
    const LOW_D: usize = 2;

    /// This constant describes a high value to use for testing
    const HIGH_D: usize = 137;
}

/// This is a trait that ensures consistent implementation of benchmark functions with fixed dimensionality
pub trait FixedDimensional {
    /// This is a constant containing the correct dimensionality for the function
    const D: usize;

    /// Validate the dimension and finite coordinates.
    ///
    /// # Panics
    /// Panics for an incorrect dimension or non-finite coordinates.
    fn check_input(x: Vec<f64>) {
        assert_eq!(
            x.len(),
            Self::D,
            "A vector with size {} was used with a function of dimensionality {}.",
            x.len(),
            Self::D
        );
        assert!(
            x.iter().all(|value| value.is_finite()),
            "coordinates must be finite"
        );
    }
}

// All public evaluators use the same finite-input contract.
fn check_variable_input(x: &[f64], minimum_dimension: usize) {
    assert!(
        x.len() >= minimum_dimension,
        "expected at least {minimum_dimension} coordinates"
    );
    assert!(
        x.iter().all(|value| value.is_finite()),
        "coordinates must be finite"
    );
}
fn check_dimension(n: usize, minimum: usize) {
    assert!(n >= minimum, "expected at least {minimum} coordinates");
}

#[cfg(test)]
mod lib_tests {
    use super::{Bounded, FixedDimensional};

    struct DummyBounds;

    impl Bounded for DummyBounds {
        const BOUNDS: (f64, f64) = (-1.0, 1.0);
    }

    struct DummyFixed;

    impl FixedDimensional for DummyFixed {
        const D: usize = 2;
    }

    #[test]
    fn bounded_in_bounds_respects_limits() {
        assert!(DummyBounds::in_bounds(vec![0.0, 0.5]));
        assert!(!DummyBounds::in_bounds(vec![2.0, 0.0]));
    }

    #[test]
    #[should_panic(expected = "A vector with size 3 was used with a function of dimensionality 2.")]
    fn fixed_dimensional_panics_on_wrong_length() {
        DummyFixed::check_input(vec![0.0, 1.0, 2.0]);
    }
}
