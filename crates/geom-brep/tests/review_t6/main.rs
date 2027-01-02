//! Review probe: reads faces (values and tangents) from `T6_IN`, measures
//! each at `f64`, `Interval`, `Dual64` and `DualInterval`, and writes what
//! each reads to `T6_OUT`. The judge is `review/oracle.py`.
#![allow(clippy::all, clippy::disallowed_methods)]
#[path = "../shared/mod.rs"]
mod shared;
#[path = "../a_spheroid_face_carries_its_rates.rs"]
mod author_rows;
#[path = "../a_spheroid_face_measures_its_closed_form.rs"]
mod closed_rows;
#[path = "../a_spheroid_face_with_an_edge_aslant.rs"]
mod aslant_rows;

use geom::{Curve3, Ellipse, Frame, SpheroidRadii, Surface};
use geom_brep::FaceSense;
use geom_brep::props::{EdgeRule, LoopEdge, curved_face_loops, state_vertex_points};
use geom_core::interval::Interval;
use geom_core::scalar_map::Reads as _;
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Dual64, DualInterval, Point3, Real, Size, Tol, Vec3};
use std::fmt::Write as _;

type N = (f64, f64);
#[derive(Clone)]
struct E { lean: N, about: N, d: N, round: bool, corner: char, split: N, fwd: bool }
#[derive(Clone)]
struct F { name: String, against: bool, w: f64, c: [N; 3], th: N, ph: N, a: N, p: N, loops: Vec<Vec<E>> }

fn parse(text: &str) -> Vec<F> {
    let mut it = text.split_whitespace();
    let mut out = vec![];
    while let Some(tok) = it.next() {
        assert_eq!(tok, "face");
        let name = it.next().unwrap().to_string();
        let against = it.next().unwrap() == "1";
        let w: f64 = it.next().unwrap().parse().unwrap();
        let mut n = || -> N { (it.next().unwrap().parse().unwrap(), it.next().unwrap().parse().unwrap()) };
        let c = [n(), n(), n()];
        let (th, ph, a, p) = (n(), n(), n(), n());
        let nl: usize = it.next().unwrap().parse().unwrap();
        let mut loops = vec![];
        for _ in 0..nl {
            let ne: usize = it.next().unwrap().parse().unwrap();
            let mut l = vec![];
            for _ in 0..ne {
                let mut n = || -> N { (it.next().unwrap().parse().unwrap(), it.next().unwrap().parse().unwrap()) };
                let (lean, about, d) = (n(), n(), n());
                let round = it.next().unwrap() == "1";
                let corner = it.next().unwrap().chars().next().unwrap();
                let mut n = || -> N { (it.next().unwrap().parse().unwrap(), it.next().unwrap().parse().unwrap()) };
                let split = n();
                let fwd = it.next().unwrap() == "1";
                l.push(E { lean, about, d, round, corner, split, fwd });
            }
            loops.push(l);
        }
        out.push(F { name, against, w, c, th, ph, a, p, loops });
    }
    out
}

struct Pl<T: Real> { n: Vec3<T>, u: Vec3<T>, v: Vec3<T>, d: T }

