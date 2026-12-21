//! This module contains single-objective functions

use crate::{
    Bounded, Constrained, FixedDimensional, NDimensional, SingleObjective, UnBounded, UnConstrained,
};

/// This is the Sphere function.
///
/// The function is borrowed from [here](https://en.wikipedia.org/wiki/Test_functions_for_optimization).
/// Although the function accepts a vector with an arbitrary number of inputs, this is what it looks
/// like in 2D:
///
/// ![](https://upload.wikimedia.org/wikipedia/commons/thumb/a/a4/Sphere_function_in_3D.pdf/page1-800px-Sphere_function_in_3D.pdf.jpg)
pub struct Sphere {}

impl NDimensional for Sphere {}
impl UnConstrained for Sphere {}
impl UnBounded for Sphere {}

impl SingleObjective for Sphere {
    /// The global minimum is constant and zero
    const MINIMUM: f64 = 0.0;

    /// Function for evaluating
    fn f(x: Vec<f64>) -> f64 {
        crate::check_variable_input(&x, 1);
        x.into_iter().map(|xi| xi.powi(2)).sum::<f64>()
    }

    /// This function returns the minimizer (argument that will return the global minimum
    fn minimizer(n: usize) -> Vec<f64> {
        crate::check_dimension(n, 1);
        vec![0.0; n]
    }
}

#[cfg(test)]
mod sphere_tests {
    use super::{NDimensional, SingleObjective, Sphere as F};

    #[test]
    fn low_d() {
        F::check_minimizer(F::LOW_D);
    }

    #[test]
    fn high_d() {
        F::check_minimizer(F::HIGH_D);
    }
}

/// This is the Rastrigin function.
///
/// The function is borrowed from [here](https://en.wikipedia.org/wiki/Test_functions_for_optimization).
/// Although the function accepts a vector with an arbitrary number of inputs, this is what it looks
/// like in 2D:
///
/// ![](https://upload.wikimedia.org/wikipedia/commons/thumb/8/8b/Rastrigin_function.png/800px-Rastrigin_function.png)
pub struct Rastrigin {}

impl NDimensional for Rastrigin {}
impl UnConstrained for Rastrigin {}

impl Bounded for Rastrigin {
    /// Recommended search interval for each coordinate.
    const BOUNDS: (f64, f64) = (-5.12, 5.12);
}

impl SingleObjective for Rastrigin {
    /// The global minimum is constant and zero
    const MINIMUM: f64 = 0.0;

    /// Function for evaluating
    #[allow(clippy::cast_precision_loss)]
    fn f(x: Vec<f64>) -> f64 {
        crate::check_variable_input(&x, 1);
        let a = 10.0;
        let n = x.len();
        let mut fx = a * (n as f64);

        for xi in x {
            fx += xi.powi(2) - a * (2.0 * xi * std::f64::consts::PI).cos();
        }
        fx
    }

    /// This function returns the minimizer (argument that will return the global minimum
    fn minimizer(n: usize) -> Vec<f64> {
        crate::check_dimension(n, 1);
        vec![0.0; n]
    }
}

#[cfg(test)]
mod rastrigin_tests {
    use super::{NDimensional, Rastrigin as F, SingleObjective};

    #[test]
    fn low_d() {
        F::check_minimizer(F::LOW_D);
    }

    #[test]
    fn high_d() {
        F::check_minimizer(F::HIGH_D);
    }
}

/// This is the Rosenbrock function.
///
/// The function is borrowed from [here](https://en.wikipedia.org/wiki/Test_functions_for_optimization).
/// Although the function accepts a vector with an arbitrary number of inputs, this is what it looks
/// like in 2D:
///
/// ![](https://upload.wikimedia.org/wikipedia/commons/thumb/7/7e/Rosenbrock%27s_function_in_3D.pdf/page1-800px-Rosenbrock%27s_function_in_3D.pdf.jpg)
pub struct Rosenbrock {}

