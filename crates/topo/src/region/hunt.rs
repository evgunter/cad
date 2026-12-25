//! **A hunt over boxes of a face's region doors** (a review probe): a point
//! asked over a box of chart coordinates, against members drawn from it, by
//! the whole door and by each path of its schedule alone.
#![allow(clippy::all, clippy::pedantic, clippy::disallowed_methods)]

use core::cell::Cell;
use core::f64::consts::{FRAC_PI_2, PI, TAU};

use geom_core::k_stats::Bracket;
use geom_core::{Band, Interval, Point3, Real, Vec3};
use slotmap::KeyData;
use test_utils::fuzz::Rng;

use super::*;

thread_local! {
    /// Reads as before the change: every window's record kept, the scan logged.
    pub(crate) static OLD: Cell<bool> = const { Cell::new(false) };
    /// Escalations superseded with a path's answer.
    pub(crate) static DROPPED: Cell<usize> = const { Cell::new(0) };
}

pub(crate) fn mutant() -> u32 {
    std::env::var("HUNT_MUT").ok().and_then(|v| v.parse().ok()).unwrap_or(0)
}

pub(crate) const ZERO: f64 = 1e-9;

pub(crate) fn band() -> Band {
    Band::new(ZERO, 10.0 * ZERO).unwrap()
}

pub(crate) fn mk(k: u64, carrier: geom::Curve3<f64>, (t0, t1): (f64, f64), forward: bool) -> RegionEdge<f64> {
    let turn = match carrier {
        geom::Curve3::Nurbs(_) => None,
        _ => fixture_turn(t0, t1),
    };
    RegionEdge {
        edge: EdgeKey::from(KeyData::from_ffi(k)),
        r#loop: LoopKey::default(),
        cycle: 0,
        carrier,
        t0,
        t1,
        turn,
        forward,
        slit: false,
        covered: Default::default(),
    }
}

fn circle(c: Point3<f64>, axis: Vec3<f64>, seam: Vec3<f64>, r: f64) -> geom::Curve3<f64> {
    geom::Curve3::circle(c, axis, geom_core::Size::fixture(r), seam)
}

/// A surface of revolution about `z`: `(radius, height)` at `v`.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Kind {
    Cylinder,
    Cone(f64),
    Sphere,
    Torus(f64, f64),
}

impl Kind {
    pub(crate) fn rz(self, v: f64) -> (f64, f64) {
        match self {
            Kind::Cylinder => (1.0, v),
            Kind::Cone(a) => (v * a.sin(), v * a.cos()),
            Kind::Sphere => (v.cos(), v.sin()),
            Kind::Torus(big, small) => (big + small * v.cos(), small * v.sin()),
        }
    }
    pub(crate) fn at(self, u: f64, v: f64) -> Point3<f64> {
        let (r, z) = self.rz(v);
        Point3::new(r * u.cos(), r * u.sin(), z)
    }
    pub(crate) fn vs(self) -> (f64, f64) {
        match self {
            Kind::Cylinder => (0.0, 2.0),
            Kind::Cone(_) => (0.4, 2.5),
            Kind::Sphere => (-1.4, 1.4),
            Kind::Torus(..) => (-PI, PI),
        }
    }
    fn parallel(self, k: u64, v: f64, us: (f64, f64), forward: bool, spline: bool) -> RegionEdge<f64> {
        let (r, z) = self.rz(v);
        // The seam of the carrier is at the span's start, wherever that is.
        let seam = Vec3::new(us.0.cos(), us.0.sin(), 0.0);
        let e = mk(k, circle(Point3::new(0.0, 0.0, z), Vec3::unit_z(), seam, r), (0.0, us.1 - us.0), forward);
        if spline { fixture_spline_of_arc(&e) } else { e }
    }
    fn meridian(self, k: u64, u: f64, vs: (f64, f64), forward: bool, spline: bool) -> RegionEdge<f64> {
        let out = Vec3::new(u.cos(), u.sin(), 0.0);
        let round = |c: Point3<f64>, r: f64| {
            let e = mk(k, circle(c, out.cross(Vec3::unit_z()), out, r), vs, forward);
            if spline { fixture_spline_of_arc(&e) } else { e }
        };
        match self {
            Kind::Sphere => round(Point3::origin(), 1.0),
            Kind::Torus(big, small) => round(Point3::origin() + out * big, small),
            Kind::Cylinder | Kind::Cone(_) => {
                let (a, b) = (self.at(u, vs.0), self.at(u, vs.1));
                let (a, b) = if forward { (a, b) } else { (b, a) };
                if spline {
                    let kv = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
                    let net = geom::NurbsCurve3::new(kv, vec![a, b], vec![1.0; 2]).unwrap();
                    mk(k, geom::Curve3::Nurbs(std::sync::Arc::new(net)), (0.0, 1.0), true)
                } else {
                    let len = (b - a).norm();
                    mk(k, geom::Curve3::line(a, geom::stated_direction((b - a) / len)), (0.0, len), true)
                }
            }
        }
    }
}

