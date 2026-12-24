//! **The ruling a cone shares with a plane, a cylinder or another cone**
//! it is tangent to along it: where a leg of a bar of polygon section runs
//! into the next, a slanted side of the section sweeps a cone on each
//! side of the joint, or a plane on a straight, and the side itself is a
//! ruling of both.
//!
//! A surface of revolution's normal along a meridian lies in that
//! meridian's plane. So two such walls are tangent along a common ruling
//! exactly where one plane, their *meridian plane*, holds both axes (a
//! plane wall's normal, in place of an axis) and one line in it is a
//! ruling of both.
//!
//! **The ruling says nothing of sides.** A plane tangent to a cone lies on
//! one side of it, but two cones, or a cone and a cylinder, part at second
//! order by the difference of their curvatures across the ruling, which
//! can turn along it, and they part to either side past an apex, where a
//! cone goes on to its other nappe. So this is no
//! [`crate::tangent_locus`], whose contract gives each carrier one closed
//! side of the other: a reader that needs a side takes none from here.

use geom::{Line, Surface};
use geom_core::{Band, Decide, Indeterminate, Margin, Point3, Real, Sign, UnitVec3, Vec3};

use crate::dihedral::decide;
use crate::extent::ExtentBall;
use crate::section_circle::pick;

geom_core::decisions! {
    /// Whether two walls share a ruling they are tangent along.
    pub enum SharedRulingRead {
        /// The two walls name one meridian plane.
        MeridianPlane,
        /// Their rulings in it are one.
        Rulings,
    }
}

/// A wall ruled in the meridian plane.
enum Wall<T: Real> {
    Plane {
        origin: Point3<T>,
        normal: Vec3<T>,
    },
    Cylinder {
        axis: Line<T>,
        radius: T,
    },
    Cone {
        apex: Point3<T>,
        axis: Vec3<T>,
        sin_cos: (T, T),
    },
}

impl<T: Real> Wall<T> {
    fn of(s: &Surface<T>) -> Option<Self> {
        match *s {
            Surface::Plane { frame } => Some(Self::Plane {
                origin: frame.origin(),
                normal: frame.axis(),
            }),
            Surface::Cylinder { frame, radius } => Some(Self::Cylinder {
                axis: frame.axis_line(),
                radius: radius.get(),
            }),
            Surface::Cone { frame, half_angle } => Some(Self::Cone {
                apex: frame.origin(),
                axis: frame.axis(),
                sin_cos: half_angle.sin_cos(),
            }),
            _ => None,
        }
    }

    /// The direction the meridian plane holds: the axis, or a plane's
    /// normal.
    fn held(&self) -> Vec3<T> {
        match self {
            Self::Plane { normal, .. } => *normal,
            Self::Cylinder { axis, .. } => axis.dir.get(),
            Self::Cone { axis, .. } => *axis,
        }
    }

    /// Its ruling, or its line, in the plane through `through` square to
    /// `m`: of a surface of revolution's two, the one nearer `at`.
    fn ruling(&self, m: Vec3<T>, through: Point3<T>, at: Point3<T>) -> Line<T> {
        let two = |of: &dyn Fn(Vec3<T>) -> Line<T>, out: Vec3<T>| {
            let (a, b) = (of(out), of(-out));
            let d = a.distance(at) - b.distance(at);
            Line {
                origin: Point3::origin()
                    + pick(d, a.origin - Point3::origin(), b.origin - Point3::origin()),
                dir: UnitVec3::squared(pick(d, a.dir.get(), b.dir.get())),
            }
        };
        match self {
            Self::Plane { origin, normal } => Line {
                origin: through - *normal * (through - *origin).dot(*normal),
                dir: UnitVec3::squared(m.cross(*normal)),
            },
            Self::Cylinder { axis, radius } => {
                let foot = axis.foot(through);
                let of = |out: Vec3<T>| Line {
                    origin: foot + out * *radius,
                    dir: axis.dir,
                };
                two(&of, m.cross(axis.dir.get()))
            }
            Self::Cone {
                apex,
                axis,
                sin_cos: (sin, cos),
            } => {
                let of = |out: Vec3<T>| Line {
                    origin: *apex,
                    dir: UnitVec3::squared(*axis * *cos + out * *sin),
                };
                two(&of, m.cross(*axis))
            }
        }
    }
}

/// **The ruling a cone and a plane, a cylinder or a cone are tangent
/// along** (module docs), in either order; `Ok(None)` for a pair tangent
/// along none, and for any pair without a cone, whose rulings are
/// [`crate::tangent_locus`]'s. So no pair is answered by both.
///
/// Two walls can share two rulings (cones through one apex, their axes
/// square and their half-angles summing to a right angle), and a point `at`
/// says which is asked for: each wall's own ruling nearest it. It chooses
/// and is read for nothing else, so the line is built from the surfaces
/// alone.
///
/// The ruling is decided across `reach` as one reading
/// (`SharedRulingRead::Rulings`): how far the two walls' rulings stand
/// apart there, and what the lean of either out of the common meridian
/// plane turns the wall by.
///
/// # Errors
///
/// A reading in the band.
pub fn shared_ruling<T: Decide>(
    a: &Surface<T>,
    b: &Surface<T>,
    at: Point3<T>,
    reach: ExtentBall<T>,
    band: Band,
) -> Result<Option<Line<T>>, Indeterminate> {
    let (Some(one), Some(two)) = (Wall::of(a), Wall::of(b)) else {
        return Ok(None);
    };
    let (cone, other, apex) = match (&one, &two) {
        (Wall::Cone { apex, .. }, _) => (&one, &two, *apex),
        (_, Wall::Cone { apex, .. }) => (&two, &one, *apex),
        _ => return Ok(None),
    };
    // The meridian plane holds both axes and what joins them, so any two
    // of those directions name it, and the longest product names it best.
    let (axis, held) = (cone.held(), other.held());
    let turned = axis.cross(held) * at.distance(apex);
    let normal = match other {
        Wall::Plane { .. } => turned,
        Wall::Cylinder { axis: line, .. } => longest([
            turned,
            axis.cross(line.foot(apex) - apex),
            held.cross(line.foot(apex) - apex),
        ]),
        Wall::Cone { apex: next, .. } => {
            longest([turned, axis.cross(*next - apex), held.cross(*next - apex)])
        }
    };
    let plane = Margin::of(normal.norm());
    match decide(SharedRulingRead::MeridianPlane, plane, band).map_err(|e| e.erased())? {
        Sign::Positive => {}
        Sign::Zero | Sign::Negative => return Ok(None),
    }
    let m = normal.normalize();
    let ruling = cone.ruling(m, apex, at);
    let partner = other.ruling(m, apex, at);
    // Read where the edge is: an apex may stand far off it.
    let foot = reach.foot_on(ruling);
    let turn =
        ruling.dir.get().cross(partner.dir.get()).norm() + m.dot(axis).abs() + m.dot(held).abs();
    let miss = partner.distance(foot) + turn * reach.lever_from(foot).length();
    match decide(SharedRulingRead::Rulings, Margin::of(miss), band).map_err(|e| e.erased())? {
        Sign::Zero => Ok(Some(Line {
            origin: foot,
            dir: ruling.dir,
        })),
        Sign::Positive | Sign::Negative => Ok(None),
    }
}

fn longest<T: Real>(of: [Vec3<T>; 3]) -> Vec3<T> {
    let [a, b, c] = of;
    let ab = pick(b.norm() - a.norm(), a, b);
    pick(c.norm() - ab.norm(), ab, c)
}
