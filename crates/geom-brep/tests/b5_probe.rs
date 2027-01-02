//! Review probe: faces read from `B5_IN`, every reading written to `B5_OUT`.
#![allow(clippy::all, clippy::pedantic, missing_docs, dead_code)]
use geom::{Curve3, Ellipse, Frame, SpheroidRadii, Surface};
use geom_brep::FaceSense;
use geom_brep::props::quad::RoundWindow;
use geom_brep::props::{
    FaceContribution, LoopEdge, PropsError, curved_face_loops, spheroid_face_rounds,
    state_vertex_points,
};
use geom_core::interval::Interval;
use geom_core::scalar_map::Reads as _;
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Decide, Dual64, DualInterval, Point3, Real, Size, Tol, Vec3};
use std::fmt::Write as _;

#[derive(Clone, Debug)]
pub(crate) struct Pl {
    /// lean, about, d
    n: [f64; 3],
    round: bool,
    /// split the edge in so many arcs
    split: u32,
    /// its carrier runs the other way
    back: bool,
    /// its centre moved by so much along the spheroid's own axes, in metres
    off: [f64; 3],
}
#[derive(Clone, Debug)]
pub(crate) struct Lp {
    hole: bool,
    planes: Vec<Pl>,
}
#[derive(Clone, Debug)]
pub(crate) struct Case {
    pub(crate) id: u32,
    eps: f64,
    /// a, ratio, centre, lean, azimuth
    head: [f64; 7],
    against: bool,
    loops: Vec<Lp>,
    seeds: Vec<usize>,
}

pub(crate) fn parse(line: &str) -> Case {
    let mut w = line.split_whitespace();
    let mut f = || w.next().unwrap().parse::<f64>().unwrap();
    let id = f() as u32;
    let eps = f();
    let head = core::array::from_fn(|_| f());
    let against = f() != 0.0;
    let nl = f() as usize;
    let mut loops = vec![];
    let mut np = 0;
    for _ in 0..nl {
        let hole = f() != 0.0;
        let n = f() as usize;
        np += n;
        let planes = (0..n)
            .map(|_| Pl {
                n: core::array::from_fn(|_| f()),
                round: f() != 0.0,
                split: f() as u32,
                back: f() != 0.0,
                off: core::array::from_fn(|_| f()),
            })
            .collect();
        loops.push(Lp { hole, planes });
    }
    // numbers: 7 + 3 a plane, then 3 a plane's own offset
    let offs = loops.iter().any(|l: &Lp| l.planes.iter().any(|p| p.off != [0.0; 3]));
    let seeds = (0..7 + if offs { 6 } else { 3 } * np).collect();
    Case { id, eps, head, against, loops, seeds }
}

