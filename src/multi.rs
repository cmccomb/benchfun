//! This module contains multi-objective functions

use std::f64::consts::{FRAC_PI_2, PI};

use crate::{Bounded, Constrained, FixedDimensional, MultiObjective, NDimensional, UnConstrained};

/// ZDT1, a two-objective problem with a convex Pareto front.
///
/// Requires at least two variables in `[0, 1]`. The conventional dimension is 30.
/// See <https://pymoo.org/problems/multi/zdt.html>.
pub struct Zdt1;

impl NDimensional for Zdt1 {}
impl UnConstrained for Zdt1 {}
impl Bounded for Zdt1 {
    const BOUNDS: (f64, f64) = (0.0, 1.0);
}
impl MultiObjective for Zdt1 {
    const NF: usize = 2;

    fn f(x: Vec<f64>) -> Vec<f64> {
        let g = zdt_scale(&x);
        vec![x[0], g * (1.0 - (x[0] / g).sqrt())]
    }
}

impl Zdt1 {
    /// Exact Pareto-front objective values for a first objective in `[0, 1]`.
    ///
    /// # Panics
    /// Panics if `first` is not finite or lies outside `[0, 1]`.
    #[must_use]
    pub fn pareto_front(first: f64) -> [f64; 2] {
        assert!(first.is_finite() && (0.0..=1.0).contains(&first));
        [first, 1.0 - first.sqrt()]
    }
}

/// ZDT3, a two-objective problem with five disconnected Pareto-front segments.
///
/// Requires at least two variables in `[0, 1]`. The conventional dimension is 30.
/// See <https://pymoo.org/problems/multi/zdt.html#zdt3>.
pub struct Zdt3;

impl NDimensional for Zdt3 {}
impl UnConstrained for Zdt3 {}
impl Bounded for Zdt3 {
    const BOUNDS: (f64, f64) = (0.0, 1.0);
}
impl MultiObjective for Zdt3 {
    const NF: usize = 2;

    fn f(x: Vec<f64>) -> Vec<f64> {
        let g = zdt_scale(&x);
        vec![x[0], Self::second_objective(x[0], g)]
    }
}

impl Zdt3 {
    /// First-objective intervals of the five Pareto-front segments, with rounded endpoints.
    pub const PARETO_INTERVALS: [(f64, f64); 5] = [
        (0.0, 0.083_001_534_9),
        (0.182_228_780, 0.257_762_363_4),
        (0.409_313_674_8, 0.453_882_104_1),
        (0.618_396_794_4, 0.652_511_703_8),
        (0.823_331_798_3, 0.851_832_865_4),
    ];

    /// Reference objectives at a first objective within [`Self::PARETO_INTERVALS`].
    /// Returns `None` for a gap between segments or a value outside the intervals.
    #[must_use]
    pub fn pareto_front(first: f64) -> Option<[f64; 2]> {
        Self::PARETO_INTERVALS
            .iter()
            .any(|&(start, end)| (start..=end).contains(&first))
            .then(|| [first, Self::second_objective(first, 1.0)])
    }

    fn second_objective(first: f64, g: f64) -> f64 {
        let ratio = first / g;
        g * (1.0 - ratio.sqrt() - ratio * (10.0 * std::f64::consts::PI * first).sin())
    }
}

/// Three-objective DTLZ2, with a Pareto front on the positive octant of the unit sphere.
///
/// Requires at least three variables in `[0, 1]`. Use 12 variables for the
/// conventional three-objective instance with 10 distance variables.
/// See <https://pymoo.org/problems/many/dtlz.html#dtlz2>.
pub struct Dtlz2;

impl NDimensional for Dtlz2 {
    const LOW_D: usize = 3;
}
impl UnConstrained for Dtlz2 {}
impl Bounded for Dtlz2 {
    const BOUNDS: (f64, f64) = (0.0, 1.0);
}

impl MultiObjective for Dtlz2 {
    const NF: usize = 3;

    fn f(x: Vec<f64>) -> Vec<f64> {
        check_unit_box(&x, 3);
        let radius = 1.0
            + x[2..]
                .iter()
                .map(|value| (value - 0.5).powi(2))
                .sum::<f64>();
        Self::front_point(x[0], x[1])
            .map(|objective| radius * objective)
            .to_vec()
    }
}

impl Dtlz2 {
    /// Pareto-front objectives for the first two decision coordinates.
    /// All remaining coordinates of a Pareto-optimal point equal `0.5`.
    ///
    /// # Panics
    /// Panics if either coordinate is outside `[0, 1]` or non-finite.
    #[must_use]
    pub fn pareto_front(first: f64, second: f64) -> [f64; 3] {
        check_unit_box(&[first, second], 2);
        Self::front_point(first, second)
    }

