//! **Booleans glue on Zero** (D10, Booleans): every cross-operand face
//! pair whose carriers a margin decides one, or decides tangent along a
//! locus, is glued, declared or not.
//!
//! The operation's door ([`decided_glue`]) reads every pair of
//! faces of the two operands whose boxes meet. A pair the carrier
//! ladder ([`super::carrier_pair_decided`], the face-pair door's
//! reading) decides one carrier joins the operation's glued pairs
//! under the class its senses decide, with the margin it was decided
//! on: opposed senses a `Rest` contact, aligned senses a continuation. A pair of distinct carriers the
//! tangent witness lane verifies tangent along its locus joins them as
//! one `Tangent` coincidence, which claims nothing of the materials
//! (C4): the consumers read which side each lies on.
//!
//! **Two faces are glued only where they meet**
//! ([`mod@crate::census::one_carrier`]). Two shown apart have no meeting, so the
//! pair decides no coincidence, however near their surfaces, and moves
//! nothing by itself. (Either face still moves with a class that another
//! pair puts it in.) It is held for its fact alone, that the two lie on one
//! carrier (`Glued::Parted`). A pair that no reading places, a gap in band,
//! is glued, and the stage that places one face's cells on the other's
//! refuses it. Two faces on carriers that touch along a curve are asked the
//! same ([`stand_along`]). Shown apart, such a pair is held for nothing, and
//! its fact is not kept. On ONE carrier every edge of either face lies on the
//! other's all along, which the crossing layer takes from the fact. Two that
//! touch say so of no edge: one that crosses the touch is read off the face
//! beside it ([`super::carrier_touch::off_face`]), and one that lies along it
//! by its own pose on the carrier.
//!
//! From there the pair takes the arm its class opens, the declaration door
//! records the decision ([`crate::coincidence`]), and every consuming site
//! reads the pair's class from that record, measuring it nowhere again. The
//! decision is kept only where the reduction places the two faces meeting,
//! at a point, an edge or an area ([`touched`]).
//!
//! A pair whose one-carrier coincidence does not decide (in band, or
//! poisoned) is left to the stage that meets it, which refuses it there
//! on its own reading: two faces whose carriers do not decide one may
//! never touch.

use std::borrow::Cow;
use std::collections::BTreeSet;

use geom_core::interval::certified_hi;
use geom_core::k_stats::{CandidateRead, SearchSite, read_candidate};
use geom_core::{Band, Bounds, Decide};

use super::PairVerdict;
use super::section_table::{PairRegion, SectionTable};
use super::{
    BooleanError, DeclarationRead, Glue, GluedPair, Operand, PairUnread, TangencyFailure,
    carrier_pair_decided, verify_distinct,
};
use crate::body::Body;
use crate::boxes;
use crate::census::one_carrier::{Stand, stand, stand_along};
use crate::entity::FaceKey;
use crate::face_boxes::{Indexed, OfferedPair};
use crate::geometry::SurfaceKey;

/// **The first-written operand**, A: an n-ary operation folds its
/// members in list order, each step's accumulation its operand A. Where
/// the two operands' copies of one cell meet, the first-written side's
/// copy is the one the result holds — the face region the lump keeps of
/// a coincident pair ([`super::tables::surviving_copy`]), a seam's edges
/// and points (`zip`), a vertex-vertex record's point
/// (`ops::PointOwners`) — because the result arena is A's clone and the
/// lump and the containment fallback cut only B's copies. A class of
/// one-carrier pairs lists this side's records first
/// (`ops::GluedClasses`).
pub(crate) const FIRST_WRITTEN: Operand = Operand::A;

/// A pair's two sides as `(first-written, other)` ([`FIRST_WRITTEN`]):
/// given `side`'s `x` and the other operand's `y`.
pub(crate) fn written_first<X: Copy>((side, x): (Operand, X), y: X) -> (X, X) {
    if side == FIRST_WRITTEN {
        (x, y)
    } else {
        (y, x)
    }
}

/// **Whether `face`'s record is also worn by a face of `body` outside
/// `decided`**, the faces the verdicts leave on one record: the census
/// [`kept_of`] reads on each side. Keys only.
fn worn_outside<T: geom_core::Real>(
    body: &Body<T>,
    face: FaceKey,
    decided: &BTreeSet<FaceKey>,
) -> bool {
    let Some(record) = body.get_face(face).map(|f| f.surface) else {
        return false;
    };
    body.faces()
        .any(|(f, g)| g.surface == record && f != face && !decided.contains(&f))
}

/// **Which side a glue's verdict is read against** ([`GlueCensus`]):
/// the side whose record alone is also worn by faces outside those the
/// verdicts leave on one record, else `first`, the first-written side.
/// `worn` is [`worn_outside`] per side. A census of keys: it proposes
/// the faces the verdict is read over and keeps no record; the class
/// reading keeps the first listed record that holds
/// ([`crate::one_record::mint`]).
fn kept_of<S: Copy>(worn: &[(S, bool)], first: S) -> S {
    let mut outside = worn.iter().filter(|&&(_, w)| w);
    match (outside.next(), outside.next()) {
        (Some(&(side, _)), None) => side,
        _ => first,
    }
}

/// **What a one-carrier glue of `fa` on `a` and `fb` on `b` is read
/// over**, a census of keys (`[coincidence.door]`; this crate's README
/// `[topo.one-record.boolean]`): a side to read against — the one whose
/// record alone is also worn by a face of its operand outside `decided`,
/// each operand's faces in a pair this glue leaves on one record, else
/// [`FIRST_WRITTEN`]'s ([`kept_of`]) — and the faces
/// of the other side: its decided face and that face's closure under
/// same-record adjacency ([`crate::one_record::moved_closure`]). The
/// verdict is read over the two decided faces and every such face
/// ([`super::carrier_pair::glue_extent`]). It proposes the pair; which
/// record the faces end on is the class reading's
/// (`[topo.one-record.kept]`).
#[derive(Clone, Debug)]
pub(super) struct GlueCensus {
    /// The side read against.
    pub(super) kept: Operand,
    /// The other side's faces the verdict is read over, in its keys.
    pub(super) moved: BTreeSet<FaceKey>,
}

/// Each operand's faces in a pair the glue leaves on one record: A's,
/// then B's.
pub(super) type Decided = [BTreeSet<FaceKey>; 2];

impl GlueCensus {
    /// The census of `fa` on `a` and `fb` on `b`, `kept` where the
    /// deciding reading took it already.
    ///
    /// # Panics
    ///
    /// Where a face's loop does not walk ([`crate::one_record::moved_closure`]).
    pub(super) fn of<T: geom_core::Real>(
        (a, fa): (&Body<T>, FaceKey),
        (b, fb): (&Body<T>, FaceKey),
        decided: &Decided,
        kept: Option<Operand>,
    ) -> Self {
        let kept = kept.unwrap_or_else(|| {
            kept_of(
                &[
                    (Operand::A, worn_outside(a, fa, &decided[0])),
                    (Operand::B, worn_outside(b, fb, &decided[1])),
                ],
                FIRST_WRITTEN,
            )
        });
        let moved = match kept {
            Operand::A => crate::one_record::moved_closure(b, &[fb]),
            Operand::B => crate::one_record::moved_closure(a, &[fa]),
        };
        Self { kept, moved }
    }

    /// The side whose faces move.
    pub(super) fn moving(&self) -> Operand {
        match self.kept {
            Operand::A => Operand::B,
            Operand::B => Operand::A,
        }
    }

    /// The moving side's decided face, of `fa` and `fb`.
    fn decided_face(&self, (fa, fb): (FaceKey, FaceKey)) -> FaceKey {
        match self.kept {
            Operand::A => fb,
            Operand::B => fa,
        }
    }
}

