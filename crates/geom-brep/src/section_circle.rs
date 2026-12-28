//! **The section circle two walls of a pipe share** where one leg runs into
//! the next, a cylinder against a ring torus or two ring tori joined along a
//! meridian circle of each, or where a bend runs into a taper, a ball or a
//! flare about its line.
//!
//! A cylinder and a ring torus are each a tube of one radius about a
//! *spine*, the cylinder's axis or the circle of the torus's tube
//! centres. Two such tubes of one radius whose spines touch hold one
//! circle, centred where the spines touch and square to them, and are
//! tangent all along it, whatever planes the spines lie in and whichever
//! way each bends ([`leg_circle`], and
//! [`section_circle_at`] where a place is stated). A cone whose axis touches a
//! bend's spine where it is as wide as the tube shares the circle too, and
//! crosses the bend along it; so does a ball whose centre a tangent of the
//! spine passes. A second torus whose *axis* touches the bend's spine is a
//! flare or a bulb about it: it crosses the bend along the circle too, or is
//! tangent to it there where the circle is the innermost or the outermost of
//! the flare's parallels ([`joint_section_circles`]). A ball of the
//! tube's own radius centred on the spine touches the bend along the section
//! there, as a tube about a point.
//!
//! **A tangent circle says nothing of sides.** Past it the walls part at second
//! order by the difference of their spines' curvatures, to opposite sides
//! on the inside and the outside of a bend, and they cross through each
//! other at points of the circle itself. So this is no
//! [`crate::tangent_locus`] and no [`crate::coaxial_tangent`], whose
//! contracts give each wall one closed side of the other: a reader that
//! needs a side takes neither one nor a default from here. An edge on the
//! circle is a row of both walls' charts
//! ([`crate::analytic_shared_row`]).

use geom::{Circle, Curve3, Surface};
use geom_core::{
    Band, Decide, Indeterminate, Margin, Point3, Real, RigidMotion, Sign, UnitVec3, Vec3,
};

use crate::dihedral::decide;
use crate::shared_curves::SharedCurveTag;

geom_core::decisions! {
    /// Whether two tube walls share a section circle.
    pub enum SectionCircleRead {
        /// Two tori's centres and axes span one plane, which the circle's
        /// is where they share one.
        SectionPlane,
        /// A ball's centre is outside a torus's spine, where the spine's
        /// tangents reach.
        OutsideSpine,
        /// A flare is tangent to the bend along the circle: its wall need not
        /// move to be so.
        FlareTouch,
        /// The bend's section circle, where the other wall's spine, its axis
        /// or a tangent through its centre touches the bend's, is on that
        /// wall.
        Circles,
    }
}

/// A wall's own section: its circle of `radius` about `center`, in the
/// plane square to `along`.
struct Section<T: Real> {
    center: Point3<T>,
    along: Vec3<T>,
    radius: T,
}

impl<T: Real> Section<T> {
    /// How far any point of this circle stands off `other`'s, at most: the
    /// centres' distance, the radii's difference, and what the turn from
    /// one plane to the other moves this circle's own points.
    fn miss(&self, other: &Self) -> T {
        self.center.distance(other.center)
            + (self.radius - other.radius).abs()
            + self.radius * (self.along - other.run_with(self)).norm()
    }

    /// `along`, in the sense that `other` runs.
    fn run_with(&self, other: &Self) -> Vec3<T> {
        pick(self.along.dot(other.along), -self.along, self.along)
    }

    /// The section of `wall` that this one, a bend's, is held against: the
    /// one at the foot of this one's centre on the wall's own spine or
    /// axis, or about a ball's centre, which is the ball's whole spine. `None`
    /// for a wall that is none of these.
    fn beside(&self, wall: &Surface<T>) -> Option<Self> {
        let about = |frame: &geom::Frame<T>, width: &dyn Fn(T) -> T| {
            let line = frame.axis_line();
            let station = line.param(self.center);
            Self {
                center: line.at(station),
                along: frame.axis(),
                radius: width(station),
            }
        };
        match wall {
            Surface::Cylinder { frame, radius } => Some(about(frame, &|_| radius.get())),
            Surface::Cone(cone) => {
                let radius = |station| cone.radius_at(station).abs();
                Some(about(&cone.held_frame(), &radius))
            }
            Surface::Sphere { frame, radius } => Some(Self {
                center: frame.origin(),
                along: self.along,
                radius: radius.get(),
            }),
            _ => Some(Bend::of(wall)?.section(self.center)),
        }
    }
}

/// **A circle that two walls share if they share any there**
/// ([`leg_circle`], [`joint_section_circles`], [`section_circle_at`]): a
/// section circle of the bend, placed and not yet read. Whether the walls
/// share it is [`Self::shared`]'s to answer.
#[derive(Clone, Debug)]
pub(crate) struct PlacedCircle<T: Real> {
    circle: Curve3<T>,
    /// How well the plane that places it is named, where one does.
    plane: Option<T>,
    /// How far any point of it stands off the other wall, at most.
    miss: T,
    meets: Meets<T>,
}

/// What is asked of the walls beside a [`PlacedCircle`], and how they meet
/// along it.
#[derive(Clone, Copy, Debug)]
enum Meets<T> {
    /// Two legs of a pipe, tangent along any circle that they share.
    Leg,
    /// A taper, which leans out of the circle's plane.
    Taper,
    /// A ball, and how far it stands outside the spine: a tangent of the
    /// spine passes its centre from outside alone.
    Ball { outside: T },
    /// A flare, and the least that its wall would move, along its axis or
    /// turned at the circle, to be tangent to the bend there.
    Flare { off_touch: T },
}

impl<T: Real> PlacedCircle<T> {
    /// The circle, which the bend holds.
    pub(crate) const fn circle(&self) -> &Curve3<T> {
        &self.circle
    }

