//! **A carrier's stored extent** (the geom-core README, "Stored
//! lengths"): each point it stores, with the radii it keeps about that
//! point. Where the session box is asked of a piece, its carrier's stored
//! extent is asked to lie in the session box scaled by the run's rounding
//! reach over the box's diagonal (`geom_core::tolerance::stored_extent_bound`):
//! each point, out to its radii along each axis.
//!
//! It is no cover: it holds how far the carrier's stored numbers reach,
//! which a reading takes in whatever piece of the carrier it is asked of.
//! It stands with the covers because it is, as they are, one reading per
//! carrier kind.
//!
//! A carrier held about a point of the piece it serves is asked that
//! point alone: an ellipse held on its arc lists its anchor, no radii. A
//! cone's apex is not asked here: it stands far off wherever a wall is nearly
//! parallel to its axis, so a reading from a far apex is outside what the
//! README promises, and a cone lists nothing. The one reader that asks it
//! ([`StoredPoint::Apex`]) is a cone's section read along its rulings. A spline, and an
//! approximated surface, list nothing today. A spline's control net is
//! its whole cover's hull, but the box is asked of a carrier over its
//! piece's span, which need not hold the net's far points; and an
//! approximated offset stores its distance. Both are filed
//! (`work/oneround/splines-and-approx-surfaces-list-no-stored-lengths.md`).

use geom_core::{Point3, Real, Vec3};

use crate::{Curve3, Surface};

/// **What a stored point is**, for the refusal that names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StoredPoint {
    /// A sphere's, a spheroid's, a torus's, a spindle's, a circle's, an ellipse's or a
    /// spiric's torus's stored centre.
    Centre,
    /// A cylinder's stored axis point, round or elliptic.
    AxisPoint,
    /// A plane's stored origin.
    PlaneOrigin,
    /// A line's stored origin.
    LineOrigin,
    /// The point an ellipse held on its arc is held about.
    Anchor,
    /// A cone's stored apex, asked by its section's ruling sweep alone
    /// (module docs).
    Apex,
    /// The foot of a spiric's plane from its torus's centre: the centre
    /// moved along the plane's normal by the plane's stored stand-off.
    SpiricPlane,
}

impl core::fmt::Display for StoredPoint {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::Centre => "a centre",
            Self::AxisPoint => "an axis point",
            Self::PlaneOrigin => "a plane's origin",
            Self::LineOrigin => "a line's origin",
            Self::Anchor => "an ellipse's anchor",
            Self::Apex => "a cone's apex",
            Self::SpiricPlane => "a spiric's plane",
        })
    }
}

/// **One stored point and the radii kept about it**: the point, and the
/// sum of the radii the carrier reaches from it (a torus's `R + r`), zero
/// where it keeps none.
#[derive(Clone, Copy, Debug)]
pub struct Stored<T: Real> {
    /// What the point is.
    pub what: StoredPoint,
    /// The stored point.
    pub point: Point3<T>,
    /// The radii the carrier reaches from the point, summed; zero for a
    /// plane's or a line's origin and an arc-held anchor.
    pub radii: T,
}

impl<T: Real> Stored<T> {
    /// **How far the stored extent reaches along an axis**: the point's
    /// largest `|coordinate|` plus its radii, the half-extent of the
    /// least origin-centred cube holding the point's ball.
    ///
    /// The radii count along every axis, a circle's own included: a
    /// reading adds two carriers' radii to their centres' distance, so two
    /// level rings of 1 km, one at each end of the box, would read 4,000 m
    /// against a diagonal of 3,464 m if their own axis counted none.
    #[must_use]
    pub fn reach(&self) -> T {
        let v = self.point - Point3::origin();
        v.x.abs().max(v.y.abs()).max(v.z.abs()) + self.radii
    }
}

/// **A carrier's stored extent**: at most two stored points, each with
/// its radii.
#[derive(Clone, Copy, Debug)]
pub struct StoredExtent<T: Real>([Option<Stored<T>>; 2]);

impl<T: Real> StoredExtent<T> {
    const NONE: Self = Self([None; 2]);

    fn of(stored: &[(StoredPoint, Point3<T>, T)]) -> Self {
        assert!(stored.len() <= 2, "a carrier stores at most two points");
        let mut out = Self::NONE;
        for (slot, &(what, point, radii)) in out.0.iter_mut().zip(stored) {
            *slot = Some(Stored { what, point, radii });
        }
        out
    }

    /// A carrier storing one point with radii `radii` about it.
    #[must_use]
    pub fn one(what: StoredPoint, point: Point3<T>, radii: T) -> Self {
        Self::of(&[(what, point, radii)])
    }

    /// Each stored point with its radii.
    pub fn iter(&self) -> impl Iterator<Item = Stored<T>> + '_ {
        self.0.iter().flatten().copied()
    }
}

impl<T: Real> Surface<T> {
    /// **The extent this surface stores** (module docs).
    #[must_use]
    pub fn stored_extent(&self) -> StoredExtent<T> {
        use StoredPoint::{AxisPoint, Centre, PlaneOrigin};
        match self {
            Self::Plane { frame } => StoredExtent::one(PlaneOrigin, frame.origin(), T::zero()),
            Self::Cylinder { frame, radius } => {
                StoredExtent::one(AxisPoint, frame.origin(), radius.get())
            }
            Self::EllipticCylinder { frame, section } => {
                StoredExtent::one(AxisPoint, frame.origin(), section.greatest())
            }
            // The apex is not asked (module docs).
            Self::Cone(_) => StoredExtent::NONE,
            Self::Sphere { frame, radius } => {
                StoredExtent::one(Centre, frame.origin(), radius.get())
            }
            // The ball about the centre that holds it.
            Self::Spheroid { frame, radii } => {
                StoredExtent::one(Centre, frame.origin(), radii.greatest())
            }
            Self::Torus { frame, ring } => StoredExtent::one(
                Centre,
                frame.origin(),
                ring.major_radius() + ring.minor_radius(),
            ),
            Self::Spindle { frame, sheet } => StoredExtent::one(
                Centre,
                frame.origin(),
                sheet.major_radius().abs() + sheet.minor_radius(),
            ),
            Self::Nurbs(_) | Self::Approx(_) => StoredExtent::NONE,
        }
    }
}

impl<T: Real> Curve3<T> {
    /// **The extent this curve stores** (module docs).
    #[must_use]
    pub fn stored_extent(&self) -> StoredExtent<T> {
        use StoredPoint::{Centre, LineOrigin, SpiricPlane};
        match self {
            Self::Line(line) => StoredExtent::one(LineOrigin, line.origin, T::zero()),
            Self::Circle(c) => c.stored_extent(),
            Self::Ellipse(e) => e.stored_extent(),
            Self::Spiric {
                frame,
                ring,
                offset,
            } => {
                let normal: Vec3<T> = frame.u_ref();
                StoredExtent::of(&[
                    (
                        Centre,
                        frame.origin(),
                        ring.major_radius() + ring.minor_radius(),
                    ),
                    (SpiricPlane, frame.origin() + normal * *offset, T::zero()),
                ])
            }
            Self::Nurbs(_) | Self::Periodic(_) => StoredExtent::NONE,
        }
    }
}
