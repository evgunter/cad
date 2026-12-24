//! **The section circle two tube walls share** where one leg of a pipe
//! runs into the next: a cylinder against a ring torus, or two ring tori,
//! joined along a meridian circle of each. A bend that meets a ball of its
//! own radius joins it in the same way.
//!
//! A cylinder and a ring torus are each a tube of one radius about a
//! *spine*, the cylinder's axis or the circle of the torus's tube
//! centres. Two such tubes of one radius whose spines touch hold one
//! circle, centred where the spines touch and square to them, and are
//! tangent all along it, whatever planes the spines lie in and whichever
//! way each bends. A sphere is such a tube about a point.
//!
//! **The circle says nothing of sides.** Past it the walls part at second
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

geom_core::decisions! {
    /// Whether two tube walls share a section circle.
    pub enum SectionCircleRead {
        /// A cylinder's axis is square to a torus's, as a line touching
        /// its spine is.
        AxisSquare,
        /// Two tori's centres and axes span one plane, which the circle's
        /// is where they share one; as a sphere's centre and a torus's
        /// axis do.
        SectionPlane,
        /// The two walls' own section circles are one.
        Circles,
    }
}

/// A torus as the tube it is.
struct Bend<T: Real> {
    center: Point3<T>,
    axis: Vec3<T>,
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
                ring: ring.major_radius(),
                tube: ring.minor(),
            }),
            _ => None,
        }
    }

    /// The spine's two points where it runs along `along`, a direction
    /// square to the axis.
    fn ends(&self, along: Vec3<T>) -> [Point3<T>; 2] {
        let out = along.cross(self.axis) * self.ring;
        [self.center + out, self.center - out]
    }

    /// How far a direction that leans `along` out of square to the axis
    /// moves the section it is taken for the normal of, at most.
    fn lean(&self, along: Vec3<T>) -> T {
        along.dot(self.axis).abs() * self.ring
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

/// **The section circle `a` and `b` share** (module docs), a ring torus and
/// a cylinder, a sphere or another ring torus, in either order; `Ok(None)`
/// for a pair that shares none, and for any other two kinds. Two spines
/// touch at most once unless they are one, so there is at most one circle,
/// built from the surfaces alone.
///
/// The circle is decided as one reading (`SectionCircleRead::Circles`): the
/// distance between the two walls' section circles' centres, their radii's
/// difference, and what the lean of either out of the common plane moves
/// it, summed, which bounds how far any point of one stands off the other.
///
/// Two tori about one axis, or about none that names a plane, share no
/// circle of this kind: where they touch it is along a parallel, which
/// [`crate::coaxial_tangent`] reads. So no pair is answered by both.
///
/// # Errors
///
/// A reading in the band.
pub fn shared_section_circle<T: Decide>(
    a: &Surface<T>,
    b: &Surface<T>,
    band: Band,
) -> Result<Option<Curve3<T>>, Indeterminate> {
    let (bend, other) = match (Bend::of(a), Bend::of(b)) {
        (Some(bend), _) => (bend, b),
        (None, Some(bend)) => (bend, a),
        (None, None) => return Ok(None),
    };
    // The direction along both spines where they touch, how far the two
    // circles lean out of the plane square to it, and where each spine may
    // run along it.
    let (along, lean, sites, tube) = if let Surface::Cylinder { frame, radius } = *other {
        let along = frame.axis_unit();
        let lean = bend.lean(along.get());
        match decide(SectionCircleRead::AxisSquare, Margin::of(lean), band)
            .map_err(|e| e.erased())?
        {
            Sign::Zero => {}
            Sign::Positive | Sign::Negative => return Ok(None),
        }
        let line = frame.axis_line();
        let sites = bend.ends(along.get()).map(|p| (p, line.at(line.param(p))));
        (along, lean, sites.to_vec(), radius.get())
    } else if let Some(next) = Bend::of(other) {
        // The plane of the circle holds both centres and both axes, so any
        // two of the three directions they give name it, and the longest
        // of their products names it best.
        let apart = next.center - bend.center;
        let normal = [
            apart.cross(bend.axis),
            apart.cross(next.axis),
            bend.axis.cross(next.axis) * (bend.ring + next.ring),
        ]
        .into_iter()
        .reduce(|best, n| pick(n.norm() - best.norm(), best, n))
        .unwrap_or_else(|| unreachable!("three products are listed"));
        match decide(
            SectionCircleRead::SectionPlane,
            Margin::of(normal.norm()),
            band,
        )
        .map_err(|e| e.erased())?
        {
            Sign::Positive => {}
            Sign::Zero | Sign::Negative => return Ok(None),
        }
        let along = UnitVec3::squared(normal);
        let lean = bend.lean(along.get()) + next.lean(along.get());
        let ends = next.ends(along.get());
        let sites = bend
            .ends(along.get())
            .into_iter()
            .flat_map(|p| ends.map(|q| (p, q)))
            .collect();
        (along, lean, sites, next.tube.get())
    } else if let Surface::Sphere { frame, radius } = *other {
        let point = frame.origin();
        let along = bend.axis.cross(point - bend.center);
        match decide(
            SectionCircleRead::SectionPlane,
            Margin::of(along.norm()),
            band,
        )
        .map_err(|e| e.erased())?
        {
            Sign::Positive => {}
            Sign::Zero | Sign::Negative => return Ok(None),
        }
        let along = UnitVec3::squared(along);
        let sites = bend.ends(along.get()).map(|p| (p, point));
        (along, T::zero(), sites.to_vec(), radius.get())
    } else {
        return Ok(None);
    };
    let origin = Point3::origin();
    let (center, miss) = sites
        .into_iter()
        .map(|(p, q)| (p - origin, p.distance(q)))
        .reduce(|(p, near), (q, far)| {
            let d = near - far;
            (pick(d, p, q), d.select_le_zero(near, far))
        })
        .unwrap_or_else(|| unreachable!("a spine has two ends along a direction"));
    let miss = miss + lean + (bend.tube.get() - tube).abs();
    match decide(SectionCircleRead::Circles, Margin::of(miss), band).map_err(|e| e.erased())? {
        Sign::Zero => {}
        Sign::Positive | Sign::Negative => return Ok(None),
    }
    let center = origin + center;
    Ok(Some(Curve3::Circle(Circle::new(
        geom::Frame::of_motion(&RigidMotion::squared_about_stated(
            center,
            along,
            center - bend.center,
        )),
        bend.tube,
    ))))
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
        let axis = UnitVec3::squared(axis);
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
        crate::coaxial_tangent_circle(a, b, fixture_lever(10.0), band())
            .is_ok_and(|circle| circle.is_some())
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
            ("along", &first, bend(v(0.0, 0.0, 3.0 * e), 1.5, 2.0)),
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
                    Some(SectionCircleRead::Circles.erased()),
                    "{name}"
                );
            }
        }
    }
}
