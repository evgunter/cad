//! Review probe: reads faces from `REV_IN`, and writes each one's measure and
//! every rate at both duals to `REV_OUT`, as the bits of `f64`s. The oracle is
//! `review/probes/oracle.py`, which reads no kernel code.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]
use geom::{Curve3, Ellipse, Frame, SpheroidRadii, Surface};
use geom_brep::FaceSense;
// On the base: `use geom_core::Decide as Rule;`
use geom_brep::props::EdgeRule as Rule;
use geom_brep::props::{FaceContribution, LoopEdge, PropsError, curved_face_loops, state_vertex_points};
use geom_core::interval::Interval;
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Dual64, DualInterval, Point3, Real, Size, Tol, Vec3};
use std::fmt::Write as _;

fn band() -> Band {
    Band::linear_at(Tol::witness(), 1e-9).unwrap()
}

pub struct Case {
    id: String,
    against: bool,
    rev: u32,
    split: u32,
    loops: Vec<usize>,
    params: Vec<f64>,
    dir: Vec<f64>,
    width: f64,
}

fn parse(line: &str) -> Case {
    let mut it = line.split_whitespace();
    let mut next = || it.next().unwrap();
    let id = next().to_string();
    let against = next() == "1";
    let rev = next().parse().unwrap();
    let split = next().parse().unwrap();
    let l: usize = next().parse().unwrap();
    let loops: Vec<usize> = (0..l).map(|_| next().parse().unwrap()).collect();
    let n = 8 + 3 * loops.iter().sum::<usize>();
    let params = (0..n).map(|_| next().parse().unwrap()).collect();
    let dir = (0..n).map(|_| next().parse().unwrap()).collect();
    let width = next().parse().unwrap();
    Case { id, against, rev, split, loops, params, dir, width }
}

type V<T> = Vec3<T>;

/// `at[i]` is the number at `T`; choices are made on `c.params`.
fn measure<T: Rule>(c: &Case, at: &[T]) -> Result<FaceContribution<T>, PropsError> {
    let (surface, loops, sense) = built(c, at);
    let refs: Vec<&[LoopEdge<T>]> = loops.iter().map(Vec::as_slice).collect();
    curved_face_loops(&surface, &refs, sense, band())
}

