//! The claims' rows: the parent row's probes answered at the doors, the
//! doors' soundness against true stand-offs, every refusal reached
//! through a public door, and the uses' checks.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom::cover::Cover;
use geom::{Curve3, Frame, Surface};
use geom_core::{Band, NonzeroSign, Point3, Tol, UnitVec3, Vec3};
use test_utils::fuzz;

use super::*;

geom_core::decisions! {
    /// What the rows ask the claims' doors under.
    pub enum RowsRead {
        /// The far end of an every-point range.
        Far,
        /// Its floor.
        Floor,
        /// A known point's reading.
        Some,
        /// Every point on one side.
        Side,
    }
}

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// The All door, decided as the rows' own names.
fn all(
    reach: &Arc<Reach<f64>>,
    against: &Surface<f64>,
    band: Band,
) -> Result<All<f64>, AllRefused> {
    all_points_as(reach, against, [RowsRead::Far, RowsRead::Floor], band)
}

/// The Some door, decided as the rows' own name.
fn some(
    reach: &Reach<f64>,
    point: KnownPoint<f64>,
    against: &Surface<f64>,
    band: Band,
) -> Result<SomeNonzero<f64>, SomeRefused> {
    some_point_as(reach, point, against, RowsRead::Some, band)
}

fn p(x: f64, y: f64, z: f64) -> Point3<f64> {
    Point3::new(x, y, z)
}

fn frame(o: Point3<f64>, axis: Vec3<f64>) -> Frame<f64> {
    let axis = axis.normalize();
    Frame::new(o, axis, axis.orthonormal_basis().0)
}

fn plane(o: Point3<f64>, n: Vec3<f64>) -> Surface<f64> {
    Surface::Plane { frame: frame(o, n) }
}

fn sphere(o: Point3<f64>, r: f64) -> Surface<f64> {
    Surface::Sphere {
        frame: frame(o, Vec3::new(0.0, 0.0, 1.0)),
        radius: geom::Radius::fixture_at(r, Tol::witness()),
    }
}

fn cylinder(o: Point3<f64>, axis: Vec3<f64>, r: f64) -> Surface<f64> {
    Surface::Cylinder {
        frame: frame(o, axis),
        radius: geom::Radius::fixture_at(r, Tol::witness()),
    }
}

fn line(a: Point3<f64>, b: Point3<f64>) -> (Curve3<f64>, (f64, f64)) {
    let (dir, len) = UnitVec3::chord(b - a);
    (Curve3::line(a, dir), (0.0, len))
}

fn span(a: Point3<f64>, b: Point3<f64>) -> Arc<Reach<f64>> {
    let (c, s) = line(a, b);
    Arc::new(Reach::of_span(&c, s).unwrap())
}

/// The circle of radius `r` about `axis` through `o`, whole.
fn circle(o: Point3<f64>, axis: Vec3<f64>, r: f64) -> (Curve3<f64>, Arc<Reach<f64>>) {
    let axis = axis.normalize();
    let c = Curve3::circle(
        o,
        axis,
        geom_core::Size::fixture(r),
        axis.orthonormal_basis().0,
    );
    let reach = Arc::new(Reach::of_span(&c, (0.0, std::f64::consts::TAU)).unwrap());
    (c, reach)
}

/// **A planar polygon face as its region**: its cover the convex hull of
/// its line edges, as a plane face's cover is, its vertices and its edges'
/// points known on it.
fn polygon(vs: &[Point3<f64>]) -> Arc<Reach<f64>> {
    let edges: Vec<_> = (0..vs.len())
        .map(|i| line(vs[i], vs[(i + 1) % vs.len()]))
        .collect();
    let cover = edges
        .iter()
        .map(|(c, (t0, t1))| {
            c.cover_over(geom::cover::ParamWindow::new(*t0, *t1))
                .unwrap()
        })
        .reduce(Cover::hull)
        .unwrap()
        .convex();
    let refs: Vec<_> = edges.iter().map(|(c, s)| (c, *s)).collect();
    Arc::new(Reach::of_face_region(cover, vs, &refs).unwrap())
}

/// **The one-sided door over a face**: the hinged slab lies on the far
/// vertices' side of the turned plane, hinge included, at any tilt; the
/// other side holds only while the far vertices are within the zero, and
/// between the zero and the escalation is refused in band. A plane turned
/// about the slab's middle leaves it on neither side. So with a rim
/// against the plane it touches, and against one through its middle.
#[test]
fn a_face_is_on_a_side_or_zero_where_its_cover_is() {
    let band = band();
    let on = |reach: &Arc<Reach<f64>>, against: &Surface<f64>, side| {
        all_points_on_side_as(reach, against, side, RowsRead::Side, band)
    };
    let (below, above) = (NonzeroSign::Negative, NonzeroSign::Positive);
    for k in [0.0, 0.5, 5.0, 50.0, 1e6] {
        let (face, turned) = slab(k);
        let claim = on(&face, &turned, below).unwrap();
        assert_eq!((claim.side(), claim.band()), (below, band), "k = {k}");
        assert!(Arc::ptr_eq(claim.reach(), &face), "k = {k}: its reach");
        assert!(
            claim.against().shares_content_by(&turned, |a, b| a == b),
            "k = {k}: its carrier"
        );
        let other = on(&face, &turned, above);
        assert!(
            match k {
                0.0 | 0.5 => other.is_ok(),
                5.0 => matches!(other, Err(OnSideRefused::InBand(_))),
                _ => matches!(other, Err(OnSideRefused::NotProved(_))),
            },
            "k = {k}, the other side: {other:?}"
        );
    }
    let (face, _) = slab(0.0);
    let eps = band.zero();
    let halved = plane(p(0.0, 0.5, 0.0), Vec3::new(0.0, -100.0 * eps, 1.0));
    let (_, rim) = circle(Point3::origin(), Vec3::new(0.0, 0.0, 1.0), 1.0);
    let touching = plane(p(1.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0));
    let through = plane(Point3::origin(), Vec3::new(1.0, 0.0, 0.0));
    for (reach, against, on_below) in [
        (&face, &halved, false),
        (&rim, &touching, true),
        (&rim, &through, false),
    ] {
        assert_eq!(on(reach, against, below).is_ok(), on_below);
        assert!(matches!(
            on(reach, against, above),
            Err(OnSideRefused::NotProved(_))
        ));
    }
    let ball = Arc::new(Reach::Ball(face.ball()));
    assert!(matches!(
        on(&ball, &through, below),
        Err(OnSideRefused::NoRegion)
    ));
}

/// The known point standing at `at`, matched as the doors match it.
fn known(reach: &Reach<f64>, at: Point3<f64>) -> KnownPoint<f64> {
    *reach
        .known()
        .iter()
        .find(|k| crate::extent::same_point(k.point(), at))
        .unwrap_or_else(|| panic!("{at:?} is known on the reach"))
}

/// **The hinged slab**: a face 100 along `x` and 1 deep along `y`,
/// against the plane through its long side turned `k·ε` per unit of
/// depth about it. Its vertices `(x, 1)` stand `k·ε` off.
fn slab(k: f64) -> (Arc<Reach<f64>>, Surface<f64>) {
    let eps = band().zero();
    let face = polygon(&[
        p(0.0, 0.0, 0.0),
        p(100.0, 0.0, 0.0),
        p(100.0, 1.0, 0.0),
        p(0.0, 1.0, 0.0),
    ]);
    let turned = plane(Point3::origin(), Vec3::new(0.0, -k * eps, 1.0));
    (face, turned)
}

