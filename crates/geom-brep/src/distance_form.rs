//! **The kinds whose signed distance has a closed form**, read at any
//! scalar: the distance along the chart normal, its gradient, and its
//! second derivative. The growth of a blend reads it over boxes
//! (`growth::support`), and a blend's fit at points
//! (`blend_fit::support`).
//!
//! With `q` the offset of a point square to the axis, `h` its height along
//! it and `e = q/|q|`:
//!
//! | kind | distance | gradient | second derivative |
//! |---|---|---|---|
//! | plane | `n·(x − o)` | `n` | none |
//! | sphere | `\|x − o\| − r` | `(x − o)/\|x − o\|` | `1/\|x − o\|` square to it |
//! | cylinder | `\|q\| − r` | `e` | `1/\|q\|` round the axis |
//! | cone, one nappe | `\|q\| cos α − h sin α − r cos α` | `e cos α − a sin α` | `cos α/\|q\|` round the axis |
//! | ring torus | `D − r`, `D = \|(\|q\| − R, h)\|` | `((\|q\| − R)e + h·a)/D` | `1/D` round the tube, `(\|q\| − R)/(D\|q\|)` round the axis |

use geom::Surface;
use geom_core::{DualInterval, Interval, Real, Vec3};

use crate::Nappe;

/// A support's signed distance, each direction made unit at the scalar. A
/// place is held as its offset from the coordinates' origin.
#[derive(Clone, Copy, Debug)]
pub(crate) enum DistanceForm<T: Real> {
    Plane {
        origin: Vec3<T>,
        normal: Vec3<T>,
    },
    Sphere {
        center: Vec3<T>,
        radius: T,
    },
    Cylinder {
        origin: Vec3<T>,
        axis: Vec3<T>,
        radius: T,
    },
    /// One nappe, `axis` pointing from the apex into it, about a point of
    /// the axis at which it stands `rise` over the cosine of its angle from
    /// it. The point is where the cone is held, since a slender cone's apex
    /// is far from its wall.
    Cone {
        origin: Vec3<T>,
        rise: T,
        axis: Vec3<T>,
        sin: T,
        cos: T,
    },
    Torus {
        center: Vec3<T>,
        axis: Vec3<T>,
        major: T,
        minor: T,
    },
}

/// A second derivative of the distance, as what it is a sum of.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Bends<T: Real> {
    /// `k·(I − m⊗m)`, `m` the gradient: a sphere's.
    Round(T),
    /// `Σ kᵢ·tᵢ⊗tᵢ`.
    Lines([(T, Vec3<T>); 2]),
}

/// The gradient and the second derivative of the distance.
#[derive(Clone, Copy, Debug)]
pub(crate) struct DistanceJet<T: Real> {
    /// The gradient, a unit vector.
    pub(crate) m: Vec3<T>,
    pub(crate) bends: Bends<T>,
}

/// A point read against an axis: its height along it, its distance from
/// it, and the unit direction from it.
struct Axial<T: Real> {
    height: T,
    distance: T,
    radial: Vec3<T>,
}

/// **Where a distance stops being smooth, from a place**: how far the
/// place is from each set of points where the distance is not smooth, and
/// how sharply it curves beside each. Each is `None` where the kind has
/// none.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Room<T> {
    /// From the axis, or from a sphere's centre, and the bend there times
    /// that distance (the module's table).
    pub(crate) axis: Option<(T, T)>,
    /// From the centre line of a torus's tube. The bend there is one over
    /// it.
    pub(crate) tube: Option<T>,
    /// Of the place's foot on a cone's nappe from the axis: a foot leaves
    /// the nappe at the apex, before the place is at the axis where the
    /// place is outside.
    pub(crate) foot: Option<T>,
}

impl<T: Real> Room<T> {
    /// A plane's: its distance is smooth everywhere.
    pub(crate) const WHOLE: Self = Self {
        axis: None,
        tube: None,
        foot: None,
    };

    /// How far a point can go from the place with the distance still
    /// smooth there, and its foot on the support: `None` for any way.
    pub(crate) fn size(&self) -> Option<T> {
        let axis = self.axis.map(|(off, _)| off);
        [axis, self.tube, self.foot]
            .into_iter()
            .flatten()
            .reduce(T::min)
    }