impl NDimensional for Rosenbrock {}
impl UnConstrained for Rosenbrock {}

impl Bounded for Rosenbrock {
    /// Recommended search interval for each coordinate.
    const BOUNDS: (f64, f64) = (-5.0, 10.0);
}

impl SingleObjective for Rosenbrock {
    /// The global minimum is constant and zero
    const MINIMUM: f64 = 0.0;

    /// Function for evaluating
    fn f(x: Vec<f64>) -> f64 {
        crate::check_variable_input(&x, 2);
        let n = x.len();
        let mut fx = 0.0;
        for i in 0..(n - 1) {
            fx += 100.0 * (x[i + 1] - x[i].powi(2)).powi(2) + (1.0 - x[i]).powi(2);
        }
        fx
    }

    /// This function returns the minimizer (argument that will return the global minimum
    fn minimizer(n: usize) -> Vec<f64> {
        crate::check_dimension(n, 2);
        vec![1.0; n]
    }
}

#[cfg(test)]
mod rosenbrock_tests {
    use super::{NDimensional, Rosenbrock as F, SingleObjective};

    #[test]
    fn low_d() {
        F::check_minimizer(F::LOW_D);
    }

    #[test]
    fn high_d() {
        F::check_minimizer(F::HIGH_D);
    }
}

/// This is the Ackley function.
///
/// The function is borrowed from [here](https://en.wikipedia.org/wiki/Test_functions_for_optimization).
/// Although the function accepts a vector with an arbitrary number of inputs, this is what it looks
/// like in 2D:
///
/// ![](https://upload.wikimedia.org/wikipedia/commons/thumb/9/98/Ackley%27s_function.pdf/page1-800px-Ackley%27s_function.pdf.jpg)
pub struct Ackley {}

impl NDimensional for Ackley {}
impl UnConstrained for Ackley {}

impl Bounded for Ackley {
    /// Recommended search interval for each coordinate.
    const BOUNDS: (f64, f64) = (-5.0, 5.0);
}

impl SingleObjective for Ackley {
    /// The global minimum is constant and zero
    const MINIMUM: f64 = 0.0;

    /// Function for evaluating
    #[allow(clippy::cast_precision_loss)]
    fn f(x: Vec<f64>) -> f64 {
        crate::check_variable_input(&x, 1);
        let n = x.len();
        let mut fx = 0.0;
        let mut square_sum = 0.0;
        let mut cosine_sum = 0.0;
        for xi in x {
            square_sum += xi.powi(2);
            cosine_sum += (2.0 * std::f64::consts::PI * xi).cos();
        }
        fx -= 20.0 * (-0.2 * (square_sum / (n as f64)).sqrt()).exp();
        fx -= (cosine_sum / (n as f64)).exp();
        fx + std::f64::consts::E + 20.0
    }

    /// This function returns the minimizer (argument that will return the global minimum
    fn minimizer(n: usize) -> Vec<f64> {
        crate::check_dimension(n, 1);
        vec![0.0; n]
    }
}

#[cfg(test)]
mod ackley_tests {
    use super::{Ackley as F, NDimensional, SingleObjective};

    #[test]
    fn low_d() {
        F::check_minimizer(F::LOW_D);
    }

    #[test]
    fn high_d() {
        F::check_minimizer(F::HIGH_D);
    }

    #[test]
    fn zero_vector_returns_minimum() {
        let value = F::f(vec![0.0; 4]);
        let delta = (value - F::MINIMUM).abs();

        assert!(
            delta < 1e-12,
            "Ackley(0,0,0,0) expected {} but got {value} (delta {delta})",
            F::MINIMUM
        );
    }

    #[test]
    fn known_vector_matches_expected_value() {
        let value = F::f(vec![1.0, 1.0]);
        let expected = 3.625_384_938_440_811_6;
        let delta = (value - expected).abs();

        assert!(
            delta < 1e-12,
            "Ackley(1,1) expected {expected} but got {value} (delta {delta})"
        );
    }
}