/// **The hinged slab answers at the doors** (the parent row's split
/// probe): at `k = 0` and `0.5` the cover's range reads every point
/// within the band, `AllZero`, held against the turned plane at the band;
/// at `k = 50` the far vertices stand `50ε` off, a `SomeNonzero` at one
/// with its side, while the All door refuses (the near side is on the
/// hinge) and the hinge's vertex reads Zero; at `k = 1.5` the All door
/// refuses (its far row stands past the band's zero), and at `k = 5` both
/// doors refuse in band.
#[test]
fn the_hinged_slab_answers_at_the_doors() {
    let band = band();
    for k in [0.0, 0.5] {
        let (face, turned) = slab(k);
        match all(&face, &turned, band) {
            Ok(All::Zero(claim)) => {
                assert!(
                    claim.against().shares_content_by(&turned, |a, b| a == b),
                    "k = {k}: its carrier"
                );
                assert_eq!(claim.band(), band, "k = {k}: its band");
            }
            other => panic!("k = {k}: the slab's range reads AllZero: {other:?}"),
        }
    }
    let (face, turned) = slab(50.0);
    assert!(
        matches!(all(&face, &turned, band), Err(AllRefused::InBand(_))),
        "k = 50: the face meets the plane along its hinge, so no claim about every point holds"
    );
    let far = known(&face, p(100.0, 1.0, 0.0));
    let claim = some(&face, far, &turned, band).unwrap();
    assert_eq!(
        claim.side(),
        Some(NonzeroSign::Negative),
        "k = 50: the far vertex's side"
    );
    assert!(
        (claim.floor() - 50.0 * band.zero()).abs() < 1e-3 * band.zero(),
        "k = 50: the far vertex stands 50ε off: {}",
        claim.floor()
    );
    assert_eq!(claim.band(), band, "k = 50: the Some claim's band");
    assert!(
        claim.against().shares_content_by(&turned, |a, b| a == b),
        "k = 50: its carrier"
    );
    let near = known(&face, p(0.0, 0.0, 0.0));
    assert!(
        matches!(some(&face, near, &turned, band), Err(SomeRefused::Zero(_))),
        "k = 50: the hinge's vertex stands on the plane"
    );
    let (face, turned) = slab(1.5);
    assert!(
        matches!(all(&face, &turned, band), Err(AllRefused::InBand(_))),
        "k = 1.5: the far vertices 1.5ε off are past the band's zero, so the far row is no Zero"
    );
    let (face, turned) = slab(5.0);
    assert!(
        matches!(all(&face, &turned, band), Err(AllRefused::InBand(_))),
        "k = 5: the far vertices stand in the band"
    );
    let far = known(&face, p(0.0, 1.0, 0.0));
    assert!(
        matches!(some(&face, far, &turned, band), Err(SomeRefused::InBand(_))),
        "k = 5: a far vertex's 5ε is in the band"
    );
}

/// **The strip and tool answer at the doors** (the boolean probe): the
/// tool 80 by 0.6 resting on the strip's plane, turned `0.5ε` per unit
/// about the strip's side, stands within `0.3ε` of it over its face:
/// `AllZero` by the cover's range.
#[test]
fn the_strip_and_tool_answer_at_the_doors() {
    let band = band();
    let t = 0.5 * band.zero();
    let tool = polygon(&[
        p(0.0, 0.0, 0.0),
        p(80.0, 0.0, 0.0),
        p(80.0, 0.6, 0.6 * t),
        p(0.0, 0.6, 0.6 * t),
    ]);
    let strip = plane(Point3::origin(), Vec3::new(0.0, 0.0, 1.0));
    assert!(
        matches!(all(&tool, &strip, band), Ok(All::Zero(_))),
        "the tool's range reads AllZero"
    );
}

/// **The long cylinder grazed about its seam ruling** (the curved
/// probe): the cylinder of radius 1 about `y`, 100 long, its seam ruling
/// at `x = 1, z = 0`; the plane holding the ruling, turned `0.2ε` about
/// it off the tangent plane there. The seam ruling is `AllZero` against
/// the plane and against the cylinder carrier, read from the axis; the
/// end circle meets the plane at the seam and stands 2 off across the
/// wall, so the All door refuses and its point across the wall is a
/// `SomeNonzero` on the side away from the plane's normal.
#[test]
fn the_grazed_cylinder_answers_at_the_doors() {
    let band = band();
    let graze = plane(p(1.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.2 * band.zero()));
    let seam = span(p(1.0, 0.0, 0.0), p(1.0, 100.0, 0.0));
    assert!(matches!(all(&seam, &graze, band), Ok(All::Zero(_))));
    let wall = cylinder(Point3::origin(), Vec3::new(0.0, 1.0, 0.0), 1.0);
    assert!(
        matches!(all(&seam, &wall, band), Ok(All::Zero(_))),
        "the seam ruling lies on the cylinder"
    );
    let (_, end) = circle(Point3::origin(), Vec3::new(0.0, 1.0, 0.0), 1.0);
    assert!(
        matches!(all(&end, &graze, band), Err(AllRefused::InBand(_))),
        "the end circle meets the plane and stands off it"
    );
    let across = *end
        .known()
        .iter()
        .min_by(|a, b| a.point().x.total_cmp(&b.point().x))
        .unwrap();
    assert!(
        (across.point() - p(-1.0, 0.0, 0.0)).norm() < 1e-12,
        "{across:?} is across the wall"
    );
    let claim = some(&end, across, &graze, band).unwrap();
    assert_eq!(claim.side(), Some(NonzeroSign::Negative));
    assert!((claim.floor() - 2.0).abs() < 1e-9, "{}", claim.floor());
}

/// **An All claim over a curved reach**: a circle of radius 2 about a
/// unit sphere's centre stands 1 outside it at every point (`AllOnSide`,
/// positive, floor 1); a circle of radius 1 about a unit cylinder's axis
/// lies on it (`AllZero`); the same circle against a sphere of radius 2
/// about its centre stands 1 inside (`AllOnSide`, negative).
#[test]
fn an_all_claim_holds_over_a_curved_reach() {
    let band = band();
    let o = p(0.3, -0.2, 0.7);
    let (_, outer) = circle(o, Vec3::new(0.2, 0.1, 1.0), 2.0);
    match all(&outer, &sphere(o, 1.0), band) {
        Ok(All::Nonzero(c)) => {
            assert_eq!(c.side(), NonzeroSign::Positive);
            assert!((c.floor() - 1.0).abs() < 1e-12, "{}", c.floor());
        }
        other => panic!("the outer circle stands off the sphere: {other:?}"),
    }
    let axis = Vec3::new(0.2, 0.1, 1.0);
    let (_, ring) = circle(o, axis, 1.0);
    assert!(
        matches!(all(&ring, &cylinder(o, axis, 1.0), band), Ok(All::Zero(_))),
        "the ring lies on the cylinder"
    );
    match all(&ring, &sphere(o, 2.0), band) {
        Ok(All::Nonzero(c)) => {
            assert_eq!(c.side(), NonzeroSign::Negative);
            assert!((c.floor() - 1.0).abs() < 1e-12, "{}", c.floor());
        }
        other => panic!("the ring stands inside the larger sphere: {other:?}"),
    }
}

/// **An `AllOnSide` holds the margin its floor was decided at**: a
/// segment from 1 to 2 above a plane reads its floor 1 and far end 2, and
/// the claim's margin is the floor's 1, not the far row's 2.
#[test]
fn an_all_on_side_holds_its_floors_margin() {
    let ground = plane(Point3::origin(), Vec3::new(0.0, 0.0, 1.0));
    let seg = span(p(0.0, 0.0, 1.0), p(0.0, 0.0, 2.0));
    let Ok(All::Nonzero(apart)) = all(&seg, &ground, band()) else {
        panic!("the segment stands above the plane")
    };
    assert_eq!(apart.floor(), 1.0);
    let read = |x: f64| x.sign_within(band()).unwrap().margin;
    assert_eq!(apart.margin(), read(1.0), "the floor's margin");
    assert_ne!(apart.margin(), read(2.0), "not the far row's");
}
/// A carrier of each kind the All door bounds, drawn at random.
fn carrier(rng: &mut fuzz::Rng) -> (Surface<f64>, &'static str) {
    let o = p(
        rng.range(-3.0, 3.0),
        rng.range(-3.0, 3.0),
        rng.range(-3.0, 3.0),
    );
    let a = Vec3::new(
        rng.range(-1.0, 1.0),
        rng.range(-1.0, 1.0),
        rng.range(-1.0, 1.0),
    ) + Vec3::new(0.0, 0.0, 0.1);
    let r = rng.range(0.5, 4.0);
    match rng.below(5) {
        0 => (plane(o, a), "plane"),
        1 => (
            Surface::Sphere {
                frame: frame(o, a),
                radius: geom::Radius::fixture_at(r, Tol::witness()),
            },
            "sphere",
        ),
        2 => (
            Surface::Cylinder {
                frame: frame(o, a),
                radius: geom::Radius::fixture_at(r, Tol::witness()),
            },
            "cylinder",
        ),
        3 => (
            Surface::Cone(geom::Cone::at_apex(
                frame(o, a),
                geom::ConeSlope::fixture_half_angle(rng.range(0.1, 1.4)),
            )),
            "cone",
        ),
        _ => (
            Surface::Torus {
                frame: frame(o, a),
                ring: geom::RingTorus::fixture(r + rng.range(0.2, 3.0), r, Tol::witness()),
            },
            "torus",
        ),
    }
}

