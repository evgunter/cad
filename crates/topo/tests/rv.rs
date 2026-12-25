//! Review probes of PR 11121, the rest of a closed surface. Not for main.
//! `RV_KIND` and `RV_POSE` narrow `b_census_on_one_record`; the spline there
//! takes minutes.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use geom::{Curve3, NurbsCurve3, NurbsSurface, Surface};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, Pcurve};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, Size, Tol, Vec3};
use std::collections::BTreeMap;
use std::f64::consts::{PI, TAU};
use std::sync::Arc;
use topo::construction::{Construct, FaceSurface, MefSite, MevSite, Rechart, Redescription};
use topo::{
    Body, CarrierPremise, ChartOverlap, ChartRegionError, FaceKey, chart_region_overlap,
    glued_pair_overlap,
};

#[path = "the_rest_of_a_closed_surface_is_no_chart_region.rs"]
mod the_rest_of_a_closed_surface_is_no_chart_region;

fn tol() -> Tol {
    Tol::witness()
}
fn band() -> Band {
    Band::linear(tol()).unwrap()
}
type Span = (f64, f64);
#[derive(Clone, Copy, Debug)]
struct Patch {
    u: Span,
    v: Span,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Torus,
    Sphere,
    Lemon,
    Apple,
    Spline,
    /// A spline closed one way with a point at each end of the other.
    Ball,
}
use Kind::*;

const R: f64 = 0.5;

/// The spline ring's spans a turn: an octagon's edges, so no cell of it
/// turns by more than 45 degrees and its trim's arms are off zero.
const N: usize = 8;
fn knots() -> Vec<f64> {
    let mut k = vec![0.0; 3];
    k.extend((1..N).map(|i| i as f64 / N as f64));
    k.extend([1.0; 3]);
    k
}
fn round_knots() -> KnotVector {
    KnotVector::clamped(knots(), 2).unwrap()
}
/// An octagon's control points, from the middle of one edge to it again.
fn ring() -> Vec<(f64, f64)> {
    let half = PI / N as f64;
    let mut at = vec![(1.0, 0.0)];
    at.extend((0..N).map(|i| {
        let (s, c) = (half + i as f64 * 2.0 * half).sin_cos();
        (c / half.cos(), s / half.cos())
    }));
    at.push((1.0, 0.0));
    at
}
/// A round-cornered ring of round-cornered section, closed in both channels;
/// or a ball, whose section is an arc from a point on the axis to another.
fn net_of(k: Kind) -> NurbsSurface<f64> {
    let section: Vec<(f64, f64)> = if k == Ball {
        (0..N + 2)
            .map(|i| {
                let a = -PI / 2.0 + PI * i as f64 / (N + 1) as f64;
                if i == 0 || i == N + 1 { (0.0, a.sin()) } else { (a.cos(), a.sin()) }
            })
            .collect()
    } else {
        ring().into_iter().map(|(c, s)| (4.0 + c, s)).collect()
    };
    let mut pts = Vec::new();
    for (x, y) in ring() {
        for &(rho, z) in &section {
            pts.push(Point3::new(x * rho, y * rho, z));
        }
    }
    let n = pts.len();
    NurbsSurface::new(round_knots(), round_knots(), pts, vec![1.0; n]).unwrap()
}
fn shared_of(k: Kind) -> Arc<NurbsSurface<f64>> {
    static ONE: std::sync::OnceLock<Arc<NurbsSurface<f64>>> = std::sync::OnceLock::new();
    static TWO: std::sync::OnceLock<Arc<NurbsSurface<f64>>> = std::sync::OnceLock::new();
    let at = if k == Ball { &TWO } else { &ONE };
    at.get_or_init(|| Arc::new(net_of(k))).clone()
}
/// The quadratic basis of `round_knots` at `t`.
fn basis(t: f64) -> Vec<f64> {
    let k = knots();
    let m = k.len() - 1;
    let mut n = vec![0.0; m];
    for i in 0..m {
        if k[i] <= t && t < k[i + 1] || (t == 1.0 && i == N + 1) {
            n[i] = 1.0;
        }
    }
    for p in 1..=2 {
        for i in 0..(m - p) {
            let a = if k[i + p] > k[i] { (t - k[i]) / (k[i + p] - k[i]) * n[i] } else { 0.0 };
            let b = if k[i + p + 1] > k[i + 1] {
                (k[i + p + 1] - t) / (k[i + p + 1] - k[i + 1]) * n[i + 1]
            } else {
                0.0
            };
            n[i] = a + b;
        }
    }
    n.truncate(N + 2);
    n
}

