// Appended to `crates/sweep/tests/a_block_edge_ending_at_a_cones_wall_beside_its_rim.rs` to run (README.md here).
/// `lean` below zero: the box `[0, 1] x [0, 1] x [-1, 1]`, its wall `x = 1`.
fn battery(lean: f64) {
    let tol = Tol::witness();
    std::thread::scope(|scope| {
        let mut poses = Vec::new();
        for sine in [1e-2, 1e-3] {
            for over in [0.5, -0.5] {
                for past in [-1.5, 0.5, 1.0, 2.0, 6.0] {
                    for turn in 0..4 {
                        poses.push(Stand {
                            lean: lean.max(0.0),
                            past,
                            sine,
                            yaw: 0.0,
                            over,
                            turn,
                        });
                    }
                }
            }
        }
        for chunk in poses.chunks(20).map(<[Stand]>::to_vec) {
            scope.spawn(move || {
                for at in chunk {
                    let flat = lean < 0.0;
                    let (u, v, d, end) = placed(at);
                    let [mut a, b] = operands(at, tol);
                    if flat {
                        let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
                            .map(|(x, y)| (Point2::new(x, y), 0.0))
                            .to_vec();
                        a = finished("the box", prism_at(square, -1.0, 2.0, tol), tol);
                    }
                    const N: u32 = 24;
                    let mut lap = 0.0;
                    if flat {
                        for (i, j) in (0..N).flat_map(|i| (0..N).map(move |j| (i, j))) {
                            let mid = |i: u32| SIDE * (f64::from(i) + 0.5) / f64::from(N);
                            let p = end + u * mid(i) + v * mid(j);
                            let (mut lo, mut hi) = (-LENGTH, 0.0f64);
                            for (q, r, l, h) in [
                                (p.x, d.x, 0.0, 1.0),
                                (p.y, d.y, 0.0, 1.0),
                                (p.z, d.z, -1.0, 1.0),
                            ] {
                                if r.abs() < 1e-14 {
                                    if q < l || q > h {
                                        hi = lo;
                                    }
                                    continue;
                                }
                                let (s, t) = ((l - q) / r, (h - q) / r);
                                lo = lo.max(s.min(t));
                                hi = hi.min(s.max(t));
                            }
                            lap += (hi - lo).max(0.0);
                        }
                        lap *= (SIDE / f64::from(N)).powi(2);
                    } else {
                        lap = overlap(at);
                    }
                    let r = radius(at.lean, 1.0);
                    let va = if flat {
                        2.0
                    } else {
                        core::f64::consts::PI / 3.0 * (1.0 + r + r * r)
                    };
                    let vb = SIDE * SIDE * LENGTH;
                    let owed = [va + vb - lap, va - lap, vb - lap, lap];
                    let ops: [(&str, Result<BooleanResult<f64>, BooleanError>); 4] = [
                        ("A+B", topo::union(&a, &b, tol)),
                        ("A-B", topo::subtract(&a, &b, tol)),
                        ("B-A", topo::subtract(&b, &a, tol)),
                        ("A.B", topo::intersect(&a, &b, tol)),
                    ];
                    for ((op, got), owed) in ops.into_iter().zip(owed) {
                        let said = match got {
                            Ok(BooleanResult::Empty) => (0.0 - owed).to_string(),
                            Ok(BooleanResult::Body(got)) => match topo::mass_properties(
                                &got.body,
                                tol,
                                topo::test_support::resolution(1e-6),
                            )
                            .map(|m| m.met().map(|m| m.volume))
                            {
                                Ok(Ok(v)) => {
                                    if (v - owed).abs() < 3e-4 {
                                        "right".to_owned()
                                    } else {
                                        format!("WRONG {}", v - owed)
                                    }
                                }
                                other => format!("NOVOLUME {other:?}"),
                            },
                            Err(e) => format!(
                                "refused {}",
                                format!("{e:?}").chars().take(400).collect::<String>()
                            ),
                        };
                        println!(
                            "BAT {lean} {} {} {} {} {op}: {said}",
                            at.sine, at.over, at.past, at.turn
                        );
                    }
                }
            });
        }
    });
}
#[test]
fn battery_box() {
    battery(-1.0)
}
#[test]
fn battery_wall() {
    battery(0.0)
}
#[test]
fn battery_cone() {
    battery(0.2)
}
#[test]
fn battery_steep() {
    battery(0.7)
}

