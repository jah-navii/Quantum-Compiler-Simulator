use qc_frontend::compile_json_to_ir;
use qc_frontend::opt::optimize_ir;
use std::fs;
use std::path::PathBuf;

/// Helper: read JSON from examples/
fn load_example(name: &str) -> String {
    let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.push("examples");
    path.push(name);

    fs::read_to_string(&path)
        .unwrap_or_else(|_| panic!("Failed to read example file: {:?}", path))
}

#[test]
fn bell_compiles() {
    let json = load_example("bell.json");
    let ir = compile_json_to_ir(&json).expect("bell.json should compile");

    assert_eq!(ir.num_qubits, 2);
    assert_eq!(ir.num_cbits, 2);
    assert_eq!(ir.ops.len(), 4);
}

#[test]
fn ghz_compiles() {
    let json = load_example("ghz.json");
    let ir = compile_json_to_ir(&json).expect("ghz.json should compile");

    assert_eq!(ir.num_qubits, 3);
    assert_eq!(ir.num_cbits, 3);
}

#[test]
fn cancel_is_optimized() {
    let json = load_example("cancel.json");
    let ir = compile_json_to_ir(&json).expect("cancel.json should compile");
    let opt = optimize_ir(ir);

    // After optimization, only measurement should remain
    assert_eq!(opt.ops.len(), 1);
    let s = format!("{:?}", opt.ops[0]);
    assert!(s.contains("Measure"));
}

#[test]
fn rotations_merge() {
    let json = load_example("rotations.json");
    let ir = compile_json_to_ir(&json).expect("rotations.json should compile");
    let opt = optimize_ir(ir);

    // RX merged → RX, RZ, Measure
    assert_eq!(opt.ops.len(), 3);
    let dump = format!("{:?}", opt.ops);
    assert!(dump.contains("RX"));
    assert!(dump.contains("RZ"));
}

#[test]
fn out_of_bounds_qubit_errors() {
    let json = load_example("error_oob.json");
    let err = compile_json_to_ir(&json)
        .err()
        .expect("error_oob.json should fail");

    let msg = err.iter().map(|d| d.to_string()).collect::<String>();
    assert!(msg.contains("E005"), "Expected E005, got:\n{msg}");
    assert!(msg.contains("targets[0]"), "Expected error path, got:\n{msg}");
}
