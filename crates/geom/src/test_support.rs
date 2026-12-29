//! **Test fixtures**, behind the `test-support` feature (on only
//! through dev-dependency edges): one fixture of every analytic kind,
//! for the rows that hold a field-by-field reader to the walks
//! ([`Surface::data`], [`Curve3::data`]); the NURBS segments a row hands
//! a spline door ([`nurbs_segment`], [`poisoned_nurbs_segment`]); and
//! the chart frames of [`reframed`].
//!
//! Each analytic kind is a builder over a flat scalar list, laid out in its
//! variant's field order, beside the number of scalars it reads. The
//! kinds are read off the kind rosters ([`SurfaceKind::ALL`],
//! [`CurveKind::ALL`]), so a variant added to [`Surface`] or [`Curve3`]
//! fails this module until it is given a builder or declared as not
//! read field by field.

pub mod collapsed;
pub mod held_arc;
pub mod walls;

use crate::datum::ANALYTIC_DATA_MAX;
use crate::{Curve3, CurveKind, Surface, SurfaceKind};
use core::num::NonZeroUsize;
use geom_core::spline::{KnotVector, Knots, SpanLocate};
use geom_core::{Point3, UnitVec3, Vec3};
use std::sync::Arc;

#[cfg(feature = "test-support")]
pub use crate::curves::nurbs::speed_cuts::{SpanCuts, SpeedCuts};

/// The knot spans that `f` cut into their speed pieces on this thread, how
/// many of them it had cut before, and its answer. A speed bound's first
/// read cuts each span it is over; a span its curve holds already is not
/// cut.
/// **On this thread alone**: a cut `f` hands to a worker is not counted.
#[cfg(feature = "test-support")]
pub fn speed_cuts_by<R>(f: impl FnOnce() -> R) -> (SpeedCuts, R) {
    crate::curves::nurbs::speed_cuts::told_apart_by(f)
}

/// One analytic kind: a builder over a flat scalar list, and how many
/// of the list's leading scalars it reads.
#[derive(Clone, Copy, Debug)]
pub struct AnalyticKind<K> {
    /// Builds the kind from `x`, reading `x[..scalars]` in field order,
    /// a radius read as a fixture's on the run's tolerance.
    pub build: fn(&[f64], geom_core::Tol) -> K,
    /// How many scalars `build` reads.
    pub scalars: usize,
}

/// A list of distinct, finite, positive scalars long enough for any
/// kind's builder, descending (`…, 2.0, 1.0`) but at the two scalars
/// a cone and a torus read at index 6 and 7, which are `0.875` and
/// `0.25`:
///
/// - a torus's or a spiric's major radius, read before its tube, is the
///   larger by more than half a unit (`0.625` at index 6, a whole unit
///   at index 9), so the ring stays past any run's band when a row
///   moves either by `0.5` ([`crate::RingTorus`]);
/// - a cone's slope, index 7, is positive ([`crate::ConeSlope`]).
#[must_use]
pub fn scalar_base() -> Vec<f64> {
    let mut base: Vec<f64> = (1..=3 * ANALYTIC_DATA_MAX)
        .rev()
        .map(|i| i as f64)
        .collect();
    base[6] = 0.875;
    base[7] = 0.25;
    base
}

fn pt(x: &[f64]) -> Point3<f64> {
    Point3::new(x[0], x[1], x[2])
}

fn dir(x: &[f64]) -> Vec3<f64> {
    Vec3::new(x[0], x[1], x[2])
}

/// [`scalar_base`] as `kind`'s builder reads it: a spindle sheet's two
/// datums swapped, so its major radius, read before its tube, is the
/// smaller (`R = 0.25` against `r = 0.875`, an apple past any run's band,
/// [`crate::SpindleSheet`]); every other kind's as it is.
#[must_use]
pub fn scalar_base_of(kind: SurfaceKind) -> Vec<f64> {
    let mut base = scalar_base();
    if kind == SurfaceKind::Spindle {
        base.swap(6, 7);
    }
    base
}

