//! The claims' rows: the parent row's probes answered at the doors, the
//! doors' soundness against true stand-offs, and the uses' checks.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/geom-brep/src/extent.rs",
    "crates/geom-brep/src/curve_face/carrier_distance.rs",
    "crates/geom/src/cover.rs",
    "crates/geom/src/cover/",
];

use std::sync::Arc;

use geom::cover::Cover;
use geom::{Curve3, Frame, Surface};
use geom_core::{Band, NonzeroSign, Point3, Tol, UnitVec3, Vec3};
use test_utils::fuzz;

use super::*;

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

const NAMES: [&str; 2] = ["claim_rows_far", "claim_rows_floor"];
const SOME: &str = "claim_rows_some";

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

fn line(a: Point3<f64>, b: Point3<f64>) -> (Curve3<f64>, (f64, f64)) {
    let (dir, len) = UnitVec3::chord(b - a);
    (Curve3::line(a, dir), (0.0, len))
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
    Arc::new(Reach::of_face_region(cover, vs, &refs))
}

/// The known point standing at `at`.
fn known(reach: &Reach<f64>, at: Point3<f64>) -> KnownPoint<f64> {
    *reach
        .known()
        .iter()
        .find(|k| (k.point() - at).norm() < 1e-12)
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

/// The tilt bound of a plane face through `on` with normal `face_normal`
/// against `against`: the stand-off of the site's foot on the face's
/// plane, and the sine between the normals.
fn plane_tilt(
    on: Point3<f64>,
    face_normal: Vec3<f64>,
    against: &Surface<f64>,
) -> impl Fn(Point3<f64>) -> (f64, f64) {
    let Surface::Plane { frame } = *against else {
        unreachable!("a plane")
    };
    let (o, n) = (frame.origin(), frame.axis_unit().get());
    let m = face_normal.normalize();
    move |site: Point3<f64>| {
        let foot = site - m * (site - on).dot(m);
        ((foot - o).dot(n), m.cross(n).norm())
    }
}

/// The All door's tilt bound read alone, with no range beside it: its
/// interval and what it decides.
fn tilt_alone(
    reach: &Arc<Reach<f64>>,
    against: &Surface<f64>,
    tilt: Tilt<'_, f64>,
) -> ((f64, f64), Result<All<f64>, AllRefused>) {
    let cover = reach.region().unwrap().held();
    let against = Against::Surface(against.clone());
    let (interval, bound, proved) = bounded(reach, cover, &against, None, Some(tilt)).unwrap();
    assert_eq!(bound, Bound::Tilt);
    (
        interval,
        decided(reach, interval, bound, proved, NAMES, band()),
    )
}

/// **The hinged slab answers at the doors** (the parent row's split
/// probe): at `k = 0` and `0.5` the cover's range reads every point
/// within the band, `AllZero`; at `k = 50` the far vertices stand `50ε`
/// off, a `SomeNonzero` at one with its side, while the All door refuses
/// (the near side is on the hinge); at `k = 5` both doors refuse in band.
/// The tilt bound alone, the datum at the face's middle plus the sine
/// times its far distance from there (about 50), refuses at `k = 0.5`
/// where the range answers.
#[test]
fn the_hinged_slab_answers_at_the_doors() {
    let band = band();
    for k in [0.0, 0.5] {
        let (face, turned) = slab(k);
        match all(&face, &Against::Surface(turned.clone()), None, NAMES, band) {
            Ok(All::Zero(claim)) => assert_eq!(claim.bound(), Bound::Range, "k = {k}"),
            other => panic!("k = {k}: the slab's range reads AllZero: {other:?}"),
        }
        let tilt = plane_tilt(Point3::origin(), Vec3::new(0.0, 0.0, 1.0), &turned);
        let tilt = Tilt {
            at: DatumAt::Middle,
            read: &tilt,
        };
        match all(
            &face,
            &Against::Surface(turned.clone()),
            Some(tilt),
            NAMES,
            band,
        ) {
            Ok(All::Zero(claim)) => assert_eq!(claim.bound(), Bound::Range, "k = {k}, both"),
            other => panic!("k = {k}: the range answers beside the tilt: {other:?}"),
        }
        let (interval, alone) = tilt_alone(&face, &turned, tilt);
        if k == 0.0 {
            assert!(
                matches!(alone, Ok(All::Zero(_))),
                "k = 0: the tilt alone: {alone:?}"
            );
        } else {
            assert!(
                matches!(alone, Err(AllRefused::InBand(_))),
                "k = {k}: the tilt alone, levered about 50 from the middle, refuses: {interval:?} {alone:?}"
            );
        }
    }
    let (face, turned) = slab(50.0);
    assert!(
        matches!(
            all(&face, &Against::Surface(turned.clone()), None, NAMES, band),
            Err(AllRefused::InBand(_))
        ),
        "k = 50: the face meets the plane along its hinge, so no claim about every point holds"
    );
    let far = known(&face, p(100.0, 1.0, 0.0));
    let claim = some(&face, far, &Against::Surface(turned.clone()), SOME, band).unwrap();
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
    let reads = farthest(&face, &Against::Surface(turned.clone()), SOME, band);
    assert!(
        reads.positive.is_none() && reads.unsigned.is_none(),
        "k = 50: no known point stands on the positive side"
    );
    let near = known(&face, p(0.0, 0.0, 0.0));
    assert!(
        matches!(
            some(&face, near, &Against::Surface(turned.clone()), SOME, band),
            Err(SomeRefused::Zero(_))
        ),
        "k = 50: the hinge's vertex stands on the plane"
    );
    let (face, turned) = slab(5.0);
    assert!(
        matches!(
            all(&face, &Against::Surface(turned.clone()), None, NAMES, band),
            Err(AllRefused::InBand(_))
        ),
        "k = 5: the far vertices stand in the band"
    );
    let far = known(&face, p(0.0, 1.0, 0.0));
    assert!(
        matches!(
            some(&face, far, &Against::Surface(turned.clone()), SOME, band),
            Err(SomeRefused::InBand(_))
        ),
        "k = 5: a far vertex's 5ε is in the band"
    );
}

/// **The strip and tool answer at the doors** (the boolean probe): the
/// tool 80 by 0.6 resting on the strip's plane, turned `0.5ε` per unit
/// about the strip's side, stands within `0.3ε` of it over its face:
/// `AllZero` by the cover's range. The tilt bound alone, levered about 40
/// from the face's middle, refuses.
#[test]
fn the_strip_and_tool_answer_at_the_doors() {
    let band = band();
    let eps = band.zero();
    let t = 0.5 * eps;
    let tool = polygon(&[
        p(0.0, 0.0, 0.0),
        p(80.0, 0.0, 0.0),
        p(80.0, 0.6, 0.6 * t),
        p(0.0, 0.6, 0.6 * t),
    ]);
    let strip = plane(Point3::origin(), Vec3::new(0.0, 0.0, 1.0));
    match all(&tool, &Against::Surface(strip.clone()), None, NAMES, band) {
        Ok(All::Zero(claim)) => assert_eq!(claim.bound(), Bound::Range),
        other => panic!("the tool's range reads AllZero: {other:?}"),
    }
    let tilt = plane_tilt(Point3::origin(), Vec3::new(0.0, -t, 1.0), &strip);
    let tilt = Tilt {
        at: DatumAt::Middle,
        read: &tilt,
    };
    let (interval, alone) = tilt_alone(&tool, &strip, tilt);
    assert!(
        matches!(alone, Err(AllRefused::InBand(_))),
        "the tilt alone refuses: {interval:?}"
    );
}

/// **The long cylinder grazed about its seam ruling** (the curved
/// probe): the cylinder of radius 1 about `y`, 100 long, its seam ruling
/// at `x = 1, z = 0`; the plane holding the ruling, turned `0.2ε` about
/// it off the tangent plane there.
///
/// - The seam ruling against the plane: `AllZero` by the cover's range
///   (every point of it lies on the plane), and against the cylinder
///   carrier the same, read from the axis.
/// - The end circle against the plane: the All door refuses (it meets
///   the plane at the seam and stands 2 off across the wall), and its
///   middle, the point across the wall, is a `SomeNonzero` on the side
///   away from the plane's normal: a point's stand-off, where today's
///   reading levers the turn at the wall's reach.
#[test]
fn the_grazed_cylinder_answers_at_the_doors() {
    let band = band();
    let eps = band.zero();
    let normal = Vec3::new(1.0, 0.0, 0.2 * eps);
    let graze = plane(p(1.0, 0.0, 0.0), normal);
    let (ruling, span) = line(p(1.0, 0.0, 0.0), p(1.0, 100.0, 0.0));
    let seam = Arc::new(Reach::of_span(&ruling, span).unwrap());
    match all(&seam, &Against::Surface(graze.clone()), None, NAMES, band) {
        Ok(All::Zero(claim)) => assert_eq!(claim.bound(), Bound::Range),
        other => panic!("the seam ruling lies on the plane: {other:?}"),
    }
    let wall = Surface::Cylinder {
        frame: frame(Point3::origin(), Vec3::new(0.0, 1.0, 0.0)),
        radius: geom::Radius::fixture_at(1.0, Tol::witness()),
    };
    assert!(
        matches!(
            all(&seam, &Against::Surface(wall.clone()), None, NAMES, band),
            Ok(All::Zero(_))
        ),
        "the seam ruling lies on the cylinder"
    );
    let rim = Curve3::circle(
        Point3::origin(),
        Vec3::new(0.0, 1.0, 0.0),
        geom_core::Size::fixture(1.0),
        Vec3::new(1.0, 0.0, 0.0),
    );
    let end = Arc::new(Reach::of_span(&rim, (0.0, std::f64::consts::TAU)).unwrap());
    assert!(
        matches!(
            all(&end, &Against::Surface(graze.clone()), None, NAMES, band),
            Err(AllRefused::InBand(_))
        ),
        "the end circle meets the plane and stands off it"
    );
    let across = known(&end, rim.eval(std::f64::consts::PI));
    let claim = some(&end, across, &Against::Surface(graze.clone()), SOME, band).unwrap();
    assert_eq!(claim.side(), Some(NonzeroSign::Negative));
    assert!((claim.floor() - 2.0).abs() < 1e-9, "{}", claim.floor());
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
            Surface::Cone {
                frame: frame(o, a),
                half_angle: geom::HalfAngle::fixture(rng.range(0.1, 1.4)),
            },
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
        | Surface::Cone { frame, .. }
        | Surface::Torus { frame, .. } => of(frame),
        _ => unreachable!(),
    };
    let w = q - o;
    let h = w.dot(a);
    let off = w - a * h;
    match s {
        Surface::Plane { .. } => h,
        Surface::Sphere { radius, .. } => w.norm() - radius.get(),
        Surface::Cylinder { radius, .. } => off.norm() - radius.get(),
        Surface::Cone { half_angle, .. } => {
            let alpha = half_angle.get();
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
/// coordinates of this size, read as exact.
fn slack(scale: f64) -> f64 {
    1e-12 * (1.0 + scale)
}

/// **The All door's bound holds every point's true stand-off; the Some
/// door's floor is below a point's true distance** (counterexample
/// search). Over random regions (segments, arcs, convex planar faces)
/// against random planes, spheres, cylinders, cones and tori, and a line
/// held with a normal: every sampled point's true stand-off
/// ([`true_stand_off`], read apart from the door) lies in the cover's
/// range; where the door decides `AllNonzero`, every sampled point
/// stands past its floor on its side, and its conversion at a known
/// point holds that floor; where it decides `AllZero`, every sampled
/// point is within the band's escalation. A plane face's tilt bound
/// against a plane, read alone, holds every point too. The Some door's
/// floor at each known point is at most its true distance, with its
/// side.
#[test]
fn the_doors_bounds_hold_every_sampled_point() {
    let mut rng = fuzz::start("claim_doors_hold");
    let band = band();
    for case in 0..fuzz::scaled(300) {
        let (reach, samples, shape) = region(&mut rng);
        let (s, kind) = carrier(&mut rng);
        let label = format!("case {case}: {shape} against a {kind}; {}", fuzz::replay());
        let cover = reach.region().unwrap().held();
        let (lo, hi) = Against::Surface(s.clone()).range_over(cover).unwrap();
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
        match all(&reach, &Against::Surface(s.clone()), None, NAMES, band) {
            Ok(All::Nonzero(claim)) => {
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
            Ok(All::Zero(_)) => {
                for &q in &samples {
                    let d = true_stand_off(&s, q);
                    assert!(d.abs() <= band.escalate(), "{label}: AllZero beside {d:e}");
                }
            }
            Err(_) => {}
        }
        for &k in reach.known() {
            let d = true_stand_off(&s, k.point());
            if let Ok(claim) = some(&reach, k, &Against::Surface(s.clone()), SOME, band) {
                assert!(
                    claim.floor() <= d.abs() + slack(scale),
                    "{label}: the Some floor"
                );
                let side = if d > 0.0 {
                    NonzeroSign::Positive
                } else {
                    NonzeroSign::Negative
                };
                assert_eq!(claim.side(), Some(side), "{label}: the Some side");
            }
        }
        if shape == "face" {
            let corners: Vec<_> = reach.known().iter().map(|k| k.point()).collect();
            let m = (corners[1] - corners[0]).cross(corners[2] - corners[0]);
            let against = plane(
                samples[0] + Vec3::new(rng.range(-0.1, 0.1), 0.0, rng.range(-0.1, 0.1)),
                m + Vec3::new(
                    rng.range(-0.3, 0.3),
                    rng.range(-0.3, 0.3),
                    rng.range(-0.3, 0.3),
                ) * m.norm(),
            );
            let read = plane_tilt(corners[0], m, &against);
            let tilt = Tilt {
                at: DatumAt::Middle,
                read: &read,
            };
            let ((lo, hi), _) = tilt_alone(&reach, &against, tilt);
            for &q in &samples {
                let d = true_stand_off(&against, q);
                assert!(
                    lo - slack(scale) <= d && d <= hi + slack(scale),
                    "{label}: {q:?} stands {d:e}, outside the tilt bound [{lo:e}, {hi:e}]"
                );
            }
        }
        let normal = UnitVec3::squared(Vec3::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), 1.0));
        let dir = normal.get().orthonormal_basis().0;
        let held_line = geom::Line {
            origin: p(
                rng.range(-3.0, 3.0),
                rng.range(-3.0, 3.0),
                rng.range(-3.0, 3.0),
            ),
            dir: UnitVec3::squared(dir),
        };
        let against = Against::Line {
            line: held_line,
            normal,
        };
        let (lo, hi) = against.range_over(cover).unwrap();
        let across = normal.get().cross(dir).normalize();
        for &q in &samples {
            let d = (q - held_line.origin).dot(across);
            assert!(
                lo - slack(scale) <= d && d <= hi + slack(scale),
                "{label}: {q:?} stands {d:e} across the line, outside [{lo:e}, {hi:e}]"
            );
        }
    }
}

/// **A spindle sheet's and a spline's reads are bounds from below,
/// unsigned**: the Some door's floor at a point is at most the point's
/// distance from the sheet, sampled densely along its meridian arc, and
/// carries no side; the All door has no range over either.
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
        match some(&face, k, &Against::Surface(sheet.clone()), SOME, band) {
            Ok(claim) => {
                assert!(
                    claim.floor() <= sampled + 1e-9,
                    "{q:?}: {} past {sampled}",
                    claim.floor()
                );
                assert_eq!(claim.side(), None, "{q:?}: an unsigned read has no side");
            }
            Err(SomeRefused::Zero(_) | SomeRefused::InBand(_)) => {
                assert!(sampled < 1e-3, "{q:?}: refused, yet {sampled} off")
            }
            Err(other) => panic!("{q:?}: {other:?}"),
        }
    }
    assert!(matches!(
        all(&face, &Against::Surface(sheet.clone()), None, NAMES, band),
        Err(AllRefused::NoBound)
    ));
}