    fn front_point(first: f64, second: f64) -> [f64; 3] {
        let (sin_first, cos_first) = (first * FRAC_PI_2).sin_cos();
        let (sin_second, cos_second) = (second * FRAC_PI_2).sin_cos();
        [cos_first * cos_second, cos_first * sin_second, sin_first]
    }
}

/// Three-objective DTLZ3, with local fronts outside the global unit-sphere front.
///
/// Requires at least three variables in `[0, 1]`. Use 12 variables for the
/// conventional three-objective instance with 10 distance variables.
/// See <https://pymoo.org/problems/many/dtlz.html#dtlz3>.
pub struct Dtlz3;

impl NDimensional for Dtlz3 {
    const LOW_D: usize = 3;
}
impl UnConstrained for Dtlz3 {}
impl Bounded for Dtlz3 {
    const BOUNDS: (f64, f64) = Dtlz2::BOUNDS;
}

impl MultiObjective for Dtlz3 {
    const NF: usize = 3;

    fn f(x: Vec<f64>) -> Vec<f64> {
        check_unit_box(&x, 3);
        let distance: f64 = x[2..]
            .iter()
            .map(|value| {
                let offset = value - 0.5;
                // Use 1 - cos(2t) = 2 sin²(t) to keep small terms near the front.
                offset.powi(2) + 2.0 * (10.0 * PI * offset).sin().powi(2)
            })
            .sum();
        let radius = 1.0 + 100.0 * distance;
        Dtlz2::front_point(x[0], x[1])
            .map(|objective| radius * objective)
            .to_vec()
    }
}

impl Dtlz3 {
    /// Global Pareto-front objectives for the first two decision coordinates.
    /// All remaining coordinates of a Pareto-optimal point equal `0.5`.
    ///
    /// # Panics
    /// Panics if either coordinate is outside `[0, 1]` or non-finite.
    #[must_use]
    pub fn pareto_front(first: f64, second: f64) -> [f64; 3] {
        Dtlz2::pareto_front(first, second)
    }
}

#[allow(clippy::cast_precision_loss)]
fn zdt_scale(x: &[f64]) -> f64 {
    check_unit_box(x, 2);
    1.0 + 9.0 * x[1..].iter().sum::<f64>() / (x.len() - 1) as f64
}

fn check_unit_box(x: &[f64], minimum_dimension: usize) {
    crate::check_variable_input(x, minimum_dimension);
    assert!(
        x.iter().all(|value| (0.0..=1.0).contains(value)),
        "coordinates must be in [0, 1]"
    );
}

/// This is the Chankong-Haimes function.
///
/// The function is borrowed from [here](https://en.wikipedia.org/wiki/Test_functions_for_optimization).
/// This function is specificaly 2 dimensional, and has a Pareto fron that looks like this:
///
/// ![](https://upload.wikimedia.org/wikipedia/commons/thumb/a/a8/Chakong_and_Haimes_function.pdf/page1-796px-Chakong_and_Haimes_function.pdf.jpg)
pub struct ChankongHaimes {}

impl FixedDimensional for ChankongHaimes {
    const D: usize = 2;
}

impl Bounded for ChankongHaimes {
    const BOUNDS: (f64, f64) = (-20.0, 20.0);
}

impl Constrained for ChankongHaimes {
    const NH: usize = 0;
    const NG: usize = 2;

    fn equality_constraints(x: Vec<f64>) -> Vec<f64> {
        Self::check_input(x);
        vec![0.0; Self::NH]
    }

    fn inequality_constraints(x: Vec<f64>) -> Vec<f64> {
        Self::check_input(x.clone());
        let mut fx: Vec<f64> = vec![0.0; Self::NG];
        fx[0] = x[0].powi(2) + x[1].powi(2) - 225.0;
        fx[1] = x[0] - 3.0 * x[1] + 10.0;
        fx
    }
}

impl MultiObjective for ChankongHaimes {
    const NF: usize = 2;

    fn f(x: Vec<f64>) -> Vec<f64> {
        Self::check_input(x.clone());
        let mut fx: Vec<f64> = vec![0.0; Self::NF];
        fx[0] = 2.0 + (x[0] - 2.0).powi(2) + (x[1] - 1.0).powi(2);
        fx[1] = 9.0 * x[0] - (x[1] - 1.0).powi(2);
        fx
    }
}

#[cfg(test)]
mod chankong_haimes_tests {
    use super::{ChankongHaimes as F, Constrained, FixedDimensional, MultiObjective};

    #[test]
    fn check_zero() {
        let x = vec![0.0; F::D];
        let fx = F::f(x.clone());
        let h = F::h(x.clone());
        let g = F::g(x);

        assert_eq!(fx.len(), F::NF);
        assert_eq!(h.len(), F::NH);
        assert_eq!(g.len(), F::NG);
    }

