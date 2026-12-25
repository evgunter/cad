//! **A point touch**: two faces on distinct carriers whose interiors
//! meet at one point, opposed there, with `κ_rel` definitely positive
//! (`crates/topo/README.md` C1's point touch, C3's point record).
//!
//! `docs/DESIGN.md` `[coincidence.booleans]`: "Where its verdicts decide
//! Zero, a union, a cut or a meet glues where the operands touch, and an
//! assemble records the touch". This door is that verdict where the
//! touch is a point. The declaration door reads it before the sweep and
//! records the decision ([`super::tangent_row`], whose
//! [`PointTouch::at`] says it is a point). From it:
//!
//! - the section certificates answer the pair without its section
//!   (`ops::Evidence::touches`): the touch is all of where the two
//!   faces meet;
//! - a touch both faces hold ([`Where::Held`]) is a face–face record
//!   citing the row;
//! - a touch at a vertex of the sphere's face ([`Where::AtVertex`]) is
//!   the vertex's own record on the plane's face, which the sweep
//!   writes, and the vertex pass reads that face's sector outside the
//!   other solid (`vtxfac::read_vertex_on_face`): a convex sphere stands
//!   wholly on the outward side of the plane;
//! - an n-ary fold step is given the decision and places the point
//!   against its own faces ([`given`]), deciding nothing of the carriers.
//!
//! **The lanes** are the ones the at-rest census confirms a point record
//! on, read from its closed forms so the two never part
//! (`census::point`'s [`Toward`] and [`Outside`]): a convex sphere on a
//! plane it stands outside of, and two convex spheres outside one
//! another. Any other pair is none of this door's.
//!
//! **The near band, this door's soundness bound.** A gap decided `Zero`
//! admits every pose within the band, and there the carriers stand
//! within `m` of one another only over a disc about the touch, `m`
//! twice the band's escalation threshold. The door glues where the disc
//! of radius `ρ = 2√(2rm) + m` about the point is placed inside the
//! face ([`clearance`]; `r` the smaller radius, read from above: `ρ` is
//! twice the disc's own bound `√(2rm) + m`, and at `r = 1` it is 4e-4
//! at ε = 1e-9). Inside both faces, no edge of either comes within the
//! band of the other carrier over the other face, so the pair carries no
//! event. At a vertex of the sphere's face the plane's face holds the
//! disc and the sweep reads the sphere's edges there. A touch whose disc
//! reaches a boundary any other way is not glued: the stage that meets
//! the pair refuses it on its own reading.

use geom_core::k_stats::{CandidateRead, SearchSite};
use geom_core::{Band, Decide, Margin, MarginDiag, Point3, Sign};

use super::{BooleanError, Operand};
use crate::body::Body;
use crate::census::point::{Outside, Surface, Toward, plane_foot};
use crate::entity::{FaceKey, VertexKey};
use crate::validate::{decide, decide_reported};

geom_core::decisions! {
    /// Whether two carriers touch at one point.
    pub enum PairTouchRead {
        /// The two carriers meet where they come nearest.
        Gap,
        /// The two part at second order.
        Kappa,
        /// Which side of the plane the sphere's centre is on.
        Side,
    }
}

/// A point touch the door decided: its faces, the margin that decided
/// the gap `Zero`, and where the point lies.
#[derive(Clone, Copy, Debug)]
pub(super) struct PointTouch {
    pub(super) a: FaceKey,
    pub(super) b: FaceKey,
    pub(super) margin: MarginDiag,
    pub(super) at: Where,
}

/// Where a decided touch's point lies in its two faces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::boolean) enum Where {
    /// Inside both: a face–face record.
    Held,
    /// At this vertex of the named operand's face, a sphere's, inside
    /// the other face, a plane's: the vertex's own record.
    AtVertex(Operand, VertexKey),
}

pub(super) const PAIRS: SearchSite = SearchSite::new(
    "bool_point_touch_pairs",
    "the sphere and plane face pairs whose boxes meet, read for a point touch",
);

