//! **A stretch of a straight edge in a curved face** ([`run_in_curved_face`]):
//! what confirms a record of an edge that the face holds over a part of its
//! length, the edge leaving the surface past it.
//!
//! The Boolean parts an edge at the face's boundary, and a piece between two
//! such places, or from one to the edge's end, lies in the face where it is
//! within the band of the surface from end to end (C5). The merge stage then
//! makes the pieces one edge again, whose record stands for that stretch.

use geom_brep::curve_face::carrier_distance::{Between, foot};
use geom_brep::curve_face::{Pose, Stored, cross};
use geom_brep::curve_pair::Span;
use geom_core::{Band, Decide, Margin, Sign};

use super::{CensusRead, EdgeGeo, PairFindings, in_band, placed, runs_in_curved_face};
use crate::body::Body;
use crate::contain::FaceContainment;
use crate::entity::{EntityId, FaceKey};
use crate::validate::{CensusUnsupportedCause, decide};

/// **The stretches of line edge `e` that curved face `face` holds**: between
/// two cuts of the edge by the face's boundary, or a cut and the edge's end,
/// where the edge is on the surface from the one to the other. An edge that
/// leaves the surface while still over the face touches it or crosses it there,
/// at whatever slope, and has no such stretch: a record of it is stale.
///
/// It is the rule for a plane ([`super::run_in_plane_face`]), and differs in how
/// the two ends say that the edge is on the surface between them. On a plane
/// they do. A curved surface may leave a straight edge between two points that
/// are both on it, so the way between is certified too ([`Stored::until`]).
///
/// Read about each crossing of the surface that the edge holds, `cross`'s, as
/// far as the edge may be on it. A touch is read at its point
/// ([`super::point::edge_face`]). The two ends of a stretch are asked first, and
/// where it is only of one that passes. A crossing that the edge leaves within
/// half the band's escalation on either side holds no stretch with a length,
/// and its boundary is not asked: so for every edge that meets the surface at
/// more than a slight angle, most of those that the carry asks about.
///
/// # Errors
///
/// What refused, where no stretch is held: an end of a stretch in band, and a
/// stretch that is on the surface and not placed.
pub(super) fn run_in_curved_face<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    e: &EdgeGeo<T>,
    face: FaceKey,
    band: Band,
    errors: &PairFindings,
) -> Result<Vec<(T, T)>, PairFindings> {
    let surface = body.proven_face(face).expect_described();
    let carrier = e.carrier();
    let span = Span::new(&carrier, (T::zero(), e.len));
    let mut runs = Vec::new();
    let mut open: Option<PairFindings> = None;
    for from in crossings(&span, surface, band) {
        let until = |s: T| from.until(&span, surface, s, band);
        let step = band.escalate_width().at::<T>() * T::from_f64(0.5);
        let within = |s: T| s.max(T::zero()).min(e.len);
        if [from.at() - step, from.at() + step]
            .into_iter()
            .all(|s| until(within(s)) == Between::Leaves)
        {
            continue;
        }
        let near = from.part_about(&span, surface, band);
        let mut cuts = match crate::line_runs::boundary_cuts(body, face, &carrier, near, band) {
            Ok(located) => located.cuts(),
            // The stretch is read against the boundary again, which refuses.
            Err(_) => Vec::new(),
        };
        cuts.extend([T::zero(), e.len]);
        for (a, b) in cells(near, cuts) {
            let mut unread = errors.again();
            match (until(a), until(b)) {
                (Between::Leaves, _) | (_, Between::Leaves) => continue,
                (Between::Undecided(Some(diag)), _) | (_, Between::Undecided(Some(diag))) => {
                    open.get_or_insert(in_band(errors, diag));
                    continue;
                }
                (Between::Undecided(None), _) | (_, Between::Undecided(None)) => {
                    unread.unread(
                        EntityId::Face(face),
                        not_certifiable("whether an edge stays on a curved face's surface"),
                    );
                    open.get_or_insert(unread);
                    continue;
                }
                (Between::Stays, Between::Stays) => {}
            }
            // Two places not shown apart hold no piece of an edge between them.
            // The answer rests on it whichever way it goes.
            let long = geom_core::k_stats::one_sided(
                CensusRead::SpanGap,
                Margin::of(b - a),
                band,
                "a stretch not shown to have a length is a point, and the reading stays on record",
            );
            let has_length = long.shows_positive();
            let _ = long.rests();
            if !has_length {
                continue;
            }
            let held = runs_in_curved_face(body, e, face, (a, b), (band, false), &mut unread);
            if held.is_empty() && !unread.is_empty() {
                open.get_or_insert(unread);
            }
            runs.extend(held);
        }
    }
    match open {
        Some(unread) if runs.is_empty() => Err(unread),
        _ => Ok(runs),
    }
}