    /// The most that the unit normal turns by the metre within `reach` of
    /// the place: the largest second derivative of the distance there. The
    /// distances fall no faster than the point moves. No bound where one
    /// of them is not shown to stay above zero.
    pub(crate) fn turning(&self, reach: T) -> T {
        let tube = self.tube.map(|off| (off, T::one()));
        [self.axis, tube]
            .into_iter()
            .flatten()
            .map(|(off, bend)| bend / (off - reach).max(T::zero()))
            .fold(T::zero(), T::max)
    }
}

/// A number between −1 and 1, its enclosure cut to that.
fn within_one<T: Real>(x: T) -> T {
    x.max(-T::one()).min(T::one())
}

/// A unit vector, its enclosure cut to the cube that holds every one.
fn within_unit<T: Real>(v: Vec3<T>) -> Vec3<T> {
    Vec3::new(within_one(v.x), within_one(v.y), within_one(v.z))
}

/// `x`'s height along the axis through `origin`, and its distance from it.
fn beside<T: Real>(x: Vec3<T>, origin: Vec3<T>, axis: Vec3<T>) -> (T, T) {
    let q = x - origin;
    let height = q.dot(axis);
    (height, (q - axis * height).norm())
}

/// `x` against the axis through `origin`.
fn axial<T: Real>(x: Vec3<T>, origin: Vec3<T>, axis: Vec3<T>) -> Axial<T> {
    let q = x - origin;
    let height = q.dot(axis);
    let (radial, distance) = (q - axis * height).direction_and_length();
    Axial {
        height,
        distance,
        radial: within_unit(radial),
    }
}

impl<T: Real> DistanceForm<T> {
    /// `s`, its numbers taken to the scalar by `crossed`. A cone is read
    /// as the nappe that it opens along ([`Self::on`]). `None` for a kind
    /// with no form here.
    pub(crate) fn of<U: Real>(s: &Surface<U>, crossed: impl Fn(U) -> T + Copy) -> Option<Self> {
        let vector = |v: Vec3<U>| Vec3::new(crossed(v.x), crossed(v.y), crossed(v.z));
        let place = |p: geom_core::Point3<U>| Vec3::new(crossed(p.x), crossed(p.y), crossed(p.z));
        Some(match *s {
            Surface::Plane { frame } => Self::Plane {
                origin: place(frame.origin()),
                normal: vector(frame.axis()).normalize(),
            },
            Surface::Sphere { frame, radius } => Self::Sphere {
                center: place(frame.origin()),
                radius: crossed(radius.get()),
            },
            Surface::Cylinder { frame, radius } => Self::Cylinder {
                origin: place(frame.origin()),
                axis: vector(frame.axis()).normalize(),
                radius: crossed(radius.get()),
            },
            Surface::Cone(ref cone) => {
                let (sin, cos) = crate::implicit::cone_sin_cos(cone.slope(), crossed);
                Self::Cone {
                    origin: place(cone.held_point()),
                    axis: vector(cone.axis()).normalize(),
                    rise: crossed(cone.radius()) * cos,
                    sin,
                    cos,
                }
            }
            Surface::Torus { frame, ring } => Self::Torus {
                center: place(frame.origin()),
                axis: vector(frame.axis()).normalize(),
                major: crossed(ring.major_radius()),
                minor: crossed(ring.minor_radius()),
            },
            Surface::EllipticCylinder { .. }
            | Surface::Spheroid { .. }
            | Surface::Spindle { .. }
            | Surface::Nurbs(_)
            | Surface::Approx(_) => return None,
        })
    }

    /// **Which nappe of a cone the point `x` stands at `level` from**, by a
    /// sign: not negative for the one read now, negative for the other.
    ///
    /// With `t` the point's height over the apex times `sin α`, it stands
    /// `|q| cos α ∓ t` from the two. The first is the nearer to `level`
    /// where `(|q| cos α − level)·t ≥ 0`. Both are as near only where the
    /// nappes meet, at the apex. One for any other kind.
    pub(crate) fn nappe_at(&self, x: Vec3<T>, level: T) -> T {
        match *self {
            Self::Cone {
                origin,
                axis,
                rise,
                sin,
                cos,
            } => {
                let (height, distance) = beside(x, origin, axis);
                (distance * cos - level) * (height * sin + rise)
            }
            Self::Plane { .. }
            | Self::Sphere { .. }
            | Self::Cylinder { .. }
            | Self::Torus { .. } => T::one(),
        }
    }