/// **A point's true signed stand-off**, read apart from the door: on the
/// cone the nearest of its two generator rays in the point's meridian
/// half-plane, on the torus the distance from the nearest point of its
/// core circle.
fn true_stand_off(s: &Surface<f64>, q: Point3<f64>) -> f64 {
    let of = |f: &Frame<f64>| (f.origin(), f.axis_unit().get());
    let (o, a) = match s {
        Surface::Plane { frame }
        | Surface::Sphere { frame, .. }
        | Surface::Cylinder { frame, .. }
        | Surface::Torus { frame, .. } => of(frame),
        Surface::Cone(cone) => (cone.apex(), cone.axis()),
        _ => unreachable!(),
    };
    let w = q - o;
    let h = w.dot(a);
    let off = w - a * h;
    match s {
        Surface::Plane { .. } => h,
        Surface::Sphere { radius, .. } => w.norm() - radius.get(),
        Surface::Cylinder { radius, .. } => off.norm() - radius.get(),
        Surface::Cone(cone) => {
            let alpha = cone.slope().half_angle();
            let v = (off.norm(), h);
            let ray = |g: (f64, f64)| {
                let t = (v.0 * g.0 + v.1 * g.1).max(0.0);
                ((v.0 - t * g.0).powi(2) + (v.1 - t * g.1).powi(2)).sqrt()
            };
            let d = ray((alpha.sin(), alpha.cos())).min(ray((alpha.sin(), -alpha.cos())));
            if v.0 > h.abs() * alpha.tan() { d } else { -d }
        }
        Surface::Torus { ring, .. } => {
            let nearest = o + off.normalize() * ring.major_radius();
            (q - nearest).norm() - ring.minor_radius()
        }
        _ => unreachable!(),
    }
}

/// A region drawn at random, with points of it to sample: a segment, a
/// circle arc, or a convex planar face.
fn region(rng: &mut fuzz::Rng) -> (Arc<Reach<f64>>, Vec<Point3<f64>>, &'static str) {
    let pt = |rng: &mut fuzz::Rng| {
        p(
            rng.range(-6.0, 6.0),
            rng.range(-6.0, 6.0),
            rng.range(-6.0, 6.0),
        )
    };
    let lerp = |a: Point3<f64>, b: Point3<f64>, t: f64| a + (b - a) * t;
    match rng.below(3) {
        0 => {
            let (a, b) = (pt(rng), pt(rng));
            let (c, span) = line(a, b);
            let samples = (0..=64).map(|i| lerp(a, b, f64::from(i) / 64.0)).collect();
            (
                Arc::new(Reach::of_span(&c, span).unwrap()),
                samples,
                "segment",
            )
        }
        1 => {
            let axis = Vec3::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), 1.0);
            let u = axis.orthonormal_basis().0;
            let c = Curve3::circle(
                pt(rng),
                axis.normalize(),
                geom_core::Size::fixture(rng.range(0.3, 5.0)),
                u,
            );
            let (t0, t1) = (rng.range(-3.0, 3.0), 0.0);
            let t1 = t1 + t0 + rng.range(0.1, 6.0);
            let samples = (0..=64)
                .map(|i| c.eval(t0 + (t1 - t0) * f64::from(i) / 64.0))
                .collect();
            (
                Arc::new(Reach::of_span(&c, (t0, t1)).unwrap()),
                samples,
                "arc",
            )
        }
        _ => {
            let (a, b, c) = (pt(rng), pt(rng), pt(rng));
            let d = lerp(lerp(a, c, 0.5), b, -rng.range(0.0, 0.8));
            let face = polygon(&[a, b, c, d]);
            let samples: Vec<_> = (0..64)
                .map(|_| {
                    let w = [rng.unit(), rng.unit(), rng.unit(), rng.unit()];
                    let s: f64 = w.iter().sum();
                    let v = (a - Point3::origin()) * w[0]
                        + (b - Point3::origin()) * w[1]
                        + (c - Point3::origin()) * w[2]
                        + (d - Point3::origin()) * w[3];
                    Point3::origin() + v / s
                })
                .chain([a, b, c, d])
                .collect();
            (face, samples, "face")
        }
    }
}

/// The slack a true stand-off may stand past a bound by: the rounding of
/// the reads (a few products and a square root of coordinates of this
/// size), 64 ulps of the scale. At the scales drawn here (up to about
/// 20) it is under 3e-13, below the band's zero at every run's ε down to
/// 1e-12.
fn slack(scale: f64) -> f64 {
    64.0 * f64::EPSILON * scale
}

/// **The All door's bound holds every point's true stand-off; the Some
/// door's read is a point's true stand-off** (counterexample search).
/// Over random segments, arcs and convex planar faces against random
/// planes, spheres, cylinders, cones and tori: every sampled point's true
/// stand-off ([`true_stand_off`], read apart from the door) lies in the
/// cover's range; where the door decides `AllOnSide`, every sampled
/// point stands past its floor on its side, and its conversion at each
/// known point holds that floor; at each known point the Some door's
/// floor is the point's true distance, to the reads' rounding, with its
/// side. The outcomes are counted and printed: random poses decide
/// `AllOnSide` and refuse, and do not draw `AllZero`, whose witnesses
/// are the static probes above.
#[test]
fn the_doors_bounds_hold_every_sampled_point() {
    let mut rng = fuzz::start("claim_doors_hold");
    let band = band();
    let (mut nonzero, mut zero, mut refused, mut points) = (0, 0, 0, 0);
    for case in 0..fuzz::scaled(300) {
        let (reach, samples, shape) = region(&mut rng);
        let (s, kind) = carrier(&mut rng);
        let label = format!("case {case}: {shape} against a {kind}; {}", fuzz::replay());
        let cover = reach.region().unwrap().held();
        let (lo, hi) = cover.stand_off_range(&s).unwrap();
        let scale = samples
            .iter()
            .map(|q| (*q - Point3::origin()).norm())
            .fold(10.0, f64::max);
        for &q in &samples {
            let d = true_stand_off(&s, q);
            assert!(
                lo - slack(scale) <= d && d <= hi + slack(scale),
                "{label}: {q:?} stands {d:e}, outside the range [{lo:e}, {hi:e}]"
            );
        }
        match all(&reach, &s, band) {
            Ok(All::Nonzero(claim)) => {
                nonzero += 1;
                let sign = if claim.side() == NonzeroSign::Positive {
                    1.0
                } else {
                    -1.0
                };
                for &q in &samples {
                    let d = true_stand_off(&s, q) * sign;
                    assert!(
                        d >= claim.floor() - slack(scale),
                        "{label}: {q:?} stands {d:e} on the claim's side, below its floor {:e}",
                        claim.floor()
                    );
                }
                for &k in reach.known() {
                    let at = claim.at(k).unwrap();
                    let d = true_stand_off(&s, k.point()) * sign;
                    assert!(
                        d >= at.floor() - slack(scale),
                        "{label}: the conversion's floor"
                    );
                }
            }
            Ok(All::Zero(_)) => zero += 1,
            Err(_) => refused += 1,
        }
        for &k in reach.known() {
            let d = true_stand_off(&s, k.point());
            if let Ok(claim) = some(&reach, k, &s, band) {
                points += 1;
                assert!(
                    (claim.floor() - d.abs()).abs() <= slack(scale),
                    "{label}: the Some floor {:e} against the true {d:e}",
                    claim.floor()
                );
                let side = if d > 0.0 {
                    NonzeroSign::Positive
                } else {
                    NonzeroSign::Negative
                };
                assert_eq!(claim.side(), Some(side), "{label}: the Some side");
            }
        }
    }
    println!(
        "[claim_doors_hold] AllOnSide {nonzero}, AllZero {zero}, refused {refused}; SomeNonzero {points}"
    );
}