/// **A claim is used where it was proved and at points its reach
/// knows**: an All claim stands over a part whose cover lies where it
/// was proved (the slab's half, and itself) and not over one past it
/// (the slab widened across the hinged plane's turn, a face dipping
/// through the lifted plane); `AllNonzero::at` takes a point
/// its reach lists and not another reach's; the Some door reads a point
/// its reach lists and not another's; a `SomeNonzero` stands over a
/// reach that lists its point and not over one that does not; and no
/// door serves a reach that holds no cover (a measured length, a ball).
#[test]
fn a_claim_is_used_only_where_it_was_proved() {
    let band = band();
    let (face, turned) = slab(0.5);
    let Ok(All::Zero(zero)) = all(&face, &Against::Surface(turned.clone()), None, NAMES, band)
    else {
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
    assert!(
        zero.over(&half).is_some(),
        "the slab's half lies where the claim was proved"
    );
    assert!(zero.over(&face).is_some(), "the slab itself");
    assert!(
        zero.over(&wider).is_none(),
        "a face 30 deep reaches past it"
    );

    let lifted = plane(p(0.0, 0.0, -1.0), Vec3::new(0.0, 0.0, 1.0));
    let Ok(All::Nonzero(apart)) = all(&face, &Against::Surface(lifted.clone()), None, NAMES, band)
    else {
        panic!("the slab stands 1 above the lifted plane")
    };
    let dipped = polygon(&[
        p(0.0, 0.0, 0.0),
        p(100.0, 0.0, 0.0),
        p(100.0, 1.0, -2.0),
        p(0.0, 1.0, -2.0),
    ]);
    assert!(apart.over(&half).is_some(), "the slab's half");
    assert!(
        apart.over(&dipped).is_none(),
        "a face dipping 2 down crosses the lifted plane"
    );
    let beside = polygon(&[p(0.0, 2.0, 0.0), p(1.0, 2.0, 0.0), p(1.0, 3.0, 0.0)]);
    let other = beside.known()[0];
    assert!(
        apart.at(other).is_none(),
        "another reach's point is not the claim's"
    );
    let own = known(&face, p(100.0, 1.0, 0.0));
    let at = apart.at(own).expect("a point the claim's reach lists");
    assert_eq!(at.side(), Some(NonzeroSign::Positive));
    assert!((at.floor() - 1.0).abs() < 1e-12);
    let (again, _) = slab(50.0);
    assert!(
        at.over(&face) && at.over(&again) && !at.over(&beside) && !at.over(&wider),
        "a SomeNonzero stands where its point is listed"
    );
    assert!(matches!(
        some(&face, other, &Against::Surface(lifted.clone()), SOME, band),
        Err(SomeRefused::NotKnown)
    ));
    let wall = Surface::Cylinder {
        frame: frame(Point3::origin(), Vec3::new(0.0, 0.0, 1.0)),
        radius: geom::Radius::fixture_at(1.0, Tol::witness()),
    };
    let measured = Arc::new(Reach::of_frame(Point3::origin(), &wall));
    assert!(matches!(
        all(
            &measured,
            &Against::Surface(lifted.clone()),
            None,
            NAMES,
            band
        ),
        Err(AllRefused::NoRegion)
    ));
    assert!(
        zero.over(&measured).is_none(),
        "a measured length is no part"
    );
    let ball = Arc::new(Reach::Ball(face.ball()));
    assert!(
        matches!(
            all(&ball, &Against::Surface(lifted.clone()), None, NAMES, band),
            Err(AllRefused::NoRegion)
        ),
        "a ball holds no cover"
    );
}
