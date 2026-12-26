//! `plover_time <reps> <len,len> <file>...`: each file's bodies measured.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use geom_core::{Bounds as _, Tol};
use step_import::{ImportOptions, StepImport, import_step};
fn main() {
    let tol = Tol::witness();
    let mut args = std::env::args().skip(1);
    let reps: usize = args.next().unwrap().parse().unwrap();
    let lens: Vec<f64> = args
        .next()
        .unwrap()
        .split(',')
        .map(|x| x.parse().unwrap())
        .collect();
    for path in args {
        let name = path.rsplit('/').next().unwrap().to_string();
        let text = std::fs::read(&path).unwrap();
        let Ok(StepImport::Solid { body, .. }) = import_step(&text, &ImportOptions::default(), tol)
        else {
            println!("{name}: no solid");
            continue;
        };
        for &len in &lens {
            let mut times = vec![];
            let mut said = String::new();
            for _ in 0..reps {
                let t = std::time::Instant::now();
                let m = topo::mass_properties(
                    &body,
                    tol,
                    topo::Settle::Resolution(quantity::Length::from_meters(len)).within(
                        topo::Budget::work(geom_brep::props::quad::KERNEL_QUESTION_WORK),
                    ),
                );
                times.push(t.elapsed().as_secs_f64() * 1e3);
                said = match m {
                    Ok(m) => format!(
                        "{:?} V={:?} A={:?}",
                        m.stop,
                        m.enclosure.enclosure().volume.map(|e| e.pair()),
                        m.enclosure.area_bracket().ends().map(|e| e.pair())
                    ),
                    Err(e) => format!(
                        "ERR {}",
                        format!("{e:?}").chars().take(160).collect::<String>()
                    ),
                };
            }
            let ts: Vec<String> = times.iter().map(|t| format!("{t:.1}")).collect();
            println!("{name} @{len:e}: [{}] ms {said}", ts.join(" "));
        }
    }
}