/// **A spindle sheet's and a spline's reads are bounds from below,
/// unsigned**: the Some door's floor at a point is at most the point's
/// distance from the sheet, sampled densely along its meridian arc, and
/// carries no side; a point on the sheet shows nothing
/// (`SomeRefused::NothingShown`, not a Zero); a spline patch's floor at
/// a point 1 above the unit square it spans is at most 1; the All door
/// has no range over either (`AllRefused::NoBound`).
#[test]
fn an_unsigned_read_is_below_the_distance_and_has_no_side() {
    let band = band();
    let (big, small) = (0.6, 1.0);
    let sheet = Surface::Spindle {
        frame: frame(Point3::origin(), Vec3::new(0.0, 0.0, 1.0)),
        sheet: geom::SpindleSheet::fixture(big, small, Tol::witness()),
    };
    let apex = (small * small - big * big).sqrt();
    let meridian: Vec<(f64, f64)> = (0..=20_000)
        .map(|i| {
            let v = std::f64::consts::PI * (2.0 * f64::from(i) / 20_000.0 - 1.0);
            (big + small * v.cos(), small * v.sin())
        })
        .filter(|&(rho, _)| rho >= 0.0)
        .chain([(0.0, apex), (0.0, -apex)])
        .collect();
    let corners = [
        p(3.0, 0.0, 0.0),
        p(0.2, 0.0, 0.1),
        p(0.0, 2.0, 2.5),
        p(-0.5, -0.5, -0.4),
    ];
    let face = polygon(&corners);
    for &k in face.known() {
        let q = k.point();
        let (rho, h) = ((q.x * q.x + q.y * q.y).sqrt(), q.z);
        let sampled = meridian
            .iter()
            .map(|&(r, z)| ((rho - r).powi(2) + (h - z).powi(2)).sqrt())
            .fold(f64::INFINITY, f64::min);
        match some(&face, k, &sheet, band) {
            Ok(claim) => {
                assert!(
                    claim.floor() <= sampled + 1e-9,
                    "{q:?}: {} past {sampled}",
                    claim.floor()
                );
                assert_eq!(claim.side(), None, "{q:?}: an unsigned read has no side");
            }
            Err(SomeRefused::NothingShown(_) | SomeRefused::InBand(_)) => {
                assert!(sampled < 1e-3, "{q:?}: refused, yet {sampled} off")
            }
            Err(other) => panic!("{q:?}: {other:?}"),
        }
    }
    assert!(matches!(all(&face, &sheet, band), Err(AllRefused::NoBound)));
    let on = p(big + small, 0.0, 0.0);
    let touching = polygon(&[on, p(3.0, 1.0, 0.0), p(3.0, -1.0, 0.0)]);
    assert!(
        matches!(
            some(&touching, known(&touching, on), &sheet, band),
            Err(SomeRefused::NothingShown(_))
        ),
        "a point on the sheet: its bound from below shows nothing"
    );
    let k = || geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let control = vec![
        p(0.0, 0.0, 0.0),
        p(0.0, 1.0, 0.0),
        p(1.0, 0.0, 0.0),
        p(1.0, 1.0, 0.0),
    ];
    let patch = Surface::Nurbs(Arc::new(
        geom::NurbsSurface::new(k(), k(), control, vec![1.0; 4]).unwrap(),
    ));
    let twisted = Surface::Nurbs(Arc::new(
        geom::NurbsSurface::new(
            k(),
            k(),
            vec![
                p(0.0, 0.0, 0.0),
                p(0.0, 1.0, 1.0),
                p(1.0, 0.0, 1.0),
                p(1.0, 1.0, 0.0),
            ],
            vec![1.0; 4],
        )
        .unwrap(),
    ));
    let off = p(0.5, 0.5, 2.0);
    let beside = polygon(&[off, p(5.0, 5.0, 2.0), p(5.0, 6.0, 2.0)]);
    let curved = some(&beside, known(&beside, off), &twisted, band).unwrap();
    let sampled = (0..=100)
        .flat_map(|a| (0..=100).map(move |b| (f64::from(a) / 100.0, f64::from(b) / 100.0)))
        .map(|(u, v)| {
            // The bilinear patch through the four corners at (u, v).
            let z = u * (1.0 - v) + (1.0 - u) * v;
            ((u - 0.5).powi(2) + (v - 0.5).powi(2) + (z - 2.0).powi(2)).sqrt()
        })
        .fold(f64::INFINITY, f64::min);
    assert!(
        curved.floor() <= sampled + 1e-12,
        "the twisted patch's floor {} is past the point's sampled distance {sampled}",
        curved.floor()
    );
    let above = p(0.5, 0.5, 1.0);
    let lifted = polygon(&[above, p(5.0, 5.0, 1.0), p(5.0, 6.0, 1.0)]);
    let claim = some(&lifted, known(&lifted, above), &patch, band).unwrap();
    assert_eq!(claim.side(), None);
    assert!(
        claim.floor() <= 1.0 + 1e-12,
        "the patch's floor {} is past the point's distance 1",
        claim.floor()
    );
    assert!(matches!(
        all(&lifted, &patch, band),
        Err(AllRefused::NoBound)
    ));
}

