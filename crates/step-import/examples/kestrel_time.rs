//! Review probe: times a volume question on STEP files.
//! `kestrel_time REPS LEN|le:SHARE FILE..`
use quantity::Length;
use step_import::{ImportOptions, StepImport, import_step};
use topo::{Budget, Settle};
fn main() {
    let tol = geom_core::Tol::witness();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let reps: usize = args[0].parse().unwrap();
    for path in &args[2..] {
        let name = path.rsplit('/').next().unwrap();
        let text = std::fs::read_to_string(path).unwrap();
        let body =
            match std::panic::catch_unwind(|| import_step(&text, &ImportOptions::default(), tol)) {
                Ok(Ok(StepImport::Solid { body, .. })) => body,
                _ => {
                    println!("{name}: no solid");
                    continue;
                }
            };
        for q in args[1].split(',') {
            let settle = if let Some(share) = q.strip_prefix("le:") {
                let first = topo::mass_properties(
                    &body,
                    tol,
                    Settle::Resolution(Length::from_meters(1e-6)).within(Budget::readings(1e6)),
                );
                let Ok(first) = first else {
                    println!("{name} {q}: refused");
                    continue;
                };
                let v = first.enclosure.volume;
                Settle::AtMost {
                    bound: v * share.parse::<f64>().unwrap(),
                    tolerance: 0.0,
                    name: geom_core::test_support::StandIn::Reading.erased(),
                }
            } else {
                Settle::Resolution(Length::from_meters(q.parse().unwrap()))
            };
            let mut times = vec![];
            let mut said = String::new();
            for _ in 0..reps {
                let t = std::time::Instant::now();
                let (m, work) = geom_brep::props::quad::work_spent_by(|| {
                    topo::mass_properties(
                        &body,
                        tol,
                        settle.within(topo::Budget::work(
                            geom_brep::props::quad::KERNEL_QUESTION_WORK,
                        )),
                    )
                });
                times.push(t.elapsed().as_secs_f64() * 1e3);
                said = match m {
                    Ok(m) => format!(
                        "{:?} V {:.10} ± {:.3e} A {:.6} ± {:.3e} work {work}",
                        m.stop,
                        m.enclosure.volume,
                        m.enclosure.volume_pad,
                        m.enclosure.surface_area,
                        m.enclosure.area_pad
                    ),
                    Err(e) => format!(
                        "ERR {} work {work}",
                        format!("{e:?}").chars().take(200).collect::<String>()
                    ),
                };
            }
            let t: Vec<String> = times.iter().map(|t| format!("{t:.1}")).collect();
            println!("{name} {q}: [{}] ms {said}", t.join(" "));
        }
    }
}
