//! Review probes: every closed rim of a body blended in one call against
//! the sum of each rim's own change of volume, and against sequences.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use super::*;

fn short(e: &BlendError) -> String {
    let s = format!("{e:?}");
    s.chars().take(230).collect()
}
fn meter(e: &BlendError) -> bool {
    matches!(
        e,
        BlendError::RingClearance { .. }
            | BlendError::FaceClearanceUncertified { .. }
            | BlendError::Escalated { .. }
            | BlendError::FaceClearance { .. }
    )
}
fn at_z(body: &Body<f64>, z: f64, c: P, r: f64) -> Vec<EdgeKey> {
    let v = rim_where(body, z, |p| ((p.x - c.0).hypot(p.y - c.1) - r).abs() < 1e-7);
    assert!(!v.is_empty(), "no rim at z {z} r {r}");
    v
}
/// One call in several request orders against alone and sequences.
/// Returns whether one call built.
fn probe(name: &str, verb: Verb, body: &Body<f64>, rims: &[Vec<EdgeKey>], size: f64) -> String {
    let (v0, _) = volume(body);
    let alone: Vec<_> = rims.iter().map(|r| verb.run(body, r, size)).collect();
    let truth = alone
        .iter()
        .map(|a| a.as_ref().ok().map(|a| volume(&a.body).0 - v0))
        .sum::<Option<f64>>();
    let mut seqs = vec![];
    let idx: Vec<usize> = (0..rims.len()).collect();
    let orders = [idx.clone(), idx.iter().rev().copied().collect()];
    for o in &orders {
        let mut b = Body::clone(body);
        let mut res = Ok(());
        for &i in o {
            match verb.run(&b, &rims[i], size) {
                Ok(out) => b = Body::clone(&out.body),
                Err(e) => {
                    res = Err(short(&e.error));
                    break;
                }
            }
        }
        seqs.push(res.map(|()| b));
    }
    let mut verdict = String::new();
    for o in &orders {
        let edges: Vec<EdgeKey> = o.iter().flat_map(|&i| rims[i].iter().copied()).collect();
        match verb.run(body, &edges, size) {
            Ok(out) => {
                validate_geometric(&out.body, tol())
                    .unwrap_or_else(|e| panic!("WRONG {name}: {e:?}"));
                assert_naming_totality(body, &out, &creases(body, &edges), name);
                let (v1, w1) = volume(&out.body);
                match truth {
                    Some(t) if ((v1 - v0) - t).abs() > 1e-9 + w1 => {
                        println!("WRONGVOL {name} {verb:?} {size}: {} vs {t}", v1 - v0);
                    }
                    Some(_) => {}
                    None => println!("ODD {name} {verb:?} {size}: built, a rim alone refuses"),
                }
                for s in &seqs {
                    match s {
                        Ok(b) => same_cells(name, &out.body, b),
                        Err(e) => println!("SEQREF {name} {verb:?} {size}: one builds, seq {e}"),
                    }
                }
                verdict += "B";
            }
            Err(e) => {
                let m = meter(&e.error);
                let sq = seqs.iter().filter(|s| s.is_ok()).count();
                let al = alone.iter().filter(|s| s.is_ok()).count();
                if !m || sq > 0 {
                    println!(
                        "REFUSE meter={m} seqok={sq} alone={al}/{} {name} {verb:?} {size}: {}",
                        rims.len(),
                        short(&e.error)
                    );
                }
                verdict += if m { "m" } else { "X" };
            }
        }
    }
    println!("{verdict} {name} {verb:?} {size}");
    verdict
}
fn cyl(c: P, r: f64, n: u32, ph: f64, z: f64, h: f64) -> Body<f64> {
    solid::<f64>(&[circle(c, r, n, ph)], z, h)
}
fn both(name: &str, body: &Body<f64>, rims: &[Vec<EdgeKey>], sizes: &[f64]) {
    for &s in sizes {
        for v in [Fillet, Chamfer] {
            probe(name, v, body, rims, s);
        }
    }
}
use BooleanOp::{Subtract, Union};