fn face<T: Decide>(c: &Case, by: &dyn Fn(usize, f64) -> T) -> (Surface<T>, Vec<Vec<LoopEdge<T>>>) {
    let h: [T; 7] = core::array::from_fn(|i| by(i, c.head[i]));
    let (a, k) = (h[0], h[1]);
    let centre = Point3::new(h[2], h[3], h[4]);
    let ((sl, cl), (sa, ca)) = (h[5].sin_cos(), h[6].sin_cos());
    let ax = [
        Vec3::new(cl * ca, cl * sa, -sl),
        Vec3::new(-sa, ca, T::zero()),
        Vec3::new(sl * ca, sl * sa, cl),
    ];
    let surface = Surface::Spheroid {
        frame: Frame::new(centre, ax[2], ax[0]),
        radii: SpheroidRadii::fixture(a, a * k, Tol::witness()),
    };
    let st = |v: Vec3<T>| (ax[0] * v.x + ax[1] * v.y + ax[2] * (v.z * k)) * a;
    let np: usize = c.loops.iter().map(|l| l.planes.len()).sum();
    let mut at = 7;
    let mut out = vec![];
    for lp in &c.loops {
        let n = lp.planes.len();
        let pl: Vec<([Vec3<T>; 3], T, [T; 3])> = lp
            .planes
            .iter()
            .enumerate()
            .map(|(j, p)| {
                let b = at + 3 * j;
                let q: [T; 3] = core::array::from_fn(|i| by(b + i, p.n[i]));
                let ((s, co), (su, cu)) = (q[0].sin_cos(), q[1].sin_cos());
                let m = Vec3::new(s * cu, s * su, co);
                let l = Vec3::new(-su, cu, T::zero());
                let off = core::array::from_fn(|i| by(b + 3 * np + i, p.off[i]));
                ([m, l, m.cross(l)], q[2], off)
            })
            .collect();
        at += 3 * n;
        let corner = |i: usize, j: usize| {
            let (([m, ..], d, _), ([q, ..], e, _)) = (pl[i], pl[j]);
            let dot = m.dot(q);
            let less = T::one() - dot * dot;
            let foot = m * ((d - e * dot) / less) + q * ((e - d * dot) / less);
            foot + m.cross(q) * ((T::one() - foot.norm_squared()) / less).sqrt()
        };
        let mut arcs: Vec<LoopEdge<T>> = vec![];
        for i in 0..n {
            let (p, ([m, l, u], d, off)) = (&lp.planes[i], pl[i]);
            let r = (T::one() - d * d).sqrt();
            let turn = |v: Vec3<T>| v.dot(u).atan2(v.dot(l));
            let (t0, t1) = if n == 1 {
                (T::zero(), T::tau())
            } else {
                let (f, t) = (turn(corner((i + n - 1) % n, i)), turn(corner(i, (i + 1) % n)));
                let wrap = t.middle().unwrap() < f.middle().unwrap();
                (f, if wrap { t + T::tau() } else { t })
            };
            let o = ax[0] * off[0] + ax[1] * off[1] + ax[2] * off[2];
            let centre = centre + st(m * d) + o;
            // where back, the carrier's second axis is the other way and its turn with it
            let sg = if p.back { -T::one() } else { T::one() };
            let (x, y) = (st(l * r), st(u * r) * sg);
            let (sx, sy) = (Size::fixture(x.norm()), Size::fixture(y.norm()));
            let quarter = T::pi() * T::from_f64(0.5);
            let (carrier, from) = if p.round || c.head[1] == 1.0 {
                (Curve3::circle(centre, x.cross(y), sx, x), T::zero())
            } else if y.norm().middle().unwrap() < x.norm().middle().unwrap() {
                (Curve3::Ellipse(Ellipse::new(Frame::new(centre, x.cross(y), x), sx, sy)), T::zero())
            } else {
                (Curve3::Ellipse(Ellipse::new(Frame::new(centre, x.cross(y), y), sy, sx)), quarter)
            };
            for s in 0..p.split {
                let w = |s: u32| t0 + (t1 - t0) * T::from_f64(f64::from(s) / f64::from(p.split));
                let (f, t) = (w(s), if s + 1 == p.split { t1 } else { w(s + 1) });
                let (f, t, fwd) = if p.back { (-t, -f, false) } else { (f, t, true) };
                arcs.push(LoopEdge::hand_built(carrier.clone(), f - from, t - from, fwd, 0, 0));
            }
        }
        if lp.hole != c.against {
            arcs.reverse();
            for e in &mut arcs {
                e.forward = !e.forward;
            }
        }
        let m = arcs.len() as u32;
        let base = 1000 * out.len() as u32;
        for (i, e) in arcs.iter_mut().enumerate() {
            e.start = i as u32;
            e.end = (i as u32 + 1) % m;
        }
        let _ = base;
        let pts = arcs.iter().map(LoopEdge::traversal_start).collect();
        out.push(state_vertex_points(arcs, pts).expect("points"));
    }
    (surface, out)
}

pub(crate) fn read<T: Decide>(c: &Case, by: &dyn Fn(usize, f64) -> T) -> Result<FaceContribution<T>, PropsError> {
    let (s, l) = face(c, by);
    let l: Vec<&[LoopEdge<T>]> = l.iter().map(Vec::as_slice).collect();
    curved_face_loops(&s, &l, FaceSense::of_same_sense(!c.against), Band::linear_at(Tol::witness(), c.eps).unwrap())
}
fn name(e: &PropsError) -> String {
    let s = format!("{e:?}");
    s.chars().filter(|c| !c.is_whitespace()).take(110).collect()
}

