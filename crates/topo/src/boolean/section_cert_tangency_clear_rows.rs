//! **The guard reads a tangency the region does not reach as apart**
//! ([`super::of_pair_section`] over `geom_brep::pair_section`, whose arms
//! keep a tangency among the section's verdicts only where the region
//! reaches its locus): plane × cylinder's tangent ruling, two cylinders'
//! tangent ruling, outer touch and pinch, and a cone's touch on a rod and
//! on a narrow cone, each against a region clear of the locus (no
//! component, so W0's apart) and a region about it (read as on main: an
//! unbounded ruling, a touch, or R-tan for the pinch). Every pose is read
//! as written and again on an oblique axis with a moved origin
//! (`Placed::oblique`), in both operand orders.
//!
//! Every row names the mutant that turns it red.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::search_kit::band;
use super::*;
use core::f64::consts::FRAC_PI_4;
use geom::Surface;
use geom_core::test_support::Placed;
use geom_core::{Point3, Vec3};

fn p(x: f64, y: f64, z: f64) -> Point3<f64> {
    Point3::new(x, y, z)
}

fn plane(at: Placed, origin: Point3<f64>, normal: Vec3<f64>) -> Surface<f64> {
    let normal = at.vec(normal.normalize());
    Surface::Plane {
        frame: geom::Frame::new(at.point(origin), normal, normal.orthonormal_basis().0),
    }
}

fn wall(at: Placed, origin: Point3<f64>, axis: Vec3<f64>, r: f64) -> Surface<f64> {
    let axis = at.vec(axis.normalize());
    Surface::Cylinder {
        frame: geom::Frame::new(at.point(origin), axis, axis.orthonormal_basis().0),
        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
    }
}

fn cone(at: Placed, apex: Point3<f64>, axis: Vec3<f64>, alpha: f64) -> Surface<f64> {
    let axis = at.vec(axis.normalize());
    Surface::Cone(geom::Cone::at_apex(
        geom::Frame::new(at.point(apex), axis, axis.orthonormal_basis().0),
        geom::ConeSlope::fixture_half_angle(alpha),
    ))
}

/// The guard's reading of `f` against `g` over `region`, through the
/// value as the boolean asks it (the section certificate's classifier).
fn guarded(f: &Surface<f64>, g: &Surface<f64>, region: ExtentBall<f64>) -> Section<f64> {
    super::classify(
        f,
        g,
        &geom_brep::Reach::Ball(region),
        Some(region),
        Some(geom_brep::SsiLane::marched()),
        band(),
    )
}

/// What the guard reads where the region reaches the locus.
#[derive(Clone, Copy, Debug)]
enum Reached {
    /// One unbounded component: a ruling the region cuts (W1).
    Ruling,
    /// A touch at one point, named by the decided tangency.
    Touch,
    /// R-tan, named by the decided tangency.
    Tangent,
}

/// **One pose**: its two surfaces in the base frame, the nearest point
/// of its tangent locus, the side the clear region stands on and how far
/// its centre stands, and what the guard reads where the region reaches
/// it.
struct Pose {
    label: &'static str,
    pair: fn(Placed) -> (Surface<f64>, Surface<f64>),
    locus: Point3<f64>,
    off: Vec3<f64>,
    d: f64,
    reached: Reached,
}

fn poses() -> Vec<Pose> {
    let q = p(0.0, 1.0, 1.0);
    vec![
        Pose {
            label: "a plane tangent to a wall along a ruling",
            pair: |at| {
                (
                    plane(at, p(1.0, 0.0, 0.0), Vec3::unit_x()),
                    wall(at, Point3::origin(), Vec3::unit_z(), 1.0),
                )
            },
            locus: p(1.0, 0.0, 0.3),
            off: Vec3::unit_x(),
            d: 4.0,
            reached: Reached::Ruling,
        },
        Pose {
            label: "parallel walls touching outside along a ruling",
            pair: |at| {
                (
                    wall(at, Point3::origin(), Vec3::unit_z(), 1.0),
                    wall(at, p(1.5, 0.0, 0.0), Vec3::unit_z(), 0.5),
                )
            },
            locus: p(1.0, 0.0, 0.3),
            off: Vec3::unit_y(),
            d: 4.0,
            reached: Reached::Ruling,
        },
        Pose {
            label: "parallel walls touching inside along a ruling",
            pair: |at| {
                (
                    wall(at, Point3::origin(), Vec3::unit_z(), 1.0),
                    wall(at, p(0.5, 0.0, 0.0), Vec3::unit_z(), 0.5),
                )
            },
            locus: p(1.0, 0.0, 0.3),
            off: Vec3::unit_x(),
            d: 4.0,
            reached: Reached::Ruling,
        },
        Pose {
            label: "crossing walls touching outside at a point",
            pair: |at| {
                (
                    wall(at, Point3::origin(), Vec3::unit_z(), 1.0),
                    wall(at, p(0.0, 1.5, 0.0), Vec3::unit_x(), 0.5),
                )
            },
            locus: p(0.0, 1.0, 0.0),
            off: -Vec3::unit_y(),
            d: 4.0,
            reached: Reached::Touch,
        },
        Pose {
            label: "a rod touching the cone from outside",
            pair: |at| {
                let q = p(0.0, 1.0, 1.0);
                let n = Vec3::new(0.0, 1.0, -1.0).normalize();
                (
                    cone(at, Point3::origin(), Vec3::unit_z(), FRAC_PI_4),
                    wall(at, q + n * 0.3, Vec3::unit_x(), 0.3),
                )
            },
            locus: q,
            off: Vec3::new(0.0, -2.0, 1.0),
            d: 20f64.sqrt(),
            reached: Reached::Touch,
        },
        Pose {
            label: "a narrow cone touching the cone from outside",
            pair: |at| {
                let q = p(0.0, 1.0, 1.0);
                let n = Vec3::new(0.0, 1.0, -1.0).normalize();
                let beta: f64 = 0.3;
                (
                    cone(at, Point3::origin(), Vec3::unit_z(), FRAC_PI_4),
                    cone(
                        at,
                        q - Vec3::unit_x() * 2.0,
                        Vec3::unit_x() * beta.cos() + n * beta.sin(),
                        beta,
                    ),
                )
            },
            locus: q,
            off: Vec3::new(0.0, -2.0, 1.0),
            d: 20f64.sqrt(),
            reached: Reached::Touch,
        },
        Pose {
            label: "the pinch: the thinner wall touching the fatter from inside",
            pair: |at| {
                (
                    wall(at, Point3::origin(), Vec3::unit_z(), 1.0),
                    wall(at, p(0.0, 0.5, 0.0), Vec3::unit_x(), 0.5),
                )
            },
            // The lobes are listed wherever the region is not decided
            // clear of the pair's own ball, so the clear region stands
            // far off.
            locus: p(0.0, 1.0, 0.0),
            off: -Vec3::unit_z(),
            d: 30.0,
            reached: Reached::Tangent,
        },
    ]
}

