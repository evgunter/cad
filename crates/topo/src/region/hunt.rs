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
    panics: usize,
    /// Faces read by their paths alone.
    unturned: usize,
    /// Readings of a meeting's ring superseded, and met beside any reading.
    rings: usize,
    rings_open: usize,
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
    let escalations = bracket.finish().escalations;
    let ring = escalations.iter().filter(|e| e.predicate().to_string().contains("MeetRead::")).count();
    RINGS_OPEN.set(RINGS_OPEN.get() + ring);
    let open = escalations.len();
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
                    let one = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| run(&mut rng, &mut met)));
                    met.panics += usize::from(one.is_err());
                }
                met.rings_open = RINGS_OPEN.get();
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

// ---- Faces whose edges move with the box ----

/// A number of a face: where it is at the middle, and how fast it moves with
/// the box's one parameter.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Num(f64, f64);

/// A scalar a moving face is built at.
pub(crate) trait Lane: Decide + geom::StoresFoot + geom_brep::ScalarLanes {
    fn turn_of(t0: Self, t1: Self) -> Option<geom_brep::SpanTurn<Self>>;
}

macro_rules! lanes {
    ($($t:ty),*) => {$(impl Lane for $t {
        fn turn_of(t0: Self, t1: Self) -> Option<geom_brep::SpanTurn<Self>> {
            let lift = <$t as Real>::from_f64;
            let band = Band::new(1e-9, 1e-8).ok()?;
            let circle = geom::Curve3::circle(Point3::new(lift(0.0), lift(0.0), lift(0.0)), Vec3::new(lift(0.0), lift(0.0), lift(1.0)), geom_core::Size::fixture(lift(1.0)), Vec3::new(lift(1.0), lift(0.0), lift(0.0)));
            let spec = geom_brep::EdgeCurveSpec::arc_of_circle(circle.clone(), t0, t1)?;
            geom_brep::EdgeCurve::certify(
                spec,
                circle.eval(t0),
                circle.eval(t1),
                |_| Err(crate::SurfaceMiss::Stale),
                geom_brep::ReachBounds::exact(geom_brep::ExtentBall::of_covered(circle.cover().as_ref().ok()).lever()),
                band,
                geom_brep::NurbsLane::certified(),
            ).ok()?.turn().copied()
        }
    })*};
}
lanes!(f64, Interval);

#[derive(Clone, Copy, Debug)]
enum Run {
    Parallel { v: Num, us: (Num, Num) },
    Meridian { u: Num, vs: (Num, Num) },
}

#[derive(Clone, Debug)]
struct Piece {
    key: u64,
    run: Run,
    forward: bool,
    spline: bool,
    seam: f64,
}

/// A window of a face, or a band all round it.
#[derive(Clone, Debug)]
struct Pane {
    us: Option<(Num, Num)>,
    vs: (Num, Num),
}

#[derive(Debug)]
struct Moving {
    kind: Kind,
    outer: Pane,
    outside: bool,
    hole: Option<Pane>,
    pieces: Vec<Piece>,
    us: Vec<Num>,
    vs: Vec<Num>,
    mode: usize,
}

