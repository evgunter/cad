use geom_core::{Sym, SymBudget, ParamSymbol, Decide, Point3, RigidMotion, Tol, UnitVec3, Vec3, Interval, Real};
use topo::{Body, FinishedBody};
use topo::test_support::*;

thread_local!{ static HALF: std::cell::Cell<Option<f64>> = const { std::cell::Cell::new(None) };  static LINES: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) }; }
struct R(u64);
impl R {
    fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() }
    fn lg(&mut self, a: f64, b: f64) -> f64 { 10f64.powf(self.r(a, b)) }
    fn pick<T: Copy>(&mut self, v: &[T]) -> T { v[(self.u() * v.len() as f64) as usize % v.len()] }
    fn dir(&mut self) -> Vec3<f64> {
        loop {
            let v = Vec3::new(self.r(-1., 1.), self.r(-1., 1.), self.r(-1., 1.));
            if v.norm() > 0.2 && v.norm() < 1.0 { return v.normalize(); }
        }
    }
}
fn norm_msg(s: String) -> String {
    let mut out = String::new();
    let mut last = false;
    for c in s.chars() {
        let d = c.is_ascii_digit() || (last && (c == '.' || c == 'e' || c == '-'));
        if d { if !last { out.push('#') } } else { out.push(if c == '\n' { ' ' } else { c }) }
        last = d;
    }
    out.chars().take(620).collect()
}
trait Go: Decide + topo::AtRestPolicy + geom_core::Bounds {}
impl<T: Decide + topo::AtRestPolicy + geom_core::Bounds> Go for T {}

fn counts<T: Real>(b: &Body<T>) -> String {
    format!("F{} E{} V{}", b.faces().count(), b.edges().count(), b.vertices().count())
}
/// the greatest distance of any straight edge's line, at its ends, from its vertices, and of its
/// direction from the cross of its two faces' normals (reported at f64 only)
fn catch<R>(f: impl FnOnce() -> R) -> Result<R, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).map_err(|e| {
        let m = e.downcast_ref::<String>().cloned().or(e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
        format!("PANIC {}", norm_msg(m))
    })
}
struct Out<'a> { tag: String, scalar: &'a str }
impl Out<'_> { fn p(&self, stage: &str, what: &str) { LINES.with(|l| l.borrow_mut().push(format!("{stage} | {what}"))); } }

trait Meas: Go + topo::AtRestPolicy<Finished = topo::AtRestBody<Self>> { fn vol(b: &Body<Self>) -> String; fn par(_k: u64, _h: f64) -> Self { geom_core::test_support::fixture::<Self>(0.0) } }
impl Meas for Sym<Interval> { fn vol(_: &Body<Self>) -> String { String::new() } fn par(k: u64, h: f64) -> Self { Sym::param_over(ParamSymbol::new(k + 0xe7), Interval::from_bounds(-h, h), -h, h) } }
impl Meas for f64 {
    fn vol(b: &Body<f64>) -> String {
        match catch(|| topo::mass_properties(&finished("m", b.clone(), Tol::witness()), Tol::witness(), pinned_resolution(Tol::witness())).ok().and_then(|m| m.met().ok()).map(|m| m.volume)) {
            Ok(Some(v)) => format!("vol {:.6e}", v),
            Ok(None) => "vol none".into(),
            Err(e) => e,
        }
    }
}
impl Meas for Interval { fn vol(_: &Body<Interval>) -> String { String::new() } }

fn show<T: Meas, E: core::fmt::Display>(o: &Out, stage: &str, r: Result<Result<Option<Body<T>>, E>, String>) -> Option<Body<T>> {
    match r {
        Ok(Ok(Some(b))) => { o.p(stage, &format!("ok {} {}", counts(&b), T::vol(&b))); Some(b) }
        Ok(Ok(None)) => { o.p(stage, "ok empty"); None }
        Ok(Err(e)) => { o.p(stage, &format!("ERR {}", norm_msg(e.to_string()))); None }
        Err(p) => { o.p(stage, &p); None }
    }
}

