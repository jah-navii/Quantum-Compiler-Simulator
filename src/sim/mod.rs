// Author: Jahnavi — v2 simulator module

pub mod apply;
pub mod gates;
pub mod measure;
pub mod result;
pub mod statevec;

use std::collections::HashMap;

use rand::Rng;

use crate::ir::{IROp, IR};
use crate::sim::apply::{apply_1q, apply_controlled};
use crate::sim::gates::gate_matrix;
use crate::sim::measure::measure;
use crate::sim::result::SimResult;
use crate::sim::statevec::StateVec;

/// Run a single simulation of `ir` and return the final statevector and classical bits.
pub fn simulate(ir: &IR) -> SimResult {
    simulate_with_rng(ir, &mut rand::thread_rng())
}

/// Run `shots` independent simulations and return a histogram of measurement outcomes.
/// Each key is the classical-bit register formatted as a string, with cbit 0 on the right
/// (e.g. for 2 cbits: "00", "01", "10", "11").
pub fn simulate_with_shots(ir: &IR, shots: usize) -> HashMap<String, usize> {
    let mut rng = rand::thread_rng();
    let mut counts: HashMap<String, usize> = HashMap::new();
    for _ in 0..shots {
        let result = simulate_with_rng(ir, &mut rng);
        // Build the key MSB-first (highest cbit index on the left) to match
        // the conventional quantum register display order.
        let key: String = result
            .cbits
            .iter()
            .rev()
            .map(|&b| if b == 0 { '0' } else { '1' })
            .collect();
        *counts.entry(key).or_insert(0) += 1;
    }
    counts
}

fn simulate_with_rng(ir: &IR, rng: &mut impl Rng) -> SimResult {
    let mut sv = StateVec::new(ir.num_qubits);
    let mut cbits = vec![0u8; ir.num_cbits as usize];

    for op in &ir.ops {
        match op {
            IROp::Gate { kind, targets, controls, params } => {
                let mat = gate_matrix(*kind, params);
                let target = targets[0];
                if controls.is_empty() {
                    apply_1q(&mut sv, target, &mat);
                } else {
                    apply_controlled(&mut sv, controls, target, &mat);
                }
            }
            IROp::Measure { qubit, cbit } => {
                cbits[*cbit as usize] = measure(&mut sv, *qubit, rng);
            }
        }
    }

    SimResult { statevector: sv.amps, cbits }
}
