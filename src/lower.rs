use crate::hir::*;
use crate::ir::*;

pub fn lower_hir_to_ir(h: HirCircuit) -> IR {
    let mut ops = Vec::with_capacity(h.ops.len());
    for op in h.ops {
        match op {
            HirOp::Gate(g) => ops.push(IR::gate(g.kind, g.targets, g.controls, g.params)),
            HirOp::Measure(m) => ops.push(IROp::Measure { qubit: m.qubit, cbit: m.cbit }),
        }
    }
    IR { num_qubits: h.num_qubits, num_cbits: h.num_cbits, ops }
}