#[test]
fn stacks_and_holes() {
    let z = (0.0, 0.0);
    let plate = || solid::<f64>(&[rectangle(2.0, 1.5)], 0.0, 0.5);
    for (n, m, ph) in [(2, 2, 0.0), (3, 2, 0.4), (2, 3, 0.0), (4, 5, 0.2)] {
        // plate, boss, narrower boss off centre: four rims, two walls, one ledge.
        let c = (0.1, 0.07);
        let b = boolean(Union, plate(), cyl(z, 0.9, n, 0.0, 0.2, 0.9));
        let b = boolean(Union, b, cyl(c, 0.4, m, ph, 0.7, 1.0));
        let rims = vec![
            at_z(&b, 0.5, z, 0.9),
            at_z(&b, 1.1, z, 0.9),
            at_z(&b, 1.1, c, 0.4),
            at_z(&b, 1.7, c, 0.4),
        ];
        both(
            &format!("two-tier {n} {m}"),
            &b,
            &rims,
            &[0.05, 0.1, 0.17, 0.25, 0.32],
        );
        // blind hole in the boss: mouth, floor, and the boss's own.
        let b = boolean(
            Subtract,
            boolean(Union, plate(), cyl(z, 0.9, n, 0.0, 0.2, 0.9)),
            cyl(c, 0.45, m, ph, 0.6, 1.0),
        );
        let rims = vec![
            at_z(&b, 0.5, z, 0.9),
            at_z(&b, 1.1, z, 0.9),
            at_z(&b, 1.1, c, 0.45),
            at_z(&b, 0.6, c, 0.45),
        ];
        both(
            &format!("holed boss {n} {m}"),
            &b,
            &rims,
            &[0.05, 0.1, 0.15, 0.2, 0.26],
        );
        // through hole
        let b = boolean(
            Subtract,
            boolean(Union, plate(), cyl(z, 0.9, n, 0.0, 0.2, 0.9)),
            cyl(c, 0.45, m, ph, -0.5, 2.0),
        );
        let rims = vec![
            at_z(&b, 0.5, z, 0.9),
            at_z(&b, 1.1, z, 0.9),
            at_z(&b, 1.1, c, 0.45),
            at_z(&b, 0.0, c, 0.45),
        ];
        both(
            &format!("bored boss {n} {m}"),
            &b,
            &rims,
            &[0.05, 0.15, 0.2],
        );
        // pocket ring groove: annular floor with island
        let g = boolean(
            Subtract,
            cyl(z, 1.0, n, 0.0, 0.6, 1.0),
            cyl(c, 0.4, m, ph, 0.0, 2.0),
        );
        let b = boolean(Subtract, solid::<f64>(&[rectangle(2.0, 1.5)], 0.0, 1.2), g);
        let rims = vec![
            at_z(&b, 1.2, z, 1.0),
            at_z(&b, 0.6, z, 1.0),
            at_z(&b, 0.6, c, 0.4),
            at_z(&b, 1.2, c, 0.4),
        ];
        both(
            &format!("groove {n} {m}"),
            &b,
            &rims,
            &[0.05, 0.1, 0.2, 0.24, 0.29],
        );
    }
}

#[test]
fn a_crowded_cap() {
    // a disc cap: outer annulus, a rounded window (mixed), round holes (ladders, some of one arc)
    for n in [2, 3] {
        for m in [2, 3] {
            let o = rect(0.5, 0.3, [0.15; 4]);
            let b = solid::<f64>(
                &[
                    circle((0.0, 0.0), 1.5, n, 0.0),
                    reversed(&o.chain),
                    reversed(&circle((0.95, 0.1), 0.25, m, 0.3)),
                    reversed(&circle((-0.95, 0.0), 0.2, m, 0.0)),
                    reversed(&circle((0.1, 0.85), 0.3, m, 0.1)),
                ],
                0.0,
                0.5,
            );
            let mut rims = vec![];
            for z in [0.0, 0.5] {
                rims.push(at_z(&b, z, (0.0, 0.0), 1.5));
                rims.push(rim_where(&b, z, |p| o.sd((p.x, p.y)).abs() < 1e-9));
                rims.push(at_z(&b, z, (0.95, 0.1), 0.25));
                rims.push(at_z(&b, z, (-0.95, 0.0), 0.2));
                rims.push(at_z(&b, z, (0.1, 0.85), 0.3));
            }
            both(
                &format!("crowded {n} {m}"),
                &b,
                &rims,
                &[0.03, 0.08, 0.12, 0.2],
            );
        }
    }
}

