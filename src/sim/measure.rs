// Author: Jahnavi — v2 simulator module

use num_complex::Complex64;
use rand::Rng;

use crate::sim::statevec::StateVec;

/// Measure qubit `qubit` using the Born rule: sample an outcome proportional to
/// |amplitude|², collapse the statevector onto that outcome, and return 0 or 1.
pub fn measure(sv: &mut StateVec, qubit: u32, rng: &mut impl Rng) -> u8 {
    let mask = 1usize << qubit as usize;

    // Probability of outcome 0: sum |amp|^2 over all basis states where bit `qubit` is 0.
    let prob0: f64 = sv
        .amps
        .iter()
        .enumerate()
        .filter(|(idx, _)| idx & mask == 0)
        .map(|(_, amp)| amp.norm_sqr())
        .sum();

    let outcome = if rng.r#gen::<f64>() < prob0 { 0u8 } else { 1u8 };

    // Collapse: zero out any amplitude inconsistent with the outcome, then renormalise.
    let norm = if outcome == 0 { prob0.sqrt() } else { (1.0 - prob0).sqrt() };
    for (idx, amp) in sv.amps.iter_mut().enumerate() {
        let bit = ((idx >> qubit as usize) & 1) as u8;
        if bit != outcome {
            *amp = Complex64::new(0.0, 0.0);
        } else {
            *amp = Complex64::new(amp.re / norm, amp.im / norm);
        }
    }

    outcome
}
