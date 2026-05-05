// Author: Jahnavi — v2 simulator module

use num_complex::Complex64;

/// A state vector for an n-qubit system: 2^n complex amplitudes.
/// Qubit 0 is the least significant bit of every basis-state index.
pub struct StateVec {
    pub amps: Vec<Complex64>,
    pub num_qubits: u32,
}

impl StateVec {
    /// Initialise the all-zero state |0...0⟩.
    pub fn new(num_qubits: u32) -> Self {
        let size = 1usize << num_qubits;
        let mut amps = vec![Complex64::new(0.0, 0.0); size];
        amps[0] = Complex64::new(1.0, 0.0);
        StateVec { amps, num_qubits }
    }
}