#[test]
fn window_in_a_boss_with_an_inner_boss() {
    // a round pocket with a rounded-rectangle island; a rounded pocket with a round island
    for n in [2, 3] {
        let o = rect(0.5, 0.35, [0.2; 4]);
        let isl = solid::<f64>(&[o.chain.clone()], 0.0, 1.2);
        let b = boolean(
            Subtract,
            solid::<f64>(&[rectangle(2.0, 1.5)], 0.0, 1.0),
            cyl((0.0, 0.0), 1.1, n, 0.0, 0.5, 1.0),
        );
        let b = boolean(Union, b, isl);
        let on = |p: Point3<f64>| o.sd((p.x, p.y)).abs() < 1e-9;
        let rims = vec![
            at_z(&b, 1.0, (0.0, 0.0), 1.1),
            at_z(&b, 0.5, (0.0, 0.0), 1.1),
            rim_where(&b, 0.5, on),
            rim_where(&b, 1.2, on),
        ];
        both(
            &format!("round pocket, rounded island {n}"),
            &b,
            &rims,
            &[0.05, 0.1, 0.19, 0.24, 0.3],
        );
        let o = rect(1.3, 0.9, [0.4; 4]);
        let on = |p: Point3<f64>| o.sd((p.x, p.y)).abs() < 1e-9;
        let b = boolean(
            Subtract,
            solid::<f64>(&[rectangle(2.0, 1.5)], 0.0, 1.0),
            solid::<f64>(&[o.chain.clone()], 0.5, 1.0),
        );
        let b = boolean(Union, b, cyl((0.2, 0.1), 0.4, n, 0.0, 0.0, 1.2));
        let c = (0.2, 0.1);
        let rims = vec![
            rim_where(&b, 1.0, on),
            rim_where(&b, 0.5, on),
            at_z(&b, 0.5, c, 0.4),
            at_z(&b, 1.2, c, 0.4),
        ];
        both(
            &format!("rounded pocket, round island {n}"),
            &b,
            &rims,
            &[0.05, 0.1, 0.2, 0.24, 0.3],
        );
    }
}

#[test]
fn near_collisions() {
    // low bosses / shallow holes / thin ledges, over a sweep of gaps
    let s = 0.1;
    for n in [2, 3] {
        for g in [
            -0.21, -0.19, -0.15, -0.1, -0.05, -1e-3, -1e-6, -1e-8, -1e-9, 0.0, 1e-9, 1e-8, 1e-6,
            1e-4, 1e-3, 0.01,
        ] {
            let h = 2.0 * s + g;
            if h > 0.0 {
                let (b, base, top) = boss::<f64>(n, h);
                both(&format!("low boss {n} gap {g:e}"), &b, &[base, top], &[s]);
                let b = boolean(
                    Subtract,
                    solid::<f64>(&[rectangle(2.0, 1.5)], 0.0, 1.0),
                    cyl((0.0, 0.0), 0.8, n, 0.0, 1.0 - h, 2.0),
                );
                let rims = vec![
                    at_z(&b, 1.0, (0.0, 0.0), 0.8),
                    at_z(&b, 1.0 - h, (0.0, 0.0), 0.8),
                ];
                both(&format!("shallow hole {n} gap {g:e}"), &b, &rims, &[s]);
                // coaxial ledge of width h
                let b = boolean(
                    Union,
                    solid::<f64>(&[rectangle(2.0, 1.5)], 0.0, 0.5),
                    cyl((0.0, 0.0), 0.9, n, 0.0, 0.2, 0.9),
                );
                let b = boolean(Union, b, cyl((0.0, 0.0), 0.9 - h, n, 0.2, 0.7, 1.0));
                let rims = vec![
                    at_z(&b, 1.1, (0.0, 0.0), 0.9),
                    at_z(&b, 1.1, (0.0, 0.0), 0.9 - h),
                ];
                both(&format!("ledge {n} gap {g:e}"), &b, &rims, &[s]);
                // eccentric tube ledge
                let c = (0.3, 0.1);
                let r = 0.9 - h - 0.3f64.hypot(0.1);
                let b = boolean(
                    Union,
                    solid::<f64>(&[rectangle(2.0, 1.5)], 0.0, 0.5),
                    cyl((0.0, 0.0), 0.9, n, 0.0, 0.2, 0.9),
                );
                let b = boolean(Subtract, b, cyl(c, r, n, 0.2, -0.7, 3.0));
                let rims = vec![at_z(&b, 1.1, (0.0, 0.0), 0.9), at_z(&b, 1.1, c, r)];
                both(&format!("eccentric tube {n} gap {g:e}"), &b, &rims, &[s]);
            }
        }
    }
}