/// **A claim is used where it holds and at points its reach knows**:
///
/// - an All claim stands over a part whose own range lies in the
///   claim's, ends included and compared exactly (the slab's half; a part
///   reaching the floor exactly, and one 2.5e-15 inside it), and not over
///   one that reaches past it at the low end (by 1e-15), at the high end,
///   or across a turned plane;
/// - `AllOnSide::at` takes a point its reach lists and not another
///   reach's; the Some door reads a point its reach lists and not
///   another's (`NotKnown`); a `SomeNonzero` stands over a reach that
///   lists its point and not over one that does not;
/// - a reach's cover holds every point placed on it: a vertex handed
///   outside the cover it was handed is in the range the door reads;
/// - a vertex that is not a finite number is refused where it would be
///   placed (`NotAPoint`), and a finite point against a spline with no
///   cover (its net not finite) is `NoDistance`;
/// - no door serves a reach that holds no cover (`NoRegion`: a measured
///   length, a ball).
#[test]
fn a_claim_is_used_only_where_it_holds() {
    let band = band();
    let (face, turned) = slab(0.5);
    let Ok(All::Zero(zero)) = all(&face, &turned, band) else {
        panic!("the slab reads AllZero")
    };
    let half = polygon(&[
        p(0.0, 0.0, 0.0),
        p(50.0, 0.0, 0.0),
        p(50.0, 1.0, 0.0),
        p(0.0, 1.0, 0.0),
    ]);
    let wider = polygon(&[
        p(0.0, 0.0, 0.0),
        p(100.0, 0.0, 0.0),
        p(100.0, 30.0, 0.0),
        p(0.0, 30.0, 0.0),
    ]);
    assert!(zero.over(&half).is_some(), "the slab's half");
    assert!(zero.over(&face).is_some(), "the slab itself");
    assert!(
        zero.over(&wider).is_none(),
        "a face 30 deep reaches past the turned plane's range"
    );

    let ground = plane(Point3::origin(), Vec3::new(0.0, 0.0, 1.0));
    let seg = span(p(0.0, 0.0, 1.0), p(0.0, 0.0, 2.0));
    let Ok(All::Nonzero(apart)) = all(&seg, &ground, band) else {
        panic!("the segment stands above the plane")
    };
    let part = |z0: f64, z1: f64| {
        Arc::new(Reach::of_cover(
            Cover::segment(p(0.0, 0.0, z0), p(0.0, 0.0, z1)).unwrap(),
        ))
    };
    assert!(apart.over(&part(1.0, 2.0)).is_some(), "the ends themselves");
    assert!(
        apart.over(&part(1.0 + 2.5e-15, 1.5)).is_some(),
        "inside by 2.5e-15"
    );
    assert!(
        apart.over(&part(1.0 - 1e-15, 2.0)).is_none(),
        "below the floor by 1e-15"
    );
    assert!(apart.over(&part(1.5, 3.0)).is_none(), "past the high end");

    let beside = polygon(&[p(0.0, 2.0, 0.0), p(1.0, 2.0, 0.0), p(1.0, 3.0, 0.0)]);
    let other = beside.known()[0];
    let lifted = plane(p(0.0, 0.0, -1.0), Vec3::new(0.0, 0.0, 1.0));
    let Ok(All::Nonzero(above)) = all(&face, &lifted, band) else {
        panic!("the slab stands 1 above the lifted plane")
    };
    assert!(
        above.at(other).is_none(),
        "another reach's point is not the claim's"
    );
    let own = known(&face, p(100.0, 1.0, 0.0));
    let at = above.at(own).expect("a point the claim's reach lists");
    assert_eq!(at.side(), Some(NonzeroSign::Positive));
    assert_eq!(at.floor(), 1.0);
    let (again, _) = slab(50.0);
    assert!(
        at.over(&face) && at.over(&again) && !at.over(&beside) && !at.over(&wider),
        "a SomeNonzero stands where its point is listed"
    );
    assert!(matches!(
        some(&face, other, &lifted, band),
        Err(SomeRefused::NotKnown)
    ));

    let high = p(50.0, 0.5, 7.0);
    let held = face.region().unwrap().held().clone();
    let hulled = Arc::new(Reach::of_face_region(held, &[high], &[]).unwrap());
    assert!(
        matches!(all(&hulled, &ground, band), Err(AllRefused::InBand(_))),
        "the vertex 7 above is in the range the door reads"
    );

    for bad in [f64::NAN, f64::INFINITY] {
        let at = p(bad, 0.0, 0.0);
        let refused =
            Reach::of_face_region(Cover::points(vec![p(0.0, 0.0, 1.0)]).unwrap(), &[at], &[]);
        assert!(
            matches!(refused, Err(crate::extent::NotAPoint(q)) if q.x.to_bits() == bad.to_bits()),
            "a vertex at {bad} is refused where it would be placed"
        );
    }

    let k = || geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let unbounded = vec![
        p(0.0, 0.0, 0.0),
        p(0.0, 1.0, 0.0),
        p(1.0, 0.0, 0.0),
        p(1.0, 1.0, f64::INFINITY),
    ];
    let no_cover = Surface::Nurbs(Arc::new(
        geom::NurbsSurface::new(k(), k(), unbounded, vec![1.0; 4]).unwrap(),
    ));
    let finite = polygon(&[p(5.0, 5.0, 1.0), p(6.0, 5.0, 1.0), p(6.0, 6.0, 1.0)]);
    assert!(
        matches!(
            some(&finite, known(&finite, p(5.0, 5.0, 1.0)), &no_cover, band),
            Err(SomeRefused::NoDistance)
        ),
        "a spline whose net is not finite has no cover, so no distance is read at a finite point"
    );

    let wall = cylinder(Point3::origin(), Vec3::new(0.0, 0.0, 1.0), 1.0);
    let measured = Arc::new(Reach::of_frame(Point3::origin(), &wall));
    assert!(matches!(
        all(&measured, &ground, band),
        Err(AllRefused::NoRegion)
    ));
    assert!(
        zero.over(&measured).is_none(),
        "a measured length is no part"
    );
    let ball = Arc::new(Reach::Ball(face.ball()));
    assert!(
        matches!(all(&ball, &ground, band), Err(AllRefused::NoRegion)),
        "a ball holds no cover"
    );
}

/// **An `AllOnSide`'s floor is no more than the low end of the range it
/// was proved by** (counterexample search, seed logged): over random
/// segments standing above a plane, the floor the claim holds never
/// exceeds the segment's own nearest stand-off, read exactly off its
/// ends. The population is the one the round trip through a middle and a
/// half-width read above its low end in about one segment in fourteen.
#[test]
fn an_all_on_sides_floor_is_never_above_its_low_end() {
    let mut rng = fuzz::start("claim_floor_at_the_low_end");
    let band = band();
    let ground = plane(Point3::origin(), Vec3::new(0.0, 0.0, 1.0));
    for case in 0..fuzz::scaled(4000) {
        let lo = 0.1 + 10.0 * rng.unit();
        let hi = lo + 10.0 * rng.unit();
        let Ok(All::Nonzero(claim)) = all(&span(p(0.0, 0.0, lo), p(0.0, 0.0, hi)), &ground, band)
        else {
            panic!(
                "case {case}: a segment from {lo} to {hi} stands above the plane; {}",
                fuzz::replay()
            )
        };
        assert!(
            claim.floor() <= lo,
            "case {case}: the floor {:e} is above the low end {lo:e}; {}",
            claim.floor(),
            fuzz::replay()
        );
    }
}

/// **What a claim holds it reads back after every move**:
///
/// - an `AllOnSide` reads back the carrier it was read against and the
///   band it was decided at;
/// - `at` hands both on, with the floor and the side;
/// - `over` returns the claim over the part, its reach the part's: `at`
///   then takes the part's own points and refuses the old reach's that the
///   part does not list;
/// - a face reach knows each edge carrier's middle point, not only its
///   vertices.
#[test]
fn a_claim_reads_back_what_it_holds_after_every_move() {
    let band = band();
    let ground = plane(Point3::origin(), Vec3::new(0.0, 0.0, 1.0));
    let (face, _) = slab(0.0);
    let lifted = plane(p(0.0, 0.0, -1.0), Vec3::new(0.0, 0.0, 1.0));
    let Ok(All::Nonzero(apart)) = all(&face, &lifted, band) else {
        panic!("the slab stands 1 above the lifted plane")
    };
    assert_eq!(apart.band(), band, "the AllOnSide's band");
    assert!(
        apart.against().shares_content_by(&lifted, |a, b| a == b)
            && !apart.against().shares_content_by(&ground, |a, b| a == b),
        "the AllOnSide's carrier"
    );
    let corner = known(&face, p(100.0, 1.0, 0.0));
    let at = apart.at(corner).unwrap();
    assert_eq!(at.band(), band, "at hands on the band");
    assert!(
        at.against().shares_content_by(&lifted, |a, b| a == b),
        "at hands on the carrier"
    );

    let half = polygon(&[
        p(0.0, 0.0, 0.0),
        p(50.0, 0.0, 0.0),
        p(50.0, 1.0, 0.0),
        p(0.0, 1.0, 0.0),
    ]);
    let moved = apart
        .over(&half)
        .expect("the slab's half lies in the claim's range");
    assert!(
        Arc::ptr_eq(moved.reach(), &half),
        "the claim moved holds the part"
    );
    assert!(
        moved.at(known(&half, p(50.0, 1.0, 0.0))).is_some(),
        "the part's own corner"
    );
    assert!(
        moved.at(corner).is_none(),
        "the old reach's far corner, which the part does not list"
    );
    assert_eq!(moved.band(), band, "the moved claim's band");

    assert!(
        face.known()
            .iter()
            .any(|k| crate::extent::same_point(k.point(), p(50.0, 0.0, 0.0))),
        "the long edge's middle point is known on the face"
    );
}

/// **The doors at the interval scalar**: a segment from 1 to 2 above a
/// plane, every number a point enclosure, is an `AllOnSide` whose floor
/// encloses 1; it stands over a part inside it and not over one below it.
/// A part whose low end is an enclosure across the claim's floor is
/// refused, since the order is not certain there.
#[test]
fn the_doors_at_the_interval_scalar() {
    use geom_core::{Interval, Real as _};
    let band = band();
    let i = Interval::from_f64;
    let q = |x: f64, y: f64, z: f64| Point3::new(i(x), i(y), i(z));
    let up = Vec3::new(i(0.0), i(0.0), i(1.0));
    let ground: Surface<Interval> = Surface::Plane {
        frame: Frame::new(Point3::origin(), up, Vec3::new(i(1.0), i(0.0), i(0.0))),
    };
    let part = |low: Point3<Interval>, high: f64| {
        Arc::new(Reach::of_cover(
            Cover::segment(low, q(0.0, 0.0, high)).unwrap(),
        ))
    };
    let got = all_points_as(
        &part(q(0.0, 0.0, 1.0), 2.0),
        &ground,
        [RowsRead::Far, RowsRead::Floor],
        band,
    );
    let Ok(All::Nonzero(apart)) = got else {
        panic!("the segment stands above the plane: {got:?}")
    };
    assert_eq!(apart.side(), NonzeroSign::Positive);
    assert!(
        apart.over(&part(q(0.0, 0.0, 1.25), 1.75)).is_some(),
        "a part well inside"
    );
    assert!(
        apart.over(&part(q(0.0, 0.0, 0.5), 1.75)).is_none(),
        "a part below"
    );
    let across = Point3::new(i(0.0), i(0.0), Interval::from_bounds(0.9, 1.1));
    assert!(
        apart.over(&part(across, 1.75)).is_none(),
        "a part whose low end encloses the floor is not certainly inside"
    );
}

