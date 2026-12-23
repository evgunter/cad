//! Reviewer rows (never merge as they stand): a moving chart's cells, turn
//! and arm held to its members', integral and rational, sheared, creased
//! and at degree one to three.
#![allow(clippy::unwrap_used, clippy::panic, clippy::cast_precision_loss)]

use super::*;
use geom_core::Point3;

struct Rng(u64);
impl Rng {
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 11) as f64 / (1_u64 << 53) as f64
    }
    fn within(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.unit()
    }
    fn below(&mut self, n: usize) -> usize {
        (self.unit() * n as f64) as usize
    }
}

fn knots(r: &mut Rng, crease: bool) -> KnotVector {
    let p = 1 + r.below(3);
    let mut k = vec![0.0; p + 1];
    if p > 1 && r.below(2) == 0 {
        let m = if crease { p } else { 1 };
        k.extend(vec![r.within(0.2, 0.8); m]);
    }
    k.extend(vec![1.0; p + 1]);
    KnotVector::clamped(k, p).unwrap()
}

#[test]
fn a_moving_charts_cells_turn_and_arm_hold_every_members() {
    let rounds: u64 = std::env::var("REVIEW_ROUNDS")
        .ok()
        .and_then(|x| x.parse().ok())
        .unwrap_or(16);
    let (mut held, mut turned, mut armed, mut refined) = (0, 0, 0, 0);
    for round in 0..rounds {
        let mut r = Rng(round * 7919 + 3);
        let crease = r.below(2) == 0;
        let (ku, kv) = (knots(&mut r, crease), knots(&mut r, crease));
        let (nu, nv) = (ku.control_count(), kv.control_count());
        let rational = r.below(2) == 0;
        let (shear, w) = (
            r.within(-0.8, 0.8),
            [0.0, 1e-9, 1e-3, 1e-2, 5e-2][r.below(5)],
        );
        let mut base = Vec::new();
        for i in 0..nu {
            for j in 0..nv {
                let (x, y) = (i as f64 / (nu - 1) as f64, j as f64 / (nv - 1) as f64);
                base.push([x + shear * y, y + 0.1 * r.unit(), 0.3 * r.unit()]);
            }
        }
        let weights: Vec<f64> = (0..nu * nv)
            .map(|_| if rational { r.within(0.5, 2.0) } else { 1.0 })
            .collect();
        let half: Vec<[f64; 3]> = base.iter().map(|_| [0; 3].map(|_| w * r.unit())).collect();
        let boxed = base
            .iter()
            .zip(&half)
            .map(|(b, h)| {
                let c = |k: usize| Interval::from_bounds(b[k] - h[k], b[k] + h[k]);
                Point3::new(c(0), c(1), c(2))
            })
            .collect();
        let shell = NurbsSurface::new(
            ku.clone(),
            kv.clone(),
            base.iter().map(|b| Point3::new(b[0], b[1], b[2])).collect(),
            weights.clone(),
        )
        .unwrap()
        .included();
        let moving = NurbsSurface::new(
            shell.knot_values_u().clone(),
            shell.knot_values_v().clone(),
            boxed,
            shell.weights().to_vec(),
        )
        .unwrap();
        let Ok(cells) = cells_across_creases(&moving) else {
            continue;
        };
        let fine = cells_refined(&moving, 4).unwrap_or_default();
        refined += usize::from(!fine.is_empty());
        for member in 0..8 {
            let ends = member < 4;
            let control: Vec<Point3<f64>> = base
                .iter()
                .zip(&half)
                .map(|(b, h)| {
                    let mut c = |k: usize| {
                        let s = if ends {
                            [-1.0, 1.0][r.below(2)]
                        } else {
                            r.within(-1.0, 1.0)
                        };
                        b[k] + s * h[k]
                    };
                    Point3::new(c(0), c(1), c(2))
                })
                .collect();
            let m = NurbsSurface::new(ku.clone(), kv.clone(), control, weights.clone()).unwrap();
            for cell in cells.iter().chain(&fine) {
                for _ in 0..6 {
                    let u = r.within(cell.u.0, cell.u.1);
                    let v = r.within(cell.v.0, cell.v.1);
                    let j = m.ders(u, v);
                    for (what, got, of) in [
                        ("S_u", j.du, &cell.s_u),
                        ("S_v", j.dv, &cell.s_v),
                        ("S_uu", j.duu, &cell.s_uu),
                        ("S_uv", j.duv, &cell.s_uv),
                        ("S_vv", j.dvv, &cell.s_vv),
                    ] {
                        for (x, e) in [got.x, got.y, got.z].into_iter().zip(of) {
                            assert!(
                                !e.is_certified() || (e.lo() - 1e-11 <= x && x <= e.hi() + 1e-11),
                                "round {round}: {what} {x} outside {e:?}"
                            );
                        }
                    }
                    let area = j.du.cross(j.dv).norm();
                    for (x, sup) in [
                        (j.du.norm(), cell.s_u_sup),
                        (j.dv.norm(), cell.s_v_sup),
                        (area, cell.m_sup),
                    ] {
                        assert!(
                            sup.is_nan() || x <= sup + 1e-11,
                            "round {round}: {x} past {sup}"
                        );
                    }
                    held += 1;
                }
            }
            let window = [
                r.within(0.0, 0.4),
                r.within(0.6, 1.0),
                r.within(0.0, 0.4),
                r.within(0.6, 1.0),
            ];
            let at = |a: f64, b: f64| {
                let j = m.ders(a, b);
                let n = j.du.cross(j.dv);
                n / n.norm()
            };
            for resolution in crate::CellResolution::LADDER {
                let Some(turn) =
                    crate::offset_meters::window_normal_turn(&moving, &[window], resolution)
                else {
                    continue;
                };
                turned += 1;
                for _ in 0..12 {
                    let a = at(
                        r.within(window[0], window[1]),
                        r.within(window[2], window[3]),
                    );
                    let b = at(
                        r.within(window[0], window[1]),
                        r.within(window[2], window[3]),
                    );
                    let angle = a.cross(b).norm().atan2(a.dot(b));
                    assert!(
                        angle <= turn + 1e-11,
                        "round {round}: turned {angle} past {turn}"
                    );
                }
            }
            // The arm at a member's own point, against the member's own arm.
            let q = m.eval(r.unit(), r.unit());
            let reach = r.within(0.05, 1.0);
            let wide = crate::ChartArmCells::spans(&moving).unwrap().arm(q, reach);
            let own = crate::ChartArmCells::spans(&m.included())
                .unwrap()
                .arm(q, reach);
            if let Ok(wide) = wide {
                armed += 1;
                let own = own.unwrap_or_else(|e| {
                    panic!("round {round}: the box reads {wide}, its member {e:?}")
                });
                assert!(
                    wide <= own * (1.0 + 1e-12),
                    "round {round}: {wide} past the member's {own}"
                );
            }
        }
    }
    println!("held {held}, turned {turned}, armed {armed}, refined charts {refined}");
    assert!(held > 0 && turned > 0 && armed > 0);
}