#[test]
fn one_arc_walls_and_other_kinds() {
    // turned parts united to a plate: sphere, cone, cylinder walls of one arc.
    let turned = |pts: &[(f64, f64, f64)]| -> Body<f64> {
        sweep::test_support::revolved_about_y(
            pts.iter()
                .map(|&(x, y, b)| (Point2::new(x, y), b))
                .collect(),
            sweep::Revolution::Full,
            tol(),
        )
    };
    let shafts: Vec<(&str, Vec<(f64, f64, f64)>)> = vec![
        (
            "stepped",
            vec![
                (0.0, 0.0, 0.0),
                (1.0, 0.0, 0.0),
                (1.0, 0.6, 0.0),
                (0.6, 0.6, 0.0),
                (0.6, 1.3, 0.0),
                (0.3, 1.3, 0.0),
                (0.3, 2.0, 0.0),
                (0.0, 2.0, 0.0),
            ],
        ),
        (
            "cones",
            vec![
                (0.0, 0.0, 0.0),
                (1.0, 0.0, 0.0),
                (0.8, 0.7, 0.0),
                (0.5, 0.7, 0.0),
                (0.7, 1.5, 0.0),
                (0.0, 1.5, 0.0),
            ],
        ),
        (
            "tube",
            vec![
                (0.4, 0.0, 0.0),
                (1.0, 0.0, 0.0),
                (1.0, 0.6, 0.0),
                (0.7, 0.6, 0.0),
                (0.7, 1.2, 0.0),
                (0.4, 1.2, 0.0),
            ],
        ),
        (
            "diabolo",
            vec![
                (0.0, 0.0, 0.0),
                (1.0, 0.0, 0.0),
                (0.5, 0.8, 0.0),
                (1.0, 1.6, 0.0),
                (0.0, 1.6, 0.0),
            ],
        ),
    ];
    for (name, pts) in shafts {
        let b = turned(&pts);
        let mut rims: Vec<Vec<EdgeKey>> = vec![];
        for e in creases(&b, &every_edge(&b)) {
            rims.push(vec![e]);
        }
        for v in [Fillet, Chamfer] {
            for s in [0.05, 0.1, 0.14, 0.2] {
                probe(name, v, &b, &rims, s);
            }
        }
    }
}

/// Every order of calls, one line each: B or the refusal in full.
fn orders(name: &str, verb: Verb, body: &Body<f64>, rims: &[Vec<EdgeKey>], size: f64) {
    let say = |e: &BlendError| {
        let s = format!("{e:?}");
        let b = s
            .find("bounded")
            .map_or("", |i| &s[i..(i + 14).min(s.len())]);
        format!(
            "{} {b} || {}",
            &s[..60.min(s.len())],
            &s[s.len().saturating_sub(0)..]
        )
    };
    let all = rims.concat();
    let one = verb.run(body, &all, size).map(|o| Body::clone(&o.body));
    let mut line = format!(
        "{name} {verb:?} {size}: one {}",
        one.as_ref().map_or_else(|e| say(&e.error), |_| "B".into())
    );
    for rev in [false, true] {
        let mut b = Body::clone(body);
        let mut r = String::from("B");
        let mut it: Vec<_> = rims.iter().collect();
        if rev {
            it.reverse();
        }
        for rim in it {
            match verb.run(&b, rim, size) {
                Ok(o) => b = Body::clone(&o.body),
                Err(e) => {
                    r = say(&e.error);
                    break;
                }
            }
        }
        if r == "B" {
            if let Ok(o) = &one {
                same_cells(name, o, &b);
                let ((a, w), (c, x)) = (volume(o), volume(&b));
                assert!((a - c).abs() <= w + x + 1e-9, "WRONGVOL {name} {a} {c}");
            }
        }
        line += &format!(" | {} {r}", if rev { "rev" } else { "fwd" });
    }
    println!("{line}");
}