/// `decls` with every undeclared pair the operation decides one carrier
/// added under its class, in A's face order and B's within each. `decls`
/// itself comes back where none is added, and an owned copy where one
/// is.
///
/// **Where a coaxial circle is glued.** A glued circle answers its pair
/// without the pair's section, and its one-sided cover vouches for every
/// edge of either face. So the door leaves the circle unglued, and the
/// pair is met as main meets it, where either of these holds (a cover,
/// a core or a radius that does not read counts as holding):
///
/// - **The crossing clause.** An edge of either operand stands within
///   reach of the circle and is neither a rim riding the circle
///   ([`crate::rim_wedge::rides`]), other than a seam of the glued
///   carrier lying on it, nor an edge whose every face the
///   circle does not cut (a face on the glued face's carrier, or one
///   ending on the circle, with a boundary edge riding it). The reach is
///   one parting radius `ρ` ([`geom_brep::CoaxialTangent::parting`], the
///   radius the carriers part at across the circle, read from above), or
///   the second-order strip `2√(2ρm) + m` (`m` twice the band's
///   escalation threshold, as the point-touch door's disc) or the sweep's
///   pad where either is wider. The edge's distance is its cover's lower
///   bound against the circle. Within the strip the two carriers stand
///   within the band of one another, and a face cutting the glued face's
///   trim there leaves a touch the census cannot confirm. Between the
///   strip and `ρ` the crossing layer still faults at ε 1e-12
///   (`work/tang/a-glued-circle-with-an-edge-a-strip-beyond-it-escalates-mapped-source-at-1e-12.md`),
///   so the reach is scale-relative, not ε-relative: it gives up only the
///   builds whose cut stands within `ρ` of the circle, which main refuses.
/// - **The torus clause.** A torus face of the pair has an edge of the
///   other operand that is not a circle within the face's reach of its
///   core, padded. The strip does not subsume it: it reads the whole
///   tube, where the line × torus root door misses silently within the
///   band (`work/germ/the-line-torus-door-misses-silently-within-the-band.md`)
///   and the crossing layer faults on an ellipse
///   (`work/tang/an-elliptic-edge-beside-a-glued-torus-circle-refuses-as-a-classification-invariant.md`).
///   It assumes every circle edge is met by the circle × torus doors,
///   which read a circle within the band of a torus to a typed answer;
///   that is measured, not argued
///   (`work/tang/the-torus-clause-exempts-every-circle-edge-unargued.md`).
///
/// A fold step's given verdicts come back as given, save a given circle
/// the guard holds at the step, which is dropped: the accumulation can
/// hold an earlier member's edge that the judgement giving the circle
/// never read.
///
/// # Errors
///
/// The tangent witness lane's own refusal of a pair ([`distinct`]).
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the glue door's box sweep, the
// amendment's funnel shape
pub(crate) fn decided_glue<'d, T: Decide + Bounds + crate::props::AtRestPolicy>(
    a: &Indexed<'_, T>,
    b: &Indexed<'_, T>,
    decls: &'d Glue<T>,
    band: Band,
) -> Result<Cow<'d, Glue<T>>, BooleanError> {
    let (a_held, b_held) = (a, b);
    let (a, b) = (a.body(), b.body());
    let declared = |fa, fb| decls.pairs.iter().any(|d| d.a == fa && d.b == fb);
    // Each pair is read over its two faces first: which pairs are one
    // carrier is what says which faces the glue decides.
    // Each pair's slot, in enumeration order: a tangency or nothing now,
    // a one-carrier pair once its census is read.
    let mut found: Vec<Option<GluedPair<T>>> = Vec::new();
    let mut ones = Vec::new();
    // The circle guard, both clauses (doc above).
    let pad = boxes::sweep_pad(band);
    let riding = |curve: &geom_brep::EdgeCurve<T>, rim: crate::rim_wedge::Rim<T>| {
        crate::rim_wedge::rides(curve, rim, band) == Ok(true)
    };
    // A face the circle does not cut: on the glued face's carrier, or
    // ending on the circle (a boundary edge riding it).
    let uncut = |body: &Body<T>, face: FaceKey, glued: FaceKey, rim| {
        face == glued
            || matches!(
                carrier_pair_decided(body, face, body, glued, band),
                Ok(Ok(PairVerdict::One(_)))
            )
            || crate::rim_wedge::face_boundary_arcs(body, face)
                .into_iter()
                .any(|(_, curve)| riding(curve, rim))
    };
    let own = |body: &Body<T>, e, glued: FaceKey, rim| {
        body.edge(e).is_some_and(|edge| {
            let record = edge.record();
            let faces = [record.he_plus, record.he_minus].map(|h| body.face_of_half_edge(h));
            let on_glued_carrier = faces.iter().all(|face| {
                face.is_some_and(|face| {
                    face == glued
                        || matches!(
                            carrier_pair_decided(body, face, body, glued, band),
                            Ok(Ok(PairVerdict::One(_)))
                        )
                })
            });
            let rides = edge
                .certified()
                .map(|curve| crate::rim_wedge::rides(curve, rim, band));
            match rides {
                // A rim the circle runs along is the faces' own, save a
                // seam of the glued carrier lying on the circle: it
                // parts the glued face along the circle itself, where the
                // parting is unbuilt
                // (`work/tang/a-torus-parallel-edge-on-a-coaxial-touch-circle-refuses-its-parting.md`).
                Some(Ok(true)) => !on_glued_carrier,
                // Off the circle: the faces' own where the circle cuts
                // none of them.
                Some(Ok(false)) => faces
                    .iter()
                    .all(|face| face.is_some_and(|face| uncut(body, face, glued, rim))),
                // Whether it rides is undecided in band, or the edge has
                // no curve: not the faces' own.
                Some(Err(_)) | None => false,
            }
        })
    };
    let reach = |parting: Option<T>| match parting.map(certified_hi) {
        Some(rho) if rho.is_finite() && rho >= 0.0 => {
            super::second_order_strip(rho, band).max(pad).max(rho)
        }
        _ => f64::INFINITY,
    };
    let crossed = |fa: FaceKey, fb: FaceKey, rim: crate::rim_wedge::Rim<T>, reach: f64| {
        let circle = rim.around();
        [(a, fa), (b, fb)].into_iter().any(|(body, glued)| {
            body.edges().any(|(e, _)| {
                // cover-reader: refuses — an edge's distance from a glued coaxial circle (against the sweep's pad), and from a torus face's core (against the face's reach), decides whether the glue door glues the circle: a looser edge cover reads it nearer and leaves the circle unglued
                crate::cover::edge_cover(body, e).ok().is_none_or(|cover| {
                    !cover
                        .nearest_about(&circle)
                        .ends()
                        .is_some_and(|x| x.lo() > reach)
                }) && !own(body, e, glued, rim)
            })
        })
    };
    let curve_beside_a_torus = |fa: FaceKey, fb: FaceKey| {
        [(a, fa, b), (b, fb, a)]
            .into_iter()
            .any(|(body, face, other)| {
                body.proven_face(face).expect_described().kind() == geom::SurfaceKind::Torus && {
                    // cover-reader: refuses — the torus face's reach from its core, against which the distance of an edge that is not a circle decides whether the glue door glues a coaxial circle: a looser face cover reaches farther and keeps the pair's section refusal
                    let torus = crate::cover::face_cover(body, face, band).ok();
                    let core = torus.as_ref().and_then(|cover| {
                        cover
                            .about()
                            .into_iter()
                            .find(|site| matches!(site, geom::cover::Around::Circle(_)))
                    });
                    match torus.as_ref().zip(core) {
                        Some((torus, core)) => {
                            let reach = certified_hi(torus.farthest_about(&core)) + pad;
                            other.edges().any(|(e, _)| {
                                // cover-reader: refuses — an edge's distance from a glued coaxial circle (against the sweep's pad), and from a torus face's core (against the face's reach), decides whether the glue door glues the circle: a looser edge cover reads it nearer and leaves the circle unglued
                                !crate::census::edge_is_circle(other, e)
                                    && crate::cover::edge_cover(other, e).ok().is_none_or(|edge| {
                                        !edge
                                            .nearest_about(&core)
                                            .ends()
                                            .is_some_and(|x| x.lo() > reach)
                                    })
                            })
                        }
                        None => true,
                    }
                }
            })
    };
    // A coaxial circle glued on its faces is unglued where an edge of
    // either operand crosses it within the carriers' parting reach, or
    // runs beside a torus: one guard, on the circle and parting the
    // deciding reading took.
    let circle_unglued = |fa: FaceKey, fb: FaceKey, curve, parting| match curve {
        Some(crate::rim_wedge::Locus::Rim(rim)) => {
            crossed(fa, fb, rim, reach(parting)) || curve_beside_a_torus(fa, fb)
        }
        _ => false,
    };
    let unglued = |fa: FaceKey, fb: FaceKey, glue: &super::DistinctGlue<T>| match glue {
        super::DistinctGlue::Tangent(t) => circle_unglued(fa, fb, t.curve, t.parting),
        super::DistinctGlue::Junction(_) => false,
    };
    // A fold step's given circle is read under the same guard against
    // its own faces: the accumulation may hold an earlier member's edge
    // the judgement that gave the circle never saw.
    if decls.verdicts == super::Verdicts::Given {
        let guarded = |d: &GluedPair<T>| match d.given() {
            Some(super::GivenDecision::Tangent { locus, parting, .. }) => {
                circle_unglued(d.a, d.b, locus, parting)
            }
            _ => false,
        };
        if !decls.pairs.iter().any(&guarded) {
            return Ok(Cow::Borrowed(decls));
        }
        let mut kept = decls.clone();
        kept.pairs.retain(|d| !guarded(d));
        return Ok(Cow::Owned(kept));
    }
    for (place, (fa, fb)) in overlapping_pairs(GLUE_PAIRS, a_held, b_held, |_| true) {
        if declared(fa, fb) {
            continue;
        }
        read_candidate(GLUE_PAIRS, place, || {
            // `none` where the pair holds no tangency either.
            let mut tangent = |none| -> Result<CandidateRead, BooleanError> {
                let (read, glue) = distinct(a, fa, b, fb, band)?;
                let glue = glue.filter(|glue| !unglued(fa, fb, glue));
                // Two carriers that touch say nothing of whether the two faces
                // meet either. Shown apart, the pair is glued to nothing and
                // keeps no fact, unlike two faces on one carrier: a touch says
                // of no edge that it lies on the other's carrier, and the edge's
                // own reading does.
                let along = glue.as_ref().and_then(super::DistinctGlue::stretch);
                let stand = along.map(|(locus, stretch)| {
                    stand_along((a, fa), (b, fb), &locus.curve(), stretch, band)
                });
                let glue = glue.filter(|_| stand != Some(Stand::Parted));
                found.extend(glue.map(|glue| Some(GluedPair::distinct(fa, fb, glue))));
                Ok(match stand {
                    Some(Stand::Parted) => CandidateRead::Clear,
                    Some(Stand::Unread) => CandidateRead::Unread,
                    Some(Stand::Meet) | None if read == CandidateRead::Clear => none,
                    Some(Stand::Meet) | None => read,
                })
            };
            let read = match carrier_pair_decided(a, fa, b, fb, band) {
                // One carrier says nothing of whether the two faces meet, and
                // two boxes that meet do not either, so that is asked.
                Ok(Ok(PairVerdict::One(verdict))) => match stand((a, fa), (b, fb), band) {
                    // Clear, though it leaves the fact that the two are on
                    // one carrier: the gate and the crossing layer ask for
                    // that only of a pair whose boxes meet, so a run whose
                    // boxes pass this one by never misses it (F71).
                    Stand::Parted => {
                        found.push(Some(GluedPair::parted(fa, fb, verdict)));
                        Ok(CandidateRead::Clear)
                    }
                    stand => {
                        ones.push((found.len(), fa, fb, verdict));
                        found.push(None);
                        Ok(match stand {
                            Stand::Meet => CandidateRead::Stands,
                            _ => CandidateRead::Unread,
                        })
                    }
                },
                Ok(Ok(PairVerdict::Apart(_) | PairVerdict::TwoKinds))
                | Err(PairUnread::OutsideInventory) => tangent(CandidateRead::Clear),
                // Two spline faces not decided one are met like a kind the
                // ladder does not describe. Neither reading says they part, so
                // the pair is clear of nothing.
                Ok(Ok(PairVerdict::NoOneRecord(_) | PairVerdict::NetsUndecided(_))) => {
                    tangent(CandidateRead::Unread)
                }
                // In band, or unread: left to the stage that meets the pair
                // (module doc).
                Ok(Err(_)) | Err(PairUnread::Extent(_)) => Ok(CandidateRead::Unread),
            };
            match read {
                Ok(read) => (read, Ok(())),
                Err(refused) => (CandidateRead::Unread, Err(refused)),
            }
        })?;
    }
    // A one-carrier pair's verdict is the one read over every face it
    // moves, under the census of the pairs this glue leaves on one record:
    // read again over those that survive until none drops.
    // The pair's own reading where its census moves the decided face
    // alone; read again over the decided faces and the closure where it
    // moves more. Apart, in band or Distinct: left to the stage that meets
    // the pair (module doc).
    let verdict = |census: &GlueCensus, (fa, fb), first: &super::SameCarrier<T>| {
        if census.moved.len() == 1 && census.moved.contains(&census.decided_face((fa, fb))) {
            Some(first.clone())
        } else {
            match super::carrier_pair::carrier_pair_decided_over(
                a,
                fa,
                b,
                fb,
                (census.moving().of_pair(), &census.moved),
                band,
            ) {
                Ok(Ok(read)) => read.one(),
                _ => None,
            }
        }
    };
    let declared_faces = decls.one_carrier_faces();
    let mut live = ones;
    let glued = loop {
        let mut decided = declared_faces.clone();
        for &(_, fa, fb, ..) in &live {
            decided[0].insert(fa);
            decided[1].insert(fb);
        }
        let read: Vec<_> = live
            .into_iter()
            .map(|(slot, fa, fb, first)| {
                let census = GlueCensus::of((a, fa), (b, fb), &decided, None);
                let verdict = verdict(&census, (fa, fb), &first);
                ((slot, fa, fb, first), census.kept, verdict)
            })
            .collect();
        if read.iter().all(|(_, _, verdict)| verdict.is_some()) {
            break read;
        }
        live = read
            .into_iter()
            .filter(|(_, _, verdict)| verdict.is_some())
            .map(|(pair, ..)| pair)
            .collect();
    };
    for ((slot, fa, fb, ..), kept, verdict) in glued {
        found[slot] = verdict.map(|read| GluedPair::one_carrier(fa, fb, read, kept));
    }
    let found: Vec<GluedPair<T>> = found.into_iter().flatten().collect();
    if found.is_empty() {
        return Ok(Cow::Borrowed(decls));
    }
    let mut out = decls.clone();
    out.pairs.extend(found);
    Ok(Cow::Owned(out))
}

