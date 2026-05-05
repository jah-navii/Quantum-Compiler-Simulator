// Author: Jahnavi — v2 simulator module

use qrf_sim::hir::GateKind;
use qrf_sim::ir::{IROp, IR};
use qrf_sim::sim::{simulate, simulate_with_shots};

fn bell_ir_no_measure() -> IR {
    IR {
        num_qubits: 2,
        num_cbits: 0,
        ops: vec![
            IR::gate(GateKind::H, vec![0], vec![], vec![]),
            IR::gate(GateKind::CX, vec![1], vec![0], vec![]),
        ],
    }
}

fn bell_ir_with_measure() -> IR {
    IR {
        num_qubits: 2,
        num_cbits: 2,
        ops: vec![
            IR::gate(GateKind::H, vec![0], vec![], vec![]),
            IR::gate(GateKind::CX, vec![1], vec![0], vec![]),
            IROp::Measure { qubit: 0, cbit: 0 },
            IROp::Measure { qubit: 1, cbit: 1 },
        ],
    }
}

// Bell state: H on q0 then CX(q0→q1) produces (|00⟩ + |11⟩)/√2.
// With qubit 0 as LSB, the non-zero amplitudes are at index 0 (|00⟩) and index 3 (|11⟩).
#[test]
fn test_bell_statevector() {
    let result = simulate(&bell_ir_no_measure());
    let sv = &result.statevector;
    let inv_sqrt2 = 1.0_f64 / 2.0_f64.sqrt();
    let eps = 1e-9;

    assert_eq!(sv.len(), 4);
    assert!((sv[0].re - inv_sqrt2).abs() < eps, "sv[0].re = {}", sv[0].re);
    assert!(sv[0].im.abs() < eps);
    assert!(sv[1].norm_sqr() < eps * eps, "sv[1] should be 0");
    assert!(sv[2].norm_sqr() < eps * eps, "sv[2] should be 0");
    assert!((sv[3].re - inv_sqrt2).abs() < eps, "sv[3].re = {}", sv[3].re);
    assert!(sv[3].im.abs() < eps);
}

// GHZ: H on q0, CX(q0→q1), CX(q0→q2) produces (|000⟩ + |111⟩)/√2.
// With qubit 0 as LSB, |000⟩ = index 0 and |111⟩ = index 7.
#[test]
fn test_ghz_statevector() {
    let ir = IR {
        num_qubits: 3,
        num_cbits: 0,
        ops: vec![
            IR::gate(GateKind::H, vec![0], vec![], vec![]),
            IR::gate(GateKind::CX, vec![1], vec![0], vec![]),
            IR::gate(GateKind::CX, vec![2], vec![0], vec![]),
        ],
    };
    let result = simulate(&ir);
    let sv = &result.statevector;
    let inv_sqrt2 = 1.0_f64 / 2.0_f64.sqrt();
    let eps = 1e-9;

    assert_eq!(sv.len(), 8);
    for (i, amp) in sv.iter().enumerate() {
        if i == 0 || i == 7 {
            assert!((amp.re - inv_sqrt2).abs() < eps, "sv[{i}].re = {}", amp.re);
            assert!(amp.im.abs() < eps, "sv[{i}].im = {}", amp.im);
        } else {
            assert!(amp.norm_sqr() < eps * eps, "sv[{i}] should be 0, got {amp}");
        }
    }
}

// H on |0⟩ gives [1/√2, 1/√2]; X on |0⟩ gives [0, 1].
#[test]
fn test_single_gate_h() {
    let ir = IR {
        num_qubits: 1,
        num_cbits: 0,
        ops: vec![IR::gate(GateKind::H, vec![0], vec![], vec![])],
    };
    let result = simulate(&ir);
    let sv = &result.statevector;
    let inv_sqrt2 = 1.0_f64 / 2.0_f64.sqrt();
    let eps = 1e-9;
    assert!((sv[0].re - inv_sqrt2).abs() < eps);
    assert!((sv[1].re - inv_sqrt2).abs() < eps);
}

#[test]
fn test_single_gate_x() {
    let ir = IR {
        num_qubits: 1,
        num_cbits: 0,
        ops: vec![IR::gate(GateKind::X, vec![0], vec![], vec![])],
    };
    let result = simulate(&ir);
    let sv = &result.statevector;
    let eps = 1e-9;
    assert!(sv[0].norm_sqr() < eps * eps, "|0⟩ amplitude should be 0 after X");
    assert!((sv[1].re - 1.0).abs() < eps, "|1⟩ amplitude should be 1 after X");
}

// Bell-state shots: with 10 000 shots only "00" and "11" should appear, each ~50%.
#[test]
fn test_bell_shots() {
    let counts = simulate_with_shots(&bell_ir_with_measure(), 10_000);

    // "01" and "10" must never appear — they violate the Bell-state entanglement.
    assert_eq!(counts.get("01").copied().unwrap_or(0), 0, "unexpected '01' outcomes");
    assert_eq!(counts.get("10").copied().unwrap_or(0), 0, "unexpected '10' outcomes");

    let c00 = counts.get("00").copied().unwrap_or(0);
    let c11 = counts.get("11").copied().unwrap_or(0);
    assert_eq!(c00 + c11, 10_000, "all shots must be '00' or '11'");

    // With 10 000 shots the binomial standard deviation is ~50, so ±500 is very generous.
    assert!(c00 > 4500 && c00 < 5500, "'00' count out of expected range: {c00}");
    assert!(c11 > 4500 && c11 < 5500, "'11' count out of expected range: {c11}");
}
