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
//! **The ruling says nothing of sides.** A plane tangent to a cone has each
//! nappe on one side of it, the two on opposite sides. Two cones, or a cone
//! and a cylinder, part at second order by the difference of their
//! curvatures across the ruling, which can turn along it, and they part to
//! either side past an apex, where a cone goes on to its other nappe. So
//! this is no [`crate::tangent_locus`], whose contract gives each carrier
//! one closed side of the other: a reader that needs a side takes none from
//! here.

use geom::{Line, Surface};
use geom_core::{Band, Decide, Indeterminate, Margin, Point3, Real, Sign, UnitVec3, Vec3};

use crate::dihedral::decide;
use crate::extent::ExtentBall;
use crate::section_circle::pick;
use crate::shared_curves::Beside;

geom_core::decisions! {
    /// Whether two walls share a ruling they are tangent along.
    pub enum SharedRulingRead {
        /// The two walls name one meridian plane.
        MeridianPlane,
        /// Their rulings in it are one.
        Rulings,
        /// A cone's apex lies on its partner.
        ApexOnPartner,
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
            Surface::Cone(cone) => Some(Self::Cone {
                apex: cone.apex(),
                axis: cone.axis(),
                sin_cos: cone.slope().sin_cos(),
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

    /// How far `p` stands off it.
    fn stand_off(&self, p: Point3<T>) -> T {
        match self {
            Self::Plane { origin, normal } => (p - *origin).dot(*normal).abs(),
            Self::Cylinder { axis, radius } => (axis.distance(p) - *radius).abs(),
            Self::Cone {
                apex,
                axis,
                sin_cos: (sin, cos),
            } => {
                let out = p - *apex;
                let along = out.dot(*axis);
                ((out - *axis * along).norm() * *cos - along.abs() * *sin).abs()
            }
        }
    }

    /// Its ruling, or its line, in the plane through `through` square to
    /// `m`: of a surface of revolution's two, the one that stands nearer the
    /// printed line, or the edge's middle where none is printed. A
    /// cylinder's two are parallel, and are told apart by where they run; a
    /// cone's two meet at its apex, and are told apart by which way.
    fn ruling(&self, m: Vec3<T>, through: Point3<T>, beside: &Beside<T>) -> Line<T> {
        let off = |ruling: &Line<T>| match (beside.line, self) {
            (None, _) => ruling.distance(beside.middle),
            (Some(line), Self::Cone { .. }) => ruling.dir.get().cross(line.dir.get()).norm(),
            (Some(line), _) => ruling.distance(line.foot(through)),
        };
        let two = |of: &dyn Fn(Vec3<T>) -> Line<T>, out: Vec3<T>| {
            let (a, b) = (of(out), of(-out));
            let d = off(&a) - off(&b);
            Line {
                origin: Point3::origin()
                    + pick(d, a.origin - Point3::origin(), b.origin - Point3::origin()),
                dir: UnitVec3::along(pick(d, a.dir.get(), b.dir.get())),
            }
        };
        match self {
            Self::Plane { origin, normal } => Line {
                origin: through - *normal * (through - *origin).dot(*normal),
                dir: UnitVec3::along(m.cross(*normal)),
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
                    dir: UnitVec3::along(*axis * *cos + out * *sin),
                };
                two(&of, m.cross(*axis))
            }
        }
    }
}

/// **The ruling a cone and its partner touch along if they touch along any
/// there** ([`shared_ruling`]): the cone's own, placed and not yet read.
/// Whether the walls share it is [`Self::shared`]'s to answer.
#[derive(Clone, Copy, Debug)]
pub(crate) struct TouchingRuling<T: Real> {
    line: Line<T>,
    /// How well the meridian plane that places it is named.
    plane: T,
    /// How far the two walls' rulings stand apart, at most.
    miss: T,
}

impl<T: Real> TouchingRuling<T> {
    /// The line, which the cone holds.
    pub(crate) const fn line(&self) -> Line<T> {
        self.line
    }

    /// The line where the walls are tangent along it; `None` where the
    /// reading finds that they are not.
    ///
    /// # Errors
    ///
    /// A reading in the band.
    pub(crate) fn shared(self, band: Band) -> Result<Option<Line<T>>, Indeterminate>
    where
        T: Decide,
    {
        let plane = Margin::of(self.plane);
        match decide(SharedRulingRead::MeridianPlane, plane, band).map_err(|e| e.erased())? {
            Sign::Positive => {}
            Sign::Zero | Sign::Negative => return Ok(None),
        }
        match decide(SharedRulingRead::Rulings, Margin::of(self.miss), band)
            .map_err(|e| e.erased())?
        {
            Sign::Zero => Ok(Some(self.line)),
            Sign::Positive | Sign::Negative => Ok(None),
        }
    }
}

/// **The ruling a cone and a plane, a cylinder or a cone may be tangent
/// along** (module docs), the pair in either order; `None` for any pair
/// without a cone, whose rulings are [`crate::tangent_locus`]'s. So no pair
/// is answered by both. It is placed and not read: whether the walls share
/// it is [`TouchingRuling::shared`]'s to answer.
///
/// Two walls can share two rulings (cones through one apex, their axes
/// square and their half-angles summing to a right angle), and `beside` says
/// which is asked for: each wall's own ruling nearest the line printed. It
/// chooses, and its middle weighs how well the plane is named there; it is
/// read for nothing else, so the line is built from the surfaces alone,
/// anchored at its own point nearest the world's origin.
///
/// The ruling is decided across `reach` as one reading
/// (`SharedRulingRead::Rulings`): how far the two walls' rulings stand
/// apart there, and what the lean of either out of the common meridian
/// plane turns the wall by. The sum bounds the walls' gap along the line and
/// can stand far above it, since the plane is named by directions that a
/// tilt within the band may turn by much more. So a line given lies on both
/// walls, but walls that hold one within the band and not exactly can read
/// undecided, or as holding none, and which of the two can turn on the
/// operands' order
/// (`work/importgate/walls-that-share-a-ruling-within-eps-read-undecided-or-apart.md`).
pub(crate) fn shared_ruling<T: Real>(
    a: &Surface<T>,
    b: &Surface<T>,
    beside: &Beside<T>,
    reach: ExtentBall<T>,
) -> Option<TouchingRuling<T>> {
    let (one, two) = (Wall::of(a)?, Wall::of(b)?);
    let (cone, other, apex) = match (&one, &two) {
        (Wall::Cone { apex, .. }, _) => (&one, &two, *apex),
        (_, Wall::Cone { apex, .. }) => (&two, &one, *apex),
        _ => return None,
    };
    // The meridian plane holds both axes and what joins them, so any two
    // of those directions name it, and the longest product names it best.
    let (axis, held) = (cone.held(), other.held());
    let turned = axis.cross(held) * beside.middle.distance(apex);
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
    let m = normal.normalize();
    let ruling = cone.ruling(m, apex, beside);
    let partner = other.ruling(m, apex, beside);
    // Read where the edge is: an apex may stand far off it.
    let foot = reach.foot_on(ruling);
    let turn =
        ruling.dir.get().cross(partner.dir.get()).norm() + m.dot(axis).abs() + m.dot(held).abs();
    Some(TouchingRuling {
        line: Line {
            origin: ruling.foot(Point3::origin()),
            dir: ruling.dir,
        },
        plane: normal.norm(),
        miss: partner.distance(foot) + turn * reach.lever_from(foot).length(),
    })
}

/// **Whether a cone and its partner could meet along a straight line, or
/// touch along any curve**, distinct as they are: only where every apex lies
/// on the other wall. False for a pair without a cone.
///
/// A line on a cone is a ruling and runs through its apex, so a line that
/// both walls hold puts each apex on the other wall. Two quadrics that touch
/// along a curve hold it twice over, and it is a line or a conic. Along a
/// conic in the plane `l = 0` their forms are `Q1 = λ·Q2 ± l²`. Each is a
/// form of rank three whose null vector is the apex (a cylinder's at
/// infinity), and `λ·Q2 ± l²` has rank four unless `l` vanishes at `Q2`'s
/// apex. So both have one apex, and the conic is two rulings through it.
/// A plane that touches a wall does so along lines alone.
///
/// So an apex decided off the other wall, either one of the two, answers
/// no: of no wall in a box that decides it, and of a line that both hold
/// exactly. A ruling can still run within the band over a stretch of two
/// walls whose apex stands just outside it.
///
/// # Errors
///
/// The farther apex in the band. It stands off the wall, and a finer band only reads
/// it further off.
pub fn may_share_a_ruling<T: Decide>(
    a: &Surface<T>,
    b: &Surface<T>,
    band: Band,
) -> Result<bool, Indeterminate> {
    let (Some(one), Some(two)) = (Wall::of(a), Wall::of(b)) else {
        return Ok(false);
    };
    // Either apex off the other wall answers, so the farther is read.
    let farthest = [(&one, &two), (&two, &one)]
        .into_iter()
        .filter_map(|(wall, partner)| match wall {
            Wall::Cone { apex, .. } => Some(partner.stand_off(*apex)),
            Wall::Plane { .. } | Wall::Cylinder { .. } => None,
        })
        .reduce(T::max);
    let Some(off) = farthest else {
        return Ok(false);
    };
    let off = decide(SharedRulingRead::ApexOnPartner, Margin::of(off), band);
    Ok(matches!(off.map_err(|e| e.erased())?, Sign::Zero))
}

fn longest<T: Real>(of: [Vec3<T>; 3]) -> Vec3<T> {
    let [a, b, c] = of;
    let ab = pick(b.norm() - a.norm(), a, b);
    pick(c.norm() - ab.norm(), ab, c)
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use core::f64::consts::{FRAC_PI_2, FRAC_PI_4};
    use geom::{ConeSlope, Frame, Radius};
    use geom_core::{RigidMotion, Tol};

    fn band() -> Band {
        Band::linear(Tol::witness()).expect("the witness band")
    }

    fn v(x: f64, y: f64, z: f64) -> Vec3<f64> {
        Vec3::new(x, y, z)
    }

    fn frame(at: Vec3<f64>, axis: Vec3<f64>) -> Frame<f64> {
        let (seam, _) = UnitVec3::along(axis).orthonormal_basis();
        Frame::of_motion(&RigidMotion::squared_about_stated(
            Point3::origin() + at,
            UnitVec3::along(axis),
            seam,
        ))
    }

    /// The wall the ruling through the origin along `z` sweeps about the
    /// line through `at` along `axis`, both in the `x`–`z` plane: its
    /// normal at the ruling is `x`.
    fn wall(at: Vec3<f64>, axis: Vec3<f64>) -> Surface<f64> {
        let axis = axis.normalize();
        if axis.x == 0.0 {
            return Surface::Cylinder {
                frame: frame(at, axis),
                radius: Radius::fixture(at.x.abs(), Tol::witness()),
            };
        }
        Surface::Cone(geom::Cone::at_apex(
            frame(at - axis * (at.x / axis.x), axis),
            ConeSlope::fixture_half_angle(axis.x.abs().atan2(axis.z.abs())),
        ))
    }

    fn flat(at: f64, lean: f64) -> Surface<f64> {
        Surface::Plane {
            frame: frame(v(at, 0.0, 0.0), v(lean.cos(), lean.sin(), 0.0)),
        }
    }

    /// The box of half-side 0.3 about `at`, in its ball.
    fn reach(at: Point3<f64>) -> ExtentBall<f64> {
        let half = v(0.3, 0.3, 0.3);
        ExtentBall::of_box(at - half, at + half)
    }

    fn read(
        a: &Surface<f64>,
        b: &Surface<f64>,
        at: Point3<f64>,
        reach: ExtentBall<f64>,
    ) -> Result<Option<Line<f64>>, Indeterminate> {
        let beside = Beside {
            center: at,
            line: None,
            middle: at,
        };
        shared_ruling(a, b, &beside, reach).map_or(Ok(None), |ruling| ruling.shared(band()))
    }

    fn both_ways(
        a: &Surface<f64>,
        b: &Surface<f64>,
    ) -> [Result<Option<Line<f64>>, Indeterminate>; 2] {
        // Beside the ruling, as an edge printed a little off it.
        let at = Point3::new(1e-7, -1e-7, 0.1);
        [
            read(a, b, at, reach(Point3::origin())),
            read(b, a, at, reach(Point3::origin())),
        ]
    }

    fn first() -> Surface<f64> {
        wall(v(1.0, 0.0, 0.0), v(0.4, 0.0, 1.0))
    }

    /// The ruling is found in either order: on parallel axes to either
    /// side, across planes, through one apex, on two shared rulings, and
    /// beside a cylinder and a plane.
    #[test]
    fn walls_one_line_sweeps_share_it() {
        for (name, b) in [
            ("an s-bend", wall(v(-1.0, 0.0, 0.0), v(0.4, 0.0, 1.0))),
            ("to one side", wall(v(3.0, 0.0, 0.0), v(-0.4, 0.0, -1.0))),
            ("another slope", wall(v(-2.0, 0.0, 0.0), v(1.0, 0.0, 0.3))),
            // Both axes run through (0, 0, −2.5).
            ("one apex", wall(v(0.5, 0.0, 0.0), v(0.2, 0.0, 1.0))),
            ("a cylinder", wall(v(-1.0, 0.0, 0.0), Vec3::unit_z())),
            ("a plane", flat(0.0, 0.0)),
        ] {
            for line in both_ways(&first(), &b) {
                let Ok(Some(line)) = line else {
                    panic!("{name}: {line:?}");
                };
                assert!(
                    line.dir.get().cross(Vec3::unit_z()).norm() < 1e-13,
                    "{name}"
                );
                assert!(line.distance(Point3::origin()) < 1e-13, "{name}");
            }
        }
    }

    /// Two cones of 45° through one apex on square axes touch along two
    /// rulings, and the point says which.
    #[test]
    fn the_point_chooses_between_two_shared_rulings() {
        let cone = |axis| {
            Surface::Cone(geom::Cone::at_apex(
                frame(v(0.0, 0.0, 0.0), axis),
                ConeSlope::fixture_half_angle(FRAC_PI_4),
            ))
        };
        let (a, b) = (cone(Vec3::unit_x()), cone(Vec3::unit_z()));
        for side in [1.0, -1.0] {
            let want = v(1.0, 0.0, side).normalize();
            let at = Point3::origin() + want * 0.3;
            let line = read(&a, &b, at, reach(at));
            let Ok(Some(line)) = line else {
                panic!("{side}: {line:?}");
            };
            assert!(
                line.dir.get().cross(want).norm() < 1e-13,
                "{side}: {line:?}"
            );
        }
    }

    /// Pairs tangent along no ruling, those that hold one line and cross
    /// on it among them, and pairs that are [`crate::tangent_locus`]'s.
    #[test]
    fn walls_that_share_no_tangent_ruling_have_none() {
        // `s` turned about the line, which it still holds.
        let tilted = |s: Surface<f64>, by: f64| {
            let turned = |x: Vec3<f64>| {
                let (sin, cos) = by.sin_cos();
                v(x.x * cos - x.y * sin, x.x * sin + x.y * cos, x.z)
            };
            let placed =
                |f: Frame<f64>| frame(turned(f.origin() - Point3::origin()), turned(f.axis()));
            match s {
                Surface::Cone(cone) => Surface::Cone(cone.placed(placed(cone.held_frame()))),
                Surface::Cylinder { frame, radius } => Surface::Cylinder {
                    frame: placed(frame),
                    radius,
                },
                other => panic!("{other:?} is not turned"),
            }
        };
        let next = || wall(v(-1.0, 0.0, 0.0), v(0.4, 0.0, 1.0));
        let rod = || wall(v(-1.0, 0.0, 0.0), Vec3::unit_z());
        for (name, a, b) in [
            (
                "cones that cross on the line",
                first(),
                tilted(next(), 0.01),
            ),
            (
                "a cylinder that crosses on it",
                first(),
                tilted(rod(), 0.01),
            ),
            ("a plane that crosses on it", first(), flat(0.0, 0.01)),
            ("a plane beside it", first(), flat(1e3 * band().zero(), 0.0)),
            ("a plane through the axis", first(), flat(0.0, FRAC_PI_2)),
            ("cones of one apex on one axis", first(), {
                let Surface::Cone(cone) = first() else {
                    panic!("a cone")
                };
                let frame = cone.held_frame();
                Surface::Cone(geom::Cone::at_apex(
                    frame,
                    ConeSlope::fixture_half_angle(0.7),
                ))
            }),
            ("a cylinder and a plane", rod(), flat(0.0, 0.0)),
            (
                "two cylinders",
                rod(),
                wall(v(2.0, 0.0, 0.0), Vec3::unit_z()),
            ),
        ] {
            for line in both_ways(&a, &b) {
                assert!(matches!(line, Ok(None)), "{name}: {line:?}");
            }
        }
    }

    /// Three ε apart, or leaned three ε over the edge, the rulings are
    /// undecided.
    #[test]
    fn a_near_miss_escalates_the_rulings_reading() {
        let e = 3.0 * band().zero();
        for (name, b) in [
            ("a plane beside it", flat(e, 0.0)),
            ("a plane leaned along it", {
                Surface::Plane {
                    frame: frame(v(0.0, 0.0, 0.0), v(1.0, 0.0, 2.0 * e)),
                }
            }),
            ("a cone moved", {
                let Surface::Cone(cone) = wall(v(-1.0, 0.0, 0.0), v(0.4, 0.0, 1.0)) else {
                    panic!("a cone")
                };
                let moved = cone.held_point() + Vec3::unit_x() * e;
                Surface::Cone(cone.placed(cone.held_frame().with_origin(moved)))
            }),
        ] {
            for line in both_ways(&first(), &b) {
                let Err(undecided) = line else {
                    panic!("{name}: {line:?}");
                };
                assert_eq!(
                    undecided.predicate,
                    SharedRulingRead::Rulings.erased(),
                    "{name}"
                );
            }
        }
    }

    /// Walls cross on a straight line only through a cone's apex: a plane
    /// through it, two cones that share it, and none that stand off it. One
    /// that stands off by the band alone is undecided.
    #[test]
    fn walls_cross_on_a_ruling_through_an_apex_alone() {
        let one = first();
        let Surface::Cone(cone) = one else {
            panic!("a cone")
        };
        let apex = cone.apex() - Point3::origin();
        let through = |off: f64| Surface::Plane {
            frame: frame(apex + Vec3::unit_y() * off, Vec3::unit_y()),
        };
        let rod = |off: f64| Surface::Cylinder {
            frame: frame(apex + Vec3::unit_x() * (0.5 + off), Vec3::unit_z()),
            radius: Radius::fixture(0.5, Tol::witness()),
        };
        let next = Surface::Cone(geom::Cone::at_apex(
            frame(apex, Vec3::unit_z()),
            ConeSlope::fixture_half_angle(0.3),
        ));
        let aside = Surface::Cone(geom::Cone::at_apex(
            frame(apex + Vec3::unit_y() * 0.3, Vec3::unit_z()),
            ConeSlope::fixture_half_angle(0.3),
        ));
        let e = 3.0 * band().zero();
        for (name, other, want) in [
            ("a plane through it", through(0.0), Some(true)),
            ("a plane 3 ε off it", through(e), None),
            ("a cylinder through it", rod(0.0), Some(true)),
            ("a cylinder clear of it", rod(0.1), Some(false)),
            ("a cone of one apex", next, Some(true)),
            ("a cone clear of it", aside, Some(false)),
        ] {
            for (a, b) in [(&one, &other), (&other, &one)] {
                let read = may_cross_on_a_ruling(a, b, band()).ok();
                assert_eq!(read, want, "{name}");
            }
        }
        let flat = through(0.0);
        let read = may_cross_on_a_ruling(&flat, &rod(0.0), band());
        assert!(matches!(read, Ok(false)), "no cone");
    }
}