/// The two-dimensional Matyas function.
///
/// The function is borrowed from [here](https://en.wikipedia.org/wiki/Test_functions_for_optimization).
/// It accepts exactly two finite coordinates:
///
/// ![](https://upload.wikimedia.org/wikipedia/commons/thumb/6/63/Matyas_function.pdf/page1-800px-Matyas_function.pdf.jpg)
pub struct Matyas {}

impl FixedDimensional for Matyas {
    const D: usize = 2;
}
impl UnConstrained for Matyas {}

impl Bounded for Matyas {
    /// Recommended search interval for each coordinate.
    const BOUNDS: (f64, f64) = (-10.0, 10.0);
}

impl SingleObjective for Matyas {
    const MINIMUM: f64 = 0.0;
    fn f(x: Vec<f64>) -> f64 {
        Self::check_input(x.clone());
        0.26 * (x[0].powi(2) + x[1].powi(2)) - 0.48 * x[0] * x[1]
    }
    fn minimizer(n: usize) -> Vec<f64> {
        assert_eq!(n, Self::D, "Matyas requires two coordinates");
        vec![0.0; Self::D]
    }
}

/// This is the Griewank function.
///
/// The function is borrowed from [here](http://benchmarkfcns.xyz/benchmarkfcns/griewankfcn.html).
/// Although the function accepts a vector with an arbitrary number of inputs, this is what it looks
/// like in 2D:
///
/// ![](http://benchmarkfcns.xyz/benchmarkfcns/plots/griewankfcn_10_0.png)
pub struct Griewank {}

impl NDimensional for Griewank {}
impl UnConstrained for Griewank {}

impl Bounded for Griewank {
    /// Recommended search interval for each coordinate.
    const BOUNDS: (f64, f64) = (-600.0, 600.0);
}

impl SingleObjective for Griewank {
    /// The global minimum is constant and zero
    const MINIMUM: f64 = 0.0;

    /// Function for evaluating
    #[allow(clippy::cast_precision_loss)]
    fn f(x: Vec<f64>) -> f64 {
        crate::check_variable_input(&x, 1);
        let mut cosine_prod = 1.0;
        let mut square_sum = 0.0;
        for (i, xi) in x.iter().enumerate() {
            square_sum += xi.powi(2);
            cosine_prod *= (xi / ((i + 1) as f64).sqrt()).cos();
        }
        1.0 + square_sum / 4000.0 - cosine_prod
    }

    /// This function returns the minimizer (argument that will return the global minimum
    fn minimizer(n: usize) -> Vec<f64> {
        crate::check_dimension(n, 1);
        vec![0.0; n]
    }
}

#[cfg(test)]
mod griewank_tests {
    use super::{Griewank as F, NDimensional, SingleObjective};

    #[test]
    fn low_d() {
        F::check_minimizer(F::LOW_D);
    }

    #[test]
    fn high_d() {
        F::check_minimizer(F::HIGH_D);
    }
}

/// Ridge with `d = 1` and `alpha = 0.5`: `x[0] + sqrt(sum(x[1..]^2))`.
///
/// The function is borrowed from [here](http://benchmarkfcns.xyz/benchmarkfcns/ridgefcn.html).
/// Although the function accepts a vector with an arbitrary number of inputs, this is what it looks
/// like in 2D:
///
/// ![](http://benchmarkfcns.xyz/benchmarkfcns/plots/ridgefcn.png)
pub struct Ridge {}

impl NDimensional for Ridge {}
impl UnConstrained for Ridge {}

impl Bounded for Ridge {
    /// Recommended search interval for each coordinate.
    const BOUNDS: (f64, f64) = (-5.0, 5.0);
}

impl SingleObjective for Ridge {
    /// The global minimum equals the first coordinate of the minimizer.
    const MINIMUM: f64 = -5.0;

