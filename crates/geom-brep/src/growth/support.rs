//! **A support as its signed distance from the ball's centre**, in
//! certification arithmetic: value, direction and bends over a box
//! ([`DistanceForm`] on the side that the band rests).

use geom::Surface;
use geom_core::interval::certification::Certification;
use geom_core::{Bounds, CertifiedBounds, Interval, Point3, Vec3};

use super::V3;
use crate::distance_form::{Axial, DistanceForm, DistanceJet, axial};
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
fn one_enclosure(a: Interval, b: Interval) -> bool {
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

/// Whether each coordinate certifies.
pub(super) fn all_certified(v: V3) -> bool {
    v.x.is_certified() && v.y.is_certified() && v.z.is_certified()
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

    /// **Every slope `φ` has over the box `x`**: `∇φ` where it is smooth,
    /// and on the support's axis the hull of the slopes beside it. `φ` is
    /// Lipschitz there, so `φ(y) − φ(x)` is `y − x` against a member of
    /// this hull (Lebourg), axis or no.
    pub(super) fn slopes(&self, x: V3) -> V3 {
        let any = Interval::from_bounds(-1.0, 1.0);
        let any = Vec3::new(any, any, any);
        let radial = |at: Axial<Interval>| {
            if all_certified(at.radial) {
                at.radial
            } else {
                any
            }
        };
        match self.form {
            DistanceForm::Cone {
                origin,
                axis,
                sin,
                cos,
                ..
            } => (radial(axial(x, origin, axis)) * cos - axis * sin) * self.sign,
            DistanceForm::Torus {
                center,
                axis,
                major,
                ..
            } => {
                let at = axial(x, center, axis);
                let (off, height) = (at.distance - major, at.height);
                let d = (off.sqr() + height.sqr()).sqrt();
                (radial(at) * (off / d) + axis * (height / d)) * self.sign
            }
            DistanceForm::Plane { .. }
            | DistanceForm::Sphere { .. }
            | DistanceForm::Cylinder { .. } => self.jet(x).m,
        }
    }

    /// The largest ball that rests on the support from inside, whatever
    /// the edge: its own radius.
    pub(super) fn bore(&self) -> Option<Interval> {
        let inside = self.sign.ends().is_some_and(|s| s.hi() < 0.0);
        match self.form {
            DistanceForm::Sphere { radius, .. } | DistanceForm::Cylinder { radius, .. } => {
                inside.then_some(radius)
            }
            DistanceForm::Torus { minor, .. } => inside.then_some(minor),
            DistanceForm::Plane { .. } | DistanceForm::Cone { .. } => None,
        }
    }

    /// Whether a ball whose centre lies anywhere in `x` has its contact on
    /// the support itself: on a cone, short of the apex.
    pub(super) fn holds_the_contact(&self, x: V3) -> bool {
        match self.form {
            DistanceForm::Cone {
                origin,
                axis,
                rise,
                sin,
                cos,
            } => {
                // How far up the wall from the apex, times the sine.
                let at = axial(x, origin, axis);
                ((at.distance * sin + at.height * cos) * sin + rise * cos)
                    .ends()
                    .is_some_and(|l| l.lo() > 0.0)
            }
            DistanceForm::Plane { .. }
            | DistanceForm::Sphere { .. }
            | DistanceForm::Cylinder { .. }
            | DistanceForm::Torus { .. } => true,
        }
    }

    /// The axis where a ball's centre reaches the support's own centre of
    /// curvature at a radius that depends on where along it: a cone's from
    /// inside, a torus's through its hole.
    pub(super) fn axis(&self) -> Option<(V3, V3)> {
        let inside = self.sign.ends().is_some_and(|s| s.hi() < 0.0);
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
