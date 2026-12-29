//! **A support as its signed distance from the ball's centre**, in
//! certification arithmetic: value, direction and bends over a box.

use geom::Surface;
use geom_core::interval::certification::Certification;
use geom_core::{Bounds, CertifiedBounds, Interval, Point3, Vec3};

use super::V3;
use crate::SurfaceSide;

/// The locus a support is, its data crossed into certification
/// arithmetic, each direction made unit there.
#[derive(Clone, Copy, Debug)]
enum Shape {
    Plane {
        origin: V3,
        normal: V3,
    },
    Sphere {
        center: V3,
        radius: Interval,
    },
    Cylinder {
        origin: V3,
        axis: V3,
        radius: Interval,
    },
    /// One nappe, `axis` pointing from the apex into it, about a point of
    /// the axis at which it stands `rise` over the cosine of its angle from
    /// it. The point is where the cone is held, since a slender cone's apex
    /// is far from its wall.
    Cone {
        origin: V3,
        rise: Interval,
        axis: V3,
        sin: Interval,
        cos: Interval,
    },
    Torus {
        center: V3,
        axis: V3,
        major: Interval,
        minor: Interval,
    },
}

/// **One support and the side of it the band rests on**: `φ`, the
/// distance from the surface, positive on that side. A ball of radius `ρ`
/// rests on the support where its centre has `φ = ρ`, and `∇φ` there is
/// the unit direction from the contact to the centre.
#[derive(Clone, Copy, Debug)]
pub(super) struct Support {
    shape: Shape,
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

/// The second derivative of `φ`, as what it is a sum of.
#[derive(Clone, Copy, Debug)]
enum Bends {
    /// `k·(I − m⊗m)`: a sphere's.
    Round(Interval),
    /// `Σ kᵢ·tᵢ⊗tᵢ`.
    Lines([(Interval, V3); 2]),
}

/// `∇φ` and the second derivative of `φ` over a box.
#[derive(Clone, Copy, Debug)]
pub(super) struct Jet {
    /// `∇φ`, a unit vector.
    pub(super) m: V3,
    bends: Bends,
}

/// A point read against an axis: its height along it, its distance from
/// it, and the unit direction from it, each over the box.
struct Axial {
    height: Interval,
    distance: Interval,
    radial: V3,
}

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

/// A unit vector's enclosure, met with the cube that holds every one.
fn within_unit(v: V3) -> V3 {
    let clamp = |x: Interval| x.clamped_to(-1.0, 1.0);
    Vec3::new(clamp(v.x), clamp(v.y), clamp(v.z))
}

fn axial(x: V3, origin: V3, axis: V3) -> Axial {
    let q = x - origin;
    let height = q.dot(axis);
    let w = q - axis * height;
    let distance = length(w);
    Axial {
        height,
        distance,
        radial: within_unit(w / distance),
    }
}

impl Support {
    /// Whether it is `other`, to the last bit: the one a surface was read
    /// into is the one it is read into again.
    pub(super) fn is(&self, other: &Self) -> bool {
        let none = Interval::zero();
        let read = |s: &Self| match s.shape {
            Shape::Plane { origin, normal } => (0u8, [origin, normal], [none; 3]),
            Shape::Sphere { center, radius } => (1, [center; 2], [radius, none, none]),
            Shape::Cylinder {
                origin,
                axis,
                radius,
            } => (2, [origin, axis], [radius, none, none]),
            Shape::Cone {
                origin,
                rise,
                axis,
                sin,
                cos,
            } => (3, [origin, axis], [rise, sin, cos]),
            Shape::Torus {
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
        let shape = match *s {
            Surface::Plane { frame, .. } => Shape::Plane {
                origin: position(frame.origin()),
                normal: vector(frame.axis()).normalize(),
            },
            Surface::Sphere { frame, radius, .. } => Shape::Sphere {
                center: position(frame.origin()),
                radius: Interval::from_certified(radius.get()),
            },
            Surface::Cylinder { frame, radius, .. } => Shape::Cylinder {
                origin: position(frame.origin()),
                axis: vector(frame.axis()).normalize(),
                radius: Interval::from_certified(radius.get()),
            },
            Surface::Cone(cone) => {
                let origin = position(cone.held_point());
                let axis = vector(cone.axis()).normalize();
                let (sin, cos) =
                    crate::implicit::cone_sin_cos(cone.slope(), Interval::from_certified);
                let rise = Interval::from_certified(cone.radius()) * cos;
                // The nappe is a choice, and every reading of the cone is
                // of the one chosen: a point beside the apex picks one
                // whose distance the edge is then not at, and refuses.
                let height = (beside - origin).dot(axis);
                let opens = geom_core::interval::middle_of(height * sin + rise) >= 0.0;
                Shape::Cone {
                    origin,
                    axis: if opens { axis } else { -axis },
                    rise: if opens { rise } else { -rise },
                    sin,
                    cos,
                }
            }
            Surface::Torus { frame, ring } => Shape::Torus {
                center: position(frame.origin()),
                axis: vector(frame.axis()).normalize(),
                major: Interval::from_certified(ring.major_radius()),
                minor: Interval::from_certified(ring.minor_radius()),
            },
            Surface::EllipticCylinder { .. }
            | Surface::Spheroid { .. }
            | Surface::Spindle { .. }
            | Surface::Nurbs(_)
            | Surface::Approx(_) => return None,
        };
        Some(Self {
            shape,
            sign: match side {
                SurfaceSide::Inner => Interval::point(-1.0),
                SurfaceSide::Outer => Interval::point(1.0),
            },
        })
    }

    /// `φ` over the box `x`, by its formula.
    pub(super) fn value(&self, x: V3) -> Interval {
        let along_the_normal = match self.shape {
            Shape::Plane { origin, normal } => (x - origin).dot(normal),
            Shape::Sphere { center, radius } => length(x - center) - radius,
            Shape::Cylinder {
                origin,
                axis,
                radius,
            } => axial(x, origin, axis).distance - radius,
            Shape::Cone {
                origin,
                axis,
                rise,
                sin,
                cos,
            } => {
                let at = axial(x, origin, axis);
                at.distance * cos - at.height * sin - rise
            }
            Shape::Torus {
                center,
                axis,
                major,
                minor,
            } => {
                let at = axial(x, center, axis);
                ((at.distance - major).sqr() + at.height.sqr()).sqrt() - minor
            }
        };
        self.sign * along_the_normal
    }

    /// **`∇φ` and the bends of `φ` over the box `x`**, uncertified where
    /// the box reaches a point at which `φ` is not smooth.
    pub(super) fn jet(&self, x: V3) -> Jet {
        let flat = (Interval::zero(), V3::zero());
        let s = self.sign;
        let (n, bends) = match self.shape {
            Shape::Plane { normal, .. } => (normal, Bends::Lines([flat; 2])),
            Shape::Sphere { center, .. } => {
                let w = x - center;
                let d = length(w);
                (within_unit(w / d), Bends::Round(s / d))
            }
            Shape::Cylinder { origin, axis, .. } => {
                let at = axial(x, origin, axis);
                let round = (s / at.distance, axis.cross(at.radial));
                (at.radial, Bends::Lines([round, flat]))
            }
            Shape::Cone {
                origin,
                axis,
                sin,
                cos,
                ..
            } => {
                let at = axial(x, origin, axis);
                let round = (s * cos / at.distance, axis.cross(at.radial));
                (at.radial * cos - axis * sin, Bends::Lines([round, flat]))
            }
            Shape::Torus {
                center,
                axis,
                major,
                ..
            } => {
                let at = axial(x, center, axis);
                let off = at.distance - major;
                let d = (off.sqr() + at.height.sqr()).sqrt();
                let (cos, sin) = (
                    (off / d).clamped_to(-1.0, 1.0),
                    (at.height / d).clamped_to(-1.0, 1.0),
                );
                let tube = (s / d, axis * cos - at.radial * sin);
                let round = (s * cos / at.distance, axis.cross(at.radial));
                (at.radial * cos + axis * sin, Bends::Lines([tube, round]))
            }
        };
        Jet { m: n * s, bends }
    }

    /// **Every slope `φ` has over the box `x`**: `∇φ` where it is smooth,
    /// and on the support's axis the hull of the slopes beside it. `φ` is
    /// Lipschitz there, so `φ(y) − φ(x)` is `y − x` against a member of
    /// this hull (Lebourg), axis or no.
    pub(super) fn slopes(&self, x: V3) -> V3 {
        let any = Interval::from_bounds(-1.0, 1.0);
        let any = Vec3::new(any, any, any);
        let radial = |at: Axial| {
            if at.radial.x.is_certified()
                && at.radial.y.is_certified()
                && at.radial.z.is_certified()
            {
                at.radial
            } else {
                any
            }
        };
        match self.shape {
            Shape::Cone {
                origin,
                axis,
                sin,
                cos,
                ..
            } => (radial(axial(x, origin, axis)) * cos - axis * sin) * self.sign,
            Shape::Torus {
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
            Shape::Plane { .. } | Shape::Sphere { .. } | Shape::Cylinder { .. } => self.jet(x).m,
        }
    }

    /// The largest ball that rests on the support from inside, whatever
    /// the edge: its own radius.
    pub(super) fn bore(&self) -> Option<Interval> {
        let inside = self.sign.ends().is_some_and(|s| s.hi() < 0.0);
        match self.shape {
            Shape::Sphere { radius, .. } | Shape::Cylinder { radius, .. } => {
                inside.then_some(radius)
            }
            Shape::Torus { minor, .. } => inside.then_some(minor),
            Shape::Plane { .. } | Shape::Cone { .. } => None,
        }
    }

    /// Whether a ball whose centre lies anywhere in `x` has its contact on
    /// the support itself: on a cone, short of the apex.
    pub(super) fn holds_the_contact(&self, x: V3) -> bool {
        match self.shape {
            Shape::Cone {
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
            Shape::Plane { .. }
            | Shape::Sphere { .. }
            | Shape::Cylinder { .. }
            | Shape::Torus { .. } => true,
        }
    }

    /// The axis where a ball's centre reaches the support's own centre of
    /// curvature at a radius that depends on where along it: a cone's from
    /// inside, a torus's through its hole.
    pub(super) fn axis(&self) -> Option<(V3, V3)> {
        let inside = self.sign.ends().is_some_and(|s| s.hi() < 0.0);
        match self.shape {
            Shape::Cone { origin, axis, .. } => inside.then_some((origin, axis)),
            Shape::Torus { center, axis, .. } => (!inside).then_some((center, axis)),
            Shape::Plane { .. } | Shape::Sphere { .. } | Shape::Cylinder { .. } => None,
        }
    }
}

impl Support {
    /// `φ` at the height `a` on [`Support::axis`], and its slope along the
    /// axis there; a refusal for a support that has none.
    pub(super) fn on_the_axis(&self, a: Interval) -> (Interval, Interval) {
        let (value, slope) = match self.shape {
            Shape::Cone { sin, rise, .. } => (-(a * sin + rise), -sin),
            Shape::Torus { major, minor, .. } => {
                let d = (major.sqr() + a.sqr()).sqrt();
                (d - minor, a / d)
            }
            Shape::Plane { .. } | Shape::Sphere { .. } | Shape::Cylinder { .. } => {
                (Interval::refused(), Interval::refused())
            }
        };
        (self.sign * value, self.sign * slope)
    }
}

impl Jet {
    /// The second derivative of `φ` along `v` twice.
    pub(super) fn bend_along(&self, v: V3) -> Interval {
        match self.bends {
            Bends::Round(k) => k * (square(v) - self.m.dot(v).sqr()),
            Bends::Lines(lines) => lines
                .iter()
                .fold(Interval::zero(), |sum, (k, t)| sum + *k * t.dot(v).sqr()),
        }
    }

    /// The change of `∇φ` along `v`.
    pub(super) fn turned(&self, v: V3) -> V3 {
        match self.bends {
            Bends::Round(k) => (v - self.m * self.m.dot(v)) * k,
            Bends::Lines(lines) => lines
                .iter()
                .fold(V3::zero(), |sum, (k, t)| sum + *t * (*k * t.dot(v))),
        }
    }

    /// Whether the jet certifies.
    pub(super) fn is_certified(&self) -> bool {
        self.m.x.is_certified() && self.m.y.is_certified() && self.m.z.is_certified()
    }
}