    /// Function for evaluating
    fn f(x: Vec<f64>) -> f64 {
        crate::check_variable_input(&x, 1);
        let mut square_sum = 0.0;
        for xi in x.iter().skip(1) {
            square_sum += xi.powi(2);
        }
        x[0] + square_sum.sqrt()
    }

    /// This function returns the minimizer (argument that will return the global minimum
    fn minimizer(n: usize) -> Vec<f64> {
        crate::check_dimension(n, 1);
        let mut v = vec![0.0; n];
        v[0] = -5.0;
        v
    }
}

#[cfg(test)]
mod ridge_tests {
    use super::{NDimensional, Ridge as F, SingleObjective};

    #[test]
    fn low_d() {
        F::check_minimizer(F::LOW_D);
    }

    #[test]
    fn high_d() {
        F::check_minimizer(F::HIGH_D);
    }

    #[test]
    fn f_matches_minimum() {
        let minimizer = F::minimizer(F::LOW_D);

        let difference = (F::f(minimizer) - F::MINIMUM).abs();

        assert!(difference <= f64::EPSILON);
    }

    #[test]
    fn minimizer_respects_dimension() {
        let dimension = 5;
        let minimizer = F::minimizer(dimension);

        assert_eq!(minimizer.len(), dimension);
    }
}

/// This is the Zakharov function.
///
/// The function is borrowed from [here](http://benchmarkfcns.xyz/benchmarkfcns/zakharov.html).
/// Although the function accepts a vector with an arbitrary number of inputs, this is what it looks
/// like in 2D:
///
/// ![](http://benchmarkfcns.xyz/benchmarkfcns/plots/zakharovfcn.png)
pub struct Zakharov {}

impl NDimensional for Zakharov {}
impl UnConstrained for Zakharov {}

impl Bounded for Zakharov {
    /// Recommended search interval for each coordinate.
    const BOUNDS: (f64, f64) = (-5.0, 10.0);
}

impl SingleObjective for Zakharov {
    /// The global minimum is constant and zero
    const MINIMUM: f64 = 0.0;

    /// Function for evaluating
    #[allow(clippy::cast_precision_loss)]
    fn f(x: Vec<f64>) -> f64 {
        crate::check_variable_input(&x, 1);
        let mut square_sum: f64 = 0.0;
        let mut sum_ixi: f64 = 0.0;
        for (i, xi) in x.iter().enumerate() {
            square_sum += xi.powi(2);
            sum_ixi += 0.5 * xi * ((i + 1) as f64);
        }
        square_sum + sum_ixi.powi(2) + sum_ixi.powi(4)
    }

    /// This function returns the minimizer (argument that will return the global minimum
    fn minimizer(n: usize) -> Vec<f64> {
        crate::check_dimension(n, 1);
        vec![0.0; n]
    }
}

#[cfg(test)]
mod zakharov_tests {
    use super::{NDimensional, SingleObjective, Zakharov as F};

    #[test]
    fn low_d() {
        F::check_minimizer(F::LOW_D);
    }

    #[test]
    fn high_d() {
        F::check_minimizer(F::HIGH_D);
    }
}

/// This is the Salomon function.
///
/// The function is borrowed from [here](http://benchmarkfcns.xyz/benchmarkfcns/salomonfcn.html).
/// Although the function accepts a vector with an arbitrary number of inputs, this is what it looks
/// like in 2D:
///
/// ![](http://benchmarkfcns.xyz/benchmarkfcns/plots/salomonfcn.png)
pub struct Salomon {}

impl NDimensional for Salomon {}
impl UnConstrained for Salomon {}

impl Bounded for Salomon {
    /// Recommended search interval for each coordinate.
    const BOUNDS: (f64, f64) = (-100.0, 100.0);
}

impl SingleObjective for Salomon {
    /// The global minimum is constant and zero
    const MINIMUM: f64 = 0.0;

