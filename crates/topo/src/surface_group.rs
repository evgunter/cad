//! **The closed group**: does a set of faces on one curved surface key
//! cover the whole surface, so that a trim has nothing left to do in it?
//!
//! Walk every boundary edge of every member: an edge mated to a member is
//! a seam, interior to the union's closure, and bounds nothing. Where
//! nothing is left, the union has no boundary against any other surface,
//! and a closed subsurface without boundary of a connected compact
//! surface (a sphere, a ring torus) IS that surface ([`surface_group`]).
//!
//! The members are the scope's wearers of the key ([`ChartGroups`]),
//! never the body's: a chart is body-wide, and a wearer outside the scope
//! bounds material the caller is not asking about.
//!
//! The walk ([`is_closed`]) is exact structure selection (C6): rings,
//! arena keys and mate adjacency only. It has no in-band twin and does
//! not move with ε.
//!
//! Rings take a face out: a ringed face is a trimmed one, and a ring is a
//! boundary the scan cannot see.

use crate::body::Body;
use crate::chart_groups::ChartGroups;
use crate::entity::FaceKey;
use crate::live::BoundaryMember;
use geom_core::Decide;

/// The walk: whether every boundary edge of every member is mated to a
/// member. `false` where a member has a ring or an outline that is not a
/// cycle.
///
/// # Errors
///
/// A member that does not resolve: the members are the caller's keys.
///
/// # Panics
///
/// Where a record past a resolved member does not resolve or its loop
/// walk does not close (D2 row 4): its outer loop, a lone vertex's
/// point, each member's edge, its mate and that mate's face. The links
/// hold at rest and, on the reduction's working copies, by
/// [`crate::live::OPERATORS_KEEP_LINKS`].
fn is_closed<T: Decide>(body: &Body<T>, members: &[FaceKey]) -> Result<bool, FaceKey> {
    for &member in members {
        let f = body.face(member).ok_or(member)?;
        if !f.record().rings.is_empty() {
            return Ok(false);
        }
        for boundary in f.boundary() {
            // loop-discard: audited — a non-cycle outline answers not closed, which sends every
            // caller to its per-face class; each of those reads the same outer loop in its own
            // reading (region::boundary), and that walk is where a non-cycle is answered
            let BoundaryMember::Edge { he, .. } = boundary else {
                return Ok(false);
            };
            let hop = body.proven_mate(he, crate::live::Proven);
            if !members.contains(&body.face_of_linked(hop.mate)) {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

/// **The closed group**: is the set of `charts`' wearers of `face`'s
/// surface key closed against the rest of the body? `Some(representative)`
/// — the first member in the scope's order, the member the arms act for
/// — when no member's boundary is left unmated.
///
/// Acting for one member is not an optimization. The group's members
/// share the trim their closure certifies, so a per-face arm would fold
/// the same root once per member and tie the closest-hit rule into a
/// permanent graze.
///
/// * `Ok(None)` — definitely NOT closed. The caller falls through to its
///   per-face class.
/// * `Err(face)` — a member key, `face` among them, that does not
///   resolve, or a scope that does not hold `face`: the caller's keys. A
///   caller that reports a stale key raises it; one whose class simply
///   does not apply maps it to `None`.
///
/// # Errors
///
/// The member key that does not resolve, or `face` itself when the
/// scope does not hold it.
///
/// # Panics
///
/// As [`is_closed`], on a torn hop past a resolved member.
pub(super) fn surface_group<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    charts: &ChartGroups,
) -> Result<Option<FaceKey>, FaceKey> {
    let members = scope_members(body, face, charts)?;
    Ok(is_closed(body, members)?.then(|| members[0]))
}

/// `charts`' wearers of `face`'s surface key, `face` among them.
///
/// # Errors
///
/// `face` when it does not resolve or the scope does not hold it.
pub(super) fn scope_members<'c, T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    charts: &'c ChartGroups,
) -> Result<&'c [FaceKey], FaceKey> {
    let surface = body.get_face(face).ok_or(face)?.surface;
    let members = charts.of(surface);
    if !members.contains(&face) {
        return Err(face);
    }
    Ok(members)
}
