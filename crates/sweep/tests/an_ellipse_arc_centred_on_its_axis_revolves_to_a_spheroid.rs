//! **A profile whose ellipse arc sweeps a spheroid is turned down for the
//! kind and nothing else**: the revolve picks the wall
//! (`sweep::revolve`'s own rows hold which), and no reading of a face at
//! rest takes a spheroid yet
//! (`work/ovoid/a-spheroid-face-is-read-by-every-reader-at-rest.md`), so
//! the build stops at the first of its edges or joins to ask for one. The
//! geometry is sound, so a refusal that blamed it would be wrong.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom::SurfaceKind;
use geom_brep::recourse::Reading;
use geom_brep::{CertifyError, WedgeRung};
use geom_core::{Ellipse2, NOT_YET_ENDING, Point2, Tol, UnitVec2, Vec2};
use profile::{Profile, ProfileLoop, RawLoop, Segment, SketchPlane};
use sweep::{Revolution, RevolveAxis, RevolveError};
use topo::EulerOpError;

/// The arc about `(x, 0)` of the ellipse of radii `a` across y and `c`
/// along it, by `sweep`.
fn arc(x: f64, a: f64, c: f64, sweep: f64) -> Segment<f64> {
    Segment::Ellipse(Ellipse2 {
        centre: Point2::new(x, 0.0),
        principal: UnitVec2::exact_x(),
        semi_u: a,
        semi_v: c,
        sweep,
    })
}

/// The half ellipse, closed along the axis: a whole spheroid's meridian.
fn half(x: f64, a: f64, c: f64) -> ProfileLoop<f64> {
    RawLoop::new([
        (Point2::new(x, -c), arc(x, a, c, PI)),
        (Point2::new(x, c), Segment::Line),
    ])
}

/// A solid of a spheroid's band between two planes, `cone` of whose
/// height past the lower one runs down to a point: the lily's bud where it
/// is positive.
fn zone(x: f64, cone: f64) -> ProfileLoop<f64> {
    let (a, c, at) = (1.0_f64, 1.5_f64, 0.6_f64);
    let (r, h) = (a * at.cos(), c * at.sin());
    let foot = Point2::new(x, -h - cone);
    let mut chain = vec![(foot, Segment::Line)];
    chain.extend([
        (Point2::new(x + r, -h), arc(x, a, c, 2.0 * at)),
        (Point2::new(x + r, h), Segment::Line),
        (Point2::new(x, h + cone), Segment::Line),
    ]);
    RawLoop::new(chain)
}

/// The kind a refusal of the build names, `None` where it is about
/// anything else.
fn unbuilt_kind(refused: &RevolveError) -> Option<SurfaceKind> {
    match refused {
        RevolveError::Op {
            source:
                EulerOpError::DescriptionUncertified {
                    error: CertifyError::KindUnbuilt { kind },
                    ..
                },
        } => Some(*kind),
        RevolveError::SliverRim { escalation, .. }
        | RevolveError::SliverJoin { escalation, .. } => match escalation.rung() {
            WedgeRung::Kind(kind) => Some(kind),
            _ => None,
        },
        _ => None,
    }
}

/// **Each body the revolve owes, full and as a wedge, refuses for the
/// spheroid**: prolate and oblate, a band between two planes, and the
/// lily's bud between two cones, at the origin and as far
/// from it as the session box holds the whole body. Each says that the
/// kernel does not read the kind yet, and asks for no change.
#[test]
fn a_spheroids_revolve_is_refused_for_its_kind_alone() {
    let tol = Tol::witness();
    for x in [0.0, 990.0] {
        for (name, lp) in [
            ("prolate", half(x, 1.0, 1.5)),
            ("oblate", half(x, 1.5, 1.0)),
            ("zone", zone(x, 0.0)),
            ("bud", zone(x, 0.8)),
        ] {
            let vp = Profile::new(SketchPlane::xy(), vec![lp])
                .validate(tol)
                .unwrap();
            let axis = RevolveAxis {
                origin: Point2::new(x, 0.0),
                dir: Vec2::new(0.0, 1.0),
            };
            for turn in [Revolution::Full, Revolution::Partial(1.0)] {
                sweep::revolve_admits(&vp, axis, turn, tol)
                    .unwrap_or_else(|e| panic!("{name} at {x}, {turn:?}: {e:?}"));
                let Err(refused) = sweep::revolve(&vp, axis, turn, tol) else {
                    panic!("{name} at {x}, {turn:?}: no reader takes a spheroid");
                };
                assert_eq!(
                    unbuilt_kind(&refused),
                    Some(SurfaceKind::Spheroid),
                    "{name} at {x}, {turn:?}: {refused:?}"
                );
                let said = refused.render(Reading::Build);
                assert!(said.contains("spheroid"), "{said}");
                assert!(
                    said.contains(NOT_YET_ENDING) || said.contains("the geometry is valid"),
                    "{said}"
                );
                assert!(!said.contains("Recourse:"), "it asks for a change: {said}");
            }
        }
    }
}
