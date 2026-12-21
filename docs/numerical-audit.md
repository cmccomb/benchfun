# Numerical definitions and release checks

Version 0.2.0 retains the Vec-based API, with explicit finite-input and dimension
contracts. ZDT1 additionally requires its mathematical domain `[0,1]^n`, n>=2.
Other evaluators do not clip to the recommended search interval: callers
can check `in_bounds` separately. Floating-point overflow remains possible for
very large finite inputs. Constraints use `g(x) <= 0` and `h(x) = 0`.

## Reference definitions

- Sphere, Rastrigin, Rosenbrock, Ackley, Griewank, Zakharov, Beale and other
  standard landscapes: [SFU test-function library](https://www.sfu.ca/~ssurjano/optimization.html).
  Zakharov uses weights 1 through n. Ackley uses a=20, b=0.2, c=2*pi;
  the existing restricted search interval [-5,5] is retained.
- [Matyas](https://benchmarkfcns.info/doc/matyasfcn.html) is two-dimensional.
- [Ridge](https://benchmarkfcns.info/doc/ridgefcn.html) uses d=1, alpha=0.5.
- [Chankong-Haimes](https://gemseo.readthedocs.io/en/5.3.2/_modules/gemseo_pymoo/problems/analytical/chankong_haimes.html):
  the first objective is a sum of two squared terms; the second is 9*x-(y-1)^2.
- [Viennet3 reference](https://github.com/jMetal/jMetal/blob/master/jmetal-problem/src/main/java/org/uma/jmetal/problem/multiobjective/Viennet3.java)
  agrees with the existing three objectives.

`tests/reference_values.rs` checks independently evaluated points away from
minima, dimension invariance, constraint signs, and invalid input handling.
Checking only the minimizer cannot detect a flipped Sphere sign, wrong Ackley
normalization, zero-based Zakharov weights, or a missing Ridge transverse term.
Existing per-function minimum tests remain in place.

ZDT1 follows the [pymoo definition](https://pymoo.org/problems/multi/zdt.html).
Its reference tests check both the Pareto front and dominated points.

[DTLZ2](https://pymoo.org/problems/many/dtlz.html#dtlz2) uses three objectives.
Its reference tests check the unit-sphere front and points outside it.
[Schwefel 2.26](https://www.sfu.ca/~ssurjano/schwef.html) uses an offset computed
at the minimizer. Implementations with the rounded offset `418.9829` have an
objective shift of about `0.00001273` per coordinate.

## Release validation

```sh
cargo fmt --all -- --check
cargo test --all-features
cargo clippy --all-targets --all-features -- -D warnings
RUSTDOCFLAGS='-D warnings' cargo doc --no-deps
cargo publish --dry-run
```

Also run jeans's tests and benchmark compilation against the packaged candidate
before publishing jeans. No external implementation source code is vendored.
