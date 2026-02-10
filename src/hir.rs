#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GateKind {
    H, X, Y, Z,
    S, SDG,
    T, TDG,
    CX, CCX,
    RX, RY, RZ,
    I, // internal identity
}

#[derive(Debug)]
pub struct HirCircuit {
    pub num_qubits: u32,
    pub num_cbits: u32,
    pub ops: Vec<HirOp>,
}

#[derive(Debug)]
pub enum HirOp {
    Gate(HirGate),
    Measure(HirMeasure),
}

#[derive(Debug, Clone)]
pub struct HirGate {
    pub kind: GateKind,
    pub targets: Vec<u32>,
    pub controls: Vec<u32>,
    pub params: Vec<f64>,
}

#[derive(Debug, Clone)]
pub struct HirMeasure {
    pub qubit: u32,
    pub cbit: u32,
}

