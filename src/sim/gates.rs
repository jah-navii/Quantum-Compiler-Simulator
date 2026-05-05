// Author: Jahnavi — v2 simulator module

use num_complex::Complex64;
use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_4};

use crate::hir::GateKind;

/// A 2×2 complex unitary matrix stored in row-major order.
pub type Mat2 = [[Complex64; 2]; 2];

#[inline]
fn c(re: f64, im: f64) -> Complex64 {
    Complex64::new(re, im)
}

/// Return the 2×2 unitary for the given gate kind.
/// For rotation gates (RX, RY, RZ) the angle is read from params[0].
/// CX and CCX both return the X matrix because their control logic is handled
/// at the application layer — only the target-qubit transformation is needed here.
pub fn gate_matrix(kind: GateKind, params: &[f64]) -> Mat2 {
    let o = c(1.0, 0.0); // one
    let z = c(0.0, 0.0); // zero
    match kind {
        GateKind::I => [[o, z], [z, o]],
        GateKind::X | GateKind::CX | GateKind::CCX => [[z, o], [o, z]],
        GateKind::Y => [[z, c(0.0, -1.0)], [c(0.0, 1.0), z]],
        GateKind::Z => [[o, z], [z, c(-1.0, 0.0)]],
        GateKind::H => {
            let h = c(FRAC_1_SQRT_2, 0.0);
            [[h, h], [h, -h]]
        }
        GateKind::S => [[o, z], [z, c(0.0, 1.0)]],
        GateKind::SDG => [[o, z], [z, c(0.0, -1.0)]],
        GateKind::T => [[o, z], [z, Complex64::from_polar(1.0, FRAC_PI_4)]],
        GateKind::TDG => [[o, z], [z, Complex64::from_polar(1.0, -FRAC_PI_4)]],
        GateKind::RX => {
            // Rₓ(θ) = [[cos θ/2, −i sin θ/2], [−i sin θ/2, cos θ/2]]
            let (s, c_) = f64::sin_cos(params[0] / 2.0);
            [[c(c_, 0.0), c(0.0, -s)], [c(0.0, -s), c(c_, 0.0)]]
        }
        GateKind::RY => {
            // Rᵧ(θ) = [[cos θ/2, −sin θ/2], [sin θ/2, cos θ/2]]
            let (s, c_) = f64::sin_cos(params[0] / 2.0);
            [[c(c_, 0.0), c(-s, 0.0)], [c(s, 0.0), c(c_, 0.0)]]
        }
        GateKind::RZ => {
            // R_z(θ) = [[e^{−iθ/2}, 0], [0, e^{iθ/2}]]
            let half = params[0] / 2.0;
            [[Complex64::from_polar(1.0, -half), z], [z, Complex64::from_polar(1.0, half)]]
        }
    }
}
