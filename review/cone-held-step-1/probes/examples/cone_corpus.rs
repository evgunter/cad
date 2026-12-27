//! Reviewer's corpus: one line for each case, a hash of everything it built.
#![allow(clippy::all, clippy::pedantic, clippy::restriction, unreachable_pub, missing_docs)]
use geom_core::{Angle, Interval, Point2, Point3, Real as _, Tol, UnitVec3, Vec3, WorkAllowance};
use std::io::Write as _;
use std::panic::{AssertUnwindSafe, catch_unwind};
use sweep::Revolution;
use sweep::test_support::{brick, corners, finished, prism, try_revolved_about_y_at};
use topo::{AtRestBody, Body, BooleanOp, BooleanResult, FaceKey};

fn h(s: &str) -> u64 {
    let mut x = 0xcbf29ce484222325u64;
    for b in s.bytes() { x = (x ^ u64::from(b)).wrapping_mul(0x100000001b3); }
    x
}
thread_local! { static SUM: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) }; }
fn sum(x: String) { SUM.with(|s| s.borrow_mut().push_str(&x)); }
fn vol(b: &B) { match topo::mass_properties(b, tol(), topo::test_support::pinned_resolution(tol())) { Ok(p) => sum(format!("V{:.7e};", p.enclosure.volume)), Err(e) => sum(format!("Verr({});", format!("{e:?}").chars().take(60).collect::<String>())) } }
struct Out { only: Option<String>, dir: Option<String>, ok: usize, err: usize, pan: usize, skip: Option<String> }
impl Out {
    fn case(&mut self, name: &str, f: impl FnOnce() -> Result<String, String>) {
        if let Some(o) = &self.only { if !name.contains(o.as_str()) { return; } }
        if let Some(o) = &self.skip { if o.split(',').any(|o| name.contains(o)) { return; } }
        SUM.with(|s| s.borrow_mut().clear());
        let t = std::time::Instant::now();
        let r = catch_unwind(AssertUnwindSafe(f));
        let (tag, text) = match r {
            Ok(Ok(s)) => { self.ok += 1; ("OK", s) }
            Ok(Err(s)) => { self.err += 1; ("ERR", s) }
            Err(p) => { self.pan += 1; ("PANIC", p.downcast_ref::<String>().cloned().or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default()) }
        };
        let short: String = if tag == "OK" { String::new() } else { text.chars().take(90).filter(|c| *c != '\n').collect() };
        println!("{name}\t{tag}\t{:016x}\t{}\t{}\t{short}", h(&text), text.len(), SUM.with(|s| s.borrow().clone()));
        let _ = std::io::stdout().flush();
        if let Some(d) = &self.dir { std::fs::write(format!("{d}/{}.txt", name.replace('/', "_")), &text).unwrap(); }
        eprintln!("{:.2}s {name}", t.elapsed().as_secs_f64());
    }
}
fn tol() -> Tol { Tol::witness() }
type B = AtRestBody<f64>;
fn rev<T: geom_core::Decide + topo::AtRestPolicy>(p: &[(f64, f64)], th: Option<f64>) -> Result<Body<T>, String> {
    let c: Vec<(Point2<T>, T)> = p.iter().map(|&(x, y)| (Point2::new(T::from_f64(x), T::from_f64(y)), T::zero())).collect();
    try_revolved_about_y_at(c, th.map_or(Revolution::Full, |t| Revolution::Partial(T::from_f64(t))), tol()).map_err(|e| format!("{e:?} // {e}"))
}
fn fin(b: Body<f64>) -> Result<B, String> {
    topo::finish::<f64>(topo::Built::of(b), tol()).map_err(|e| format!("notfinished {e:?}"))
}
fn full(b: &B) -> String {
    vol(b);
    sum(format!("F{}E{};", b.faces().count(), b.edges().count()));
    let mut s = format!("{:?}\n", Body::clone(b));
    s += &format!("{:?}\n", topo::mass_properties(b, tol(), topo::test_support::pinned_resolution(tol())).map(|p| (p.enclosure.volume, p.enclosure.volume_pad, format!("{p:?}"))));
    for c in [0.05, 0.004] {
        s += &match mesh::tessellate(b, c, tol()) { Ok(m) => { sum(format!("M{:.4e};", mesh::validate::signed_volume(&m))); format!("{m:?}\n") }, Err(e) => { sum("Merr;".into()); format!("mesh err {e:?} // {e}\n") } };
    }
    let mut o = step_export::StepOptions::default();
    o = o.clone();
    match step_export::step_string(b, &o, tol()) {
        Ok(t) => {
            s += &t;
            s += &match step_import::import_step(&t, &step_import::ImportOptions::default(), tol()) {
                Ok(i) => { sum("I;".into()); format!("\n{i:?}\n") }
                Err(e) => { sum("Ierr;".into()); format!("\nimport err {e:?} // {e}\n") }
            };
        }
        Err(e) => s += &format!("step err {e:?} // {e}"),
    }
    s
}
fn boolres(r: Result<BooleanResult<f64>, topo::BooleanError>, deep: bool) -> Result<String, String> {
    match r {
        Ok(BooleanResult::Empty) => Ok("empty".into()),
        Ok(BooleanResult::Body(b)) => Ok(if deep { full(&b.body) } else { vol(&b.body); format!("{:?}{:?}", Body::clone(&b.body), topo::mass_properties(&b.body, tol(), topo::test_support::pinned_resolution(tol())).map(|p| format!("{p:?}"))) }),
        Err(e) => Err(format!("{e:?} // {e}")),
    }
}
struct Rng(u64);
impl Rng {
    fn u(&mut self) -> f64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) as f64 / (1u64 << 53) as f64 }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() }
}
type M = geom_core::RigidMotion<f64>;
fn shift(t: Vec3<f64>) -> M { M::translation(t).unwrap() }
fn motion(r: &mut Rng, reach: f64) -> M {
    let ax = UnitVec3::along(Vec3::new(r.r(-1.0, 1.0), r.r(-1.0, 1.0), r.r(-1.0, 1.0)));
    let ang = r.r(-3.1, 3.1);
    let t = Vec3::new(r.r(-reach, reach), r.r(-reach, reach), r.r(-reach, reach));
    M::rotation_then_translation(ax, ang, t).unwrap()
}
fn moved(b: &Body<f64>, m: &M) -> Result<Body<f64>, String> {
    topo::transform_rigid(b, m).map_err(|e| format!("{e:?}"))
}
fn cone_faces(b: &Body<f64>) -> Vec<FaceKey> {
    b.faces().map(|(k, _)| k).filter(|&f| b.face_surface(f).is_ok_and(|s| s.kind() == geom::SurfaceKind::Cone)).collect()
}
fn profiles() -> Vec<(String, Vec<(f64, f64)>)> {
    let mut v: Vec<(String, Vec<(f64, f64)>)> = vec![
        ("cone".into(), vec![(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)]),
        ("needle".into(), vec![(0.0, 0.0), (0.05, 0.0), (0.0, 2.0)]),
        ("flat".into(), vec![(0.0, 0.0), (2.0, 0.0), (0.0, 0.1)]),
        ("diamond".into(), vec![(0.0, 0.0), (0.8, 1.0), (0.0, 1.7)]),
        ("pit".into(), vec![(0.0, 0.4), (0.7, 1.1), (1.3, 1.1), (1.3, 0.0), (0.0, 0.0)]),
        ("ring3".into(), vec![(1.0, 0.0), (2.0, 0.3), (1.2, 1.0)]),
        ("ring_bi".into(), vec![(0.5, 0.0), (1.5, 0.0), (1.1, 0.9), (0.9, 0.9)]),
        ("stack".into(), vec![(0.0, 0.0), (1.0, 0.0), (0.7, 0.5), (0.9, 1.0), (0.2, 1.5), (0.0, 1.5)]),
        ("funnel".into(), vec![(0.2, 0.0), (0.3, 0.0), (0.3, 0.5), (1.1, 1.3), (1.0, 1.3), (0.2, 0.5)]),
    ];
    for (i, t) in [0.3, 0.05, 1e-2, 1e-3, 1e-4, 1e-5, 1e-6, 1e-7, -0.3, -1e-2, -1e-4].into_iter().enumerate() {
        v.push((format!("frustum{i}"), vec![(0.0, 0.0), (1.0, 0.0), (1.0 - t, 1.3), (0.0, 1.3)]));
    }
    v
}
const HEAD: &str = include_str!("frustum_head.txt");
fn step_frustum(r0: f64, r1: f64, h: f64) -> String {
    let semi = ((r0 - r1) / h).atan();
    HEAD.replace("{r0}", &format!("{r0:?}")).replace("{r1}", &format!("{r1:?}")).replace("{h}", &format!("{h:?}")).replace("{semi}", &format!("{semi:?}"))
}
fn main() {
    if std::env::var("LOUD").is_err() { std::panic::set_hook(Box::new(|_| {})); }
    let effort: usize = std::env::var("EFFORT").ok().and_then(|s| s.parse().ok()).unwrap_or(12);
    let mut o = Out { only: std::env::var("ONLY").ok(), dir: std::env::var("DUMPDIR").ok(), skip: std::env::var("SKIP").ok(), ok: 0, err: 0, pan: 0 };
    let mut bodies: Vec<(String, B)> = Vec::new();
    for (n, p) in profiles() {
        for (tn, th) in [("full", None), ("part", Some(0.7)), ("wide", Some(4.0))] {
            let name = format!("rev/{n}/{tn}");
            let built = catch_unwind(AssertUnwindSafe(|| rev::<f64>(&p, th).and_then(|mut b| { if th.is_none() { let _ = b.merge_coplanar_faces(tol()); } fin(b) }))).unwrap_or_else(|_| Err("panic".into()));
            o.case(&name, || built.as_ref().map(full).map_err(Clone::clone));
            if let Ok(b) = built { bodies.push((format!("{n}/{tn}"), b)); }
        }
        o.case(&format!("revI/{n}"), || rev::<Interval>(&p, None).map(|b| format!("{b:?}")));
        o.case(&format!("revIp/{n}"), || rev::<Interval>(&p, Some(0.7)).map(|b| format!("{b:?}")));
    }
    // Chamfered, filleted rims.
    let base = bodies.clone();
    for (n, b) in &base {
        if !n.ends_with("full") { continue; }
        let circ: Vec<_> = b.edges().map(|(k, _)| k).collect();
        for (i, e) in circ.iter().enumerate().take(8) {
            for (vn, r) in [("fillet", 0.05), ("chamfer", 0.05)] {
                let nm = format!("{vn}/{n}/{i}");
                let mut got = None;
                o.case(&nm, || {
                    let r = if vn == "fillet" { sweep::blend::fillet_edges(b, &[*e], r, tol()).map(|x| Body::clone(&x.body)).map_err(|e| format!("{e:?}")) }
                        else { sweep::chamfer::chamfer_edges(b, &[*e], r, tol()).map(|x| Body::clone(&x.body)).map_err(|e| format!("{e:?}")) }?;
                    let r = fin(r)?; let s = full(&r); got = Some(r); Ok(s)
                });
                if let Some(g) = got { if i < 2 { bodies.push((format!("{vn}{i}-{n}"), g)); } }
            }
        }
    }
    // A chamfered cylinder.
    o.case("chamfer/cyl", || {
        let b = fin(rev::<f64>(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)], None)?)?;
        let mut s = String::new();
        for (e, _) in b.edges() { s += &match sweep::chamfer::chamfer_edges(&b, &[e], 0.1, tol()) { Ok(x) => fin(Body::clone(&x.body)).map(|b| full(&b)).unwrap_or_else(|e| e), Err(e) => format!("{e:?}") }; }
        Ok(s)
    });
    // Lofts between circles and drafts.
    for (i, (r0, r1)) in [(1.0, 0.5), (1.0, 0.999)].into_iter().enumerate() {
        o.case(&format!("loft/{i}"), || {
            let c = |r: f64| vec![profile::test_support::bulge_loop(vec![(Point2::new(-r, 0.0), 1.0), (Point2::new(r, 0.0), 1.0)])];
            let l = sweep::loft_body::<f64>(&[c(r0), c(r1)], &sweep::test_support::stacked_at(&[0.0, 1.0]), &sweep::LoftMatch::InOrder, 1, tol()).map_err(|e| format!("{e:?}"))?;
            Ok(full(&l.body))
        });
    }
    let mut rng = Rng(0x9E3779B97F4A7C15);
    let base = bodies.clone();
    for (n, b) in &base {
        let y = UnitVec3::exact_y();
        for a in [0.05, -0.02] {
            for which in ["cones", "walls"] {
                o.case(&format!("draft/{n}/{which}/{a}"), || {
                    let w: Vec<_> = if which == "cones" { cone_faces(b) } else { b.faces().map(|(k, _)| k).filter(|&f| b.face_surface(f).is_ok_and(|s| s.kind() != geom::SurfaceKind::Plane)).collect() };
                    if w.is_empty() { return Err("none".into()); }
                    topo::draft_faces(b, &w, topo::Draft { pull: y, neutral: topo::NeutralPlane { origin: Point3::new(0.0, 0.2, 0.0), normal: y }, angle: Angle::radians(a) }, tol()).map(|d| full(&d.body)).map_err(|e| format!("{e:?} // {e}"))
                });
            }
        }
        for t in [0.03, 0.3] {
            o.case(&format!("shell/{n}/{t}"), || topo::shell(b, t, tol(), WorkAllowance::ONE).map(|s| full(&s.body)).map_err(|e| format!("{e:?} // {e}")));
            o.case(&format!("shellopen/{n}/{t}"), || {
                let f = b.faces().map(|(k, _)| k).find(|&f| b.face_surface(f).is_ok_and(|s| s.kind() == geom::SurfaceKind::Plane)).ok_or("noplane")?;
                topo::shell_open(b, t, &[f], tol(), WorkAllowance::ONE).map(|s| full(&s.body)).map_err(|e| format!("{e:?} // {e}"))
            });
        }
        for d in [0.04, -0.04, 1e-3] {
            for (i, f) in cone_faces(b).into_iter().enumerate() { if n.ends_with("wide") || i > 0 { continue; } if n.contains("ring3") && (i > 0 || d < 0.01) { continue; }
                o.case(&format!("offset/{n}/{i}/{d}"), || {
                    let mut c = Body::clone(b);
                    topo::replace_face_offset(&mut c, f, d, tol(), WorkAllowance::ONE).map_err(|e| format!("{e:?} // {e}"))?;
                    Ok(match fin(c) { Ok(b) => full(&b), Err(e) => e })
                });
            }
        }
        for k in 0..3 {
            let m = motion(&mut rng, 3.0);
            o.case(&format!("move/{n}/{k}"), || Ok(full(&fin(moved(b, &m)?)?)));
        }
        o.case(&format!("mirror/{n}"), || {
            let r = topo::Reflection::across(Point3::new(0.3, 0.1, -0.2), Vec3::new(0.3, -0.5, 0.9), tol()).map_err(|e| format!("{e:?}"))?;
            Ok(full(&fin(topo::mirror_body(b, &r, tol()).map_err(|e| format!("{e:?}"))?)?))
        });
        // Splits.
        let mut planes = vec![
            (Point3::new(0.0, 0.31, 0.0), Vec3::new(0.0, 1.0, 0.0)),
            (Point3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0)),
            (Point3::new(0.0, 0.0, 0.0), Vec3::new(0.6, 0.0, 0.8)),
            (Point3::new(0.2, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0)),
            (Point3::new(0.0, 0.5, 0.0), Vec3::new(0.2, 1.0, 0.1)),
            (Point3::new(0.0, 0.5, 0.0), Vec3::new(1.0, 1.0, 0.0)),
            (Point3::new(0.0, 1.0, 0.0), Vec3::new(2.0, 1.0, 0.0)),
        ];
        for _ in 0..3 { planes.push((Point3::new(rng.r(-0.4, 0.4), rng.r(0.1, 1.0), rng.r(-0.4, 0.4)), Vec3::new(rng.r(-1.0, 1.0), rng.r(-1.0, 1.0), rng.r(-1.0, 1.0)))); }
        for (i, (q, m)) in planes.into_iter().enumerate() {
            o.case(&format!("split/{n}/{i}"), || {
                let r = topo::splitting::split(b, &topo::splitting::SplitPlane { origin: q, normal: UnitVec3::along(m) }, tol()).map_err(|e| format!("{e:?} // {e}"))?;
                for p in [&r.above, &r.below] { if let topo::splitting::SplitPart::Body(p) = p { vol(p); } }
                Ok(format!("{r:?}"))
            });
        }
    }
    // Pairs.
    let prims: Vec<(&str, B)> = vec![
        ("box", finished("b", brick::<f64>((-0.4, 0.5), (0.1, 0.8), (-0.3, 0.7), tol()), tol())),
        ("cyl", fin(rev(&[(0.0, -0.5), (0.35, -0.5), (0.35, 2.0), (0.0, 2.0)], None).unwrap()).unwrap()),
        ("thincyl", fin(rev(&[(0.0, -2.0), (0.1, -2.0), (0.1, 2.0), (0.0, 2.0)], None).unwrap()).unwrap()),
        ("cone2", fin(rev(&[(0.0, 0.0), (0.6, 0.0), (0.0, 1.4)], None).unwrap()).unwrap()),
        ("ball", finished("b", sweep::test_support::ball_poled_y::<f64>(0.5, Vec3::new(0.0, 0.4, 0.0), tol()), tol())),
        ("tprism", finished("p", prism::<f64>(corners(&[(-0.3, -0.3), (0.6, -0.1), (0.1, 0.7)]), 1.0, tol()), tol())),
    ];
    for (n, b) in &base {
        if n.contains('-') && !n.contains("frustum0") && !n.contains("cone") { continue; }
        for (pn, p) in &prims {
            for k in 0..effort {
                let m = match k { 0 => None, 1 => Some(shift(Vec3::new(0.0, 0.25, 0.0))), 2 => Some(shift(Vec3::new(0.3, 0.1, 0.0))), _ => Some(motion(&mut rng, 0.7)) };
                let q = match &m { None => p.clone(), Some(m) => finished("m", moved(p, m).unwrap(), tol()) };
                for (on, op) in [("u", BooleanOp::Union), ("i", BooleanOp::Intersect), ("s", BooleanOp::Subtract)] {
                    o.case(&format!("bool/{n}/{pn}/{k}/{on}"), || boolres(topo::boolean_op_with(op, b, &q, topo::SweepStrategy::Realized, tol()), k < 4));
                }
            }
        }
    }
    // Files.
    if let Ok(dir) = std::env::var("FIXTURES") {
        for f in std::fs::read_to_string(dir).unwrap().lines() {
            let base = f.rsplit("/crates/").next().unwrap().to_string();
            for e in [None, Some(1e-6)] {
                o.case(&format!("file/{base}/{e:?}"), || {
                    let t = std::fs::read(f).unwrap();
                    let i = step_import::import_step(&t, &step_import::ImportOptions { eps_in: e }, tol()).map_err(|e| format!("{e:?} // {e}"))?;
                    let mut s = format!("{i:?}");
                    if let step_import::StepImport::Solid { body, .. } = &i { s += &full(body); }
                    Ok(s)
                });
            }
        }
    }
    for r in [1.0, 5.0, 100.0, 5000.0, 100000.0] { for hh in [100.0, 1000.0, 10000.0] { for t in [1e-4, 1e-3, 5e-2, 0.3, 3.0] { if t < r { for e in [1e-9, 1e-7, 1e-6] {
        o.case(&format!("sfr/{r}/{hh}/{t}/{e}"), || {
            let i = step_import::import_step(step_frustum(r, r - t, hh), &step_import::ImportOptions { eps_in: Some(e) }, tol()).map_err(|e| format!("{e:?} // {e}"))?;
            Ok(format!("{i:?}"))
        });
    }}}}}
    println!("TOTAL ok {} err {} panic {}", o.ok, o.err, o.pan);
    if let Ok(p) = std::env::var("MARGINS") { std::fs::write(p, geom_core::k_stats::margin_watch::all_margins()).unwrap(); }
}