    /// The form on `nappe`, counted from the one read now. The chart
    /// normal points away from the axis on both, so the distance keeps its
    /// sign. Any other kind is itself.
    pub(crate) fn on(self, nappe: Nappe) -> Self {
        match self {
            Self::Cone {
                origin,
                rise,
                axis,
                sin,
                cos,
            } if nappe == Nappe::Mirror => Self::Cone {
                origin,
                rise: -rise,
                axis: -axis,
                sin,
                cos,
            },
            form => form,
        }
    }

    /// The point that the distance is taken from.
    pub(crate) fn origin(&self) -> Vec3<T> {
        match *self {
            Self::Plane { origin, .. }
            | Self::Cylinder { origin, .. }
            | Self::Cone { origin, .. } => origin,
            Self::Sphere { center, .. } | Self::Torus { center, .. } => center,
        }
    }

    /// The signed distance of `x` along the chart normal.
    pub(crate) fn distance(&self, x: Vec3<T>) -> T {
        match *self {
            Self::Plane { origin, normal } => (x - origin).dot(normal),
            Self::Sphere { center, radius } => (x - center).norm() - radius,
            Self::Cylinder {
                origin,
                axis,
                radius,
            } => beside(x, origin, axis).1 - radius,
            Self::Cone {
                origin,
                axis,
                rise,
                sin,
                cos,
            } => {
                let (height, distance) = beside(x, origin, axis);
                distance * cos - height * sin - rise
            }
            Self::Torus {
                center,
                axis,
                major,
                minor,
            } => {
                let (height, distance) = beside(x, center, axis);
                ((distance - major).powi(2) + height.powi(2)).sqrt() - minor
            }
        }
    }

    /// **How far from the axis the foot of `x` on a cone's nappe stands**:
    /// `|q| − f cos α`, `f` the distance of `x`. Not above zero, `x` is
    /// past the apex, where the formula of [`Self::distance`] goes on and
    /// no point of the nappe is square under it. `None` for any other kind,
    /// which has no such place.
    pub(crate) fn foot_off_axis(&self, x: Vec3<T>) -> Option<T> {
        match *self {
            Self::Cone {
                origin,
                axis,
                rise,
                sin,
                cos,
            } => {
                let (height, distance) = beside(x, origin, axis);
                Some((distance * sin + height * cos) * sin + rise * cos)
            }
            Self::Plane { .. }
            | Self::Sphere { .. }
            | Self::Cylinder { .. }
            | Self::Torus { .. } => None,
        }
    }

    /// The [`Room`] about `x`.
    pub(crate) fn room(&self, x: Vec3<T>) -> Room<T> {
        let one = T::one();
        let (axis, tube) = match *self {
            Self::Plane { .. } => (None, None),
            Self::Sphere { center, .. } => (Some(((x - center).norm(), one)), None),
            Self::Cylinder { origin, axis, .. } => (Some((beside(x, origin, axis).1, one)), None),
            Self::Cone {
                origin, axis, cos, ..
            } => (Some((beside(x, origin, axis).1, cos)), None),
            Self::Torus {
                center,
                axis,
                minor,
                ..
            } => (
                Some((beside(x, center, axis).1, one)),
                Some(self.distance(x) + minor),
            ),
        };
        Room {
            axis,
            tube,
            foot: self.foot_off_axis(x),
        }
    }

    /// The gradient of [`Self::distance`] and its second derivative at
    /// `x`: poison where the distance is not smooth.
    pub(crate) fn jet(&self, x: Vec3<T>) -> DistanceJet<T> {
        self.jet_by(x, |radial| radial)
    }