/// Every analytic surface kind, in declaration order, beside its kind
/// ([`scalar_base_of`] reads it its scalars).
#[must_use]
pub fn analytic_surfaces() -> Vec<(SurfaceKind, AnalyticKind<Surface<f64>>)> {
    SurfaceKind::ALL
        .into_iter()
        .filter_map(
            |kind| -> Option<(SurfaceKind, AnalyticKind<Surface<f64>>)> {
                Some((
                    kind,
                    match kind {
                        SurfaceKind::Plane => AnalyticKind {
                            build: |x, _tol| Surface::Plane {
                                frame: crate::Frame::new(
                                    pt(&x[0..3]),
                                    dir(&x[3..6]),
                                    dir(&x[6..9]),
                                ),
                            },
                            scalars: 9,
                        },
                        SurfaceKind::Cylinder => AnalyticKind {
                            build: |x, tol| Surface::Cylinder {
                                frame: crate::Frame::new(
                                    pt(&x[0..3]),
                                    dir(&x[3..6]),
                                    dir(&x[7..10]),
                                ),
                                radius: crate::Radius::fixture(x[6], tol),
                            },
                            scalars: 10,
                        },
                        SurfaceKind::EllipticCylinder => AnalyticKind {
                            build: |x, tol| Surface::EllipticCylinder {
                                frame: crate::Frame::new(
                                    pt(&x[0..3]),
                                    dir(&x[3..6]),
                                    dir(&x[8..11]),
                                ),
                                section: crate::SectionAxes::fixture(x[6], x[7], tol),
                            },
                            scalars: 11,
                        },
                        SurfaceKind::Cone => AnalyticKind {
                            build: |x, tol| {
                                Surface::Cone(crate::Cone::at_circle(
                                    crate::Frame::new(pt(&x[0..3]), dir(&x[3..6]), dir(&x[8..11])),
                                    crate::Radius::fixture(x[6], tol),
                                    crate::ConeSlope::fixture(x[7]),
                                ))
                            },
                            scalars: 11,
                        },
                        SurfaceKind::Sphere => AnalyticKind {
                            build: |x, tol| Surface::Sphere {
                                frame: crate::Frame::new(
                                    pt(&x[0..3]),
                                    dir(&x[4..7]),
                                    dir(&x[7..10]),
                                ),
                                radius: crate::Radius::fixture(x[3], tol),
                            },
                            scalars: 10,
                        },
                        SurfaceKind::Spheroid => AnalyticKind {
                            build: |x, tol| Surface::Spheroid {
                                frame: crate::Frame::new(
                                    pt(&x[0..3]),
                                    dir(&x[3..6]),
                                    dir(&x[8..11]),
                                ),
                                radii: crate::SpheroidRadii::fixture(x[6], x[7], tol),
                            },
                            scalars: 11,
                        },
                        SurfaceKind::Torus => AnalyticKind {
                            build: |x, tol| Surface::Torus {
                                frame: crate::Frame::new(
                                    pt(&x[0..3]),
                                    dir(&x[3..6]),
                                    dir(&x[8..11]),
                                ),
                                ring: crate::RingTorus::fixture(x[6], x[7], tol),
                            },
                            scalars: 11,
                        },
                        SurfaceKind::Spindle => AnalyticKind {
                            build: |x, tol| Surface::Spindle {
                                frame: crate::Frame::new(
                                    pt(&x[0..3]),
                                    dir(&x[3..6]),
                                    dir(&x[8..11]),
                                ),
                                sheet: crate::SpindleSheet::fixture(x[6], x[7], tol),
                            },
                            scalars: 11,
                        },
                        SurfaceKind::Nurbs | SurfaceKind::Approx => return None,
                    },
                ))
            },
        )
        .collect()
}

/// Every analytic carrier kind, in declaration order.
#[must_use]
pub fn analytic_curves() -> Vec<AnalyticKind<Curve3<f64>>> {
    CurveKind::ALL
        .into_iter()
        .filter_map(|kind| -> Option<AnalyticKind<Curve3<f64>>> {
            Some(match kind {
                CurveKind::Line => AnalyticKind {
                    build: |x, _tol| Curve3::line(pt(&x[0..3]), UnitVec3::along(dir(&x[3..6]))),
                    scalars: 6,
                },
                CurveKind::Circle => AnalyticKind {
                    build: |x, _tol| {
                        Curve3::circle(
                            pt(&x[0..3]),
                            dir(&x[3..6]),
                            geom_core::Size::fixture(x[6]),
                            dir(&x[7..10]),
                        )
                    },
                    scalars: 10,
                },
                CurveKind::Ellipse => AnalyticKind {
                    build: |x, _tol| {
                        Curve3::Ellipse(crate::Ellipse::new(
                            crate::Frame::new(pt(&x[0..3]), dir(&x[3..6]), dir(&x[8..11])),
                            geom_core::Size::fixture(x[6]),
                            geom_core::Size::fixture(x[7]),
                        ))
                    },
                    scalars: 11,
                },
                CurveKind::Spiric => AnalyticKind {
                    build: |x, tol| Curve3::Spiric {
                        frame: crate::Frame::new(pt(&x[0..3]), dir(&x[3..6]), dir(&x[6..9])),
                        ring: crate::RingTorus::fixture(x[9], x[10], tol),
                        offset: x[11],
                    },
                    scalars: 12,
                },
                CurveKind::Nurbs | CurveKind::Periodic => return None,
            })
        })
        .collect()
}

/// A degree-1 NURBS segment on `[0, 1]` from `a` to `b`, unit weights.
#[allow(clippy::expect_used)]
fn segment<T: SpanLocate>(a: Point3<T>, b: Point3<T>) -> Curve3<T> {
    let knots = Knots::from(KnotVector::unit_segment(NonZeroUsize::MIN))
        .fixture_at(geom_core::test_support::fixture::<T>);
    Curve3::Nurbs(Arc::new(
        crate::NurbsCurve3::new(knots, vec![a, b], vec![T::one(), T::one()])
            .expect("a degree-1 segment with unit weights validates"),
    ))
}