/// **What the glue door glues of `fa` and `fb` on distinct carriers**
/// ([`verify_distinct`]), asked only of a pair it has a locus for: a
/// plane and a cylinder or two cylinders, tangent along a line the
/// witness lane certifies (`Tangent`), a
/// coaxial pair tangent along the circle its pose reading certifies
/// (`Tangent`, [`geom_brep::coaxial_tangent_kinds`]), or two faces that
/// both end on one circle. The second is a `Junction`
/// where the routing reads the π seam with the faces leaving on opposite
/// sides and each operand's own rim edge is convex: the rim's identity
/// and its wedge, the smooth seam the zip builds, with no touch claimed
/// along it. A rim that is not one is read as before: the table along
/// its turn, and the routing after a touch, a π seam whose operands'
/// edges are not both convex gluing as `Tangent`.
///
/// A verdict that the pair is not tangent, a pair outside the lane and a
/// junction the routing places outside what the zip builds are no glue
/// (`None`). A refusal no reading of the pair settles (an in-band
/// margin, an undecidable rim identity, a rim that is not one wedge, an
/// unreadable face) is the operation's: a pair the lane has a locus for
/// never reaches a later stage unglued on a reading the door could not
/// take (C8). One is narrower. A coaxial reading is of two whole carriers,
/// so in band it refuses only where both faces come to the circle they
/// would touch along (`super::coaxial_circle_typed`). Where one is proved
/// clear of it, whether the carriers touch there is no question of the two
/// faces, there is nothing for the door to glue, and the pair is met by
/// its section.
///
/// Beside the glue, whether the pair stands ([`read_candidate`]): one with
/// a glue does, and so does a junction the routing places outside what
/// the zip builds, whose two faces do meet along a rim. A tangency along a
/// line or a coaxial circle is the two carriers': whether the faces meet
/// there is asked next ([`stand_along`]).
///
/// # Errors
///
/// That refusal, typed.
///
/// # Panics
///
/// Where `fa` or `fb`, faces the glue door enumerated, does not resolve.
fn distinct<T: Decide + crate::props::AtRestPolicy>(
    a: &Body<T>,
    fa: FaceKey,
    b: &Body<T>,
    fb: FaceKey,
    band: Band,
) -> Result<(CandidateRead, Option<super::DistinctGlue<T>>), BooleanError> {
    let kind = |body: &Body<T>, f| body.proven_face(f).expect_described().kind();
    let read = DeclarationRead::Moot;
    let kinds = (kind(a, fa), kind(b, fb));
    if !ruled(kinds)
        && !geom_brep::coaxial_tangent_kinds(kinds.0, kinds.1)
        && !crate::rim_wedge::rim_exists(a, fa, b, fb, band)
            .map_err(|why| BooleanError::with_read(why, Some(read)))?
    {
        return Ok((CandidateRead::Clear, None));
    }
    match verify_distinct(a, fa, b, fb, read, band) {
        Ok(glue) => Ok((CandidateRead::Stands, Some(glue))),
        Err(TangencyFailure::Refused(e)) => Err(e),
        Err(TangencyFailure::Unrouted) => Ok((CandidateRead::Stands, None)),
        Err(TangencyFailure::NotTangent) => Ok((CandidateRead::Clear, None)),
        // Nobody says that the pair touches along no curve: no reading of its
        // kinds is built in this pose, or the one that is did not decide.
        Err(TangencyFailure::Unsupported) => Ok((CandidateRead::Unread, None)),
    }
}

