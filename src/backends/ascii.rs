use crate::backends::Backend;
use crate::hir::GateKind;
use crate::ir::{IR, IROp};

pub struct AsciiBackend;

impl Backend for AsciiBackend {
    fn emit(&self, ir: &IR) -> Result<String, String> {
        Ok(emit_ascii(ir))
    }
}

fn emit_ascii(ir: &IR) -> String {
    let nq = ir.num_qubits as usize;
    if nq == 0 { return "EMPTY CIRCUIT\n".to_string(); }

    let mut cols: Vec<Vec<String>> = vec![];

    for op in &ir.ops {
        match op {
            IROp::Gate { kind, targets, controls, params } => {
                cols.push(render_gate(*kind, targets, controls, params, nq));
            }
            IROp::Measure { qubit, .. } => {
                let mut col = vec!["──".to_string(); nq];
                col[*qubit as usize] = "M ".to_string();
                cols.push(col);
            }
        }
    }

    let mut lines: Vec<String> = (0..nq).map(|q| format!("q{}: ", q)).collect();
    for col in cols {
        for q in 0..nq {
            lines[q].push_str(&col[q]);
        }
    }
    lines.join("\n") + "\n"
}

fn render_gate(kind: GateKind, t: &[u32], c: &[u32], _p: &[f64], nq: usize) -> Vec<String> {
    let mut col = vec!["──".to_string(); nq];

    match kind {
        GateKind::H => col[t[0] as usize] = "H ".to_string(),
        GateKind::X => col[t[0] as usize] = "X ".to_string(),
        GateKind::Y => col[t[0] as usize] = "Y ".to_string(),
        GateKind::Z => col[t[0] as usize] = "Z ".to_string(),
        GateKind::S => col[t[0] as usize] = "S ".to_string(),
        GateKind::SDG => col[t[0] as usize] = "S†".to_string(),
        GateKind::T => col[t[0] as usize] = "T ".to_string(),
        GateKind::TDG => col[t[0] as usize] = "T†".to_string(),
        GateKind::RX => col[t[0] as usize] = "Rx".to_string(),
        GateKind::RY => col[t[0] as usize] = "Ry".to_string(),
        GateKind::RZ => col[t[0] as usize] = "Rz".to_string(),
        GateKind::CX => {
            let cc = c[0] as usize;
            let tt = t[0] as usize;
            let (lo, hi) = if cc < tt { (cc, tt) } else { (tt, cc) };
            col[cc] = "■ ".to_string();
            col[tt] = "X ".to_string();
            for q in lo+1..hi { col[q] = "│ ".to_string(); }
        }
        GateKind::CCX => {
            let c0 = c[0] as usize;
            let c1 = c[1] as usize;
            let tt = t[0] as usize;
            let mut pts = vec![c0, c1, tt];
            pts.sort_unstable();
            let (lo, hi) = (pts[0], pts[2]);
            col[c0] = "■ ".to_string();
            col[c1] = "■ ".to_string();
            col[tt] = "X ".to_string();
            for q in lo+1..hi {
                if col[q] == "──" { col[q] = "│ ".to_string(); }
            }
        }
        GateKind::I => {}
    }

    for cell in col.iter_mut() {
        if cell.len() == 1 { cell.push(' '); }
        else if cell.len() > 2 { *cell = cell.chars().take(2).collect(); }
    }
    col
}

