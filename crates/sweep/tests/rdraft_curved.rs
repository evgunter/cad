/// Curved parts, judged by the triangles of their mesh.
struct T3 {
    p: Vec<P>,
    t: Vec<[usize; 3]>,
    scale: f64,
}
fn meshed(b: &D) -> Option<T3> {
    let m = mesh::tessellate(b, 1e-3, tol()).ok()?;
    let t = m
        .patches
        .iter()
        .flat_map(|p| {
            p.triangles
                .iter()
                .map(|t| [t[0] as usize, t[1] as usize, t[2] as usize])
        })
        .collect();
    Some(T3 {
        p: m.positions,
        t,
        scale: 4.0,
    })
}
impl T3 {
    fn wind(&self, x: P, r: V) -> (i32, f64) {
        let (mut w, mut near) = (0, f64::MAX);
        for t in &self.t {
            let (a, b, c) = (self.p[t[0]], self.p[t[1]], self.p[t[2]]);
            let n = (b - a).cross(c - a);
            let d = n.dot(r);
            // distance to the triangle's points, coarse
            if n.norm() < 1e-14 {
                continue;
            }
            let s = (a - x).dot(n) / d;
            let q = x + r * s;
            let i = |u: P, v: P| (v - u).cross(q - u).dot(n) >= 0.0;
            if i(a, b) && i(b, c) && i(c, a) {
                near = near.min((s * r.norm()).abs());
                if s > 0.0 {
                    w += if d > 0.0 { 1 } else { -1 };
                }
            }
        }
        (w, near)
    }
    fn bad(&self, g: &mut Rng, n: usize) -> Option<(P, i32)> {
        for k in 0..n {
            let a = self.p[g.n(self.p.len())];
            let b = self.p[g.n(self.p.len())];
            let u = if k % 2 == 0 { 0. } else { g.u() };
            let s = 10f64.powf(g.r(-2.3, 0.));
            let x = a + (b - a) * u + Vec3::new(g.r(-s, s), g.r(-s, s), g.r(-s, s));
            let rays = [
                Vec3::new(g.r(-1., 1.), g.r(-1., 1.), 1.),
                Vec3::new(g.r(-1., 1.), 1., g.r(-1., 1.)),
                Vec3::new(1., g.r(-1., 1.), g.r(-1., 1.)),
                Vec3::new(-1., g.r(-1., 1.), g.r(-1., 1.)),
                Vec3::new(g.r(-1., 1.), -1., g.r(-1., 1.)),
            ];
            let rs: Vec<_> = rays.iter().map(|r| self.wind(x, *r)).collect();
            if rs.iter().all(|r| r.0 == rs[0].0 && r.1 > 4e-3) && !(rs[0].0 == 0 || rs[0].0 == 1) {
                return Some((x, rs[0].0));
            }
        }
        None
    }
}
fn arcs(g: &mut Rng, c: (f64, f64), r: (f64, f64), often: usize) -> Vec<(Point2<f64>, f64)> {
    star(g, c, r)
        .into_iter()
        .map(|(x, y)| {
            (
                Point2::new(x, y),
                if g.n(often) == 0 { g.r(-0.5, 0.7) } else { 0. },
            )
        })
        .collect()
}
fn prism(l: Vec<(Point2<f64>, f64)>, z: (f64, f64)) -> Body<f64> {
    extruded(
        sketch_at(z.0),
        vec![profile::test_support::bulge_loop(l)],
        z.1 - z.0,
        tol(),
    )
}
fn curvy(g: &mut Rng) -> Option<Body<f64>> {
    let mut b = match g.n(3) {
        0 => bx((-2., 2.), (-1.5, 1.5), (0., 2.)),
        1 => {
            let l = arcs(g, (0., 0.), (1.5, 3.), 4);
            prism(l, (0., 2.))
        }
        _ => {
            let mut p = vec![(-2.5, 0.), (2.5, 0.), (2.5, 1.2), (1., 2.), (-2.5, 2.)];
            side(&p, (-2., 2.))
        }
    };
    for _ in 0..1 + g.n(3) {
        let c = (g.r(-2., 2.), g.r(-1.5, 1.5));
        let (z0, h) = (g.r(0., 1.7), g.r(0.2, 1.2));
        match g.n(7) {
            0 => {
                let l = arcs(g, c, (0.2, 0.8), 2);
                b = try_less(b, prism(l, (z0, 5.)))?
            }
            1 => {
                let l = arcs(g, c, (0.2, 0.8), 2);
                b = try_plus(b, prism(l, (z0, 2. + h)))?
            }
            2 => {
                let r = g.r(0.1, 0.6);
                let l = vec![
                    (Point2::new(c.0 - r, c.1), 1.),
                    (Point2::new(c.0 + r, c.1), 1.),
                ];
                b = if g.n(2) == 0 {
                    try_less(b, prism(l, (z0, 5.)))?
                } else {
                    try_plus(b, prism(l, (z0, 2. + h)))?
                }
            }
            3 => {
                let r = g.r(0.1, 0.4);
                let t = sweep::test_support::ball_poled_z(r, Vec3::new(c.0, c.1, z0 + 0.5), tol());
                b = try_less(b, t)?
            }
            4 => {
                let r = g.r(0.2, 0.6);
                let t = sweep::test_support::ball_poled_z(r, Vec3::new(c.0, c.1, 2.), tol());
                b = try_plus(b, t)?
            }
            5 => {
                let r = g.r(0.1, 0.4);
                let t =
                    sweep::test_support::ball_poled_z(r, Vec3::new(g.r(2.6, 3.4), c.1, z0), tol());
                b = try_plus(b, t)?
            }
            _ => {
                let s = star(g, c, (0.1, 0.8));
                b = try_less(b, slab(&[&s], (z0, 5.)))?
            }
        }
    }
    Some(b)
}
#[test]
fn curvefuzz() {
    let secs: u64 = std::env::var("FZ")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(60);
    let one: Option<u64> = std::env::var("F1").ok().and_then(|s| s.parse().ok());
    let mut seed = std::env::var("FS")
        .ok()
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(1)
        * 1_000_000
        + 500_000;
    let t = std::time::Instant::now();
    let mut tally: BTreeMap<String, (usize, u64)> = BTreeMap::new();
    let mut ops = 0;
    std::panic::set_hook(Box::new(|_| {}));
    while t.elapsed().as_secs() < secs {
        seed += 1;
        if let Some(s) = one {
            seed = s
        }
        let mut g = Rng(seed.wrapping_mul(0x9E3779B97F4A7C15));
        g.u();
        g.u();
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let b = curvy(&mut g)?;
            let has = b
                .faces()
                .any(|(f, _)| topo::face_normal::face_plane(&b, f).is_none());
            if !has {
                return None;
            }
            b.finish_probe().ok()
        }));
        let Ok(Some(op)) = r else {
            if one.is_some() {
                println!("none");
                break;
            }
            continue;
        };
        let Some(m0) = meshed(&op) else { continue };
        if m0.bad(&mut g, 200).is_some() {
            tally.entry("BAD OPERAND".into()).or_insert((0, seed)).0 += 1;
            continue;
        }
        ops += 1;
        let m = model(&op);
        let clean = topo::FinishedBody::records(&op).len() == 0
            && topo::validate_pseudomanifold(&op, &Default::default(), tol()).is_ok();
        // walls among plane neighbours
        let ok: Vec<FaceKey> = m
            .faces
            .iter()
            .filter(|f| {
                f.n.z.abs() < 0.95
                    && topo::test_support::meeting::cycles_of(&op, f.key)
                        .iter()
                        .flatten()
                        .all(|h| {
                            let v = op.get_half_edge(*h).unwrap().start;
                            op.faces_of_vertex(v)
                                .unwrap()
                                .iter()
                                .all(|x| m.faces.iter().any(|y| y.key == *x))
                        })
            })
            .map(|f| f.key)
            .collect();
        if ok.is_empty() {
            continue;
        }
        for k in 0..5 {
            let zo = g.r(0., 2.);
            let n = if g.n(2) == 0 {
                Vec3::unit_z()
            } else {
                Vec3::new(g.r(-0.3, 0.3), g.r(-0.3, 0.3), 1.)
            };
            let ws: Vec<FaceKey> = ok
                .iter()
                .copied()
                .filter(|k| {
                    let f = m.faces.iter().find(|f| f.key == *k).unwrap();
                    let h: Vec<f64> = f
                        .loops
                        .iter()
                        .flatten()
                        .map(|v| (m.at[v] - Point3::new(0., 0., zo)).dot(n))
                        .collect();
                    h.iter().any(|x| *x > 1e-3) && h.iter().any(|x| *x < -1e-3)
                })
                .filter(|_| g.n(3) > 0)
                .collect();
            if ws.is_empty() {
                continue;
            }
            let a = g.r(-1., 1.) * [3., 15., 40.][g.n(3)];
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                match draft_faces(
                    &op,
                    &ws,
                    dr(Vec3::unit_z(), Point3::new(0., 0., zo), n, a * DEG),
                    tol(),
                ) {
                    Err(e) => {
                        if one.is_some() {
                            println!("{}", e.render(geom_brep::recourse::Reading::Build));
                        }
                        let s = format!("{e:?}");
                        let mut t = tag(&e);
                        if t.starts_with("InterferenceUnc") {
                            let i = s.find("refusal:").unwrap();
                            t += &s[i + 8..]
                                .chars()
                                .take_while(|c| *c != '{')
                                .collect::<String>();
                        }
                        t
                    }
                    Ok(o) => {
                        let mut t = "Ok".to_string();
                        if let Err(e) = clean
                            .then(|| {
                                topo::validate_pseudomanifold(&o.body, &Default::default(), tol())
                            })
                            .unwrap_or(Ok(()))
                        {
                            let e = format!("{e:?}");
                            t += " CENSUS ";
                            t += &e.chars().take(40).collect::<String>();
                        }
                        match meshed(&o.body) {
                            None => t += " unmeshed",
                            Some(m) => {
                                if let Some(b) = m.bad(&mut g, 700) {
                                    t += " WRONG";
                                    println!("CASE {seed}/{k} a={a} {b:?}");
                                }
                            }
                        }
                        t
                    }
                }
            }));
            let t = r.unwrap_or_else(|_| "PANIC".into());
            if t.contains("CENSUS") || t == "PANIC" || t.starts_with("InterferenceUnc") {
                println!("CASE {seed}/{k} {t}");
            }
            if one.is_some() {
                println!("{seed}/{k} a={a} n={n:?} z={zo} {t}");
            }
            tally.entry(t).or_insert((0, seed)).0 += 1;
        }
        if one.is_some() {
            break;
        }
    }
    println!("CURVED ops {ops} last {seed}");
    for (d, (n, s)) in &tally {
        println!("  {n:6} {d:70} e.g. {s}");
    }
}