/// Whether two carriers' kinds are the witness lane's line pairs
/// ([`geom_brep::tangent_locus_kinds`]) and the Boolean's own: a pair it
/// has no arm for ([`super::reduce::boolean_arm_exists`]) is glued nothing
/// here and refused at its operand gate.
pub(super) fn ruled((a, b): (geom::SurfaceKind, geom::SurfaceKind)) -> bool {
    match geom_brep::tangent_locus_kinds(a, b) {
        geom_brep::LocusKinds::ClosedForm => super::reduce::boolean_arm_exists(a, b),
        geom_brep::LocusKinds::NoLine | geom_brep::LocusKinds::Unread(_) => false,
    }
}

/// **The cross pairs whose face boxes overlap**, each face's carrier one
/// `keep` admits (a pending one is admitted by none), in `a`'s face order
/// and `b`'s within each, read off the trees the operands hold: the
/// candidates of the caller's search `site`, each to be read through
/// [`read_candidate`] under the place it is given here.
pub(super) fn overlapping_pairs<T: geom_brep::ScalarLanes>(
    site: SearchSite,
    a: &Indexed<'_, T>,
    b: &Indexed<'_, T>,
    keep: impl Fn(&geom::Surface<T>) -> bool,
) -> Vec<OfferedPair> {
    let kept = |body: &Body<T>, f| body.proven_face(f).surface().is_ok_and(&keep);
    // A loose box only adds pairs the carrier ladder reads and leaves apart.
    a.boxes()
        .faces()
        .meeting_pairs(site, b.boxes().faces(), |fa, fb| kept(a, fa) && kept(b, fb))
}

/// [`decided_glue`]'s face pairs.
const GLUE_PAIRS: SearchSite = SearchSite::new(
    "bool_glue_pairs",
    "the face pairs whose boxes meet, read for glue",
);
/// [`section_door`]'s face pairs the section reads.
const SECTION_PAIRS: SearchSite = SearchSite::new(
    "bool_section_pairs",
    "the face pairs whose boxes meet, read for their sections",
);

/// **The section door**: the operation's section table
/// ([`super::section_table::SectionTable`]), read over every cross pair
/// of faces whose boxes overlap and whose kinds the section value builds
/// ([`geom_brep::pair_section::builds`]): by classification, or a
/// spline wall and a partner with an implicit residual, held unread
/// ([`geom_brep::SplineImplicitPose::of`]), at the operation's band,
/// every pair that `geom_brep::reads_its_own_region` (every one traced in
/// ℝ³ but the cone pairs and a plane and a cylinder of either kind) over
/// the region its own faces can share (C3, [`pair_domains`]), the other
/// traced pairs over the operation's region, and every other pair over
/// none,
/// and the coincidences the join reads,
/// per face pair of the two operands: each coincidence decided `Zero`
/// that the pair's section stands on one row, read from the table, at
/// the coincidence's own site. A sphere's centre on a cylinder's or a
/// torus's axis, and a cylinder or a torus coaxial with a torus, are one
/// row each; two cylinders at their bisector pose are two, the radii
/// decided equal and the axes decided meeting, the classification its
/// listed nodes stand on. The rows in A's face order and B's within
/// each, none where the operation's verdicts are given; the table is
/// built either way, carrying through `lane`.
///
/// The pairs come from the trees the operands hold
/// ([`crate::face_boxes::Indexed::boxes`]), and the region from their
/// hulls' extents. The door reads no face that meets none, except to make
/// the boxes of an operand that holds none yet, which reads every face of
/// it once for all the operation's searches.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the glue door's box sweep, the
// amendment's funnel shape
pub(crate) fn section_door<T: crate::props::AtRestPolicy + Bounds>(
    a: &Indexed<'_, T>,
    b: &Indexed<'_, T>,
    decls: &Glue<T>,
    lane: Option<T::SsiLane>,
    band: Band,
) -> (SectionTable<T>, Vec<crate::Coincidence>) {
    let recorded = decls.verdicts != super::Verdicts::Given;
    // Every face read here is one this door enumerated from its body.
    let surface = |body: &Body<T>, f| {
        let face = body.proven_face(f);
        (face.record().surface, face.expect_described().clone())
    };
    let row = |(fa, fb), relation, site, margin| crate::Coincidence {
        cells: [
            crate::RowCell::face(Operand::A, fa),
            crate::RowCell::face(Operand::B, fb),
        ],
        more: [None; 3],
        relation,
        site,
        margin,
        discharge: crate::Discharge::of(margin),
    };
    // The operation's region (C5). A surface pair that reads its own
    // (`geom_brep::reads_its_own_region`) is read over where its own faces' covers meet
    // ([`pair_domains`]); another traced pair over this one, and any other
    // over none.
    let region = a.boxes().region(b.boxes(), band);
    let mut table = SectionTable::reader(lane, region, band);
    let mut rows = Vec::new();
    let pairs = sectioned(a, b);
    let domains = pair_domains(
        a,
        b,
        &pairs
            .iter()
            .map(|&(_, pair)| pair)
            .filter(|&(fa, fb)| {
                geom_brep::reads_its_own_region(surface(a, fa).1.kind(), surface(b, fb).1.kind())
            })
            .collect::<Vec<_>>(),
        boxes::sweep_pad_width(band),
    );
    for (place, (fa, fb)) in pairs {
        let ((ka, sa), (kb, sb)) = (surface(a, fa), surface(b, fb));
        if geom_brep::SplineImplicitPose::of(&sa, &sb).is_some() {
            table.hold((ka, &sa), (kb, &sb));
            continue;
        }
        // A traced pair the door built no region for is read over the
        // operation's; any other reads none.
        let domain = domains.get(&(ka, kb)).cloned().unwrap_or_else(|| {
            if geom_brep::pair_section::traced_in_r3(sa.kind(), sb.kind()) {
                PairRegion::Operation
            } else {
                PairRegion::Unread
            }
        });
        let domain = if review_probe_operation(sa.kind(), sb.kind()) {
            PairRegion::Operation
        } else {
            domain
        };
        // The door asks a pair for its coincidences, and one with none is
        // clear. Its section stays in the table, which no stage walks: a
        // stage that asks for the pair is handed the section with the
        // decisions it stands on ([`super::section_table`]), and a pair
        // the boxes passed by is one no stage asks for.
        read_candidate(SECTION_PAIRS, place, || {
            let before = rows.len();
            // A refusal adds no row: where the faces meet, a later reading
            // of the pair refuses
            // (`honeone/coaxiality-of-two-revolution-carriers-is-tested-five-ways`).
            let section = table.read((ka, &sa), (kb, &sb), domain);
            if let Some(Err(why)) = section {
                return (super::section_table::sectionless(why), ());
            }
            if let Some(Ok(section)) = section
                && recorded
            {
                for (decided, margin) in section.coincidences() {
                    if let Some((relation, site)) = coincidence_site(decided) {
                        rows.push(row((fa, fb), relation, site, margin));
                    }
                }
            }
            let read = if rows.len() == before {
                CandidateRead::Clear
            } else {
                CandidateRead::Stands
            };
            (read, ())
        });
    }
    (table.finish(), rows)
}