/// A face and what it is, in chart coordinates.
pub(crate) struct Shape {
    pub(crate) edges: Vec<RegionEdge<f64>>,
    /// Azimuths and second coordinates worth standing at.
    pub(crate) us: Vec<f64>,
    pub(crate) vs: Vec<f64>,
    pub(crate) what: String,
    pub(crate) truth: Box<dyn Fn(f64, f64) -> Option<bool>>,
}

fn cuts(rng: &mut Rng, (a, b): (f64, f64), most: usize) -> Vec<f64> {
    let mut at = vec![a];
    let n = rng.below(most + 1);
    let mut mid: Vec<f64> = (0..n).map(|_| a + (b - a) * rng.range(0.1, 0.9)).collect();
    mid.sort_by(f64::total_cmp);
    for m in mid {
        if m - at[at.len() - 1] > 0.05 * (b - a) {
            at.push(m);
        }
    }
    at.push(b);
    at
}

const CLEAR: f64 = 3e-9;

fn in_us(u: f64, (a, b): (f64, f64)) -> (bool, f64) {
    let x = (u - a).rem_euclid(TAU);
    let w = b - a;
    let near = x.min(TAU - x).min((x - w).abs());
    (x < w, near)
}

fn in_vs(kind: Kind, v: f64, (a, b): (f64, f64)) -> (bool, f64) {
    if let Kind::Torus(..) = kind {
        return in_us(v, (a, b));
    }
    (a < v && v < b, (v - a).abs().min((v - b).abs()))
}

/// Whether `(u, v)` is in the window, `None` near its boundary.
fn in_window(kind: Kind, (u, v): (f64, f64), us: Option<(f64, f64)>, vs: (f64, f64)) -> Option<bool> {
    let (iu, du) = us.map_or((true, 9.0), |us| in_us(u, us));
    let (iv, dv) = in_vs(kind, v, vs);
    let (nu, nv) = (du * 0.1 < CLEAR, dv * 0.1 < CLEAR);
    match (iu, iv) {
        _ if (nu && (iv || nv)) || (nv && (iu || nu)) => None,
        (a, b) => Some(a && b),
    }
}

/// The loop of the window, the face inside it where `hole` is false.
fn window(rng: &mut Rng, kind: Kind, k0: u64, us: (f64, f64), vs: (f64, f64), hole: bool, shape: (&mut Vec<f64>, &mut Vec<f64>)) -> Vec<RegionEdge<f64>> {
    let mut out = Vec::new();
    let mut k = k0;
    let mut key = || { k += 1; k };
    for (v, up) in [(vs.0, true), (vs.1, false)] {
        let at = cuts(rng, us, 2);
        shape.0.extend(&at);
        for w in at.windows(2) {
            let spline = rng.below(3) == 0;
            out.push(kind.parallel(key(), v, (w[0], w[1]), up != hole, spline));
        }
    }
    for (u, up) in [(us.1, true), (us.0, false)] {
        let at = cuts(rng, vs, 2);
        shape.1.extend(&at);
        for w in at.windows(2) {
            let spline = rng.below(3) == 0;
            out.push(kind.meridian(key(), u, (w[0], w[1]), up != hole, spline));
        }
    }
    out
}