    /// [`Self::jet`], with the unit direction from the axis as `radial`
    /// gives it back.
    fn jet_by(&self, x: Vec3<T>, radial: impl Fn(Vec3<T>) -> Vec3<T>) -> DistanceJet<T> {
        let axial = |x, origin, axis| {
            let at = axial(x, origin, axis);
            Axial {
                radial: radial(at.radial),
                ..at
            }
        };
        let flat = (T::zero(), Vec3::zero());
        let one = T::one();
        let (m, bends) = match *self {
            Self::Plane { normal, .. } => (normal, Bends::Lines([flat; 2])),
            Self::Sphere { center, .. } => {
                let (n, d) = (x - center).direction_and_length();
                (within_unit(n), Bends::Round(one / d))
            }
            Self::Cylinder { origin, axis, .. } => {
                let at = axial(x, origin, axis);
                let round = (one / at.distance, axis.cross(at.radial));
                (at.radial, Bends::Lines([round, flat]))
            }
            Self::Cone {
                origin,
                axis,
                sin,
                cos,
                ..
            } => {
                let at = axial(x, origin, axis);
                let round = (cos / at.distance, axis.cross(at.radial));
                (at.radial * cos - axis * sin, Bends::Lines([round, flat]))
            }
            Self::Torus {
                center,
                axis,
                major,
                ..
            } => {
                let at = axial(x, center, axis);
                let off = at.distance - major;
                let d = (off.powi(2) + at.height.powi(2)).sqrt();
                let (cos, sin) = (within_one(off / d), within_one(at.height / d));
                let tube = (one / d, axis * cos - at.radial * sin);
                let round = (cos / at.distance, axis.cross(at.radial));
                (at.radial * cos + axis * sin, Bends::Lines([tube, round]))
            }
        };
        DistanceJet { m, bends }
    }
}

impl DistanceForm<Interval> {
    /// The same distance at a scalar that carries a derivative, its own
    /// numbers held still.
    pub(crate) fn still(self) -> DistanceForm<DualInterval> {
        let one = DualInterval::constant;
        let all = |v: Vec3<Interval>| Vec3::new(one(v.x), one(v.y), one(v.z));
        match self {
            Self::Plane { origin, normal } => DistanceForm::Plane {
                origin: all(origin),
                normal: all(normal),
            },
            Self::Sphere { center, radius } => DistanceForm::Sphere {
                center: all(center),
                radius: one(radius),
            },
            Self::Cylinder {
                origin,
                axis,
                radius,
            } => DistanceForm::Cylinder {
                origin: all(origin),
                axis: all(axis),
                radius: one(radius),
            },
            Self::Cone {
                origin,
                rise,
                axis,
                sin,
                cos,
            } => DistanceForm::Cone {
                origin: all(origin),
                rise: one(rise),
                axis: all(axis),
                sin: one(sin),
                cos: one(cos),
            },
            Self::Torus {
                center,
                axis,
                major,
                minor,
            } => DistanceForm::Torus {
                center: all(center),
                axis: all(axis),
                major: one(major),
                minor: one(minor),
            },
        }
    }

    /// **Every slope that the distance has over the box `x`**: its gradient
    /// where it is smooth, and on the axis of a cone or a torus the hull of
    /// the gradients beside it. The distance is Lipschitz there, so its
    /// change from `x` to `y` is `y − x` against a member of this hull
    /// (Lebourg), axis or no.
    pub(crate) fn slopes(&self, x: Vec3<Interval>) -> Vec3<Interval> {
        match self {
            Self::Cone { .. } | Self::Torus { .. } => {
                let any = Interval::from_bounds(-1.0, 1.0);
                let beside = |radial| {
                    if all_certified(radial) {
                        radial
                    } else {
                        Vec3::new(any, any, any)
                    }
                };
                self.jet_by(x, beside).m
            }
            Self::Plane { .. } | Self::Sphere { .. } | Self::Cylinder { .. } => self.jet(x).m,
        }
    }
}

/// Whether each coordinate certifies.
pub(crate) fn all_certified(v: Vec3<Interval>) -> bool {
    v.x.is_certified() && v.y.is_certified() && v.z.is_certified()
}

/// **The square of `size` times the bend of the path between two
/// distances**, on which neither changes against the other: `κ` is square
/// to it with `κ·mᵢ = −hᵢ`, `hᵢ` the second derivative of each along it, so
/// `|κ|² = (h₀² + h₁² − 2·h₀·h₁·cos)/sin²`, of the angle between the
/// gradients.
pub(crate) fn whole_bend<T: Real>([a, b]: [DistanceJet<T>; 2], size: T) -> T {
    let t = a.m.cross(b.m);
    let sin2 = t.norm_squared();
    let [ha, hb] = [&a, &b].map(|jet| jet.bend_along(t) / sin2);
    let across = ha * hb * a.m.dot(b.m);
    size.powi(2) * (ha.powi(2) + hb.powi(2) - (across + across)) / sin2
}