/// Review probe only (PR 12050's review): whether mode 1 puts a traced
/// pair of kinds `ka` and `kb`, plane × cone aside, on the operation's
/// region, as main read it.
pub(super) fn review_probe_operation(ka: geom::SurfaceKind, kb: geom::SurfaceKind) -> bool {
    use geom::SurfaceKind as K;
    geom_brep::pair_section::REVIEW_PROBE_MODE.load(core::sync::atomic::Ordering::Relaxed) == 1
        && geom_brep::pair_section::traced_in_r3(ka, kb)
        && !matches!((ka, kb), (K::Plane, K::Cone) | (K::Cone, K::Plane))
}

/// **The region each surface pair's own faces can share** (C3): for
/// every surface pair, A's then B's, among the face `pairs` the door
/// hands it (those that [`geom_brep::reads_its_own_region`]), the hull over those face pairs of where their covers
/// meet ([`crate::cover::covers_meet`]), met with where the two operands'
/// covers meet, each the hull of its faces' (which holds every face
/// pair's meet, so the meet narrows no region and only the readings of
/// it), and widened by `tolerance`, the band a section point of two faces
/// is read within ([`geom::cover::Cover::within`], as
/// [`crate::cover::meet_within`] widens its ball). Held as a cover, so a
/// cone reads it as a window along its axis from its apex, and a
/// frustum's apex, which no face of the pair reaches, stands that
/// window's near end off.
///
/// A pair one of whose face pairs has a cover on neither side, which no
/// hull holds, is read over the operation's region instead
/// ([`PairRegion::Operation`]).
fn pair_domains<T: geom_brep::ScalarLanes>(
    a: &Indexed<'_, T>,
    b: &Indexed<'_, T>,
    pairs: &[(FaceKey, FaceKey)],
    tolerance: geom_core::BandWidth,
) -> std::collections::BTreeMap<(SurfaceKey, SurfaceKey), PairRegion<T>> {
    if pairs.is_empty() {
        return std::collections::BTreeMap::new();
    }
    let (boxes_a, boxes_b) = (a.boxes(), b.boxes());
    let operands = boxes_a
        .covers_hull()
        .zip(boxes_b.covers_hull())
        // cover-reader: two-sided — the operands' covers meet as the bound every surface pair's own region is met with, which bounds the section's trace and levers its pose decisions on either sign: Margin::levered is x times the arm, so a longer arm leaves Zero sooner and decides nonzero sooner; a narrower region misses section points
        .and_then(|(ca, cb)| crate::cover::covers_meet(&ca, &cb));
    let key = |body: &Body<T>, f| body.proven_face(f).record().surface;
    let meets = pairs.iter().map(|&(fa, fb)| {
        (
            (key(a, fa), key(b, fb)),
            // cover-reader: two-sided — each face pair's covers meet as where the surface pair's faces can share, which bounds the section's trace and levers its pose decisions on either sign: Margin::levered is x times the arm, so a longer arm leaves Zero sooner and decides nonzero sooner; a narrower region misses section points
            crate::cover::covers_meet(boxes_a.of_face(fa).0, boxes_b.of_face(fb).0),
        )
    });
    hulls_by_key(meets)
        .into_iter()
        .map(|(k, hull)| {
            let region = hull.map_or(PairRegion::Operation, |hull| {
                let met = match operands.clone() {
                    Some(o) => hull.meet(o),
                    None => hull,
                };
                PairRegion::Own(met.within(tolerance.at::<T>()))
            });
            (k, region)
        })
        .collect()
}

/// **The hull, per key, of the regions handed under it**: `None` under a
/// key where any region handed under it is `None` (a face pair with no
/// cover on either side, which no hull holds), [`pair_domains`]' hull over
/// a surface pair's face pairs.
fn hulls_by_key<K: Ord, T: geom_core::Real>(
    regions: impl IntoIterator<Item = (K, Option<geom::cover::Cover<T>>)>,
) -> std::collections::BTreeMap<K, Option<geom::cover::Cover<T>>> {
    let mut hulls = std::collections::BTreeMap::new();
    for (k, region) in regions {
        hulls
            .entry(k)
            .and_modify(|hull: &mut Option<geom::cover::Cover<T>>| {
                *hull = hull.take().zip(region.clone()).map(|(h, m)| h.hull(m));
            })
            .or_insert(region);
    }
    hulls
}

/// **The cross pairs [`section_door`] reads**: those whose boxes overlap
/// and whose kinds the section value builds
/// ([`geom_brep::pair_section::builds`]).
fn sectioned<T: geom_brep::ScalarLanes>(
    a: &Indexed<'_, T>,
    b: &Indexed<'_, T>,
) -> Vec<OfferedPair> {
    let kind = |body: &Body<T>, f| body.proven_face(f).expect_described().kind();
    // A loose box only adds a pair read for a section its faces do not reach.
    a.boxes()
        .faces()
        .meeting_pairs(SECTION_PAIRS, b.boxes().faces(), |fa, fb| {
            geom_brep::pair_section::builds(kind(a, fa), kind(b, fb))
        })
}

/// The pairs of `a`'s and `b`'s faces that each door of a boolean reads,
/// through the door's own search: the glue door, the section door, the
/// point touches and the nodes.
#[cfg(any(test, feature = "test-support"))]
pub(super) fn doors_pairs<T: geom_brep::ScalarLanes>(
    a: &Indexed<'_, T>,
    b: &Indexed<'_, T>,
) -> [Vec<(FaceKey, FaceKey)>; 4] {
    [
        overlapping_pairs(GLUE_PAIRS, a, b, |_| true),
        sectioned(a, b),
        overlapping_pairs(super::point_touch::PAIRS, a, b, super::point_touch::on_lane),
        overlapping_pairs(super::NODE_PAIRS, a, b, super::node::holds_nodes),
    ]
    .map(|pairs| pairs.into_iter().map(|(_, pair)| pair).collect())
}

/// **The record a coincidence the section value decided is kept as**:
/// the relation it decides and its own site. A cone's apex on its
/// partner keeps none, nor does a coaxial sphere or torus through it
/// (the coaxial door's root station at the apex): it is a point of the section, a node or a touch,
/// not a relation of the two carriers. A touch carries no component
/// there (`NoCarrier::ApexTouch`); a node's arcs are carried to it, and
/// the apex, a vertex of the cone's face, is the vertex pierce's to mint
/// (`node::apex_node`), which the join's node pass leaves to it
/// (`node::mint_nodes`).
fn coincidence_site(
    decided: geom_brep::Coincident,
) -> Option<(crate::Relation, crate::DecisionSite)> {
    use crate::{DecisionSite as Site, Relation};
    use geom_brep::Coincident as C;
    Some(match decided {
        C::CylinderSphere => (Relation::OnCarrier, Site::CoaxialSphere),
        C::SphereTorus => (Relation::OnCarrier, Site::SphereOnTorusAxis),
        C::CylinderTorus => (Relation::Coaxial, Site::CoaxialCylinderTorus),
        C::TorusTorus => (Relation::Coaxial, Site::CoaxialTori),
        C::CylinderRadii => (Relation::SameRadius, Site::CrossingCylinders),
        C::CylinderAxesMeet => (Relation::AxesMeet, Site::CrossingCylinders),
        C::ConeApex | C::SphereThroughApex | C::TorusThroughApex => return None,
    })
}

