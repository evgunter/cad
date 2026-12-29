//! **A support as its signed distance from the ball's centre**, in
//! certification arithmetic: value, direction and bends over a box
//! ([`DistanceForm`] on the side that the band rests).

use geom::Surface;
use geom_core::interval::certification::Certification;
use geom_core::{Bounds, CertifiedBounds, DualInterval, Interval, Point3, Vec3};

use super::{V3, greatest, least};
use crate::distance_form::{DistanceForm, DistanceJet};
use crate::{Nappe, SurfaceSide};

/// **One support and the side of it the band rests on**: `φ`, the
/// distance from the surface, positive on that side. A ball of radius `ρ`
/// rests on the support where its centre has `φ = ρ`, and `∇φ` there is
/// the unit direction from the contact to the centre.
#[derive(Clone, Copy, Debug)]
pub(super) struct Support {
    form: DistanceForm<Interval>,
    /// `φ` over the distance along the chart's normal: one or minus one.
    sign: Interval,
}

/// Whether two enclosures have the same ends; a refusal is the same as none.
pub(super) fn one_enclosure(a: Interval, b: Interval) -> bool {
    a.ends()
        .zip(b.ends())
        .is_some_and(|(a, b)| a.lo() == b.lo() && a.hi() == b.hi())
}

/// [`one_enclosure`] in each coordinate.
pub(super) fn one_box(a: V3, b: V3) -> bool {
    one_enclosure(a.x, b.x) && one_enclosure(a.y, b.y) && one_enclosure(a.z, b.z)
}

/// `∇φ`, a unit vector `m`, and the second derivative of `φ` over a box.
pub(super) type Jet = DistanceJet<Interval>;

pub(super) fn vector<T: CertifiedBounds>(v: Vec3<T>) -> V3 {
    Vec3::new(
        Interval::from_certified(v.x),
        Interval::from_certified(v.y),
        Interval::from_certified(v.z),
    )
}

pub(super) fn position<T: CertifiedBounds>(p: Point3<T>) -> V3 {
    Vec3::new(
        Interval::from_certified(p.x),
        Interval::from_certified(p.y),
        Interval::from_certified(p.z),
    )
}

/// `|v|²`, each square taken whole, so that it is never below zero.
pub(super) fn square(v: V3) -> Interval {
    v.x.sqr() + v.y.sqr() + v.z.sqr()
}

/// `|v|`.
pub(super) fn length(v: V3) -> Interval {
    square(v).sqrt()
}

impl Support {
    /// Whether it is `other`, to the last bit: the one a surface was read
    /// into is the one it is read into again.
    pub(super) fn is(&self, other: &Self) -> bool {
        let none = Interval::zero();
        let read = |s: &Self| match s.form {
            DistanceForm::Plane { origin, normal } => (0u8, [origin, normal], [none; 3]),
            DistanceForm::Sphere { center, radius } => (1, [center; 2], [radius, none, none]),
            DistanceForm::Cylinder {
                origin,
                axis,
                radius,
            } => (2, [origin, axis], [radius, none, none]),
            DistanceForm::Cone {
                origin,
                rise,
                axis,
                sin,
                cos,
            } => (3, [origin, axis], [rise, sin, cos]),
            DistanceForm::Torus {
                center,
                axis,
                major,
                minor,
            } => (4, [center, axis], [major, minor, none]),
        };
        let ((kind, places, sizes), (their, at, of)) = (read(self), read(other));
        kind == their
            && one_enclosure(self.sign, other.sign)
            && places.into_iter().zip(at).all(|(a, b)| one_box(a, b))
            && sizes.into_iter().zip(of).all(|(a, b)| one_enclosure(a, b))
    }

    /// `s` with the ball on `side`, read at `beside`, a point by it,
    /// which says the nappe of a cone. `None` for a kind that has no
    /// distance in closed form here (an elliptic cylinder, a spheroid, a
    /// spindle sheet, a spline, a fit).
    pub(super) fn of<T: CertifiedBounds>(
        s: &Surface<T>,
        side: SurfaceSide,
        beside: V3,
    ) -> Option<Self> {
        let form = DistanceForm::of(s, Interval::from_certified)?;
        // The nappe is a choice, and every reading of the cone is of the
        // one chosen: a point beside the apex picks one whose distance the
        // edge is then not at, and refuses.
        let read = geom_core::interval::middle_of(form.nappe_at(beside, Interval::zero())) >= 0.0;
        Some(Self {
            form: form.on(if read { Nappe::Opening } else { Nappe::Mirror }),
            sign: match side {
                SurfaceSide::Inner => Interval::point(-1.0),
                SurfaceSide::Outer => Interval::point(1.0),
            },
        })
    }

    /// `φ` over the box `x`, by its formula.
    pub(super) fn value(&self, x: V3) -> Interval {
        self.sign * self.form.distance(x)
    }

    /// **`∇φ` and the bends of `φ` over the box `x`**, uncertified where
    /// the box reaches a point at which `φ` is not smooth.
    pub(super) fn jet(&self, x: V3) -> Jet {
        self.form.jet(x).times(self.sign)
    }

    /// [`Self::jet`] of a centre that moves, and how it moves with it.
    pub(super) fn jet_moved(&self, x: Vec3<DualInterval>) -> DistanceJet<DualInterval> {
        let sign = DualInterval::constant(self.sign);
        self.form.still().jet(x).times(sign)
    }