pub(crate) fn shape(rng: &mut Rng, kind: Kind) -> Shape {
    let full = kind.vs();
    let span = full.1 - full.0;
    let vs = (full.0 + span * rng.range(0.05, 0.4), full.0 + span * rng.range(0.55, 0.95));
    let (mut us_at, mut vs_at) = (Vec::new(), Vec::new());
    let closed = rng.below(2) == 0;
    let outside = matches!(kind, Kind::Sphere | Kind::Torus(..)) && rng.below(3) == 0;
    let u0 = rng.range(-PI, PI);
    let us = (!closed).then(|| (u0, u0 + rng.range(0.3, 5.5)));
    let mut edges = Vec::new();
    match us {
        Some(us) => edges.extend(window(rng, kind, 100, us, vs, outside, (&mut us_at, &mut vs_at))),
        None => {
            // Two rims, each closed at its own seam or cut in arcs, the two
            // seams at one azimuth or not.
            let mut seam = u0;
            for (i, (v, up)) in [(vs.0, true), (vs.1, false)].into_iter().enumerate() {
                if rng.below(2) == 0 { seam = rng.range(-PI, PI); }
                let most = [0, 0, 3][rng.below(3)];
                let at = cuts(rng, (seam, seam + TAU), most);
                us_at.extend(&at);
                for (j, w) in at.windows(2).enumerate() {
                    let spline = rng.below(3) == 0;
                    edges.push(kind.parallel((10 * (i + 1) + j) as u64, v, (w[0], w[1]), up != outside, spline));
                }
            }
        }
    }
    let hole = (rng.below(2) == 0 && !outside).then(|| {
        let (a, w) = us.map_or((rng.range(-PI, PI), 2.0), |us| (us.0 + 0.2 * (us.1 - us.0), us.1 - us.0));
        let hu = (a, a + rng.range(0.1, 0.6) * w);
        let hv = (vs.0 + (vs.1 - vs.0) * rng.range(0.1, 0.4), vs.0 + (vs.1 - vs.0) * rng.range(0.5, 0.9));
        edges.extend(window(rng, kind, 200, hu, hv, true, (&mut us_at, &mut vs_at)));
        (hu, hv)
    });
    vs_at.extend([vs.0, vs.1]);
    if let Some((hu, hv)) = hole { us_at.extend([hu.0, hu.1]); vs_at.extend([hv.0, hv.1]); }
    Shape {
        what: format!("{kind:?} us {us:?} vs {vs:?} hole {hole:?} outside {outside}, {} edges", edges.len()),
        edges,
        us: us_at,
        vs: vs_at,
        truth: Box::new(move |u, v| {
            let outer = in_window(kind, (u, v), us, vs)? != outside;
            match hole {
                Some((hu, hv)) => Some(outer & !in_window(kind, (u, v), Some(hu), hv)?),
                None => Some(outer),
            }
        }),
    }
}

/// What a hunt met.
#[derive(Default, Debug)]
pub(crate) struct Met {
    asked: usize,
    answered: usize,
    /// Answered with nothing open, and of those the ones that dropped some.
    clean: usize,
    cured: usize,
    paths: usize,
    path_answers: usize,
    path_clean: usize,
    path_cured: usize,
    wrong: usize,
    moved: usize,
    refused_moved: usize,
    fewer: usize,
}

impl Met {
    pub(crate) fn done(self, what: &str) {
        println!("HUNT {what}: {self:?}");
        assert_eq!((self.wrong, self.moved), (0, 0), "{what}");
    }
}