/// Whether a face's carrier is one this door's lanes read.
pub(super) fn on_lane<T: geom_core::Real>(s: &geom::Surface<T>) -> bool {
    Surface::of(s).is_some()
}

/// Two carriers on one of the door's lanes, as the census's closed
/// forms read them.
enum Form<T: geom_core::Real> {
    /// A convex sphere and a plane: the sphere toward the plane's foot,
    /// its centre's height over the plane's outward side, and whether
    /// the sphere is A's.
    OnPlane {
        toward: Toward<T>,
        height: T,
        sphere_is_a: bool,
    },
    /// Two convex spheres.
    Spheres(Outside<T>),
}

/// What a form reads of its touch.
struct Read<T: geom_core::Real> {
    form: Form<T>,
    /// The sphere of the smaller radius, centre and radius, which sizes
    /// the near band.
    smaller: (Point3<T>, T),
    arm: geom_core::Lever<T>,
}

/// The two faces' carriers on this door's lanes; none off them, or
/// where a sphere's face is not convex.
fn read<T: Decide>(
    (sa, sense_a): (&geom::Surface<T>, bool),
    (sb, sense_b): (&geom::Surface<T>, bool),
) -> Option<Read<T>> {
    let on_plane = |sphere: (Point3<T>, T, geom_core::Lever<T>),
                    plane: (Point3<T>, geom_core::Vec3<T>, bool),
                    sphere_is_a| {
        let ((center, radius, arm), (origin, normal, outward)) = (sphere, plane);
        let s = geom::plane_offset(origin, normal, center);
        Read {
            form: Form::OnPlane {
                toward: Toward::of(center, radius, plane_foot(origin, normal, center)),
                // A plane face of sense false has its material on the
                // stored normal's side.
                height: if outward { s } else { -s },
                sphere_is_a,
            },
            smaller: (center, radius),
            arm,
        }
    };
    match (Surface::of(sa)?, Surface::of(sb)?) {
        (
            Surface::Sphere {
                center,
                radius,
                arm,
            },
            Surface::Plane { origin, normal },
        ) if sense_a => Some(on_plane(
            (center, radius, arm),
            (origin, normal, sense_b),
            true,
        )),
        (
            Surface::Plane { origin, normal },
            Surface::Sphere {
                center,
                radius,
                arm,
            },
        ) if sense_b => Some(on_plane(
            (center, radius, arm),
            (origin, normal, sense_a),
            false,
        )),
        (
            Surface::Sphere {
                center: c1,
                radius: r1,
                arm: arm1,
            },
            Surface::Sphere {
                center: c2,
                radius: r2,
                arm: arm2,
            },
        ) if sense_a && sense_b => Some(Read {
            form: Form::Spheres(Outside::of((c1, r1), (c2, r2))),
            smaller: (c1, r1.min(r2)),
            arm: arm1.min(arm2),
        }),
        _ => None,
    }
}

impl<T: Decide> Form<T> {
    fn gap(&self) -> T {
        match self {
            Self::OnPlane { toward, .. } => toward.gap(),
            Self::Spheres(outside) => outside.gap(),
        }
    }

    fn kappa(&self) -> T {
        match self {
            Self::OnPlane { toward, .. } => toward.kappa(),
            Self::Spheres(outside) => outside.kappa(),
        }
    }

    /// The touch's point, read once the gap is decided `Zero`.
    fn at(&self) -> Point3<T> {
        match self {
            Self::OnPlane { toward, .. } => toward.at(),
            Self::Spheres(outside) => outside.at(),
        }
    }

    /// Which operand's face is the sphere's vertex arm's: the sphere of
    /// a sphere and a plane.
    fn sphere_on_plane(&self) -> Option<Operand> {
        match self {
            Self::OnPlane {
                sphere_is_a: true, ..
            } => Some(Operand::A),
            Self::OnPlane {
                sphere_is_a: false, ..
            } => Some(Operand::B),
            Self::Spheres(_) => None,
        }
    }
}