fn build<T: EdgeRule>(f: &F, by: &impl Fn(N) -> T) -> (Surface<T>, Vec<Vec<LoopEdge<T>>>) {
    let (sth, cth) = by(f.th).sin_cos();
    let (sph, cph) = by(f.ph).sin_cos();
    let k = Vec3::new(sth * cph, sth * sph, cth);
    let x = Vec3::new(cth * cph, cth * sph, -sth);
    let y = Vec3::new(-sph, cph, T::zero());
    let o = Point3::new(by(f.c[0]), by(f.c[1]), by(f.c[2]));
    let (a, p) = (by(f.a), by(f.p));
    let surface = Surface::Spheroid {
        frame: Frame::new(o, k, x),
        radii: SpheroidRadii::fixture(a, p, Tol::witness()),
    };
    let s = |q: Vec3<T>| (x * q.x + y * q.y) * a + k * (q.z * p);
    let mut loops = vec![];
    for l in &f.loops {
        let n = l.len();
        let pl: Vec<Pl<T>> = l.iter().map(|e| {
            let ((sl, cl), (sa, ca)) = (by(e.lean).sin_cos(), by(e.about).sin_cos());
            let n = Vec3::new(sl * ca, sl * sa, cl);
            let u = Vec3::new(-sa, ca, T::zero());
            Pl { n, u, v: n.cross(u), d: by(e.d) }
        }).collect();
        let rad = |p: &Pl<T>| (T::one() - p.d.powi(2)).sqrt();
        // the unit-sphere corner after edge i
        let corner = |i: usize| -> Vec3<T> {
            let (p, q) = (&pl[i], &pl[(i + 1) % n]);
            if l[i].corner == 's' {
                let (s, c) = by(l[i].split).sin_cos();
                return p.n * p.d + (p.u * c + p.v * s) * rad(p);
            }
            let dot = p.n.dot(q.n);
            let less = p.n.cross(q.n).norm_squared();
            let foot = p.n * ((p.d - q.d * dot) / less) + q.n * ((q.d - p.d * dot) / less);
            let h = p.n.cross(q.n) * ((T::one() - foot.norm_squared()) / less).sqrt();
            if l[i].corner == 'r' { foot - h } else { foot + h }
        };
        let mut edges = vec![];
        for i in 0..n {
            let (p, e) = (&pl[i], &l[i]);
            let r = rad(p);
            let ang = |q: Vec3<T>| q.dot(p.v).atan2(q.dot(p.u));
            let (t0, t1) = if n == 1 { (T::zero(), T::tau()) } else {
                let from = ang(corner((i + n - 1) % n));
                let to = ang(corner(i));
                let less = to.middle().unwrap() < from.middle().unwrap();
                (from, if less { to + T::tau() } else { to })
            };
            let off: f64 = std::env::var("T6_OFF").map_or(0.0, |x| x.parse().unwrap());
            let centre = o + s(p.n * p.d) + k * T::from_f64(off);
            let (u, v) = (s(p.u * r), s(p.v * r));
            let (lu, lv) = (u.norm(), v.norm());
            let axis = if e.fwd { u.cross(v) } else { v.cross(u) };
            let (carrier, from) = if e.round || (f.a.0 == f.p.0 && f.a.1 == f.p.1) {
                (Curve3::circle(centre, axis, Size::fixture(lu), u), T::zero())
            } else if lv.middle().unwrap() < lu.middle().unwrap() {
                (Curve3::Ellipse(Ellipse::new(Frame::new(centre, axis, u), Size::fixture(lu), Size::fixture(lv))), T::zero())
            } else {
                (Curve3::Ellipse(Ellipse::new(Frame::new(centre, axis, v), Size::fixture(lv), Size::fixture(lu))),
                 T::pi() * T::from_f64(0.5))
            };
            let (b0, b1) = if e.fwd { (t0 - from, t1 - from) } else { (from - t1, from - t0) };
            edges.push(LoopEdge::hand_built(carrier, b0, b1, e.fwd, i as u32, ((i + 1) % n) as u32));
        }
        let points: Vec<_> = edges.iter().map(LoopEdge::traversal_start).collect();
        if f.against {
            edges = edges.into_iter().rev().map(|e| LoopEdge { forward: !e.forward, start: e.end, end: e.start, ..e }).collect();
        }
        loops.push(state_vertex_points(edges, points).expect("points"));
    }
    (surface, loops)
}

fn certified(f: &F) -> Result<[Interval; 2], String> {
    let (s, loops) = build(f, &|n: N| n.0);
    let loops: Vec<Vec<LoopEdge<Interval>>> = loops.iter().map(|l| l.iter().map(LoopEdge::read_brackets).collect()).collect();
    let refs: Vec<&[LoopEdge<Interval>]> = loops.iter().map(Vec::as_slice).collect();
    let sense = if f.against { FaceSense::of_same_sense(false) } else { FaceSense::ALONG };
    geom_brep::props::spheroid_face_rounds::<f64>(&s.read_brackets(), &refs, &[], sense, Point3::origin(),
        Band::linear_at(Tol::witness(), 1e-9).unwrap(), geom_brep::props::quad::RoundWindow::at(0), &mut |_, _| Ok(true))
        .map(|r| [r.bounds.area, r.bounds.flux]).map_err(|e| format!("{e:?}").replace('\n', " "))
}