/// **An All claim over a curved reach whose range has width**: a unit
/// circle 3 off a unit sphere's centre, in a plane through it, stands
/// between 1 and 3 off the sphere. The door decides `AllOnSide`
/// positive, and its floor is no more than the nearest sampled point's
/// true distance.
#[test]
fn an_all_claim_holds_over_an_arc_off_the_axis() {
    let o = p(0.4, -0.3, 0.2);
    let (rim, ring) = circle(o + Vec3::new(3.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0), 1.0);
    let ball = sphere(o, 1.0);
    let Ok(All::Nonzero(c)) = all(&ring, &ball, band()) else {
        panic!("the ring stands off the sphere")
    };
    assert_eq!(c.side(), NonzeroSign::Positive);
    let nearest = (0..=720)
        .map(|j| {
            true_stand_off(
                &ball,
                rim.eval(std::f64::consts::TAU * f64::from(j) / 720.0),
            )
        })
        .fold(f64::INFINITY, f64::min);
    assert!(
        c.floor() > 0.5 && c.floor() <= nearest + 1e-12,
        "{} against {nearest}",
        c.floor()
    );
}

/// The All door over two carriers, decided as the rows' own names.
fn between(
    reach: &Arc<Reach<f64>>,
    on: &Surface<f64>,
    against: &Surface<f64>,
) -> Result<All<f64>, AllRefused> {
    all_points_between(reach, on, against, [RowsRead::Far, RowsRead::Floor], band())
}

/// **A strip of the unit cylinder about `z` as its region**: `z` from 0
/// to `len`, a hundredth of a radian round from `+x`; its cover the hull
/// of its two rulings and two arcs, as a cylinder face's cover is.
fn strip(len: f64) -> Arc<Reach<f64>> {
    let phi = 0.01;
    let arc = |z: f64| {
        Curve3::circle(
            p(0.0, 0.0, z),
            Vec3::new(0.0, 0.0, 1.0),
            geom_core::Size::fixture(1.0),
            Vec3::new(1.0, 0.0, 0.0),
        )
    };
    let corner = |z: f64| p(phi.cos(), phi.sin(), z);
    let edges = [
        line(p(1.0, 0.0, 0.0), p(1.0, 0.0, len)),
        line(corner(0.0), corner(len)),
        (arc(0.0), (0.0, phi)),
        (arc(len), (0.0, phi)),
    ];
    let cover = edges
        .iter()
        .map(|(c, (t0, t1))| {
            c.cover_over(geom::cover::ParamWindow::new(*t0, *t1))
                .unwrap()
        })
        .reduce(Cover::hull)
        .unwrap()
        .convex();
    let refs: Vec<_> = edges.iter().map(|(c, s)| (c, *s)).collect();
    let vs = [p(1.0, 0.0, 0.0), p(1.0, 0.0, len), corner(len), corner(0.0)];
    Arc::new(Reach::of_face_region(cover, &vs, &refs).unwrap())
}

/// The unit cylinder about `z`, and one of radius `r` whose axis passes
/// through `(0, 0, at)` turned `theta` about `x`.
fn tilted_cylinders(at: f64, theta: f64, r: f64) -> (Surface<f64>, Surface<f64>) {
    (
        cylinder(Point3::origin(), Vec3::new(0.0, 0.0, 1.0), 1.0),
        cylinder(p(0.0, 0.0, at), Vec3::new(0.0, theta.sin(), theta.cos()), r),
    )
}

/// As [`tilted_cylinders`], the second turned about `y` instead, toward
/// the strip, so a point of the strip moves across the wall, not along it.
fn leaning_cylinders(at: f64, theta: f64, r: f64) -> (Surface<f64>, Surface<f64>) {
    (
        cylinder(Point3::origin(), Vec3::new(0.0, 0.0, 1.0), 1.0),
        cylinder(p(0.0, 0.0, at), Vec3::new(theta.sin(), 0.0, theta.cos()), r),
    )
}

/// **The tilt door reads two cylinders at the middle of the window along
/// the second's axis, and widens the datum by the tilt times the cover's
/// far distance from there.** A strip 100 long of the unit cylinder,
/// against the unit cylinder turned about `x` through the strip's middle
/// by `0.4·ε/50`: no point of the strip stands more than `0.4·ε` off it.
/// The cover's own range reads the strip's sagitta (about `1.25e-5`) and
/// refuses; the tilt, read at `(0, 0, 50)`, proves `AllZero`. Turned the
/// same about the strip's end, the second axis stands `0.4·ε` off the
/// first at the middle, and the bound (`0.8·ε`) still proves it. Red
/// where the datum is read at the cover's ball's centre, a unit off the
/// axis.
#[test]
fn a_tilt_is_read_at_the_middle_of_the_window_along_the_axis() {
    let eps = band().zero();
    let theta = 0.4 * eps / 50.0;
    let face = strip(100.0);
    let (on, against) = tilted_cylinders(50.0, theta, 1.0);
    let tilt = Tilt::between(&on, &against, &face).expect("two cylinders tilt");
    assert!(
        (tilt.site() - p(0.0, 0.0, 50.0)).norm() < 1e-9,
        "the site is the middle of the window: {:?}",
        tilt.site()
    );
    assert!(
        tilt.datum() == 0.0 && (tilt.rate() - theta).abs() < 1e-3 * theta,
        "{tilt:?}"
    );
    assert!(
        matches!(all(&face, &against, band()), Err(AllRefused::InBand(_))),
        "the cover's own range reads the sagitta"
    );
    let got = between(&face, &on, &against);
    assert!(
        matches!(got, Ok(All::Zero(_))),
        "turned about the middle: {got:?}"
    );
    let (on, against) = tilted_cylinders(0.0, theta, 1.0);
    let got = between(&face, &on, &against);
    assert!(
        matches!(got, Ok(All::Zero(_))),
        "turned about the end: {got:?}"
    );
}

/// **A tilt read past the band at the strip's ends proves no claim about
/// every point, and a far end is a known point past it.** The strip
/// against the unit cylinder turned about `y` through its middle by
/// `30·ε/50`, toward the strip: the
/// range straddles zero out to `30·ε`, so neither All claim holds, and
/// the far vertex stands `30·ε` off. Red where the tilt bound is decided
/// with its two ends swapped (the bounds then miss, refused).
#[test]
fn a_tilt_past_the_band_at_the_ends_proves_no_claim_about_every_point() {
    let eps = band().zero();
    let face = strip(100.0);
    let (on, against) = leaning_cylinders(50.0, 30.0 * eps / 50.0, 1.0);
    let got = between(&face, &on, &against);
    assert!(
        matches!(got, Err(AllRefused::InBand(_))),
        "the range straddles the band: {got:?}"
    );
    let far = known(&face, p(1.0, 0.0, 100.0));
    let got = some(&face, far, &against, band());
    assert!(
        matches!(&got, Ok(c) if c.floor() > 25.0 * eps),
        "the far vertex stands off: {got:?}"
    );
}