#[test]
fn where_one_and_two_disagree() {
    let z = (0.0, 0.0);
    let c = (0.1, 0.07);
    for n in [2, 3] {
        let b = boolean(
            Union,
            solid::<f64>(&[rectangle(2.0, 1.5)], 0.0, 0.5),
            cyl(z, 0.9, n, 0.0, 0.2, 0.9),
        );
        let b = boolean(Subtract, b, cyl(c, 0.45, 2, 0.0, -0.6, 3.0));
        let rims = vec![at_z(&b, 1.1, z, 0.9), at_z(&b, 1.1, c, 0.45)];
        for s in [0.1, 0.12, 0.13, 0.14, 0.15, 0.155, 0.16, 0.163, 0.1639] {
            for v in [Fillet, Chamfer] {
                orders(
                    &format!(
                        "ledge n{n} gap/s {:.3}",
                        (0.45 - 0.1f64.hypot(0.07) - 2.0 * s) / s
                    ),
                    v,
                    &b,
                    &rims,
                    s,
                );
            }
        }
    }
    // a disc with an off-centre hole over sizes and placements
    let mut rng = 12345u64;
    let mut u = || {
        rng = rng
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (rng >> 33) as f64 / (1u64 << 31) as f64
    };
    for _ in 0..40 {
        let (n, m) = (2 + (u() * 3.0) as u32, 2 + (u() * 3.0) as u32);
        let r = 0.2 + 0.5 * u();
        let d = 0.02 + 0.2 * u();
        let t = 6.0 * u();
        let c = (d * t.cos(), d * t.sin());
        let s = 0.03 + 0.12 * u();
        let k = 0.3 * u() * u();
        let rho = r + d + 2.0 * s + k * s;
        let b = solid::<f64>(
            &[
                circle(z, rho, n, u()),
                reversed(&circle(c, r, m, 6.0 * u())),
            ],
            0.0,
            1.0,
        );
        let rims = vec![at_z(&b, 1.0, z, rho), at_z(&b, 1.0, c, r)];
        for v in [Fillet, Chamfer] {
            orders(
                &format!("random n{n} m{m} r{r:.3} d{d:.3} gap/s {k:.4}"),
                v,
                &b,
                &rims,
                s,
            );
        }
    }
}