    /// The circle where both walls hold it, and how they meet there; `None`
    /// where they do not hold it.
    ///
    /// # Errors
    ///
    /// A reading in the band.
    pub(crate) fn shared(
        &self,
        band: Band,
    ) -> Result<Option<(Curve3<T>, SharedCurveTag)>, Indeterminate>
    where
        T: Decide,
    {
        let read = |reading: SectionCircleRead, x: T| -> Result<Sign, Indeterminate> {
            decide(reading, Margin::of(x), band).map_err(|e| e.erased())
        };
        if let Some(plane) = self.plane
            && read(SectionCircleRead::SectionPlane, plane)? != Sign::Positive
        {
            return Ok(None);
        }
        if let Meets::Ball { outside } = self.meets
            && read(SectionCircleRead::OutsideSpine, outside)? != Sign::Positive
        {
            return Ok(None);
        }
        if read(SectionCircleRead::Circles, self.miss)? != Sign::Zero {
            return Ok(None);
        }
        let touching = match self.meets {
            Meets::Leg => true,
            Meets::Taper | Meets::Ball { .. } => false,
            Meets::Flare { off_touch } => read(SectionCircleRead::FlareTouch, off_touch)?.is_zero(),
        };
        let meeting = if touching {
            SharedCurveTag::Touching
        } else {
            SharedCurveTag::Crossing
        };
        Ok(Some((self.circle.clone(), meeting)))
    }
}

/// A torus as the tube it is.
struct Bend<T: Real> {
    center: Point3<T>,
    axis: Vec3<T>,
    /// A direction square to the axis.
    aside: Vec3<T>,
    /// The spine's radius.
    ring: T,
    tube: geom_core::Size<T>,
}

impl<T: Real> Bend<T> {
    fn of(s: &Surface<T>) -> Option<Self> {
        match *s {
            Surface::Torus { frame, ring } => Some(Self {
                center: frame.origin(),
                axis: frame.axis(),
                aside: frame.u_ref(),
                ring: ring.major_radius(),
                tube: ring.minor(),
            }),
            _ => None,
        }
    }

    /// **The bend whose section the pair's circle is, and the other wall**:
    /// the ring torus of the two, and of two the one of the larger ring. The
    /// choice is the walls' and never their order's, which an edge's faces
    /// give: the arcs of one joint may name them either way round, and the
    /// joint is one circle. It is the larger ring because a turn off a bend's
    /// own section moves the wall by that turn at its ring, where a cylinder's
    /// or a smaller bend's moves by less. Rings of one size are told apart by
    /// anything else that they are.
    fn first<'a>(a: &'a Surface<T>, b: &'a Surface<T>) -> Option<(Self, &'a Surface<T>)> {
        match (Self::of(a), Self::of(b)) {
            (Some(first), Some(second)) if second.leads(&first) => Some((second, a)),
            (Some(first), _) => Some((first, b)),
            (None, Some(second)) => Some((second, a)),
            (None, None) => None,
        }
    }

    /// Whether this bend comes before `other`: the larger in the first of
    /// their numbers that differs.
    fn leads(&self, other: &Self) -> bool {
        let stated = |s: &Self| {
            let (c, a) = (s.center, s.axis);
            [s.ring, s.tube.get(), c.x, c.y, c.z, a.x, a.y, a.z]
        };
        stated(self)
            .into_iter()
            .zip(stated(other))
            .find_map(|(mine, its)| {
                let above = |d| geom_core::size::le_zero(d) == Some(false);
                (above(mine - its) || above(its - mine)).then(|| above(mine - its))
            })
            .unwrap_or(false)
    }

    /// The tube's section nearest `p`, at the foot of `p` on the spine. A
    /// point of the torus's axis is as near to every one, and is given one.
    fn section(&self, p: Point3<T>) -> Section<T> {
        let apart = p - self.center;
        let (toward, reach) = (apart - self.axis * apart.dot(self.axis)).direction_and_length();
        let toward = pick(reach, self.aside, toward);
        Section {
            center: self.center + toward * self.ring,
            along: self.axis.cross(toward),
            radius: self.tube.get(),
        }
    }

    /// The tube's sections at the two points of its spine nearest to running
    /// along `along`.
    fn ends(&self, along: Vec3<T>) -> [Section<T>; 2] {
        let out = along.cross(self.axis) * self.ring;
        [self.center + out, self.center - out].map(|p| self.section(p))
    }

    /// The tube's circle at `center`, a point of the spine, which runs
    /// `along` there.
    fn circle(&self, center: Point3<T>, along: UnitVec3<T>) -> Curve3<T> {
        Curve3::Circle(Circle::new(
            geom::Frame::of_motion(&RigidMotion::squared_about_stated(
                center,
                along,
                center - self.center,
            )),
            self.tube,
        ))
    }

    /// The section circle that this bend and `wall` may share: this bend's
    /// own, at the one of `places`, its sections, where the two walls' stand
    /// closest. `None` for a wall that has no section of its own.
    fn placed<const N: usize>(
        &self,
        wall: &Surface<T>,
        places: [Section<T>; N],
    ) -> Option<PlacedCircle<T>> {
        let origin = Point3::origin();
        let (center, along, miss) = places
            .into_iter()
            .filter_map(|own| {
                let other = own.beside(wall)?;
                Some((own.center - origin, own.along, own.miss(&other)))
            })
            .reduce(|(p, along, near), (q, across, far)| {
                let d = near - far;
                (
                    pick(d, p, q),
                    pick(d, along, across),
                    d.select_le_zero(near, far),
                )
            })?;
        Some(PlacedCircle {
            circle: self.circle(origin + center, UnitVec3::along(along)),
            plane: None,
            miss,
            meets: match wall {
                Surface::Cone(_) => Meets::Taper,
                _ => Meets::Leg,
            },
        })
    }
}

/// `a` where `d` is at most zero, else `b`.
pub(crate) fn pick<T: Real>(d: T, a: Vec3<T>, b: Vec3<T>) -> Vec3<T> {
    Vec3::new(
        d.select_le_zero(a.x, b.x),
        d.select_le_zero(a.y, b.y),
        d.select_le_zero(a.z, b.z),
    )
}

