//! **The lengths a carrier stores** (the geom-core README, "Float
//! rounding", "Stored lengths"): each radius it keeps, and each point it
//! keeps read as its distance from the session box's centre (the world's
//! origin), whether a centre, an apex or a point of an axis. Where the
//! session box is asked of a piece, each is asked against the run's
//! rounding reach.
//!
//! A carrier held about a point of the piece it serves stores its other
//! lengths about that point: an ellipse held on its arc lists its anchor
//! alone. A spline, and an approximated surface, list nothing today. A
//! spline's control net is its whole cover's hull, but the box is asked
//! of a carrier over its piece's span, which need not hold the net's far
//! points; and an approximated offset stores its distance. Both are filed
//! (`work/oneround/splines-and-approx-surfaces-list-no-stored-lengths.md`).

use geom_core::{Point3, Real};

use crate::{Curve3, Surface};

/// **What a stored length is**, for the refusal that names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StoredLength {
    /// A radius: a cylinder's, a sphere's, a circle's, or a torus's
    /// major or minor one.
    Radius,
    /// An ellipse's semi-axis.
    SemiAxis,
    /// A spiric's plane's stand-off from its torus's centre.
    Offset,
    /// A stored centre's distance from the box's centre.
    Centre,
    /// A cone's apex's distance from the box's centre.
    Apex,
    /// A cylinder's or a torus's stored axis point: its distance from
    /// the box's centre.
    AxisPoint,
    /// A plane's stored origin: its distance from the box's centre.
    PlaneOrigin,
    /// A line's stored origin: its distance from the box's centre.
    LineOrigin,
    /// The point an ellipse held on its arc is held about: its distance
    /// from the box's centre.
    Anchor,
}

impl core::fmt::Display for StoredLength {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::Radius => "a radius",
            Self::SemiAxis => "a semi-axis",
            Self::Offset => "a plane's stand-off",
            Self::Centre => "a centre",
            Self::Apex => "a cone's apex",
            Self::AxisPoint => "an axis point",
            Self::PlaneOrigin => "a plane's origin",
            Self::LineOrigin => "a line's origin",
            Self::Anchor => "an ellipse's anchor",
        })
    }
}

/// **A carrier's stored lengths**, at most four, each with what it is.
#[derive(Clone, Copy, Debug)]
pub struct StoredLengths<T>([Option<(StoredLength, T)>; 4]);

impl<T: Real> StoredLengths<T> {
    const NONE: Self = Self([None; 4]);

    pub(crate) fn of(lengths: &[(StoredLength, T)]) -> Self {
        assert!(lengths.len() <= 4, "a carrier stores at most four lengths");
        let mut out = Self::NONE;
        for (slot, &l) in out.0.iter_mut().zip(lengths) {
            *slot = Some(l);
        }
        out
    }

    /// Each stored length, with what it is.
    pub fn iter(&self) -> impl Iterator<Item = (StoredLength, T)> + '_ {
        self.0.iter().flatten().copied()
    }
}

/// A stored point's distance from the box's centre.
pub(crate) fn from_centre<T: Real>(p: Point3<T>) -> T {
    (p - Point3::origin()).norm()
}

impl<T: Real> Surface<T> {
    /// **The lengths this surface stores** (module docs).
    #[must_use]
    pub fn stored_lengths(&self) -> StoredLengths<T> {
        use StoredLength::{Apex, AxisPoint, Centre, PlaneOrigin, Radius};
        match self {
            Self::Plane { frame } => {
                StoredLengths::of(&[(PlaneOrigin, from_centre(frame.origin()))])
            }
            Self::Cylinder { frame, radius } => StoredLengths::of(&[
                (AxisPoint, from_centre(frame.origin())),
                (Radius, radius.get()),
            ]),
            Self::Cone { frame, .. } => StoredLengths::of(&[(Apex, from_centre(frame.origin()))]),
            Self::Sphere { frame, radius } => StoredLengths::of(&[
                (Centre, from_centre(frame.origin())),
                (Radius, radius.get()),
            ]),
            Self::Torus { frame, ring } => StoredLengths::of(&[
                (Centre, from_centre(frame.origin())),
                (Radius, ring.major_radius()),
                (Radius, ring.minor_radius()),
            ]),
            Self::Spindle { frame, sheet } => StoredLengths::of(&[
                (Centre, from_centre(frame.origin())),
                (Radius, sheet.major_radius().abs()),
                (Radius, sheet.minor_radius()),
            ]),
            Self::Nurbs(_) | Self::Approx(_) => StoredLengths::NONE,
        }
    }
}

impl<T: Real> Curve3<T> {
    /// **The lengths this curve stores** (module docs).
    #[must_use]
    pub fn stored_lengths(&self) -> StoredLengths<T> {
        use StoredLength::{Centre, LineOrigin, Offset, Radius};
        match self {
            Self::Line(line) => StoredLengths::of(&[(LineOrigin, from_centre(line.origin))]),
            Self::Circle(c) => c.stored_lengths(),
            Self::Ellipse(e) => e.stored_lengths(),
            Self::Spiric {
                frame,
                ring,
                offset,
            } => StoredLengths::of(&[
                (Centre, from_centre(frame.origin())),
                (Radius, ring.major_radius()),
                (Radius, ring.minor_radius()),
                (Offset, offset.abs()),
            ]),
            Self::Nurbs(_) | Self::Periodic(_) => StoredLengths::NONE,
        }
    }
}
