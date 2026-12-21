# Numerical definitions and release checks

The Vec-based API checks that inputs are finite and have the supported dimension.
The ZDT and DTLZ evaluators also require coordinates in `[0, 1]`. Callers can
check other recommended search intervals with `in_bounds`. Floating-point
overflow remains possible for very large finite inputs. Constraints use
`g(x) <= 0` and `h(x) = 0`.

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

[DTLZ2](https://pymoo.org/problems/many/dtlz.html#dtlz2) and
[DTLZ3](https://pymoo.org/problems/many/dtlz.html#dtlz3) both use three objectives.
Reference tests check their shared unit-sphere front and points outside it.
[Step 2](https://www.cse.unr.edu/~sushil/class/gas/papers/EPMadeFaster.pdf#page=4)
follows Yao et al.'s function 6. Its reference tests check points at and directly
on either side of the half-integer jumps.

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