/// **A tangency the region is clear of reads apart, and one it reaches
/// reads as on main**, in every pose ([`poses`]), both frames and both
/// orders: a region about the far side of the locus, clear of it by
/// `d/2` (the pinch's clear of the pair's ball), reads no component
/// (W0's apart); a region of radius 2 about the locus reads the cut
/// ruling (unbounded, W1), the touch at its point (named by the decided
/// tangency, on both carriers), or R-tan.
///
/// Where the cone sweep's ceiling over the touch's core reads in band
/// (`RulingRead::Tangency`; the narrow cone on the oblique axis at ε
/// 1e-6, the rod there at 1e-12), the value escalates before it reads
/// the region, so both regions read R-tan by that name, which the row
/// checks on the value's own escalation (not on the guard's reading under
/// test) and then skips the pose, one pose at most, on the oblique axis
/// (`work/sectcone/a-narrow-cones-crossing-escalates-its-ruling-tangency-at-the-widest-band.md`).
///
/// Red against `geom_brep`'s arms keeping the tangency whatever the
/// region (the cylinder pair's `reached`, plane × cylinder's, the cone
/// sweep's `held` filter): the clear region then reads R-tan.
#[test]
fn a_tangency_the_region_is_clear_of_reads_apart() {
    let ruling_tangency = geom_brep::RulingRead::Tangency.erased();
    // The value's own escalation, read apart from the guard under test.
    let escalated = |f: &Surface<f64>, g: &Surface<f64>, region| {
        matches!(
            geom_brep::pair_section(f, g, Some(region), Some(geom_brep::SsiLane::marched()), band()),
            Err(geom_brep::SectionError::Escalated(diag))
                if diag.predicate == Some(ruling_tangency)
        )
    };
    let mut skipped = Vec::new();
    for pose in poses() {
        for at in [Placed::identity(), Placed::oblique()] {
            let (a, b) = (pose.pair)(at);
            let clear = ExtentBall::fixture(
                at.point(pose.locus - pose.off.normalize() * pose.d),
                pose.d / 2.0,
            );
            let near = ExtentBall::fixture(at.point(pose.locus), 2.0);
            for (order, f, g) in [("a, b", &a, &b), ("b, a", &b, &a)] {
                let what = format!("{}, {at:?}, {order}", pose.label);
                let reached = guarded(f, g, near);
                if escalated(f, g, near) {
                    skipped.push((pose.label, at.angle, order));
                    for region in [near, clear] {
                        assert!(
                            escalated(f, g, region)
                                && matches!(guarded(f, g, region), Section::Tangent(name) if name == ruling_tangency),
                            "{what}: an escalated sweep escalates over every region, the guard R-tan by its name"
                        );
                    }
                    continue;
                }
                match guarded(f, g, clear) {
                    Section::Components { parts, .. } => {
                        assert!(parts.is_empty(), "{what}: clear, no component: {parts:?}");
                    }
                    other => panic!("{what}: clear, apart, got {other:?}"),
                }
                match (pose.reached, &reached) {
                    (Reached::Ruling, Section::Components { parts, .. }) => {
                        let [c] = parts.as_slice() else {
                            panic!("{what}: reached, one ruling: {parts:?}");
                        };
                        assert!(c.unbounded, "{what}: reached, cut by the region");
                    }
                    (Reached::Touch, Section::Touch(t)) => {
                        for s in [f, g] {
                            let r = geom_brep::implicit_residual(s, t.at);
                            assert!(
                                r.abs() <= 1e-6,
                                "{what}: reached, the touch {:?} is {r:e} off {s:?}",
                                t.at
                            );
                        }
                    }
                    (Reached::Tangent, Section::Tangent(name)) => {
                        assert_eq!(
                            *name,
                            geom_brep::CcDecision::CrossingNest.erased(),
                            "{what}: reached, R-tan by the nest"
                        );
                    }
                    (want, got) => panic!("{what}: reached, {want:?}, got {got:?}"),
                }
            }
        }
    }
    // The measured escalations: one cone pose on the oblique axis, in
    // its two orders, at ε 1e-6 or at 1e-12 (none at the default).
    assert!(
        skipped.len() <= 2
            && skipped
                .iter()
                .all(|&(label, angle, _)| angle != 0.0 && label.contains("cone")),
        "at most one cone pose escalates, on the oblique axis: {skipped:?}"
    );
}