impl Piece {
    fn at<T: Lane>(&self, kind: Kind, s: T) -> RegionEdge<T> {
        let k = |x: f64| T::from_f64(x);
        let n = |x: Num| k(x.0) + k(x.1) * s;
        let zero = T::zero();
        let rz = |v: T| match kind {
            Kind::Cylinder => (T::one(), v),
            Kind::Cone(a) => (v * k(a.sin()), v * k(a.cos())),
            Kind::Sphere => (v.cos(), v.sin()),
            Kind::Torus(big, small) => (k(big) + k(small) * v.cos(), k(small) * v.sin()),
        };
        let point = |u: T, v: T| {
            let (r, z) = rz(v);
            Point3::new(r * u.cos(), r * u.sin(), z)
        };
        // An arc about `axis` from `seam`, on a rational spline where its
        // ends stand still.
        let arc = |centre: Point3<T>, axis: Vec3<T>, seam: Vec3<T>, r: T, (t0, t1): (Num, Num), from: f64| {
            if self.spline && t0.1 == 0.0 && t1.1 == 0.0 {
                let (a, b) = (t0.0 - from, t1.0 - from);
                let segments = ((b - a) / FRAC_PI_2).ceil().max(1.0);
                let half = (b - a) / segments / 2.0;
                let across = axis.cross(seam);
                let on = |t: f64, far: f64| centre + (seam * k(t.cos()) + across * k(t.sin())) * (r * k(far));
                let (mut control, mut weights, mut knots) = (vec![on(a, 1.0)], vec![T::one()], vec![0.0; 3]);
                for j in 0..segments as usize {
                    let j = j as f64;
                    control.push(on(a + (2.0 * j + 1.0) * half, 1.0 / half.cos()));
                    weights.push(k(half.cos()));
                    control.push(on(a + (2.0 * j + 2.0) * half, 1.0));
                    weights.push(T::one());
                    knots.extend([(j + 1.0) / segments; 2]);
                }
                knots.push(1.0);
                let knots = geom_core::spline::KnotVector::clamped(knots, 2).unwrap();
                let knots = geom_core::spline::Knots::<f64>::from(knots).fixture_at(|x| T::from_f64(x));
                let net = geom::NurbsCurve3::new(knots, control, weights).unwrap();
                (geom::Curve3::Nurbs(std::sync::Arc::new(net)), (zero, T::one()), None, self.forward)
            } else {
                let (a, b) = (n(Num(t0.0 - from, t0.1)), n(Num(t1.0 - from, t1.1)));
                let c = geom::Curve3::circle(centre, axis, geom_core::Size::fixture(r), seam);
                (c, (a, b), T::turn_of(a, b), self.forward)
            }
        };
        let z = Vec3::new(zero, zero, T::one());
        let (carrier, (t0, t1), turn, forward) = match self.run {
            Run::Parallel { v, us } => {
                let (r, h) = rz(n(v));
                let seam = Vec3::new(k(self.seam.cos()), k(self.seam.sin()), zero);
                arc(Point3::new(zero, zero, h), z, seam, r, us, self.seam)
            }
            Run::Meridian { u, vs } => {
                let u = n(u);
                let out = Vec3::new(u.cos(), u.sin(), zero);
                let axis = Vec3::new(u.sin(), -u.cos(), zero);
                match kind {
                    Kind::Sphere => arc(Point3::origin(), axis, out, T::one(), vs, 0.0),
                    Kind::Torus(big, small) => arc(Point3::origin() + out * k(big), axis, out, k(small), vs, 0.0),
                    Kind::Cylinder | Kind::Cone(_) => {
                        let (lo, hi) = (n(vs.0), n(vs.1));
                        let (from, to) = if self.forward { (lo, hi) } else { (hi, lo) };
                        if self.spline {
                            let kv = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
                            let kv = geom_core::spline::Knots::<f64>::from(kv).fixture_at(|x| T::from_f64(x));
                            let net = geom::NurbsCurve3::new(kv, vec![point(u, from), point(u, to)], vec![T::one(); 2]).unwrap();
                            (geom::Curve3::Nurbs(std::sync::Arc::new(net)), (zero, T::one()), None, true)
                        } else {
                            let (r, h) = match kind { Kind::Cone(a) => (a.sin(), a.cos()), _ => (0.0, 1.0) };
                            let up = Vec3::new(u.cos() * k(r), u.sin() * k(r), k(h));
                            let dir = if self.forward { up } else { -up };
                            let line = geom::Curve3::line(point(u, from), geom_core::UnitVec3::squared(dir));
                            let len = if self.forward { to - from } else { from - to };
                            (line, (zero, len), None, true)
                        }
                    }
                }
            }
        };
        RegionEdge {
            edge: EdgeKey::from(KeyData::from_ffi(self.key)),
            r#loop: LoopKey::default(),
            cycle: 0,
            carrier, t0, t1, turn, forward,
            slit: false,
            covered: Default::default(),
        }
    }
}

impl Moving {
    pub(crate) fn edges<T: Lane>(&self, s: T) -> Vec<RegionEdge<T>> {
        self.pieces.iter().map(|p| p.at(self.kind, s)).collect()
    }

    fn truth(&self, s: f64, u: f64, v: f64) -> Option<bool> {
        let n = |x: Num| x.0 + x.1 * s;
        let pane = |p: &Pane| in_window(self.kind, (u, v), p.us.map(|(a, b)| (n(a), n(b))), (n(p.vs.0), n(p.vs.1)));
        let outer = pane(&self.outer)? != self.outside;
        match &self.hole {
            Some(h) => Some(outer & !pane(h)?),
            None => Some(outer),
        }
    }
}

