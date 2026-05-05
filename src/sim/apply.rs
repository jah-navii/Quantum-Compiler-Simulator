// Author: Jahnavi — v2 simulator module

use crate::sim::gates::Mat2;
use crate::sim::statevec::StateVec;

/// Apply a 2×2 unitary to a single target qubit.
///
/// Bit-manipulation trick: for target qubit `t`, every pair of amplitudes the gate
/// couples differs only at bit `t`. We enumerate them by treating the 2^(n-1) other
/// bits as a "compressed" index `i`, then inserting a 0-bit (i0) or 1-bit (i1) at
/// position `t` via integer arithmetic. This visits every coupled pair exactly once
/// without ever materialising the full 2^n × 2^n gate matrix.
pub fn apply_1q(sv: &mut StateVec, target: u32, mat: &Mat2) {
    let n = sv.num_qubits;
    let half = 1usize << (n - 1);
    let t = target as usize;
    for i in 0..half {
        // Split i around bit t: lower holds bits below t, upper holds bits above t.
        let lower = i & ((1 << t) - 1);
        let upper = (i >> t) << (t + 1);
        let i0 = upper | lower;       // basis state with bit t = 0
        let i1 = i0 | (1 << t);      // basis state with bit t = 1
        let a = sv.amps[i0];
        let b = sv.amps[i1];
        sv.amps[i0] = mat[0][0] * a + mat[0][1] * b;
        sv.amps[i1] = mat[1][0] * a + mat[1][1] * b;
    }
}

/// Apply a controlled 2×2 unitary: `mat` is applied to `target` only when every
/// qubit in `controls` is in state |1⟩.  The same index-splitting trick as apply_1q
/// is used; the guard on `ctrl_mask` avoids touching amplitude pairs where at least
/// one control qubit is |0⟩.
pub fn apply_controlled(sv: &mut StateVec, controls: &[u32], target: u32, mat: &Mat2) {
    let n = sv.num_qubits;
    let half = 1usize << (n - 1);
    let t = target as usize;
    let ctrl_mask: usize = controls.iter().fold(0, |acc, &c| acc | (1 << c as usize));
    for i in 0..half {
        let lower = i & ((1 << t) - 1);
        let upper = (i >> t) << (t + 1);
        let i0 = upper | lower;
        let i1 = i0 | (1 << t);
        // Only apply the gate when every control bit is |1⟩ in the i0 index.
        if (i0 & ctrl_mask) == ctrl_mask {
            let a = sv.amps[i0];
            let b = sv.amps[i1];
            sv.amps[i0] = mat[0][0] * a + mat[0][1] * b;
            sv.amps[i1] = mat[1][0] * a + mat[1][1] * b;
        }
    }
}