fn with_old<R>(old: bool, f: impl FnOnce() -> R) -> (R, usize, usize) {
    OLD.set(old);
    let before = DROPPED.get();
    let bracket = Bracket::open();
    let r = f();
    let open = bracket.finish().escalations.len();
    OLD.set(false);
    (r, open, DROPPED.get() - before)
}

/// One face asked at `n` points, at `f64` and over boxes.
pub(crate) fn hunt<F: Paths<f64>, I: Paths<Interval>>(
    rng: &mut Rng,
    kind: Kind,
    shape: &Shape,
    (at_f, at_i): (&F, &I),
    contains_f: impl Fn(Point3<f64>) -> Result<Option<bool>, RegionRefusal>,
    contains_i: impl Fn(Point3<Interval>) -> Result<Option<bool>, RegionRefusal>,
    n: usize,
    met: &mut Met,
) {
    let full = kind.vs();
    for _ in 0..n {
        let mut offset = |rng: &mut Rng| {
            let o = [0.0, 0.5, 5.0, 12.0, 50.0, 1e3, 1e5, 1e7][rng.below(8)] * ZERO;
            if rng.below(2) == 0 { o } else { -o }
        };
        let mut u = rng.range(-PI, PI);
        let mut v = rng.range(full.0, full.1);
        let how = rng.below(4);
        if how & 1 != 0 {
            u = shape.us[rng.below(shape.us.len())] + [0.0, PI][rng.below(5) / 4] + offset(rng);
        }
        if how & 2 != 0 {
            v = shape.vs[rng.below(shape.vs.len())];
            if let Kind::Torus(..) = kind { if rng.below(3) == 0 { v = -v; } }
            v += offset(rng);
        }
        if v < full.0 || v > full.1 { continue; }
        let half = rng.log_uniform(1e-10, 0.1);
        let (hu, hv) = match rng.below(3) { 0 => (half, half), 1 => (half, 0.0), _ => (0.0, half) };
        met.asked += 1;
        let here = |what: &str| format!("{what} ({u:?}, {v:?}) +- ({hu:e}, {hv:e}) on {}", shape.what);
        // At f64, against the truth and against the reading before.
        let p = kind.at(u, v);
        let (new, new_open, _) = with_old(false, || contains_f(p));
        let (old, old_open, _) = with_old(true, || contains_f(p));
        match (&new, &old) {
            (Ok(a), Ok(b)) if a == b => {}
            (Err(a), Err(b)) if format!("{a:?}") == format!("{b:?}") => {}
            (Err(_), Err(_)) => { met.refused_moved += 1; }
            _ => { met.moved += 1; println!("MOVED {}: {old:?} to {new:?}", here("f64")); }
        }
        met.fewer += usize::from(new_open < old_open);
        if new_open > old_open { println!("MORE {}: {old_open} to {new_open}", here("f64")); }
        if let (Ok(Some(side)), Some(want)) = (&new, (shape.truth)(u, v)) {
            if *side != want { met.wrong += 1; println!("WRONG {}", here("f64")); }
        }
        // Over the box.
        let i = |x: f64, h: f64| Interval::from_bounds(x - h, x + h);
        let surface = at_i.charted().surface();
        let q = surface.eval(i(u, hu), i(v, hv));
        let members: Vec<Option<bool>> = (0..24)
            .map(|k| match k {
                0 => (0.0, 0.0),
                1..=4 => ([-1.0, 1.0][k % 2], [-1.0, 1.0][(k / 2) % 2]),
                _ => (rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)),
            })
            .map(|(a, b)| (shape.truth)(u + a * hu, v + b * hv))
            .collect();
        let bad = |side: bool| members.iter().flatten().any(|m| *m != side);
        let (got, open, dropped) = with_old(false, || contains_i(q));
        if let Ok(Some(side)) = got {
            met.answered += 1;
            met.clean += usize::from(open == 0);
            met.cured += usize::from(open == 0 && dropped > 0);
            if bad(side) { met.wrong += 1; println!("WRONG {} open {open} dropped {dropped}: {side}", here("box")); }
        }
        // Each path alone: only of a point off the boundary at every member.
        let one = members.iter().all(|m| m.is_some() && *m == members[0]);
        if !matches!(got, Ok(None)) && one {
            let foot = QueryFoot::read(surface, q, band());
            for path in schedule(at_i).take(4 + 24) {
                met.paths += 1;
                let (read, open, dropped) = with_old(false, || read_path(at_i, foot, path, band()));
                if let Ok(side) = read {
                    met.path_answers += 1;
                    met.path_clean += usize::from(open == 0);
                    met.path_cured += usize::from(open == 0 && dropped > 0);
                    if bad(side) {
                        met.wrong += 1;
                        println!("WRONG {} open {open} dropped {dropped}: {side}", here("path"));
                    }
                }
            }
        }
    }
    let _ = (at_f, FRAC_PI_2);
}