/// Walls in two half turns: cone, sphere, cylinder.
#[test]
fn half_turned_walls() {
    use sweep::Revolution;
    let half = |pts: &[(f64, f64, f64)], flip: bool| -> Body<f64> {
        let s = if flip { -1.0 } else { 1.0 };
        sweep::test_support::revolved_about_y(
            pts.iter()
                .map(|&(x, y, b)| (Point2::new(x, y), b))
                .collect(),
            Revolution::Partial(s * PI),
            tol(),
        )
    };
    let shapes: Vec<(&str, Vec<(f64, f64, f64)>)> = vec![
        (
            "frustum",
            vec![
                (0.0, 0.0, 0.0),
                (1.0, 0.0, 0.0),
                (0.7, 1.0, 0.0),
                (0.0, 1.0, 0.0),
            ],
        ),
        (
            "flared",
            vec![
                (0.0, 0.0, 0.0),
                (0.7, 0.0, 0.0),
                (1.0, 1.0, 0.0),
                (0.0, 1.0, 0.0),
            ],
        ),
        (
            "hemi",
            vec![
                (0.0, 0.0, 0.0),
                (1.0, 0.0, (PI / 8.0).tan()),
                (0.0, 1.0, 0.0),
            ],
        ),
        (
            "rod",
            vec![
                (0.0, 0.0, 0.0),
                (1.0, 0.0, 0.0),
                (1.0, 1.0, 0.0),
                (0.0, 1.0, 0.0),
            ],
        ),
    ];
    for (name, pts) in shapes {
        for on_plate in [false, true] {
            let r = std::panic::catch_unwind(|| {
                let b = boolean(Union, half(&pts, false), half(&pts, true));
                if on_plate {
                    // the plate lies below y = 0.3: axis y
                    let plate = sweep::test_support::brick::<f64>(
                        (-2.0, 2.0),
                        (-0.5, 0.3),
                        (-2.0, 2.0),
                        tol(),
                    );
                    boolean(Union, plate, b)
                } else {
                    b
                }
            });
            let Ok(b) = r else {
                println!("half {name} plate {on_plate}: no body");
                continue;
            };
            let edges = creases(&b, &every_edge(&b));
            println!(
                "half {name} plate {on_plate}: {} faces, {} creases of {}",
                b.faces().count(),
                edges.len(),
                b.edges().count()
            );
            // group by height of a circle rim
            let mut rims: Vec<(f64, Vec<EdgeKey>)> = vec![];
            for e in edges {
                let (_, c) = b.edges().find(|(k, _)| *k == e).unwrap();
                let v = b
                    .vertices()
                    .find(|(k, _)| *k == b.get_half_edge(c.he_plus).unwrap().start)
                    .unwrap()
                    .1
                    .point;
                let p = b.get_point(v).unwrap();
                if p.x.hypot(p.z) < 1.5 {
                    match rims.iter_mut().find(|(h, _)| (*h - p.y).abs() < 1e-7) {
                        Some((_, l)) => l.push(e),
                        None => rims.push((p.y, vec![e])),
                    }
                }
            }
            for (h, l) in &rims {
                println!("   rim at {h}: {} edges", l.len());
            }
            let rims: Vec<_> = rims.into_iter().map(|(_, l)| l).collect();
            for v in [Fillet, Chamfer] {
                for s in [0.05, 0.12] {
                    probe(&format!("half {name} plate {on_plate}"), v, &b, &rims, s);
                }
            }
        }
    }
}

/// A block touching the boss's wall along its seam, between the bands:
/// the record on the seam rides one call and two alike.
#[test]
fn a_touch_on_the_shared_seam_is_carried() {
    let boss = || {
        boolean(
            Union,
            solid::<f64>(&[rectangle(2.0, 1.5)], 0.0, 0.5),
            cyl((0.0, 0.0), 0.8, 2, 0.0, 0.2, 1.3),
        )
    };
    let shifted = |x0: f64| -> Loop {
        [(x0, -0.2), (x0 + 0.5, -0.2), (x0 + 0.5, 0.2), (x0, 0.2)]
            .map(|p| (p, 0.0))
            .to_vec()
    };
    let block = solid::<f64>(&[shifted(0.8)], 0.8, 0.3);
    let made = boolean_op_with(
        Union,
        &finished("boss", boss(), tol()),
        &finished("block", block, tol()),
        SweepStrategy::Realized,
        tol(),
    );
    let made = match made {
        Ok(m) => m,
        Err(e) => {
            println!("TOUCH union refuses {e:?}");
            return;
        }
    };
    let body = made.body().expect("a body").body.clone();
    println!("TOUCH records {:?}", body.records());
    let plain = body.clone().into_body();
    let (foot, top) = (
        at_z(&plain, 0.5, (0.0, 0.0), 0.8),
        at_z(&plain, 1.5, (0.0, 0.0), 0.8),
    );
    for verb in [Fillet, Chamfer] {
        let go = |b: &<f64 as topo::AtRestPolicy>::Finished, e: &[EdgeKey]| match verb {
            Fillet => fillet_edges(b, e, 0.1, tol()),
            Chamfer => chamfer_edges(b, e, 0.1, tol()),
        };
        match go(&body, &[foot.clone(), top.clone()].concat()) {
            Ok(o) => println!("TOUCH {verb:?} one {:?}", o.body.records()),
            Err(e) => println!("TOUCH {verb:?} one {}", short(&e.error)),
        }
        for (x, y) in [(&foot, &top), (&top, &foot)] {
            match go(&body, x).and_then(|o| go(&o.body, y)) {
                Ok(o) => println!("TOUCH {verb:?} two {:?}", o.body.records()),
                Err(e) => println!("TOUCH {verb:?} two {}", short(&e.error)),
            }
        }
    }
}

