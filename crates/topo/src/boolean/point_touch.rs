//! **A point touch both faces hold** (C1's point touch, C3's face–face
//! point record): two faces on distinct carriers whose interiors meet at
//! one point, opposed there, with `κ_rel` definitely positive. D10
//! glues it on the margin that decides the gap `Zero`: the declaration
//! door records the decision and the face–face record that cites it,
//! and the section certificates answer the pair without its section
//! (`ops::Evidence`), since the touch is the whole of where the two
//! faces meet.
//!
//! Read on the closed-form lanes the at-rest census confirms such a
//! record on (`census::point`): a convex sphere against a plane it
//! stands outside of, and two convex spheres outside one another.
//!
//! **The near band is inside both faces.** A gap decided `Zero` admits
//! every pose within the band, where the carriers stand within `m` of
//! one another over a disc about the touch of radius at most `√(2rm)`
//! (`r` the smaller radius). The touch is glued only where that disc is
//! placed inside both faces ([`clearance`]): then no edge of either face
//! comes within the band of the other carrier over the other face, so
//! the pair carries no event and nothing of either boundary is near
//! the touch.
//!
//! **A touch at a vertex of a sphere's face on a plane's**
//! ([`Where::AtVertex`]) is decided the same way, the plane's face
//! holding the disc: the sweep records the
//! vertex on that face, the vertex's record is the touch's, and the
//! vertex pass reads the sector of the touching face outside the other
//! solid on this decision (`vtxfac::read_vertex_on_face`), the sphere
//! standing wholly on the outward side of its partner.
//!
//! A touch nearer a boundary any other way is left to the stage that
//! meets it, which refuses it on its own reading.

use geom_core::{Band, Bounds, Decide, Margin, MarginDiag, Point3, Sign};

use super::{BooleanError, Glue, Operand};
use crate::body::Body;
use crate::entity::{FaceKey, VertexKey};
use crate::validate::{decide, decide_reported};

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
pub(super) enum Where {
    /// Inside both: a face–face record.
    Held,
    /// At this vertex of the named operand's face, a sphere's, inside
    /// the other face, a plane's: the vertex's own record.
    AtVertex(Operand, VertexKey),
}

/// The gap between the two carriers where they come nearest.
const GAP: &str = "bool_point_touch_gap";
/// The relative curvature across the touch, levered by the curved
/// carrier's radius.
const KAPPA: &str = "bool_point_touch_kappa";

const PAIRS: geom_core::k_stats::QuerySite = geom_core::k_stats::QuerySite::new(
    "bool_point_touch_pairs",
    "the sphere and plane face pairs whose boxes meet, read for a point touch",
);

/// A carrier read: the gap's point, the smaller radius, `κ_rel` and its
/// arm.
struct Nearest<T: geom_core::Real> {
    gap: T,
    at: Point3<T>,
    radius: T,
    kappa: T,
    arm: geom_core::Lever<T>,
}

/// A convex sphere against a plane, by the plane's outward side: the
/// gap is the centre's height over the plane less the radius, at the
/// centre's foot.
fn sphere_plane<T: Decide>(
    (sphere, sphere_sense): (&geom::Surface<T>, bool),
    (plane, plane_sense): (&geom::Surface<T>, bool),
) -> Option<Nearest<T>> {
    let (&geom::Surface::Sphere { frame, radius }, &geom::Surface::Plane { frame: flat }) =
        (sphere, plane)
    else {
        return None;
    };
    if !sphere_sense {
        return None;
    }
    let (center, normal) = (frame.origin(), flat.axis());
    let s = geom::plane_offset(flat.origin(), normal, center);
    let height = if plane_sense { s } else { -s };
    Some(Nearest {
        gap: height - radius,
        at: center - normal * s,
        radius,
        kappa: T::one() / radius,
        arm: geom_brep::uniform_curvature_arm(sphere),
    })
}

/// Two convex spheres outside one another: the gap is the centres'
/// distance less both radii, at the first's point toward the second.
fn sphere_sphere<T: Decide>(
    (s1, sense1): (&geom::Surface<T>, bool),
    (s2, sense2): (&geom::Surface<T>, bool),
) -> Option<Nearest<T>> {
    let (
        &geom::Surface::Sphere {
            frame: f1,
            radius: r1,
        },
        &geom::Surface::Sphere {
            frame: f2,
            radius: r2,
        },
    ) = (s1, s2)
    else {
        return None;
    };
    if !(sense1 && sense2) {
        return None;
    }
    let (c1, c2) = (f1.origin(), f2.origin());
    let (u, dist) = (c2 - c1).direction_and_length();
    Some(Nearest {
        gap: dist - (r1 + r2),
        at: c1 + u * r1,
        radius: r1.min(r2),
        kappa: T::one() / r1 + T::one() / r2,
        arm: geom_brep::uniform_curvature_arm(s1).min(geom_brep::uniform_curvature_arm(s2)),
    })
}

/// **The band a touch's point is placed on**, whose definite `In` holds
/// the near band's disc: a point placed inside on it stands at least
/// `2√(2rm) + m` from the face's boundary, `m` twice the run's
/// escalation threshold, the most a gap decided `Zero` admits with the
/// slack its reading carries.
fn clearance(radius: f64, band: Band) -> Option<Band> {
    let m = 2.0 * band.escalate();
    let reach = 2.0 * (2.0 * radius * m).sqrt() + m;
    Band::new(reach * (band.zero() / band.escalate()), reach).ok()
}