/// **Whether line edge `e` goes from curved face `face`'s surface into its
/// material over the face**, beside a crossing of the surface that it holds: a
/// face that wraps round to its own seam may hold the edge up to it and be
/// crossed by it past it. The parting divides such an edge there, so a finished
/// body holds none.
///
/// # Errors
///
/// Which side of the surface the edge goes to, and whether the face is there,
/// where either is in band.
pub(super) fn goes_in<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    e: &EdgeGeo<T>,
    face: FaceKey,
    band: Band,
    errors: &PairFindings,
) -> Result<bool, PairFindings> {
    let surface = body.proven_face(face).expect_described();
    let carrier = e.carrier();
    let span = Span::new(&carrier, (T::zero(), e.len));
    let at = crossings(&span, surface, band);
    let halfway = |a: &Stored<T>, b: &Stored<T>| geom::mid_param(a.at(), b.at());
    for (i, from) in at.iter().enumerate() {
        // No farther than halfway to the next meeting, so that the edge is on one
        // side of the surface from the crossing to where it is looked for.
        let lo = i
            .checked_sub(1)
            .map_or(T::zero(), |b| halfway(&at[b], from));
        let hi = at.get(i + 1).map_or(e.len, |b| halfway(from, b));
        let near = from.part_about(&Span::new(&carrier, (lo, hi)), surface, band);
        let cuts = match crate::line_runs::boundary_cuts(body, face, &carrier, near, band) {
            Ok(located) => located.cuts(),
            // The way is read whole, and refuses where its sides differ.
            Err(_) => Vec::new(),
        };
        for (a, b) in cells(near, cuts) {
            // question-mark: which — the first side in band is the refusal's.
            let [below_a, below_b] = [
                beneath(body, e, face, a, (band, errors))?,
                beneath(body, e, face, b, (band, errors))?,
            ];
            if below_a == below_b {
                continue;
            }
            let q = carrier.eval(geom::mid_param(a, b));
            let Some((_, q, _)) = foot(surface, q) else {
                return Ok(true);
            };
            let mut unread = errors.again();
            match placed(body, face, q, band, &mut unread) {
                Some(Some(FaceContainment::Out)) => {}
                Some(_) => return Ok(true),
                None => return Err(unread),
            }
        }
    }
    Ok(false)
}

/// The crossings of `surface` that `span` holds, each where it stands: an end's
/// meeting at the end. None where the pose is any other, and none where this
/// scalar does not store one, which leaves the record unconfirmed.
fn crossings<T: crate::props::AtRestPolicy>(
    span: &Span<'_, T>,
    surface: &geom::Surface<T>,
    band: Band,
) -> Vec<Stored<T>> {
    let found = match cross(span, surface, band) {
        Ok(found) if matches!(found.pose, Pose::Isolated(_)) => found,
        _ => return Vec::new(),
    };
    let stored = found.meetings.iter().map(|m| match m.on_span.end() {
        Some(end) => Some(Stored::at_end(span, end)),
        None => m.place.stored(span, surface, band).ok(),
    });
    stored.collect::<Option<Vec<_>>>().unwrap_or_default()
}

/// The cause of what no reading here certifies.
fn not_certifiable(what: &'static str) -> CensusUnsupportedCause {
    CensusUnsupportedCause::ContactLane(crate::contact::ContactRefusal::NotCertifiable {
        what,
        reach: crate::contact::ContactReach::Unread,
    })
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
        unread.unread(
            EntityId::Face(face),
            not_certifiable(
                "an edge leaving a curved face's surface where the face has no one normal",
            ),
        );
        return Err(unread);
    };
    let off = dist * along.dot(out.vec());
    decide(CensusRead::RunBeneath, Margin::of(off.min(T::zero())), band)
        .map(|side| side == Sign::Negative)
        .map_err(|cause| in_band(errors, cause.erased()))
}
