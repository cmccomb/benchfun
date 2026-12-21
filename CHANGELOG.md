# Changelog

## 0.2.1

- Add three-objective DTLZ3 to test convergence past local fronts toward the
  same spherical Pareto front as DTLZ2.
- Add Step 2 to test single-objective search on discontinuous plateaus.

## 0.2.0

- Correct Sphere's sign and Ackley's dimension normalization from published 0.1.3.
- Correct Zakharov's one-based weights, Ridge's transverse term (d=1, alpha=0.5),
  and the sign of Chankong-Haimes's first objective.
- Restrict Matyas to two dimensions; it now implements `FixedDimensional`
  instead of `NDimensional`. Update generic bounds accordingly.
- Reject empty, non-finite, and incorrectly sized input vectors.
  Fixed-dimensional minimizers require their exact dimension argument.
- Correct unbounded interval metadata and reject non-finite bounds queries.
- Include previously unreleased Beale/Himmelblau functions and numerical tests.
- Add ZDT1 and its exact Pareto-front helper for multi-objective comparisons.
- Show how to compare optimizer results against Ackley's minimum and the ZDT1 front.
- Add ZDT3 and its five reference-front segments to test coverage of
  disconnected tradeoff regions.
- Add three-objective DTLZ2 with a spherical Pareto front and Schwefel 2.26
  with a known minimizer far from the origin.
- Include the Apache-2.0 license already offered by the package metadata.

The 0.2 version marks the dimension contract changes explicitly. Existing
experiments should record their benchfun version: corrected numerical outputs
are intentionally different from 0.1.3. See [the audit](docs/numerical-audit.md).