/// **Radii that differ read as the datum, the tilt widening it.** The
/// strip against a cylinder `20·ε` wider turned about `y` through its
/// middle by `2·ε/50`, toward the strip: every point stands within the
/// tilt's reach of the radii's difference inside it, so `AllOnSide`
/// negative, its floor at most the difference less the tilt's rate over
/// the strip's half-length (`50`, no more than the cover's far distance
/// from the site). Both are read from the carriers as stored (`1 + 20·ε`
/// rounds). The floor is a stand-off of points near the unit radius,
/// computed in `f64`, so it is held to the bound only up to the rounding
/// of that radius, one ulp of it: a part of `ε` that grows as `ε`
/// shrinks (a quarter ulp at `1e-9` and `1e-12`), so no slack relative
/// to `ε` holds at every `ε`. Red where the tilt bound is decided with
/// its two ends swapped.
#[test]
fn radii_that_differ_read_as_the_datum_widened_by_the_tilt() {
    let eps = band().zero();
    let face = strip(100.0);
    let r = 1.0 + 20.0 * eps;
    // The radii's difference as stored: exact, the two within a factor
    // of two of each other.
    let datum = r - 1.0;
    let (on, against) = leaning_cylinders(50.0, 2.0 * eps / 50.0, r);
    let rate = Tilt::between(&on, &against, &face)
        .expect("two cylinders tilt")
        .rate();
    let got = between(&face, &on, &against);
    let Ok(All::Nonzero(c)) = got else {
        panic!("every point stands inside: {got:?}")
    };
    assert_eq!(c.side(), NonzeroSign::Negative);
    assert!(
        c.floor() <= datum - rate * 50.0 + r * f64::EPSILON && c.floor() > datum - 3.0 * eps,
        "floor {}·ε against the stored difference {}·ε less the stored rate's {}·ε",
        c.floor() / eps,
        datum / eps,
        rate * 50.0 / eps
    );
}

/// **Two bounds that miss are refused, never decided.** A square 5 off
/// the origin, held as on a unit sphere about the origin and against that
/// sphere: the tilt reads the datum zero (the strip is not on the sphere
/// it is said to be on), the cover's own range 4 and more; the door
/// refuses rather than decide either.
#[test]
fn two_bounds_that_miss_are_refused_never_decided() {
    let face = polygon(&[
        p(5.0, 0.0, 0.0),
        p(5.5, 0.0, 0.0),
        p(5.5, 0.5, 0.0),
        p(5.0, 0.5, 0.0),
    ]);
    let ball = sphere(Point3::origin(), 1.0);
    let got = between(&face, &ball, &ball);
    assert!(
        matches!(got, Err(AllRefused::Disjoint(_))),
        "the two bounds miss by 4: {got:?}"
    );
}

/// **Two bounds that meet ask one question at every scalar**, whether
/// their nearest ends are equal, a rounding short of each other or a
/// rounding past: the gap between them, decided Zero, once. The end at one
/// is `0.1 + 0.2`, which the box lane knows only to a rounding.
///
/// Red if the question is asked only where the ends are not in order: the
/// `f64` lane then logs nothing at the first two poses and the box lane
/// asks at each. Red too where a scalar answers more than the gap: the
/// range is the two ends, and not the bounds' hull.
#[test]
fn two_bounds_that_meet_ask_one_question_at_every_scalar() {
    /// Within four roundings of 1, at every value the two may take.
    fn near<T: geom_core::Decide>(a: T, b: T) -> bool {
        at_least(T::from_f64(4.0 * f64::EPSILON), (a - b).abs())
    }
    type Asked = Vec<(geom_core::Predicate, Sign)>;
    fn asked<T: geom_core::Decide>(nudge: f64) -> (Asked, Option<[bool; 2]>) {
        let end = T::from_f64(0.1) + T::from_f64(0.2);
        let (answer, recording) = geom_core::k_stats::detached(|| {
            met(
                (T::zero(), end),
                (end + T::from_f64(nudge), T::one()),
                band(),
            )
        });
        let recorded = recording.recorded();
        assert!(recorded.escalations.is_empty(), "none is left open");
        let verdicts = recorded.verdicts.iter();
        (
            verdicts.map(|v| (v.predicate, v.sign)).collect(),
            answer
                .ok()
                .map(|(lo, hi)| [(lo, end), (hi, end)].map(|(at, end)| near(at, end))),
        )
    }
    let ulp = f64::EPSILON;
    for nudge in [-ulp, 0.0, ulp] {
        let zero = vec![(ClaimRead::BoundsMeet.erased(), Sign::Zero)];
        let one = (zero, Some([true, true]));
        assert_eq!(asked::<f64>(nudge), one, "f64, {nudge:e}");
        assert_eq!(asked::<geom_core::Interval>(nudge), one, "box, {nudge:e}");
    }
}

/// **Two bounds that miss are held over the gap where it is Zero,
/// undecided in the band and refused past it**: a gap that is not Zero is
/// no rounding, so no claim is read across it.
#[test]
fn two_bounds_that_miss_are_held_over_a_zero_gap_alone() {
    let (eps, far) = (band().zero(), band().escalate());
    let at = |gap: f64| met((0.0, 1.0), (1.0 + gap, 2.0), band());
    let common = at(-0.5);
    assert!(
        matches!(common, Ok(ends) if ends == (0.5, 1.0)),
        "{common:?}"
    );
    let zero = at(0.5 * eps);
    assert!(
        matches!(zero, Ok(ends) if ends == (1.0, 1.0 + 0.5 * eps)),
        "{zero:?}"
    );
    let in_band = at(5.0 * eps);
    assert!(
        matches!(in_band, Err(AllRefused::MissInBand(_))),
        "{in_band:?}"
    );
    let past = at(2.0 * far);
    assert!(matches!(past, Err(AllRefused::Disjoint(_))), "{past:?}");
}

/// **Every kind the tilt door reads, and the planes it does not.** A
/// circle on one sphere, cone ruling and torus circle against its twin
/// moved by `0.3·ε` (the sphere's centre, the cone turned about its apex
/// so the ruling's far end moves that much, the torus's centre along its
/// axis): `AllZero` each. Two planes have no tilt, and the door reads the
/// cover's own range alone: the hinged slab at `k = 0.5`.
#[test]
fn every_kind_the_tilt_door_reads_and_the_planes_it_does_not() {
    let eps = band().zero();
    let z = Vec3::new(0.0, 0.0, 1.0);
    let (_, ring) = circle(Point3::origin(), z, 1.0);
    let got = between(
        &ring,
        &sphere(Point3::origin(), 1.0),
        &sphere(p(0.3 * eps, 0.0, 0.0), 1.0),
    );
    assert!(matches!(got, Ok(All::Zero(_))), "spheres: {got:?}");
    let alpha = 0.5_f64;
    let cone = |axis: Vec3<f64>| {
        Surface::Cone(geom::Cone::at_apex(
            frame(Point3::origin(), axis),
            geom::ConeSlope::fixture_half_angle(alpha),
        ))
    };
    let ruling = span(
        Point3::origin(),
        p(100.0 * alpha.sin(), 0.0, 100.0 * alpha.cos()),
    );
    let theta = 0.3 * eps / 100.0;
    let got = between(
        &ruling,
        &cone(z),
        &cone(Vec3::new(0.0, theta.sin(), theta.cos())),
    );
    assert!(matches!(got, Ok(All::Zero(_))), "cones: {got:?}");
    let torus = |o: Point3<f64>| Surface::Torus {
        frame: frame(o, z),
        ring: geom::RingTorus::fixture(2.0, 0.5, Tol::witness()),
    };
    let (_, rim) = circle(Point3::origin(), z, 2.5);
    let got = between(
        &rim,
        &torus(Point3::origin()),
        &torus(p(0.0, 0.0, 0.3 * eps)),
    );
    assert!(matches!(got, Ok(All::Zero(_))), "tori: {got:?}");
    let (face, turned) = slab(0.5);
    let flat = plane(Point3::origin(), z);
    assert!(
        Tilt::between(&flat, &turned, &face).is_none(),
        "two planes: no tilt"
    );
    let got = between(&face, &flat, &turned);
    assert!(matches!(got, Ok(All::Zero(_))), "planes: {got:?}");
}

