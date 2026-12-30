// Chained operations over a wall that holds an edge (README.md here). Appended,
// with a `main` that calls `chain_battery`, to `analysis/splice/joined-run-battery/battery.rs`
// after the head of `crates/sweep/tests/a_block_edge_ending_at_a_cones_wall_beside_its_rim.rs`.
// Chained operations: a wall, a block whose edge lies in the wall as far as its
// seam or its rim, and one and two more solids, in every order of the members.
type Solid = AtRestBody<f64>;
/// A convex member: its half-spaces `n.p <= d`, or the frustum of `lean`.
#[derive(Clone)]
enum Shape {
    Box(Vec<(Vec3<f64>, f64)>),
    Frustum(f64),
}
fn chord(s: &Shape, p: Point3<f64>, d: Vec3<f64>) -> (f64, f64) {
    let (mut lo, mut hi) = (-4.0f64, 4.0f64);
    match s {
        Shape::Box(hs) => {
            for (n, c) in hs {
                let (q, r) = (n.dot(p - Point3::origin()) - c, n.dot(d));
                if r.abs() < 1e-13 {
                    if q > 0.0 {
                        return (0.0, 0.0);
                    }
                    continue;
                }
                if r > 0.0 {
                    hi = hi.min(-q / r)
                } else {
                    lo = lo.max(-q / r)
                }
            }
        }
        Shape::Frustum(lean) => {
            // Rays run along z: |z| <= sqrt(r(y)^2 - x^2).
            if p.y < 0.0 || p.y > 1.0 {
                return (0.0, 0.0);
            }
            let r = radius(*lean, p.y);
            let w = r * r - p.x * p.x;
            if w <= 0.0 {
                return (0.0, 0.0);
            }
            (lo, hi) = (-w.sqrt() - p.z, w.sqrt() - p.z);
        }
    }
    if hi > lo { (lo, hi) } else { (0.0, 0.0) }
}
/// The volume of `prog`, by chords along z over a grid.
fn want(shapes: &[Shape], prog: &[(usize, bool)]) -> f64 {
    const N: usize = 330;
    let (x0, x1, y0, y1) = (-1.7, 1.7, -0.75, 1.75);
    let (hx, hy) = ((x1 - x0) / N as f64, (y1 - y0) / N as f64);
    let mut sum = 0.0;
    for i in 0..N {
        for j in 0..N {
            let p = Point3::new(x0 + hx * (i as f64 + 0.5), y0 + hy * (j as f64 + 0.5), 0.0);
            let iv: Vec<(f64, f64)> = prog
                .iter()
                .map(|&(k, _)| chord(&shapes[k], p, Vec3::unit_z()))
                .collect();
            let mut cuts: Vec<f64> = iv.iter().flat_map(|&(a, b)| [a, b]).collect();
            cuts.sort_by(f64::total_cmp);
            for w in cuts.windows(2) {
                let m = 0.5 * (w[0] + w[1]);
                let mut inside = false;
                for (&(_, add), &(a, b)) in prog.iter().zip(&iv) {
                    if a < m && m < b {
                        inside = add;
                    }
                }
                if inside {
                    sum += w[1] - w[0];
                }
            }
        }
    }
    sum * hx * hy
}
fn block_at(at: Stand, phi: f64, tol: Tol) -> (Solid, Shape) {
    let rot = |v: Vec3<f64>| {
        let (s, c) = phi.sin_cos();
        Vec3::new(c * v.x + s * v.z, v.y, -s * v.x + c * v.z)
    };
    let (u, v, d, end) = placed(at);
    let (u, v, d, end) = (rot(u), rot(v), rot(d), rot(end - Point3::origin()));
    let section: Vec<_> = [(0.0, 0.0), (SIDE, 0.0), (SIDE, SIDE), (0.0, SIDE)]
        .iter()
        .map(|&(x, y)| (Point2::new(x, y), 0.0))
        .collect();
    let stand = Affine3 {
        linear: Mat3::from_cols(u, v, d),
        translation: end,
    };
    let body = topo::transform_rigid(
        &prism_at(section, -LENGTH, LENGTH, tol),
        &geom_core::test_support::rigid(&stand, tol),
    )
    .unwrap();
    let hs = vec![
        (-u, -u.dot(end)),
        (u, u.dot(end) + SIDE),
        (-v, -v.dot(end)),
        (v, v.dot(end) + SIDE),
        (d, d.dot(end)),
        (-d, -d.dot(end) + LENGTH),
    ];
    (finished("a block", body, tol), Shape::Box(hs))
}
fn slab(x: (f64, f64), y: (f64, f64), z: (f64, f64), phi: f64, tol: Tol) -> (Solid, Shape) {
    let sq: Vec<_> = [(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)]
        .iter()
        .map(|&(a, b)| (Point2::new(a, b), 0.0))
        .collect();
    let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), phi);
    let body = topo::transform_rigid(
        &prism_at(sq, z.0, z.1 - z.0, tol),
        &geom_core::test_support::rigid(&turn, tol),
    )
    .unwrap();
    let (s, c) = phi.sin_cos();
    let (ex, ez) = (Vec3::new(c, 0.0, -s), Vec3::new(s, 0.0, c));
    let ey = Vec3::unit_y();
    let hs = [(ex, x), (ey, y), (ez, z)]
        .iter()
        .flat_map(|&(e, (a, b))| [(e, b), (-e, -a)])
        .collect();
    (finished("a slab", body, tol), Shape::Box(hs))
}
fn perms(xs: &[usize]) -> Vec<Vec<usize>> {
    if xs.is_empty() {
        return vec![vec![]];
    }
    (0..xs.len())
        .flat_map(|i| {
            let mut r = xs.to_vec();
            let x = r.remove(i);
            perms(&r).into_iter().map(move |mut p| {
                p.insert(0, x);
                p
            })
        })
        .collect()
}
fn chain_battery() {
    let tol = Tol::witness();
    let zero = Band::linear(tol).unwrap().zero();
    let up = |h: f64, sine: f64| -h * sine / (0.5 * zero);
    let mut cases = Vec::new();
    // HELD: poses whose result holds an edge in the wall over a stretch, or, from
    // `turn` 10, a box with an edge on a ruling of the wall.
    if std::env::var("HELD").is_ok() {
        for c in 0..11 {
            for (sine, yaw, over, part, turn) in [
                (1e-3, -0.3, -0.5, 1.4, 0),
                (1e-3, 0.3, 0.5, 1.4, 1),
                (1e-2, 1.2, -0.5, 1.4, 3),
                (1e-2, 1.2, 0.5, 1.4, 0),
                (0.0, 0.0, 0.5, 1.0, 10),
                (0.0, 0.0, 0.5, 1.0, 11),
                (0.0, 0.0, 0.5, 1.0, 12),
                (0.0, 0.0, 0.5, 1.0, 13),
            ] {
                cases.push((0.0, sine, yaw, over, part, turn, c));
            }
            for (sine, yaw, over, part, turn) in [
                (1e-2, -0.3, -0.5, 1.0, 3),
                (1e-3, 1.2, -0.5, 1.4, 3),
                (1e-2, 1.2, 0.5, 1.4, 1),
            ] {
                cases.push((0.2, sine, yaw, over, part, turn, c));
            }
        }
    }
    for lean in if cases.is_empty() {
        vec![0.0, 0.2]
    } else {
        vec![]
    } {
        for (sine, yaw, over, part, turn) in [
            (1e-3, 0.3, -0.5, 0.5, 1),
            (1e-3, 0.3, 0.5, 0.5, 1),
            (1e-2, 1.2, 0.5, 1.0, 1),
            (1e-2, 0.3, 0.5, 1.0, 0),
            (1e-2, -0.3, -0.5, 1.4, 2),
            (1e-3, 1.2, -0.5, 1.0, 3),
        ] {
            for c in 0..11 {
                cases.push((lean, sine, yaw, over, part, turn, c));
            }
        }
    }
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some(&(lean, sine, yaw, over, part, turn, c)) = cases.get(i) else {
                        break;
                    };
                    let at = Stand {
                        lean,
                        past: -400.0,
                        sine: if turn < 10 { sine } else { 1e-2 },
                        yaw,
                        over,
                        turn,
                    };
                    let (_, _, d, end) = placed(at);
                    let q = end - d * (part * 0.5 * zero / at.sine);
                    let seam = if turn < 10 { (-q.z).atan2(q.x) } else { 0.4 };
                    let corners: Vec<_> =
                        [(0.0, 0.0), (1.0, 0.0), (radius(lean, 1.0), 1.0), (0.0, 1.0)]
                            .iter()
                            .map(|&(x, y)| (Point2::new(x, y), 0.0))
                            .collect();
                    let spin = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), seam);
                    let wall = finished(
                        "the frustum",
                        topo::transform_rigid(
                            &revolved_about_y(corners, Revolution::Full, tol),
                            &geom_core::test_support::rigid(&spin, tol),
                        )
                        .unwrap(),
                        tol,
                    );
                    let near = |deg: f64, phi: f64, h: f64, over: f64, turn: u8| {
                        let s = f64::to_radians(deg).tan();
                        block_at(
                            Stand {
                                lean,
                                past: up(h, s),
                                sine: s,
                                yaw: 0.2,
                                over,
                                turn,
                            },
                            phi,
                            tol,
                        )
                    };
                    let deep = 2e-3 / zero;
                    let third = match c {
                        0 => near(1.0, 0.9, 0.35, -deep, 1),
                        1 => near(3.0, 0.9, 0.35, -deep, 2),
                        2 => near(7.0, -0.8, 0.3, -deep, 0),
                        3 => near(15.0, 0.25, 0.4, -0.5, 3),
                        4 => near(84.0, 0.9, 0.4, -0.5, 1),
                        // Ends on the corner of the wall's face: its seam's foot.
                        5 => near(5.0, seam, 0.0, 0.0, 1),
                        6 => near(40.0, seam, 0.0, 0.5, 2),
                        // Flush with the wall's bottom, and an ordinary one across it.
                        7 => slab((0.5, 1.5), (0.0, 0.3), (-0.2, 0.25), 0.8, tol),
                        8 => slab((0.6, 1.4), (0.35, 0.6), (-0.15, 0.2), 0.3, tol),
                        // Upright on the top, its foot half a band and five within the side.
                        9 => slab((0.3, 0.6), (1.0, 1.3), (0.0, 0.3), 1.1, tol),
                        _ => near(2.0, 0.1, 0.5, 0.5, 1),
                    };
                    let fourth = if c % 2 == 0 {
                        slab((-1.4, -0.4), (0.2, 0.7), (-0.3, 0.1), 0.2, tol)
                    } else {
                        near(4.0, 2.5, 0.45, -deep, 1)
                    };
                    let (b, sb) = match turn {
                        10 => slab((0.5, 0.8), (0.5, 1.4), (0.3, 0.6), 0.0, tol),
                        11 => slab((0.5, 0.8), (-0.2, 1.2), (0.3, 0.6), 0.0, tol),
                        12 => slab((0.8, 1.3), (0.2, 1.3), (0.1, 0.6), 0.0, tol),
                        13 => slab((0.4, 0.8), (0.0, 0.5), (-0.6, -0.1), 0.0, tol),
                        _ => block_at(at, 0.0, tol),
                    };
                    let (cb, sc) = third;
                    let (db, sd) = fourth;
                    let bodies = [wall, b, cb, db];
                    let shapes = [Shape::Frustum(lean), sb, sc, sd];
                    let mut progs: Vec<Vec<(usize, bool)>> = Vec::new();
                    for p in perms(&[0, 1, 2]).into_iter().chain(perms(&[0, 1, 2, 3])) {
                        progs.push(p.into_iter().map(|k| (k, true)).collect());
                    }
                    for p in perms(&[1, 2]).into_iter().chain(perms(&[1, 2, 3])) {
                        for m in 1..(1u32 << p.len()) {
                            let mut g = vec![(0, true)];
                            g.extend(p.iter().enumerate().map(|(i, &k)| (k, m >> i & 1 == 0)));
                            progs.push(g);
                        }
                    }
                    let mut seen: std::collections::BTreeMap<
                        Vec<(usize, bool)>,
                        Result<Solid, String>,
                    > = Default::default();
                    let mut wants: std::collections::BTreeMap<Vec<(usize, bool)>, f64> =
                        Default::default();
                    for g in progs {
                        for n in 2..=g.len() {
                            let key = g[..n].to_vec();
                            if seen.contains_key(&key) {
                                continue;
                            }
                            let (k, add) = g[n - 1];
                            let from = if n == 2 {
                                Ok(bodies[g[0].0].clone())
                            } else {
                                seen[&g[..n - 1].to_vec()].clone()
                            };
                            let name: String = key
                                .iter()
                                .map(|&(k, a)| {
                                    format!(
                                        "{}{}",
                                        if a { '+' } else { '-' },
                                        ["W", "B", "C", "D"][k]
                                    )
                                })
                                .collect();
                            let got = match from {
                                Err(_) => Err("before".to_owned()),
                                Ok(x) => {
                                    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(
                                        || {
                                            if add {
                                                topo::union(&x, &bodies[k], tol)
                                            } else {
                                                topo::subtract(&x, &bodies[k], tol)
                                            }
                                        },
                                    ));
                                    match r {
                                        Err(_) => Err("PANIC".to_owned()),
                                        Ok(Ok(BooleanResult::Body(b))) => Ok(b.body),
                                        Ok(Ok(BooleanResult::Empty)) => Err("EMPTY".to_owned()),
                                        Ok(Err(e)) => {
                                            Err(format!("{e:?}").chars().take(400).collect())
                                        }
                                    }
                                }
                            };
                            let said = match &got {
                                Err(e) => {
                                    if e == "before" {
                                        "refused before".to_owned()
                                    } else {
                                        format!("refused {e}")
                                    }
                                }
                                Ok(b) => {
                                    let mut sorted = key.clone();
                                    if key.iter().all(|x| x.1) {
                                        sorted.sort();
                                    }
                                    let want =
                                        *wants.entry(sorted).or_insert_with(|| want(&shapes, &key));
                                    match topo::mass_properties(
                                        b,
                                        tol,
                                        topo::test_support::resolution(1e-6),
                                    )
                                    .map(|m| m.met().map(|m| m.volume))
                                    {
                                        Ok(Ok(v)) => {
                                            if (v - want).abs() < 4e-3 {
                                                format!("right {v:.7}")
                                            } else {
                                                format!("WRONG {}", v - want)
                                            }
                                        }
                                        other => format!("NOVOLUME {other:?}"),
                                    }
                                }
                            };
                            println!(
                                "BAT c{lean} {sine}/{yaw} {over}/{part} {turn} {c} {name}: {said}"
                            );
                            seen.insert(key, got);
                        }
                    }
                }
            });
        }
    });
}
