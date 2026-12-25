use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use std::io::Write as _;
use std::time::Instant;
use sweep::test_support::{finished, lofted_cylinder, revolved_about_y, stacked_at};
use topo::{AtRestBody, Body, BooleanError, BooleanOp, BooleanResult};

pub struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn u(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * ((self.next() >> 11) as f64 / (1u64 << 53) as f64)
    }
    fn unit(&mut self) -> Vec3<f64> {
        loop {
            let v = Vec3::new(self.u(-1., 1.), self.u(-1., 1.), self.u(-1., 1.));
            let n = v.norm();
            if n > 0.1 && n < 1.0 {
                return v * (1.0 / n);
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Kind {
    Ball(f64),
    Cyl(f64, f64),
    Cone(f64, f64),
    Torus(f64, f64),
    Barrel,
    Twist,
    LoftCyl,
}

fn body(k: Kind, tol: Tol) -> Body<f64> {
    let p = |x, y| Point2::new(x, y);
    let rev = |v| revolved_about_y(v, sweep::Revolution::Full, tol);
    match k {
        Kind::Ball(r) => rev(vec![(p(0., -r), 1.0), (p(0., r), 0.0)]),
        Kind::Cyl(r, h) => rev(vec![(p(0., -h), 0.), (p(r, -h), 0.), (p(r, h), 0.), (p(0., h), 0.)]),
        Kind::Cone(r, h) => rev(vec![(p(0., 0.), 0.), (p(r, 0.), 0.), (p(0., h), 0.)]),
        Kind::Torus(a, r) => rev(vec![(p(a, -r), 1.0), (p(a, r), 1.0)]),
        Kind::LoftCyl => lofted_cylinder(1.0, tol),
        Kind::Barrel | Kind::Twist => {
            let s = match k {
                Kind::Barrel => [(1.0, 0.0), (1.3, 0.0), (1.0, 0.0)],
                _ => [(1.0, 0.0), (1.0, 0.15), (1.0, 0.3)],
            };
            let sections: Vec<sweep::Section> = s
                .iter()
                .map(|&(h, t): &(f64, f64)| {
                    let (s, c) = t.sin_cos();
                    let q = [(-h, -h), (h, -h), (h, h), (-h, h)]
                        .map(|(x, y)| Point2::new(c * x - s * y, s * x + c * y));
                    vec![<profile::ProfileLoop<f64> as profile::RawLoop<f64>>::polygon(q)]
                })
                .collect();
            sweep::loft_body::<f64>(&sections, &stacked_at(&[0.0, 0.5, 1.0]), &sweep::LoftMatch::InOrder, 2, tol)
                .expect("loft")
                .body
                .into_body()
        }
    }
}

/// A point of the curved surface and its outward normal, in the local frame.
fn site(k: Kind, g: &mut Rng) -> (Point3<f64>, Vec3<f64>) {
    let t = g.u(0., std::f64::consts::TAU);
    let (s, c) = t.sin_cos();
    match k {
        Kind::Ball(r) => {
            let n = g.unit();
            (Point3::origin() + n * r, n)
        }
        Kind::Cyl(r, h) => (Point3::new(r * c, g.u(-0.5, 0.5) * h, r * s), Vec3::new(c, 0., s)),
        Kind::Cone(r, h) => {
            let f = g.u(0.25, 0.7);
            let n = Vec3::new(c * h, r, s * h).normalize();
            (Point3::new(r * (1. - f) * c, h * f, r * (1. - f) * s), n)
        }
        Kind::Torus(a, r) => {
            let (sv, cv) = g.u(0., std::f64::consts::TAU).sin_cos();
            let n = Vec3::new(cv * c, sv, cv * s);
            (Point3::new(a * c, 0., a * s) + n * r, n)
        }
        Kind::LoftCyl => (Point3::new(c, s, g.u(0.3, 0.7)), Vec3::new(c, s, 0.)),
        Kind::Barrel => {
            let z = g.u(0.3, 0.7);
            let w = 1.0 + 1.2 * z * (1.0 - z);
            let dw = 1.2 * (1. - 2. * z);
            (Point3::new(w, g.u(-0.6, 0.6), z), Vec3::new(1., 0., -dw).normalize())
        }
        Kind::Twist => (Point3::new(1.0, g.u(-0.4, 0.4), 0.05), Vec3::new(1., 0., 0.)),
    }
}

fn turn(from: Vec3<f64>, to: Vec3<f64>) -> Affine3<f64> {
    let ax = from.cross(to);
    let (s, c) = (ax.norm(), from.dot(to));
    let ax = if s < 1e-9 {
        let h = if from.x.abs() < 0.8 { Vec3::unit_x() } else { Vec3::unit_y() };
        from.cross(h).normalize()
    } else {
        ax * (1. / s)
    };
    Affine3::rotation_about_axis(Point3::origin(), ax, s.atan2(c))
}

fn finish(k: Kind, m: &Affine3<f64>, tol: Tol) -> AtRestBody<f64> {
    let b = topo::transform_rigid(&body(k, tol), &geom_core::test_support::rigid(m, tol)).unwrap();
    finished("operand", b, tol)
}

pub struct Pose {
    pub a: (Kind, Affine3<f64>),
    pub b: (Kind, Affine3<f64>),
    pub what: String,
}

static JSEED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn pose(seed: u64) -> Pose {
    pose_of(seed, None)
}

/// `fam`: the two kinds (0..7, 0..4) and the regime fixed, the rest the seed's.
fn pose_of(seed: u64, fam: Option<[u64; 3]>) -> Pose {
    let mut g = Rng(seed.wrapping_mul(0x1234_5678_9ABC_DEF1) ^ 0xABCDEF);
    let kind = |g: &mut Rng, first: bool| match { let n = g.next() % if first { 7 } else { 4 }; fam.map_or(n, |f| f[usize::from(!first)]) } {
        0 => Kind::Ball(g.u(0.2, 1.0)),
        1 => Kind::Cyl(g.u(0.1, 0.8), g.u(0.8, 2.0)),
        2 => Kind::Cone(g.u(0.3, 1.2), g.u(0.8, 2.5)),
        3 => { let r = g.u(0.1, 0.4); Kind::Torus(r + g.u(0.15, 1.0), r) }
        4 => Kind::Barrel,
        5 => Kind::Twist,
        _ => Kind::LoftCyl,
    };
    let (ka, mut kb) = (kind(&mut g, true), kind(&mut g, false));
    let regime = { let n = g.next() % 5; fam.map_or(n, |f| f[2]) };
    let (pa, na) = site(ka, &mut g);
    let mut what = String::new();
    if regime == 3 {
        // a slim partner
        let k = g.u(0.02, 0.1);
        kb = match kb {
            Kind::Ball(r) => Kind::Ball(r * k),
            Kind::Cyl(r, h) => Kind::Cyl(r * k, h),
            Kind::Cone(r, h) => Kind::Cone(r * k, h),
            Kind::Torus(a, r) => Kind::Torus(a, r * k),
            k => k,
        };
        what = "slim".into();
    }
    let (pb, nb) = site(kb, &mut g);
    let spin = Affine3::rotation_about_axis(Point3::origin(), na, g.u(0., 6.28));
    let local = match regime {
        // near tangent: the normals aligned to a small tilt, a small depth
        1 => {
            let d = 10f64.powf(-g.u(1.5, 5.0));
            let tilt = 10f64.powf(-g.u(1.5, 5.0));
            let inside = g.next() % 2 == 0;
            let to = if inside { na } else { na * -1.0 };
            let to = (to + g.unit() * tilt).normalize();
            what = format!("neartan d={d:.1e} tilt={tilt:.1e} in={inside}");
            let r = spin * turn(nb, to);
            let at = r.transform_point(pb);
            let s = if g.next() % 2 == 0 { 1. } else { -1. };
            Affine3::translation(pa + na * (d * s) - at) * r
        }
        _ => {
            let r = turn(nb, g.unit()) * Affine3::rotation_about_axis(Point3::origin(), nb, g.u(0., 6.28));
            let at = r.transform_point(pb);
            Affine3::translation(pa - at) * r
        }
    };
    let far = if regime == 2 {
        let v = g.unit() * g.u(50., 400.);
        what = "far".into();
        Affine3::translation(v)
    } else {
        Affine3::translation(Vec3::new(0., 0., 0.))
    };
    let w = turn(Vec3::unit_y(), g.unit());
    let env = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<f64>().ok());
    let far = if env("NOFAR").is_some() { Affine3::translation(Vec3::new(0., 0., 0.)) } else { far };
    // JIT=<amp> JSEED=<k>: the partner moved by up to amp and turned by up to amp
    let local = match (env("JIT"), JSEED.load(std::sync::atomic::Ordering::Relaxed)) {
        (Some(amp), k) if k > 0 => {
            let mut j = Rng(k.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x1717);
            Affine3::translation(j.unit() * (amp * j.u(0.2, 1.)))
                * local
                * Affine3::rotation_about_axis(Point3::origin(), j.unit(), amp * j.u(0., 1.))
        }
        _ => local,
    };
    Pose { a: (ka, far * w), b: (kb, far * w * local), what }
}

fn spans(b: &Body<f64>) -> (usize, usize) {
    let (mut most, mut all) = (0, 0);
    for (_, e) in b.edges() {
        let Some(c) = b.get_curve_geom(e.curve).and_then(|g| g.certified()) else { continue };
        let n = match &**c.stored_carrier() {
            geom::Curve3::Periodic(p) => p.base_opening().knot_values().breakpoints().count() - 1,
            geom::Curve3::Nurbs(n) => n.knot_values().breakpoints().count() - 1,
            _ => 0,
        };
        most = most.max(n);
        all += n;
    }
    (most, all)
}

fn show(r: Result<Result<BooleanResult<f64>, BooleanError>, String>, tol: Tol) -> String {
    match r {
        Err(p) => format!("PANIC {}", p.replace('\n', " ").chars().take(200).collect::<String>()),
        Ok(Err(e)) => format!("ERR {}", format!("{e:?}").replace('\n', " ").chars().take(220).collect::<String>()),
        Ok(Ok(r)) => match r.body() {
            None => "EMPTY".into(),
            Some(bb) => {
                let b: &Body<f64> = &bb.body;
                let (m, a) = spans(b);
                let mut s = format!("OK f={} e={} v={} spans={m}/{a}", b.faces().count(), b.edges().count(), b.vertices().count());
                {
                    let g = bb.body.geometric();
                    let (mut un, mut all) = (0, 0);
                    for (k, _) in b.edges() { all += 1; un += usize::from(g.facts().class(k).is_none()); }
                    s += &format!(" unmarked={un}/{all}");
                    if let Err(e) = topo::validate_geometric(b, tol) { s += &format!(" T3BAD {}", format!("{e:?}").chars().take(200).collect::<String>()); }
                }
                if std::env::var("MESH").is_ok() {
                    let r = caught(|| topo::validate_pseudomanifold(b, bb.contacts(), tol).is_ok());
                    s += &format!(" t3p={r:?}");
                }
                if std::env::var("NOVOL").is_ok() { return s; }
                let len = topo::test_support::pinned_len(tol);
                for k in [1., 16., 256.] {
                    let t = Instant::now();
                    let q = topo::test_support::resolution((len / k).max(tol.eps()));
                    match topo::mass_properties(&bb.body, tol, q) {
                        Ok(m) => s += &format!(" | {} {:.15} {:.2e} A={:.6} t={:.2}", m.stop.word(), m.enclosure.volume, m.enclosure.volume_pad, m.enclosure.surface_area, t.elapsed().as_secs_f64()),
                        Err(e) => s += &format!(" | MERR {}", format!("{e:?}").chars().take(80).collect::<String>()),
                    }
                }
                s
            }
        },
    }
}

fn caught<T>(f: impl FnOnce() -> T) -> Result<T, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).map_err(|e| {
        e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default()
    })
}