/// The block's edge over the wall's seam: `seam` radians turns it from the end.
fn seam_battery(lean: f64) {
    let tol = Tol::witness();
    let zero = Band::linear(tol).unwrap().zero();
    std::thread::scope(|scope| {
        let mut poses = Vec::new();
        for sine in [1e-2, 1e-3] {
            for over in [0.5, -0.5] {
                for yaw in [0.3, -0.3, 1.2] {
                    for part in [0.5, 1.0, 1.4, 4.0] {
                        for turn in 0..4 {
                            poses.push((
                                Stand {
                                    lean,
                                    past: -400.0,
                                    sine,
                                    yaw,
                                    over,
                                    turn,
                                },
                                part,
                            ));
                        }
                    }
                }
            }
        }
        for chunk in poses.chunks(24).map(<[_]>::to_vec) {
            scope.spawn(move || {
                for (at, part) in chunk {
                    let (_, _, d, end) = placed(at);
                    let run = 0.5 * zero / at.sine;
                    let q = end - d * (part * run);
                    let corners = |of: &[(f64, f64)]| {
                        of.iter()
                            .map(|&(x, y)| (Point2::new(x, y), 0.0))
                            .collect::<Vec<_>>()
                    };
                    let wall = corners(&[
                        (0.0, 0.0),
                        (1.0, 0.0),
                        (radius(at.lean, 1.0), 1.0),
                        (0.0, 1.0),
                    ]);
                    let turn = Affine3::rotation_about_axis(
                        Point3::origin(),
                        Vec3::unit_y(),
                        (-q.z).atan2(q.x),
                    );
                    let [_, b] = operands(at, tol);
                    let a = finished(
                        "the frustum",
                        topo::transform_rigid(
                            &revolved_about_y(wall, Revolution::Full, tol),
                            &geom_core::test_support::rigid(&turn, tol),
                        )
                        .unwrap(),
                        tol,
                    );
                    let owed = owed(at);
                    let ops = [
                        ("A+B", topo::union(&a, &b, tol)),
                        ("A-B", topo::subtract(&a, &b, tol)),
                        ("B-A", topo::subtract(&b, &a, tol)),
                        ("A.B", topo::intersect(&a, &b, tol)),
                    ];
                    for ((op, got), owed) in ops.into_iter().zip(owed) {
                        let said = match got {
                            Ok(BooleanResult::Empty) => (0.0 - owed).to_string(),
                            Ok(BooleanResult::Body(got)) => match topo::mass_properties(
                                &got.body,
                                tol,
                                topo::test_support::resolution(1e-6),
                            )
                            .map(|m| m.met().map(|m| m.volume))
                            {
                                Ok(Ok(v)) => {
                                    if (v - owed).abs() < 3e-4 {
                                        "right".to_owned()
                                    } else {
                                        format!("WRONG {}", v - owed)
                                    }
                                }
                                other => format!("NOVOLUME {other:?}"),
                            },
                            Err(e) => format!(
                                "refused {}",
                                format!("{e:?}").chars().take(400).collect::<String>()
                            ),
                        };
                        println!(
                            "BAT s{lean} {}/{} {} {part} {} {op}: {said}",
                            at.sine, at.yaw, at.over, at.turn
                        );
                    }
                }
            });
        }
    });
}
#[test]
fn seambat_wall() {
    seam_battery(0.0)
}
#[test]
fn seambat_cone() {
    seam_battery(0.2)
}