/// The carriers' nearest point on this door's lanes, with what the
/// touch reads there; none off them.
fn nearest<T: Decide>(
    (sa, sense_a): (&geom::Surface<T>, bool),
    (sb, sense_b): (&geom::Surface<T>, bool),
) -> Option<Nearest<T>> {
    sphere_plane((sa, sense_a), (sb, sense_b))
        .or_else(|| sphere_plane((sb, sense_b), (sa, sense_a)))
        .or_else(|| sphere_sphere((sa, sense_a), (sb, sense_b)))
}

/// Where the touch `near` lies in `fa` and `fb`: held by both, at a
/// vertex of a sphere's face inside a plane's, or neither.
///
/// # Errors
///
/// The placement's, for a torn face.
fn placed<T: Decide + Bounds>(
    (a, fa, sa): (&Body<T>, FaceKey, &geom::Surface<T>),
    (b, fb, sb): (&Body<T>, FaceKey, &geom::Surface<T>),
    near: &Nearest<T>,
    band: Band,
) -> Result<Option<Where>, BooleanError> {
    use crate::FaceContainment::{In, OnVertex};
    let Some(wide) = clearance(near.radius.hi(), band) else {
        return Ok(None);
    };
    let sphere = |s: &geom::Surface<T>| matches!(s, geom::Surface::Sphere { .. });
    let holds = |body: &Body<T>, f| {
        super::ops::place_witness(body, f, near.at, wide).map(|at| at == Some(In))
    };
    let vertex = |body: &Body<T>, f| {
        super::ops::place_witness(body, f, near.at, band).map(|at| match at {
            Some(OnVertex(v)) => Some(v),
            _ => None,
        })
    };
    Ok(match (holds(a, fa)?, holds(b, fb)?) {
        (true, true) => Some(Where::Held),
        (false, true) if sphere(sa) && !sphere(sb) => {
            vertex(a, fa)?.map(|v| Where::AtVertex(Operand::A, v))
        }
        (true, false) if sphere(sb) && !sphere(sa) => {
            vertex(b, fb)?.map(|v| Where::AtVertex(Operand::B, v))
        }
        _ => None,
    })
}

/// **The point touches of `a` and `b`**, held by both faces or at a
/// vertex of one ([`Where`]), in A's face order and B's within each,
/// among the pairs `decls` does not already glue. A gap in band, a touch
/// placed neither way, and a pair off these lanes are none: the stage
/// that meets the pair reads it.
///
/// # Errors
///
/// A face box's own refusal; the placement's, for a torn face.
pub(super) fn decided<T: Decide + Bounds + crate::props::AtRestPolicy>(
    a: &Body<T>,
    b: &Body<T>,
    decls: &Glue<T>,
    band: Band,
) -> Result<Vec<PointTouch>, BooleanError> {
    let lane = |s: &geom::Surface<T>| {
        matches!(
            s,
            geom::Surface::Plane { .. } | geom::Surface::Sphere { .. }
        )
    };
    let mut out = Vec::new();
    for (fa, fb) in super::glue::overlapping_pairs(PAIRS, a, b, lane, band)? {
        if decls.pairs.iter().any(|d| d.a == fa && d.b == fb) {
            continue;
        }
        let (sa, sense_a) = super::glued_face(a, fa, Operand::A)?;
        let (sb, sense_b) = super::glued_face(b, fb, Operand::B)?;
        let Some(near) = nearest((&sa, sense_a), (&sb, sense_b)) else {
            continue;
        };
        // Each reading that does not decide leaves the pair to the stage
        // that meets it, so what it asked is not the outcome's.
        let (read, asked) = geom_core::k_stats::detached(|| {
            let Ok(gap) = decide_reported(GAP, Margin::of(near.gap), band) else {
                return None;
            };
            if gap.sign != Sign::Zero {
                return None;
            }
            matches!(
                decide(KAPPA, Margin::sagitta(near.kappa, near.arm), band),
                Ok(Sign::Positive)
            )
            .then_some(gap.margin)
        });
        let Some(margin) = read else {
            geom_core::k_stats::splice_superseded(asked);
            continue;
        };
        geom_core::k_stats::splice(asked);
        if let Some(at) = placed((a, fa, &sa), (b, fb, &sb), &near, band)? {
            out.push(PointTouch {
                a: fa,
                b: fb,
                margin,
                at,
            });
        }
    }
    Ok(out)
}

/// **A given point touch against a fold step's own faces** `fa` and
/// `fb`: where the carriers' nearest point lies in them ([`Where`]),
/// none where the step's pieces do not meet there. The step decides
/// nothing of the carriers: the gap was the deciding operation's.
///
/// # Errors
///
/// The placement's, for a torn face.
pub(super) fn given<T: Decide + Bounds>(
    a: &Body<T>,
    fa: FaceKey,
    b: &Body<T>,
    fb: FaceKey,
    band: Band,
) -> Result<Option<Where>, BooleanError> {
    let (sa, sense_a) = super::glued_face(a, fa, Operand::A)?;
    let (sb, sense_b) = super::glued_face(b, fb, Operand::B)?;
    match nearest((&sa, sense_a), (&sb, sense_b)) {
        Some(near) => placed((a, fa, &sa), (b, fb, &sb), &near, band),
        None => Ok(None),
    }
}
