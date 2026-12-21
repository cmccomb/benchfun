//! Independent reference points and domain contracts; see docs/numerical-audit.md.
use benchfun::*;

fn close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-11 * expected.abs().max(1.0),
        "expected {expected}, got {actual}"
    );
}

#[test]
fn single_objective_reference_points() {
    close(Sphere::f(vec![1.0, 2.0]), 5.0);
    close(Rastrigin::f(vec![1.0, 2.0]), 5.0);
    close(Rosenbrock::f(vec![1.0, 2.0]), 100.0);
    close(Matyas::f(vec![1.0, 2.0]), 0.34);
    close(
        Griewank::f(vec![std::f64::consts::PI, 0.0]),
        2.002_467_401_100_272,
    );
    close(Ridge::f(vec![1.0, 3.0, 4.0]), 6.0);
    close(Zakharov::f(vec![1.0, 2.0]), 50.3125);
    close(Salomon::f(vec![3.0, 4.0]), 0.5);
    close(Himmelblau::f(vec![0.0, 0.0]), 170.0);
    close(Beale::f(vec![0.0, 0.0]), 14.203_125);
    close(RosenbrockConst1::f(vec![0.0, 0.0]), 1.0);
    close(RosenbrockConst2::f(vec![0.0, 0.0]), 1.0);
}

#[test]
fn ackley_normalization_is_dimension_independent() {
    for n in [1, 2, 4, 137] {
        close(Ackley::f(vec![1.0; n]), 3.625_384_938_440_363_6);
    }
}

#[test]
fn multi_objective_reference_points() {
    let ch = ChankongHaimes::f(vec![0.0, 0.0]);
    close(ch[0], 7.0);
    close(ch[1], -1.0);
    let ch = ChankongHaimes::f(vec![1.0, 2.0]);
    close(ch[0], 4.0);
    close(ch[1], 8.0);
    for n in [1, 2, 137] {
        for value in FonsecaFlemming::f(vec![0.0; n]) {
            close(value, 0.632_120_558_828_557_7);
        }
    }
    let v = Viennet::f(vec![0.0, 0.0]);
    for (actual, expected) in v.into_iter().zip([0.0, 17.037_037_037_037_038, -0.1]) {
        close(actual, expected);
    }
}

#[test]
fn constraints_have_documented_signs() {
    assert!(ChankongHaimes::g(vec![0.0, 4.0]).iter().all(|v| *v <= 0.0));
    assert!(ChankongHaimes::g(vec![0.0, 0.0])[1] > 0.0);
    assert!(RosenbrockConst1::g(vec![1.0, 1.0])
        .iter()
        .all(|v| *v <= 0.0));
    close(RosenbrockConst2::g(vec![1.0, 1.0])[0], 0.0);
    assert!(RosenbrockConst2::g(vec![2.0, 2.0])[0] > 0.0);
    assert_eq!(ChankongHaimes::h(vec![0.0, 4.0]), Vec::<f64>::new());
}

#[test]
fn all_evaluators_reject_invalid_inputs() {
    let single = [
        Sphere::f,
        Rastrigin::f,
        Rosenbrock::f,
        Ackley::f,
        Matyas::f,
        Griewank::f,
        Ridge::f,
        Zakharov::f,
        Salomon::f,
        Schwefel::f,
        Step2::f,
        Himmelblau::f,
        Beale::f,
        RosenbrockConst1::f,
        RosenbrockConst2::f,
    ];
    for f in single {
        for x in [vec![], vec![f64::NAN, 0.0], vec![0.0, f64::INFINITY]] {
            assert!(std::panic::catch_unwind(|| f(x)).is_err());
        }
    }
    for f in [
        ChankongHaimes::f,
        FonsecaFlemming::f,
        Viennet::f,
        ChankongHaimes::g,
        ChankongHaimes::h,
        RosenbrockConst1::g,
        RosenbrockConst1::h,
        RosenbrockConst2::g,
        RosenbrockConst2::h,
    ] {
        for x in [vec![], vec![0.0, f64::NAN], vec![f64::NEG_INFINITY, 0.0]] {
            assert!(std::panic::catch_unwind(|| f(x)).is_err());
        }
    }
    for f in [
        Matyas::f,
        Beale::f,
        Himmelblau::f,
        RosenbrockConst1::f,
        RosenbrockConst2::f,
    ] {
        for x in [vec![0.0], vec![0.0; 3]] {
            assert!(std::panic::catch_unwind(|| f(x)).is_err());
        }
    }
    assert!(std::panic::catch_unwind(|| Rosenbrock::f(vec![0.0])).is_err());
}