/// **The section circle two legs of a pipe share if they share any**
/// (module docs): `a` and `b` a ring torus and a cylinder, a ball or another
/// ring torus, and the same circle in either order; `None` for any other two
/// kinds. It is placed by the surfaces alone, where their spines touch: two
/// do at most once unless they are one.
///
/// **The circle is one reading** (`SectionCircleRead::Circles`), at a place
/// on the spine: the two walls' own sections there, and the most that any
/// point of one stands off the other. How well that is read does not depend
/// on how well the place is, so a circle read Zero lies on both walls.
/// Two tori's place is read from the line of their centres and from their
/// axes. That line turns freely as the centres near each other, so between
/// rings that are nearly one the circle may stand elsewhere along the walls
/// than the joint that states it; and an axis that leans within ε moves the
/// place by that lean at its ring, which may leave the reading there
/// undecided. [`section_circle_at`] reads it where the joint is stated.
///
/// Two tori about one axis, or about none that names a plane, share no
/// circle of this kind: where they touch it is along a parallel, which
/// [`crate::coaxial_tangent`] reads.
pub(crate) fn leg_circle<T: Real>(a: &Surface<T>, b: &Surface<T>) -> Option<PlacedCircle<T>> {
    let (bend, other) = Bend::first(a, b)?;
    if let Surface::Cylinder { frame, .. } = other {
        return bend.placed(other, bend.ends(frame.axis()));
    }
    if let Surface::Sphere { frame, .. } = other {
        return bend.placed(other, [bend.section(frame.origin())]);
    }
    let next = Bend::of(other)?;
    // The plane of the circle holds both centres and both axes, so any two
    // of the three directions they give name it, and the longest of their
    // products names it best.
    let apart = next.center - bend.center;
    let normal = [
        apart.cross(bend.axis),
        apart.cross(next.axis),
        bend.axis.cross(next.axis) * (bend.ring + next.ring),
    ]
    .into_iter()
    .reduce(|best, n| pick(n.norm() - best.norm(), best, n))
    .unwrap_or_else(|| unreachable!("three products are listed"));
    let circle = bend.placed(other, bend.ends(normal.normalize()))?;
    Some(PlacedCircle {
        plane: Some(normal.norm()),
        ..circle
    })
}

/// **The circle that two legs [`leg_circle`] places one for may share at
/// the place nearest `p`**, placed and not read: the one about the foot of
/// `p` on the bend's spine, of two bends the larger ring's; `None` for any
/// other two kinds. Every place between two walls that part slowly enough holds
/// one, so it answers for a joint that is stated somewhere, and only the
/// caller knows where. The place it finds from a point of the circle it
/// gives is that circle's own.
pub(crate) fn section_circle_at<T: Real>(
    a: &Surface<T>,
    b: &Surface<T>,
    p: Point3<T>,
) -> Option<PlacedCircle<T>> {
    let (bend, other) = Bend::first(a, b)?;
    if !matches!(other, Surface::Cylinder { .. }) && Bend::of(other).is_none() {
        return None;
    }
    bend.placed(other, [bend.section(p)])
}

/// **The section circles a ring torus and a cone, a sphere or another ring
/// torus may meet along**, in either order, where a taper, a ball or a flare
/// runs into a bend; none for any other two kinds. Each is placed and not
/// read: whether the walls share it, and whether they touch or cross there, is
/// [`PlacedCircle::shared`]'s to answer. The line that touches the bend's
/// spine at the circle's centre is the cone's or the flare's axis, or runs
/// through the ball's centre, and the other wall is as wide as the tube there.
/// A cone shares at most one circle, on either nappe; a ball at most two, one
/// to each side of its centre; two tori at most two, since each may be the
/// other's flare. A cone's is read and built as a cylinder's in
/// [`leg_circle`], with the cone's width at the touch for the
/// cylinder's; a ball's by the ball's width there and how far its centre
/// stands out of the spine's plane; a flare's by how far its wall stands off
/// the circle.
///
/// The walls meet along a circle at one angle all the way round, since the
/// tube's normal lies in the circle's plane and the other wall's leans out
/// of it by that angle. So no other part of the pair's section meets one that
/// they cross along, but **there may be other parts**: each is one component
/// and never the section. A ball of the tube's own radius centred on the spine
/// is tangent to the tube and shares none here, but in
/// [`leg_circle`]. Nor does a ball centred `s`
/// from its circle's centre along the tangent, where that is so short that
/// the centre stands no further outside the spine than ε (`s` under about
/// `√(2·ring·ε)`): moving such a centre by ε slides its circles along the
/// spine by about `ring·ε/s`, many times ε, so the pair does not say where
/// they are.
pub(crate) fn joint_section_circles<T: Real>(
    a: &Surface<T>,
    b: &Surface<T>,
) -> Vec<PlacedCircle<T>> {
    let Some((bend, other)) = Bend::first(a, b) else {
        return Vec::new();
    };
    match *other {
        Surface::Cone(cone) => bend
            .placed(other, bend.ends(cone.axis()))
            .into_iter()
            .collect(),
        Surface::Sphere { frame, radius } => balls(&bend, frame.origin(), radius.get()).to_vec(),
        _ => Bend::of(other).map_or_else(Vec::new, |other| flares(&bend, &other)),
    }
}

