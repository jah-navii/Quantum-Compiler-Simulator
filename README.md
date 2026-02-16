### Quantum Circuit Frontend Compiler (Rust)

QRF Simulator is a modular Quantum Circuit Frontend Compiler written in Rust.

This module provides:
```
-JSON-based circuit input

-Abstract Syntax Tree (AST)

-Semantic validation (HIR)

-Intermediate Representation (IR)

-Optimization passes

-Multi-format output:

  --IR dump

  --ASCII circuit visualization

  --OpenQASM 2.0

  --OpenQASM 3.0
```
This project is the frontend component of the larger QR Simulator system.

## Features
```
** Structured compiler pipeline
** Strict semantic validation
** Human-readable error diagnostics
** OpenQASM 2.0 and 3.0 export
** ASCII circuit visualization
** Lightweight optimization passes
** CLI interface
```
## Compiler Architecture

```JSON Input -> DTO (serde) -> AST (normalized) -> HIR (validated) -> IR (backend-ready) -> Outputs (IR / ASCII / QASM2 / QASM3)```

## Installation 

** Clone:
```bash
   git clone <repo-url>
   cd QRFsim
```
** Build:
   ```bash
      cargo build
   ```
** Run Help:
```bash
   cargo rub -- --help
   ```
## Input Format (JSON)

```json
{
  "version": 1,
  "num_qubits": 2,
  "ops": [
    { "op": "h",  "targets": [0] },
    { "op": "cx", "controls": [0], "targets": [1] },
    { "op": "measure", "qubit": 0, "cbit": 0 },
    { "op": "measure", "qubit": 1, "cbit": 1 }
  ]
}
```

## Supported Gates
```
___________________________
| Gate    | Description   |
|h        | Hardmard      |
|x,y,z    | Pauli         |
|s, sdg   | Phase         |
|t, tdg   | T gates       |
|CX       | CNOT          |
|CCX      | Toffoli       |
|rx,ry,rz | Rotation      |
```

## Running QRF Simulator

** Run with file:
```bash
   cargo run -- --in bell.json --out ir
   ```
** Run using stdin:
```bash
   cat bell.json | cargo run -- --out ascii
```

To run using examples:
```bash
cargo run -- --in examples/toffoli.json --out qasm2
cargo run -- --in examples/ghz.json --out qasm3
cargo run -- --in examples/bell.json --out qasm3
```
## Output Modes

** IR (Internal Representation):
```bash
   cargo run -- --in bell.json --out ir
```
** ASCII Virtualization:
```bash
   cargo run -- --in bell.json --out ascii
```
  ``` ** Example: **
      q0: H ■ M ──
      q1: ──X ──M
 ```     
** OpenQASM 2.0:
```bash
   cargo run -- --in bell.json --out qasm2
```
** OpenQASM 3.0:
```bash
   cargo run -- --in bell.json --out qasm3
```
** To Disable Optimization:
```bash
   cargo run -- --in bell.json --out ir --no-opt
```
## Error Handling Example 
```
** Invalid qubit index:
   Error E005: Qubit index out of range
   at ops[0].targets[0]
   help: Valid qubit range is 0..1
```
## Project Structure
```
src/
  main.rs
  lib.rs
  dto.rs
  ast.rs
  hir.rs
  ir.rs
  validate.rs
  lower.rs
  opt.rs
  gates.rs
  diag.rs
  backends/
    ascii.rs
    ir_dump.rs
    qasm2.rs
    qasm3.rs
examples/
    bell.json
    cancel.json
    error_arity.json
    error_measure.json
    error_ooob.json
    ghz.json
    parallel.json
    rotations.json
    toffoli.json
tests/
    frontend.rs
```    
## Future Extensions 
```
** Simulator Backend integration
** OpenQASM 3.0 dynamic control
** Advanced optimization passes
** Circuit benchmarking
** Performance profiling
```
## Collaborators
```
Rohit Bantupalli
```
```
Bheemappa Halavar
```