/// Ends about the band's top apart, and boxes about as wide.
fn tight() -> bool {
    std::env::var("HUNT_TIGHT").is_ok()
}

/// A door's answer, `None` where the fixture has an arc whose turn does not
/// certify, which no body holds: the paths alone read those.
fn door<R>(turned: bool, ask: impl FnOnce() -> R) -> Option<R> {
    turned.then(ask)
}

fn all_turned<T: geom_core::Real>(edges: &[RegionEdge<T>]) -> bool {
    edges.iter().all(|e| !matches!(e.carrier, geom::Curve3::Circle(_)) || e.turn.is_some())
}

fn moving(rng: &mut Rng, kind: Kind) -> Moving {
    let full = kind.vs();
    let span = full.1 - full.0;
    // 0: one number moves; 1: the cut vertices; 2: the whole boundary with
    // one parameter; 3: every number at a speed of its own.
    let mode = rng.below(4);
    let whole = (rng.range(-1.0, 1.0), rng.range(-1.0, 1.0));
    let picked = rng.below(8);
    let mut at = 0;
    let mut num = |rng: &mut Rng, x: f64, second: bool| {
        at += 1;
        let c = match mode {
            0 if at - 1 == picked => 1.0,
            2 => if second { whole.1 } else { whole.0 },
            3 => rng.range(-1.0, 1.0),
            _ => 0.0,
        };
        Num(x, c)
    };
    // How far apart two ends stand where they stand near each other.
    let near = |rng: &mut Rng| [8.0, 9.9, 10.1, 11.0, 13.0, 25.0, 1e3][rng.below(7)] * ZERO;
    let vs = {
        let lo = full.0 + span * rng.range(0.05, 0.4);
        let hi = full.0 + span * rng.range(0.55, 0.95);
        (num(rng, lo, true), num(rng, hi, true))
    };
    let u0 = rng.range(-PI, PI);
    let us = match if tight() { 2 } else { rng.below(5) } {
        0 | 1 => None,
        // All but closed: the two sides stand a little apart.
        2 => { let gap = near(rng); Some((num(rng, u0, false), num(rng, u0 + TAU - gap, false))) }
        _ => { let w = rng.range(0.3, 5.5); Some((num(rng, u0, false), num(rng, u0 + w, false))) }
    };
    let outside = matches!(kind, Kind::Sphere | Kind::Torus(..)) && rng.below(3) == 0;
    let outer = Pane { us, vs };
    let hole = (rng.below(2) == 0 && !outside).then(|| {
        let (a, w) = us.map_or((rng.range(-PI, PI), 2.0), |(a, b)| (a.0 + 0.2 * (b.0 - a.0), b.0 - a.0));
        let hu = (a, a + rng.range(0.1, 0.6) * w);
        let (lo, d) = (vs.0.0, vs.1.0 - vs.0.0);
        let hv = (lo + d * rng.range(0.1, 0.4), lo + d * rng.range(0.5, 0.9));
        Pane {
            us: Some((num(rng, hu.0, false), num(rng, hu.1, false))),
            vs: (num(rng, hv.0, true), num(rng, hv.1, true)),
        }
    });
    let (mut all_u, mut all_v, mut pieces) = (Vec::new(), Vec::new(), Vec::new());
    let mut cut = |rng: &mut Rng, (a, b): (Num, Num)| {
        let mut out = vec![a];
        for x in cuts(rng, (a.0, b.0), 2).into_iter().skip(1) {
            if x == b.0 { break; }
            let c = match mode { 1 | 3 => rng.range(-1.0, 1.0), 2 => a.1, _ => 0.0 };
            out.push(Num(x, c));
            // A short edge beside the vertex.
            if tight() || rng.below(3) == 0 {
                let c = if rng.below(2) == 0 { c } else if mode == 0 { 0.0 } else { rng.range(-1.0, 1.0) };
                out.push(Num(x + near(rng), c));
            }
        }
        out.push(b);
        out
    };
    let mut key = 0;
    let panes: Vec<(Pane, bool)> = core::iter::once((outer.clone(), outside)).chain(hole.clone().map(|h| (h, true))).collect();
    for (pane, back) in panes {
        for (v, up) in [(pane.vs.0, true), (pane.vs.1, false)] {
            all_v.push(v);
            let us = pane.us.unwrap_or_else(|| {
                let from = if rng.below(2) == 0 { u0 } else { rng.range(-PI, PI) };
                // A closed rim's seam turns with the face or stands still.
                let c = match mode { 2 => whole.0, 3 => rng.range(-1.0, 1.0), _ => 0.0 };
                (Num(from, c), Num(from + TAU, c))
            });
            let seam = us.0.0;
            let at = cut(rng, us);
            all_u.extend(&at);
            for w in at.windows(2) {
                key += 1;
                pieces.push(Piece { key, run: Run::Parallel { v, us: (w[0], w[1]) }, forward: up != back, spline: rng.below(3) == 0, seam });
            }
        }
        if let Some(us) = pane.us {
            for (u, up) in [(us.1, true), (us.0, false)] {
                let at = cut(rng, pane.vs);
                all_v.extend(&at);
                for w in at.windows(2) {
                    key += 1;
                    pieces.push(Piece { key, run: Run::Meridian { u, vs: (w[0], w[1]) }, forward: up != back, spline: rng.below(3) == 0, seam: 0.0 });
                }
            }
        }
    }
    Moving { kind, outer, outside, hole, pieces, us: all_u, vs: all_v, mode }
}

