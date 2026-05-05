use qrf_sim::backends::{AsciiBackend, Backend, IrBackend, QasmBackend, Qasm3Backend};
use qrf_sim::compile_json_to_ir;
use std::fs;
use std::io::{self, Read};

#[derive(Clone, Copy)]
enum OutFmt {
    Ir,
    Ascii,
    Qasm2,
    Qasm3,
    Counts,
}

fn main() {
    // Usage:
    //   qrf_sim --in file.json --out ir|ascii|qasm2|qasm3 [--no-opt]
    //   cat file.json | qrf_sim --out ascii

    let mut input_path: Option<String> = None;
    let mut out = OutFmt::Ir;
    let mut optimize = true;

    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--in" => {
                input_path = Some(args.next().unwrap_or_default());
            }
            "--out" => {
                let v = args.next().unwrap_or_default();
                out = match v.as_str() {
                    "ir" => OutFmt::Ir,
                    "ascii" => OutFmt::Ascii,
                    "qasm2" => OutFmt::Qasm2,
                    "qasm3" => OutFmt::Qasm3,
                    "counts" => OutFmt::Counts,
                    _ => {
                        eprintln!("Invalid --out. Use ir|ascii|qasm2|qasm3|counts");
                        std::process::exit(2);
                    }
                }
            }
            "--no-opt" => optimize = false,
            "--help" | "-h" => {
                eprintln!(
                    "qrf_sim\n\
                     USAGE:\n\
                     QRFsim --in file.json --out ir|ascii|qasm2|qasm3|counts [--no-opt]\n\
                     cat file.json | qrf_sim --out ascii\n\
                     counts: run 1024 shots and print a measurement histogram\n"
                );
                return;
            }
            other => {
                eprintln!("Unknown arg: {other}");
                std::process::exit(2);
            }
        }
    }

    let input = match read_input(input_path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(2);
        }
    };

    let mut ir = match compile_json_to_ir(&input) {
        Ok(ir) => ir,
        Err(diags) => {
            for d in diags {
                eprintln!("{d}");
            }
            std::process::exit(1);
        }
    };

    if optimize {
        ir = qrf_sim::opt::optimize_ir(ir);
    }

    if let OutFmt::Counts = out {
        let counts = qrf_sim::sim::simulate_with_shots(&ir, 1024);
        let mut entries: Vec<_> = counts.into_iter().collect();
        entries.sort_by(|(a, _), (b, _)| a.cmp(b));
        for (bitstring, count) in entries {
            println!("{bitstring}: {count}");
        }
        return;
    }

    let backend: Box<dyn Backend> = match out {
        OutFmt::Ir => Box::new(IrBackend),
        OutFmt::Ascii => Box::new(AsciiBackend),
        OutFmt::Qasm2 => Box::new(QasmBackend),
        OutFmt::Qasm3 => Box::new(Qasm3Backend),
        OutFmt::Counts => unreachable!(),
    };

    match backend.emit(&ir) {
        Ok(text) => print!("{text}"),
        Err(e) => {
            eprintln!("Backend error: {e}");
            std::process::exit(1);
        }
    }
}

fn read_input(path: Option<String>) -> Result<String, String> {
    if let Some(p) = path {
        fs::read_to_string(p).map_err(|e| format!("Failed to read file: {e}"))
    } else {
        let mut s = String::new();
        io::stdin()
            .read_to_string(&mut s)
            .map_err(|e| format!("Failed to read stdin: {e}"))?;
        Ok(s)
    }
}