/// **The band a touch's point is placed on**, whose definite `In` holds
/// the near band's disc: a point placed inside on it stands at least
/// `ρ = 2√(2rm) + m` from the face's boundary (module docs).
fn clearance(radius: f64, band: Band) -> Option<Band> {
    let m = 2.0 * band.escalate();
    let reach = 2.0 * (2.0 * radius * m).sqrt() + m;
    Band::new(reach * (band.zero() / band.escalate()), reach).ok()
}

/// Where the touch at `at` lies in `fa` and `fb`: held by both, at a
/// vertex of the sphere's face inside the plane's, or neither. `radius`
/// is the pair's smaller radius, from above.
///
/// # Errors
///
/// The placement's, for a torn face.
fn placed<T: geom_brep::ScalarLanes>(
    (a, fa): (&Body<T>, FaceKey),
    (b, fb): (&Body<T>, FaceKey),
    (at, sphere): (Point3<T::Value>, Option<Operand>),
    radius: f64,
    band: Band,
) -> Result<Option<Where>, BooleanError> {
    use crate::FaceContainment::{In, OnVertex};
    let Some(wide) = clearance(radius, band) else {
        return Ok(None);
    };
    let holds =
        |body: &Body<T>, f| super::ops::place_witness(body, f, at, wide).map(|at| at == Some(In));
    let vertex = |body: &Body<T>, f| {
        super::ops::place_witness(body, f, at, band).map(|at| match at {
            Some(OnVertex(v)) => Some(v),
            _ => None,
        })
    };
    Ok(match (holds(a, fa)?, holds(b, fb)?, sphere) {
        (true, true, _) => Some(Where::Held),
        (false, true, Some(Operand::A)) => vertex(a, fa)?.map(|v| Where::AtVertex(Operand::A, v)),
        (true, false, Some(Operand::B)) => vertex(b, fb)?.map(|v| Where::AtVertex(Operand::B, v)),
        _ => None,
    })
}

/// **The point touch of `fa` and `fb`**, held by both faces or at a
/// vertex of the sphere's ([`Where`]). A gap in band, a touch placed
/// neither way and a pair off these lanes are none: the stage that meets
/// the pair reads it. `above` bounds a ball's radius from above, for the
/// near band's reach.
///
/// Beside the touch, whether the pair stands: it is clear where a reading
/// decided against a touch, or the pair is off the lanes, and unread where
/// one did not decide. It stands where the carriers do touch, wherever
/// the point lies.
///
/// # Errors
///
/// The placement's, for a torn face.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node: a touch's margin, read ahead of the stage that meets the pair; what it asked is not the outcome's where it does not decide"
)]
pub(super) fn touch_of<T: geom_brep::ScalarLanes>(
    (a, fa): (&Body<T>, FaceKey),
    (b, fb): (&Body<T>, FaceKey),
    above: impl Fn(Point3<T>, T) -> f64,
    band: Band,
) -> Result<(CandidateRead, Option<PointTouch>), BooleanError> {
    let (sa, sense_a) = super::glued_face(a, fa, Operand::A)?;
    let (sb, sense_b) = super::glued_face(b, fb, Operand::B)?;
    let Some(read) = read((&sa, sense_a), (&sb, sense_b)) else {
        return Ok((CandidateRead::Clear, None));
    };
    // Each reading that does not decide leaves the pair to the stage
    // that meets it, so what it asked is not the outcome's.
    let (margin, asked) = geom_core::k_stats::detached(|| {
        if let Form::OnPlane { height, .. } = &read.form
            && !matches!(
                decide(PairTouchRead::Side, Margin::of(*height), band),
                Ok(Sign::Positive)
            )
        {
            return None;
        }
        let Ok(gap) = decide_reported(PairTouchRead::Gap, Margin::of(read.form.gap()), band) else {
            return None;
        };
        if gap.sign != Sign::Zero {
            return None;
        }
        matches!(
            decide(
                PairTouchRead::Kappa,
                Margin::sagitta(read.form.kappa(), read.arm),
                band
            ),
            Ok(Sign::Positive)
        )
        .then_some(gap.margin)
    });
    let Some(margin) = margin else {
        let read = if asked.recorded().escalations.is_empty() {
            CandidateRead::Clear
        } else {
            CandidateRead::Unread
        };
        geom_core::k_stats::splice_superseded(asked);
        return Ok((read, None));
    };
    geom_core::k_stats::splice(asked);
    let point = (
        read.form.at().map(T::without_tangent),
        read.form.sphere_on_plane(),
    );
    let at = placed(
        (a, fa),
        (b, fb),
        point,
        above(read.smaller.0, read.smaller.1),
        band,
    )?;
    let touch = at.map(|at| PointTouch {
        a: fa,
        b: fb,
        margin,
        at,
    });
    Ok((CandidateRead::Stands, touch))
}

