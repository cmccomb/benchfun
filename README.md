[![CI](https://github.com/cmccomb/benchfun/actions/workflows/ci.yml/badge.svg)](https://github.com/cmccomb/benchfun/actions)
[![Crates.io](https://img.shields.io/crates/v/benchfun.svg)](https://crates.io/crates/benchfun)

# benchfun

Single- and multi-objective optimization benchmarks with objective functions,
search bounds, constraints, and known minima. No runtime dependencies.

```toml
benchfun = "0.2"
```

```rust
use benchfun::{Ackley, Bounded, SingleObjective};

let point = vec![1.0; 4];
assert!(Ackley::in_bounds(point.clone()));
assert!((Ackley::f(point) - 3.6253849384403636).abs() < 1e-10);
```

Inputs must be finite and have the supported dimension. Matyas, Beale,
Himmelblau, Viennet, Chankong-Haimes, and constrained Rosenbrock are 2D;
Rosenbrock requires at least two coordinates. Other functions accept one or more.
ZDT1 requires at least two coordinates, all in `[0, 1]`, and includes an exact
`pareto_front` helper. Other evaluators do not enforce search bounds. Constraint residuals are feasible when
`g(x) <= 0` and `h(x) = 0`.

**Upgrading from 0.1.3:** several numerical formulas are corrected, and Matyas
now implements `FixedDimensional` instead of `NDimensional`. Record the crate
version alongside benchmark results.

[API](https://docs.rs/benchfun) · [Changelog](CHANGELOG.md) ·
[Numerical definitions and validation](docs/numerical-audit.md)
