use benchfun::{Ackley, Bounded, MultiObjective, SingleObjective, Zdt1};

fn main() {
    let ackley_score = Ackley::f(vec![1.0; 4]);
    println!("Ackley search bounds: {:?}", Ackley::BOUNDS);
    println!("Ackley objective gap: {}", ackley_score - Ackley::MINIMUM);

    let objectives = Zdt1::f(vec![0.25, 0.1]);
    let reference = Zdt1::pareto_front(objectives[0]);
    println!("ZDT1 objectives: {objectives:?}");
    println!("ZDT1 Pareto-front objectives at the same first objective: {reference:?}");
}