    /// Function for evaluating
    fn f(x: Vec<f64>) -> f64 {
        crate::check_variable_input(&x, 1);
        let mut square_sum = 0.0;
        for xi in x {
            square_sum += xi.powi(2);
        }
        1.0 - (2.0 * std::f64::consts::PI * square_sum.sqrt()).cos() + 0.1 * square_sum.sqrt()
    }

    /// This function returns the minimizer (argument that will return the global minimum
    fn minimizer(n: usize) -> Vec<f64> {
        crate::check_dimension(n, 1);
        vec![0.0; n]
    }
}

#[cfg(test)]
mod salomon_tests {
    use super::{NDimensional, Salomon as F, SingleObjective};

    #[test]
    fn low_d() {
        F::check_minimizer(F::LOW_D);
    }

    #[test]
    fn high_d() {
        F::check_minimizer(F::HIGH_D);
    }
}

/// Schwefel 2.26, a multimodal benchmark with a minimum far from the origin.
///
/// Each coordinate contributes `c - x * sin(sqrt(abs(x)))`. The offset `c`
/// is evaluated at the reference minimizer to normalize the minimum to zero.
/// The search interval is `[-500, 500]` on each coordinate. See the
/// [SFU benchmark definition](https://www.sfu.ca/~ssurjano/schwef.html).
pub struct Schwefel;

impl Schwefel {
    const MINIMIZER: f64 = 420.968_746_359_982_1;

    fn contribution(x: f64) -> f64 {
        x * x.abs().sqrt().sin()
    }
}

impl NDimensional for Schwefel {}
impl UnConstrained for Schwefel {}
impl Bounded for Schwefel {
    const BOUNDS: (f64, f64) = (-500.0, 500.0);
}

impl SingleObjective for Schwefel {
    const MINIMUM: f64 = 0.0;

    fn f(x: Vec<f64>) -> f64 {
        crate::check_variable_input(&x, 1);
        let offset = Self::contribution(Self::MINIMIZER);
        x.into_iter()
            .map(|value| offset - Self::contribution(value))
            .sum()
    }

    fn minimizer(n: usize) -> Vec<f64> {
        crate::check_dimension(n, 1);
        vec![Self::MINIMIZER; n]
    }
}

/// Step 2, the discontinuous step benchmark from [Yao et al., Table I, function 6].
///
/// Each coordinate contributes `floor(x + 0.5)^2`. The minimum is zero
/// throughout `[-0.5, 0.5)` in every dimension. The recommended search interval
/// is `[-100, 100]` per coordinate.
///
/// [Yao et al., Table I, function 6]: https://www.cse.unr.edu/~sushil/class/gas/papers/EPMadeFaster.pdf#page=4
pub struct Step2;

impl NDimensional for Step2 {}
impl UnConstrained for Step2 {}
impl Bounded for Step2 {
    const BOUNDS: (f64, f64) = (-100.0, 100.0);
}

impl SingleObjective for Step2 {
    const MINIMUM: f64 = 0.0;

    fn f(x: Vec<f64>) -> f64 {
        crate::check_variable_input(&x, 1);
        x.into_iter()
            .map(|value| {
                let lower = value.floor();
                // Adding 0.5 first can round a value up across the step boundary.
                let step = if value - lower >= 0.5 {
                    lower + 1.0
                } else {
                    lower
                };
                step.powi(2)
            })
            .sum()
    }

    fn minimizer(n: usize) -> Vec<f64> {
        crate::check_dimension(n, 1);
        vec![0.0; n]
    }
}

/// Himmelblau function.
///
/// The function is defined as `f(x, y) = (x^2 + y - 11)^2 + (x + y^2 - 7)^2` and has
/// four global minima at `(3, 2)`, `(-2.805118, 3.131312)`, `(-3.779310, -3.283186)`, and
/// `(3.584428, -1.848126)` where the function value is `0`.
///
/// # Examples
/// ```
/// use benchfun::{Himmelblau, SingleObjective};
///
/// let value = Himmelblau::f(vec![3.0, 2.0]);
/// assert!((value - Himmelblau::MINIMUM).abs() < f64::EPSILON);
/// ```
pub struct Himmelblau {}

