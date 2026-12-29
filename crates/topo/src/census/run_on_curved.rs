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
use geom_core::k_stats::{self, Wanting};
use geom_core::{Band, Margin, Sign, SizedPass};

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
/// It is the rule for a plane ([`super::rests_in_planar_face`]), and differs in how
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
/// Where a side of the face is unread, the ends of the stretch that it is unread
/// over ([`geom_brep::curve_face::Located::undecided_over`]) stand for the cut
/// that it may make between them. One of them is no cut itself: where it is inside
/// the face and the edge leaves the surface past it, the edge came in over the side
/// and leaves again, and that is no stretch from cut to cut. The record goes, and
/// a touch that is there after all is one that the finish finds with no record.
///
/// It is one question on the record. An answer beside readings that the band holds
/// at every member of a box leaves none of them: every member answers so, and a
/// smaller box has nothing more to say. Where a smaller box may settle one, they
/// leave one between them, which says that it may ([`Wanting`]).
///
/// # Errors
///
/// What refused, where no stretch is held: an end of a stretch in band, and a
/// stretch that is on the surface and not placed.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, superseded: a stretch read to an answer, past readings that every member of a box leaves alike, and a refusal or a reading that a smaller box may settle stands"
)]
pub(super) fn run_in_curved_face<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    e: &EdgeGeo<T>,
    face: FaceKey,
    band: Band,
    errors: &PairFindings,
) -> Result<Vec<(T, T)>, PairFindings> {
    let run = k_stats::sealed(|| stretches(body, e, face, band, errors));
    let left = Wanting::left_by(run.recorded());
    if left.may_settle() {
        let runs = run.superseded();
        let _ = left.rests();
        return runs;
    }
    run.splice_where(Result::is_err)
}

/// [`run_in_curved_face`], with all that it read on the record.
fn stretches<T: crate::props::AtRestPolicy>(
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
        // Unlocated, the stretch is read against the boundary again, which refuses.
        let located = crate::line_runs::boundary_cuts(body, face, &carrier, near, band).ok();
        let found = located.as_ref().map(|l| l.cuts()).unwrap_or_default();
        let cuts =
            crate::line_runs::ordered_cuts(near, found.into_iter().chain([T::zero(), e.len]));
        let on: Vec<Between> = cuts.iter().map(|&s| until(s)).collect();
        // Whether the edge leaves the surface past cut `i`, on the way that `past`
        // goes from it, before another cut.
        let loose = |i: usize, past: &mut dyn Iterator<Item = usize>| {
            let mut last = i;
            for j in past {
                if on[j] != Between::Stays {
                    let way = k_stats::one_sided(
                        CensusRead::SpanGap,
                        Margin::of((cuts[last] - cuts[i]).abs()),
                        band,
                        "a way of no length shown goes on to no other cut, and the edge leaves here",
                    );
                    return way.answers(SizedPass::Positive).is_none();
                }
                last = j;
            }
            false
        };
        for i in 1..cuts.len() {
            let (a, b) = (cuts[i - 1], cuts[i]);
            let mut unread = errors.again();
            match (on[i - 1], on[i]) {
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
            // Two places that are one hold no piece of an edge between them.
            let length = k_stats::one_sided(
                CensusRead::SpanGap,
                Margin::of(b - a),
                band,
                "a stretch not shown to have a length is no run, and one left open refuses where no \
                 other is held",
            );
            let long = length.prunes(SizedPass::Positive).is_some();
            if let Err(cause) = length.rests() {
                open.get_or_insert(in_band(errors, cause));
            }
            if !long {
                continue;
            }
            let side_unread = located.as_ref().is_some_and(|l| {
                l.undecided_over(&Span::new(&carrier, near), (a, b), band)
                    .is_some()
            });
            if side_unread {
                let ends = [
                    (a, loose(i - 1, &mut (0..i - 1).rev())),
                    (b, loose(i, &mut (i + 1..cuts.len()))),
                ];
                let over_the_face = |s: T| {
                    let at = placed(body, face, carrier.eval(s), band, &mut errors.again());
                    matches!(at, Some(Some(FaceContainment::In)))
                };
                if ends
                    .into_iter()
                    .any(|(s, leaves)| leaves && over_the_face(s))
                {
                    continue;
                }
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
        for cell in crate::line_runs::ordered_cuts(near, cuts).windows(2) {
            let (a, b) = (cell[0], cell[1]);
            // question-mark: which — the first side in band is the refusal's.
            let [below_a, below_b] = [
                beneath(body, e, face, a, (band, errors))?,
                beneath(body, e, face, b, (band, errors))?,
            ];
            if below_a == below_b {
                continue;
            }
            let q = carrier.eval(geom::mid_param(a, b));
            let Some(q) = foot(surface, q).map(|near| near.foot) else {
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
    let (Ok(Some(out)), Some(near)) = (normal, off) else {
        let mut unread = errors.again();
        unread.unread(
            EntityId::Face(face),
            not_certifiable(
                "an edge leaving a curved face's surface where the face has no one normal",
            ),
        );
        return Err(unread);
    };
    let off = near.least * near.normal.dot(out.vec());
    decide(CensusRead::RunBeneath, Margin::of(off.min(T::zero())), band)
        .map(|side| side == Sign::Negative)
        .map_err(|cause| in_band(errors, cause.erased()))
}
