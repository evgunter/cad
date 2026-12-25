//! **A run of a straight edge in a curved face** ([`run_in_curved_face`]):
//! what confirms a record of an edge that the face holds over a part of its
//! length, the edge leaving the surface past it.
//!
//! The boundary parts such an edge in two where it leaves the face, and the
//! piece in the face lies in it, its carrier within the band of the surface
//! from end to end (C5). The merge stage then makes the two one edge again,
//! whose record stands for that stretch.

use geom_brep::curve_face::carrier_distance::{Between, foot};
use geom_brep::curve_face::{Pose, Stored, cross};
use geom_brep::curve_pair::Span;
use geom_core::{Band, Decide, Margin, Sign};

use super::{CensusRead, EdgeGeo, PairFindings, in_band, placed, runs_in_curved_face};
use crate::body::Body;
use crate::contain::FaceContainment;
use crate::entity::{EntityId, FaceKey};
use crate::validate::{CensusUnsupportedCause, decide};

/// How often [`run_in_curved_face`] halves towards where the edge leaves the
/// surface. The run it finds is short of the whole by no more than that share
/// of the way, and nothing rests on where it ends but its length.
// work-bound: construction — the run is certified to the last point halved to, short of where it ends
const RUN_HALVINGS: usize = 20;

/// Where a line edge rests in a curved face ([`run_in_curved_face`]).
pub(super) struct Rests<T> {
    /// Each run, as two lengths from the edge's start.
    pub(super) runs: Vec<(T, T)>,
    /// Whether the edge goes from the surface into the face's material over
    /// another part of the face, beyond its boundary: a face that wraps round
    /// to its own seam holds the edge on both sides of it.
    pub(super) goes_in: bool,
}

/// **The runs of line edge `e` on curved face `face`'s surface that the face
/// holds and that the edge rests in**, none where it goes from every one into
/// the face's material.
///
/// About each crossing of the surface that the edge holds, `cross`'s. A touch is
/// read at its point ([`super::point::edge_face`]), and one at an end is the end
/// vertex's, though the edge is within the band of the surface beside it.
///
/// - **the run** is certified on the surface throughout
///   ([`Stored::until`]), and looked for no farther than halfway to the next
///   meeting, so that the edge is on one side of the surface from the run to
///   where it is looked for;
/// - **the face's boundary cuts it**, and each piece with a length is placed
///   in the face or out of it, as a line lying in the face is;
/// - **the edge has to rest there.** What it does past the run is a question
///   of its own: an edge that the face still holds as it goes from the surface
///   into the material crosses the face there, and has no run. It is read where
///   the edge is decided off the surface, or where it leaves over the boundary
///   first.
///
/// # Errors
///
/// What the readings refused with, of a piece that would answer: whether the
/// face holds one that goes in, or that nothing else answers for, and which
/// side of the surface the edge goes to.
pub(super) fn run_in_curved_face<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    e: &EdgeGeo<T>,
    face: FaceKey,
    band: Band,
    errors: &PairFindings,
) -> Result<Rests<T>, PairFindings> {
    let surface = body.proven_face(face).expect_described();
    let carrier = e.carrier();
    let span = Span::new(&carrier, (T::zero(), e.len));
    let none = Rests {
        runs: Vec::new(),
        goes_in: false,
    };
    let found = match cross(&span, surface, band) {
        Ok(found) if matches!(found.pose, Pose::Isolated(_)) => found,
        _ => return Ok(none),
    };
    // A meeting that this scalar does not store leaves its run unfound, and
    // the record unconfirmed.
    let at: Option<Vec<Stored<T>>> = found
        .meetings
        .iter()
        .map(|m| match m.on_span.end() {
            Some(end) => Some(Stored::at_end(&span, end)),
            None => m.place.stored(&span, surface, band).ok(),
        })
        .collect();
    let at = at.unwrap_or_default();
    let halfway = |a: &Stored<T>, b: &Stored<T>| geom::mid_param(a.at(), b.at());
    let (mut runs, mut goes_in) = (Vec::new(), false);
    let mut open: Option<PairFindings> = None;
    for (i, from) in at.iter().enumerate() {
        let lo = i
            .checked_sub(1)
            .map_or(T::zero(), |b| halfway(&at[b], from));
        let hi = at.get(i + 1).map_or(e.len, |b| halfway(from, b));
        let near = from.part_about(&Span::new(&carrier, (lo, hi)), surface, band);
        let stays = |s| from.until(&span, surface, s, band) == Between::Stays;
        let reach = |far: T| {
            if stays(far) {
                return far;
            }
            let (mut on, mut off) = (from.at(), far);
            for _ in 0..RUN_HALVINGS {
                let mid = geom::mid_param(on, off);
                if stays(mid) { on = mid } else { off = mid }
            }
            on
        };
        let on = (reach(near.0), reach(near.1));
        let cuts = match crate::line_runs::boundary_cuts(body, face, &carrier, near, band) {
            Ok(located) => located.cuts(),
            // The pieces are read against the boundary again, which refuses.
            Err(_) => Vec::new(),
        };
        for (a, b) in cells(near, cuts) {
            let mut unread = errors.again();
            let run = (a.max(on.0), b.min(on.1));
            let length = decide(CensusRead::SpanGap, Margin::of(run.1 - run.0), band);
            let held = match length {
                Ok(Sign::Positive) => {
                    runs_in_curved_face(body, e, face, run, (band, false), &mut unread)
                }
                Ok(_) => Vec::new(),
                Err(cause) => {
                    unread = in_band(errors, cause.erased());
                    Vec::new()
                }
            };
            let sides = [a, b].map(|s| beneath(body, e, face, s, (band, errors)));
            if matches!(&sides, [Ok(a), Ok(b)] if a == b) {
                if !unread.is_empty() {
                    open.get_or_insert(unread);
                }
                runs.extend(held);
                continue;
            }
            // The edge goes in, or may, over this cell. Too little of it may be
            // on the surface to place, and then its foot there is asked.
            let foot_held = || -> Result<bool, PairFindings> {
                let q = carrier.eval(geom::mid_param(a, b));
                let Some((_, q, _)) = foot(surface, q) else {
                    return Ok(true);
                };
                let mut unread = errors.again();
                match placed(body, face, q, band, &mut unread) {
                    Some(at) => Ok(at != Some(FaceContainment::Out)),
                    None => Err(unread),
                }
            };
            if held.is_empty() && !(unread.is_empty() && length == Ok(Sign::Positive)) {
                if !foot_held()? {
                    continue;
                }
            } else if held.is_empty() {
                continue;
            }
            let [a, b] = sides;
            if a? != b? {
                goes_in = true;
            }
        }
    }
    match open {
        Some(unread) if runs.is_empty() => Err(unread),
        _ => Ok(Rests { runs, goes_in }),
    }
}

