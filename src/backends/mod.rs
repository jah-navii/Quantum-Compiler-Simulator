use crate::ir::IR;

pub trait Backend {
    fn emit(&self, ir: &IR) -> Result<String, String>;
}

pub mod ir_dump;
pub mod ascii;
pub mod qasm2;
pub mod qasm3;

pub use ascii::AsciiBackend;
pub use ir_dump::IrBackend;

// QASM backends
pub use qasm2::QasmBackend;     // QASM 2.0
pub use qasm3::Qasm3Backend;    // QASM 3.0

