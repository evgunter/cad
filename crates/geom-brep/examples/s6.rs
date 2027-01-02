//! Review probe: reads drawn spheroid faces (review/probes/gen.py) and prints
//! each face's area and flux at every scalar as bits, and a rate's enclosure
//! for each seed. `s6 <file> rates|bits`.
#![allow(clippy::all, clippy::pedantic, clippy::disallowed_methods, clippy::unwrap_used)]
use geom::{Curve3, Ellipse, Frame, SpheroidRadii, Surface};
use geom_brep::FaceSense;
use geom_brep::props::{FaceContribution, LoopEdge, PropsError, curved_face_loops, spheroid_face_rounds, state_vertex_points};
use geom_brep::props::quad::RoundWindow;
use geom_core::interval::Interval;
use geom_core::scalar_map::Reads as _;
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Decide, Dual, Dual64, DualInterval, Point3, Real, Size, Sym, Tol, Vec3};

struct Edge { ellipse: bool, forward: bool }
struct Case { id: String, sense: bool, stated: bool, own: bool, loops: Vec<Vec<Edge>>, x: Vec<f64>, wide: Vec<f64>, seeds: Vec<Vec<f64>> }

fn hex(s: &str) -> f64 { f64::from_bits(u64::from_str_radix(s, 16).unwrap()) }

fn cases(text: &str) -> Vec<Case> {
    let mut out: Vec<Case> = vec![];
    for line in text.lines() {
        let mut w = line.split_whitespace();
        match w.next() {
            Some("case") => {
                let id = w.next().unwrap().into();
                let sense = w.next() == Some("1");
                let st = w.next().unwrap(); let (stated, own) = (st != "0", st == "2");
                let loops = w.map(|l| l.split(',').map(|e| Edge { ellipse: e.starts_with('E'), forward: e.ends_with('+') }).collect()).collect();
                out.push(Case { id, sense, stated, own, loops, x: vec![], wide: vec![], seeds: vec![] });
            }
            Some("x") => out.last_mut().unwrap().x = w.map(hex).collect(),
            Some("w") => out.last_mut().unwrap().wide = w.map(hex).collect(),
            Some("s") => out.last_mut().unwrap().seeds.push(w.map(hex).collect()),
            _ => {}
        }
    }
    out
}

fn face<T: Decide>(c: &Case, by: impl Fn(usize) -> T) -> (Surface<T>, Vec<Vec<LoopEdge<T>>>) {
    let p = |i: usize| Point3::new(by(i), by(i + 1), by(i + 2));
    let v = |i: usize| Vec3::new(by(i), by(i + 1), by(i + 2));
    let surface = Surface::Spheroid { frame: Frame::new(p(0), v(3), v(6)), radii: SpheroidRadii::fixture(by(9), by(10), Tol::witness()) };
    // S6_SPHERE reads the same loops on the sphere itself, for a face whose ratio is 1.
    let surface = if std::env::var_os("S6_SPHERE").is_some() { Surface::Sphere { frame: Frame::new(p(0), v(3), v(6)), radius: geom::Radius::fixture(by(9), Tol::witness()) } } else { surface };
    let mut at = 11;
    let mut loops = vec![];
    for lp in &c.loops {
        let n = lp.len();
        let mut es = vec![];
        let mut vs = vec![];
        for (i, e) in lp.iter().enumerate() {
            let (o, ax, u, r1, r2, t0, t1) = (p(at), v(at + 3), v(at + 6), by(at + 9), by(at + 10), by(at + 11), by(at + 12));
            at += 13;
            if c.own { vs.push(p(at)); at += 3; }
            let carrier = if e.ellipse { Curve3::Ellipse(Ellipse::new(Frame::new(o, ax, u), Size::fixture(r1), Size::fixture(r2))) } else { Curve3::circle(o, ax, Size::fixture(r1), u) };
            es.push(LoopEdge::hand_built(carrier, t0, t1, e.forward, i as u32, ((i + 1) % n) as u32));
        }
        if c.stated {
            let pts = if c.own { vs } else { es.iter().map(LoopEdge::traversal_start).collect() };
            es = state_vertex_points(es, pts).unwrap_or_else(|_| panic!("vertices"));
        }
        loops.push(es);
    }
    (surface, loops)
}

fn band() -> Band { Band::linear_at(Tol::witness(), 1e-9).unwrap() }

fn read<T: Decide>(c: &Case, by: impl Fn(usize) -> T) -> Result<FaceContribution<T>, PropsError> {
    let (s, loops) = face(c, by);
    let loops: Vec<_> = loops.iter().map(Vec::as_slice).collect();
    curved_face_loops(&s, &loops, FaceSense::of_same_sense(c.sense), band())
}

fn word(e: &PropsError) -> String { format!("{e:?}").chars().filter(|c| !c.is_whitespace()).take(60).collect() }
fn b(x: f64) -> String { format!("{:016x}", x.to_bits()) }
fn bi(x: Interval) -> String { format!("{} {}", b(x.lo()), b(x.hi())) }