/// The circles two ring tori may share as a bend and a flare, either the
/// bend: its sections at the two points where its spine runs along the
/// other's axis.
fn flares<T: Real>(a: &Bend<T>, b: &Bend<T>) -> Vec<PlacedCircle<T>> {
    [(a, b), (b, a)]
        .into_iter()
        .flat_map(|(bend, flare)| {
            bend.ends(flare.axis).map(|own| {
                let height = (own.center - flare.center).dot(flare.axis);
                // In a plane through the flare's axis the wall is a circle
                // about the flare's spine, and this is how far the rim is off
                // it. It stands for a difference of radii in the miss.
                let off_wall =
                    ((own.radius - flare.ring).powi(2) + height.powi(2)).sqrt() - flare.tube.get();
                let wall = Section {
                    center: flare.center + flare.axis * height,
                    along: flare.axis,
                    radius: own.radius + off_wall,
                };
                // The wall runs along the axis in the flare's centre plane, so
                // sliding it by the height makes the two tangent; and so does
                // turning it by its slope, which moves the rim by as much of
                // the bend's radius. On a flare much larger than the pipe the
                // height is far more than ε where the slope is nothing.
                let slide = height.abs();
                let turn = slide * own.radius / flare.tube.get();
                PlacedCircle {
                    circle: bend.circle(own.center, UnitVec3::along(own.along)),
                    plane: None,
                    miss: own.miss(&wall),
                    meets: Meets::Flare {
                        off_touch: (turn - slide).select_le_zero(turn, slide),
                    },
                }
            })
        })
        .collect()
}