/// **A tilt's width widens its datum.** A meridian circle of a torus
/// (major 2, minor ½), the tube's circle in the plane `y = 0`, against
/// the same torus moved `20·ε` along its axis: the circle's top and
/// bottom stand `20·ε` off the moved tube, so no claim that every point
/// is Zero holds. The circle's own cover straddles zero, so only the
/// tilt's range decides: red where it drops its width (`datum ±
/// rate·far`, here `[0, 0]`).
#[test]
fn a_torus_moved_past_the_band_proves_no_all_zero() {
    let eps = band().zero();
    let z = Vec3::new(0.0, 0.0, 1.0);
    let torus = |o: Point3<f64>| Surface::Torus {
        frame: frame(o, z),
        ring: geom::RingTorus::fixture(2.0, 0.5, Tol::witness()),
    };
    let (_, meridian) = circle(p(2.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0), 0.5);
    let got = between(
        &meridian,
        &torus(Point3::origin()),
        &torus(p(0.0, 0.0, 20.0 * eps)),
    );
    assert!(
        !matches!(got, Ok(All::Zero(_))),
        "the circle's top stands 20ε off: {got:?}"
    );
}

/// **Two spheres' tilt is widened by their centres' separation.** The
/// unit sphere's equator against the unit sphere moved `20·ε` along `x`:
/// the equator's points at `x = ±1` stand `∓20·ε` off it, so no claim
/// that every point is Zero holds. Red where the sphere arm drops the
/// centres' separation (the tilt then reads `[0, 0]`, met with the
/// cover's straddling range at zero).
#[test]
fn two_spheres_apart_by_their_centres_prove_no_all_zero() {
    let eps = band().zero();
    let (_, equator) = circle(Point3::origin(), Vec3::new(0.0, 0.0, 1.0), 1.0);
    let got = between(
        &equator,
        &sphere(Point3::origin(), 1.0),
        &sphere(p(20.0 * eps, 0.0, 0.0), 1.0),
    );
    assert!(
        !matches!(got, Ok(All::Zero(_))),
        "the equator's ends stand 20ε off: {got:?}"
    );
}

/// **Two cones' tilt moves at their half-angles' difference.** A ruling
/// 100 long from the apex of a cone of half-angle ½, against the cone on
/// the same apex and axis whose half-angle is `20·ε/100` wider: the
/// ruling's far end stands `20·ε` inside it, so no claim that every
/// point is Zero holds. Red where the cone arm drops the half-angles'
/// difference (the tilt then reads `[0, 0]`, met with the cover's range,
/// which reaches zero at the apex).
#[test]
fn two_cones_apart_by_their_half_angles_prove_no_all_zero() {
    let eps = band().zero();
    let z = Vec3::new(0.0, 0.0, 1.0);
    let alpha = 0.5_f64;
    let cone = |half: f64| {
        Surface::Cone(geom::Cone::at_apex(
            frame(Point3::origin(), z),
            geom::ConeSlope::fixture_half_angle(half),
        ))
    };
    let ruling = span(
        Point3::origin(),
        p(100.0 * alpha.sin(), 0.0, 100.0 * alpha.cos()),
    );
    let got = between(&ruling, &cone(alpha), &cone(alpha + 20.0 * eps / 100.0));
    assert!(
        !matches!(got, Ok(All::Zero(_))),
        "the far end stands 20ε inside: {got:?}"
    );
}

/// **A tilt's range holds every point's true stand-off, its far distance
/// read from the site alone** (counterexample search, `Tilt`'s doc for
/// the proof). Two cylinders and two cones drawn at random, the second
/// the first moved off by up to a unit, turned by up to half a radian and
/// its radius or half-angle changed; a segment of a ruling of the first,
/// sampled: every sample's true stand-off ([`true_stand_off`]) from the
/// second lies in [`Tilt::range_over`] the segment's cover. Where the
/// first carrier's own form point (its foot on the first axis, the first
/// apex) stands nearer the samples than the site, the site's far distance
/// is the smaller one, and the row is what shows it still holds.
#[test]
fn a_tilts_range_from_its_site_alone_holds_every_sampled_point() {
    let mut rng = fuzz::start("claim_tilt_site_alone");
    for case in 0..fuzz::scaled(400) {
        let o1 = p(
            rng.range(-3.0, 3.0),
            rng.range(-3.0, 3.0),
            rng.range(-3.0, 3.0),
        );
        let a1 = Vec3::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), 1.0).normalize();
        let (n, m) = a1.orthonormal_basis();
        let turn = rng.range(0.0, 0.5);
        let spin = rng.range(0.0, std::f64::consts::TAU);
        let a2 = (a1 * turn.cos() + (n * spin.cos() + m * spin.sin()) * turn.sin()).normalize();
        let o2 = o1
            + Vec3::new(
                rng.range(-1.0, 1.0),
                rng.range(-1.0, 1.0),
                rng.range(-1.0, 1.0),
            ) * rng.range(0.0, 1.0);
        let around = rng.range(0.0, std::f64::consts::TAU);
        let out = n * around.cos() + m * around.sin();
        let (on, against, a, b, kind) = if rng.below(2) == 0 {
            let r1 = rng.range(0.5, 3.0);
            let r2 = r1 + rng.range(-0.3, 0.3);
            let t0 = rng.range(-6.0, 6.0);
            let base = o1 + out * r1;
            (
                cylinder(o1, a1, r1),
                cylinder(o2, a2, r2),
                base + a1 * t0,
                base + a1 * (t0 + rng.range(0.1, 8.0)),
                "cylinders",
            )
        } else {
            let alpha = rng.range(0.2, 1.2);
            let cone = |o: Point3<f64>, axis: Vec3<f64>, half: f64| {
                Surface::Cone(geom::Cone::at_apex(
                    frame(o, axis),
                    geom::ConeSlope::fixture_half_angle(half),
                ))
            };
            let ruling = (a1 * alpha.cos() + out * alpha.sin()).normalize();
            let t0 = rng.range(0.0, 6.0);
            (
                cone(o1, a1, alpha),
                cone(o2, a2, alpha + rng.range(-0.2, 0.2)),
                o1 + ruling * t0,
                o1 + ruling * (t0 + rng.range(0.1, 8.0)),
                "cones",
            )
        };
        let reach = span(a, b);
        let tilt = Tilt::between(&on, &against, &reach).expect("two of a kind tilt");
        let (lo, hi) = tilt.range_over(reach.region().unwrap().held());
        let label = format!("case {case}: {kind}, {tilt:?}; {}", fuzz::replay());
        for i in 0..=64 {
            let q = a + (b - a) * (f64::from(i) / 64.0);
            let d = true_stand_off(&against, q);
            assert!(
                lo - slack(20.0) <= d && d <= hi + slack(20.0),
                "{label}: {q:?} stands {d:e}, outside the tilt's range [{lo:e}, {hi:e}]"
            );
        }
    }
}

/// **A box whose radii are known to a rounding answers what `f64` does**: a
/// strip of a cylinder and its twin of the same radius, computed as
/// `0.1 + 0.2` twice. The tilt's bound is a rounding wide, and the cover's
/// own range holds the strip's sagitta, past the band, so the claim holds
/// only over the common part, the tilt's bound.
#[test]
fn a_narrow_bound_within_a_wide_one_is_kept_at_the_box_scalar() {
    fn read<T: geom_core::Decide + geom_core::SpanLocate>() -> Result<All<T>, AllRefused> {
        let i = T::from_f64;
        let r = i(0.1) + i(0.2);
        let (z, x) = (
            Vec3::new(i(0.0), i(0.0), i(1.0)),
            Vec3::new(i(1.0), i(0.0), i(0.0)),
        );
        let wall = || Surface::Cylinder {
            frame: Frame::new(Point3::origin(), z, x),
            radius: geom::Radius::fixture(r, Tol::witness()),
        };
        let rim = |h: f64| {
            let c = Curve3::circle(
                Point3::new(i(0.0), i(0.0), i(h)),
                z,
                geom_core::Size::fixture(r),
                x,
            );
            c.cover_over(geom::cover::ParamWindow::new(i(0.0), i(0.5)))
                .unwrap()
        };
        let reach = Arc::new(Reach::of_cover(rim(0.0).hull(rim(1.0)).convex()));
        all_points_between(
            &reach,
            &wall(),
            &wall(),
            [RowsRead::Far, RowsRead::Floor],
            band(),
        )
    }
    let (float, boxed) = (read::<f64>(), read::<geom_core::Interval>());
    assert!(matches!(float, Ok(All::Zero(_))), "f64: {float:?}");
    assert!(matches!(boxed, Ok(All::Zero(_))), "box: {boxed:?}");
}
