use crate::backends::Backend;
use crate::hir::GateKind;
use crate::ir::{IR, IROp};

pub struct Qasm3Backend;

impl Backend for Qasm3Backend {
    fn emit(&self, ir: &IR) -> Result<String, String> {
        Ok(emit_qasm3(ir))
    }
}

fn emit_qasm3(ir: &IR) -> String {
    let mut out = String::new();

    out.push_str("OPENQASM 3.0;\n");
    out.push_str("include \"stdgates.inc\";\n\n"); // OpenQASM 3 standard library :contentReference[oaicite:3]{index=3}

    out.push_str(&format!("qubit[{}] q;\n", ir.num_qubits));
    out.push_str(&format!("bit[{}] c;\n\n", ir.num_cbits.max(1)));

    for op in &ir.ops {
        match op {
            IROp::Gate { kind, targets, controls, params } => {
                out.push_str(&qasm3_gate(*kind, targets, controls, params));
            }
            IROp::Measure { qubit, cbit } => {
                // QASM3 measurement assignment form :contentReference[oaicite:4]{index=4}
                out.push_str(&format!("c[{cbit}] = measure q[{qubit}];\n"));
            }
        }
    }

    out
}

fn qasm3_gate(kind: GateKind, t: &[u32], c: &[u32], p: &[f64]) -> String {
    match kind {
        GateKind::H => format!("h q[{}];\n", t[0]),
        GateKind::X => format!("x q[{}];\n", t[0]),
        GateKind::Y => format!("y q[{}];\n", t[0]),
        GateKind::Z => format!("z q[{}];\n", t[0]),
        GateKind::S => format!("s q[{}];\n", t[0]),
        GateKind::SDG => format!("sdg q[{}];\n", t[0]),
        GateKind::T => format!("t q[{}];\n", t[0]),
        GateKind::TDG => format!("tdg q[{}];\n", t[0]),

        // Standard library has cx/cx aliasing; emit lowercase cx :contentReference[oaicite:5]{index=5}
        GateKind::CX => format!("cx q[{}], q[{}];\n", c[0], t[0]),
        GateKind::CCX => format!("ccx q[{}], q[{}], q[{}];\n", c[0], c[1], t[0]),

        GateKind::RX => format!("rx({}) q[{}];\n", p[0], t[0]),
        GateKind::RY => format!("ry({}) q[{}];\n", p[0], t[0]),
        GateKind::RZ => format!("rz({}) q[{}];\n", p[0], t[0]),

        GateKind::I => String::new(), // omit identity
    }
}