impl Kind {
    fn radii(self) -> (f64, f64) {
        match self {
            Torus => (2.0, R),
            Sphere => (0.0, 1.0),
            Lemon => (-0.4, 1.0),
            Apple => (0.4, 1.0),
            Spline | Ball => (4.0, 1.0),
        }
    }
    fn surface(self) -> Surface<f64> {
        let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let (big, r) = self.radii();
        match self {
            Torus => Surface::Torus { frame, ring: geom::RingTorus::fixture(big, r, tol()) },
            Sphere => Surface::Sphere { frame, radius: geom::Radius::fixture(r, tol()) },
            Lemon | Apple => {
                Surface::Spindle { frame, sheet: geom::SpindleSheet::fixture(big, r, tol()) }
            }
            Spline | Ball => Surface::Nurbs(shared_of(self)),
        }
    }
    /// Periods; `v`'s open range where it does not close.
    fn ranges(self) -> (f64, Option<f64>, Span) {
        match self {
            Torus => (TAU, Some(TAU), (0.0, TAU)),
            Sphere => (TAU, None, (-1.4, 1.4)),
            Lemon => {
                let v = (0.4f64).acos() - 0.1;
                (TAU, None, (-v, v))
            }
            Apple => {
                let v = (-0.4f64).acos() - 0.1;
                (TAU, None, (-v, v))
            }
            Spline => (1.0, Some(1.0), (0.0, 1.0)),
            Ball => (1.0, None, (0.05, 0.95)),
        }
    }
    fn at(self, u: f64, v: f64) -> Point3<f64> {
        self.surface().eval(u, v)
    }
    fn arc(c: Curve3<f64>, a: f64, b: f64) -> EdgeCurveSpec<f64> {
        let s = (b - a).signum();
        EdgeCurveSpec::arc_of_circle(c, s * a, s * b).unwrap()
    }
    fn iso(
        key: topo::SurfaceKey,
        ctl: Vec<Point3<f64>>,
        a: f64,
        b: f64,
        image: impl Fn(Span, Span) -> Pcurve<f64>,
    ) -> EdgeCurveSpec<f64> {
        // A row run backwards is its reversed net on the symmetric knots.
        let (ctl, t0, t1) = if a < b {
            (ctl, a, b)
        } else {
            (ctl.into_iter().rev().collect(), 1.0 - a, 1.0 - b)
        };
        let c = NurbsCurve3::new(round_knots(), ctl, vec![1.0; N + 2]).unwrap();
        EdgeCurveSpec {
            description: EdgeDescriptionSpec::chart_image(key, image((a, b), (t0, t1))),
            carrier: Curve3::Nurbs(Arc::new(c)),
            param_start: t0,
            param_end: t1,
        }
    }
    fn row(self, key: topo::SurfaceKey, v: f64, a: f64, b: f64) -> EdgeCurveSpec<f64> {
        let (big, r) = self.radii();
        if self == Spline || self == Ball {
            let n = basis(v);
            let net = shared_of(self);
            let ctl = (0..N + 2)
                .map(|i| {
                    let mut q = Vec3::new(0.0, 0.0, 0.0);
                    for j in 0..N + 2 {
                        q = q + (net.control()[i * (N + 2) + j] - Point3::origin()) * n[j];
                    }
                    Point3::origin() + q
                })
                .collect();
            return Self::iso(key, ctl, a, b, |s, t| Pcurve::iso_row(v, s, t));
        }
        let z = Vec3::unit_z() * (b - a).signum();
        let c = Curve3::circle(
            Point3::new(0.0, 0.0, r * v.sin()),
            z,
            Size::fixture(big + r * v.cos()),
            Vec3::unit_x(),
        );
        Self::arc(c, a, b)
    }
    fn col(self, key: topo::SurfaceKey, u: f64, a: f64, b: f64) -> EdgeCurveSpec<f64> {
        let (big, r) = self.radii();
        if self == Spline || self == Ball {
            let n = basis(u);
            let net = shared_of(self);
            let ctl = (0..N + 2)
                .map(|j| {
                    let mut q = Vec3::new(0.0, 0.0, 0.0);
                    for i in 0..N + 2 {
                        q = q + (net.control()[i * (N + 2) + j] - Point3::origin()) * n[i];
                    }
                    Point3::origin() + q
                })
                .collect();
            return Self::iso(key, ctl, a, b, |s, t| Pcurve::iso_column(u, s, t));
        }
        let rad = Vec3::new(u.cos(), u.sin(), 0.0);
        let c = Curve3::circle(
            Point3::origin() + rad * big,
            rad.cross(Vec3::unit_z()) * (b - a).signum(),
            Size::fixture(r),
            rad,
        );
        Self::arc(c, a, b)
    }
}