/// A cone's whole band from a rim at slant 1/2 up to an oblique section
/// through slant 1, the half angle alone moving or the section alone raised.
fn cone(alpha: f64, steep: f64, by: usize) -> Result<FaceContribution<DualInterval>, PropsError> {
    let c = |x: f64| DualInterval::constant(Interval::from_f64(x));
    let v = |x: f64, k: usize| if k == by { DualInterval::variable(Interval::from_f64(x)) } else { c(x) };
    let (s, co) = (alpha.sin(), alpha.cos());
    let (tan, slope, reach) = (s / co, steep * co / s, s);
    let radius = reach * (1.0 - tan * slope);
    let flat = 1.0 - (tan * slope).powi(2);
    let (along, across) = (radius / flat, radius / flat.sqrt());
    let (centre, lean) = (tan * slope * along, (1.0 + slope * slope).sqrt());
    let height = co + slope * (centre - reach);
    let cv = |x: f64, y: f64, z: f64| Vec3::new(c(x), c(y), c(z));
    let top = Curve3::Ellipse(Ellipse::new(Frame::new(Point3::new(c(centre), c(0.0), v(height, 1)), cv(-slope / lean, 0.0, 1.0 / lean), cv(1.0 / lean, 0.0, slope / lean)), Size::fixture(c(along * lean)), Size::fixture(c(across))));
    let rim = Curve3::circle(Point3::new(c(0.0), c(0.0), c(0.5 * co)), cv(0.0, 0.0, 1.0), Size::fixture(c(0.5 * s)), cv(1.0, 0.0, 0.0));
    let tau = core::f64::consts::TAU;
    let surface = Surface::Cone(geom::Cone::at_apex(Frame::new(Point3::new(c(0.0), c(0.0), c(0.0)), cv(0.0, 0.0, 1.0), cv(1.0, 0.0, 0.0)), geom::ConeSlope::from_half_angle(v(alpha, 0)).unwrap()));
    let rim = [LoopEdge::hand_built(rim, c(0.0), c(tau), true, 0, 0)];
    let top = [LoopEdge::hand_built(top, c(0.0), c(tau), false, 1, 1)];
    curved_face_loops(&surface, &[&rim, &top], FaceSense::of_same_sense(true), band())
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a[1] == "cone" {
        for alpha in [0.01, 0.05, 0.4, 0.8, 1.4] { for steep in [0.05, 0.3, 0.6, 0.9] { for by in 0..3 {
            match cone(alpha, steep, by) {
                Ok(r) => println!("cone {alpha} {steep} {by} ok {} {}", bi(r.area.value), bi(r.area.deriv)),
                Err(e) => println!("cone {alpha} {steep} {by} err {}", word(&e)),
            }
        } } }
        return;
    }
    if a[2] == "time" {
        let all = cases(&std::fs::read_to_string(&a[1]).unwrap());
        let now = std::time::Instant::now();
        for c in &all { let s = &c.seeds[14]; let _ = read(c, |i| DualInterval::new(Interval::from_f64(c.x[i]), Interval::from_f64(s[i]))); }
        println!("DualInterval {:?} over {}", now.elapsed(), all.len());
        let now = std::time::Instant::now();
        for c in &all { for _ in 0..20 { let _ = read(c, |i| Interval::from_f64(c.x[i])); } }
        println!("Interval x20 {:?}", now.elapsed());
        let now = std::time::Instant::now();
        for c in &all { for _ in 0..20 { let _ = read(c, |i| c.x[i]); } }
        println!("f64 x20 {:?}", now.elapsed());
        return;
    }
    let text = std::fs::read_to_string(&a[1]).unwrap();
    for c in cases(&text) {
        let box_ = |i: usize| { let (x, w) = (c.x[i], c.wide[i]); if w == 0.0 { Interval::from_f64(x) } else { Interval::from_bounds(x - w, x + w) } };
        if a[2] == "rates" {
            for (k, s) in c.seeds.iter().enumerate() {
                match read(&c, |i| DualInterval::new(box_(i), Interval::from_f64(s[i]))) {
                    Ok(r) => println!("{} {k} ok {} {} {} {}", c.id, bi(r.area.value), bi(r.flux.value), bi(r.area.deriv), bi(r.flux.deriv)),
                    Err(e) => println!("{} {k} err {}", c.id, word(&e)),
                }
            }
        } else {
            let show = |n: &str, r: Result<String, PropsError>| println!("{} {n} {}", c.id, r.unwrap_or_else(|e| format!("err {}", word(&e))));
            show("f64", read(&c, |i| c.x[i]).map(|r| format!("{} {}", b(r.area), b(r.flux))));
            show("int", read(&c, &box_).map(|r| format!("{} {}", bi(r.area), bi(r.flux))));
            let (s, loops) = face(&c, &box_);
            let loops: Vec<_> = loops.iter().map(Vec::as_slice).collect();
            let run = spheroid_face_rounds::<f64>(&s, &loops, &[], FaceSense::of_same_sense(c.sense), Point3::origin(), band(), RoundWindow::at(0), &mut |_, _| Ok(true));
            show("quad", run.map(|r| format!("{} {}", bi(r.bounds.area), bi(r.bounds.flux))));
            let budget = geom_core::sym::SymBudget { max_terms: 64, max_degree: 8 };
            let (r, _) = geom_core::sym::with_session(budget, || read(&c, |i| Sym::<f64>::from_f64(c.x[i])).map(|r| format!("{} {}", b(r.area.value()), b(r.flux.value()))));
            show("symf", r);
            let (r, _) = geom_core::sym::with_session(budget, || read(&c, |i| { let n = geom_core::ParamSymbol::new(test_utils::symbol_id(["k", "l", "m", "n"][i % 4])); if i < 4 { Sym::param(n, box_(i)) } else { Sym::<Interval>::from_f64(c.x[i]) } }).map(|r| format!("{} {}", bi(r.area.value()), bi(r.flux.value()))));
            show("symi", r);
            for s in c.seeds.iter().take(4) {
                show("d64", read(&c, |i| Dual64::new(c.x[i], s[i])).map(|r| format!("{} {} {} {}", b(r.area.value), b(r.flux.value), b(r.area.deriv), b(r.flux.deriv))));
                show("div", read(&c, |i| Dual::new(box_(i), Interval::from_f64(s[i]))).map(|r| format!("{} {}", bi(r.area.value), bi(r.flux.value))));
            }
        }
    }
}