/// The circles a bend may share with a ball: at each of the two points of
/// its spine whose tangent passes the ball's centre.
fn balls<T: Real>(bend: &Bend<T>, center: Point3<T>, radius: T) -> [PlacedCircle<T>; 2] {
    let apart = center - bend.center;
    // How far the centre stands out of the spine's plane, and where it
    // stands in it.
    let out = apart.dot(bend.axis);
    let (toward, reach) = (apart - bend.axis * out).direction_and_length();
    // The length along the tangent, zero where the centre is inside the
    // spine and has none, and the ball's width across it there, zero where
    // the ball does not reach it.
    let root = |square: T| square.select_le_zero(T::zero(), square).sqrt();
    let station = root((reach - bend.ring) * (reach + bend.ring));
    let width = root((radius - station) * (radius + station));
    let off = out.abs() + (width - bend.tube.get()).abs();
    let across = bend.axis.cross(toward);
    let (cos, sin) = (bend.ring / reach, station / reach);
    [sin, -sin].map(|sin| {
        let radial = toward * cos + across * sin;
        PlacedCircle {
            circle: bend.circle(
                bend.center + radial * bend.ring,
                UnitVec3::along(bend.axis.cross(radial)),
            ),
            plane: None,
            miss: off,
            meets: Meets::Ball {
                outside: reach - bend.ring,
            },
        }
    })
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use core::f64::consts::{FRAC_PI_2, PI};
    use geom::{Frame, Radius, RingTorus};
    use geom_core::{Tol, test_support::fixture_lever};

    fn band() -> Band {
        Band::linear(Tol::witness()).expect("the witness band")
    }

    fn v(x: f64, y: f64, z: f64) -> Vec3<f64> {
        Vec3::new(x, y, z)
    }

    fn frame(at: Vec3<f64>, axis: Vec3<f64>) -> Frame<f64> {
        let axis = UnitVec3::along(axis);
        let toward = if axis.get().x.abs() < 0.9 {
            Vec3::unit_x()
        } else {
            Vec3::unit_y()
        };
        Frame::of_motion(&RigidMotion::squared_about_stated(
            Point3::origin() + at,
            axis,
            toward,
        ))
    }

    fn torus(at: Vec3<f64>, axis: Vec3<f64>, ring: f64, tube: f64) -> Surface<f64> {
        Surface::Torus {
            frame: frame(at, axis),
            ring: RingTorus::fixture(ring, tube, Tol::witness()),
        }
    }

    /// **A taper's section is its wall's circle there, wherever the cone is
    /// held**: beside a bend's circle at each height, on either nappe, the
    /// cone held at its apex and at two circles gives the radius there.
    #[test]
    fn a_tapers_section_is_its_walls_wherever_it_is_held() {
        let slope = geom::ConeSlope::fixture(0.25);
        let up = |h: f64| frame(v(0.0, 0.0, h), Vec3::unit_z());
        let circle =
            |h: f64| geom::Cone::at_circle(up(h), Radius::fixture(0.25 * h, Tol::witness()), slope);
        for cone in [
            geom::Cone::at_apex(up(0.0), slope),
            circle(4.0),
            circle(2.0),
        ] {
            for h in [3.0, 1.0, -2.0] {
                let own = Section {
                    center: Point3::new(0.0, 0.0, h),
                    along: Vec3::unit_z(),
                    radius: 0.25 * h.abs(),
                };
                let wall = own.beside(&Surface::Cone(cone)).expect("a cone's section");
                let miss = own.miss(&wall);
                assert!(miss < 1e-14, "{cone:?} at {h}: {miss:e}");
            }
        }
    }

    fn rod(at: Vec3<f64>, axis: Vec3<f64>, radius: f64) -> Surface<f64> {
        Surface::Cylinder {
            frame: frame(at, axis),
            radius: Radius::fixture(radius, Tol::witness()),
        }
    }

    /// The bend of `ring` a pipe along `z` runs into at `at`, toward
    /// azimuth `toward`.
    fn bend(at: Vec3<f64>, ring: f64, toward: f64) -> Surface<f64> {
        let d = v(toward.cos(), toward.sin(), 0.0);
        torus(at + d * ring, Vec3::unit_z().cross(d), ring, 0.25)
    }

    fn shared_section_circle(
        a: &Surface<f64>,
        b: &Surface<f64>,
        band: Band,
    ) -> Result<Option<Curve3<f64>>, Indeterminate> {
        let read = leg_circle(a, b).map_or(Ok(None), |circle| circle.shared(band));
        Ok(read?.map(|(circle, _)| circle))
    }

    fn both_ways(
        a: &Surface<f64>,
        b: &Surface<f64>,
    ) -> [Result<Option<Curve3<f64>>, Indeterminate>; 2] {
        [
            shared_section_circle(a, b, band()),
            shared_section_circle(b, a, band()),
        ]
    }

    fn coaxial(a: &Surface<f64>, b: &Surface<f64>) -> bool {
        crate::coaxial_tangent(a, b, fixture_lever(10.0), band())
            .is_ok_and(|read| read.along().is_some())
    }

    /// **The circle is the pipe's own section at the joint**, in either
    /// order of the walls, whichever way each bends; and no such pair is
    /// one [`crate::coaxial_tangent`] answers.
    #[test]
    fn two_legs_share_the_section_they_meet_at() {
        let at = v(3.0, -2.0, 0.5);
        let mut pairs = vec![(
            "a straight".to_owned(),
            rod(at - Vec3::unit_z() * 7.0, Vec3::unit_z(), 0.25),
            bend(at, 1.0, 0.4),
        )];
        for ring in [1.0, 2.0, 40.0] {
            for turned in [0.02, 0.5, FRAC_PI_2, 2.5, PI] {
                pairs.push((
                    format!("a bend of {ring} turned {turned}"),
                    bend(at, 1.0, 0.4),
                    bend(at, ring, 0.4 + turned),
                ));
            }
        }
        pairs.push((
            "a ball at its end".to_owned(),
            Surface::Sphere {
                frame: frame(at, Vec3::unit_x()),
                radius: Radius::fixture(0.25, Tol::witness()),
            },
            bend(at, 1.0, 0.4),
        ));
        pairs.push((
            "a wider bend in one plane".to_owned(),
            bend(at, 1.0, 0.4),
            bend(at, 2.0, 0.4),
        ));
        for (name, a, b) in &pairs {
            for circle in both_ways(a, b) {
                let Ok(Some(Curve3::Circle(circle))) = circle else {
                    panic!("{name}: {circle:?}");
                };
                let miss = circle.frame().origin() - Point3::origin() - at;
                assert!(miss.norm() < 1e-13, "{name}: centre {miss:?} off");
                let lean = circle.frame().axis().cross(Vec3::unit_z()).norm();
                assert!(lean < 1e-13, "{name}: normal {lean:e} off");
                assert_eq!(circle.radius(), 0.25, "{name}");
            }
            assert!(!coaxial(a, b), "{name}: two readers answer one pair");
        }
    }

    /// A cone about `axis` through `at`, as wide as the tube there; its
    /// apex behind `at` where `half_angle` is positive.
    fn taper(at: Vec3<f64>, axis: Vec3<f64>, half_angle: f64, width: f64) -> Surface<f64> {
        let to_apex = axis.normalize() * (width / half_angle.tan());
        Surface::Cone(geom::Cone::at_apex(
            frame(at - to_apex, axis),
            geom::ConeSlope::fixture_half_angle(half_angle.abs()),
        ))
    }

    /// **A taper crosses a bend along the section they meet at**, narrowing
    /// or widening into it, on either nappe and in either order; the
    /// circle lies on both walls, and the tangent circle's reader leaves
    /// the pair alone.
    #[test]
    fn a_taper_and_a_bend_cross_along_the_section_they_meet_at() {
        let at = v(3.0, -2.0, 0.5);
        for half_angle in [0.002, 0.2, 1.4, -0.2, -1.4] {
            for toward in [0.0, 2.0] {
                let name = format!("half-angle {half_angle}, bent toward {toward}");
                let cone = taper(at, Vec3::unit_z(), half_angle, 0.25);
                let bend = bend(at, 1.0, toward);
                for (a, b) in [(&cone, &bend), (&bend, &cone)] {
                    let circles = shared(a, b).expect("read");
                    let [circle] = &circles[..] else {
                        panic!("{name}: {circles:?}");
                    };
                    for i in 0..8 {
                        let p = circle.eval(f64::from(i));
                        let out = p - Point3::origin() - at;
                        assert!(out.z.abs() < 1e-13, "{name}: {out:?} out of the section");
                        assert!((out.norm() - 0.25).abs() < 1e-13, "{name}: {out:?} off it");
                    }
                    assert!(
                        matches!(shared_section_circle(a, b, band()), Ok(None)),
                        "{name}: read tangent"
                    );
                }
            }
        }
    }

    /// The circles that both walls are read to hold, and to cross along.
    fn shared(a: &Surface<f64>, b: &Surface<f64>) -> Result<Vec<Curve3<f64>>, Indeterminate> {
        joint_section_circles(a, b)
            .into_iter()
            .filter_map(|circle| circle.shared(band()).transpose())
            .map(|shared| {
                shared.map(|(circle, meeting)| {
                    assert_eq!(meeting, SharedCurveTag::Crossing);
                    circle
                })
            })
            .collect()
    }

    /// How far `p` stands off `wall`.
    fn off(wall: &Surface<f64>, p: Point3<f64>) -> f64 {
        crate::implicit_residual(wall, p) / crate::implicit_gradient(wall, p).norm()
    }

    /// A cone off the section circle in any way is not read as holding it:
    /// clearly, or in the band by three ε.
    #[test]
    fn a_taper_off_the_section_circle_is_not_read_on_it() {
        let e = band().zero();
        let (at, z) = (v(0.0, 0.0, 0.0), Vec3::unit_z());
        let bend = bend(at, 1.0, 0.0);
        for (name, k, cone) in [3.0, 1e4]
            .into_iter()
            .flat_map(|k| {
                [
                    ("wider", k, taper(at, z, 0.2, 0.25 + k * e)),
                    (
                        "aside",
                        k,
                        taper(at + Vec3::unit_y() * (k * e), z, 0.2, 0.25),
                    ),
                    (
                        "toward the bend",
                        k,
                        taper(at + Vec3::unit_x() * (k * e), z, 0.2, 0.25),
                    ),
                    // A lean moves the rim by the tube's radius of it.
                    (
                        "leaned",
                        k,
                        taper(at, z + Vec3::unit_y() * (4.0 * k * e), 0.2, 0.25),
                    ),
                ]
            })
            .chain([
                (
                    "coaxial with the bend",
                    1e4,
                    taper(v(1.0, 0.0, 0.0), Vec3::unit_y(), 0.2, 0.75),
                ),
                ("across the tube", 1e4, taper(at, Vec3::unit_x(), 0.2, 0.25)),
            ])
        {
            let circles = shared(&cone, &bend);
            if k == 3.0 {
                assert!(circles.is_err(), "{name}, three ε: {circles:?}");
            } else {
                assert!(circles.is_ok_and(|c| c.is_empty()), "{name}, clear");
            }
        }
    }

    /// **A ball crosses a bend along two of its sections**, one to each
    /// side of its centre; one of the tube's radius, or off the circle in
    /// any way, along none.
    #[test]
    fn a_ball_crosses_a_bend_along_its_sections() {
        let e = band().zero();
        let at = v(3.0, -2.0, 0.5);
        let bend = bend(at, 1.0, 2.0);
        let ball = |c: Vec3<f64>, radius: f64| Surface::Sphere {
            frame: frame(c, v(1.0, 2.0, 3.0)),
            radius: Radius::fixture(radius, Tol::witness()),
        };
        let z = Vec3::unit_z();
        for s in [0.01, 0.1, 3.0, -0.1] {
            let ball = ball(at + z * s, 0.25_f64.hypot(s));
            for (a, b) in [(&ball, &bend), (&bend, &ball)] {
                let circles = shared(a, b).expect("read");
                assert_eq!(circles.len(), 2, "{s}");
                for circle in &circles {
                    for i in 0..8 {
                        let p = circle.eval(f64::from(i));
                        for (wall, off) in [("bend", off(&bend, p)), ("ball", off(&ball, p))] {
                            assert!(off.abs() < 1e-12, "{s}: {off:e} off the {wall}");
                        }
                    }
                }
                let here = circles.iter().filter(|circle| {
                    let Curve3::Circle(circle) = circle else {
                        return false;
                    };
                    (circle.frame().origin() - Point3::origin() - at).norm() < 1e-12
                });
                assert_eq!(here.count(), 1, "{s}: one is the joint's");
            }
        }
        let out = z.cross(v(2.0_f64.cos(), 2.0_f64.sin(), 0.0));
        let right = 0.25_f64.hypot(0.1);
        for (name, by, radius) in [
            ("wider", 0.0, right + 1e4 * e),
            ("out of the plane", 1e4 * e, right),
            ("too small to reach", 0.0, 0.05),
        ] {
            let circles = shared(&bend, &ball(at + z * 0.1 + out * by, radius));
            assert!(circles.is_ok_and(|c| c.is_empty()), "{name}");
        }
        let undecided = shared(&bend, &ball(at + z * 0.1 + out * (3.0 * e), right));
        assert!(undecided.is_err(), "three ε out: {undecided:?}");
        // Centred so near its circles' own that ε slides them far.
        for s in [0.0, (0.5 * e).sqrt()] {
            let circles = shared(&bend, &ball(at + z * s, 0.25_f64.hypot(s)));
            assert!(
                circles.is_ok_and(|c| c.is_empty()),
                "{s:e} from its circles"
            );
        }
    }

    /// The centre of every circle that the walls share, on both to rounding,
    /// and how they meet there.
    fn read(a: &Surface<f64>, b: &Surface<f64>) -> Vec<(Point3<f64>, SharedCurveTag)> {
        joint_section_circles(a, b)
            .into_iter()
            .filter_map(|circle| circle.shared(band()).expect("read"))
            .map(|(circle, meeting)| {
                for i in 0..8 {
                    for wall in [a, b] {
                        let off = off(wall, circle.eval(f64::from(i)));
                        assert!(off.abs() < 1e-13, "{off:e} off a wall");
                    }
                }
                let Curve3::Circle(circle) = circle else {
                    panic!("{circle:?}");
                };
                (circle.frame().origin(), meeting)
            })
            .collect()
    }

    /// **A flare meets a bend along the bend's section**, touching it at the
    /// flare's waist or round its outside and crossing it anywhere else; two
    /// rings that are each the other's flare touch along two.
    #[test]
    fn a_bend_and_a_flare_meet_along_the_section() {
        use SharedCurveTag::{Crossing, Touching};
        let e = band().zero();
        let at = v(3.0, -2.0, 0.5);
        let z = Vec3::unit_z();
        let bend = bend(at, 1.0, 2.0);
        // `height` along the pipe from the flare's centre plane to the bend.
        for (name, ring, tube, height, meets) in [
            ("waist", 0.35, 0.1, 0.0, Touching),
            ("outside", 0.15, 0.1, 0.0, Touching),
            ("waist, sloped", 0.33, 0.1, 0.06, Crossing),
            ("outside, sloped", 0.19, 0.1, -0.08, Crossing),
        ] {
            let flare = torus(at - z * height, z, ring, tube);
            for (a, b) in [(&bend, &flare), (&flare, &bend)] {
                let circles = read(a, b);
                let [(center, meeting)] = circles[..] else {
                    panic!("{name}: {circles:?}");
                };
                assert_eq!(meeting, meets, "{name}");
                let miss = (center - Point3::origin() - at).norm();
                assert!(miss < 1e-13, "{name}: {miss:e} off the joint");
                assert!(
                    matches!(shared_section_circle(a, b, band()), Ok(None)),
                    "{name}"
                );
            }
        }
        for (flare, asked) in [
            (
                torus(at, z, 0.35 + 3.0 * e, 0.1),
                SectionCircleRead::Circles,
            ),
            (
                torus(at + z.cross(v(1.0, 0.0, 0.0)) * (3.0 * e), z, 0.35, 0.1),
                SectionCircleRead::Circles,
            ),
            (
                torus(at + z * (3.0 * e), z, 0.35, 0.1),
                SectionCircleRead::FlareTouch,
            ),
        ] {
            let undecided: Vec<_> = joint_section_circles(&bend, &flare)
                .into_iter()
                .filter_map(|circle| circle.shared(band()).err())
                .map(|undecided| undecided.predicate)
                .collect();
            assert_eq!(undecided, [asked.erased()], "{flare:?}");
        }
        // Each ring's spine passes through the other's centre.
        let o = v(0.0, 0.0, 0.0);
        let (one, other) = (
            torus(o, Vec3::unit_y(), 1.0, 0.5),
            torus(v(1.0, 0.0, 0.0), z, 1.0, 0.5),
        );
        let circles = read(&one, &other);
        let [(first, Touching), (second, Touching)] = circles[..] else {
            panic!("{circles:?}");
        };
        assert!((first.distance(second) - 1.0).abs() < 1e-13);
    }

    /// **A flare touches the bend where the least move of its wall that makes
    /// them tangent is within ε**: on one far larger than the pipe that is a
    /// turn of its wall at the rim, and the circle may stand many ε off the
    /// flare's centre plane.
    #[test]
    fn a_flare_far_larger_than_the_pipe_touches_off_its_centre_plane() {
        let e = band().zero();
        let (at, z) = (v(0.0, 0.0, 0.0), Vec3::unit_z());
        let bend = bend(at, 1.0, 2.0);
        for (tube, height, meets) in [
            (5.0, 10.0, Ok(SharedCurveTag::Touching)),
            (40.0, 100.0, Ok(SharedCurveTag::Touching)),
            (40.0, 500.0, Err(())),
            (40.0, 5000.0, Ok(SharedCurveTag::Crossing)),
        ] {
            let flare = torus(at - z * (height * e), z, 0.25 + tube, tube);
            let met: Vec<_> = joint_section_circles(&bend, &flare)
                .into_iter()
                .filter_map(|circle| circle.shared(band()).transpose())
                .map(|shared| shared.map(|(_, meeting)| meeting).map_err(|_| ()))
                .collect();
            assert_eq!(met, [meets], "{height} ε on a flare of {tube}");
        }
    }

    /// **A pose in the band where the circles are clearly apart is no
    /// question**: an axis three ε out of square beside the tube, a ball
    /// three ε off the tube's radius, centred on either side of the spine.
    #[test]
    fn a_pair_clear_of_the_circle_is_not_undecided() {
        let e = band().zero();
        let bend = bend(v(0.0, 0.0, 0.0), 1.0, 0.0);
        let leaned = Vec3::unit_z() + Vec3::unit_y() * (3.0 * e);
        let rod = rod(v(0.1, 0.0, 0.0), leaned, 0.25);
        assert!(matches!(
            shared_section_circle(&rod, &bend, band()),
            Ok(None)
        ));
        let ball = |x: f64, radius: f64| Surface::Sphere {
            frame: frame(v(x, 0.0, 0.0), Vec3::unit_z()),
            radius: Radius::fixture(radius, Tol::witness()),
        };
        // The spine passes the origin, and its centre is at x = 1.
        for (name, other) in [
            ("a leaned taper", taper(v(0.1, 0.0, 0.0), leaned, 0.2, 0.25)),
            ("a ball inside", ball(0.3, 0.25 + 3.0 * e)),
            ("a ball at the ring's centre", ball(1.0, 0.25 - 3.0 * e)),
            ("a ball outside", ball(-0.3, 0.25 + 3.0 * e)),
        ] {
            let circles = shared(&other, &bend);
            assert!(circles.is_ok_and(|c| c.is_empty()), "{name}");
        }
    }

    /// Pairs that share no section circle, among them those that touch
    /// along a parallel, which is [`crate::coaxial_tangent`]'s to read.
    #[test]
    fn other_pairs_share_no_section_circle() {
        let (o, z) = (v(0.0, 0.0, 0.0), Vec3::unit_z());
        let ring = torus(o, z, 1.0, 0.25);
        let ball = Surface::Sphere {
            frame: frame(v(1.0, 0.0, 0.0), z),
            radius: Radius::fixture(0.2, Tol::witness()),
        };
        for (name, a, b, coaxial_too) in [
            ("a rod in the hole", rod(o, z, 0.75), &ring, true),
            (
                "a ring stacked on it",
                torus(z * 0.5, z, 1.0, 0.25),
                &ring,
                false,
            ),
            ("a ring of its spine", torus(o, z, 1.0, 0.2), &ring, false),
            ("the ring itself", ring.clone(), &ring, false),
            ("a ball inside the tube", ball, &ring, false),
            (
                "a rod across the tube",
                rod(v(1.0, 0.0, 0.0), Vec3::unit_x(), 0.25),
                &ring,
                false,
            ),
            (
                "a rod in the ring's plane, beside its spine",
                rod(v(1.01, 0.0, 0.0), Vec3::unit_y(), 0.25),
                &ring,
                false,
            ),
            (
                "a rod a thousand ε wider",
                rod(v(1.0, 0.0, 0.0), Vec3::unit_y(), 0.25 + 1e3 * band().zero()),
                &ring,
                false,
            ),
            (
                "a linked ring",
                torus(v(1.0, 0.0, 0.0), Vec3::unit_y(), 1.0, 0.25),
                &ring,
                false,
            ),
            (
                "a leaned rod",
                rod(v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.1), 0.25),
                &ring,
                false,
            ),
            ("two rods", rod(o, z, 0.25), &rod(o, z, 0.25), false),
        ] {
            for circle in both_ways(&a, b) {
                assert!(matches!(circle, Ok(None)), "{name}: {circle:?}");
            }
            if coaxial_too {
                assert!(coaxial(&a, b), "{name}: the pose is a coaxial tangency");
            }
        }
    }

    /// The circle that the walls share at the place nearest `p`.
    fn shared_at(
        a: &Surface<f64>,
        b: &Surface<f64>,
        p: Point3<f64>,
    ) -> Result<Option<Curve3<f64>>, Indeterminate> {
        section_circle_at(a, b, p)
            .map_or(Ok(None), |circle| circle.shared(band()))
            .map(|shared| {
                shared.map(|(circle, meeting)| {
                    assert_eq!(meeting, SharedCurveTag::Touching);
                    circle
                })
            })
    }

    /// **Rings that are nearly one share a circle wherever the joint is
    /// stated**, at that place to rounding, and in either order; the place
    /// is a fixed point of the reading.
    #[test]
    fn nearly_equal_rings_share_the_circle_at_the_place_stated() {
        let at = v(3.0, -2.0, 0.5);
        let first = bend(at, 1.0, 0.4);
        for wider in [1e-9, 1e-7, 1e-6, 1e-5, 1e-4, 1e-3] {
            let next = bend(at, 1.0 + wider, 0.4);
            for (a, b) in [(&first, &next), (&next, &first)] {
                let mut stated = Point3::origin() + at + v(0.1, 0.2, 0.0);
                for _ in 0..3 {
                    let circle = shared_at(a, b, stated);
                    let Ok(Some(Curve3::Circle(circle))) = circle else {
                        panic!("{wider:e}: {circle:?}");
                    };
                    let center = circle.frame().origin();
                    let miss = (center - Point3::origin() - at).norm();
                    assert!(miss < 1e-14, "{wider:e}: {miss:e} off the joint");
                    stated = center + circle.frame().u_ref() * 0.25;
                }
            }
        }
    }

    /// **A lean counts by what it moves the tube's rim**, not the ring: a
    /// small bend tipped by most of ε over its own ring is on the circle of
    /// a ring hundreds of times its size.
    #[test]
    fn a_lean_within_eps_at_the_tube_joins_at_any_ring() {
        let e = band().zero();
        let at = v(0.0, 0.0, 0.0);
        for ring in [1.0, 5.0, 20.0, 100.0] {
            for toward in [0.0, 2.0, PI] {
                let small = torus(v(0.3, 0.0, 0.0), v(0.0, 1.0, 3.0 * e), 0.3, 0.25);
                let big = bend(at, ring, toward);
                for (a, b) in [(&small, &big), (&big, &small)] {
                    let circle = shared_at(a, b, Point3::origin());
                    assert!(
                        matches!(circle, Ok(Some(_))),
                        "ring {ring} toward {toward}: {circle:?}"
                    );
                }
            }
        }
    }

    /// **Two walls have one circle, whichever is named first**, to the bit,
    /// where they agree within ε and no more: it is the larger ring's own
    /// section, which stands on that wall however the smaller is turned. One
    /// moved along by three ε turns by less, and shares it too.
    #[test]
    fn two_bends_have_one_circle_in_either_order() {
        let e = band().zero();
        let up = Vec3::unit_y();
        let tipped = v(0.0, 1.0, 2.0 * e);
        let small = torus(v(1.0, 0.0, 0.0), up, 1.0, 0.25);
        for (name, other, larger) in [
            ("along", bend(v(0.0, 0.0, 0.9 * e), 1.5, 2.0), Some(1.5)),
            (
                "along by more",
                bend(v(0.0, 0.0, 3.0 * e), 1.5, 2.0),
                Some(1.5),
            ),
            ("out", bend(v(-0.9 * e, 0.0, 0.0), 1.5, 0.0), Some(1.5)),
            (
                "tipped",
                torus(v(-1.5, 0.0, 0.0), tipped, 1.5, 0.25),
                Some(1.5),
            ),
            (
                "smaller",
                torus(v(-0.5, 0.0, 0.0), tipped, 0.5, 0.25),
                Some(1.0),
            ),
            (
                "of one ring",
                torus(v(-1.0, 0.0, 0.0), tipped, 1.0, 0.25),
                None,
            ),
        ] {
            let at = |a, b| shared_at(a, b, Point3::origin() + v(0.1, 0.2, 0.0));
            let placed = [at(&small, &other), at(&other, &small)];
            for [one, two] in [both_ways(&small, &other), placed] {
                let (Ok(Some(one)), Ok(Some(two))) = (&one, &two) else {
                    panic!("{name}: {one:?}, {two:?}");
                };
                assert_eq!(format!("{one:?}"), format!("{two:?}"), "{name}");
                let Some(on) = larger else { continue };
                let on = if on == 1.0 { &small } else { &other };
                for i in 0..8 {
                    let off = off(on, one.eval(f64::from(i)));
                    assert!(off.abs() < 1e-14, "{name}: {off:e} off the larger ring");
                }
            }
        }
    }

    /// **Every way two section circles part is in the one reading**: three
    /// ε of centre, of radius or of both together, and a lean that moves no
    /// centre, escalate it.
    #[test]
    fn a_near_miss_escalates_the_circles_reading() {
        let e = band().zero();
        let at = v(0.0, 0.0, 0.0);
        let first = bend(at, 1.0, 0.0);
        let wider = |by: f64| torus(v(-1.0, 0.0, 0.0), Vec3::unit_y(), 1.0, 0.25 + by);
        // Leaned about its own diameter toward its ring's centre, beside a
        // ring that names the plane: the tube's rim moves 2¼ ε, its centre
        // not at all.
        let leaned = torus(v(1.0, 0.0, 0.0), v(0.0, 1.0, 9.0 * e), 1.0, 0.25);
        for (name, a, b) in [
            ("leaned", &leaned, bend(at, 40.0, 0.1)),
            // The second ring turns by 12 ε over what it is moved along.
            ("along", &first, bend(v(0.0, 0.0, 18.0 * e), 1.5, 2.0)),
            ("across", &first, bend(v(0.0, -3.0 * e, 0.0), 1.5, 2.0)),
            ("wider", &first, wider(3.0 * e)),
            (
                "a wider straight beside it",
                &first,
                rod(v(0.8 * e, 0.0, 0.0), Vec3::unit_z(), 0.25 + 0.8 * e),
            ),
        ] {
            for circle in both_ways(a, &b) {
                let Err(undecided) = circle else {
                    panic!("{name}: {circle:?}");
                };
                assert_eq!(
                    undecided.predicate,
                    SectionCircleRead::Circles.erased(),
                    "{name}"
                );
            }
        }
    }
}