fn read<T: EdgeRule>(f: &F, by: impl Fn(N) -> T) -> Result<[T; 2], String> {
    let (s, loops) = build(f, &by);
    let refs: Vec<&[LoopEdge<T>]> = loops.iter().map(Vec::as_slice).collect();
    let sense = if f.against { FaceSense::of_same_sense(false) } else { FaceSense::ALONG };
    let eps: f64 = std::env::var("T6_EPS").map_or(1e-9, |e| e.parse().unwrap());
    curved_face_loops(&s, &refs, sense, Band::linear_at(Tol::witness(), eps).unwrap())
        .map(|r| [r.area, r.flux]).map_err(|e| format!("{e:?}").replace('\n', " "))
}

#[test]
fn t6_faces() {
    let Ok(path) = std::env::var("T6_IN") else { return };
    let faces = parse(&std::fs::read_to_string(path).unwrap());
    let mut out = String::new();
    for f in &faces {
        writeln!(out, "face {}", f.name).unwrap();
        match read(f, |n| n.0) {
            Ok([a, b]) => writeln!(out, "f64 {a:?} {b:?}").unwrap(),
            Err(e) => writeln!(out, "f64 ERR {e}").unwrap(),
        }
        match certified(f) {
            Ok([a, b]) => writeln!(out, "cert {:?} {:?} {:?} {:?}", a.lo(), a.hi(), b.lo(), b.hi()).unwrap(),
            Err(e) => writeln!(out, "cert ERR {e}").unwrap(),
        }
        match read(f, |n| Interval::from_f64(n.0)) {
            Ok([a, b]) => writeln!(out, "iv {:?} {:?} {:?} {:?}", a.lo(), a.hi(), b.lo(), b.hi()).unwrap(),
            Err(e) => writeln!(out, "iv ERR {e}").unwrap(),
        }
        match read(f, |n| Dual64::new(n.0, n.1)) {
            Ok([a, b]) => writeln!(out, "d64 {:?} {:?} {:?} {:?}", a.value, a.deriv, b.value, b.deriv).unwrap(),
            Err(e) => writeln!(out, "d64 ERR {e}").unwrap(),
        }
        let w = Interval::from_bounds(-f.w, f.w);
        let boxed = || read(f, |n| DualInterval::new(Interval::from_f64(n.0) + w * Interval::from_f64(n.1), Interval::from_f64(n.1)));
        // A wide box may be refused by a fixture's own assertion.
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(boxed)).unwrap_or_else(|_| Err("panic".into())) {
            Ok([a, b]) => writeln!(out, "div {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?}", a.value.lo(), a.value.hi(), a.deriv.lo(), a.deriv.hi(),
                b.value.lo(), b.value.hi(), b.deriv.lo(), b.deriv.hi()).unwrap(),
            Err(e) => writeln!(out, "div ERR {e}").unwrap(),
        }
    }
    std::fs::write(std::env::var("T6_OUT").unwrap(), out).unwrap();
}

/// Which scalars the closed-form doors take.
#[test]
fn t6_scalars() {
    fn takes<T: EdgeRule>() {}
    takes::<f64>();
    takes::<Interval>();
    takes::<geom_core::Sym<f64>>();
    takes::<geom_core::Sym<Interval>>();
    takes::<geom_core::Sym<geom_core::Sym<f64>>>();
    takes::<Dual64>();
    takes::<DualInterval>();
    takes::<geom_core::Dual<f64, geom_core::Slots<f64, 8>>>();
    // No dual is over a `Sym` or over a dual. A `Sym` over a dual is, and
    // decides, and does not take the doors: this line does not compile.
    //     takes::<geom_core::Sym<Dual64>>();
    fn decides<T: geom_core::Decide>() {}
    decides::<geom_core::Sym<Dual64>>();
}