impl FixedDimensional for Himmelblau {
    const D: usize = 2;
}

impl UnConstrained for Himmelblau {}

impl Bounded for Himmelblau {
    /// The recommended search domain for the Himmelblau function.
    const BOUNDS: (f64, f64) = (-6.0, 6.0);
}

impl SingleObjective for Himmelblau {
    /// The global minimum value across all known minimizers.
    const MINIMUM: f64 = 0.0;

    /// Evaluates the Himmelblau function at the provided 2D point.
    fn f(x: Vec<f64>) -> f64 {
        Self::check_input(x.clone());
        let x0 = x[0];
        let x1 = x[1];
        (x0.powi(2) + x1 - 11.0).powi(2) + (x0 + x1.powi(2) - 7.0).powi(2)
    }

    /// Returns one of the global minimizers `(3, 2)`.
    fn minimizer(n: usize) -> Vec<f64> {
        assert_eq!(n, Self::D, "expected exactly two coordinates");
        vec![3.0, 2.0]
    }
}

#[cfg(test)]
mod himmelblau_tests {
    use super::{Bounded, FixedDimensional, Himmelblau as F, SingleObjective};

    #[test]
    fn evaluates_known_minima() {
        let minimizers = vec![
            vec![3.0, 2.0],
            vec![-2.805_118, 3.131_312],
            vec![-3.779_310, -3.283_186],
            vec![3.584_428, -1.848_126],
        ];

        for minimizer in minimizers {
            assert!((F::f(minimizer.clone()) - F::MINIMUM).abs() < 1e-10);
            assert!(F::in_bounds(minimizer));
        }
    }

    #[test]
    fn minimizer_respects_bounds() {
        assert!(F::in_bounds(F::minimizer(F::D)));
    }
}

/// Beale function.
///
/// The function is defined as
/// `f(x, y) = (1.5 - x + xy)^2 + (2.25 - x + xy^2)^2 + (2.625 - x + xy^3)^2` and reaches a
/// global minimum of `0` at `(3, 0.5)`.
///
/// # Examples
/// ```
/// use benchfun::{Beale, SingleObjective};
///
/// let value = Beale::f(vec![3.0, 0.5]);
/// assert!((value - Beale::MINIMUM).abs() < f64::EPSILON);
/// ```
pub struct Beale {}

impl FixedDimensional for Beale {
    const D: usize = 2;
}

impl UnConstrained for Beale {}

impl Bounded for Beale {
    /// The recommended search domain for the Beale function.
    const BOUNDS: (f64, f64) = (-4.5, 4.5);
}

impl SingleObjective for Beale {
    /// The global minimum of the Beale function.
    const MINIMUM: f64 = 0.0;

    /// Evaluates the Beale function at the provided 2D point.
    fn f(x: Vec<f64>) -> f64 {
        Self::check_input(x.clone());
        let x0 = x[0];
        let x1 = x[1];
        (1.5 - x0 + x0 * x1).powi(2)
            + (2.25 - x0 + x0 * x1.powi(2)).powi(2)
            + (2.625 - x0 + x0 * x1.powi(3)).powi(2)
    }

    /// Returns the canonical global minimizer `(3, 0.5)`.
    fn minimizer(n: usize) -> Vec<f64> {
        assert_eq!(n, Self::D, "expected exactly two coordinates");
        vec![3.0, 0.5]
    }
}

#[cfg(test)]
mod beale_tests {
    use super::{Beale as F, Bounded, FixedDimensional, SingleObjective};

    #[test]
    fn evaluates_global_minimum() {
        assert!((F::f(vec![3.0, 0.5]) - F::MINIMUM).abs() < 1e-12);
    }

    #[test]
    fn minimizer_respects_bounds() {
        assert!(F::in_bounds(F::minimizer(F::D)));
    }
}