/// **The face-pair rows whose faces meet**: each row deciding faces
/// `fa` of A and `fb` of B one carrier, tangent or coaxial is kept only
/// where the reduction placed a cell of `fa`'s closure on a cell of
/// `fb`'s ([`super::reduce::PendingRow`], read back to the input's
/// keys), so the two faces meet, at a point, an edge or an area. Which
/// pairs a box sweep offers depends on the frame, and whether two faces
/// meet does not. A row is kept where the faces meet whether or not the
/// decision shaped the result: two faces meeting at one corner keep
/// theirs (`honejoin/a-face-pair-row-only-where-its-decision-shaped-the-result`).
/// Rows of any other shape are kept as they are. Returns the kept rows'
/// indices in `rows`, ascending.
pub(crate) fn touched<T: geom_core::Real>(
    rows: &[crate::Coincidence],
    pending: &[super::reduce::PendingRow],
    splits: &super::Mints,
    [a, b]: [&Body<T>; 2],
) -> Vec<usize> {
    use crate::{Cell, RowCell};
    let (of_a, of_b) = (face_closures(a), face_closures(b));
    let closure = |input: Operand, face: FaceKey| {
        let of = if input == Operand::A { &of_a } else { &of_b };
        of.get(&face).map_or(&[][..], Vec::as_slice)
    };
    let landed: Vec<[RowCell; 2]> = pending
        .iter()
        .map(|row| row.cells.map(|end| super::ops::input_cell(end, splits)))
        .collect();
    rows.iter()
        .enumerate()
        .filter(|(_, row)| {
            let Some((fa, fb)) = row.face_pair() else {
                return true;
            };
            let (on_a, on_b) = (closure(Operand::A, fa), closure(Operand::B, fb));
            let on = |cell: &RowCell, input: Operand, set: &[Cell]| {
                matches!(cell, RowCell::Input { input: i, cell } if *i == input && set.contains(cell))
            };
            landed.iter().any(|[x, y]| {
                (on(x, Operand::A, on_a) && on(y, Operand::B, on_b))
                    || (on(y, Operand::A, on_a) && on(x, Operand::B, on_b))
            })
        })
        .map(|(i, _)| i)
        .collect()
}

/// Each face's closure in `body`, read once: the face, its edges and
/// its vertices, a lone one included ([`crate::live::BoundaryMember`]).
fn face_closures<T: geom_core::Real>(
    body: &Body<T>,
) -> std::collections::BTreeMap<FaceKey, Vec<crate::Cell>> {
    use crate::Cell;
    body.face_views()
        .map(|view| {
            let mut cells = vec![Cell::Face(view.key())];
            for member in view.boundary() {
                if let crate::live::BoundaryMember::Edge { edge, .. } = member {
                    let ek = edge.key();
                    cells.push(Cell::Edge(ek));
                }
                cells.push(Cell::Vertex(member.vertex()));
            }
            (view.key(), cells)
        })
        .collect()
}

#[cfg(test)]
mod face_read_rows {
    use geom::SurfaceKind::{Approx, Cone, Cylinder, Nurbs, Plane, Sphere, Torus};

    /// **A face is read wherever a pair it forms is built**: a torus, a
    /// cylinder, a sphere or a cone against a body of spline walls (with
    /// planar caps or with cone faces) is read through the march door, as
    /// a plane is, and a spline wall against a body holding any of them;
    /// against planes alone a torus forms the plane × torus pair, and
    /// against a cone the cone × torus pair; a cone against planes forms
    /// the plane × cone pair. A spline wall against a body of spline walls
    /// alone is not read: that pair's reader takes the rows and corners
    /// the two share, which this door does not hold
    /// ([`geom_brep::pair_section::builds`]). Red where only classified
    /// pairs are built.
    #[test]
    fn a_face_is_read_wherever_a_pair_it_forms_is_built() {
        let face_read = |kind, partner: &[geom::SurfaceKind]| {
            let built = |&k| geom_brep::pair_section::builds(kind, k);
            partner.iter().any(built)
        };
        for kind in [Torus, Cylinder, Sphere, Cone, Plane] {
            for partner in [&[Nurbs, Plane][..], &[Approx], &[Nurbs, Cone]] {
                assert!(face_read(kind, partner), "{kind:?} against {partner:?}");
            }
            assert!(
                face_read(Nurbs, &[Nurbs, kind]),
                "a spline wall against {kind:?}"
            );
        }
        assert!(face_read(Torus, &[Plane]));
        assert!(face_read(Cone, &[Plane]));
        assert!(face_read(Torus, &[Cone, Plane]));
        assert!(face_read(Cone, &[Torus]));
        assert!(!face_read(Nurbs, &[Nurbs, Approx]));
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod region_rows {
    use core::f64::consts::FRAC_PI_2;

    use geom_core::{Band, Point3, Tol};

    use crate::face_boxes::Indexed;
    use crate::test_support_fixtures::brick;

    /// **The operation's region is where the operands' covers meet,
    /// within the band**: two unit-high bricks overlapping in `[0.5, 1]`
    /// along `x` read the ball about the overlap's centre, out to its
    /// half-diagonal widened by the sweep's pad, which holds the overlap
    /// and is far short of either brick's own ball; bricks apart read
    /// none. Red where one operand's hull stands in for the meet.
    #[test]
    fn the_region_is_the_ball_about_the_operands_box_overlap() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let plane = geom::Surface::<f64>::Plane {
            frame: geom::Frame::new(
                Point3::origin(),
                geom_core::Vec3::unit_z(),
                geom_core::Vec3::unit_x(),
            ),
        };
        let region = |b: &crate::body::Body<f64>| {
            let a = brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
            let (table, _) = super::section_door(
                &Indexed::fresh(&a, band),
                &Indexed::fresh(b, band),
                &super::Glue::none(),
                None,
                band,
            );
            table.region_for(plane.kind(), plane.kind())
        };
        let got = region(&brick::<f64>((0.5, 3.0), (0.0, 1.0), (0.0, 1.0), tol))
            .expect("the boxes overlap");
        // The meet of the two hulls is the overlap `[0.5, 1] × [0, 1]²`.
        let pad = crate::boxes::sweep_pad(band);
        let centre = Point3::new(0.75, 0.5, 0.5);
        assert!((got.center() - centre).norm() < 1e-12, "{got:?}");
        let radius = (0.25f64.powi(2) + 2.0 * 0.5f64.powi(2)).sqrt() + pad;
        assert!(
            (got.radius() - radius).abs() < 1e-12,
            "{got:?} against the overlap's half-diagonal within the band, {radius}"
        );
        let far = brick::<f64>((5.0, 6.0), (0.0, 1.0), (0.0, 1.0), tol);
        assert!(region(&far).is_none(), "apart: no region");
    }

    /// **A surface pair's region is the hull over every one of its face
    /// pairs' meets** (C3, `pair_domains`), and a face pair with no cover
    /// on either side leaves its surface pair none: two face pairs on one
    /// surface pair, their meets the pieces `[0, 1]` and `[2, 3]` of the
    /// `z` axis, hold `[0, 3]` along it; a surface pair with a coverless
    /// face pair after a covered one holds none. No Boolean pose shows the
    /// hull (two cone faces on one cone against a plane face near its
    /// apex need rims within the band of it, which the profile gate
    /// refuses), so the row reads the hull itself. Red where a surface
    /// pair keeps its first face pair's meet.
    #[test]
    fn a_surface_pairs_region_is_the_hull_over_every_face_pairs_meet() {
        let piece = |lo: f64, hi: f64| {
            geom::cover::Cover::segment(Point3::new(0.0, 0.0, lo), Point3::new(0.0, 0.0, hi))
        };
        let hulls = super::hulls_by_key([
            (0, piece(0.0, 1.0)),
            (1, piece(5.0, 6.0)),
            (0, piece(2.0, 3.0)),
            (1, None),
            (1, piece(7.0, 8.0)),
        ]);
        let two = hulls[&0].as_ref().expect("both face pairs covered");
        let (lo, hi) = two.range_along(Point3::origin(), geom_core::Vec3::unit_z());
        assert!(
            lo.abs() < 1e-12 && (hi - 3.0).abs() < 1e-12,
            "the hull of both meets along the axis, [{lo}, {hi}], against [0, 3]"
        );
        assert!(
            hulls[&1].is_none(),
            "a coverless face pair: {:?}",
            hulls[&1]
        );
    }

    /// **A surface pair is read over where its own faces' covers meet,
    /// within the band, held as a cover** (C3, `[ev]` PR 10628): a
    /// frustum of the cone of half-angle π/4 about `z`, its apex at
    /// `z = −0.3` and its band over `z ∈ [0.25, 1]`, against a box whose
    /// `x = 0` face is a plane through the axis and so through the apex.
    /// The operation's region holds the apex; the plane × cone pair's
    /// own region is the cone band's cover met with the box face's,
    /// widened by the sweep's pad, and the cone reads it as the window
    /// `[0.55 − pad, 1.3 + pad]` along its axis from the apex. So the held
    /// section is the line pair through the apex cut to that window, two
    /// generators each cut to it, and no node at the apex no face reaches.
    /// Both member orders. Red against a table that reads the pair over
    /// the operation's region (a ball: a node at the apex, four rays),
    /// against a region not widened by the band (the window's ends move
    /// in by the pad), against an apex held where the ball holds it and
    /// the cover stands clear (a node), and against generators cut by the
    /// ball alone (their ends run past the window).
    #[test]
    fn a_pair_is_read_over_where_its_faces_meet_within_the_band() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let pad = crate::boxes::sweep_pad(band);
        let (frustum, cone_face) =
            crate::test_support_fixtures::seamless_cone_band_on((-0.3, 1.0), 0.25, 1.0, tol);
        let boxed = brick::<f64>((0.0, 3.0), (-3.0, 3.0), (-3.0, 3.0), tol);
        let apex = Point3::new(0.0, 0.0, -0.3);
        let plane_face = boxed
            .faces()
            .map(|(f, _)| f)
            .find(|&f| {
                matches!(boxed.proven_face(f).expect_described(), geom::Surface::Plane { frame }
                    if frame.axis().x.abs() > 0.5 && frame.origin().x.abs() < 1e-12)
            })
            .expect("the box's x = 0 face");
        for frustum_first in [true, false] {
            let what = format!("frustum first {frustum_first}");
            let (a, b) = if frustum_first {
                (&frustum, &boxed)
            } else {
                (&boxed, &frustum)
            };
            let (table, _) = super::section_door(
                &Indexed::fresh(a, band),
                &Indexed::fresh(b, band),
                &super::Glue::none(),
                None,
                band,
            );
            let plane = boxed.proven_face(plane_face).expect_described().clone();
            let whole = table
                .region_for(plane.kind(), plane.kind())
                .expect("the operands overlap");
            assert!(
                (whole.center() - apex).norm() < whole.radius(),
                "{what}: the operation's region holds the apex, {whole:?}"
            );
            let held = if frustum_first {
                table.held((a, cone_face), (b, plane_face))
            } else {
                table.held((a, plane_face), (b, cone_face))
            };
            let Some(Ok(section)) = held else {
                panic!("{what}: the pair is held, got {held:?}");
            };
            let geom_brep::PairPose::PlaneCone(pose) = section.pose() else {
                panic!("{what}: a plane × cone pose");
            };
            let geom_brep::Reach::Region(cover) = pose.reach() else {
                panic!("{what}: read over a cover, got {:?}", pose.reach());
            };
            let (lo, hi) = cover.range_along(apex, geom_core::Vec3::unit_z());
            assert!(
                (lo - (0.55 - pad)).abs() < 1e-12 && (hi - (1.3 + pad)).abs() < 1e-12,
                "{what}: the window from the apex, [{lo}, {hi}], against [0.55, 1.3] within {pad}"
            );
            assert!(
                section.nodes().is_empty(),
                "{what}: no node at the apex no face reaches"
            );
            let listed = section.counted().expect("listed in closed form");
            assert_eq!(listed.len(), 2, "{what}: two cut generators, {listed:?}");
            for c in listed {
                let geom_brep::ClassCarrier::Span { curve, span } = &c.carrier else {
                    panic!("{what}: each a span of its generator, got {:?}", c.carrier);
                };
                // Each generator is cut to the window and reaches the
                // faces' own ends: its near end at the window's, which the
                // cut along the axis sets, and its far end past the band's
                // far rim and inside the window (the cut along the
                // generator, padded along it, sets it at `1.3 + pad·cos α`).
                let h = [span.0, span.1].map(|t| (curve.eval(t) - apex).z);
                let (near, far) = (h[0].min(h[1]), h[0].max(h[1]));
                assert!(
                    (near - lo).abs() < 1e-12 && 1.3 < far && far <= hi + 1e-12,
                    "{what}: a generator's ends at [{near}, {far}] along the axis, \
                     against the window [{lo}, {hi}] reaching [0.55, 1.3]"
                );
            }
        }
    }