mod refvol;

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let tol = Tol::witness();
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args[0] == "named" {
        return named(&args[1..], tol);
    }
    if args[0] == "fam" {
        // fam <kind a> <kind b> <regime> <first> <n> <op>
        let n = |i: usize| args[i].parse::<u64>().unwrap();
        for k in n(4)..n(4) + n(5) {
            run(&format!("{k}"), &pose_of(k, Some([n(1), n(2), n(3)])), args.get(6).map(String::as_str), tol);
        }
        return;
    }
    if args[0] == "spin" {
        // spin <seed|rod|...> <first> <n> <op>: one pose, each operand turned about its own axis
        let n = |i: usize| args[i].parse::<u64>().unwrap();
        for k in n(2)..n(2) + n(3) {
            let mut g = Rng(k.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x55AA);
            JSEED.store(k, std::sync::atomic::Ordering::Relaxed);
            let mut p = args[1].parse::<u64>().map_or_else(|_| named_pose(&args[1]), pose);
            let spin = |k: Kind, a: f64| match k {
                Kind::Barrel | Kind::Twist | Kind::LoftCyl => Affine3::translation(Vec3::new(0., 0., 0.)),
                _ => Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), a),
            };
            p.a.1 = p.a.1 * spin(p.a.0, g.u(0., 6.28));
            p.b.1 = p.b.1 * spin(p.b.0, g.u(0., 6.28));
            run(&format!("{}/{k}", args[1]), &p, args.get(4).map(String::as_str), tol);
        }
        return;
    }
    let seed: u64 = args[0].parse().unwrap();
    let p = pose(seed);
    run(&format!("{seed}"), &p, args.get(1).map(String::as_str), tol);
}