struct Box3 { o: Vec3<f64>, e: [Vec3<f64>; 3], jit: [[f64; 3]; 8] }
fn bx<T: Meas>(b: &Box3) -> Body<T> {
    let f = |x: f64| geom_core::test_support::fixture::<T>(x);
    mapped_cube::<T>(|u, v, w| {
        let i = (u as usize) + 2 * (v as usize) + 4 * (w as usize);
        let j = Vec3::new(b.jit[i][0], b.jit[i][1], b.jit[i][2]);
        let p = Point3::origin() + b.o + b.e[0] * u + b.e[1] * v + b.e[2] * w + j;
        Point3::new(f(p.x), f(p.y), f(p.z))
    }, Tol::witness())
}
fn run<T: Meas>(o: &Out, seed: u64, fam: &str) {
    let tol = Tol::witness();
    let eps = tol.eps();
    let mut r = R(seed.wrapping_mul(7919) ^ 0x55);
    let f = |x: f64| geom_core::test_support::fixture::<T>(x);
    let far = r.pick(&[0.0, 0.0, 1.0, 30.0, 300.0]);
    let off = r.dir() * far;
    let axis = r.dir();
    let ang = r.pick(&[0.0, 0.3, 1.0, 2.2]);
    let rot = RigidMotion::rotation(UnitVec3::new(axis, "x", geom_core::Band::linear(tol).unwrap()).unwrap(), ang).unwrap();
    let rv = |v: Vec3<f64>| rot.transform_vec(v);
    let len = |r: &mut R| r.pick(&[0, 1, 2]).pipe(|k| match k { 0 => r.lg(-7.5, -5.0), 1 => r.lg(-4.0, -1.0), _ => r.lg(-1.0, 2.0) });
    let l = [len(&mut r), len(&mut r), len(&mut r)];
    let jamp = r.pick(&[0.0, 0.0, 0.3, 0.9]) * eps;
    let mut jit = [[0.0; 3]; 8];
    for c in jit.iter_mut().flatten() { *c = r.r(-1.0, 1.0) * jamp / 2.0; }
    let theta = r.pick(&[0, 1, 2]).pipe(|k| match k { 0 => r.lg(-9.0, -5.0), 1 => r.lg(-5.0, -1.5), _ => r.r(0.03, 1.57) });
    // the body: a box, one wall leaned
    let lean = r.pick(&[0.0, 0.0, 0.4]);
    let e = [rv(Vec3::new(l[0], 0.0, 0.0)), rv(Vec3::new(lean * l[1], l[1], 0.0)), rv(Vec3::new(0.0, 0.0, l[2]))];
    let a3 = Box3 { o: off, e, jit };
    let (l, jit, theta) = if (fam == "gsplit" || fam == "hw") { ([r.lg(-3.0, 0.5), r.lg(-3.0, 0.5), 1.0], [[0.0; 3]; 8], r.lg(-4.0, 0.1)) } else { (l, jit, theta) };
    let e = [rv(Vec3::new(l[0], 0.0, 0.0)), rv(Vec3::new(lean * l[1], l[1], 0.0)), rv(Vec3::new(0.0, 0.0, l[2]))];
    let nice = fam == "nice";
    let rv = |v: Vec3<f64>| if nice { v } else { rv(v) };
    let off = if nice { Vec3::new(0.0, 0.0, 0.0) } else { off };
    let e = if nice { [Vec3::new(r.pick(&[0.01, 0.05, 0.5, 1.0, 2.0]), 0.0, 0.0), Vec3::new(r.pick(&[0.0, 0.25]), r.pick(&[0.01, 0.1, 0.5, 1.0, 3.0]), 0.0), Vec3::new(0.0, 0.0, 1.0)] } else { e };
    let (l, jit, theta) = if nice { ([e[0].x, e[1].y, 1.0], [[0.0; 3]; 8], r.pick(&[0.005, 0.02, 0.1, 0.3, 0.5, 0.7])) } else { (l, jit, theta) };
    let a3 = Box3 { o: off, e, jit };
    // the cut: through a point of the body, its normal turned `theta` from the z-face's about a direction
    let phi = r.pick(&[0.0, 1.5707963267948966, 0.7, 2.0]);
    let n0 = Vec3::new(theta.sin() * f64::cos(phi), theta.sin() * f64::sin(phi), theta.cos());
    let n = if nice { Vec3::new(theta, r.pick(&[0.0, 0.25, -0.1]), 1.0) } else { rv(n0) };
    let pick = |r: &mut R| r.pick(&[0.0, 0.5, 0.31, 1.0, 0.77]);
    let (pa, pb, pc) = (pick(&mut r), pick(&mut r), r.pick(&[0.5, 0.0, 1.0, 0.25]));
    let (pa, pb, pc) = if (fam == "gsplit" || fam == "hw") || nice { (0.31, 0.43, 0.5) } else { (pa, pb, pc) };
    let nudge = r.pick(&[0.0, 0.0, 0.4, 0.8, -0.6]) * eps;
    let through = Point3::origin() + off + e[0] * pa + e[1] * pb + e[2] * pc + n * (if nice { 0.0 } else { nudge });
    let a = match catch(|| finished("a", bx::<T>(&a3), tol)) { Ok(a) => a, Err(_) => { o.p("fixture", "none"); return; } };
    o.p("par", &format!("e {:?} {:?} half {:.1e} l {:.1e} {:.1e} {:.1e} theta {theta:.2e} phi {phi:.2} at {pa} {pb} {pc} nudge/eps {:.1} jitter/eps {:.1} far {far} ang {ang} lean {lean}", e[0], e[1], 0.0, l[0], l[1], l[2], nudge / eps, jamp / eps));
    let half = r.lg(-8.0, -3.0) * l[2].min(1.0);
    let half = HALF.with(|h| h.get()).unwrap_or(half);
    o.p("half", &format!("{half:.1e}"));
    let turns = r.pick(&[false, false, true]);
    let turns = match std::env::var("TURNS").as_deref() { Ok("0") => false, Ok("1") => true, _ => turns };
    o.p("turns", &format!("{turns}"));
    let t = T::par(0, half);
    let m = rv(Vec3::new(1.0, 0.0, 0.0));
    let sp = |p: Point3<f64>, n: Vec3<f64>| {
        let (v, w) = (Vec3::new(f(n.x), f(n.y), f(n.z)), Vec3::new(f(m.x), f(m.y), f(m.z)));
        if turns { split_plane::<T>(Point3::new(f(p.x), f(p.y), f(p.z)), v + w * (t / f(l[2].max(1.0))), tol) }
        else { split_plane::<T>(Point3::new(f(p.x), f(p.y), f(p.z)) + v * t, v, tol) }
    };
    let _ = &sp;
    match fam {
        "hw" => { match catch(|| topo::split(&a, &sp(through, n), tol)) { Ok(Ok(_)) => o.p("first", "ok"), Ok(Err(e)) => o.p("first", &format!("ERR {}", norm_msg(e.to_string()))), Err(p) => o.p("first", &p) } }
        "split" | "gsplit" | "nice" => {
            let got = catch(|| topo::split(&a, &sp(through, n), tol));
            let s = match got {
                Ok(Ok(s)) => s,
                Ok(Err(e)) => { o.p("split", &format!("ERR {}", norm_msg(e.to_string()))); return; }
                Err(p) => { o.p("split", &p); return; }
            };
            let mut parts = vec![];
            for (w, side) in [("above", &s.above), ("below", &s.below)] {
                match side.body() {
                    Some(b) => { let b: &Body<T> = b; o.p(w, &format!("{} {}", counts(b), T::vol(b))); parts.push(b.clone()); }
                    None => o.p(w, "empty"),
                }
            }
            if parts.len() == 2 {
                let fin: Vec<_> = parts.iter().map(|b| finished("p", b.clone(), tol)).collect();
                show::<T, _>(o, "reunion", catch(|| topo::union(&fin[0], &fin[1], tol).map(|b| b.body().map(|b| { let b: &Body<T> = &b.body; b.clone() }))));
                show::<T, _>(o, "meet", catch(|| topo::intersect(&fin[0], &fin[1], tol).map(|b| b.body().map(|b| { let b: &Body<T> = &b.body; b.clone() }))));
                // split again, by a plane across
                let m = rv(Vec3::new(1.0, 0.13, 0.05)).normalize();
                let mid = Point3::origin() + off + e[0] * 0.43 + e[1] * 0.5 + e[2] * 0.5;
                for p in &fin {
                    match catch(|| topo::split(p, &sp(mid, m), tol)) {
                        Ok(Ok(s)) => { let c = |x: &topo::SplitPart<T>| x.body().map(|b| { let b: &Body<T> = b; format!("{} {}", counts(b), T::vol(b)) }).unwrap_or("empty".into()); o.p("again", &format!("{} / {}", c(&s.above), c(&s.below))) }
                        Ok(Err(e)) => o.p("again", &format!("ERR {}", norm_msg(e.to_string()))),
                        Err(p) => o.p("again", &p),
                    }
                }
            }
        }
        "bool" => {
            // B: a box whose z-face is the cut plane
            let t1 = (n.cross(e[0])).normalize();
            let t2 = n.cross(t1);
            let (q, k) = (r.pick(&[0.0, 0.0, 1.0]), r.lg(-0.5, 0.5));
            let reach = l[0].max(l[1]).max(l[2]) * 1.7;
            let w = r.pick(&[reach, reach, l[0] * 0.6, l[1] * 0.4]);
            let b3 = Box3 { o: (through - Point3::origin()) - t1 * (w * 0.5) - t2 * (w * k * 0.5), e: [t1 * w, t2 * (w * k), n * (reach * (0.3 + q))], jit: jit.map(|j| [j[1], j[2], j[0]]) };
            let b = match catch(|| finished("b", bx::<T>(&b3), tol)) { Ok(b) => b, Err(_) => { o.p("fixture b", "none"); return; } };
            let took = |r: topo::BooleanResult<T>| r.body().map(|b| { let b: &Body<T> = &b.body; b.clone() });
            let u = show::<T, _>(o, "union", catch(|| topo::union(&a, &b, tol).map(took)));
            let i = show::<T, _>(o, "intersect", catch(|| topo::intersect(&a, &b, tol).map(took)));
            let d = show::<T, _>(o, "subtract", catch(|| topo::subtract(&a, &b, tol).map(took)));
            show::<T, _>(o, "swapped", catch(|| topo::subtract(&b, &a, tol).map(took)));
            if let (Some(i), Some(d)) = (i, d) {
                let (i, d) = (finished("i", i, tol), finished("d", d, tol));
                show::<T, _>(o, "rejoin", catch(|| topo::union(&i, &d, tol).map(took)));
                for p in [&i, &d] {
                    match catch(|| topo::split(p, &sp(Point3::origin() + off + e[0] * 0.43 + e[1] * 0.5 + e[2] * 0.5, rv(Vec3::new(1.0, 0.13, 0.05)).normalize()), tol)) {
                        Ok(Ok(s)) => { let c = |x: &topo::SplitPart<T>| x.body().map(|b| { let b: &Body<T> = b; format!("{} {}", counts(b), T::vol(b)) }).unwrap_or("empty".into()); o.p("again", &format!("{} / {}", c(&s.above), c(&s.below))) }
                        Ok(Err(e)) => o.p("again", &format!("ERR {}", norm_msg(e.to_string()))),
                        Err(p) => o.p("again", &p),
                    }
                }
            }
            let _ = u;
        }
        _ => {
            // the drum: radius and height; plane near-parallel to its axis
            let (rad, h) = (r.lg(-3.0, 1.5), r.lg(-6.0, 1.5));
            let tilt = r.pick(&[0.0, 0.3, 0.9, 1.5, 4.0]) * eps / h;
            let tilt = if tilt > 0.5 { 0.0 } else { tilt };
            let d = r.pick(&[0, 1, 2]).pipe(|k| match k { 0 => rad * r.r(-0.95, 0.95), 1 => rad * (1.0 - r.lg(-7.0, -2.0)), _ => 0.0 });
            let ph = r.r(0.0, 6.28);
            let (c, s) = (f64::cos(ph), f64::sin(ph));
            let nn = rv(Vec3::new(c, s, tilt).normalize());
            let drum = catch(|| {
                let b = seamless_drum::<T>(rad, h, tol);
                let col = |v: Vec3<f64>| Vec3::new(f(v.x), f(v.y), f(v.z));
                let _ = col;
                b
            });
            let Ok(drum) = drum else { o.p("fixture", "none"); return };
            let ax = Vec3::new(f(axis.x), f(axis.y), f(axis.z));
            let moved = catch(|| {
                let band = geom_core::Band::linear(tol).unwrap();
                let turn = RigidMotion::rotation(UnitVec3::new(ax, "x", band).unwrap(), f(ang)).unwrap();
                let b = topo::transform_rigid(&drum, &turn).unwrap();
                topo::transform_rigid(&b, &RigidMotion::translation(Vec3::new(f(off.x), f(off.y), f(off.z))).unwrap()).unwrap()
            });
            let Ok(b) = moved else { o.p("fixture", "none"); return };
            let Ok(b) = catch(|| finished("drum", b, tol)) else { o.p("fixture", "none"); return };
            let p = Point3::origin() + off + rv(Vec3::new(c * d, s * d, h * 0.5));
            let sidepart = |x: &topo::SplitPart<T>| x.body().map(|b| { let b: &Body<T> = b; b.clone() });
            match catch(|| topo::split(&b, &sp(p, nn), tol)) {
                Ok(Ok(s)) => {
                    let ps: Vec<_> = [&s.above, &s.below].into_iter().filter_map(sidepart).collect();
                    for q in &ps { o.p("half", &format!("{} {}", counts(q), T::vol(q))); }
                    if let [x, y] = &ps[..] {
                        let (x, y) = (finished("x", x.clone(), tol), finished("y", y.clone(), tol));
                        show::<T, _>(o, "reunion", catch(|| topo::union(&x, &y, tol).map(|b| b.body().map(|b| { let b: &Body<T> = &b.body; b.clone() }))));
                    }
                }
                Ok(Err(e)) => o.p("split", &format!("ERR {}", norm_msg(e.to_string()))),
                Err(p) => o.p("split", &p),
            }
            // a slab, whose face is the plane, against the drum
            let u = rv(Vec3::new(-s, c, 0.0));
            let z = nn.cross(u).normalize();
            let big = 3.0 * rad.max(h);
            let zlen = r.pick(&[big, big, h * 0.6]);
            let b3 = Box3 { o: (p - Point3::origin()) - u * (big * 0.5) - z * (zlen * 0.5), e: [u * big, z * zlen, nn * -big], jit: [[0.0; 3]; 8] };
            let Ok(slab) = catch(|| finished("slab", bx::<T>(&b3), tol)) else { o.p("fixture b", "none"); return };
            let took = |r: topo::BooleanResult<T>| r.body().map(|b| { let b: &Body<T> = &b.body; b.clone() });
            show::<T, _>(o, "union", catch(|| topo::union(&b, &slab, tol).map(took)));
            show::<T, _>(o, "intersect", catch(|| topo::intersect(&b, &slab, tol).map(took)));
            show::<T, _>(o, "subtract", catch(|| topo::subtract(&slab, &b, tol).map(took)));
        }
    }
}
fn step<T: Meas>(o: &Out, seed: u64, fam: &str) {
    let tol = Tol::witness();
    let eps = tol.eps();
    let mut r = R(seed.wrapping_mul(104729) ^ 0x77);
    let f = |x: f64| geom_core::test_support::fixture::<T>(x);
    let profs: [&[(f64, f64)]; 7] = [
        &[(0.,0.),(2.,0.),(2.,1.),(1.,1.),(1.,2.),(0.,2.)],
        &[(0.,0.),(3.,0.),(3.,1.),(2.,1.),(2.,2.),(1.,2.),(1.,1.),(0.,1.)],
        &[(0.,0.),(3.,0.),(3.,2.),(2.,2.),(2.,1.),(1.,1.),(1.,2.),(0.,2.)],
        &[(0.,0.),(5.,0.),(5.,2.),(4.,2.),(4.,1.),(3.,1.),(3.,2.),(2.,2.),(2.,1.),(1.,1.),(1.,2.),(0.,2.)],
        &[(0.,0.),(4.,0.),(4.,1.),(3.,1.),(3.,0.5),(2.,0.5),(2.,1.),(1.,1.),(1.,2.),(0.,2.)],
        &[(0.,0.),(3.,0.),(3.,1.),(2.,1.),(1.5,2.),(1.,1.),(0.,1.)],
        &[(0.,0.),(3.,0.),(3.,3.),(0.,3.),(0.,2.),(1.,1.5),(0.,1.)],
    ];
    let prof = profs[(r.u() * 7.0) as usize % 7];
    let sc = [r.pick(&[1.0, 1.0, 1e-3, 30.0, 1e-5]), r.pick(&[1.0, 1.0, 1e-3, 1e-5]), r.pick(&[1.0, 1.0, 1e-3, 20.0])];
    let far = r.dir() * r.pick(&[0.0, 0.0, 1.0, 300.0]);
    let axis = r.dir();
    let ang = r.pick(&[0.0, 0.0, 0.3, 2.2]);
    let rot = RigidMotion::rotation(UnitVec3::new(axis, "x", geom_core::Band::linear(tol).unwrap()).unwrap(), ang).unwrap();
    let at = |x: f64, y: f64, z: f64| Point3::origin() + far + rot.transform_vec(Vec3::new(x * sc[0], y * sc[1], z * sc[2]));
    let a = catch(|| {
        let mut b = Body::<T>::new();
        prism_ops(&mut b, prof, (0.0, 1.0), |x, y, z| { let p = at(x, y, z); Point3::new(f(p.x), f(p.y), f(p.z)) }, FaceGeometry::Certified, tol);
        describe_as_intersections(&mut b, tol);
        finished("a", b, tol)
    });
    let Ok(a) = a else { o.p("fixture", "none"); return };
    let lev = r.pick(&[1.0, 1.0, 1.0, 0.5, 2.0]);
    let th = r.pick(&[0.0, 0.0, 0.0, 0.3, 0.8]) * eps / (3.0 * sc[0]).max(sc[2]);
    let nudge = r.pick(&[0.0, 0.0, 0.0, 0.5, -0.5]) * eps;
    let phi = r.r(0.0, 6.28);
    let sg = r.pick(&[1.0, -1.0]);
    let n = rot.transform_vec(Vec3::new(th * f64::cos(phi), 1.0, th * f64::sin(phi)).normalize() * sg);
    let p = at(1.0, lev, 0.5) + n * nudge;
    let sp = |p: Point3<f64>, n: Vec3<f64>| split_plane::<T>(Point3::new(f(p.x), f(p.y), f(p.z)), Vec3::new(f(n.x), f(n.y), f(n.z)), tol);
    o.p("par", &format!("prof{} scale {sc:?} far {:.1?} ang {ang} tilt/eps {:.3?} nudge/eps {:.2} level {lev}", prof.len(), far.norm(), th / eps, nudge / eps));
    if fam == "step" {
        match catch(|| topo::split(&a, &sp(p, n), tol)) {
            Ok(Ok(s)) => {
                let ps: Vec<_> = [&s.above, &s.below].into_iter().filter_map(|x| x.body().map(|b| { let b: &Body<T> = b; b.clone() })).collect();
                for q in &ps { o.p("half", &format!("{} {}", counts(q), T::vol(q))); }
                if let [x, y] = &ps[..] {
                    let (x, y) = (finished("x", x.clone(), tol), finished("y", y.clone(), tol));
                    show::<T, _>(o, "reunion", catch(|| topo::union(&x, &y, tol).map(|b| b.body().map(|b| { let b: &Body<T> = &b.body; b.clone() }))));
                }
            }
            Ok(Err(e)) => o.p("split", &format!("ERR {}", norm_msg(e.to_string()))),
            Err(p) => o.p("split", &p),
        }
    } else {
        let t1 = rot.transform_vec(Vec3::new(1.0, 0.0, 0.0));
        let t1 = (t1 - n * n.dot(t1)).normalize();
        let t2 = n.cross(t1);
        let w1 = sc[0] * r.pick(&[0.7, 1.3, 8.0, 1.0]);
        let w2 = sc[2] * r.pick(&[0.5, 1.0, 3.0]);
        let b3 = Box3 { o: (p - Point3::origin()) - t1 * (w1 * r.pick(&[0.5, 0.0, 1.0])) - t2 * (w2 * 0.5), e: [t1 * w1, t2 * w2, n * (sc[1] * r.pick(&[0.6, 1.0, 5.0]))], jit: [[0.0; 3]; 8] };
        let Ok(b) = catch(|| finished("b", bx::<T>(&b3), tol)) else { o.p("fixture b", "none"); return };
        let took = |r: topo::BooleanResult<T>| r.body().map(|b| { let b: &Body<T> = &b.body; b.clone() });
        show::<T, _>(o, "union", catch(|| topo::union(&a, &b, tol).map(took)));
        show::<T, _>(o, "intersect", catch(|| topo::intersect(&a, &b, tol).map(took)));
        show::<T, _>(o, "subtract", catch(|| topo::subtract(&a, &b, tol).map(took)));
        show::<T, _>(o, "swapped", catch(|| topo::subtract(&b, &a, tol).map(took)));
    }
}
trait Pipe: Sized { fn pipe<R>(self, f: impl FnOnce(Self) -> R) -> R { f(self) } }
impl<T> Pipe for T {}

