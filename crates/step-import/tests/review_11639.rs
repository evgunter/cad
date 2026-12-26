//! Review draw for PR 11639: one line a case, the same on both trees.
#![allow(warnings, clippy::all)]
use core::f64::consts::{FRAC_PI_2, PI};
use crate::common;
use geom_brep::{CurveSelector, EdgeDescription, Structural};
use geom_core::{Band, Point2, Point3, RigidMotion, Tol, UnitVec3, Vec2, Vec3, WorkAllowance};
use profile::test_support::bulge_loop;
use profile::{Profile, SketchPlane, ValidatedProfile};
use step_import::{import_step, StepImport};
use sweep::{extrude, path_sweep, revolve, ExtrudeSide, Extrusion, PathLeg, Revolution, RevolveAxis};
use topo::construction::Construct;
use topo::{AtRestBody, Body, BooleanResult, Isometry};

type B = AtRestBody<f64>;
type Frame = RigidMotion<f64>;
fn tol() -> Tol { Tol::witness() }
fn band() -> Band { Band::linear(tol()).unwrap() }
fn p(x: f64, y: f64) -> Point2<f64> { Point2::new(x, y) }
fn shift(x: f64, y: f64, z: f64) -> Frame { Frame::world_at(Point3::new(x, y, z)).unwrap() }
fn rx(a: f64) -> Frame { Frame::rotation(UnitVec3::exact_x(), a).unwrap() }
fn ry(a: f64) -> Frame { Frame::rotation(UnitVec3::exact_y(), a).unwrap() }
fn rz(a: f64) -> Frame { Frame::rotation(UnitVec3::exact_z(), a).unwrap() }
fn mul(a: Frame, b: Frame) -> Frame { a.compose(b).unwrap() }
fn sect(at: Frame, loops: Vec<Vec<(Point2<f64>, f64)>>) -> ValidatedProfile<f64> {
    Profile::new(SketchPlane::from_frame(at), loops.into_iter().map(bulge_loop).collect()).validate(tol()).unwrap()
}
fn circ(x: f64, r: f64, s: f64) -> Vec<(Point2<f64>, f64)> {
    let at = |a: f64| p(x + r * a.cos(), r * a.sin());
    vec![(at(s), 1.0), (at(s + PI), 1.0)]
}
fn prism(at: Frame, l: Vec<(Point2<f64>, f64)>, depth: f64) -> B {
    extrude(&sect(at, vec![l]), Extrusion::Distance { depth, side: ExtrudeSide::Along, slide: Vec2::new(0.0, 0.0) }, tol()).unwrap().body
}
fn bx(lo: [f64; 3], hi: [f64; 3]) -> B {
    prism(shift(0.0, 0.0, lo[2]), vec![(p(lo[0], lo[1]), 0.0), (p(hi[0], lo[1]), 0.0), (p(hi[0], hi[1]), 0.0), (p(lo[0], hi[1]), 0.0)], hi[2] - lo[2])
}
fn mv(b: &B, f: Frame) -> B { b.moved_by(&Isometry::Proper(f), tol()).unwrap() }
fn mirrored(b: &B) -> B {
    let r = topo::Reflection::across(Point3::new(0.1, -0.2, 0.3), Vec3::new(1.0, 2.0, 3.0), tol()).unwrap();
    b.moved_by(&Isometry::Improper(r), tol()).unwrap()
}
fn line(l: f64) -> PathLeg<f64> { PathLeg::Line { length: l } }
fn bend(c: f64, a: f64) -> PathLeg<f64> {
    PathLeg::Turn { axis: RevolveAxis { origin: p(c, 0.0), dir: Vec2::new(0.0, c.signum()) }, angle: a }
}
fn pipe(loops: Vec<Vec<(Point2<f64>, f64)>>, legs: &[PathLeg<f64>]) -> B {
    path_sweep(&sect(Frame::world(), loops), legs, tol()).unwrap().body
}
fn back(b: &B) -> Option<B> {
    let t = step_export::step_string(b, &step_export::StepOptions::default(), tol()).ok()?;
    match import_step(&t, &common::own_import_options(), tol()) { Ok(StepImport::Solid { body, .. }) => Some(body), _ => None }
}
fn rev(l: Vec<(Point2<f64>, f64)>) -> B {
    revolve(&sect(Frame::world(), vec![l]), RevolveAxis { origin: p(0.0, 0.0), dir: Vec2::new(0.0, 1.0) }, Revolution::Full, tol()).unwrap().body
}
fn kind(d: &EdgeDescription<f64>) -> &'static str {
    match d {
        EdgeDescription::Intersection { selector: CurveSelector::Structural(_), .. } => "row",
        EdgeDescription::Intersection { .. } => "wit",
        EdgeDescription::TangentIntersection { .. } => "tan",
        EdgeDescription::OnPair { .. } => "pair",
        EdgeDescription::Chart(_) => "chart",
        EdgeDescription::Scaffold(_) => "scaf",
    }
}
/// Every row a true row of its own edge: the edge's two faces' surfaces, on
/// the edge's own curve; else a line saying so. And its joints' verdicts.
fn state(b: &Body<f64>) -> String {
    let mut kinds = std::collections::BTreeMap::new();
    let mut bad = String::new();
    for (e, d) in b.edges() {
        let c = b.stored_curve(e).unwrap();
        *kinds.entry(kind(c.description())).or_insert(0) += 1;
        if let EdgeDescription::Intersection { pair, selector: CurveSelector::Structural(Structural::SharedRow(row)) } = c.description() {
            let [f, g] = topo::edge_faces(b, e);
            let (sf, sg) = (b.get_face(f).unwrap().surface, b.get_face(g).unwrap().surface);
            if *pair != geom_brep::SurfacePair::new(sf, sg) { bad += " WRONGPAIR"; }
            let (t0, t1) = c.params();
            let [a, z] = b.edge_vertices(e).map(|(a, z)| [a, z]).unwrap();
            for (t, v) in [(t0, a), (t1, z)] {
                let q = b.get_point(b.get_vertex(v).unwrap().point).unwrap();
                if c.carrier().eval(t).distance(*q) > 2.0 * tol().eps() { bad += " ENDOFF"; }
            }
            for k in [sf, sg] {
                let (s, im) = (b.get_surface(k).unwrap(), row.image_on(*pair, k).unwrap());
                for i in 0..=8 {
                    let t = t0 + (t1 - t0) * f64::from(i) / 8.0;
                    let uv = im.eval(t);
                    if s.eval(uv.x, uv.y).distance(c.carrier().eval(t)) > 4.0 * tol().eps().max(1e-11) { bad += " ROWOFF"; break; }
                }
                if im.is_placed() {
                    let again = im.placed_again(c.carrier(), (t0, t1), s, band()).unwrap();
                    let (x, y) = (again.eval(t0), im.eval(t0));
                    if x.distance(y) > 1.0 { bad += " LIFTED"; }
                }
            }
        }
    }
    // Joints of each planar face, by verdict; a corner whose walls' normals
    // agree there is a wrong verdict.
    let (mut corner, mut tangent, mut wrong, mut unread) = (0, 0, 0, 0);
    for (f, _) in b.faces() {
        if !matches!(b.face_surface(f), Ok(geom::Surface::Plane { .. })) { continue; }
        match topo::face_loop_joints(b, f, band()) {
            Err(_) => unread += 1,
            Ok(ls) => for j in ls.iter().flat_map(|l| &l.joints) {
                match j.kind { topo::LoopJointKind::Corner => corner += 1, topo::LoopJointKind::Tangent => tangent += 1 }
                let c = b.stored_curve(j.between).unwrap();
                let (t0, t1) = c.params();
                let q = c.carrier().eval(0.5 * (t0 + t1));
                let n: Vec<_> = topo::edge_faces(b, j.between).iter().map(|&g| {
                    geom_brep::implicit_gradient(b.face_surface(g).unwrap(), q)
                }).collect();
                let sine = n[0].cross(n[1]).norm() / (n[0].norm() * n[1].norm());
                if (sine < 1e-7) != (j.kind == topo::LoopJointKind::Tangent) { wrong += 1; }
            }
        }
    }
    let valid = if topo::validate_geometric(b, tol()).is_ok() { "" } else { " INVALID" };
    format!("F{}E{}V{} {kinds:?} joints c{corner} t{tangent} WRONG{wrong} u{unread}{bad}{valid}", b.faces().count(), b.edges().count(), b.vertices().count())
}
fn vol(b: &B) -> f64 { b.measure(topo::test_support::pinned_resolution::<f64>(tol())).map_or(f64::NAN, |m| m.enclosure.volume) }
fn short(e: String) -> String { e.replace('\n', " ").chars().take(230).collect() }
fn show(name: &str, r: Result<B, String>) -> Option<B> {
    match r {
        Ok(b) => { println!("@{name} | ok | {:.7} | {}", vol(&b), state(&b)); Some(b) }
        Err(e) => { println!("@{name} | no | {}", short(e)); None }
    }
}
type Op = fn(&B, &B, Tol) -> Result<BooleanResult<f64>, topo::BooleanError>;
const OPS: [(&str, Op); 3] = [("cut", topo::subtract), ("met", topo::intersect), ("join", topo::union)];
fn run(name: &str, op: Op, a: &B, b: &B) -> Option<B> {
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| op(a, b, tol())));
    show(name, match r {
        Err(_) => Err("PANIC".into()),
        Ok(Ok(BooleanResult::Body(m))) => Ok(m.body),
        Ok(Ok(BooleanResult::Empty)) => Err("empty".into()),
        Ok(Err(e)) => Err(format!("{e}")),
    })
}
fn flat(from: f64, top: f64) -> Vec<(Point2<f64>, f64)> {
    let r = 0.25_f64; let to = (top / r).asin();
    let at = |a: f64| p(-r * a.cos(), r * a.sin());
    vec![(at(to), ((to - from) / 4.0).tan()), (at(from), 0.0), (p(-r * from.cos(), top), 0.0)]
}
fn slot(w: f64, r: f64) -> Vec<(Point2<f64>, f64)> { vec![(p(-w, -r), 0.0), (p(w, -r), 1.0), (p(w, r), 0.0), (p(-w, r), 1.0)] }
fn rrect() -> Vec<(Point2<f64>, f64)> {
    let k = (PI / 8.0).tan(); let (a, b, r) = (0.3, 0.2, 0.08);
    vec![(p(-a + r, -b), 0.0), (p(a - r, -b), k), (p(a, -b + r), 0.0), (p(a, b - r), k), (p(a - r, b), 0.0), (p(-a + r, b), k), (p(-a, b - r), 0.0), (p(-a, -b + r), k)]
}
fn bodies() -> Vec<(String, B)> {
    let q = (PI / 8.0).tan();
    let hq = 0.25_f64;
    let mut v: Vec<(String, B)> = vec![
        ("elbow".into(), pipe(vec![circ(0.0, 0.25, 0.4)], &[line(1.0), bend(1.0, 1.0)])),
        ("three".into(), pipe(vec![circ(0.0, 0.25, 1.1)], &[bend(1.0, 1.0), line(0.6), bend(-0.8, 0.9)])),
        ("three-l".into(), pipe(vec![circ(0.0, 0.2, 2.3)], &[line(0.5), bend(0.7, FRAC_PI_2), line(0.5)])),
        ("hollow".into(), pipe(vec![circ(0.0, 0.25, 0.4), circ(0.0, 0.15, 1.7)], &[line(1.0), bend(1.0, 1.0)])),
        ("flat".into(), pipe(vec![flat(-2.0, 0.03)], &[line(1.0), bend(1.0, 1.0)])),
        ("slot".into(), pipe(vec![slot(0.15, 0.12)], &[line(0.8), bend(0.9, 1.2)])),
        ("rrect".into(), pipe(vec![rrect()], &[line(0.8), bend(0.9, 1.2)])),
        ("capsule".into(), rev(vec![(p(0.0, -0.75), q), (p(0.25 * 1.0, -0.5), 0.0), (p(0.25, 0.5), q), (p(0.0, 0.75), 0.0)])),
        ("roundcyl".into(), rev(vec![(p(0.0, -0.5), 0.0), (p(0.4, -0.5), 0.0), (p(0.4, 0.3), q), (p(0.2, 0.5), 0.0), (p(0.0, 0.5), 0.0)])),
    ];
    // Blended: a round cylinder's rim, a box's edges.
    let cyl = prism(shift(0.0, 0.0, -0.5), circ(0.0, 0.4, 0.3), 1.0);
    let rim: Vec<_> = cyl.edges().map(|(k, _)| k).filter(|&k| cyl.stored_curve(k).unwrap().carrier().eval(cyl.stored_curve(k).unwrap().params().0).z > 0.49 && matches!(cyl.stored_curve(k).unwrap().carrier(), geom::Curve3::Circle(..))).collect();
    if let Ok(f) = sweep::blend::fillet_edges(&cyl, &rim, 0.1, tol()) { v.push(("filcyl".into(), f.body)); }
    let b = bx([-0.4, -0.3, -0.5], [0.4, 0.3, 0.5]);
    let all: Vec<_> = b.edges().map(|(k, _)| k).collect();
    if let Ok(f) = sweep::blend::fillet_edges(&b, &all, 0.1, tol()) { v.push(("filbox".into(), f.body)); }
    let mut out = vec![];
    let only = std::env::var("ONLY").unwrap_or_default();
    v.retain(|(n, _)| only.is_empty() || only.split(',').any(|o| o == n));
    for (n, b) in v {
        if let Some(r) = back(&b) { out.push((format!("{n}/read"), r)); }
        out.push((format!("{n}/mir"), mirrored(&b)));
        out.push((n, b));
    }
    out
}
fn tools() -> Vec<(String, B)> {
    let t = Frame::world();
    vec![
        ("box+y".into(), bx([-3.0, 0.03, -3.0], [3.0, 3.0, 3.0])),
        ("box-y".into(), bx([-3.0, -3.0, -3.0], [3.0, -0.04, 3.0])),
        ("nib".into(), bx([-3.0, 0.05, 0.31], [3.0, 3.0, 1.21])),
        ("nib2".into(), bx([-0.05, -3.0, -0.23], [3.0, 3.0, 0.77])),
        ("tilt".into(), mv(&bx([-3.0, 0.02, -3.0], [3.0, 3.0, 3.0]), mul(rx(0.3), rz(0.4)))),
        ("tilt2".into(), mv(&bx([0.03, -3.0, -3.0], [3.0, 3.0, 3.0]), mul(ry(0.2), rz(-0.7)))),
        ("drill".into(), prism(mul(rx(FRAC_PI_2), shift(0.03, 0.4, -2.0)), circ(0.0, 0.11, 0.3), 4.0)),
        ("drill2".into(), prism(mul(rx(FRAC_PI_2), shift(0.05, 1.0, -2.0)), circ(0.0, 0.13, 0.3), 4.0)),
        ("elbow".into(), mv(&pipe(vec![circ(0.0, 0.2, 0.9)], &[line(1.0), bend(1.0, 1.0)]), mul(shift(0.0, -0.9, 0.9), rx(-FRAC_PI_2)))),
        ("torus".into(), mv(&rev(vec![(p(0.75, 0.0), 1.0), (p(1.05, 0.0), 1.0)]), shift(0.9, 0.02, 1.0))),
    ]
}
#[test]
fn draw() {
    for (n, a) in bodies() {
        show(&format!("{n}"), Ok(a.clone()));
        for (m, b) in tools() {
            for (o, op) in OPS {
                let made = run(&format!("{n} {o} {m}"), op, &a, &b);
                // Cut twice, and the part cut out united back.
                if o == "cut" && let Some(made) = made {
                    let again = bx([0.04, -3.0, -3.0], [3.0, 3.0, 3.0]);
                    run(&format!("{n} cut {m} cut2"), topo::subtract, &made, &again);
                    run(&format!("{n} cut {m} met2"), topo::intersect, &made, &again);
                    run(&format!("{n} cut {m} self"), topo::subtract, &a, &made);
                }
            }
        }
    }
}
/// The part cut out put back: the joint's pieces meet again.
#[test]
fn healed() {
    for (n, a) in bodies() {
        show(&format!("{n} whole"), Ok(a.clone()));
        for (m, b) in tools() {
            let (Ok(BooleanResult::Body(c)), Ok(BooleanResult::Body(d))) = (topo::subtract(&a, &b, tol()), topo::intersect(&a, &b, tol())) else { continue };
            run(&format!("{n} heal {m}"), topo::union, &c.body, &d.body);
            run(&format!("{n} heal2 {m}"), topo::union, &d.body, &c.body);
        }
    }
}
#[test]
fn shelled() {
    for (n, a) in bodies() {
        for t in [0.02, 0.05] {
            show(&format!("{n} shell {t}"), topo::shell(&a, t, tol(), WorkAllowance::ONE).map(|s| s.body).map_err(|e| format!("{e}")));
        }
        for (m, b) in tools().into_iter().take(6) {
            if let Ok(BooleanResult::Body(c)) = topo::subtract(&a, &b, tol()) {
                show(&format!("{n} cut {m} shell"), topo::shell(&c.body, 0.02, tol(), WorkAllowance::ONE).map(|s| s.body).map_err(|e| format!("{e}")));
            }
        }
    }
}

