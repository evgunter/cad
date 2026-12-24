fn star(g: &mut Rng, c: (f64, f64), r: (f64, f64)) -> Vec<(f64, f64)> {
    let n = 3 + g.n(5);
    let p = g.r(0., 1.);
    (0..n)
        .map(|i| {
            let a = (i as f64 + p + g.r(-0.3, 0.3)) / n as f64 * 2. * core::f64::consts::PI;
            let q = g.r(r.0, r.1);
            (c.0 + q * a.cos(), c.1 + q * a.sin())
        })
        .collect()
}
fn operand(g: &mut Rng) -> Option<Body<f64>> {
    let kind = g.n(std::env::var("KINDS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(7));
    let mut b = match kind {
        0 | 1 => {
            let s = star(g, (0., 0.), (1.5, 3.));
            slab(&[&s], (0., 2.))
        }
        // prism leaning, a roof on a leaning prism, a part drafted already
        4 => {
            let t = g.r(0.3, 1.5);
            side(
                &[
                    (-2., 0.),
                    (g.r(0., 2.), 0.),
                    (g.r(0.5, 3.), 2.),
                    (-2. + t, 2.),
                ],
                (-1.5, 1.5),
            )
        }
        5 => {
            let a = side(&star(g, (0., 1.), (1., 2.2)), (-3., 3.));
            let s = star(g, (0., 0.), (1., 2.5));
            let r = topo::intersect(&rest(a), &rest(slab(&[&s], (-3., 5.))), tol()).ok()?;
            let x: &Body<f64> = &r.body()?.body;
            x.clone()
        }
        6 => {
            let b = rest(slab(&[&star(g, (0., 0.), (1.5, 3.))], (0., 2.)));
            let w = sides(&b);
            let z = g.r(0., 2.);
            let a = g.r(-15., 15.);
            let o = draft_faces(&b, &w, lvl(z, a * DEG), tol()).ok()?;
            let x: &Body<f64> = &o.body;
            x.clone()
        }
        2 => {
            let s = star(g, (0., 1.), (1., 2.5));
            side(&s, (-2., 2.))
        }
        _ => bx((-2., 2.), (-1.5, 1.5), (0., 2.)),
    };
    for _ in 0..g.n(4) {
        let c = (g.r(-1.2, 1.2), g.r(-1.2, 1.2));
        let s = star(g, c, (0.1, 0.8));
        let (z0, z1) = (g.r(0., 1.8), g.r(0.2, 1.));
        let k = g.n(5);
        let tool = match k {
            0 => slab(&[&s], (z0, 5.)),
            1 => slab(&[&s], (z0, z0 + z1 * 0.5)),
            2 => slab(&[&s], (1.5, 2. + z1)),
            3 => bx(
                (c.0, c.0 + z1),
                (-9., 9.),
                (z0, if g.n(2) == 0 { 9. } else { z0 + 0.4 }),
            ),
            _ => {
                let mut n = b.clone();
                let t = slab(&[&s], (z0, z0 + z1));
                let t = topo::transform_rigid(
                    &t,
                    &geom_core::RigidMotion::translation(Vec3::new(
                        g.r(2.5, 4.5),
                        g.r(-1., 1.),
                        0.,
                    ))
                    .unwrap(),
                )
                .ok()?;
                n = try_plus(n, t)?;
                b = n;
                continue;
            }
        };
        b = if k == 2 {
            try_plus(b, tool)?
        } else {
            try_less(b, tool)?
        };
    }
    Some(b)
}
#[test]
fn fuzz() {
    let secs: u64 = std::env::var("FZ")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(60);
    let seed0: u64 = std::env::var("FS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1);
    let one: Option<u64> = std::env::var("F1").ok().and_then(|s| s.parse().ok());
    let t = std::time::Instant::now();
    let mut tally: BTreeMap<(String, String), (usize, u64)> = BTreeMap::new();
    let mut seed = seed0 * 1_000_000;
    let mut ops = 0;
    let mut noop = 0;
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
            let g = &mut g;
            let Some(b) = operand(g) else { return None };
            let Ok(op) = <Body<f64> as Clone>::clone(&b).finish_probe() else {
                return None;
            };
            Some(op)
        }));
        let Ok(Some(op)) = r else {
            noop += 1;
            if one.is_some() {
                println!("no op");
                break;
            }
            continue;
        };
        ops += 1;
        let m = model(&op);
        if m.bad(&mut g, 600).is_some() {
            *tally
                .entry(("BAD OPERAND".into(), "".into()))
                .or_insert((0, seed)) = (1, seed);
            continue;
        }
        for k in 0..6 {
            let up: Vec<FaceKey> = sides(&op);
            if up.is_empty() {
                continue;
            }
            let ws: Vec<FaceKey> = match g.n(3) {
                0 => up.clone(),
                1 => vec![up[g.n(up.len())]],
                _ => up.iter().copied().filter(|_| g.n(2) == 0).collect(),
            };
            if ws.is_empty() {
                continue;
            }
            let tilt = |g: &mut Rng| {
                if g.n(2) == 0 {
                    Vec3::unit_z()
                } else {
                    Vec3::new(g.r(-0.4, 0.4), g.r(-0.4, 0.4), 1.)
                }
            };
            let (p, n) = (tilt(&mut g), tilt(&mut g));
            let zo = g.r(0., 2.);
            // only walls whose surface group the neutral plane crosses
            let crossed = |k: &FaceKey| {
                let f = m.faces.iter().find(|f| f.key == *k).unwrap();
                let hs: Vec<f64> = m
                    .faces
                    .iter()
                    .filter(|x| x.key == *k)
                    .flat_map(|x| x.loops.iter().flatten())
                    .map(|v| (m.at[v] - Point3::new(0., 0., zo)).dot(n))
                    .collect();
                hs.iter().any(|h| *h > 1e-3) && hs.iter().any(|h| *h < -1e-3)
            };
            let ws: Vec<FaceKey> = ws.into_iter().filter(crossed).collect();
            if ws.is_empty() {
                continue;
            }
            let a = match g.n(4) {
                0 => g.r(-3., 3.),
                1 => g.r(-15., 15.),
                2 => g.r(-45., 45.),
                _ => g.r(-85., 85.),
            };
            let d = dr(p, Point3::new(0., 0., zo), n, a * DEG);
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                probe(
                    &format!("{seed}/{k} a={a} walls={}/{}", ws.len(), up.len()),
                    &op,
                    &ws,
                    d,
                    &mut g,
                    one.is_some(),
                )
            }));
            let (door, oracle) = r.unwrap_or_else(|e| {
                (
                    "PANIC ".to_string() + e.downcast_ref::<String>().map_or("?", |s| s),
                    "".into(),
                )
            });
            if door.starts_with("Ok ")
                || door.starts_with("PANIC")
                || (oracle.starts_with("valid")
                    && !door.starts_with("Ok")
                    && !door.starts_with("Pivot"))
            {
                println!("CASE {seed}/{k} a={a} {door} | {oracle}");
            }
            let short = |s: &str| {
                if s.starts_with("pierce")
                    || s.starts_with("valid-rev")
                    || s.starts_with("inverted")
                    || s.starts_with("sides")
                {
                    return s.split(' ').next().unwrap().to_string();
                }
                if s.starts_with("winding") {
                    "winding".to_string()
                } else if s.starts_with("edge") {
                    s.split(' ').last().unwrap().to_string()
                } else {
                    s.chars().take(90).collect()
                }
            };
            let e = tally
                .entry((short(&door), short(&oracle)))
                .or_insert((0, seed));
            e.0 += 1;
        }
        if one.is_some() {
            break;
        }
    }
    println!("FUZZ ops {ops} unbuilt {noop} last {seed}");
    for ((d, o), (n, s)) in &tally {
        println!("  {n:6} door={d:50} oracle={o:16} e.g. {s}");
    }
}
trait Fin {
    fn finish_probe(self) -> Result<D, ()>;
}
impl Fin for Body<f64> {
    fn finish_probe(self) -> Result<D, ()> {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| finished("op", self, tol())))
            .map_err(|_| ())
    }
}
