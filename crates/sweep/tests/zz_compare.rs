//! Scratch: one line per random loft.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use geom_core::{Point2, Tol};
use profile::ProfileLoop;
use profile::test_support::bulge_loop;
use sweep::test_support::stacked_at;
use sweep::{LoftMatch, Section, loft_body};

fn ring(
    rng: &mut test_utils::fuzz::Rng,
    n: usize,
    spin: f64,
    rough: f64,
    r0: f64,
    arcs: u8,
    cw: bool,
) -> ProfileLoop<f64> {
    let step = core::f64::consts::TAU / n as f64;
    let mut pts: Vec<(Point2<f64>, f64)> = Vec::new();
    for k in 0..n {
        let a = spin + step * (k as f64 + rng.range(-0.3, 0.3) * rough);
        let r = r0
            * if arcs == 2 {
                1.0
            } else {
                rng.range(1.0 - 0.6 * rough, 1.0)
            };
        let b = match arcs {
            0 => 0.0,
            1 => {
                if rng.unit() < 0.5 {
                    rng.range(-0.25, 0.4)
                } else {
                    0.0
                }
            }
            _ => (step / 4.0).tan(),
        };
        let a = if arcs == 2 { spin + step * k as f64 } else { a };
        pts.push((Point2::new(r * a.cos(), r * a.sin()), b));
    }
    let _ = cw;
    bulge_loop(pts)
}

#[test]
fn compare_lofts() {
    let mut rng = test_utils::fuzz::pinned("compare", 0x5eed);
    let n_cases: usize = std::env::var("CMP_N")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(400);
    let tol = Tol::witness();
    for case in 0..n_cases {
        let n = 3 + rng.below(4);
        let count = 2 + rng.below(2);
        let degree = if count == 3 && rng.unit() < 0.6 { 2 } else { 1 };
        let rough = rng.range(0.0, 1.0);
        let twist = rng.range(0.0, 2.0);
        let hole = rng.unit() < 0.25;
        let sections: Vec<Section> = (0..count)
            .map(|_| {
                let spin = rng.range(-twist, twist);
                let arcs = rng.below(3) as u8;
                let mut v = vec![ring(&mut rng, n, spin, rough, 1.0, arcs, false)];
                if hole {
                    let spin = rng.range(-twist, twist);
                    let arcs = rng.below(3) as u8;
                    v.push(ring(&mut rng, 4, spin, 0.0, 0.1, arcs, true));
                }
                v
            })
            .collect();
        let tilt = if rng.unit() < 0.3 {
            rng.range(-0.3, 0.3)
        } else {
            0.0
        };
        let zs: Vec<f64> = (0..count).map(|i| 1.3 * i as f64).collect();
        let mut places = stacked_at(&zs);
        if tilt != 0.0 {
            let m = sweep::test_support::turn_about(
                [0.0, 0.0, 1.3 * (count - 1) as f64],
                [1.0, 0.0, 0.0],
                tilt,
            );
            *places.last_mut().unwrap() =
                sweep::test_support::rigid_places(&[m], tol).pop().unwrap();
        }
        let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            loft_body::<f64>(&sections, &places, &LoftMatch::InOrder, degree, tol)
        }));
        let line = match out {
            Err(_) => "PANIC".to_string(),
            Ok(Ok(b)) => {
                let r =
                    topo::mass_properties(&b.body, tol, topo::test_support::pinned_resolution(tol));
                let census =
                    topo::validate_pseudomanifold(&b.body, &topo::ContactRecords::default(), tol)
                        .is_ok();
                match r {
                    Ok(r) => format!(
                        "OK v {:.9} a {:.7} e {} f {} census {census}",
                        r.enclosure.volume,
                        r.enclosure.surface_area,
                        b.body.edges().count(),
                        b.body.faces().count()
                    ),
                    Err(e) => format!(
                        "OK unmeasured {}",
                        format!("{e:?}").chars().take(60).collect::<String>()
                    ),
                }
            }
            Ok(Err(e)) => {
                let d: String = format!("{e:?}").chars().take(130).collect();
                format!("ERR {}", d.replace('\n', " "))
            }
        };
        println!(
            "CMP {case} n{n} c{count} d{degree} hole{hole} tilt{} | {line}",
            tilt != 0.0
        );
    }
    panic!("printed");
}
