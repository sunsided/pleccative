//! Mixes waves of one frequency and checks that the complex pleccative is the
//! loudness that interference destroyed.
//!
//! A wave with amplitude `a` and phase `φ` is the complex number `a·e^(iφ)`,
//! and the mix of two waves is the sum of their numbers. Opposite waves can
//! add up to silence. The pleccative remembers that they were there: each
//! added wave contributes half of the amplitude that it destroyed, at the
//! phase of the mix before it.
//!
//! Run with `cargo run --example interference --features complex -- 3@0 4@90`.
//! Each argument is `amplitude@degrees`. The default is three-phase power,
//! which is silent.

use std::f64::consts::TAU;

use num_complex::Complex64;
use pleccative::ComplexFold;

/// Samples of one wave period. More samples find the peak more exactly.
const SAMPLES: u32 = 20_000;

/// Parses a wave such as `3@90`: amplitude 3, phase 90 degrees.
///
/// Returns `None` if the text has a different form, or if the amplitude is
/// negative or not finite.
fn parse_wave(text: &str) -> Option<Complex64> {
    let (amplitude, degrees) = text.split_once('@')?;
    let amplitude: f64 = amplitude.parse().ok()?;
    let degrees: f64 = degrees.parse().ok()?;
    let valid = amplitude.is_finite() && amplitude >= 0.0 && degrees.is_finite();

    valid.then(|| Complex64::from_polar(amplitude, degrees.to_radians()))
}

/// Reads the waves from the command line, or uses the three-phase default.
///
/// # Errors
///
/// If an argument is not a wave, returns a message that names it.
fn waves_from_args() -> Result<Vec<Complex64>, String> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        args = ["1@0", "1@120", "1@240"].map(String::from).to_vec();
    }

    args.iter()
        .map(|arg| parse_wave(arg).ok_or_else(|| format!("not amplitude@degrees: {arg}")))
        .collect()
}

/// Measures the peak of the mixed waves over one period, sample by sample.
fn measured_peak(waves: &[Complex64]) -> f64 {
    (0..SAMPLES)
        .map(|sample| {
            let time = TAU * f64::from(sample) / f64::from(SAMPLES);
            let level: f64 = waves
                .iter()
                .map(|wave| wave.norm() * (time + wave.arg()).cos())
                .sum();
            level.abs()
        })
        .fold(0.0, f64::max)
}

/// Writes a complex number as amplitude and phase.
fn polar(number: Complex64) -> String {
    if number.norm() < 1e-9 {
        return "silence".to_owned();
    }

    format!("{:.3} @ {:+.0}°", number.norm(), number.arg().to_degrees())
}

/// Mixes the waves one after the other and checks each loss against the
/// measured peaks.
///
/// # Errors
///
/// If an argument is not a wave, returns a message that names it.
fn main() -> Result<(), String> {
    let waves = waves_from_args()?;
    let mut mix = ComplexFold::default();
    let mut peak = 0.0;

    println!("{:<18}{:<18}destroyed by this wave", "wave", "mix");
    for (index, &wave) in waves.iter().enumerate() {
        let next = mix + ComplexFold::from(wave);
        let lost = next.pleccative - mix.pleccative;

        let next_peak = measured_peak(&waves[..=index]);
        let measured = (peak + wave.norm() - next_peak) / 2.0;
        println!(
            "{:<18}{:<18}2 × {:.3}",
            polar(wave),
            polar(next.value),
            lost.norm()
        );
        assert!(
            (lost.norm() - measured).abs() < 1e-6 * (1.0 + peak + wave.norm()),
            "the pleccative must be half of the measured loss"
        );

        (mix, peak) = (next, next_peak);
    }

    println!();
    println!("value        {}", polar(mix.value));
    println!("pleccative   {}", polar(mix.pleccative));

    Ok(())
}