/// The smallest witness: a square bar swept straight and round a bend, cut
/// lengthwise and united back. Its joints on the flats across the bend are
/// smooth rows (plane against cylinder).
#[test]
fn a_square_bar_cut_and_united_is_the_bar_again() {
    let sq = vec![(p(-0.2, -0.2), 0.0), (p(0.2, -0.2), 0.0), (p(0.2, 0.2), 0.0), (p(-0.2, 0.2), 0.0)];
    let a = pipe(vec![sq], &[line(0.8), bend(0.9, 1.2)]);
    let b = bx([-3.0, 0.03, -3.0], [3.0, 3.0, 3.0]);
    show("square whole", Ok(a.clone()));
    let c = run("square cut", topo::subtract, &a, &b).unwrap();
    let d = run("square met", topo::intersect, &a, &b).unwrap();
    let e = run("square heal", topo::union, &c, &d).unwrap();
    // A second operation on the healed bar.
    run("square heal nib", topo::subtract, &e, &bx([-3.0, 0.05, 0.31], [3.0, 3.0, 1.21]));
    let n = |b: &B| (b.faces().count(), b.edges().count(), b.vertices().count());
    assert_eq!(n(&e), n(&a), "the united bar is the bar as it was swept");
}

/// Every shared row split at drawn places, and where a child's middle stands
/// on a chart's own cut, each child validated and its row checked.
#[test]
fn rows_split_anywhere() {
    let mut x = 0x9e37_79b9_u64;
    let mut draw = || { x ^= x << 13; x ^= x >> 7; x ^= x << 17; (x % 1_000_003) as f64 / 1_000_003.0 };
    let (mut done, mut bad) = (0, 0);
    let mut v = vec![];
    for s in [0.0, 0.4, 1.3, 2.9, 3.6, 5.1] {
        v.push((format!("pipe {s}"), pipe(vec![circ(0.0, 0.25, s)], &[line(0.7), bend(1.0, 1.0), bend(-1.0, 0.8)])));
        v.push((format!("reverse {s}"), pipe(vec![circ(0.0, 0.25, s)], &[bend(-1.0, 1.0), line(0.7)])));
    }
    v.push(("flat".into(), pipe(vec![flat(-2.0, 0.03)], &[line(1.0), bend(1.0, 1.0)])));
    v.push(("rrect".into(), pipe(vec![rrect()], &[line(0.8), bend(0.9, 1.2)])));
    let all: Vec<_> = v.into_iter().flat_map(|(n, b)| {
        let mut o = vec![(format!("{n} mir"), mirrored(&b)), (format!("{n} moved"), mv(&b, mul(shift(3.0, -2.0, 1.0), rx(1.1))))];
        if let Some(r) = back(&b) { o.push((format!("{n} read"), r)); }
        o.push((n, b)); o
    }).collect();
    for (n, b) in &all {
        let b = b.clone().into_body();
        for e in b.edges().map(|(k, _)| k).filter(|&e| kind(b.stored_curve(e).unwrap().description()) == "row").collect::<Vec<_>>() {
            let (t0, t1) = b.stored_curve(e).unwrap().params();
            let mut ts: Vec<f64> = (0..6).map(|_| t0 + (t1 - t0) * (0.02 + 0.96 * draw())).collect();
            // A child's middle on a multiple of a quarter turn.
            for q in -8..=16 { let m = f64::from(q) * FRAC_PI_2; ts.push(2.0 * m - t0); ts.push(2.0 * m - t1); }
            for t in ts.into_iter().filter(|&t| t > t0 + 0.02 * (t1 - t0) && t < t1 - 0.02 * (t1 - t0)) {
                let mut c = b.clone();
                match c.split_edge(e, t, tol()) {
                    Err(x) => { bad += 1; println!("@split {n} {e:?} [{t0},{t1}] at {t} | no | {}", short(format!("{x}"))); }
                    Ok(_) => {
                        done += 1;
                        let s = state(&c);
                        if ["WRONGPAIR", "ENDOFF", "ROWOFF", "LIFTED"].iter().any(|w| s.contains(w)) || (s.contains("INVALID") && topo::validate_geometric(&b, tol()).is_ok()) { bad += 1; println!("@split {n} at {t} | bad | {s}"); }
                    }
                }
            }
        }
    }
    println!("@splits done {done} bad {bad}");
    assert_eq!(bad, 0);
}