    /// **Two cylinders are read over the region their own faces can
    /// share, and a plane and a cylinder over the operation's** (C3,
    /// `pair_domains`, `geom_brep::reads_its_own_region`): a drum of radius
    /// 1 and height 2 about `z`, against a drum of radius 0.4 and length 2.4
    /// about `x` at height 1.8, both turned 0.3 about `(1, 2, 3)` and moved
    /// off the axes (so no face, axis or box is aligned with the world's),
    /// in both member orders. The two walls, which cross, are held over a
    /// cover, the hull of the pair's face meets widened by the band,
    /// narrower than the operation's ball, and their pose is read across
    /// that cover's ball, as is the ball a reader outside the table reads
    /// the held pair across (`SectionTable::pair_ball`: the guard's own
    /// classifier, the sphere cut-in). The upright drum's top cap against
    /// the lying wall, which it cuts, is held over the operation's ball,
    /// and read outside the table across it. Red where the cylinder pair is
    /// handed the operation's region again, a reader outside the table
    /// reads the operation's for it, or plane × cylinder is handed its own.
    #[test]
    fn two_cylinders_are_read_over_their_own_region_and_a_plane_and_a_cylinder_over_the_operations()
    {
        use geom::SurfaceKind as K;
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let upright = crate::test_support_fixtures::seamless_drum::<f64>(1.0, 2.0, tol);
        let lying = crate::test_support_fixtures::seamless_drum::<f64>(0.4, 2.4, tol);
        let unit = |v: geom_core::Vec3<f64>| {
            geom_core::UnitVec3::new(v, geom_core::test_support::StandIn::Reading, band).unwrap()
        };
        let motion = |m: geom_core::RigidMotion<f64>| crate::Isometry::Proper(m);
        // About `x` at height 1.8, from `x = −1.2` to `1.2`.
        let laid = geom_core::RigidMotion::rotation(unit(geom_core::Vec3::unit_y()), FRAC_PI_2)
            .unwrap()
            .translated(geom_core::Vec3::new(-1.2, 0.0, 1.8))
            .unwrap();
        let lying = crate::transform::map_isometry(&lying, &motion(laid)).unwrap();
        let turn = geom_core::RigidMotion::rotation(unit(geom_core::Vec3::new(1.0, 2.0, 3.0)), 0.3)
            .unwrap()
            .translated(geom_core::Vec3::new(0.2, -0.1, 0.3))
            .unwrap();
        let [upright, lying] =
            [upright, lying].map(|b| crate::transform::map_isometry(&b, &motion(turn)).unwrap());
        for upright_first in [true, false] {
            let (a, b) = if upright_first {
                (&upright, &lying)
            } else {
                (&lying, &upright)
            };
            let (table, _) = super::section_door(
                &Indexed::fresh(a, band),
                &Indexed::fresh(b, band),
                &super::Glue::none(),
                None,
                band,
            );
            let whole = table
                .region_for(K::Cylinder, K::Cylinder)
                .expect("the operands overlap");
            let mut read = std::collections::BTreeSet::new();
            for (fa, _) in a.faces() {
                for (fb, _) in b.faces() {
                    let (ka, kb) = (
                        a.proven_face(fa).expect_described().kind(),
                        b.proven_face(fb).expect_described().kind(),
                    );
                    let what = format!("upright first {upright_first}, {ka:?} × {kb:?}");
                    let Some(cover) = table.held_cover((a, fa), (b, fb)) else {
                        continue;
                    };
                    let same = |x: Option<geom_brep::ExtentBall<f64>>,
                                y: geom_brep::ExtentBall<f64>| {
                        x.is_some_and(|x| {
                            (x.center() - y.center()).norm() < 1e-12
                                && (x.radius() - y.radius()).abs() < 1e-12
                        })
                    };
                    if ka != kb {
                        assert!(
                            cover.is_none(),
                            "{what}: read over the operation's ball, got {cover:?}"
                        );
                        assert!(
                            same(table.pair_ball((a, fa), (b, fb)), whole),
                            "{what}: read outside the table across the operation's ball"
                        );
                        read.insert("a plane and a cylinder");
                        continue;
                    }
                    let cover = cover.unwrap_or_else(|| panic!("{what}: read over a ball"));
                    let own = geom_brep::ExtentBall::of_cover(cover);
                    assert!(
                        own.radius() < whole.radius(),
                        "{what}: its own region {own:?} is narrower than the operation's {whole:?}"
                    );
                    // The readers outside the table (the guard's own
                    // classifier, the sphere cut-in) read the same ball.
                    let outside = table.pair_ball((a, fa), (b, fb));
                    assert!(
                        outside.is_some_and(|o| (o.center() - own.center()).norm() < 1e-12
                            && (o.radius() - own.radius()).abs() < 1e-12),
                        "{what}: read outside the table across {outside:?}, its own region's ball {own:?}"
                    );
                    let Some(Ok(section)) = table.held((a, fa), (b, fb)) else {
                        continue;
                    };
                    let posed = match section.pose() {
                        geom_brep::PairPose::CylinderCylinder(p) => p.region(),
                        _ => continue,
                    };
                    assert!(
                        (posed.center() - own.center()).norm() < 1e-12
                            && (posed.radius() - own.radius()).abs() < 1e-12,
                        "{what}: posed across {posed:?}, its own region's ball {own:?}"
                    );
                    read.insert("two cylinders");
                }
            }
            for w in ["two cylinders", "a plane and a cylinder"] {
                assert!(
                    read.contains(w),
                    "upright first {upright_first}: {w} read, of {read:?}"
                );
            }
        }
    }