#[test]
fn minimizer_dimensions_are_checked() {
    for f in [
        Sphere::minimizer,
        Rastrigin::minimizer,
        Rosenbrock::minimizer,
        Ackley::minimizer,
        Matyas::minimizer,
        Griewank::minimizer,
        Ridge::minimizer,
        Zakharov::minimizer,
        Salomon::minimizer,
        Schwefel::minimizer,
        Step2::minimizer,
        Himmelblau::minimizer,
        Beale::minimizer,
        RosenbrockConst1::minimizer,
        RosenbrockConst2::minimizer,
    ] {
        assert!(std::panic::catch_unwind(|| f(0)).is_err());
        assert_eq!(f(2).len(), 2);
    }
    Matyas::check_minimizer(2);
    for f in [
        Matyas::minimizer,
        Beale::minimizer,
        Himmelblau::minimizer,
        RosenbrockConst1::minimizer,
        RosenbrockConst2::minimizer,
    ] {
        assert!(std::panic::catch_unwind(|| f(3)).is_err());
    }
}

#[test]
fn bounds_reject_nonfinite_coordinates() {
    for x in [
        vec![],
        vec![f64::NAN],
        vec![f64::INFINITY],
        vec![f64::NEG_INFINITY],
    ] {
        assert!(!Ackley::in_bounds(x.clone()));
        assert!(!Sphere::in_bounds(x));
    }
    assert_eq!(Sphere::BOUNDS, (f64::NEG_INFINITY, f64::INFINITY));
    assert!(Ackley::in_bounds(vec![-5.0, 5.0]));
    assert!(!Ackley::in_bounds(vec![5.1]));
}

#[test]
fn zdt1_matches_front_and_off_front_reference_points() {
    for n in [2, 30, 137] {
        for first in [0.0, 0.25, 1.0] {
            let mut point = vec![0.0; n];
            point[0] = first;
            for (actual, expected) in Zdt1::f(point).into_iter().zip(Zdt1::pareto_front(first)) {
                close(actual, expected);
            }
        }
        let result = Zdt1::f(vec![1.0; n]);
        close(result[0], 1.0);
        close(result[1], 6.837_722_339_831_62);
    }
    for input in [
        vec![],
        vec![0.0],
        vec![-1.0, 0.0],
        vec![0.0, 1.1],
        vec![f64::NAN, 0.0],
    ] {
        assert!(std::panic::catch_unwind(|| Zdt1::f(input)).is_err());
    }
    for first in [-1.0, 1.1, f64::NAN] {
        assert!(std::panic::catch_unwind(|| Zdt1::pareto_front(first)).is_err());
    }
}

#[test]
fn zdt3_matches_reference_objectives() {
    let on_front = Zdt3::pareto_front(0.25).unwrap();
    close(on_front[0], 0.25);
    close(on_front[1], 0.25);

    // f1 = 1/4, g = 13/4 and sin(10π f1) = 1.
    let off_front = Zdt3::f(vec![0.25, 0.25]);
    close(off_front[0], 0.25);
    close(off_front[1], 3.0 - 13.0_f64.sqrt() / 4.0);
}

#[test]
fn zdt3_front_exposes_each_segment_and_excludes_gaps() {
    for (start, end) in Zdt3::PARETO_INTERVALS {
        let first = f64::midpoint(start, end);
        let reference = Zdt3::pareto_front(first).unwrap();
        let mut point = vec![0.0; 30];
        point[0] = first;
        for (actual, expected) in Zdt3::f(point).into_iter().zip(reference) {
            close(actual, expected);
        }
    }
    for first in [0.1, 0.3, 0.5, 0.7, 0.9, -0.1, f64::NAN, f64::INFINITY] {
        assert_eq!(Zdt3::pareto_front(first), None);
    }
    for invalid in [vec![0.0], vec![0.0, 1.1], vec![f64::NAN, 0.0]] {
        assert!(std::panic::catch_unwind(|| Zdt3::f(invalid)).is_err());
    }
}

