//! REVIEW PROBE 12187: single poses, written out.
use geom::{Curve3, NurbsCurve3};
use geom_core::{Band, KnotVector, Point3, Tol, Vec3};
use std::sync::Arc;
use topo::shell::rv::{PCurve, PEdge, cut, pair, wall};
fn p(x: f64, y: f64, z: f64) -> Point3<f64> {
    Point3::new(x, y, z)
}
fn arc(c: &[Point3<f64>]) -> PCurve {
    let d = c.len() - 1;
    let k = [vec![0.0; d + 1], vec![1.0; d + 1]].concat();
    PCurve::Carrier(
        Curve3::Nurbs(Arc::new(
            NurbsCurve3::new(
                KnotVector::clamped(k, d).unwrap(),
                c.to_vec(),
                vec![1.0; d + 1],
            )
            .unwrap(),
        )),
        (0.0, 1.0),
        true,
    )
}
fn main() {
    let eps = 1e-9;
    let band = Band::linear_at(Tol::witness(), eps).unwrap();
    // B: the flat z = 0 over x in [-1, end], y in [-1, 1].
    let b = |end: f64, base: u64| {
        let c = [
            p(-1.0, -1.0, 0.0),
            p(end, -1.0, 0.0),
            p(end, 1.0, 0.0),
            p(-1.0, 1.0, 0.0),
        ];
        let es: Vec<_> = (0..4usize)
            .map(|i| PEdge {
                edge: base + i as u64,
                start: (base + i as u64, c[i]),
                end: (base + (i as u64 + 1) % 4, c[(i + 1) % 4]),
                curve: PCurve::Line,
            })
            .collect();
        wall(p(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0), &es)
    };
    // A: in y = 0, a tooth whose tip dips `dip` past z = 0 at x = 0, its left side
    // rising at slope `m`, straight or as an arc.
    for (what, bent) in [("straight", false), ("arc", true)] {
        for dip in [0.9 * eps, 0.0, -0.9 * eps] {
            for m in [1e-2, 1e-3, 1e-4] {
                for back in [0.5, 0.25, 0.1, -20.0 * m] {
                    // B ends `back·ε/m` short of the tip
                    let end = -back * eps / m;
                    let (tip, l, r) = (
                        p(0.0, 0.0, -dip),
                        p(-0.5, 0.0, 0.5 * m - dip),
                        p(0.4, 0.0, 0.6),
                    );
                    let left = if bent {
                        arc(&[
                            tip,
                            p(-0.25, 0.0, 0.25 * m - dip),
                            p(-0.5, 0.0, 0.5 * m - dip + 0.01),
                        ])
                    } else {
                        PCurve::Line
                    };
                    let l = if bent {
                        p(-0.5, 0.0, 0.5 * m - dip + 0.01)
                    } else {
                        l
                    };
                    let a = wall(
                        p(0.0, 0.0, 0.0),
                        Vec3::new(0.0, 1.0, 0.0),
                        &[
                            PEdge {
                                edge: 1,
                                start: (1, tip),
                                end: (2, l),
                                curve: left,
                            },
                            PEdge {
                                edge: 2,
                                start: (2, l),
                                end: (3, p(-0.5, 0.0, 0.6)),
                                curve: PCurve::Line,
                            },
                            PEdge {
                                edge: 3,
                                start: (3, p(-0.5, 0.0, 0.6)),
                                end: (4, r),
                                curve: PCurve::Line,
                            },
                            PEdge {
                                edge: 4,
                                start: (4, r),
                                end: (1, tip),
                                curve: PCurve::Line,
                            },
                        ],
                    );
                    let got = pair(&a, &b(end, 20), band);
                    let far = |t: f64| t / eps;
                    println!(
                        "{what:8} dip {:5.2} slope {m:.0e} B ends {:9.1} eps short; the walls overlap {:9.1} eps along the line: {}",
                        dip / eps,
                        far(-end),
                        far(end + (dip / m).max(0.0)).max(0.0).min(if dip > 0.0 {
                            f64::INFINITY
                        } else {
                            0.0
                        }),
                        match got {
                            Ok(None) => "CLEAR".into(),
                            Ok(Some(o)) => format!("crosses {:.1} eps", o / eps),
                            Err(_) => "in band".into(),
                        }
                    );
                }
            }
        }
    }
    let _ = cut;
}
