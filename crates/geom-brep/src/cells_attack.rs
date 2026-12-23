//! **A moving chart's cells, attacked by search** (NEVER MERGE as it
//! stands: a reviewer's rows for PR 9843): every member's partials, area
//! and normals lie in the cells read on the net's brackets.
#![allow(clippy::unwrap_used, clippy::panic, clippy::cast_precision_loss)]

use crate::offset_meters::{CellResolution, window_normal_turn};
use crate::patch_bound::{cells_across_creases, cells_refined};
use geom::NurbsSurface;
use geom_core::interval::Interval;
use geom_core::scalar_map::Included as _;
use geom_core::spline::KnotVector;
use geom_core::{Bounds as _, Point3, Real as _, Vec3};
use test_utils::fuzz::Rng;

fn knots(rng: &mut Rng) -> (KnotVector, usize) {
    let p = 1 + rng.below(3);
    let mut k = vec![0.0; p + 1];
    if p > 1 {
        for j in 0..rng.below(3) {
            k.extend(vec![
                (j + 1) as f64 / 3.0 - 0.1 * rng.unit();
                1 + rng.below(p - 1)
            ]);
        }
    }
    k.extend(vec![1.0; p + 1]);
    let n = k.len() - p - 1;
    (KnotVector::clamped(k, p).unwrap(), n)
}

fn meets(a: Interval, b: Interval) -> bool {
    a.lo() <= b.hi() && b.lo() <= a.hi()
}

#[test]
fn a_moving_charts_cells_hold_every_members() {
    let mut rng = test_utils::fuzz::start("cells_attack");
    let (mut held, mut turns, mut refused) = (0_usize, 0_usize, 0_usize);
    let draws = std::env::var("DRAWS").map_or(100, |d| d.parse().unwrap());
    for draw in 0..draws {
        let ((ku, nu), (kv, nv)) = (knots(&mut rng), knots(&mut rng));
        let w = rng.log_uniform(1e-9, 0.1);
        let rational = rng.below(2) == 0;
        let sheared = rng.below(2) == 0;
        let weights: Vec<f64> = (0..nu * nv)
            .map(|_| if rational { rng.range(0.4, 2.5) } else { 1.0 })
            .collect();
        let base: Vec<[f64; 3]> = (0..nu * nv)
            .map(|k| {
                let (x, y) = (
                    (k / nv) as f64 / (nu - 1) as f64,
                    (k % nv) as f64 / (nv - 1) as f64,
                );
                [x, y, rng.range(-0.2, 0.2)]
            })
            .collect();
        // Sheared: every point moves by its own height times one number.
        let half: Vec<[f64; 3]> = base
            .iter()
            .map(|p| {
                if sheared {
                    [w * p[1], 0.0, 0.0]
                } else {
                    [w * rng.unit(), w * rng.unit(), w * rng.unit()]
                }
            })
            .collect();
        let flat = NurbsSurface::<f64>::new(
            ku.clone(),
            kv.clone(),
            vec![Point3::new(0.0, 0.0, 0.0); nu * nv],
            weights.clone(),
        )
        .unwrap()
        .included::<Interval>();
        let boxed = NurbsSurface::<Interval>::new(
            flat.knot_values_u().clone(),
            flat.knot_values_v().clone(),
            base.iter()
                .zip(&half)
                .map(|(p, h)| {
                    let [x, y, z] =
                        core::array::from_fn(|k| Interval::from_bounds(p[k] - h[k], p[k] + h[k]));
                    Point3::new(x, y, z)
                })
                .collect(),
            weights.iter().map(|&w| Interval::from_f64(w)).collect(),
        )
        .unwrap();
        let members: Vec<NurbsSurface<Interval>> = (0..4)
            .map(|_| {
                let s = [-1.0, 1.0][rng.below(2)];
                let control = base
                    .iter()
                    .zip(&half)
                    .map(|(p, h)| {
                        let [x, y, z] = core::array::from_fn(|k| {
                            let f = if sheared {
                                s
                            } else {
                                [-1.0, 1.0, rng.range(-1.0, 1.0)][rng.below(3)]
                            };
                            (p[k] + f * h[k]).clamp(p[k] - h[k], p[k] + h[k])
                        });
                        Point3::new(x, y, z)
                    })
                    .collect();
                NurbsSurface::<f64>::new(ku.clone(), kv.clone(), control, weights.clone())
                    .unwrap()
                    .included()
            })
            .collect();
        let sets = [cells_across_creases(&boxed), cells_refined(&boxed, 4)];
        for cells in sets.iter().flatten() {
            for cell in cells {
                for m in &members {
                    let at = |(a, b): (f64, f64), f: f64| {
                        Interval::from_f64((a + (b - a) * f).clamp(a, b))
                    };
                    let (fu, fv) = (rng.range(0.001, 0.999), rng.range(0.001, 0.999));
                    let j = m.ders(at(cell.u, fu), at(cell.v, fv));
                    let read = [
                        (j.du, cell.s_u),
                        (j.dv, cell.s_v),
                        (j.duu, cell.s_uu),
                        (j.duv, cell.s_uv),
                        (j.dvv, cell.s_vv),
                    ];
                    for (k, (d, c)) in read.iter().enumerate() {
                        for (x, c) in d.to_array().iter().zip(c) {
                            assert!(
                                !c.is_certified() || meets(*x, *c),
                                "draw {draw} partial {k}: {x:?} outside {c:?}"
                            );
                        }
                    }
                    let area = j.du.cross(j.dv).norm();
                    assert!(!(j.du.norm().lo() > cell.s_u_sup), "draw {draw}: |S_u|");
                    assert!(!(j.dv.norm().lo() > cell.s_v_sup), "draw {draw}: |S_v|");
                    assert!(
                        !(area.lo() > cell.m_sup),
                        "draw {draw}: area {area:?} over {}",
                        cell.m_sup
                    );
                    assert!(
                        !(area.hi() < cell.m_inf),
                        "draw {draw}: area {area:?} under {}",
                        cell.m_inf
                    );
                    held += 1;
                }
            }
        }
        let window = [0.1, 0.9, 0.2, 0.8];
        for resolution in CellResolution::LADDER {
            let Some(turn) = window_normal_turn(&boxed, &[window], resolution) else {
                refused += 1;
                continue;
            };
            for m in &members {
                let n = |rng: &mut Rng| -> Vec3<f64> {
                    let j = m.ders(
                        Interval::from_f64(rng.range(0.1, 0.9)),
                        Interval::from_f64(rng.range(0.2, 0.8)),
                    );
                    let n = j.du.cross(j.dv);
                    let mid = |x: Interval| 0.5 * (x.lo() + x.hi());
                    Vec3::new(mid(n.x), mid(n.y), mid(n.z))
                };
                for _ in 0..10 {
                    let (a, b) = (n(&mut rng), n(&mut rng));
                    let angle = a.cross(b).norm().atan2(a.dot(b));
                    assert!(
                        angle <= turn + 1e-9,
                        "draw {draw}: turns {angle} past {turn} at {resolution:?}"
                    );
                    turns += 1;
                }
            }
        }
    }
    println!("held {held}, turns {turns}, refused {refused}");
    assert!(held > 0 && turns > 0);
}
