//! Claims 4 and 5, and the author's unrepeated probes: cuts, held to shares.
use crate::common::*;
use geom_core::Tol;
use topo::AtRestBody;

/// The area of the meridian's section by a plane through the axis (one side).
fn area(m: &Curve) -> f64 {
    let n = 4000;
    (0..n)
        .map(|i| {
            let ((r, _), (_, dz)) = m.at((i as f64 + 0.5) / n as f64);
            r * dz / n as f64
        })
        .sum()
}
pub fn cut(
    what: &str,
    body: &AtRestBody<f64>,
    p: &topo::SplitPlane<f64>,
    want: Option<[f64; 2]>,
    tol: Tol,
) -> Option<[AtRestBody<f64>; 2]> {
    let t = std::time::Instant::now();
    let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| topo::split(body, p, tol)));
    let got = match got {
        Ok(g) => g,
        Err(_) => {
            println!("{what}: PANIC");
            return None;
        }
    };
    match got {
        Err(e) => {
            println!(
                "{what}: refused {:.1}s {}",
                t.elapsed().as_secs_f64(),
                short(&e)
            );
            None
        }
        Ok(cut) => {
            let sides = [&cut.above, &cut.below].map(|s| s.body().cloned());
            let v = sides.each_ref().map(|s| s.as_ref().map(vol));
            let mut ok = "";
            if let Some(w) = want {
                for (v, w) in v.iter().zip(w) {
                    match v {
                        Some(Ok((v, pad))) if (v - w).abs() <= pad + 1e-9 && *pad < 1e-2 => {}
                        Some(Err(_)) => ok = " UNMEASURED",
                        None if w == 0.0 => {}
                        _ => ok = " WRONG",
                    }
                }
            }
            println!(
                "{what}: cut{ok} {:.1}s {v:?} want {want:?}",
                t.elapsed().as_secs_f64()
            );
            let [a, b] = sides;
            Some([a?, b?])
        }
    }
}
pub fn run(args: &[String]) {
    let tol = Tol::witness();
    let eps = tol.eps();
    let egg = egg();
    let v = volume(&egg);
    let a = area(&egg);
    let t: Vec<Turn> = match args.get(1).map(String::as_str) {
        Some("4") => vec![Turn::Whole(4)],
        Some("2") => vec![Turn::Whole(2)],
        Some("q") => vec![Turn::Quarter],
        Some("t") => vec![Turn::ThreeQuarters],
        _ => vec![
            Turn::Whole(4),
            Turn::Whole(2),
            Turn::Quarter,
            Turn::ThreeQuarters,
        ],
    };
    // The share on round from `d` within half a turn, of a wall over [0, end].
    let share = |turn: Turn, d: f64| {
        let end = turn.share() * 360.0;
        let d = d.rem_euclid(360.0);
        let over = |a: f64, b: f64| (b.min(end) - a.max(0.0)).max(0.0);
        let up = over(d, d + 180.0) + over(d - 360.0, d - 180.0);
        [up / 360.0 * v, (end - up) / 360.0 * v]
    };
    match args[0].as_str() {
        "turns" => {
            for &turn in &t {
                let body = turned(&egg, turn, tol);
                for d in [
                    1e-4, 0.01, 13.7, 45.0, 60.0, 89.99, 90.0, 120.0, 180.0, 225.0, 269.9, 300.0,
                ] {
                    cut(
                        &format!("{turn:?} at {d}"),
                        &body,
                        &axial(d, tol),
                        Some(share(turn, d)),
                        tol,
                    );
                }
            }
        }
        "tiny" => {
            for &turn in &t {
                let body = turned(&egg, turn, tol);
                for edge in [0.0, 90.0, 180.0] {
                    for k in [0.1, 0.5, 0.9, 1.5, 3.0, 5.0, 9.0, 11.0, 20.0, 100.0, 1000.0] {
                        for s in [1.0, -1.0] {
                            let d = edge + s * k * eps * 180.0 / std::f64::consts::PI;
                            cut(
                                &format!("{turn:?} edge {edge} turned {:+}eps", s * k),
                                &body,
                                &axial(d, tol),
                                Some(share(turn, d)),
                                tol,
                            );
                        }
                    }
                }
            }
        }
        // A plane along the wall's edges, its normal as `sin_cos` rounds it, or turned by a rounding.
        "noise" => {
            for &turn in &t {
                let body = turned(&egg, turn, tol);
                for deg in [0.0f64, 90.0, 180.0, 270.0] {
                    let (sn, c) = (deg / 180.0 * std::f64::consts::PI).sin_cos();
                    cut(
                        &format!(
                            "{turn:?} at {deg} as sin_cos gives it, normal ({:e}, {c:e})",
                            -sn
                        ),
                        &body,
                        &plane([0.0; 3], [-sn, c, 0.0], tol),
                        Some(share(turn, deg)),
                        tol,
                    );
                }
                for by in [1e-17, 1e-16, 1e-15, 1e-13, 1e-12] {
                    for by in [by, -by] {
                        cut(
                            &format!("{turn:?} at 0 turned {by:e} rad"),
                            &body,
                            &plane([0.0; 3], [-by, 1.0, 0.0], tol),
                            Some(share(turn, 0.0)),
                            tol,
                        );
                    }
                }
            }
        }
        // The egg moved as a body, and the plane by the same map: a user's pose.
        "posed" => {
            for &turn in &t {
                let body = turned(&egg, turn, tol);
                for (k, (axis, by, off)) in [
                    ([0.0, 0.0, 1.0], 30.0f64, [0.0; 3]),
                    ([0.0, 0.0, 1.0], 17.0, [0.0; 3]),
                    ([0.0, 0.0, 1.0], 100.0, [3.0, -2.0, 1.0]),
                    ([1.0, 0.0, 0.0], 25.0, [0.0; 3]),
                    ([1.0, 2.0, 3.0], 40.0, [0.1, 0.2, 0.3]),
                    ([0.0, 0.0, 1.0], 0.0, [0.1, 0.2, 0.3]),
                    ([2.0, -1.0, 0.5], 77.0, [0.0; 3]),
                    ([0.0, 0.0, 1.0], 300.0, [0.0; 3]),
                    ([0.0, 0.0, 1.0], 30.0, [100.0, 200.0, 50.0]),
                    ([1.0, 2.0, 3.0], 40.0, [1000.0, -300.0, 20.0]),
                    ([1.0, 0.0, 0.0], 0.0, [100.1, 0.3, 0.0]),
                ]
                .into_iter()
                .enumerate()
                {
                    let axis = geom_core::Vec3::new(axis[0], axis[1], axis[2]).normalize();
                    let turn_by = geom_core::Affine3::rotation_about_axis(
                        geom_core::Point3::origin(),
                        axis,
                        by.to_radians(),
                    );
                    let map = geom_core::Affine3::translation(geom_core::Vec3::new(
                        off[0], off[1], off[2],
                    )) * turn_by;
                    let moved = match topo::transform_rigid(
                        &body,
                        &geom_core::test_support::rigid(&map, tol),
                    )
                    .map(|b| topo::finish(topo::Built::of(b), tol))
                    {
                        Ok(Ok(b)) => b,
                        e => {
                            println!("not moved: {}", short(&e));
                            continue;
                        }
                    };
                    let o = map.transform_point(geom_core::Point3::origin());
                    for deg in [0.0f64, 90.0, 30.0] {
                        let (sn, c) = deg.to_radians().sin_cos();
                        let n = map.transform_vec(geom_core::Vec3::new(-sn, c, 0.0));
                        cut(
                            &format!("{turn:?} pose {k} at {deg}"),
                            &moved,
                            &plane([o.x, o.y, o.z], [n.x, n.y, n.z], tol),
                            Some(share(turn, deg)),
                            tol,
                        );
                    }
                }
            }
        }
        // The same planes about another point of themselves.
        "origin" => {
            for &turn in &t {
                let body = turned(&egg, turn, tol);
                for (deg, n, o) in [
                    (0.0, [0.0, 1.0, 0.0], [0.0, 0.0, 0.5]),
                    (0.0, [0.0, 1.0, 0.0], [0.3, 0.0, -0.7]),
                    (90.0, [-1.0, 0.0, 0.0], [0.0, 0.25, 3.0]),
                    (0.0, [0.0, 1.0, 0.0], [0.0, 0.0, 0.0]),
                ] {
                    cut(
                        &format!("{turn:?} at {deg} about {o:?}"),
                        &body,
                        &plane(o, n, tol),
                        Some(share(turn, deg)),
                        tol,
                    );
                }
                let (s, c) = (30f64.to_radians()).sin_cos();
                cut(
                    &format!("{turn:?} at 30 about a far point"),
                    &body,
                    &plane([7.3 * c, 7.3 * s, 2.0], [-s, c, 0.0], tol),
                    Some(share(turn, 30.0)),
                    tol,
                );
            }
        }
        "off" => {
            for &turn in &t {
                let body = turned(&egg, turn, tol);
                for deg in [0.0f64, 37.0] {
                    for k in [0.5, 0.9, 1.1, 2.0, 5.0, 9.0, 11.0, 20.0, 1e3] {
                        for s in [1.0, -1.0] {
                            let (sn, c) = (deg / 180.0 * std::f64::consts::PI).sin_cos();
                            let n = [-sn, c, 0.0];
                            let o = s * k * eps;
                            let p = plane([n[0] * o, n[1] * o, 0.0], n, tol);
                            let want = if turn.share() == 1.0 {
                                Some([v / 2.0 - 2.0 * a * o, v / 2.0 + 2.0 * a * o])
                            } else {
                                None
                            };
                            cut(
                                &format!("{turn:?} {deg} moved {:+}eps", s * k),
                                &body,
                                &p,
                                want,
                                tol,
                            );
                        }
                    }
                }
            }
        }
        "lean" => {
            for &turn in &t {
                let body = turned(&egg, turn, tol);
                for k in [0.5, 2.0, 9.0, 20.0, 1e3, 1e7] {
                    let n = [0.0, 1.0, k * eps];
                    let want = (turn.share() == 1.0)
                        .then_some([v / 2.0; 2])
                        .filter(|_| k * eps < 1e-3);
                    cut(
                        &format!("{turn:?} leaning {k}eps about the south pole"),
                        &body,
                        &plane([0.0, 0.0, -1.0], n, tol),
                        want,
                        tol,
                    );
                    cut(
                        &format!("{turn:?} leaning {k}eps about z=0.1"),
                        &body,
                        &plane([0.0, 0.0, 0.1], n, tol),
                        want,
                        tol,
                    );
                }
            }
        }
        "again" => {
            for &turn in &t {
                let body = turned(&egg, turn, tol);
                for (d, d2) in [
                    (30.0, 100.0),
                    (0.0, 90.0),
                    (0.0, 45.0),
                    (45.0, 20.0),
                    (10.0, 80.0),
                ] {
                    let Some(h) = cut(
                        &format!("{turn:?} at {d}"),
                        &body,
                        &axial(d, tol),
                        Some(share(turn, d)),
                        tol,
                    ) else {
                        continue;
                    };
                    for (i, h) in h.iter().enumerate() {
                        let Some(q) = cut(
                            &format!("  half {i} again at {d2}"),
                            h,
                            &axial(d2, tol),
                            None,
                            tol,
                        ) else {
                            continue;
                        };
                        let sum: f64 = q.iter().map(|b| vol(b).unwrap().0).sum();
                        println!("    sum {sum} of {}", vol(h).unwrap().0);
                        // An aslant cut clear of the poles too.
                        cut(
                            &format!("  half {i} across at z=0.2"),
                            h,
                            &plane([0.0, 0.0, 0.2], [0.0, 0.0, 1.0], tol),
                            None,
                            tol,
                        );
                    }
                }
            }
        }
        "shapes" => {
            let base = Curve {
                degree: 3,
                knots: vec![0.0, 0.0, 0.0, 0.0, 0.25, 0.5, 0.75, 1.0, 1.0, 1.0, 1.0],
                points: vec![
                    (0.0, -1.0),
                    (0.8, -1.0),
                    (1.1, -0.3),
                    (0.35, 0.4),
                    (0.4, 1.0),
                    (0.3, 1.6),
                    (0.0, 1.6),
                ],
                weights: vec![1.0, 1.3, 0.8, 1.7, 0.9, 1.2, 1.0],
            };
            let mut waist = base.clone();
            waist.points[3].0 = 0.05;
            waist.points[4].0 = 0.1;
            let mut dent = base.clone();
            dent.points[5] = (0.5, 2.0);
            dent.points[4] = (0.7, 1.9);
            dent.points[6] = (0.0, 1.1);
            dent.points[5].1 = 1.1;
            let mut blunt = base.clone();
            blunt.knots[4] = 1e-4;
            let mut heavy = base.clone();
            heavy.weights = vec![1.0, 1e-2, 50.0, 1.0, 1e-2, 80.0, 1.0];
            for (n, m) in [
                ("pear", base),
                ("waist", waist),
                ("dented tip", dent),
                ("short span", blunt),
                ("far weights", heavy),
            ] {
                let v = volume(&m);
                for turn in [Turn::Whole(4), Turn::Whole(2), Turn::Quarter] {
                    let body = match topo::finish(topo::Built::of(raw(&m, turn, tol)), tol) {
                        Ok(b) => b,
                        Err(e) => {
                            println!("{n} {turn:?}: not at rest {}", short(&e));
                            continue;
                        }
                    };
                    for d in [0.0, 33.0, 90.0] {
                        let end = turn.share() * 360.0;
                        let w = if end == 360.0 {
                            [v / 2.0; 2]
                        } else {
                            [(90.0 - d) / 360.0 * v, d / 360.0 * v]
                        };
                        cut(
                            &format!("{n} {turn:?} at {d}"),
                            &body,
                            &axial(d, tol),
                            Some(w),
                            tol,
                        );
                    }
                }
            }
        }
        x => panic!("{x}"),
    }
}
