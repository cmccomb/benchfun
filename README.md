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

Use `Ackley::BOUNDS` to set your optimizer's search interval and
`Ackley::MINIMUM` to measure its final objective gap. For a multi-objective
optimizer, compare its results with the exact ZDT1 Pareto front.

```rust
use benchfun::{MultiObjective, Zdt1};

let objectives = Zdt1::f(vec![0.25, 0.0]);
let reference = Zdt1::pareto_front(objectives[0]);
assert_eq!(objectives.as_slice(), &reference);
```

Run both benchmarks with `cargo run --example simple` from the repository.

Use `Zdt3` to check whether an optimizer recovers all five disconnected
tradeoff regions. Sample each interval in `Zdt3::PARETO_INTERVALS` with
`Zdt3::pareto_front` to build a reference front.

Compare `Dtlz2` and `Dtlz3` to see whether a three-objective optimizer gets
trapped on local fronts. Both have the same global Pareto front, where the sum
of the squared objectives is one. For single-objective search, `Schwefel`
has a known minimum far from the origin, and `Step2` tests progress on plateaus.

Inputs must be finite and have the supported dimension. Matyas, Beale,
Himmelblau, Viennet, Chankong-Haimes, and constrained Rosenbrock are 2D.
Rosenbrock, ZDT1, and ZDT3 require at least two coordinates. DTLZ2 and DTLZ3
require at least three. The ZDT and DTLZ functions use coordinates in `[0, 1]`.
Other variable-dimensional functions accept one or more coordinates. Use
`in_bounds` to check search intervals. Constraint residuals are feasible when
`g(x) <= 0` and `h(x) = 0`.

**Upgrading from 0.1.3:** several numerical formulas are corrected, and Matyas
now implements `FixedDimensional` instead of `NDimensional`. Record the crate
version alongside benchmark results.

[API](https://docs.rs/benchfun) · [Changelog](CHANGELOG.md) ·
[Numerical definitions and validation](docs/numerical-audit.md)