/// This is a constrained version of the Rosenbrock function.
///
/// The function is borrowed from [here](https://en.wikipedia.org/wiki/Test_functions_for_optimization).
/// This function is specifically 2 dimensional, and has a feasible region that looks like this:
///
///
/// ![](https://upload.wikimedia.org/wikipedia/commons/thumb/0/0b/ConstrTestFunc04.png/664px-ConstrTestFunc04.png)
pub struct RosenbrockConst1 {}

impl UnBounded for RosenbrockConst1 {}

impl Constrained for RosenbrockConst1 {
    const NH: usize = 0;
    const NG: usize = 2;

    fn equality_constraints(x: Vec<f64>) -> Vec<f64> {
        Self::check_input(x);
        vec![0.0; Self::NH]
    }

    fn inequality_constraints(x: Vec<f64>) -> Vec<f64> {
        Self::check_input(x.clone());
        let mut fx: Vec<f64> = vec![0.0; Self::NG];
        fx[0] = (x[0] - 1.0).powi(3) - x[1] + 1.0;
        fx[1] = x[0] + x[1] - 2.0;
        fx
    }
}

impl FixedDimensional for RosenbrockConst1 {
    const D: usize = 2;
}

impl SingleObjective for RosenbrockConst1 {
    /// The global minimum is constant and zero
    const MINIMUM: f64 = 0.0;

    /// Function for evaluating
    fn f(x: Vec<f64>) -> f64 {
        Self::check_input(x.clone());
        (1.0 - x[0]).powi(2) + 100.0 * (x[1] - x[0].powi(2)).powi(2)
    }

    /// This function returns the minimizer (argument that will return the global minimum
    fn minimizer(n: usize) -> Vec<f64> {
        assert_eq!(n, Self::D, "expected exactly two coordinates");
        vec![1.0; 2]
    }
}

#[cfg(test)]
mod rosenbrock_const1_tests {
    use super::{FixedDimensional, RosenbrockConst1 as F, SingleObjective};

    #[test]
    fn low_d() {
        F::check_minimizer(F::D);
    }
}

/// This is a constrained version of the Rosenbrock function.
///
/// The function is borrowed from [here](https://en.wikipedia.org/wiki/Test_functions_for_optimization).
/// This function is specifically 2 dimensional, and has a feasible region that looks like this:
///
///
/// ![](https://upload.wikimedia.org/wikipedia/commons/3/38/ConstrTestFunc03.png)
pub struct RosenbrockConst2 {}

impl UnBounded for RosenbrockConst2 {}

impl Constrained for RosenbrockConst2 {
    const NH: usize = 0;
    const NG: usize = 1;

    fn equality_constraints(x: Vec<f64>) -> Vec<f64> {
        Self::check_input(x);
        vec![0.0; Self::NH]
    }

    fn inequality_constraints(x: Vec<f64>) -> Vec<f64> {
        Self::check_input(x.clone());
        let mut fx: Vec<f64> = vec![0.0; Self::NG];
        fx[0] = x[0].powi(2) + x[1].powi(2) - 2.0;
        fx
    }
}

impl FixedDimensional for RosenbrockConst2 {
    const D: usize = 2;
}

impl SingleObjective for RosenbrockConst2 {
    /// The global minimum is constant and zero
    const MINIMUM: f64 = 0.0;

    /// Function for evaluating
    fn f(x: Vec<f64>) -> f64 {
        Self::check_input(x.clone());
        (1.0 - x[0]).powi(2) + 100.0 * (x[1] - x[0].powi(2)).powi(2)
    }

    /// This function returns the minimizer (argument that will return the global minimum
    fn minimizer(n: usize) -> Vec<f64> {
        assert_eq!(n, Self::D, "expected exactly two coordinates");
        vec![1.0; 2]
    }
}

#[cfg(test)]
mod rosenbrock_const2_tests {
    use super::{FixedDimensional, RosenbrockConst2 as F, SingleObjective};

    #[test]
    fn low_d() {
        F::check_minimizer(F::D);
    }
}