#[test]
fn b5() {
    let Ok(path) = std::env::var("B5_IN") else { return };
    let full = std::env::var("B5_PLAIN").is_err();
    let mut o = String::new();
    for line in std::fs::read_to_string(path).unwrap().lines() {
        let c = parse(line);
        let id = c.id;
        match std::panic::catch_unwind(|| read::<f64>(&c, &|_, x| x)) {
            Ok(Ok(r)) => writeln!(o, "F {id} {:?} {:?}", r.area, r.flux).unwrap(),
            Ok(Err(e)) => writeln!(o, "FE {id} {}", name(&e)).unwrap(),
            Err(_) => { writeln!(o, "P {id}").unwrap(); continue; }
        }
        match read::<Interval>(&c, &|_, x| Interval::from_f64(x)) {
            Ok(r) => writeln!(o, "I {id} {:?} {:?} {:?} {:?}", r.area.lo(), r.area.hi(), r.flux.lo(), r.flux.hi()).unwrap(),
            Err(e) => writeln!(o, "IE {id} {}", name(&e)).unwrap(),
        }
        {
            let (s, l) = face::<Interval>(&c, &|_, x| Interval::from_f64(x));
            let l: Vec<&[LoopEdge<Interval>]> = l.iter().map(Vec::as_slice).collect();
            let r = spheroid_face_rounds::<Interval>(&s, &l, &[], FaceSense::of_same_sense(!c.against), Point3::origin(),
                Band::linear_at(Tol::witness(), c.eps).unwrap(), RoundWindow::at(0), &mut |_, _| Ok(true));
            match r {
                Ok(r) => { let b = r.bounds; writeln!(o, "C {id} {:?} {:?} {:?} {:?}", b.area.lo(), b.area.hi(), b.flux.lo(), b.flux.hi()).unwrap() }
                Err(e) => writeln!(o, "CE {id} {}", name(&e)).unwrap(),
            }
        }
        match read::<Dual64>(&c, &|_, x| Dual64::constant(x)) {
            Ok(r) => writeln!(o, "D {id} {:?} {:?}", r.area.value, r.flux.value).unwrap(),
            Err(e) => writeln!(o, "DE {id} {}", name(&e)).unwrap(),
        }
        match read::<DualInterval>(&c, &|_, x| DualInterval::constant(Interval::from_f64(x))) {
            Ok(r) => { let (a, f) = (r.area.value, r.flux.value); writeln!(o, "B {id} {:?} {:?} {:?} {:?}", a.lo(), a.hi(), f.lo(), f.hi()).unwrap() }
            Err(e) => writeln!(o, "BE {id} {}", name(&e)).unwrap(),
        }
        if !full { continue; }
        for &s in &c.seeds {
            match read::<Dual64>(&c, &|i, x| Dual64::new(x, if i == s { 1.0 } else { 0.0 })) {
                Ok(r) => writeln!(o, "d {id} {s} {:?} {:?}", r.area.deriv, r.flux.deriv).unwrap(),
                Err(e) => writeln!(o, "dE {id} {s} {}", name(&e)).unwrap(),
            }
            let one = |b: bool| Interval::from_f64(if b { 1.0 } else { 0.0 });
            let w: f64 = std::env::var("B5_BOX").ok().and_then(|w| w.parse().ok()).unwrap_or(0.0);
            let boxed = |i: usize, x: f64| if i == s && w > 0.0 { Interval::from_bounds(x - w, x + w) } else { Interval::from_f64(x) };
            match read::<DualInterval>(&c, &|i, x| DualInterval::new(boxed(i, x), one(i == s))) {
                Ok(r) => { let (a, f) = (r.area.deriv, r.flux.deriv); writeln!(o, "b {id} {s} {:?} {:?} {:?} {:?}", a.lo(), a.hi(), f.lo(), f.hi()).unwrap() }
                Err(e) => writeln!(o, "bE {id} {s} {}", name(&e)).unwrap(),
            }
        }
    }
    std::fs::write(std::env::var("B5_OUT").unwrap(), o).unwrap();
}