fn go(o: &Out, scalar: &str, fam: &str, seed: u64, mode: u8) -> (Vec<String>, Vec<String>) {
    geom_brep::lab::MODE.with(|m| m.set(mode));
    let _ = geom_brep::lab::take();
    let r = catch(|| match (scalar, matches!(fam, "step" | "flush")) {
        ("f64", true) => step::<f64>(o, seed, fam), ("int", true) => step::<Interval>(o, seed, fam),
        ("sym", _) => geom_core::sym::with_session_retry(SymBudget { max_terms: 4096, max_degree: 128 }, geom_core::SymRules::shipped(), geom_core::SymRetry::kept_atom(), || run::<Sym<Interval>>(o, seed, fam)).0,
        ("f64", _) => run::<f64>(o, seed, fam), _ => run::<Interval>(o, seed, fam) });
    if let Err(e) = r { o.p("harness", &e); }
    (LINES.with(|l| core::mem::take(&mut *l.borrow_mut())), geom_brep::lab::take())
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let a: Vec<String> = std::env::args().collect();
    let (from, to) = (a[3].parse::<u64>().unwrap(), a[4].parse::<u64>().unwrap());
    let verbose = a.len() > 5;
    let start = std::time::Instant::now();
    let hs: Vec<_> = (0..4).map(|k| { let a = a.clone(); std::thread::Builder::new().stack_size(64 << 20).spawn(move || {
        let mut tl = [[0usize; 2]; 3];
        let (mut n, mut ok, mut minted, mut esc, mut kept, mut fell, mut diff) = (0, 0, 0, 0, 0, 0, 0);
        for seed in (from..to).filter(|s| s % 4 == k) {
            if start.elapsed().as_secs() > 45 { break; }
            let o = Out { tag: String::new(), scalar: &a[1] };
            if a[2] == "hw" {
                let widest = |mode: u8| { let mut k = 0i32; let mut why = String::new(); while k < 26 { HALF.with(|c| c.set(Some(1e-3 * 0.5f64.powi(k)))); let (v, _) = go(&o, &a[1], "hw", seed, mode); match v.iter().find(|l| l.starts_with("first")) { Some(l) if l.contains("ok") => break, Some(l) => why = l.chars().take(170).collect(), None => return (99, String::new()) } k += 1; } (k, why) };
                let (h, b) = (widest(0), widest(1));
                if h.0 < 99 { let par = go(&o, &a[1], "hw", seed, 1).0; let par = par.iter().filter(|l| l.starts_with("par") || l.starts_with("turns")).cloned().collect::<Vec<_>>().join(" "); println!("hw {seed} head 2^-{} chords 2^-{} ratio {} | head's limit {} | chords' {} | {par}", h.0, b.0, 2f64.powi(h.0 - b.0), h.1, b.1); }
                continue;
            }
            let (h, log) = go(&o, &a[1], &a[2], seed, 0);
            let (b, _) = go(&o, &a[1], &a[2], seed, 1);
            n += 1;
            let done = |v: &Vec<String>, st: &str| v.iter().any(|l| l.starts_with(st)) && !v.iter().any(|l| l.starts_with(st) && l.contains("ERR"));
            for (i, st) in ["split", "again", "reunion"].iter().enumerate() {
                let (x, y) = if i == 0 { (!h.iter().any(|l| l.starts_with("split")), !b.iter().any(|l| l.starts_with("split"))) } else { (done(&h, st), done(&b, st)) };
                if x != y { let k = usize::from(x); tl[i][k] += 1; }
            }
            ok += usize::from(b.iter().any(|l| !l.contains("ERR") && !l.contains("PANIC") && !l.contains("fixture")));
            for l in &log {
                if l.starts_with("sine") { minted += 1; }
                if l.starts_with("ESC") { esc += 1; }
                if l.starts_with("ok turn-from-offered 0.0") || l.contains("offered 0.0 ") { kept += 1 } else if l.starts_with("ok") { fell += 1 }
            }
            let strip = |v: &Vec<String>| v.iter().map(|l| l.split(' ').filter(|w| !w.contains('e') || w.parse::<f64>().is_err()).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>();
            let vols = |v: &Vec<String>| v.iter().flat_map(|l| l.split(' ').filter_map(|w| if w.contains('e') { w.parse::<f64>().ok() } else { None }).collect::<Vec<_>>()).collect::<Vec<f64>>();
            let far = vols(&h).iter().zip(vols(&b)).any(|(x, y)| (x - y).abs() > 2e-2 * x.abs().max(y.abs()));
            let bad = strip(&h) != strip(&b) || far;
            if bad || verbose {
                diff += usize::from(bad);
                let mut out = format!("{} {} {seed} {}\n", a[1], a[2], if bad { "DIFF" } else { "same" });
                for i in 0..h.len().max(b.len()) {
                    let (x, y) = (h.get(i), b.get(i));
                    if i == 0 || x != y { out += &format!("   head {}\n   base {}\n", x.map_or("-", |s| s), y.map_or("-", |s| s)); }
                    else if verbose { out += &format!("   both {}\n", x.unwrap()); }
                }
                for l in log.iter().filter(|l| verbose || l.contains("ESC")).take(40) { out += &format!("      {l}\n"); }
                print!("{out}");
            }
        }
        println!("SUMMARY {} {} thread {k}: ran {n} built-something {ok} planes-minted {minted} kept {kept} fell {fell} escalated {esc} DIFF {diff} lost/gained split {:?} again {:?} reunion {:?}", a[1], a[2], tl[0], tl[1], tl[2]);
    }).unwrap() }).collect();
    for h in hs { let _ = h.join(); }
}