impl<T: Real> DistanceJet<T> {
    /// The jet of the distance times `s`.
    pub(crate) fn times(self, s: T) -> Self {
        Self {
            m: self.m * s,
            bends: match self.bends {
                Bends::Round(k) => Bends::Round(s * k),
                Bends::Lines(lines) => Bends::Lines(lines.map(|(k, t)| (s * k, t))),
            },
        }
    }

    /// The second derivative along `v` twice.
    pub(crate) fn bend_along(&self, v: Vec3<T>) -> T {
        match self.bends {
            Bends::Round(k) => k * (v.norm_squared() - self.m.dot(v).powi(2)),
            Bends::Lines(lines) => lines
                .iter()
                .fold(T::zero(), |sum, (k, t)| sum + *k * t.dot(v).powi(2)),
        }
    }

    /// The change of the gradient along `v`.
    pub(crate) fn turned(&self, v: Vec3<T>) -> Vec3<T> {
        match self.bends {
            Bends::Round(k) => (v - self.m * self.m.dot(v)) * k,
            Bends::Lines(lines) => lines
                .iter()
                .fold(Vec3::zero(), |sum, (k, t)| sum + *t * (*k * t.dot(v))),
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use geom::{Cone, ConeSlope, Frame, Radius, RingTorus, Surface};
    use geom_core::interval::certification::Certification;
    use geom_core::interval::certified_hi;
    use geom_core::{Interval, Point3, Tol, Vec3};

    use super::{DistanceForm, Room};
    use crate::Nappe;

    /// **Past an axis the turn has no bound.** *Breaks if* one over a
    /// length less than nothing is read as a turn, which is below any.
    #[test]
    fn no_turn_is_bounded_past_the_axis() {
        let room = Room {
            axis: Some((Interval::point(2.0), Interval::point(1.0))),
            ..Room::WHOLE
        };
        let turning = |reach| certified_hi(room.turning(Interval::point(reach)));
        assert!((turning(1.0) - 1.0).abs() < 1e-12);
        assert!(turning(2.0).is_nan() && turning(3.0).is_nan());
        let room = Room {
            axis: Some((2.0, 1.0)),
            ..Room::WHOLE
        };
        assert!(room.turning(3.0).is_infinite());
    }

    /// **The gradient and the bends are the distance's own derivatives**,
    /// by differences, at places on each side of each kind. *Breaks if* a
    /// bend has the wrong sign or direction, which a solve that uses it can
    /// make good at the cost of steps.
    #[test]
    fn the_jets_are_the_distances_derivatives() {
        let frame = Frame::new(
            Point3::new(0.3, -0.2, 0.5),
            Vec3::new(0.6, 0.0, 0.8),
            Vec3::unit_y(),
        );
        let radius = Radius::fixture(0.7, Tol::witness());
        let cone = Surface::Cone(Cone::at_circle(frame, radius, ConeSlope::fixture(0.8)));
        let ring = RingTorus::fixture(1.1, 0.4, Tol::witness());
        let of = |s: &Surface<f64>| DistanceForm::of(s, |x| x).unwrap();
        let forms = [
            of(&Surface::Plane { frame }),
            of(&Surface::Sphere { frame, radius }),
            of(&Surface::Cylinder { frame, radius }),
            of(&cone),
            of(&cone).on(Nappe::Mirror),
            of(&Surface::Torus { frame, ring }),
        ];
        const H: f64 = 1e-5;
        for form in forms {
            for x in [
                Vec3::new(1.4, 0.7, 0.9),
                Vec3::new(0.5, 0.2, 0.2),
                Vec3::new(-0.6, -1.1, -0.4),
            ] {
                let jet = form.jet(x);
                for v in [Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()] {
                    let (a, b) = (x - v * H, x + v * H);
                    let slope = (form.distance(b) - form.distance(a)) / (2.0 * H);
                    assert!((jet.m.dot(v) - slope).abs() < 1e-8, "{form:?} at {x:?}");
                    let turned = (form.jet(b).m - form.jet(a).m) * (0.5 / H);
                    assert!((jet.turned(v) - turned).norm() < 1e-7, "{form:?} at {x:?}");
                    let bend = turned.dot(v);
                    assert!((jet.bend_along(v) - bend).abs() < 1e-7, "{form:?} at {x:?}");
                }
            }
        }
    }
}