/// **A given point touch against a fold step's own faces** `fa` and
/// `fb`: where the touch's point lies in them ([`Where`]), none where
/// the step's pieces do not meet there. The step decides nothing of the
/// carriers: the gap was the deciding operation's.
///
/// # Errors
///
/// The placement's, for a torn face.
pub(super) fn given<T: geom_brep::ScalarLanes>(
    (a, fa): (&Body<T>, FaceKey),
    (b, fb): (&Body<T>, FaceKey),
    above: impl Fn(Point3<T>, T) -> f64,
    band: Band,
) -> Result<Option<Where>, BooleanError> {
    let (sa, sense_a) = super::glued_face(a, fa, Operand::A)?;
    let (sb, sense_b) = super::glued_face(b, fb, Operand::B)?;
    match read((&sa, sense_a), (&sb, sense_b)) {
        Some(read) => {
            let point = (
                read.form.at().map(T::without_tangent),
                read.form.sphere_on_plane(),
            );
            placed(
                (a, fa),
                (b, fb),
                point,
                above(read.smaller.0, read.smaller.1),
                band,
            )
        }
        None => Ok(None),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use geom_core::Vec3;

    /// The unit ball about `(0, 0, c)` and the plane `z = 0` stored with
    /// normal `+z` and sense `outward`: the ball's height over the
    /// plane's outward side, in either operand order.
    fn heights(c: f64, outward: bool) -> [f64; 2] {
        let frame = |at| geom::Frame::new(at, Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0));
        let ball = geom::Surface::Sphere {
            frame: frame(Point3::new(0.0, 0.0, c)),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let plane = geom::Surface::Plane {
            frame: frame(Point3::new(0.0, 0.0, 0.0)),
        };
        [
            read((&ball, true), (&plane, outward)),
            read((&plane, outward), (&ball, true)),
        ]
        .map(|read| match read.expect("a sphere and a plane").form {
            Form::OnPlane { height, .. } => height,
            Form::Spheres(_) => panic!("a sphere and a plane read as two spheres"),
        })
    }

    /// No door of the kernel builds a plane face of sense false today
    /// (a cut's floor is stored with its frame turned), and an imported
    /// or mirrored face may carry one, so the branch is held here: a
    /// ball on the stored normal's side stands outside a face of sense
    /// true and inside the material of one of sense false, and the
    /// reverse below the plane.
    #[test]
    fn a_plane_faces_sense_says_which_side_the_ball_stands_outside_on() {
        assert_eq!(heights(1.0, true), [1.0, 1.0], "above, sense true");
        assert_eq!(heights(1.0, false), [-1.0, -1.0], "above, sense false");
        assert_eq!(heights(-1.0, false), [1.0, 1.0], "below, sense false");
        assert_eq!(heights(-1.0, true), [-1.0, -1.0], "below, sense true");
    }

    /// A concave sphere face is off the door's lanes.
    #[test]
    fn a_concave_sphere_is_off_the_lanes() {
        let frame = |at| geom::Frame::new(at, Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0));
        let ball = |z| geom::Surface::Sphere {
            frame: frame(Point3::new(0.0, 0.0, z)),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let plane = geom::Surface::Plane {
            frame: frame(Point3::new(0.0, 0.0, 0.0)),
        };
        assert!(read((&ball(1.0), false), (&plane, true)).is_none());
        assert!(read((&ball(1.0), true), (&ball(3.0), false)).is_none());
        assert!(read((&ball(1.0), true), (&ball(3.0), true)).is_some());
    }
}