    #[test]
    fn check_one() {
        let x = vec![1.0; F::D];
        let fx = F::f(x.clone());
        let h = F::h(x.clone());
        let g = F::g(x);

        assert_eq!(fx.len(), F::NF);
        assert_eq!(h.len(), F::NH);
        assert_eq!(g.len(), F::NG);
    }
}

/// This is the Fonseca-Fleming function.
///
/// The function is borrowed from [here](https://en.wikipedia.org/wiki/Test_functions_for_optimization).
/// Although the function accepts a vector with an arbitrary number of inputs, this is what the
/// Pareto front looks like in 2D:
///
/// ![](https://upload.wikimedia.org/wikipedia/commons/thumb/5/59/Fonseca_and_Fleming_function.pdf/page1-796px-Fonseca_and_Fleming_function.pdf.jpg)
pub struct FonsecaFlemming {}

impl NDimensional for FonsecaFlemming {}
impl UnConstrained for FonsecaFlemming {}

impl Bounded for FonsecaFlemming {
    const BOUNDS: (f64, f64) = (-4.0, 4.0);
}

impl MultiObjective for FonsecaFlemming {
    const NF: usize = 2;

    #[allow(clippy::cast_precision_loss)]
    fn f(x: Vec<f64>) -> Vec<f64> {
        crate::check_variable_input(&x, 1);
        let mut fx: Vec<f64> = vec![0.0; Self::NF];
        let n = x.len();
        let mut sumxminus: f64 = 0.0;
        let mut sumxplus: f64 = 0.0;
        let nsqrt = (n as f64).sqrt();
        for xi in x {
            sumxminus += (xi - 1.0 / nsqrt).powi(2);
            sumxplus += (xi + 1.0 / nsqrt).powi(2);
        }
        fx[0] = 1.0 - (-sumxminus).exp();
        fx[1] = 1.0 - (-sumxplus).exp();
        fx
    }
}

#[cfg(test)]
mod flemingfonseca_tests {
    use super::{FonsecaFlemming as F, MultiObjective, NDimensional};

    #[test]
    fn check_zero() {
        let fx_low = F::f(vec![0.0; F::LOW_D]);
        let fx_high = F::f(vec![0.0; F::HIGH_D]);

        assert_eq!(fx_low.len(), F::NF);
        assert_eq!(fx_high.len(), F::NF);
    }

    #[test]
    fn check_one() {
        let fx_low = F::f(vec![1.0; F::LOW_D]);
        let fx_high = F::f(vec![1.0; F::HIGH_D]);

        assert_eq!(fx_low.len(), F::NF);
        assert_eq!(fx_high.len(), F::NF);
    }
}

/// This is the Viennet function.
///
/// The function is borrowed from [here](https://en.wikipedia.org/wiki/Test_functions_for_optimization).
/// This function is specifically 2 dimensional, and has a Pareto fron that looks like this:
///
/// ![](https://upload.wikimedia.org/wikipedia/commons/thumb/f/f2/Viennet_function.pdf/page1-796px-Viennet_function.pdf.jpg)
pub struct Viennet {}

impl UnConstrained for Viennet {}

impl FixedDimensional for Viennet {
    const D: usize = 2;
}

impl Bounded for Viennet {
    const BOUNDS: (f64, f64) = (-3.0, 3.0);
}

impl MultiObjective for Viennet {
    const NF: usize = 3;

    fn f(x: Vec<f64>) -> Vec<f64> {
        Self::check_input(x.clone());
        let mut fx: Vec<f64> = vec![0.0; Self::NF];
        let x2y2 = x[0].powi(2) + x[1].powi(2);
        fx[0] = 0.5 * x2y2 + x2y2.sin();
        fx[1] = (3.0 * x[0] - 2.0 * x[1] + 4.0).powi(2) / 8.0
            + (x[0] - x[1] + 1.0).powi(2) / 27.0
            + 15.0;
        fx[2] = 1.0 / (x2y2 + 1.0) - 1.1 * (-x2y2).exp();
        fx
    }
}

#[cfg(test)]
mod viennet_tests {
    use super::{FixedDimensional, MultiObjective, Viennet as F};
    use crate::Bounded;

    #[test]
    fn check_zero() {
        let x = vec![0.0; F::D];
        let fx = F::f(x.clone());

        assert_eq!(fx.len(), F::NF);
        assert!(F::in_bounds(x));
    }

    #[test]
    fn check_one() {
        let x = vec![0.0; F::D];
        let fx = F::f(x.clone());

        assert_eq!(fx.len(), F::NF);
        assert!(F::in_bounds(x));
    }
}