thread_local! {
    pub(crate) static RINGS_OPEN: Cell<usize> = const { Cell::new(0) };
    /// Superseded readings of a meeting's ring.
    pub(crate) static RINGS: Cell<usize> = const { Cell::new(0) };
}

/// One moving face asked at `n` points that move with it or stand still.
pub(crate) fn hunt_moving<F: Paths<f64>, I: Paths<Interval>>(
    rng: &mut Rng,
    kind: Kind,
    build_f: impl Fn(Vec<RegionEdge<f64>>) -> F,
    build_i: impl Fn(Vec<RegionEdge<Interval>>) -> I,
    contains_f: impl Fn(&F, Point3<f64>) -> Result<Option<bool>, RegionRefusal>,
    contains_i: impl Fn(&I, Point3<Interval>) -> Result<Option<bool>, RegionRefusal>,
    n: usize,
    met: &mut Met,
) {
    let face = moving(rng, kind);
    let half = if tight() { rng.log_uniform(3e-10, 1e-7) } else { rng.log_uniform(1e-9, 1e-2) };
    // Every member is a face: no two numbers in order at the middle cross.
    let ordered = |p: &Piece| {
        let (a, b) = match p.run { Run::Parallel { us, .. } => us, Run::Meridian { vs, .. } => vs };
        [-half, half].iter().all(|s| (b.0 + b.1 * s) - (a.0 + a.1 * s) > 2.0 * ZERO)
    };
    let gap = |p: &Pane| p.us.is_none_or(|(a, b)| [-half, half].iter().all(|s| TAU - ((b.0 + b.1 * s) - (a.0 + a.1 * s)) > 2.0 * ZERO));
    if !face.pieces.iter().all(ordered) || !gap(&face.outer) { return; }
    let s = Interval::from_bounds(-half, half);
    let edges_i = face.edges(s);
    let turned = all_turned(&edges_i);
    met.unturned += usize::from(!turned);
    let at_i = build_i(edges_i);
    let full = kind.vs();
    for _ in 0..n {
        let offset = |rng: &mut Rng| {
            let o = [0.0, 0.5, 5.0, 9.0, 12.0, 50.0, 1e3, 1e5, 1e7][rng.below(9)] * ZERO;
            if rng.below(2) == 0 { o } else { -o }
        };
        let (mut u, mut v) = (Num(rng.range(-PI, PI), 0.0), Num(rng.range(full.0, full.1), 0.0));
        let how = rng.below(4);
        if how & 1 != 0 {
            let on = face.us[rng.below(face.us.len())];
            let o = [0.0, PI][rng.below(5) / 4] + offset(rng);
            u = Num(on.0 + o, if rng.below(3) == 0 { 0.0 } else { on.1 });
        }
        if how & 2 != 0 {
            let on = face.vs[rng.below(face.vs.len())];
            v = Num(on.0 + offset(rng), if rng.below(3) == 0 { 0.0 } else { on.1 });
        }
        if v.0 < full.0 || v.0 > full.1 { continue; }
        met.asked += 1;
        let here = |what: &str| format!("{what} {u:?} {v:?} half {half:e} on {face:?}");
        let i = |x: Num| Interval::from_f64(x.0) + Interval::from_f64(x.1) * s;
        let surface = at_i.charted().surface();
        let q = surface.eval(i(u), i(v));
        let shares: Vec<f64> = [0.0, -1.0, 1.0, -0.999, 0.999].into_iter().chain((0..24).map(|_| rng.range(-1.0, 1.0))).collect();
        let truth = |x: f64| face.truth(x * half, u.0 + u.1 * x * half, v.0 + v.1 * x * half);
        let members: Vec<Option<bool>> = shares.iter().map(|&x| truth(x)).collect();
        // Three members built and asked, each against its own truth.
        for &x in &shares[..3] {
            let edges = face.edges(x * half);
            if !all_turned(&edges) { continue; }
            let f = build_f(edges);
            let p = kind.at(u.0 + u.1 * x * half, v.0 + v.1 * x * half);
            if let (Ok(Some(side)), Some(want)) = (contains_f(&f, p), truth(x)) {
                if side != want { met.wrong += 1; println!("WRONG {}", here(&format!("member {x}"))); }
            }
        }
        let bad = |side: bool| members.iter().flatten().any(|m| *m != side);
        let rings = RINGS.get();
        let (got, open, dropped) = with_old(false, || door(turned, || contains_i(&at_i, q)));
        if let Some(Ok(Some(side))) = got {
            met.answered += 1;
            met.clean += usize::from(open == 0);
            met.cured += usize::from(open == 0 && dropped > 0);
            if bad(side) { met.wrong += 1; println!("WRONG {} open {open} dropped {dropped}: {side}", here("box")); }
        }
        let one = members.iter().all(|m| m.is_some() && *m == members[0]);
        if !matches!(got, Some(Ok(None))) && one {
            let foot = QueryFoot::read(surface, q, band());
            for path in schedule(&at_i).take(4 + 20) {
                met.paths += 1;
                let (read, open, dropped) = with_old(false, || read_path(&at_i, foot, path, band()));
                if let Ok(side) = read {
                    met.path_answers += 1;
                    met.path_clean += usize::from(open == 0);
                    met.path_cured += usize::from(open == 0 && dropped > 0);
                    if bad(side) { met.wrong += 1; println!("WRONG {} open {open} dropped {dropped}: {side}", here("path")); }
                }
            }
        }
        met.moved += 0 * face.mode;
        met.rings += RINGS.get() - rings;
    }
}