fn built<T: Rule>(c: &Case, at: &[T]) -> (Surface<T>, Vec<Vec<LoopEdge<T>>>, FaceSense) {
    let (a, k) = (at[0], at[1]);
    let centre = Point3::new(at[2], at[3], at[4]);
    let ((sa, ca), (sb, cb)) = (at[5].sin_cos(), at[6].sin_cos());
    let (o, one) = (T::zero(), T::one());
    let ex = Vec3::new(cb * ca, sb * ca, -sa);
    let ey = Vec3::new(-sb, cb, o);
    let ez = Vec3::new(cb * sa, sb * sa, ca);
    let world = |v: V<T>| (ex * v.x + ey * v.y + ez * (v.z * k)) * a;
    let surface = Surface::Spheroid {
        frame: Frame::new(centre, ez, ex),
        radii: SpheroidRadii::fixture(a, a * k, Tol::witness()),
    };
    let axes = |p: usize| {
        let b = 8 + 3 * p;
        let ((s, co), (su, cu)) = (at[b].sin_cos(), at[b + 1].sin_cos());
        let n = Vec3::new(s * cu, s * su, co);
        let level = Vec3::new(-su, cu, o);
        (n, level, n.cross(level), at[b + 2])
    };
    let mut loops = Vec::new();
    let mut base = 0;
    for &n in &c.loops {
        let corner = |p: usize, q: usize| {
            let ((m, _, _, dp), (n, _, _, dq)) = (axes(p), axes(q));
            let dot = m.dot(n);
            let less = one - dot.powi(2);
            let foot = m * ((dp - dq * dot) / less) + n * ((dq - dp * dot) / less);
            foot + m.cross(n) * ((one - foot.norm_squared()) / less).sqrt()
        };
        let mut edges: Vec<LoopEdge<T>> = Vec::new();
        for i in 0..n {
            let p = base + i;
            let (normal, level, up, d) = axes(p);
            let r = (one - d.powi(2)).sqrt();
            let (t0, t1) = if n == 1 {
                (o, T::tau())
            } else {
                let turn = |v: V<T>| v.dot(up).atan2(v.dot(level));
                let t0 = turn(corner(base + (i + n - 1) % n, p));
                let t1 = turn(corner(p, base + (i + 1) % n));
                let wrap = mid(t1) < mid(t0);
                (t0, if wrap { t1 + T::tau() } else { t1 })
            };
            let (u, v) = (world(level * r), world(up * r));
            let at_centre = centre + world(normal * d);
            let lean = c.params[8 + 3 * p];
            let round = lean == 0.0 || lean == core::f64::consts::PI;
            let (kv, sl, cl) = (c.params[1], lean.sin(), lean.cos());
            let tall = (cl * cl + kv * kv * sl * sl).sqrt() > 1.0;
            let back = (c.rev >> p) & 1 == 1;
            let sign = if back { -one } else { one };
            // Backwards, the carrier's turn is `-t`, so its second axis is `-v`.
            let v = v * sign;
            let normal = u.cross(v);
            let (carrier, from) = if round {
                (Curve3::circle(at_centre, normal, Size::fixture(u.norm()), u), o)
            } else if !tall {
                let f = Frame::new(at_centre, normal, u);
                (Curve3::Ellipse(Ellipse::new(f, Size::fixture(u.norm()), Size::fixture(v.norm()))), o)
            } else {
                let f = Frame::new(at_centre, normal, v);
                (
                    Curve3::Ellipse(Ellipse::new(f, Size::fixture(v.norm()), Size::fixture(u.norm()))),
                    T::pi() * T::from_f64(0.5),
                )
            };
            let m = c.split.max(1);
            let cut = |j: u32| {
                if j == 0 {
                    t0
                } else if j == m {
                    t1
                } else {
                    t0 + (t1 - t0) * (T::from_f64(f64::from(j) / f64::from(m)) + at[7])
                }
            };
            for j in 0..m {
                let (s0, s1) = (cut(j), cut(j + 1));
                let (s0, s1) = if back { (-s1, -s0) } else { (s0, s1) };
                edges.push(LoopEdge::hand_built(carrier.clone(), s0 - from, s1 - from, !back, 0, 0));
            }
        }
        base += n;
        if c.against {
            edges.reverse();
            for e in &mut edges {
                e.forward = !e.forward;
            }
        }
        let len = edges.len();
        for (i, e) in edges.iter_mut().enumerate() {
            e.start = i as u32;
            e.end = ((i + 1) % len) as u32;
        }
        let points = edges.iter().map(LoopEdge::traversal_start).collect();
        loops.push(state_vertex_points(edges, points).unwrap());
    }
    let sense = if c.against { FaceSense::AGAINST } else { FaceSense::ALONG };
    (surface, loops, sense)
}

/// Whether the dual reads and refuses as the certified quadrature does, and
/// whether its value lies in that one's enclosure, to 1e-13 of its size.
#[test]
fn certified() {
    use geom_core::scalar_map::Reads as _;
    let (mut alike, mut apart) = (0, 0);
    for c in cases() {
        let (surface, loops, sense) = built::<f64>(&c, &c.params);
        let on: Vec<Vec<LoopEdge<Interval>>> =
            loops.iter().map(|l| l.iter().map(|e| e.read_brackets()).collect()).collect();
        let refs: Vec<&[LoopEdge<Interval>]> = on.iter().map(Vec::as_slice).collect();
        let want = geom_brep::props::spheroid_face_rounds::<f64>(
            &surface.read_brackets(), &refs, &[], sense, Point3::origin(), band(),
            geom_brep::props::quad::RoundWindow::at(0), &mut |_, _| Ok(true),
        )
        .map(|run| [run.bounds.area, run.bounds.flux]);
        let d: Vec<_> = c.params.iter().map(|&x| Dual64::constant(x)).collect();
        let got = measure::<Dual64>(&c, &d).map(|r| [r.area.value, r.flux.value]);
        let fine = match (&got, &want) {
            (Ok(g), Ok(w)) => g.iter().zip(w).all(|(g, w): (&f64, &Interval)| {
                let pad = 1e-13 * (1.0 + w.hi().abs()) + 2.0 * (w.hi() - w.lo());
                w.lo() - pad <= *g && *g <= w.hi() + pad
            }),
            (Err(_), Err(_)) => true,
            _ => false,
        };
        if fine { alike += 1 } else {
            apart += 1;
            println!("{}: dual {got:?} certified {want:?}", c.id);
        }
    }
    println!("alike {alike}, apart {apart}");
}

