//! Runs a history as a gas cycle and checks that its net work is the
//! Heisenberg area.
//!
//! A positive step expands the gas by that many litres at constant pressure;
//! a negative step raises its pressure by that many bar at constant volume.
//! The cycle does the steps as given, then undoes each step in the same
//! order, which closes a loop in the pressure–volume plane. Its net work is
//! `-twice_area` litre·bar: negative area runs an engine, positive area a
//! refrigerator.
//!
//! Run with `cargo run --example heat_engine -- -5 5`.

use pleccative::History;

/// One litre·bar in joules.
const JOULES_PER_LITRE_BAR: f64 = 100.0;

/// The gas: volume in litres and pressure in bar.
#[derive(Clone, Copy, Debug)]
struct Gas {
    /// Volume in litres. Positive.
    volume: f64,
    /// Pressure in bar. Positive.
    pressure: f64,
}

impl Gas {
    /// One litre at one bar.
    const START: Self = Self {
        volume: 1.0,
        pressure: 1.0,
    };

    /// Applies one step, scaled by `direction` (`1.0` going out, `-1.0`
    /// coming back), and returns the work the gas did in litre·bar.
    fn apply(&mut self, step: f64, direction: f64) -> f64 {
        let delta = step.abs() * direction;
        if step >= 0.0 {
            let work = self.pressure * delta;
            self.volume += delta;
            return work;
        }

        self.pressure += delta;
        0.0
    }
}

/// Work done on the way out and on the way back, in litre·bar.
fn cycle_work(steps: &[f64]) -> (f64, f64) {
    let mut gas = Gas::START;
    let out: f64 = steps.iter().map(|&step| gas.apply(step, 1.0)).sum();
    let back: f64 = steps.iter().map(|&step| gas.apply(step, -1.0)).sum();

    (out, back)
}

/// Reads the steps from the command line, or uses `-5 5` when none are given.
fn steps_from_args() -> Vec<i32> {
    let steps: Vec<i32> = std::env::args()
        .skip(1)
        .map(|arg| {
            arg.parse()
                .unwrap_or_else(|_| panic!("not an integer step: {arg}"))
        })
        .collect();

    if steps.is_empty() { vec![-5, 5] } else { steps }
}

/// Names what a cycle with this net work is.
fn verdict(net: f64) -> &'static str {
    if net > 0.0 {
        "engine"
    } else if net < 0.0 {
        "refrigerator"
    } else {
        "no net work"
    }
}

/// Prints the cycle for the given steps and checks it against the area.
fn main() {
    let steps = steps_from_args();
    let history: History<i32> = steps.iter().copied().collect();
    let heisenberg = history.heisenberg();

    let as_float: Vec<f64> = steps.iter().copied().map(f64::from).collect();
    let (out, back) = cycle_work(&as_float);
    let net = out + back;
    let predicted = -heisenberg.area() * 2.0;

    println!("history      {steps:?}");
    println!("heisenberg   {heisenberg}");
    println!("ledger       {}", history.ledger());
    println!("work out     {out:+} L·bar");
    println!("work back    {back:+} L·bar");
    println!(
        "net          {net:+} L·bar ({:+} J), {}",
        net * JOULES_PER_LITRE_BAR,
        verdict(net)
    );
    println!("-twice_area  {predicted:+} L·bar");

    assert!(
        (net - predicted).abs() < 1e-9,
        "net work should equal -twice_area"
    );
}