fn run(id: &str, p: &Pose, only: Option<&str>, tol: Tol) {
    let out = std::io::stdout();
    let ops = [("U", BooleanOp::Union), ("I", BooleanOp::Intersect), ("AB", BooleanOp::Subtract), ("BA", BooleanOp::Subtract)];
    let got = caught(|| (finish(p.a.0, &p.a.1, tol), finish(p.b.0, &p.b.1, tol)));
    let Ok((a, b)) = got else {
        println!("{id} {:?} {:?} {} OPERAND {:?}", p.a.0, p.b.0, p.what, got.err());
        return;
    };
    for (w, op) in ops {
        if only.is_some_and(|o| o != w && o != "ref") { continue; }
        if only == Some("ref") { break; }
        let (x, y) = if w == "BA" { (&b, &a) } else { (&a, &b) };
        let t = Instant::now();
        let r = caught(|| match op {
            BooleanOp::Union => topo::union(x, y, tol),
            BooleanOp::Intersect => topo::intersect(x, y, tol),
            _ => topo::subtract(x, y, tol),
        });
        let s = t.elapsed().as_secs_f64();
        let line = show(r, tol);
        println!("{id}\t{w}\t{:?} {:?} {}\t{s:.2}\t{line}", p.a.0, p.b.0, p.what);
        let _ = out.lock().flush();
    }
    if only == Some("ref") {
        let [va, vb, vi] = refvol::parts(p);
        println!("{id}\tREF\tA={va:.12} B={vb:.12} I={vi:.12} U={:.12} AB={:.12} BA={:.12}", va + vb - vi, va - vi, vb - vi);
    }
}

fn named(args: &[String], tol: Tol) {
    run(&args[0], &named_pose(&args[0]), args.get(1).map(String::as_str), tol);
}

fn named_pose(name: &str) -> Pose {
    let t = Affine3::translation;
    let o = Affine3::translation(Vec3::new(0., 0., 0.));
    let rz = |a| Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), a);
    let q = std::f64::consts::FRAC_PI_2;
    let k = Kind::Cone(1.0, 2.0);
    let ry = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), q);
    match name {
        "conecone" => Pose { a: (k, ry), b: (k, t(Vec3::new(2.3, 0.8, 0.)) * rz(q) * ry), what: "conecone".into() },
        "rod" => Pose { a: (Kind::Ball(1.0), o), b: (Kind::Cyl(0.4, 2.0), t(Vec3::new(0.2, 0., 0.1))), what: "rod".into() },
        "barreltorus" => Pose { a: (Kind::Barrel, o), b: (Kind::Torus(0.5, 0.15), t(Vec3::new(1.25, 0.1, 0.5))), what: "barreltorus".into() },
        w => panic!("{w}"),
    }
}