fn mid<T: Rule>(x: T) -> f64 {
    x.middle().unwrap()
}

fn cases() -> Vec<Case> {
    std::fs::read_to_string(std::env::var("REV_IN").unwrap()).unwrap().lines().map(parse).collect()
}

/// The values at `f64` and `Interval`, for the base as for the head.
#[test]
fn values() {
    let mut out = String::new();
    for c in cases() {
        let plain = measure::<f64>(&c, &c.params);
        let of: Vec<_> = c.params.iter().map(|&x| Interval::from_f64(x)).collect();
        let boxed = measure::<Interval>(&c, &of);
        let _ = write!(out, "{}", c.id);
        match plain {
            Ok(r) => { let _ = write!(out, " {:?} {:?}", r.area, r.flux); }
            Err(e) => { let _ = write!(out, " E:{}", format!("{e:?}").replace(' ', "_").chars().take(50).collect::<String>()); }
        }
        match boxed {
            Ok(r) => { let _ = write!(out, " {:?} {:?} {:?} {:?}", r.area.lo(), r.area.hi(), r.flux.lo(), r.flux.hi()); }
            Err(e) => { let _ = write!(out, " E:{}", format!("{e:?}").replace(' ', "_").chars().take(50).collect::<String>()); }
        }
        let d: Vec<_> = c.params.iter().map(|&x| Dual64::constant(x)).collect();
        match measure::<Dual64>(&c, &d) {
            Ok(r) => { let _ = write!(out, " {:?} {:?}", r.area.value, r.flux.value); }
            Err(_) => { let _ = write!(out, " E"); }
        }
        let d: Vec<_> = c.params.iter().map(|&x| DualInterval::constant(Interval::from_f64(x))).collect();
        match measure::<DualInterval>(&c, &d) {
            Ok(r) => { let _ = write!(out, " {:?} {:?} {:?} {:?}", r.area.value.lo(), r.area.value.hi(), r.flux.value.lo(), r.flux.value.hi()); }
            Err(_) => { let _ = write!(out, " E"); }
        }
        out.push('\n');
    }
    std::fs::write(std::env::var("REV_OUT").unwrap(), out).unwrap();
}

/// Each rate, number by number and then along `dir`.
#[test]
fn rates() {
    let mut out = String::new();
    for c in cases() {
        let n = c.params.len();
        for i in 0..=n {
            let seed = |j: usize| if i == n { c.dir[j] } else { f64::from(u8::from(i == j)) };
            let _ = write!(out, "{} {i}", c.id);
            let d: Vec<_> = (0..n).map(|j| Dual64::new(c.params[j], seed(j))).collect();
            match measure::<Dual64>(&c, &d) {
                Ok(r) => { let _ = write!(out, " {:?} {:?} {:?} {:?}", r.area.value, r.area.deriv, r.flux.value, r.flux.deriv); }
                Err(e) => { let _ = write!(out, " E:{}", format!("{e:?}").replace(' ', "_")); }
            }
            let w = c.width;
            let d: Vec<_> = (0..n)
                .map(|j| {
                    let x = c.params[j];
                    let w = if j == 7 || (w > 0.0 && x == 0.0) { 0.0 } else { w };
                    DualInterval::new(Interval::from_bounds(x - w, x + w), Interval::from_f64(seed(j)))
                })
                .collect();
            match measure::<DualInterval>(&c, &d) {
                Ok(r) => { let _ = write!(out, " {:?} {:?} {:?} {:?}", r.area.deriv.lo(), r.area.deriv.hi(), r.flux.deriv.lo(), r.flux.deriv.hi()); }
                Err(e) => { let _ = write!(out, " E:{}", format!("{e:?}").replace(' ', "_")); }
            }
            out.push('\n');
        }
    }
    std::fs::write(std::env::var("REV_OUT").unwrap(), out).unwrap();
}
