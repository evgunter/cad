// Random edges beside a wall, and corners on a rim beside its tangent, in every
// order, with a third solid (README.md here).
struct Lcg(u64);
impl Lcg {
    fn f(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 11) as f64) / (1u64 << 53) as f64
    }
    fn on(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.f()
    }
    fn log(&mut self, a: f64, b: f64) -> f64 {
        (self.on(a.ln(), b.ln())).exp()
    }
    fn pick(&mut self, n: usize) -> usize {
        (self.f() * n as f64) as usize % n
    }
}
/// Whether `z` of the chord at `p` is in `W`: a frustum, or a block bored by it.
fn near_want(bored: bool, lean: f64, shapes: &[Shape], prog: &[(usize, bool)]) -> f64 {
    // The slab's sides and the wall's ends are on the grid's lines.
    const H: f64 = 0.01;
    let (x0, y0) = (-1.8, -0.8);
    let wall = Shape::Frustum(lean);
    let slab = Shape::Box(vec![
        (Vec3::unit_x(), 1.5),
        (-Vec3::unit_x(), 1.5),
        (Vec3::unit_y(), 1.0),
        (-Vec3::unit_y(), 0.0),
        (Vec3::unit_z(), 1.5),
        (-Vec3::unit_z(), 1.5),
    ]);
    let mut sum = 0.0;
    for i in 0..360 {
        for j in 0..260 {
            let p = Point3::new(x0 + H * (i as f64 + 0.5), y0 + H * (j as f64 + 0.5), 0.0);
            let (w, s) = (
                chord(&wall, p, Vec3::unit_z()),
                chord(&slab, p, Vec3::unit_z()),
            );
            let iv: Vec<(f64, f64)> = shapes.iter().map(|s| chord(s, p, Vec3::unit_z())).collect();
            let mut cuts: Vec<f64> = iv
                .iter()
                .chain([&w, &s])
                .flat_map(|&(a, b)| [a, b])
                .collect();
            cuts.sort_by(f64::total_cmp);
            for c in cuts.windows(2) {
                let m = 0.5 * (c[0] + c[1]);
                let hold = |&(a, b): &(f64, f64)| a < m && m < b;
                let mut inside = false;
                for &(k, add) in prog {
                    let h = if k > 0 {
                        hold(&iv[k - 1])
                    } else if bored {
                        hold(&s) && !hold(&w)
                    } else {
                        hold(&w)
                    };
                    if h {
                        inside = add;
                    }
                }
                if inside {
                    sum += c[1] - c[0];
                }
            }
        }
    }
    sum * H * H
}
fn near_battery(kind: &str) {
    let tol = Tol::witness();
    let zero = Band::linear(tol).unwrap().zero();
    let count: usize = std::env::var("NEAR_N")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(300);
    let seed: u64 = std::env::var("NEAR_SEED")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(7);
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if i >= count {
                        break;
                    }
                    let mut g = Lcg(seed
                        .wrapping_mul(1_000_003)
                        .wrapping_add(i as u64 * 7919 + 11));
                    for _ in 0..4 {
                        g.f();
                    }
                    let bored = g.pick(3) == 0;
                    let lean = if g.pick(3) == 0 { 0.2 } else { 0.0 };
                    let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        let corners: Vec<_> =
                            [(0.0, 0.0), (1.0, 0.0), (radius(lean, 1.0), 1.0), (0.0, 1.0)]
                                .iter()
                                .map(|&(x, y)| (Point2::new(x, y), 0.0))
                                .collect();
                        let seam = match g.pick(4) {
                            0 => 0.0,
                            1 => g.on(-1.0, 1.0) * 1e-4,
                            _ => g.on(-3.0, 3.0),
                        };
                        let spin =
                            Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), seam);
                        let mut wall = finished(
                            "the frustum",
                            topo::transform_rigid(
                                &revolved_about_y(corners, Revolution::Full, tol),
                                &geom_core::test_support::rigid(&spin, tol),
                            )
                            .unwrap(),
                            tol,
                        );
                        if bored {
                            let (block, _) = slab((-1.5, 1.5), (0.0, 1.0), (-1.5, 1.5), 0.0, tol);
                            let Ok(BooleanResult::Body(b)) = topo::subtract(&block, &wall, tol)
                            else {
                                panic!("the bore")
                            };
                            wall = b.body;
                        }
                        let framed = |u: Vec3<f64>,
                                      v: Vec3<f64>,
                                      d: Vec3<f64>,
                                      end: Point3<f64>,
                                      len: f64| {
                            let sq: Vec<_> = [(0.0, 0.0), (0.2, 0.0), (0.2, 0.2), (0.0, 0.2)]
                                .iter()
                                .map(|&(x, y)| (Point2::new(x, y), 0.0))
                                .collect();
                            let stand = Affine3 {
                                linear: Mat3::from_cols(u, v, d),
                                translation: end - Point3::origin(),
                            };
                            let b = topo::transform_rigid(
                                &prism_at(sq, -len, len, tol),
                                &geom_core::test_support::rigid(&stand, tol),
                            )
                            .unwrap();
                            let e = end - Point3::origin();
                            let hs = vec![
                                (-u, -u.dot(e)),
                                (u, u.dot(e) + 0.2),
                                (-v, -v.dot(e)),
                                (v, v.dot(e) + 0.2),
                                (d, d.dot(e)),
                                (-d, -d.dot(e) + len),
                            ];
                            (finished("a block", b, tol), Shape::Box(hs))
                        };
                        let (b, sb, what) = if kind == "corner" {
                            // A corner on the bottom rim: an edge of the end face runs `off` from
                            // the rim's tangent, and the long edge `slope` from the axis.
                            let off =
                                g.log(zero.sqrt(), 0.3) * if g.pick(2) == 0 { 1.0 } else { -1.0 };
                            let slope = g.log(1e-3, 0.5) * if g.pick(2) == 0 { 1.0 } else { -1.0 };
                            let down = if g.pick(3) == 0 { 1.0 } else { -1.0 };
                            let d = Vec3::new(-slope, down, 0.0).normalize();
                            let x = Vec3::new(-down, -slope, 0.0).normalize();
                            let turn =
                                core::f64::consts::FRAC_PI_2 * (1 + 2 * g.pick(2)) as f64 + off;
                            let u = x * turn.cos() + d.cross(x) * turn.sin();
                            // The corner is the block's near end.
                            let v = d.cross(u);
                            let (b, sb) =
                                framed(u, v, d, Point3::new(1.0, 0.0, 0.0) + d * 0.3, 0.3);
                            (b, sb, format!("{off:.3e} {slope:.3e}"))
                        } else {
                            // An edge from a point on the wall to another within the band of it.
                            let (a, h) = (
                                g.on(-0.3, 0.3),
                                if g.pick(3) == 0 { 0.0 } else { g.on(0.1, 0.9) },
                            );
                            let on = |a: f64, h: f64, over: f64| {
                                let r = radius(lean, h) + over * zero;
                                Point3::new(r * a.cos(), h, r * a.sin())
                            };
                            let len = if g.pick(2) == 0 {
                                g.log(20.0 * zero, 0.3)
                            } else {
                                (8.0 * zero * g.on(0.2, 1.5)).sqrt()
                            };
                            let dir = g.on(0.0, core::f64::consts::TAU);
                            let (o1, o2) = (g.on(-0.95, 0.95), g.on(-0.95, 0.95));
                            let p = on(a, h, o1);
                            let q = on(
                                a + len * dir.sin(),
                                (h + len * dir.cos()).clamp(-0.4, 1.4),
                                o2,
                            );
                            let extra = if g.pick(2) == 0 { 0.0 } else { g.on(0.0, 0.2) };
                            let d = (q - p).normalize();
                            let long = (q - p).norm() + extra;
                            let out = Vec3::new(a.cos(), 0.0, a.sin());
                            let y = d.cross(out).normalize();
                            let x = y.cross(d);
                            let turn = g.on(0.0, core::f64::consts::TAU);
                            let u = x * turn.cos() + y * turn.sin();
                            let (b, sb) = framed(u, d.cross(u), d, p + d * long, long);
                            (b, sb, format!("{len:.3e} {extra:.2}"))
                        };
                        let (c, sc) = match g.pick(4) {
                            0 => slab((0.6, 1.4), (0.35, 0.6), (-0.15, 0.2), g.on(-0.5, 0.5), tol),
                            1 => slab((0.5, 1.5), (0.0, 0.3), (-0.2, 0.25), g.on(-0.5, 0.5), tol),
                            2 => slab((-1.4, -0.4), (0.2, 0.7), (-0.3, 0.1), 0.2, tol),
                            _ => slab((0.3, 0.6), (1.0, 1.3), (0.0, 0.3), g.on(-0.5, 0.5), tol),
                        };
                        ([wall, b, c], vec![sb, sc], what)
                    }));
                    let Ok((bodies, shapes, what)) = made else {
                        println!("SKIP {i}");
                        continue;
                    };
                    let mut progs: Vec<Vec<(usize, bool)>> = perms(&[0, 1, 2])
                        .into_iter()
                        .map(|p| p.into_iter().map(|k| (k, true)).collect())
                        .collect();
                    for g in [
                        [(0, true), (1, false), (2, true)],
                        [(0, true), (1, false), (2, false)],
                        [(0, true), (2, true), (1, false)],
                        [(0, true), (2, false), (1, false)],
                        [(1, true), (0, false), (2, true)],
                        [(2, true), (1, true), (0, false)],
                        [(2, true), (0, false), (1, false)],
                    ] {
                        progs.push(g.to_vec());
                    }
                    let mut seen: std::collections::BTreeMap<
                        Vec<(usize, bool)>,
                        Result<Solid, String>,
                    > = Default::default();
                    for g in progs {
                        for n in 2..=3 {
                            let key = g[..n].to_vec();
                            if seen.contains_key(&key) {
                                continue;
                            }
                            let (k, add) = g[n - 1];
                            let from = if n == 2 {
                                Ok(bodies[g[0].0].clone())
                            } else {
                                seen[&g[..2].to_vec()].clone()
                            };
                            let name: String = key
                                .iter()
                                .map(|&(k, a)| {
                                    format!("{}{}", if a { '+' } else { '-' }, ["W", "B", "C"][k])
                                })
                                .collect();
                            let (got, tier) = match from {
                                Err(_) => (Err("before".to_owned()), String::new()),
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
                                        Err(_) => (Err("PANIC".to_owned()), String::new()),
                                        Ok(Ok(BooleanResult::Body(b))) => {
                                            let t = match topo::validate_pseudomanifold(
                                                &b.body,
                                                b.contacts(),
                                                tol,
                                            ) {
                                                Ok(()) => "t3ok".to_owned(),
                                                Err(e) => format!(
                                                    "t3:{}",
                                                    e.iter()
                                                        .map(|e| format!("{e:?}")
                                                            .chars()
                                                            .take_while(|c| c.is_alphanumeric())
                                                            .collect::<String>())
                                                        .collect::<std::collections::BTreeSet<_>>()
                                                        .into_iter()
                                                        .collect::<Vec<_>>()
                                                        .join("/")
                                                ),
                                            };
                                            (Ok(b.body), t)
                                        }
                                        Ok(Ok(BooleanResult::Empty)) => {
                                            (Err("EMPTY".to_owned()), String::new())
                                        }
                                        Ok(Err(e)) => (
                                            Err(format!("{e:?}").chars().take(400).collect()),
                                            String::new(),
                                        ),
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
                                    let want = near_want(bored, lean, &shapes, &key);
                                    match topo::mass_properties(
                                        b,
                                        tol,
                                        topo::test_support::resolution(1e-6),
                                    )
                                    .map(|m| m.met().map(|m| m.volume))
                                    {
                                        Ok(Ok(v)) => {
                                            if (v - want).abs() < 6e-3 {
                                                format!("right {v:.9} {tier}")
                                            } else {
                                                format!("WRONG {} {tier}", v - want)
                                            }
                                        }
                                        other => format!("NOVOLUME {other:?}"),
                                    }
                                }
                            };
                            println!(
                                "BAT c{} {lean} {i} {} {name}: {said}",
                                if bored { "bore" } else { "wall" },
                                what
                            );
                            seen.insert(key, got);
                        }
                    }
                }
            });
        }
    });
}