/// **A described NURBS carrier**: the degree-1 segment from `a` to `b`
/// on `[0, 1]`, unit weights — the smallest spline a row can hand a
/// door that refuses or reads splines as such.
#[must_use]
pub fn nurbs_segment(a: Point3<f64>, b: Point3<f64>) -> Curve3<f64> {
    segment(a, b)
}

/// **A NURBS carrier poisoned in every channel**: the degree-1 segment
/// whose two control points are the scalar's poison
/// (`net::poison_point`). It validates, so every evaluator answers it,
/// and every answer is poison.
#[must_use]
pub fn poisoned_nurbs_segment<T: SpanLocate>() -> Curve3<T> {
    let p = crate::net::poison_point::<T, Point3<T>>();
    segment(p, p)
}

/// **The frames a frame pin charts one surface on**, as `(t, flip)`
/// for [`reframed`]: the stored frame, the seam turned about the axis
/// to four other azimuths, and the axis flipped with the seam turned.
pub const CHART_FRAMES: [(f64, bool); 6] = [
    (0.0, false),
    (0.3, false),
    (1.0, false),
    (2.5, false),
    (-2.0, false),
    (0.7, true),
];

/// **One half of the double cone that the cone `surface` is a half of**:
/// itself where `way` is positive, and the other ([`crate::Cone::opposite`])
/// where it is not. Panics on any other kind.
#[must_use]
#[allow(clippy::panic)]
pub fn half(surface: &Surface<f64>, way: f64) -> Surface<f64> {
    let Surface::Cone(cone) = surface else {
        panic!("a cone has halves, a {:?} has none", surface.kind())
    };
    Surface::Cone(if way > 0.0 { *cone } else { cone.opposite() })
}

/// **`surface` on another chart**: its frame's seam turned by `t` about
/// its axis (or a plane's normal), and the axis flipped when `flip`, but
/// for a cone's, which runs into the cone.
/// The locus is the same, and only its chart moves. The turn's sine and
/// cosine are the workspace's pure-Rust `libm`'s ([`geom_core::Real`]),
/// so a chart is the same bits on every platform. A spline or a
/// spindle sheet has no frame to turn, and panics.
#[must_use]
pub fn reframed(surface: &Surface<f64>, t: f64, flip: bool) -> Surface<f64> {
    let turn = |axis: Vec3<f64>, u_ref: Vec3<f64>| {
        let (s, c) = geom_core::Real::sin_cos(t);
        let u = u_ref * c + axis.cross(u_ref) * s;
        if flip { (-axis, u) } else { (axis, u) }
    };
    match *surface {
        Surface::Plane {
            frame: carrier_frame,
        } => {
            let (origin, normal, u_ref) = (
                carrier_frame.origin(),
                carrier_frame.axis(),
                carrier_frame.u_ref(),
            );
            let (normal, u_ref) = turn(normal, u_ref);
            Surface::Plane {
                frame: crate::Frame::new(origin, normal, u_ref),
            }
        }
        Surface::Cylinder {
            frame: carrier_frame,
            radius,
        } => {
            let (origin, axis, u_ref) = (
                carrier_frame.origin(),
                carrier_frame.axis(),
                carrier_frame.u_ref(),
            );
            let (axis, u_ref) = turn(axis, u_ref);
            Surface::Cylinder {
                frame: crate::Frame::new(origin, axis, u_ref),
                radius,
            }
        }
        Surface::Cone(cone) => {
            let (axis, (_, u_ref)) = (cone.axis(), turn(cone.axis(), cone.u_ref()));
            Surface::Cone(cone.placed(crate::Frame::new(cone.held_point(), axis, u_ref)))
        }
        Surface::Sphere {
            frame: carrier_frame,
            radius,
        } => {
            let (center, axis, u_ref) = (
                carrier_frame.origin(),
                carrier_frame.axis(),
                carrier_frame.u_ref(),
            );
            let (axis, u_ref) = turn(axis, u_ref);
            Surface::Sphere {
                frame: crate::Frame::new(center, axis, u_ref),
                radius,
            }
        }
        Surface::Torus {
            frame: carrier_frame,
            ring,
        } => {
            let (center, axis, u_ref) = (
                carrier_frame.origin(),
                carrier_frame.axis(),
                carrier_frame.u_ref(),
            );
            let (axis, u_ref) = turn(axis, u_ref);
            Surface::Torus {
                frame: crate::Frame::new(center, axis, u_ref),
                ring,
            }
        }
        _ => unreachable!("only a framed analytic surface is reframed"),
    }
}

/// A described NURBS surface for rows that need one of the spline kind
/// and nothing more: the bilinear patch over `[0, 1]²` on `z = 0`.
///
/// # Panics
///
/// Never: the knots and net are fixed and valid.
#[must_use]
#[allow(clippy::unwrap_used)]
pub fn unit_patch() -> Surface<f64> {
    let kv = || {
        geom_core::spline::Knots::from(
            geom_core::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        )
    };
    let control = [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0)]
        .map(|(x, y)| Point3::new(x, y, 0.0))
        .to_vec();
    Surface::Nurbs(std::sync::Arc::new(
        crate::NurbsSurface::new(kv(), kv(), control, vec![1.0; 4]).unwrap(),
    ))
}