#[test]
fn schwefel_matches_reference_points_and_minima() {
    close(Schwefel::f(vec![0.0; 2]), 837.965_774_544_867_5);
    close(Schwefel::f(vec![400.0]), 53.804_786_981_382_68);
    close(Schwefel::f(vec![-400.0]), 784.160_987_563_484_8);
    for n in [1, 2, 137] {
        let minimizer = Schwefel::minimizer(n);
        assert!(Schwefel::in_bounds(minimizer.clone()));
        assert!(minimizer.iter().all(|&x| (x - 420.968_746_36).abs() < 1e-8));
        Schwefel::check_minimizer(n);
    }
}

#[test]
fn dtlz2_matches_reference_points_and_the_unit_sphere() {
    let axes = [
        ([0.0, 0.0], [1.0, 0.0, 0.0]),
        ([0.0, 1.0], [0.0, 1.0, 0.0]),
        ([1.0, 0.0], [0.0, 0.0, 1.0]),
    ];
    for ([first, second], expected) in axes {
        for (actual, expected) in Dtlz2::pareto_front(first, second).into_iter().zip(expected) {
            close(actual, expected);
        }
    }
    let nonoptimal = Dtlz2::f(vec![0.0, 1.0, 0.0, 1.0]);
    for (actual, expected) in nonoptimal.into_iter().zip([0.0, 1.5, 0.0]) {
        close(actual, expected);
    }
    for n in [3, 12, 137] {
        let objectives = Dtlz2::f(vec![0.5; n]);
        close(objectives.iter().map(|value| value.powi(2)).sum(), 1.0);
        for (actual, expected) in
            objectives
                .into_iter()
                .zip([0.5, 0.5, std::f64::consts::FRAC_1_SQRT_2])
        {
            close(actual, expected);
        }
    }
}

#[test]
fn dtlz_validates_dimensions_and_domain() {
    for evaluate in [Dtlz2::f, Dtlz3::f] {
        for invalid in [
            vec![],
            vec![0.5; 2],
            vec![0.0, 0.5, 1.01],
            vec![0.0, f64::INFINITY, 0.5],
        ] {
            assert!(std::panic::catch_unwind(|| evaluate(invalid)).is_err());
        }
    }
    for pareto_front in [Dtlz2::pareto_front, Dtlz3::pareto_front] {
        for (first, second) in [(-0.1, 0.0), (0.0, 1.01), (f64::NAN, 0.0)] {
            assert!(std::panic::catch_unwind(|| pareto_front(first, second)).is_err());
        }
    }
}

#[test]
fn dtlz3_shares_the_dtlz2_global_front() {
    for n in [3, 12, 137] {
        let mut point = vec![0.5; n];
        point[1] = 0.25;
        let reference = Dtlz2::pareto_front(0.5, 0.25);
        for (actual, expected) in Dtlz3::f(point).into_iter().zip(reference) {
            close(actual, expected);
        }
        for (actual, expected) in Dtlz3::pareto_front(0.5, 0.25).into_iter().zip(reference) {
            close(actual, expected);
        }
    }
}

#[test]
fn dtlz3_matches_off_front_values() {
    // At a distance coordinate of 0.55, cos(20π(x - 0.5)) is -1.
    let objectives = Dtlz3::f(vec![0.0, 1.0, 0.55, 0.5]);
    assert_eq!(objectives.len(), Dtlz3::NF);
    for (actual, expected) in objectives.into_iter().zip([0.0, 201.25, 0.0]) {
        close(actual, expected);
    }
    // At 0.6 and 0.7 the cosine terms are 1, leaving a radius of 6.
    let objectives = Dtlz3::f(vec![0.5, 0.5, 0.6, 0.7]);
    for (actual, expected) in
        objectives
            .into_iter()
            .zip([3.0, 3.0, 6.0 * std::f64::consts::FRAC_1_SQRT_2])
    {
        close(actual, expected);
    }
}

#[test]
fn step2_matches_plateaus_and_half_integer_jumps() {
    for (coordinate, expected) in [
        ((-0.5_f64).next_down(), 1.0),
        (-0.5, 0.0),
        ((-0.5_f64).next_up(), 0.0),
        (0.5_f64.next_down(), 0.0),
        (0.5, 1.0),
        (0.5_f64.next_up(), 1.0),
    ] {
        close(Step2::f(vec![coordinate]), expected);
    }
    close(Step2::f(vec![-1.51, 1.49, 2.5]), 14.0);
    Step2::check_minimizer(30);
}