#[test]
#[ignore = "a review probe"]
fn hunt_moving_sphere() {
    use crate::sphere_region::SphereFaceRegion as Region;
    spread("moving sphere", 1_000_000, |rng, met| {
        let surface = geom::Surface::Sphere {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let f = Charted::record(Default::default(), &surface);
        let (i, _) = crate::stand_rows::enclosed(&f, &[]);
        let along = geom_brep::FaceSense::ALONG;
        hunt_moving(rng, Kind::Sphere, |e| Region::on(f.clone(), along, e), |e| Region::on(i.clone(), along, e),
            |r, p| r.contains(p, band()), |r, p| r.contains(p, band()), 6, met);
    });
}

#[test]
#[ignore = "a review probe"]
fn hunt_moving_torus() {
    use crate::torus_region::TorusFaceRegion as Region;
    spread("moving torus", 1_000_000, |rng, met| {
        let small = rng.range(0.3, 1.2);
        let surface = geom::Surface::Torus {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            ring: geom::RingTorus::fixture(2.0, small, geom_core::Tol::witness()),
        };
        let f = Charted::record(Default::default(), &surface);
        let (i, _) = crate::stand_rows::enclosed(&f, &[]);
        let along = geom_brep::FaceSense::ALONG;
        hunt_moving(rng, Kind::Torus(2.0, small), |e| Region::on(f.clone(), along, e), |e| Region::on(i.clone(), along, e),
            |r, p| r.contains(p, band()), |r, p| r.contains(p, band()), 6, met);
    });
}