/// `(body, patch, rest)` by geometry, whatever the sense.
fn cut(k: Kind, p: Patch, sense: FaceSense) -> (Body<f64>, FaceKey, FaceKey) {
    let ((u0, u1), (v0, v1)) = (p.u, p.v);
    let mut b = Body::<f64>::new();
    let seed = b.mvfs(k.at(u0, v0), sense).unwrap();
    let key = b
        .set_face_surface(seed.face, FaceSurface::New { surface: k.surface(), sense })
        .unwrap();
    let fan = |h| MevSite::Fan { he1: h, he2: h };
    let e1 = b
        .mev(MevSite::Lone { r#loop: seed.r#loop }, k.at(u1, v0), k.row(key, v0, u0, u1), tol())
        .unwrap();
    let e2 = b.mev(fan(e1.he_minus), k.at(u1, v1), k.col(key, u1, v0, v1), tol()).unwrap();
    let e3 = b.mev(fan(e2.he_minus), k.at(u0, v1), k.row(key, v1, u1, u0), tol()).unwrap();
    let e4 = b
        .mef(
            MefSite::Chords { he1: e3.he_minus, he2: e1.he_plus },
            k.col(key, u0, v1, v0),
            FaceSurface::Inherit,
            tol(),
        )
        .unwrap();
    topo::mint_pcurves(&mut b, tol()).unwrap();
    if sense == FaceSense::ALONG { (b, seed.face, e4.face) } else { (b, e4.face, seed.face) }
}

fn class(r: &Result<ChartOverlap, ChartRegionError>) -> String {
    match r {
        Ok(x) => format!("{x:?}"),
        Err(e) => format!("{e:?}").split([' ', '{', '(']).next().unwrap().to_owned(),
    }
}
fn says(e: &topo::ValidationError) -> String {
    format!("{e:?}").chars().take(230).collect()
}

/// `b`'s faces grafted into `a` and put on `a`'s surface record.
fn on_one(
    a: &(Body<f64>, FaceKey, FaceKey),
    b: &(Body<f64>, FaceKey, FaceKey),
    fa: FaceKey,
    fb: FaceKey,
) -> (Body<f64>, FaceKey, FaceKey) {
    let mut both = a.0.clone();
    topo::graft_disjoint(&mut both, &b.0).unwrap();
    let faces: Vec<_> = both.faces().map(|(f, _)| f).collect();
    let n = a.0.faces().count();
    let place = |body: &Body<f64>, f: FaceKey| body.faces().position(|(k, _)| k == f).unwrap();
    let (ga, gb) = (faces[place(&a.0, fa)], faces[n + place(&b.0, fb)]);
    let key = both.get_face(ga).unwrap().surface;
    let charts: Vec<_> = faces[n..]
        .iter()
        .map(|&f| Rechart::shared(key, f, both.get_face(f).unwrap().sense))
        .collect();
    let specs = Redescription::keeping_curves(both.carried_redescriptions(&charts).unwrap());
    both.set_face_surfaces_describing(charts, &specs, tol()).unwrap();
    topo::mint_pcurves(&mut both, tol()).unwrap();
    (both, ga, gb)
}

const ALL: [Kind; 5] = [Torus, Sphere, Lemon, Apple, Spline];

/// The hole and three others, as shares of the chart's range.
fn poses(k: Kind) -> (Patch, [(&'static str, Patch, bool); 3]) {
    let (pu, _, (v0, v1)) = k.ranges();
    let s = |a: Span, b: Span| Patch {
        u: (a.0 * pu, a.1 * pu),
        v: (v0 + b.0 * (v1 - v0), v0 + b.1 * (v1 - v0)),
    };
    // The spline's are on sixteenths, so the middle of each edge is the centre
    // of a cell the containment walk visits, and its foot is exact there.
    if k == Spline {
        let x = |n: f64| n / 32.0;
        let q = |a: f64, b: f64| s((x(a), x(b)), (x(a), x(b)));
        return (
            q(6.0, 14.0),
            [
                ("elsewhere", q(18.0, 26.0), true),
                ("inside", q(9.0, 11.0), false),
                ("across", q(10.0, 18.0), true),
            ],
        );
    }
    (
        s((0.2, 0.42), (0.3, 0.62)),
        [
            // truth: does the rest share an area with it
            ("elsewhere", s((0.55, 0.7), (0.35, 0.55)), true),
            ("inside", s((0.26, 0.36), (0.38, 0.52)), false),
            ("across", s((0.33, 0.5), (0.4, 0.55)), true),
        ],
    )
}

#[test]
fn a_doors_on_every_kind() {
    for k in ALL {
        let (hole, others) = poses(k);
        for sense in [FaceSense::ALONG, FaceSense::AGAINST] {
            let a = cut(k, hole, sense);
            for (what, at, _) in others {
                for s2 in [FaceSense::ALONG, FaceSense::AGAINST] {
                    let b = cut(k, at, s2);
                    let two = |x, y| {
                        (
                            class(&chart_region_overlap(&a.0, x, &b.0, y, band())),
                            class(&chart_region_overlap(&b.0, y, &a.0, x, band())),
                            class(&glued_pair_overlap(
                                &a.0, x, &b.0, y, CarrierPremise::Decided, band(),
                            )),
                        )
                    };
                    println!(
                        "{k:?} {sense:?}/{s2:?} {what:9}: patch|patch {:?} rest|patch {:?} patch|rest {:?} rest|rest {:?}",
                        two(a.1, b.1), two(a.2, b.1), two(a.1, b.2), two(a.2, b.2)
                    );
                }
            }
        }
    }
}

#[test]
fn b_census_on_one_record() {
    let only = std::env::var("RV_KIND").ok();
    let pose = std::env::var("RV_POSE").ok();
    for k in ALL {
        if only.as_ref().is_some_and(|o| *o != format!("{k:?}")) {
            continue;
        }
        let (hole, others) = poses(k);
        let a = cut(k, hole, FaceSense::ALONG);
        for (what, at, share) in others {
            if pose.as_ref().is_some_and(|o| o != what) {
                continue;
            }
            let b = cut(k, at, FaceSense::AGAINST);
            for (who, x, y, share) in
                [("rest|patch", a.2, b.1, share), ("patch|patch", a.1, b.1, what != "elsewhere")]
            {
                let (one, fa, fb) = on_one(&a, &b, x, y);
                let door = class(&chart_region_overlap(&one, fa, &one, fb, band()));
                let found = topo::census_traces(
                    &one,
                    &topo::ContactRecords::default(),
                    band(),
                    tol(),
                    Some(topo::RegionLane::certified()),
                    topo::CensusStrategy::Realized,
                )
                .0;
                let (ta, tb) = (format!("{fa:?}"), format!("{fb:?}"));
                let mine: Vec<_> = found
                    .iter()
                    .filter(|f| {
                        let t = format!("{f:?}");
                        t.contains(&ta) && t.contains(&tb)
                    })
                    .map(says)
                    .collect();
                println!(
                    "{k:?} {who} {what:9} share {share}: door {door} | census {} findings, of the pair {}: {mine:?}",
                    found.len(),
                    mine.len()
                );
                if mine.is_empty() && share {
                    println!("   SILENT. all: {:#?}", found.iter().map(says).collect::<Vec<_>>());
                }
            }
        }
    }
}

/// What tier 3 says of the closed sheet itself (patch + rest, no caps).
#[test]
fn c_tier_3_of_the_two_faces() {
    for k in ALL {
        let (hole, _) = poses(k);
        for sense in [FaceSense::ALONG, FaceSense::AGAINST] {
            let (b, patch, rest) = cut(k, hole, sense);
            let said = topo::validate::validate_geometric(&b, tol()).err().unwrap_or_default();
            println!(
                "{k:?} {sense:?}: patch {patch:?} rest {rest:?}: {:?}",
                said.iter().map(says).collect::<Vec<_>>()
            );
        }
    }
}

/// The containment door's own reading of a rest and of the patch, at points
/// whose chart place is known.
#[test]
fn d_containment_of_the_rest() {
    for k in ALL {
        let (hole, _) = poses(k);
        let (pu, _, (v0, v1)) = k.ranges();
        for sense in [FaceSense::ALONG, FaceSense::AGAINST] {
            let (body, patch, rest) = cut(k, hole, sense);
            for (what, u, v) in [
                ("in the hole ", 0.3125, 0.3125 + if k == Spline { 0.0 } else { 0.1 }),
                ("in the rest ", 0.6875, 0.6875),
                ("in the rest ", 0.9375, 0.3125),
                ("in the rest ", 0.6875, 0.1875),
            ] {
                let q = k.at(u * pu, v0 + v * (v1 - v0));
                let t = std::time::Instant::now();
                let says = |f| match topo::curved_face_containment(&body, f, q, band()) {
                    Ok(p) => format!("{p:?}"),
                    Err(e) => format!("{e:?}").chars().take(60).collect(),
                };
                println!(
                    "{k:?} {sense:?} {what} ({u}, {v}): the rest says {} | the patch says {} ({:?})",
                    says(rest), says(patch), t.elapsed()
                );
            }
        }
    }
}

struct Rng(u64);
impl Rng {
    fn f(&mut self, a: f64, b: f64) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        a + (b - a) * ((self.0 >> 11) as f64 / (1u64 << 53) as f64)
    }
    fn coin(&mut self) -> bool {
        self.f(0.0, 1.0) < 0.5
    }
    fn sense(&mut self) -> FaceSense {
        if self.coin() { FaceSense::ALONG } else { FaceSense::AGAINST }
    }
    /// A patch of a kind's chart; on an analytic one it may start anywhere
    /// in the turn, so it may cross the seam.
    fn patch(&mut self, k: Kind) -> Patch {
        let (pu, pv, (v0, v1)) = k.ranges();
        let free = !matches!(k, Spline | Ball);
        let w = self.f(0.05, 0.45) * pu;
        let u = self.f(0.0, if free { pu } else { pu - w });
        let h = self.f(0.05, 0.45) * (v1 - v0);
        let v = self.f(v0, if free && pv.is_some() { v1 } else { v1 - h });
        Patch { u: (u, u + w), v: (v, v + h) }
    }
}

/// The length two arcs of a circle of `period` share, or two spans.
fn common(a: Span, b: Span, period: Option<f64>) -> f64 {
    let turns: Vec<f64> = period.map_or(vec![0.0], |p| (-3..=3).map(|n| n as f64 * p).collect());
    turns
        .iter()
        .map(|t| (a.1.min(b.1 + t) - a.0.max(b.0 + t)).max(0.0))
        .sum()
}
fn share(k: Kind, a: Patch, b: Patch) -> f64 {
    let (pu, pv, _) = k.ranges();
    common(a.u, b.u, Some(pu)).min(common(a.v, b.v, pv))
}
const EVERY: [Kind; 6] = [Torus, Sphere, Lemon, Apple, Spline, Ball];
const EPS: [f64; 3] = [1e-6, 1e-9, 1.37e-12];
fn at(eps: f64) -> Band {
    Band::new(eps, 10.0 * eps).unwrap()
}

/// Random pairs of patches and rests on every kind: the reading beside the
/// truth, at three bands and in both orders.
#[test]
fn e_random_pairs() {
    let mut r = Rng(0x5eed);
    let mut wrong = 0;
    for k in EVERY {
        let mut table: BTreeMap<String, usize> = BTreeMap::new();
        for _ in 0..300 {
            let (p, q) = (r.patch(k), r.patch(k));
            let (a, b) = (cut(k, p, r.sense()), cut(k, q, r.sense()));
            let overlap = share(k, p, q);
            if overlap > 0.0 && overlap < 1e-3 {
                continue;
            }
            let inside = |x: Patch, y: Patch| {
                let (pu, pv, _) = k.ranges();
                common(x.u, y.u, Some(pu)) >= x.u.1 - x.u.0 - 1e-12
                    && common(x.v, y.v, pv) >= x.v.1 - x.v.0 - 1e-12
            };
            for (who, x, y, truth) in [
                ("patch|patch", a.1, b.1, overlap > 0.0),
                ("rest |patch", a.2, b.1, !inside(q, p)),
                ("patch|rest ", a.1, b.2, !inside(p, q)),
                ("rest |rest ", a.2, b.2, true),
            ] {
                for eps in EPS {
                    let one = chart_region_overlap(&a.0, x, &b.0, y, at(eps));
                    let two = chart_region_overlap(&b.0, y, &a.0, x, at(eps));
                    assert_eq!(class(&one), class(&two), "{k:?} {who} {p:?} {q:?}");
                    if one.is_ok() && one != Ok(if truth { ChartOverlap::PositiveArea } else { ChartOverlap::Empty }) {
                        wrong += 1;
                        println!("WRONG {k:?} {who} {p:?} {q:?} {one:?}");
                    }
                    let says = if truth { "share" } else { "apart" };
                    *table.entry(format!("{who} {says} {}", class(&one))).or_default() += 1;
                }
            }
        }
        println!("{k:?}");
        for (row, n) in table {
            println!("    {row}: {n}");
        }
    }
    assert_eq!(wrong, 0);
}

/// A patch less the patch inside it, each storage of its two loops.
fn holed(k: Kind, hole: Patch, round: Patch, hole_is_outer: bool, mirror: bool) -> (Body<f64>, FaceKey) {
    let fan = |h| MevSite::Fan { he1: h, he2: h };
    // `cut`, its corner kept.
    let ((u0, u1), (v0, v1)) = (hole.u, hole.v);
    let sense = FaceSense::ALONG;
    let mut b = Body::<f64>::new();
    let seed = b.mvfs(k.at(u0, v0), sense).unwrap();
    let key = b.set_face_surface(seed.face, FaceSurface::New { surface: k.surface(), sense }).unwrap();
    let e1 = b
        .mev(MevSite::Lone { r#loop: seed.r#loop }, k.at(u1, v0), k.row(key, v0, u0, u1), tol())
        .unwrap();
    let e2 = b.mev(fan(e1.he_minus), k.at(u1, v1), k.col(key, u1, v0, v1), tol()).unwrap();
    let e3 = b.mev(fan(e2.he_minus), k.at(u0, v1), k.row(key, v1, u1, u0), tol()).unwrap();
    let e4 = b
        .mef(
            MefSite::Chords { he1: e3.he_minus, he2: e1.he_plus },
            k.col(key, u0, v1, v0),
            FaceSurface::Inherit,
            tol(),
        )
        .unwrap();
    let ((a0, a1), (b0, b1)) = (round.u, round.v);
    let mut step = |he, (x, y): Span, c| b.mev(fan(he), k.at(x, y), c, tol()).unwrap();
    let strut = step(e2.he_minus, (a1, v1), k.row(key, v1, u1, a1));
    let up = step(strut.he_minus, (a1, b1), k.col(key, a1, v1, b1));
    let back = step(up.he_minus, (a0, b1), k.row(key, b1, a1, a0));
    let down = step(back.he_minus, (a0, b0), k.col(key, a0, b1, b0));
    let along = step(down.he_minus, (a1, b0), k.row(key, b0, a0, a1));
    b.mef(
        MefSite::Chords { he1: along.he_minus, he2: strut.he_minus },
        k.col(key, a1, b0, v1),
        FaceSurface::Inherit,
        tol(),
    )
    .unwrap();
    let mut halves = [strut.he_plus, strut.he_minus];
    if hole_is_outer {
        halves.reverse();
    }
    b.kemr(halves[1], halves[0]).unwrap();
    if mirror {
        let n = Vec3::new(0.48, 0.6, 0.64);
        let m = geom_core::Reflection::across(Point3::new(0.3, -0.2, 0.1), n, tol()).unwrap();
        b = topo::mirror_body(&b, &m, tol()).unwrap();
    }
    topo::mint_pcurves(&mut b, tol()).unwrap();
    (b, e4.face)
}

/// A face with a ring, each storage, against patches and rests placed at
/// random: no reading may be wrong.
#[test]
fn f_a_face_with_a_ring() {
    let mut r = Rng(0xf00d);
    let mut wrong = 0;
    for k in [Torus, Sphere, Lemon, Apple, Spline] {
        let mut table: BTreeMap<String, usize> = BTreeMap::new();
        for _ in 0..120 {
            let (pu, _, (v0, v1)) = k.ranges();
            let round = Patch {
                u: (r.f(0.05, 0.15) * pu, r.f(0.45, 0.6) * pu),
                v: (v0 + r.f(0.05, 0.2) * (v1 - v0), v0 + r.f(0.6, 0.85) * (v1 - v0)),
            };
            let hole = Patch {
                u: (r.f(0.18, 0.25) * pu, r.f(0.3, 0.42) * pu),
                v: (v0 + r.f(0.25, 0.32) * (v1 - v0), v0 + r.f(0.4, 0.55) * (v1 - v0)),
            };
            let q = if r.coin() {
                // Within the hole, for sure.
                let cu = r.f(0.2, 0.8);
                let cv = r.f(0.2, 0.8);
                let (lu, lv) = (hole.u.1 - hole.u.0, hole.v.1 - hole.v.0);
                Patch {
                    u: (hole.u.0 + cu * lu * 0.8, hole.u.0 + (cu * 0.8 + 0.15) * lu),
                    v: (hole.v.0 + cv * lv * 0.8, hole.v.0 + (cv * 0.8 + 0.15) * lv),
                }
            } else {
                r.patch(k)
            };
            let over = share(k, round, q);
            let covered = common(q.u, hole.u, Some(pu)) >= q.u.1 - q.u.0 - 1e-12
                && common(q.v, hole.v, k.ranges().1) >= q.v.1 - q.v.0 - 1e-12;
            // Shares with the ringed face: with its rectangle and past its hole.
            if over > 0.0 && over < 1e-3 {
                continue;
            }
            let clipped = {
                // the part of q in the outer rectangle, whether the hole holds it
                let c = |a: Span, b: Span, p: f64| -> Vec<Span> {
                    (-2..=2).map(|n| (a.0.max(b.0 + n as f64 * p), a.1.min(b.1 + n as f64 * p))).filter(|s| s.0 < s.1).collect()
                };
                let us = c(round.u, q.u, pu);
                let vs = k.ranges().1.map_or_else(|| c(round.v, q.v, 1e9), |p| c(round.v, q.v, p));
                us.iter().any(|u| u.0 < hole.u.0 - 1e-3 || u.1 > hole.u.1 + 1e-3) && !vs.is_empty()
                    || vs.iter().any(|v| v.0 < hole.v.0 - 1e-3 || v.1 > hole.v.1 + 1e-3) && !us.is_empty()
            };
            let truth = over > 0.0 && !covered && clipped;
            let mirror = r.coin();
            let other = cut(k, q, r.sense());
            let other_body = if mirror {
                let n = Vec3::new(0.48, 0.6, 0.64);
                let m = geom_core::Reflection::across(Point3::new(0.3, -0.2, 0.1), n, tol()).unwrap();
                let mut b = topo::mirror_body(&other.0, &m, tol()).unwrap();
                topo::mint_pcurves(&mut b, tol()).unwrap();
                b
            } else {
                other.0
            };
            for hole_is_outer in [false, true] {
                let (body, face) = holed(k, hole, round, hole_is_outer, mirror);
                for (who, y, truth) in [("patch", other.1, truth)] {
                    for eps in EPS {
                        let one = chart_region_overlap(&body, face, &other_body, y, at(eps));
                        let two = chart_region_overlap(&other_body, y, &body, face, at(eps));
                        assert_eq!(one.is_ok(), two.is_ok(), "{k:?} {one:?} {two:?}");
                        if one.is_ok() && one != Ok(if truth { ChartOverlap::PositiveArea } else { ChartOverlap::Empty }) {
                            wrong += 1;
                            println!("WRONG {k:?} hole outer {hole_is_outer} mirror {mirror} hole {hole:?} round {round:?} q {q:?} {one:?}");
                        }
                        let says = if truth { "share" } else { "apart" };
                        *table.entry(format!("hole is outer {hole_is_outer:5} {who} {says} {}", class(&one))).or_default() += 1;
                    }
                }
            }
        }
        println!("{k:?}");
        for (row, n) in table {
            println!("    {row}: {n}");
        }
    }
    assert_eq!(wrong, 0);
}

/// A patch and a rest whose loop is thin, at three bands and in both orders.
#[test]
fn g_a_thin_loop() {
    for k in EVERY {
        let (pu, _, (v0, v1)) = k.ranges();
        let s = |a: Span, b: Span| Patch {
            u: (a.0 * pu, a.1 * pu),
            v: (v0 + b.0 * (v1 - v0), v0 + b.1 * (v1 - v0)),
        };
        let wide = cut(k, s((0.2, 0.42), (0.3, 0.62)), FaceSense::ALONG);
        for thin in [3e-8, 3e-7, 3e-6, 3e-5, 3e-4] {
            let p = s((0.25, 0.4), (0.45, 0.45 + thin));
            let built = std::panic::catch_unwind(|| cut(k, p, FaceSense::ALONG));
            let Ok(t) = built else {
                println!("{k:?} thin {thin:e}: not built");
                continue;
            };
            for eps in EPS {
                let two = |x: (&Body<f64>, FaceKey), y: (&Body<f64>, FaceKey)| {
                    let a = class(&chart_region_overlap(x.0, x.1, y.0, y.1, at(eps)));
                    let b = class(&chart_region_overlap(y.0, y.1, x.0, x.1, at(eps)));
                    if a == b { a } else { format!("{a} / {b}") }
                };
                println!(
                    "{k:?} thin {thin:e} eps {eps:e}: thin patch|wide {} thin rest|wide {} thin patch|wide rest {} thin rest|wide rest {}",
                    two((&t.0, t.1), (&wide.0, wide.1)),
                    two((&t.0, t.2), (&wide.0, wide.1)),
                    two((&t.0, t.1), (&wide.0, wide.2)),
                    two((&t.0, t.2), (&wide.0, wide.2)),
                );
            }
        }
    }
}

/// A corner at a sphere's pole: the loop's chart image runs along the pole's
/// row.
#[test]
fn h_a_corner_at_a_pole() {
    let k = Sphere;
    for sense in [FaceSense::ALONG, FaceSense::AGAINST] {
        let (v0, top) = (0.4, PI / 2.0);
        let (u0, u1) = (0.3, 1.5);
        let mut b = Body::<f64>::new();
        let seed = b.mvfs(k.at(u0, v0), sense).unwrap();
        let key = b.set_face_surface(seed.face, FaceSurface::New { surface: k.surface(), sense }).unwrap();
        let fan = |h| MevSite::Fan { he1: h, he2: h };
        let e1 = b
            .mev(MevSite::Lone { r#loop: seed.r#loop }, k.at(u1, v0), k.row(key, v0, u0, u1), tol())
            .unwrap();
        let e2 = b.mev(fan(e1.he_minus), k.at(u1, top), k.col(key, u1, v0, top), tol()).unwrap();
        let e3 = b
            .mef(
                MefSite::Chords { he1: e2.he_minus, he2: e1.he_plus },
                k.col(key, u0, top, v0),
                FaceSurface::Inherit,
                tol(),
            )
            .unwrap();
        println!("minted {:?}", topo::mint_pcurves(&mut b, tol()).map(|_| ()));
        let other = cut(k, Patch { u: (0.5, 1.2), v: (0.6, 1.0) }, FaceSense::ALONG);
        for (what, f) in [("seed", seed.face), ("other", e3.face)] {
            let one = chart_region_overlap(&b, f, &other.0, other.1, band());
            println!("{sense:?} {what}: {one:?}");
        }
    }
}

/// A sphere's rest whose poles are vertices, as tier 3 asks: each pole at the
/// end of a strut from the loop.
#[test]
fn i_a_rest_with_its_poles_as_vertices() {
    for k in [Sphere, Lemon, Apple] {
        let top = match k {
            Sphere => PI / 2.0,
            Lemon => (0.4f64).acos(),
            _ => (-0.4f64).acos(),
        };
        let p = Patch { u: (1.4, 2.6), v: (0.2, 0.7) };
        for sense in [FaceSense::ALONG, FaceSense::AGAINST] {
            let (mut b, patch, rest) = cut(k, p, sense);
            let key = b.get_face(rest).unwrap().surface;
            for (u, v, pole) in [(p.u.0, p.v.1, top), (p.u.0, p.v.0, -top)] {
                let q = k.at(u, v);
                let from = b
                    .half_edges()
                    .find(|(h, _)| {
                        b.face_of_half_edge(*h) == Some(rest) && {
                            let at = b.vertex_points().find(|(vk, _)| *vk == b.get_half_edge(*h).unwrap().start);
                            at.is_some_and(|(_, w)| (w - q).norm() < 1e-9)
                        }
                    })
                    .map(|(h, _)| h);
                let Some(from) = from else { println!("no corner"); continue };
                let r = b.mev(MevSite::Fan { he1: from, he2: from }, k.at(u, pole), k.col(key, u, v, pole), tol());
                if let Err(e) = &r {
                    println!("{k:?} strut refused {}", format!("{e:?}").chars().take(200).collect::<String>());
                }
            }
            println!("minted {:?}", topo::mint_pcurves(&mut b, tol()).map(|_| ()).map_err(|e| format!("{e:?}").chars().take(200).collect::<String>()));
            let said = topo::validate::validate_geometric(&b, tol()).err().unwrap_or_default();
            println!("tier 3: {:?}", said.iter().map(says).filter(|s| !s.contains("Scaffold")).collect::<Vec<_>>());
            let other = cut(k, Patch { u: (3.4, 4.2), v: (0.2, 0.5) }, FaceSense::ALONG);
            println!(
                "{k:?} {sense:?}: rest|patch {} patch|patch {}",
                class(&chart_region_overlap(&b, rest, &other.0, other.1, band())),
                class(&chart_region_overlap(&b, patch, &other.0, other.1, band())),
            );
        }
    }
}