/// The cells `cuts` make of `whole`, in order.
fn cells<T: Decide>(whole: (T, T), cuts: Vec<T>) -> Vec<(T, T)> {
    let within = |t: T| t.max(whole.0).min(whole.1);
    let mut at: Vec<T> = core::iter::once(whole.0)
        .chain(cuts.into_iter().filter(|t| !t.is_poison()).map(within))
        .chain(core::iter::once(whole.1))
        .collect();
    // A compare-exchange sort: `min` and `max` order any scalar.
    for i in 0..at.len() {
        for j in (i + 1)..at.len() {
            let (lo, hi) = (at[i].min(at[j]), at[i].max(at[j]));
            (at[i], at[j]) = (lo, hi);
        }
    }
    at.windows(2).map(|pair| (pair[0], pair[1])).collect()
}

/// Whether the edge's point at length `s` is beneath the face's surface, in
/// its material, and not on it or over it (`CensusRead::RunBeneath`).
///
/// # Errors
///
/// The side's reading in band; a face with no normal at the point's foot, near
/// an axis or an apex.
fn beneath<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    e: &EdgeGeo<T>,
    face: FaceKey,
    s: T,
    (band, errors): (Band, &PairFindings),
) -> Result<bool, PairFindings> {
    let p = e.p0 + e.dir.get() * s;
    let normal = crate::face_normal::face_outward_normal_at_foot(body, face, p, band);
    let off = foot(body.proven_face(face).expect_described(), p);
    let (Ok(Some(out)), Some((dist, _, along))) = (normal, off) else {
        let mut unread = errors.again();
        let what = "an edge leaving a curved face's surface where the face has no one normal";
        let reach = crate::contact::ContactReach::Unread;
        unread.unread(
            EntityId::Face(face),
            CensusUnsupportedCause::ContactLane(crate::contact::ContactRefusal::NotCertifiable {
                what,
                reach,
            }),
        );
        return Err(unread);
    };
    let off = dist * along.dot(out.vec());
    decide(CensusRead::RunBeneath, Margin::of(off.min(T::zero())), band)
        .map(|side| side == Sign::Negative)
        .map_err(|cause| in_band(errors, cause.erased()))
}
