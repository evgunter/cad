//! **The section circle two tube walls share** where one leg of a pipe
//! runs into the next: a cylinder against a ring torus, or two ring tori,
//! joined along a meridian circle of each.
//!
//! A cylinder and a ring torus are each a tube of one radius about a
//! *spine*, the cylinder's axis or the circle of the torus's tube
//! centres. Two such tubes of one radius whose spines touch hold one
//! circle, centred where the spines touch and square to them, and are
//! tangent all along it, whatever planes the spines lie in and whichever
//! way each bends.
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
        /// is where they share one.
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
fn pick<T: Real>(d: T, a: Vec3<T>, b: Vec3<T>) -> Vec3<T> {
    Vec3::new(
        d.select_le_zero(a.x, b.x),
        d.select_le_zero(a.y, b.y),
        d.select_le_zero(a.z, b.z),
    )
}

/// **The section circle `a` and `b` share** (module docs), a cylinder and
/// a ring torus in either order or two ring tori; `Ok(None)` for a pair
/// that shares none, and for any other two kinds. Two spines touch at
/// most once unless they are one, so there is at most one circle, built
/// from the surfaces alone.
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
