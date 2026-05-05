pub mod ast;
pub mod backends;
pub mod diag;
pub mod dto;
pub mod gates;
pub mod hir;
pub mod ir;
pub mod lower;
pub mod opt;
pub mod sim;
pub mod validate;

use diag::Diagnostic;
use ir::IR;

/// Public API: compile JSON to IR (validated + lowered).
pub fn compile_json_to_ir(json: &str) -> Result<IR, Vec<Diagnostic>> {
    let dto = dto::parse_json(json).map_err(|e| vec![Diagnostic::json_parse(e)])?;
    let ast = dto::dto_to_ast(dto)?;
    let hir = validate::validate_ast(ast)?;
    let ir = lower::lower_hir_to_ir(hir);
    Ok(ir)
}

