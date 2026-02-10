use crate::hir::GateKind;
use crate::ir::{IR, IROp};

pub fn optimize_ir(mut ir: IR) -> IR {
    let mut out: Vec<IROp> = Vec::with_capacity(ir.ops.len());
    let mut i = 0;

    while i < ir.ops.len() {
        if is_identity(&ir.ops[i]) {
            i += 1;
            continue;
        }
        if let Some((merged, consumed)) = try_merge_rot(&ir.ops, i) {
            out.push(merged);
            i += consumed;
            continue;
        }
        if let Some(consumed) = try_cancel_pair(&ir.ops, i) {
            i += consumed;
            continue;
        }
        out.push(ir.ops[i].clone());
        i += 1;
    }

    out.retain(|op| !is_identity(op));
    ir.ops = out;
    ir
}

fn is_identity(op: &IROp) -> bool {
    matches!(op, IROp::Gate { kind: GateKind::I, .. })
}

fn same_qubits(at: &[u32], ac: &[u32], bt: &[u32], bc: &[u32]) -> bool {
    at == bt && ac == bc
}

fn try_cancel_pair(ops: &[IROp], i: usize) -> Option<usize> {
    if i + 1 >= ops.len() { return None; }
    let (a, b) = (&ops[i], &ops[i + 1]);
    match (a, b) {
        (
            IROp::Gate { kind: ak, targets: at, controls: ac, params: ap },
            IROp::Gate { kind: bk, targets: bt, controls: bc, params: bp },
        ) => {
            if !ap.is_empty() || !bp.is_empty() { return None; }
            if !same_qubits(at, ac, bt, bc) { return None; }

            let self_inv = matches!(ak, GateKind::H|GateKind::X|GateKind::Y|GateKind::Z|GateKind::CX|GateKind::CCX);
            if self_inv && ak == bk { return Some(2); }

            let inv_pair =
                (*ak == GateKind::S && *bk == GateKind::SDG) ||
                (*ak == GateKind::SDG && *bk == GateKind::S) ||
                (*ak == GateKind::T && *bk == GateKind::TDG) ||
                (*ak == GateKind::TDG && *bk == GateKind::T);

            if inv_pair { return Some(2); }
            None
        }
        _ => None,
    }
}

fn try_merge_rot(ops: &[IROp], i: usize) -> Option<(IROp, usize)> {
    if i + 1 >= ops.len() { return None; }
    match (&ops[i], &ops[i + 1]) {
        (
            IROp::Gate { kind: ak, targets: at, controls: ac, params: ap },
            IROp::Gate { kind: bk, targets: bt, controls: bc, params: bp },
        ) => {
            if !ac.is_empty() || !bc.is_empty() { return None; }
            if at.len()!=1 || bt.len()!=1 || at[0]!=bt[0] { return None; }
            if ak == bk && matches!(ak, GateKind::RX|GateKind::RY|GateKind::RZ) && ap.len()==1 && bp.len()==1 {
                let merged = IROp::Gate {
                    kind: *ak,
                    targets: at.clone(),
                    controls: vec![],
                    params: vec![ap[0] + bp[0]],
                };
                return Some((merged, 2));
            }
            None
        }
        _ => None,
    }
}

