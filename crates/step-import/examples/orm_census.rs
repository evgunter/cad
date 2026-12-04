//! ORM measurement M2 driver (throwaway; never lands): imports each file
//! named on the command line at default options and prints the outcome.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::print_stdout,
    clippy::print_stderr,
    clippy::panic
)]

use geom_core::Tol;
use step_import::{ImportOptions, StepImport, import_step};

fn main() {
    let tol = Tol::witness();
    eprintln!("ORM run eps={:e} k={}", tol.eps(), tol.k());
    for path in std::env::args().skip(1) {
        eprintln!("ORM FILE {path}");
        let bytes = std::fs::read(&path).unwrap();
        let text = String::from_utf8_lossy(&bytes).into_owned();
        let t0 = std::time::Instant::now();
        let r = std::panic::catch_unwind(|| import_step(&text, &ImportOptions::default(), tol));
        let dt = t0.elapsed().as_secs_f64();
        match r {
            Ok(Ok(StepImport::Solid { body, eps_in, .. })) => {
                let body = body.into_body();
                eprintln!(
                    "ORM OUTCOME ok solid eps_in={eps_in:e} solids={} faces={} secs={dt:.1}",
                    body.solids().count(),
                    body.faces().count()
                );
            }
            Ok(Ok(_)) => eprintln!("ORM OUTCOME ok wireframe secs={dt:.1}"),
            Ok(Err(e)) => {
                let debug = format!("{e:?}");
                let head: String = debug.chars().take(300).collect();
                eprintln!(
                    "ORM OUTCOME err one_record={} secs={dt:.1} debug={} render={}",
                    debug.contains("step_one_record\"") || debug.contains("step_one_record,"),
                    head.replace('\n', " "),
                    e.render().replace('\n', " | ")
                );
            }
            Err(_) => eprintln!("ORM OUTCOME panic secs={dt:.1}"),
        }
    }
}