    /// Every slope that `φ` has over the box `x`, on a support's axis too
    /// ([`DistanceForm::slopes`]).
    pub(super) fn slopes(&self, x: V3) -> V3 {
        self.form.slopes(x) * self.sign
    }

    /// Whether the ball is on the side that the chart's normal points away
    /// from.
    fn inside(&self) -> bool {
        self.sign.ends().is_some_and(|s| s.hi() < 0.0)
    }

    /// Whether `φ` is convex over all of space: from outside a sphere, a
    /// cylinder or a cone, and of a plane.
    pub(super) fn is_convex(&self) -> bool {
        self.is_flat() || (!self.is_ring() && !self.inside())
    }

    /// Whether `φ` is concave over all of space: from inside a sphere, a
    /// cylinder or a cone, and of a plane.
    pub(super) fn is_concave(&self) -> bool {
        self.is_flat() || (!self.is_ring() && self.inside())
    }

    /// Whether the slopes at two places and the way between them lie in one
    /// plane, wherever the two are: a plane's and a sphere's do.
    pub(super) fn slopes_lie_in_one_plane(&self) -> bool {
        self.is_flat() || matches!(self.form, DistanceForm::Sphere { .. })
    }

    fn is_flat(&self) -> bool {
        matches!(self.form, DistanceForm::Plane { .. })
    }

    fn is_ring(&self) -> bool {
        matches!(self.form, DistanceForm::Torus { .. })
    }

    /// The largest ball that rests on the support from inside, whatever
    /// the edge: its own radius.
    pub(super) fn bore(&self) -> Option<Interval> {
        let inside = self.inside();
        match self.form {
            DistanceForm::Sphere { radius, .. } | DistanceForm::Cylinder { radius, .. } => {
                inside.then_some(radius)
            }
            DistanceForm::Torus { minor, .. } => inside.then_some(minor),
            DistanceForm::Plane { .. } | DistanceForm::Cone { .. } => None,
        }
    }

    /// **The most that a ball of radius `size` resting on the support may
    /// have of `size` times the second derivative of `φ`, along a unit
    /// vector**: nothing where the support bends away from it nowhere, and
    /// `1 − R/(R + size)` where it bends away with a radius of `R` at the
    /// least. Read so, it is under one however small `R` is, which a box
    /// about the centre shows only where it is smaller than `R`. A cone's
    /// `R` runs out at its apex, and is read where the ball rests whose
    /// centre lies in `x`; `None` where that may be the apex.
    pub(super) fn bends_away_at_most(&self, size: Interval, x: V3) -> Option<f64> {
        let tightest = match (self.form, self.inside()) {
            (DistanceForm::Cone { cos, .. }, false) => {
                let foot = self.form.foot_off_axis(x).filter(|f| least(*f) > 0.0)?;
                foot / cos
            }
            (DistanceForm::Plane { .. }, _)
            | (
                DistanceForm::Sphere { .. }
                | DistanceForm::Cylinder { .. }
                | DistanceForm::Cone { .. },
                true,
            ) => return Some(0.0),
            (
                DistanceForm::Sphere { radius, .. } | DistanceForm::Cylinder { radius, .. },
                false,
            ) => radius,
            (DistanceForm::Torus { minor, .. }, false) => minor,
            // Round the hole, on the wall's inner side.
            (DistanceForm::Torus { major, minor, .. }, true) => major - minor,
        };
        Some(greatest(
            Interval::one() - Interval::one() / (Interval::one() + size / tightest),
        ))
    }

    /// Whether a ball whose centre lies anywhere in `x` has its contact on
    /// the support itself: on a cone, short of the apex.
    pub(super) fn holds_the_contact(&self, x: V3) -> bool {
        self.form
            .foot_off_axis(x)
            .is_none_or(|off| off.ends().is_some_and(|l| l.lo() > 0.0))
    }

    /// The axis where a ball's centre reaches the support's own centre of
    /// curvature at a radius that depends on where along it: a cone's from
    /// inside, a torus's through its hole.
    pub(super) fn axis(&self) -> Option<(V3, V3)> {
        let inside = self.inside();
        match self.form {
            DistanceForm::Cone { origin, axis, .. } => inside.then_some((origin, axis)),
            DistanceForm::Torus { center, axis, .. } => (!inside).then_some((center, axis)),
            DistanceForm::Plane { .. }
            | DistanceForm::Sphere { .. }
            | DistanceForm::Cylinder { .. } => None,
        }
    }
}

impl Support {
    /// `φ` at the height `a` on [`Support::axis`], and its slope along the
    /// axis there; a refusal for a support that has none.
    pub(super) fn on_the_axis(&self, a: Interval) -> (Interval, Interval) {
        let (value, slope) = match self.form {
            DistanceForm::Cone { sin, rise, .. } => (-(a * sin + rise), -sin),
            DistanceForm::Torus { major, minor, .. } => {
                let d = (major.sqr() + a.sqr()).sqrt();
                (d - minor, a / d)
            }
            DistanceForm::Plane { .. }
            | DistanceForm::Sphere { .. }
            | DistanceForm::Cylinder { .. } => (Interval::refused(), Interval::refused()),
        };
        (self.sign * value, self.sign * slope)
    }
}
