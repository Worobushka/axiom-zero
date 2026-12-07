//! Example 05: Attribute Profiles (`strict`, `strict_math`, `no_unsafe`, `strict_std`)
//! and Zero-Allocation `FixedAttractor` (`no_std` compatible).
//!
//! Run with: `cargo run --example 05_strict_profiles_and_fixed_attractor`

use axiom_zero::{
    axiom_zero, sqrt_newton_f32, total_clamp_f32, total_copy_slice, total_div_f32_eps,
    FixedAttractor, Presence,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TelemetryState {
    Nominal,
    Clamped,
    Recovered,
}

#[axiom_zero(strict)]
fn strict_sensor_step(samples: &[f32], scratch: &mut [f32]) -> Presence<f32> {
    let copied = total_copy_slice(scratch, samples);
    if copied == 0 {
        return Presence::boundary(0.0);
    }
    let clamped = total_clamp_f32(*scratch.first().unwrap_or(&0.0), 0.0, 100.0);
    let root = sqrt_newton_f32(clamped);
    let ratio = total_div_f32_eps(root, clamped, 1e-18, 0.0);
    Presence::new(ratio)
}

#[axiom_zero(allow_math)]
fn permissive_trigonometry(theta: f32) -> f32 {
    theta.sin()
}

fn main() {
    let mut orbit = FixedAttractor::new(
        TelemetryState::Nominal,
        [TelemetryState::Clamped, TelemetryState::Recovered],
    );
    let mut scratch = [0.0_f32; 4];

    let reading = strict_sensor_step(&[9.0, 16.0], &mut scratch);
    let _phase = *orbit.step();
    let trig = permissive_trigonometry(0.5);

    println!("FixedAttractor phase: {:?}", orbit.current_state());
    println!("Strict sensor output: {:?} (scratch={:?})", reading, scratch);
    println!("allow_math sin(0.5): {:.6}", trig);
}