/// Deals a seed to each of four threads, each `faces` faces.
pub(crate) fn spread(label: &str, faces: usize, run: impl Fn(&mut Rng, &mut Met) + Sync) {
    let seed = test_utils::fuzz::seed();
    println!("HUNT {label} seed {seed}");
    let threads: u64 = std::env::var("HUNT_THREADS").ok().and_then(|v| v.parse().ok()).unwrap_or(1);
    std::thread::scope(|s| {
        for t in 0..threads {
            let run = &run;
            let label = format!("{label} thread {t}");
            std::thread::Builder::new().stack_size(64 << 20).spawn_scoped(s, move || {
                let mut rng = Rng::from_seed(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ (t + 1).wrapping_mul(0x5851_f42d_4c95_7f2d));
                let mut met = Met::default();
                let end = std::time::Instant::now();
                let secs: u64 = std::env::var("HUNT_SECS").ok().and_then(|v| v.parse().ok()).unwrap_or(20);
                for _ in 0..faces {
                    if end.elapsed().as_secs() > secs { break; }
                    run(&mut rng, &mut met);
                }
                met.done(&label);
            }).unwrap();
        }
    });
}

#[test]
#[ignore = "a review probe"]
fn hunt_sphere() {
    spread("sphere", 100_000, |rng, met| {
        let kind = Kind::Sphere;
        let s = shape(rng, kind);
        let surface = geom::Surface::Sphere {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let charted = Charted::record(Default::default(), &surface);
        let (ci, ei) = crate::stand_rows::enclosed(&charted, &s.edges);
        let along = geom_brep::FaceSense::ALONG;
        let f = crate::sphere_region::SphereFaceRegion::on(charted, along, s.edges.clone());
        let i = crate::sphere_region::SphereFaceRegion::on(ci, along, ei);
        hunt(rng, kind, &s, (&f, &i), |p| f.contains(p, band()), |p| i.contains(p, band()), 12, met);
    });
}

#[test]
#[ignore = "a review probe"]
fn hunt_torus() {
    spread("torus", 100_000, |rng, met| {
        let small = rng.range(0.3, 1.2);
        let kind = Kind::Torus(2.0, small);
        let s = shape(rng, kind);
        let surface = geom::Surface::Torus {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            ring: geom::RingTorus::fixture(2.0, small, geom_core::Tol::witness()),
        };
        let charted = Charted::record(Default::default(), &surface);
        let (ci, ei) = crate::stand_rows::enclosed(&charted, &s.edges);
        let along = geom_brep::FaceSense::ALONG;
        let f = crate::torus_region::TorusFaceRegion::on(charted, along, s.edges.clone());
        let i = crate::torus_region::TorusFaceRegion::on(ci, along, ei);
        hunt(rng, kind, &s, (&f, &i), |p| f.contains(p, band()), |p| i.contains(p, band()), 12, met);
    });
}
