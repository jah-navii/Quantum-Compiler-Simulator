use crate::diag::Diagnostic;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct CircuitDTO {
    pub version: u32,
    pub num_qubits: u32,
    pub ops: Vec<OpDTO>,
}

#[derive(Debug, Deserialize)]
pub struct OpDTO {
    pub op: String,
    pub targets: Option<Vec<u32>>,
    pub controls: Option<Vec<u32>>,
    pub params: Option<Vec<f64>>,
    pub qubit: Option<u32>,
    pub cbit: Option<u32>,
}

pub fn parse_json(input: &str) -> Result<CircuitDTO, String> {
    serde_json::from_str::<CircuitDTO>(input).map_err(|e| e.to_string())
}

use crate::ast::*;
pub fn dto_to_ast(dto: CircuitDTO) -> Result<AstCircuit, Vec<Diagnostic>> {
    let mut diags = vec![];

    if dto.version != 1 {
        diags.push(
            Diagnostic::error("E010", "version", format!("Unsupported version {}", dto.version))
                .with_help("Only version 1 is supported."),
        );
    }

    let mut ops = Vec::with_capacity(dto.ops.len());
    for (i, op) in dto.ops.into_iter().enumerate() {
        let base = format!("ops[{i}]");
        let opname = op.op.to_ascii_lowercase();

        if opname == "measure" {
            let qubit = match op.qubit {
                Some(q) => q,
                None => {
                    diags.push(
                        Diagnostic::error("E011", format!("{base}.qubit"), "Missing 'qubit' for measure")
                            .with_help(r#"Example: { "op":"measure","qubit":0,"cbit":0 }"#),
                    );
                    continue;
                }
            };
            ops.push(AstOp::Measure(AstMeasure { qubit, cbit: op.cbit }));
        } else {
            let targets = op.targets.unwrap_or_default();
            let controls = op.controls.unwrap_or_default();
            let params = op.params.unwrap_or_default();

            if targets.is_empty() {
                diags.push(
                    Diagnostic::warning("W001", format!("{base}.targets"), format!("Gate '{}' has no targets", opname)),
                );
            }

            ops.push(AstOp::Gate(AstGate {
                name: opname,
                targets,
                controls,
                params,
            }));
        }
    }

    if diags.iter().any(|d| matches!(d.severity, crate::diag::Severity::Error)) {
        return Err(diags);
    }

    Ok(AstCircuit { num_qubits: dto.num_qubits, ops })
}