    /// Review probe (PR 12050's review, never merged): two drums with
    /// nearly parallel axes, tipped `k·zero`, turned and moved off the
    /// axes; for each wall pair the door holds over a cover, the pose read
    /// across the cover (the head's `Reach::Region`) and across its ball.
    /// Always red, so its report prints.
    #[test]
    fn review_12050_cover_window_against_cover_ball() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let zero = band.zero();
        let unit = |v: geom_core::Vec3<f64>| {
            geom_core::UnitVec3::new(v, geom_core::test_support::StandIn::Reading, band).unwrap()
        };
        let motion = |m: geom_core::RigidMotion<f64>| crate::Isometry::Proper(m);
        let short = |r: &Result<geom_brep::SectionRead<f64>, geom_brep::SectionError>| -> String {
            let s = match r {
                Ok(geom_brep::SectionRead::Built(section)) => match section.pose() {
                    geom_brep::PairPose::CylinderCylinder(p) => format!("built {:?}", p.stance()),
                    other => format!("built other {other:?}"),
                },
                Ok(geom_brep::SectionRead::Elsewhere(_)) => "elsewhere".to_string(),
                Err(e) => format!("err {e:?}"),
            };
            s.chars().take(150).collect()
        };
        let class = |s: &str| -> String {
            s.split(['{', '(', ' '])
                .take(3)
                .collect::<Vec<_>>()
                .join(" ")
        };
        let mut report = Vec::new();
        let mut parted = 0usize;
        // (second radius, second height, offset along x, lift along z)
        for (r2, h2, off, lift) in [
            (1.0, 2.0, 1.0, 0.0),
            (1.0, 2.0, 1.6, 0.0),
            (0.5, 2.0, 1.2, 0.0),
            (1.0, 1.0, 1.0, 0.8),
            (1.0, 4.0, 1.0, -1.0),
            (0.3, 6.0, 0.9, -2.0),
        ] {
            for k in [
                0.3, 0.45, 0.6, 0.7, 0.8, 0.9, 1.0, 1.15, 1.3, 1.6, 2.0, 2.6, 3.5,
            ] {
                let upright = crate::test_support_fixtures::seamless_drum::<f64>(1.0, 2.0, tol);
                let other = crate::test_support_fixtures::seamless_drum::<f64>(r2, h2, tol);
                let tip =
                    geom_core::RigidMotion::rotation(unit(geom_core::Vec3::unit_y()), k * zero)
                        .unwrap()
                        .translated(geom_core::Vec3::new(off, 0.0, lift))
                        .unwrap();
                let other = crate::transform::map_isometry(&other, &motion(tip)).unwrap();
                let turn = geom_core::RigidMotion::rotation(
                    unit(geom_core::Vec3::new(1.0, 2.0, 3.0)),
                    0.3,
                )
                .unwrap()
                .translated(geom_core::Vec3::new(0.2, -0.1, 0.3))
                .unwrap();
                let [upright, other] = [upright, other]
                    .map(|b| crate::transform::map_isometry(&b, &motion(turn)).unwrap());
                let (table, _) = super::section_door(
                    &Indexed::fresh(&upright, band),
                    &Indexed::fresh(&other, band),
                    &super::Glue::none(),
                    None,
                    band,
                );
                let whole =
                    table.region_for(geom::SurfaceKind::Cylinder, geom::SurfaceKind::Cylinder);
                for (fa, _) in upright.faces() {
                    for (fb, _) in other.faces() {
                        let (sa, sb) = (
                            upright.proven_face(fa).expect_described().clone(),
                            other.proven_face(fb).expect_described().clone(),
                        );
                        if sa.kind() != geom::SurfaceKind::Cylinder
                            || sb.kind() != geom::SurfaceKind::Cylinder
                        {
                            continue;
                        }
                        let Some(Some(cover)) = table.held_cover((&upright, fa), (&other, fb))
                        else {
                            report.push(format!(
                                "r2 {r2} h2 {h2} off {off} lift {lift} k {k}: no cover"
                            ));
                            continue;
                        };
                        let ball = geom_brep::ExtentBall::of_cover(cover);
                        let own = geom_brep::pair_section_over(
                            &sa,
                            &sb,
                            Some(cover.clone()),
                            None::<geom_core::NoLane>,
                            band,
                        );
                        let over_ball = geom_brep::pair_section(
                            &sa,
                            &sb,
                            Some(ball),
                            None::<geom_core::NoLane>,
                            band,
                        );
                        let over_whole = geom_brep::pair_section(
                            &sa,
                            &sb,
                            whole,
                            None::<geom_core::NoLane>,
                            band,
                        );
                        let (o, b, w) = (short(&own), short(&over_ball), short(&over_whole));
                        let differ = class(&o) != class(&b);
                        if differ {
                            parted += 1;
                        }
                        report.push(format!(
                            "{} r2 {r2} h2 {h2} off {off} lift {lift} k {k} | ball r {:.4} | whole r {:?}\n   cover: {o}\n   ball:  {b}\n   whole: {w}",
                            if differ { "PARTED" } else { "same" },
                            ball.radius(),
                            whole.map(|w| w.radius()),
                        ));
                    }
                }
            }
        }
        panic!("review probe: {parted} parted\n{}", report.join("\n"));
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod closure_rows {
    use geom_core::Tol;

    use crate::Cell;
    use crate::test_support_fixtures::box_with_a_lone_ring;

    /// **A face's closure holds its lone vertex**: a box's top face that
    /// bounds a one-vertex ring holds that vertex, so a reduction that
    /// lands a cell on it is a meeting of the face. Red where the closure
    /// was read off the face's half-edges, which a lone vertex has none of.
    #[test]
    fn a_faces_closure_holds_its_lone_vertex() {
        let (body, top, lone) = box_with_a_lone_ring(Tol::witness());
        let closures = super::face_closures(&body);
        let top_cells = closures.get(&top).expect("the top face's closure");
        assert!(
            top_cells.contains(&Cell::Vertex(lone)),
            "the top face's closure holds its lone vertex: {top_cells:?}"
        );
    }
}
