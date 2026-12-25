//! **A run clear of a face says that alone, whichever way it leans**
//! (`EdgeFacePose::Clearance`): a line against a cylinder wall, and a spiric
//! section against a plane. Each is asked first whether it stands clear, so
//! a box that is parallel to the face at its nominal and at no other member
//! leaves nothing open.

#![allow(clippy::unwrap_used, clippy::panic)]

test_utils::gated_to![
    "crates/geom-brep/src/curve_face/pose.rs",
    "crates/geom-brep/src/curve_face/cross.rs",
    "crates/geom-brep/src/curve_face/line_quadric.rs",
];

use geom::{Curve3, Surface};
use geom_core::{Band, Interval, Point3, Real, Sign, Tol, Vec3};

use super::pose::{EdgeFacePose, Pose};
use super::{CrossRefusal, Crossings, cross};
use crate::curve_pair::Span;

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// A depth in the middle of the band's escalation gap.
fn gap() -> f64 {
    (band().zero() + band().escalate()) / 2.0
}

fn at(lo: f64, hi: f64) -> Interval {
    Interval::from_bounds(lo, hi)
}

/// What a run answers: the crossing reading, its verdicts, and whether
/// nothing was left open.
struct Said<T: Real> {
    got: Result<Crossings<T>, CrossRefusal<T>>,
    record: Vec<(geom_core::Predicate, Sign)>,
    closed: bool,
}

impl<T: Real> Said<T> {
    /// Whether it answered clear, with one verdict that says so and nothing
    /// open.
    fn clear_alone(&self) -> bool {
        matches!(&self.got, Ok(found) if matches!(found.pose, Pose::Apart))
            && self.record == [(EdgeFacePose::Clearance.erased(), Sign::Positive)]
            && self.closed
    }

    /// How many meetings it answered, `None` where it refused.
    fn meetings(&self) -> Option<usize> {
        self.got.as_ref().ok().map(|found| found.meetings.len())
    }
}

fn read<T: crate::ScalarLanes>(
    (carrier, span): (&Curve3<T>, (T, T)),
    surface: &Surface<T>,
) -> Said<T> {
    let bracket = geom_core::k_stats::Bracket::open();
    let got = cross(&Span::new(carrier, span), surface, band());
    let log = bracket.finish();
    Said {
        got,
        record: log.verdicts.iter().map(|v| (v.predicate, v.sign)).collect(),
        closed: log.escalations.is_empty(),
    }
}

/// The line from `(x0, 0, 0)` to `(x1, 0, 1)` against the unit wall about
/// `z`.
fn beside_the_wall<T: crate::ScalarLanes>((x0, x1): (T, T)) -> Said<T> {
    let start = Point3::new(x0, T::zero(), T::zero());
    let along = Point3::new(x1, T::zero(), T::one()) - start;
    let carrier = Curve3::line(start, geom_core::UnitVec3::squared(along));
    let wall = Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(T::one(), Tol::witness()),
    };
    read((&carrier, (T::zero(), along.norm())), &wall)
}

/// The oval of the torus `(2, 0.7)` about `z` cut by `x = 1`, over most of
/// its turn, against the plane `off` past it along `x`, its normal leaning by
/// `lean` toward `y`.
fn beside_the_plane<T: crate::ScalarLanes>((off, lean): (T, T)) -> Said<T> {
    let t = T::from_f64;
    let oval = Curve3::spiric(
        Point3::origin(),
        Vec3::unit_z(),
        Vec3::unit_x(),
        geom::RingTorus::fixture(2.0, 0.7, Tol::witness()),
        1.0,
        band(),
    )
    .unwrap()
    .fixture_at(geom_core::lift::Embed);
    let size = (T::one() + lean * lean).sqrt();
    let plane = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(T::one() + off, T::zero(), T::zero()),
            Vec3::new(T::one() / size, lean / size, T::zero()),
            Vec3::unit_z(),
        ),
    };
    read((&oval, (t(-3.0), t(3.0))), &plane)
}

/// **A line clear of a wall says that alone**: half a metre outside it and
/// half a metre inside, along the axis, leaning by a drift in the band's gap
/// and leaning by a millimetre; then boxes of them, along the axis at the
/// nominal and at no other member. Red where the drift is asked first: the
/// box leaves it open.
#[test]
fn a_line_clear_of_a_wall_says_that_alone_however_it_leans() {
    for x in [1.5, 0.5] {
        for lean in [0.0, gap(), -gap(), 1e-3, -1e-3] {
            let said = beside_the_wall((x, x + lean));
            assert!(
                said.clear_alone(),
                "{x} leaning {lean}: {:?} {:?}",
                said.got,
                said.record
            );
        }
        for half in [3e-6, 1e-3] {
            let said = beside_the_wall((at(x, x), at(x - half, x + half)));
            assert!(
                said.clear_alone(),
                "{x} within {half}: {:?} {:?}",
                said.got,
                said.record
            );
        }
    }
}

/// **A spiric section clear of a plane says that alone**: half a metre off
/// it on either side, as [`a_line_clear_of_a_wall_says_that_alone_however_it_leans`].
#[test]
fn a_spiric_clear_of_a_plane_says_that_alone_however_it_leans() {
    for off in [0.5, -0.5] {
        for lean in [0.0, gap(), -gap(), 1e-3, -1e-3] {
            let said = beside_the_plane((off, lean));
            assert!(
                said.clear_alone(),
                "{off} leaning {lean}: {:?} {:?}",
                said.got,
                said.record
            );
        }
        for half in [3e-6, 1e-3] {
            let said = beside_the_plane((at(off, off), at(-half, half)));
            assert!(
                said.clear_alone(),
                "{off} within {half}: {:?} {:?}",
                said.got,
                said.record
            );
        }
    }
}
