// Author: Jahnavi — v2 simulator module

use num_complex::Complex64;

/// The result of a single simulation run.
pub struct SimResult {
    /// Final statevector amplitudes; index i represents basis state |i⟩ with qubit 0 as the LSB.
    pub statevector: Vec<Complex64>,
    /// Classical bit register after any Measure operations, indexed by cbit number.
    pub cbits: Vec<u8>,
}