/// A coaxial ledge on one plane, the outer rim convex and the inner foot
/// concave, the arcs' ends off one another's azimuths.
#[test]
fn a_coaxial_ledge_near_miss() {
    for (n, ph) in [(2, 0.2), (2, 0.0), (3, 0.2)] {
        for g in [1e-6, 1e-4, 5e-4, 1e-3] {
            let s = 0.1;
            let z = (0.0, 0.0);
            let b = boolean(
                Union,
                solid::<f64>(&[rectangle(2.0, 1.5)], 0.0, 0.5),
                cyl(z, 0.9, n, 0.0, 0.2, 0.9),
            );
            let b = boolean(Union, b, cyl(z, 0.7 - g, n, ph, 0.7, 1.0));
            let rims = vec![at_z(&b, 1.1, z, 0.9), at_z(&b, 1.1, z, 0.7 - g)];
            for v in [Fillet, Chamfer] {
                orders(
                    &format!("coaxial ledge n{n} ph{ph} gap {g:e}"),
                    v,
                    &b,
                    &rims,
                    s,
                );
            }
        }
    }
}

/// Two domes whose feet touch at one point of a plate: two closed rims
/// that would share a vertex.
#[test]
fn two_feet_that_touch_at_a_vertex() {
    use geom_core::Vec3;
    let (r, d) = (0.6_f64, 0.3_f64);
    let a = (r * r - d * d).sqrt();
    let plate = sweep::test_support::brick::<f64>((-2.0, 2.0), (-1.0, 0.0), (-1.5, 1.5), tol());
    let ball = |x: f64| sweep::test_support::ball_poled_y::<f64>(r, Vec3::new(x, -d, 0.0), tol());
    for off in [0.0, 1e-3, 0.3] {
        let r = std::panic::catch_unwind(|| {
            let b = boolean(Union, plate.clone(), ball(-a - off));
            boolean(Union, b, ball(a + off))
        });
        let Ok(b) = r else {
            println!("touching domes off {off}: no body");
            continue;
        };
        let foot = |s: f64| rim_where_y(&b, s * (a + off), a);
        let rims = vec![foot(-1.0), foot(1.0)];
        println!(
            "touching domes off {off}: rims {:?}",
            rims.iter().map(Vec::len).collect::<Vec<_>>()
        );
        for s in [0.02, 0.05] {
            orders(&format!("touching domes off {off}"), Fillet, &b, &rims, s);
        }
    }
}
fn rim_where_y(b: &Body<f64>, cx: f64, a: f64) -> Vec<EdgeKey> {
    b.edges()
        .filter(|(k, _)| {
            let (x, y) = topo::readback::edge_sides(b, *k).unwrap().surfaces();
            x != y
        })
        .filter(|(_, e)| {
            [e.he_plus, e.he_minus].iter().all(|h| {
                let v = b.get_half_edge(*h).unwrap().start;
                let p = b.vertices().find(|(k, _)| *k == v).unwrap().1.point;
                let p = b.get_point(p).unwrap();
                p.y.abs() < 1e-9 && ((p.x - cx).hypot(p.z) - a).abs() < 1e-7
            })
        })
        .map(|(k, _)| k)
        .collect()
}

/// Which meter refuses two bands past one another on a cap.
#[test]
fn bands_past_one_another() {
    let s = 0.1;
    let c = (0.05, 0.03);
    let d = 0.05f64.hypot(0.03);
    for n in [2, 3] {
        for m in [2, 3, 5] {
            for w in [0.19, 0.15, 0.12, 0.1, 0.09, 0.05, 0.02, 0.01] {
                let r = 0.9 - d - w;
                let b = solid::<f64>(
                    &[
                        circle((0.0, 0.0), 0.9, n, 0.4),
                        reversed(&circle(c, r, m, 1.1)),
                    ],
                    0.0,
                    1.0,
                );
                let all = [at_z(&b, 1.0, (0.0, 0.0), 0.9), at_z(&b, 1.0, c, r)].concat();
                for v in [Fillet, Chamfer] {
                    match v.run(&b, &all, s) {
                        Ok(_) => println!("WRONG built n{n} m{m} w{w} {v:?}"),
                        Err(e) => {
                            println!("past n{n} m{m} w{w} {v:?} {:.28}", format!("{:?}", e.error))
                        }
                    }
                }
            }
        }
    }
}
