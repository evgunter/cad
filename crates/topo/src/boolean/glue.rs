//! **Booleans glue on Zero** (D10, Booleans): every cross-operand face
//! pair whose carriers a margin decides one, or decides tangent along a
//! locus, is glued, declared or not.
//!
//! The operation's door ([`decided_glue`]) reads every pair of
//! faces of the two operands whose boxes meet. A pair is one carrier
//! where one of its two records, A's first, holds it
//! (`[topo.one-record.kept]`): each face that would move onto it, with
//! the faces that move with it, reads Zero against it over itself
//! ([`super::carrier_pair::zero_against`]). The pairs held chain into
//! sets; each set keeps the first of its records in written order that
//! holds it, a set none holds refusing the operation
//! ([`BooleanError::NoRecordHolds`]), and the door acts on each set in
//! its working copies of the operands ([`GlueDoor`]) before anything else
//! reads them. Each pair glues under the class its senses decide, on
//! the worst margin of its own faces' readings: opposed senses a `Rest`
//! contact, aligned senses a continuation. A pair every record is ruled
//! out for by a definite reading goes to the distinct lane: a pair of
//! distinct carriers the tangent witness lane verifies tangent along its
//! locus joins them as one `Tangent` coincidence, which claims nothing of
//! the materials (C4): the consumers read which side each lies on. From
//! there the pair takes the arm its class opens, the declaration door
//! records the decision ([`crate::coincidence`]), and every consuming
//! site reads the pair's class from that record, measuring it nowhere
//! again. The decision is kept only where the two faces meet, at a
//! point, an edge or an area ([`touched`]): the boxes offer a
//! frame-dependent superset of the pairs that do.
//!
//! A pair a record is passed over for on an undecided reading alone (in
//! band, or poisoned) is left to the stage that meets it, which refuses
//! it there on its own reading: two faces whose carriers do not decide
//! one may never touch.

use std::borrow::Cow;
use std::collections::BTreeSet;

use geom_core::{Band, Bounds, Decide};

use super::PairVerdict;
use super::section_table::SectionTable;
use super::{
    BooleanError, DeclarationRead, Glue, GluedPair, Operand, TangencyFailure, carrier_pair_decided,
    verify_distinct,
};
use crate::SurfaceKey;
use crate::body::Body;
use crate::boxes;
use crate::entity::FaceKey;
use crate::one_record::RuledOut;

/// **The first-written operand**, A: an n-ary operation folds its
/// members in list order, each step's accumulation its operand A. Where
/// the two operands' copies of one cell meet, the first-written side's
/// copy is the one the result holds — the face region the lump keeps of
/// a coincident pair ([`super::tables::surviving_copy`]), a seam's edges
/// and points (`zip`), a vertex-vertex record's point
/// (`ops::PointOwners`) — because the result arena is A's clone and the
/// lump and the containment fallback cut only B's copies. The record a
/// set of one-carrier faces ends on is the rule's, in which this side's
/// records are candidates first (`[topo.one-record.kept]`).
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

/// **What a fold step's given one-carrier pair, `fa` on `a` and `fb` on
/// `b`, keeps and moves**, a census of keys with no reading in the step:
/// the side whose record is kept — the one whose record alone is also
/// worn by a face of its operand outside `decided`, each operand's faces
/// in a pair the step leaves on one record, else [`FIRST_WRITTEN`]'s
/// ([`crate::one_record::kept_of`]) — and the faces of the other side
/// it moves: its decided face and that face's closure under same-record
/// adjacency ([`crate::one_record::moved_closure`]).
#[derive(Clone, Debug)]
pub(super) struct GlueCensus {
    /// The side whose record the moved faces are left on.
    pub(super) kept: Operand,
    /// The moved side's faces the verdict moves, in its keys.
    pub(super) moved: BTreeSet<FaceKey>,
}

/// Each operand's faces in a pair the glue leaves on one record: A's,
/// then B's.
pub(super) type Decided = [BTreeSet<FaceKey>; 2];

impl GlueCensus {
    /// The census of a given pair, `fa` on `a` and `fb` on `b`.
    ///
    /// # Panics
    ///
    /// Where a face's loop does not walk ([`crate::one_record::moved_closure`]).
    pub(super) fn of<T: geom_core::Real>(
        (a, fa): (&Body<T>, FaceKey),
        (b, fb): (&Body<T>, FaceKey),
        decided: &Decided,
    ) -> Self {
        let kept = {
            crate::one_record::kept_of(
                &[
                    (
                        Operand::A,
                        crate::one_record::worn_outside(a, fa, &decided[0]),
                    ),
                    (
                        Operand::B,
                        crate::one_record::worn_outside(b, fb, &decided[1]),
                    ),
                ],
                FIRST_WRITTEN,
            )
        };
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
/// [`BooleanError::ClassificationInvariant`] where the face tree returns
/// an index past its input; a face box's own refusal.
pub(crate) fn decided_glue<'o, 'd, T: Decide + Bounds + crate::props::AtRestPolicy>(
    a: &'o Body<T>,
    b: &'o Body<T>,
    decls: &'d Glue<T>,
    band: Band,
    tol: geom_core::Tol,
) -> Result<GlueDoor<'o, 'd, T>, BooleanError> {
    let declared = |fa, fb| decls.pairs.iter().any(|d| d.a == fa && d.b == fb);
    // Each pair's slot, in enumeration order: a tangency or nothing now,
    // a one-carrier pair once its set's act is done.
    let mut found: Vec<Option<GluedPair<T>>> = Vec::new();
    let mut held: Vec<(usize, FaceKey, FaceKey)> = Vec::new();
    // The circle guard, both clauses (doc above).
    let pad = boxes::sweep_pad(band);
    let riding = |curve: &geom_brep::EdgeCurve<T>, rim: crate::rim_wedge::Rim<T>| {
        crate::rim_wedge::rides(curve, crate::rim_wedge::Locus::Rim(rim), band) == Ok(true)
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
            let rides = edge.certified().map(|curve| {
                crate::rim_wedge::rides(curve, crate::rim_wedge::Locus::Rim(rim), band)
            });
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
    let m = 2.0 * band.escalate();
    let reach = |parting: Option<T>| match parting.map(|rho| rho.hi()) {
        Some(rho) if rho.is_finite() && rho >= 0.0 => {
            (2.0 * (2.0 * rho * m).sqrt() + m).max(pad).max(rho)
        }
        _ => f64::INFINITY,
    };
    let crossed = |fa: FaceKey, fb: FaceKey, rim: crate::rim_wedge::Rim<T>, reach: f64| {
        let circle = geom::cover::Around::Circle(geom::cover::Core {
            axis: geom::Line {
                origin: rim.center,
                dir: rim.axis,
            },
            radius: rim.radius,
        });
        [(a, fa), (b, fb)].into_iter().any(|(body, glued)| {
            body.edges().any(|(e, _)| {
                crate::cover::edge_cover(body, e)
                    .ok()
                    .is_none_or(|cover| cover.range_about(&circle).0.lo() <= reach)
                    && !own(body, e, glued, rim)
            })
        })
    };
    let curve_beside_a_torus = |fa: FaceKey, fb: FaceKey| {
        [(a, fa, b), (b, fb, a)]
            .into_iter()
            .any(|(body, face, other)| {
                body.proven_face(face).expect_described().kind() == geom::SurfaceKind::Torus && {
                    let torus = crate::cover::face_cover(body, face, band).ok();
                    let core = torus.as_ref().and_then(|cover| {
                        cover
                            .about()
                            .into_iter()
                            .find(|site| matches!(site, geom::cover::Around::Circle(_)))
                    });
                    match torus.as_ref().zip(core) {
                        Some((torus, core)) => {
                            let reach = torus.range_about(&core).1.hi() + pad;
                            other.edges().any(|(e, _)| {
                                !crate::census::edge_is_circle(other, e)
                                    && crate::cover::edge_cover(other, e)
                                        .ok()
                                        .is_none_or(|edge| edge.range_about(&core).0.lo() <= reach)
                            })
                        }
                        None => true,
                    }
                }
            })
    };
    let unglued = |fa: FaceKey, fb: FaceKey, glue: &super::DistinctGlue<T>| match glue {
        super::DistinctGlue::Tangent(t) => match t.curve {
            Some(crate::rim_wedge::Locus::Rim(rim)) => {
                crossed(fa, fb, rim, reach(t.parting)) || curve_beside_a_torus(fa, fb)
            }
            _ => false,
        },
        super::DistinctGlue::Junction(_) => false,
    };
    // A fold step's given circle is read under the same guard: the
    // accumulation may hold an earlier member's edge the judgement that
    // gave the circle never saw. The radius is the pair's own reading
    // again; one that does not read is unbounded.
    if decls.verdicts == super::Verdicts::Given {
        let guarded = |d: &GluedPair<T>| match d.given() {
            Some(super::GivenDecision::Tangent {
                locus: Some(crate::rim_wedge::Locus::Rim(rim)),
                ..
            }) => {
                let (sa, sb) = (
                    a.proven_face(d.a).expect_described().clone(),
                    b.proven_face(d.b).expect_described().clone(),
                );
                let parting = super::coaxial_circle((a, d.a, &sa), (b, d.b, &sb), band)
                    .ok()
                    .and_then(Result::ok)
                    .flatten()
                    .and_then(|(_, _, parting)| parting);
                crossed(d.a, d.b, rim, reach(parting)) || curve_beside_a_torus(d.a, d.b)
            }
            _ => false,
        };
        if !decls.pairs.iter().any(&guarded) {
            return Ok(GlueDoor::unmoved(a, b, Cow::Borrowed(decls)));
        }
        let mut kept = decls.clone();
        kept.pairs.retain(|d| !guarded(d));
        return Ok(GlueDoor::unmoved(a, b, Cow::Owned(kept)));
    }
    for (fa, fb) in overlapping_pairs(GLUE_PAIRS, a, b, |_| true, band)? {
        if declared(fa, fb) {
            continue;
        }
        // The pair's own two records are its candidates, A's first
        // (`[topo.one-record.boolean]`).
        let pair = Set {
            faces: [vec![fa], vec![fb]],
        };
        match pair.kept([a, b], band) {
            Ok(_) => {
                held.push((found.len(), fa, fb));
                found.push(None);
            }
            Err(RuledOut::Definite) => found.push(
                distinct(a, fa, b, fb, band)?
                    .filter(|glue| !unglued(fa, fb, glue))
                    .map(|glue| GluedPair::distinct(fa, fb, glue)),
            ),
            // Passed over on an undecided reading: left to the stage that
            // meets the pair (module doc).
            Err(RuledOut::Undecided) => {}
        }
    }
    // The held pairs chain into sets; each set keeps the first record
    // that holds it, read on the operands at rest, and only then does
    // anything move.
    let sets = Set::chained(a, b, &held);
    let mut kept = Vec::with_capacity(sets.len());
    for set in &sets {
        match set.kept([a, b], band) {
            Ok(k) => kept.push(k),
            Err(ruling) => {
                return Err(BooleanError::NoRecordHolds {
                    faces: set.faces.clone(),
                    undecided: ruling == RuledOut::Undecided,
                });
            }
        }
    }
    let mut operands = [Cow::Borrowed(a), Cow::Borrowed(b)];
    let mut seeds = Vec::with_capacity(kept.len());
    for k in &kept {
        let records = if k.acts_at_door([&operands[0], &operands[1]]) {
            let records = k.act(&mut operands, tol)?;
            seeds.push(Seed::Acted {
                a: records[0],
                b: records[1],
                kept: k.at,
                held: k.held,
            });
            Some(records)
        } else {
            let [on_a, on_b] = k.retirements([&operands[0], &operands[1]])?;
            let listed = |m: std::collections::BTreeMap<SurfaceKey, (bool, BTreeSet<FaceKey>)>| {
                m.into_iter()
                    .map(|(r, (agree, faces))| (r, agree, faces))
                    .collect()
            };
            seeds.push(Seed::Deferred {
                kept: k.at,
                record: k.record,
                retired: [listed(on_a), listed(on_b)],
                held: k.held,
            });
            None
        };
        for &(slot, fa, fb) in &held {
            if let Some(verdict) = k.verdict_of((fa, fb), records, [&operands[0], &operands[1]]) {
                found[slot] = Some(GluedPair::one_carrier(fa, fb, verdict));
            }
        }
    }
    let found: Vec<GluedPair<T>> = found.into_iter().flatten().collect();
    let glue = if found.is_empty() && seeds.is_empty() {
        Cow::Borrowed(decls)
    } else {
        let mut out = decls.clone();
        out.pairs.extend(found);
        out.seeds.extend(seeds);
        Cow::Owned(out)
    };
    Ok(GlueDoor { glue, operands })
}

/// **What the glue door hands the operation**: the glue, and the two
/// operands as its act left them (`[topo.one-record.boolean]`): each
/// set's faces on the set's one record, A's then B's. An operand no set
/// moved is the caller's own.
pub(super) struct GlueDoor<'o, 'd, T: geom_brep::ScalarLanes> {
    /// The caller's pairs, and each pair the door glued.
    pub(super) glue: Cow<'d, Glue<T>>,
    /// The operands as the act left them, A's then B's.
    operands: [Cow<'o, Body<T>>; 2],
}

impl<'o, 'd, T: geom_brep::ScalarLanes> GlueDoor<'o, 'd, T> {
    /// The door over `glue` with nothing moved.
    fn unmoved(a: &'o Body<T>, b: &'o Body<T>, glue: Cow<'d, Glue<T>>) -> Self {
        Self {
            glue,
            operands: [Cow::Borrowed(a), Cow::Borrowed(b)],
        }
    }

    /// Operand A as the act left it.
    pub(super) fn a(&self) -> &Body<T> {
        &self.operands[0]
    }

    /// Operand B as the act left it.
    pub(super) fn b(&self) -> &Body<T> {
        &self.operands[1]
    }

    /// The glue and the operands as the act left them.
    pub(super) fn into_cows(self) -> (Cow<'d, Glue<T>>, [Cow<'o, Body<T>>; 2]) {
        (self.glue, self.operands)
    }

    /// The two operands, owned.
    #[cfg(any(test, feature = "test-support"))]
    pub(super) fn into_parts(self) -> (Glue<T>, [Body<T>; 2]) {
        let [a, b] = self.operands;
        (self.glue.into_owned(), [a.into_owned(), b.into_owned()])
    }
}

/// **What the result owes a set the glue door kept a record for**
/// ([`super::ops`]'s `OneRecordTokens::of_result`).
#[derive(Clone, Debug)]
pub(super) enum Seed {
    /// A set the door acted on: its record as each operand's arena holds
    /// it, the kept record in its own operand's and its copy in the
    /// other's (the kept description cloned, bit for bit). The one
    /// identification of the two keys as one record: the result's act
    /// moves the faces the graft carries on one of them onto the other,
    /// by key.
    Acted {
        /// The record in A's arena.
        a: SurfaceKey,
        /// The record in B's arena.
        b: SurfaceKey,
        /// The operand whose arena holds the kept record; the other's
        /// is its copy.
        kept: Operand,
        /// That the rule held the kept record over every face of the set.
        held: crate::one_record::Held,
    },
    /// A set whose kept record is curved, which the door does not act on
    /// ([`KeptSet::acts_at_door`]): the result acts on it, moving the
    /// result's pieces of the faces the rule read onto the kept record.
    Deferred {
        /// The operand whose arena holds the kept record.
        kept: Operand,
        /// The kept record, in `kept`'s arena.
        record: SurfaceKey,
        /// Each operand's records the set retires, A's then B's: each
        /// with whether its chart faces as the kept one's does, and the
        /// operand faces that move off it.
        retired: [Vec<(SurfaceKey, bool, BTreeSet<FaceKey>)>; 2],
        /// That the rule held the kept record over every face of the set.
        held: crate::one_record::Held,
    },
}

impl Seed {
    /// Whether the door acted on the set.
    pub(super) fn acted(&self) -> bool {
        matches!(self, Self::Acted { .. })
    }
}

/// **A set of faces** the glue door's held pairs chain together, each
/// operand's in its face order, A's then B's.
#[derive(Clone, Debug)]
struct Set {
    faces: [Vec<FaceKey>; 2],
}

/// The kept record of a set, and what holding it read.
struct KeptSet<T: geom_brep::ScalarLanes> {
    /// The operand whose record is kept.
    at: Operand,
    /// The record kept, in `at`'s arena.
    record: SurfaceKey,
    /// The set's first face in `at` that wears it.
    witness: FaceKey,
    /// Each face that moves, each read against the record over itself.
    readings: std::collections::BTreeMap<(Operand, FaceKey), super::SameCarrier<T>>,
    /// The faces that move, A's then B's: each face of the set off the
    /// kept record, with its closure ([`crate::one_record::moved_closure`]).
    moved: [BTreeSet<FaceKey>; 2],
    /// That the rule held the record.
    held: crate::one_record::Held,
}

impl Set {
    /// **The sets `held` chains**: two pairs sharing a face are in one
    /// set, each set's faces in their operand's face order, the sets in
    /// the order of their first pair.
    fn chained<T: geom_core::Real>(
        a: &Body<T>,
        b: &Body<T>,
        held: &[(usize, FaceKey, FaceKey)],
    ) -> Vec<Self> {
        let mut root: Vec<usize> = (0..held.len()).collect();
        fn find(root: &mut [usize], i: usize) -> usize {
            let mut i = i;
            while root[i] != i {
                root[i] = root[root[i]];
                i = root[i];
            }
            i
        }
        for i in 0..held.len() {
            for j in 0..i {
                if held[i].1 == held[j].1 || held[i].2 == held[j].2 {
                    let (ri, rj) = (find(&mut root, i), find(&mut root, j));
                    if ri != rj {
                        root[ri.max(rj)] = ri.min(rj);
                    }
                }
            }
        }
        let order = |body: &Body<T>| -> std::collections::BTreeMap<FaceKey, usize> {
            body.faces().enumerate().map(|(i, (f, _))| (f, i)).collect()
        };
        let (oa, ob) = (order(a), order(b));
        let mut sets: Vec<(usize, Self)> = Vec::new();
        for (i, &(_, fa, fb)) in held.iter().enumerate() {
            let r = find(&mut root, i);
            let at = match sets.iter().position(|&(k, _)| k == r) {
                Some(at) => at,
                None => {
                    sets.push((
                        r,
                        Self {
                            faces: [Vec::new(), Vec::new()],
                        },
                    ));
                    sets.len() - 1
                }
            };
            let set = &mut sets[at].1;
            if !set.faces[0].contains(&fa) {
                set.faces[0].push(fa);
            }
            if !set.faces[1].contains(&fb) {
                set.faces[1].push(fb);
            }
        }
        for (_, set) in &mut sets {
            set.faces[0].sort_by_key(|f| oa.get(f).copied());
            set.faces[1].sort_by_key(|f| ob.get(f).copied());
        }
        sets.into_iter().map(|(_, set)| set).collect()
    }

    /// **The set's kept record** (`[topo.one-record.kept]`): its
    /// records in written order, A's faces' in A's face order then B's,
    /// each a candidate; the first that every face moving onto it reads
    /// Zero against, each face of the set off it and the closure of
    /// those, read over itself on the operands at rest.
    ///
    /// # Errors
    ///
    /// The ruling where no record holds ([`crate::one_record::first_held`]).
    fn kept<T: geom_brep::ScalarLanes>(
        &self,
        bodies: [&Body<T>; 2],
        band: Band,
    ) -> Result<KeptSet<T>, RuledOut> {
        let ops = [Operand::A, Operand::B];
        let record = |o: Operand, f: FaceKey| bodies[o.index()].proven_face(f).record().surface;
        let mut candidates: Vec<(Operand, SurfaceKey, FaceKey)> = Vec::new();
        for o in ops {
            for &f in &self.faces[o.index()] {
                let r = record(o, f);
                if !candidates.iter().any(|&(p, k, _)| p == o && k == r) {
                    candidates.push((o, r, f));
                }
            }
        }
        let ((at, kept, witness), (readings, moved), held) =
            crate::one_record::first_held(candidates, |&(at, kept, witness)| {
                let mut readings = std::collections::BTreeMap::new();
                let mut moved = [BTreeSet::new(), BTreeSet::new()];
                let mut ruling: Option<RuledOut> = None;
                for o in ops {
                    let body = bodies[o.index()];
                    let moving: Vec<FaceKey> = self.faces[o.index()]
                        .iter()
                        .copied()
                        .filter(|&f| !(o == at && record(o, f) == kept))
                        .collect();
                    let closure = crate::one_record::moved_closure(body, &moving);
                    for &f in &closure {
                        match super::carrier_pair::zero_against(
                            (body, f),
                            (bodies[at.index()], witness),
                            band,
                        ) {
                            Ok(verdict) => {
                                readings.insert((o, f), verdict);
                            }
                            Err(r) => {
                                ruling = Some(ruling.map_or(r, |q| q.and(r)));
                                if r == RuledOut::Definite {
                                    return Err(RuledOut::Definite);
                                }
                            }
                        }
                    }
                    moved[o.index()] = closure;
                }
                ruling.map_or(Ok((readings, moved)), Err)
            })?;
        Ok(KeptSet {
            at,
            record: kept,
            witness,
            readings,
            moved,
            held,
        })
    }
}

impl<T: Decide + crate::props::AtRestPolicy> KeptSet<T> {
    /// **The act on the set** (`[topo.one-record.act]`), in the working
    /// copies: the kept description cloned into the other operand's arena,
    /// and each operand's moved faces re-pointed onto the record its arena
    /// holds, each sense restated so its material side is unchanged.
    /// Returns the record each arena holds, A's then B's.
    ///
    /// # Errors
    ///
    /// [`BooleanError::OneRecordUncertified`]: a moved boundary that does
    /// not certify on the kept record after every face moved read Zero
    /// against it, a kernel defect.
    fn act(
        &self,
        operands: &mut [Cow<'_, Body<T>>; 2],
        tol: geom_core::Tol,
    ) -> Result<[SurfaceKey; 2], BooleanError>
    where
        T: geom_brep::ScalarLanes,
    {
        let at = self.at.index();
        let other = 1 - at;
        let retired = self.retirements([&operands[0], &operands[1]])?;
        let description = operands[at]
            .get_surface(self.record)
            .map_err(|_| BooleanError::ClassificationInvariant {
                what: "the glue door: a set's kept record is not described",
            })?
            .clone();
        let mut records = [self.record; 2];
        records[other] = operands[other].to_mut().add_surface(description);
        for ((operand, retired), &kept) in operands.iter_mut().zip(retired).zip(&records) {
            if retired.is_empty() {
                continue;
            }
            let token = crate::one_record::OneRecord::retiring(
                kept,
                retired
                    .into_iter()
                    .map(|(record, (agree, faces))| {
                        crate::one_record::Retired::new(record, agree, faces)
                    })
                    .collect(),
                self.held,
            );
            operand
                .to_mut()
                .one_record(crate::policy_lane::KernelSite::OneRecord, &token, tol)
                .map_err(|source| BooleanError::OneRecordUncertified { source })?;
        }
        Ok(records)
    }

    /// **Whether the door acts on the set itself**: where its kept record
    /// is a plane. A set kept on a curved record is acted on by the result
    /// ([`Seed::Deferred`]), an interim of the unit that builds the rule
    /// (`work/oneround/a-moved-curved-face-on-a-clone-record-brings-a-pair-into-the-section-stage.md`).
    fn acts_at_door(&self, operands: [&Body<T>; 2]) -> bool {
        matches!(
            operands[self.at.index()].get_surface(self.record),
            Ok(geom::Surface::Plane { .. })
        )
    }

    /// **The records each operand's moved faces leave**, A's then B's:
    /// each with whether its chart faces as the kept record's does (from
    /// the reading of a face that wears it, and the two faces' senses),
    /// and the faces that move off it.
    ///
    /// # Errors
    ///
    /// [`BooleanError::ClassificationInvariant`] where a moved face was
    /// not read.
    #[allow(clippy::type_complexity)]
    fn retirements(
        &self,
        operands: [&Body<T>; 2],
    ) -> Result<[std::collections::BTreeMap<SurfaceKey, (bool, BTreeSet<FaceKey>)>; 2], BooleanError>
    where
        T: geom_brep::ScalarLanes,
    {
        let sense_kept = operands[self.at.index()]
            .proven_face(self.witness)
            .record()
            .sense;
        let mut out = [
            std::collections::BTreeMap::new(),
            std::collections::BTreeMap::new(),
        ];
        for o in [Operand::A, Operand::B] {
            let p = o.index();
            for &f in &self.moved[p] {
                let face = operands[p].proven_face(f).record();
                let Some(aligned) = self.readings.get(&(o, f)).map(super::SameCarrier::aligned)
                else {
                    return Err(BooleanError::ClassificationInvariant {
                        what: "the glue door: a face the set moves was not read",
                    });
                };
                out[p]
                    .entry(face.surface)
                    .or_insert_with(|| {
                        (
                            crate::one_record::charts_agree(aligned, [face.sense, sense_kept]),
                            BTreeSet::new(),
                        )
                    })
                    .1
                    .insert(f);
            }
        }
        Ok(out)
    }

    /// Whether `f` of the kept record's operand wears the kept record.
    fn on_kept(&self, operand: &Body<T>, f: FaceKey) -> bool {
        operand
            .get_face(f)
            .is_some_and(|face| face.surface == self.record)
    }

    /// **A held pair's verdict on the operands the act left**: the pair's
    /// orientation, each face against the kept record (a face on it by
    /// key reading as its sense says), the records `records` each face
    /// now wears, and the region and margin of the readings of the
    /// pair's faces that moved, the margin the worst of them. None where
    /// the pair is not this set's.
    fn verdict_of(
        &self,
        (fa, fb): (FaceKey, FaceKey),
        records: Option<[SurfaceKey; 2]>,
        operands: [&Body<T>; 2],
    ) -> Option<super::SameCarrier<T>>
    where
        T: geom_brep::ScalarLanes,
    {
        let faces = [fa, fb];
        let sense_kept = operands[self.at.index()]
            .proven_face(self.witness)
            .record()
            .sense;
        let mut aligned = [true; 2];
        let mut read = Vec::new();
        for (o, f) in [(Operand::A, fa), (Operand::B, fb)] {
            if let Some(verdict) = self.readings.get(&(o, f)) {
                aligned[o.index()] = verdict.aligned();
                read.push(verdict);
            } else if o == self.at && self.on_kept(operands[o.index()], f) {
                aligned[o.index()] =
                    operands[o.index()].proven_face(f).record().sense == sense_kept;
            } else {
                return None;
            }
        }
        let records = records.unwrap_or([
            operands[0].get_face(fa)?.surface,
            operands[1].get_face(fb)?.surface,
        ]);
        super::SameCarrier::held(aligned[0] == aligned[1], records, faces, &read)
    }
}

/// **What the glue door glues of `fa` and `fb` on distinct carriers**
/// ([`verify_distinct`]), asked only of a pair it has a locus for: a
/// plane and a cylinder or two cylinders, tangent along a line the
/// witness lane certifies through both faces' interiors (`Tangent`), a
/// coaxial pair tangent along the circle its pose reading certifies
/// (`Tangent`, [`geom_brep::coaxial_tangent_kinds`]), or two faces that both end on one circle. The second is a `Junction`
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
/// take (C8).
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
) -> Result<Option<super::DistinctGlue<T>>, BooleanError> {
    let kind = |body: &Body<T>, f| body.proven_face(f).expect_described().kind();
    let read = DeclarationRead::Moot;
    let kinds = (kind(a, fa), kind(b, fb));
    if !ruled(kinds)
        && !geom_brep::coaxial_tangent_kinds(kinds.0, kinds.1)
        && !crate::rim_wedge::rim_exists(a, fa, b, fb, band)
            .map_err(|diag| BooleanError::coincidence(super::Coincide::Rim, read, diag))?
    {
        return Ok(None);
    }
    match verify_distinct(a, fa, b, fb, read, band) {
        Ok(glue) => Ok(Some(glue)),
        Err(TangencyFailure::Refused(e)) => Err(e),
        Err(
            TangencyFailure::NotTangent | TangencyFailure::Unsupported | TangencyFailure::Unrouted,
        ) => Ok(None),
    }
}

/// Whether two carriers' kinds are the witness lane's line pairs: a
/// plane and a cylinder, or two cylinders.
fn ruled(kinds: (geom::SurfaceKind, geom::SurfaceKind)) -> bool {
    use geom::SurfaceKind::{Cylinder, Plane};
    matches!(
        kinds,
        (Plane, Cylinder) | (Cylinder, Plane) | (Cylinder, Cylinder)
    )
}

/// **The cross pairs whose face boxes overlap**: each face of `a` against
/// each face of `b` that `keep` admits, in `a`'s face order and `b`'s
/// within each — the candidates both of this door's scans read, marked
/// under the caller's `site`.
///
/// # Errors
///
/// A face box's own refusal; [`BooleanError::ClassificationInvariant`]
/// where the face tree returns an index past its input.
pub(super) fn overlapping_pairs<T: geom_brep::ScalarLanes + Bounds>(
    site: geom_core::k_stats::QuerySite,
    a: &Body<T>,
    b: &Body<T>,
    keep: impl Fn(&geom::Surface<T>) -> bool,
    band: Band,
) -> Result<Vec<(FaceKey, FaceKey)>, BooleanError> {
    let pad = boxes::sweep_pad(band);
    let boxed = |body: &Body<T>| -> Result<Vec<(FaceKey, bvh::Aabb)>, BooleanError> {
        body.face_views()
            .filter(|face| face.surface().is_ok_and(&keep))
            .map(|face| Ok((face.key(), boxes::face_box(body, face.key(), pad, band))))
            .collect()
    };
    pairs_among(site, &boxed(a)?, &boxed(b)?)
}

/// [`decided_glue`]'s face pairs.
const GLUE_PAIRS: geom_core::k_stats::QuerySite = geom_core::k_stats::QuerySite::new(
    "bool_glue_pairs",
    "the face pairs whose boxes meet, read for glue",
);
/// [`section_door`]'s face pairs the section reads.
const SECTION_PAIRS: geom_core::k_stats::QuerySite = geom_core::k_stats::QuerySite::new(
    "bool_section_pairs",
    "the face pairs whose boxes meet, read for their sections",
);
/// [`section_door`]'s plane and cone pairs.
const PLANE_CONE_PAIRS: geom_core::k_stats::QuerySite = geom_core::k_stats::QuerySite::new(
    "bool_plane_cone_pairs",
    "the plane and cone face pairs whose boxes meet",
);

/// **The cross pairs among two lists of face boxes whose boxes
/// overlap**, in `a`'s order and `b`'s within each.
///
/// # Errors
///
/// [`BooleanError::ClassificationInvariant`] where the face tree returns
/// an index past its input.
fn pairs_among(
    site: geom_core::k_stats::QuerySite,
    a: &[(FaceKey, bvh::Aabb)],
    b: &[(FaceKey, bvh::Aabb)],
) -> Result<Vec<(FaceKey, FaceKey)>, BooleanError> {
    let b_boxes: Vec<bvh::Aabb> = b.iter().map(|&(_, bx)| bx).collect();
    let tree = bvh::Bvh::build(&b_boxes);
    let mut out = Vec::new();
    for &(fa, box_a) in a {
        for i in tree.overlapping(site, &box_a) {
            let &(fb, _) = b.get(i).ok_or(BooleanError::ClassificationInvariant {
                what: "the glue door: the face tree returned an index past its input",
            })?;
            out.push((fa, fb));
        }
    }
    Ok(out)
}

/// **The section door**: the operation's section table
/// ([`super::section_table::SectionTable`]), read over every cross pair
/// of faces whose boxes overlap and whose kinds the section value builds
/// ([`geom_brep::pair_section::builds`]): by classification, or a
/// spline wall and a partner with an implicit residual, held unread
/// ([`geom_brep::SplineImplicitPose::of`]), at the operation's band and
/// region, and the coincidences the join reads,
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
/// # Errors
///
/// A face box's own refusal; [`BooleanError::ClassificationInvariant`]
/// where the face tree returns an index past its input. Under given
/// verdicts too: the reduction's sweep that follows boxes every face of
/// both operands at this door's pad and band (`reduce::face_tree`), so a
/// face box refused here would refuse there, and the door only meets it
/// first.
#[allow(clippy::type_complexity)] // (table, rows) — one door's reading
pub(crate) fn section_door<T: crate::props::AtRestPolicy + Bounds>(
    a: &Body<T>,
    b: &Body<T>,
    decls: &Glue<T>,
    lane: Option<T::SsiLane>,
    band: Band,
) -> Result<(SectionTable<T>, Vec<crate::Coincidence>), BooleanError> {
    let recorded = decls.verdicts != super::Verdicts::Given;
    // Every face read here is one this door enumerated from its body.
    let surface = |body: &Body<T>, f| {
        let face = body.proven_face(f);
        (face.record().surface, face.expect_described().clone())
    };
    // A face that is a side of a pair read here: one whose kind pairs
    // with some kind on the other operand in a section the value builds
    // ([`face_read`]).
    let kinds = |body: &Body<T>| {
        let mut kinds: Vec<geom::SurfaceKind> = Vec::new();
        for f in body.face_views() {
            let kind = f.expect_described().kind();
            if !kinds.contains(&kind) {
                kinds.push(kind);
            }
        }
        kinds
    };
    let pair_read = |sa: &geom::Surface<T>, sb: &geom::Surface<T>| {
        geom_brep::pair_section::builds(sa.kind(), sb.kind())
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
    // The operation's region (C5): where the two operands' covers meet,
    // each the hull of its faces' covers, within the band's sweep
    // tolerance ([`crate::cover::meet_within`]), which holds every section
    // point the operation can use; none where their boxes do not
    // overlap, so that no face pair does. Each face's cover once: every
    // face's for the region, the served faces' boxes for the pairs.
    let pad = boxes::sweep_pad(band);
    let covered = |body: &Body<T>| -> Vec<(FaceKey, crate::cover::FaceCovered<T>)> {
        body.face_views()
            .map(|face| (face.key(), crate::cover::face_cover(body, face.key(), band)))
            .collect()
    };
    let (a_covers, b_covers) = (covered(a), covered(b));
    let boxed = |covers: &[(FaceKey, crate::cover::FaceCovered<T>)]| -> Vec<(FaceKey, bvh::Aabb)> {
        covers
            .iter()
            .map(|(k, c)| (*k, boxes::cover_box(c, pad)))
            .collect()
    };
    let (a_boxes, b_boxes) = (boxed(&a_covers), boxed(&b_covers));
    let box_hull = |boxed: &[(FaceKey, bvh::Aabb)]| {
        boxed.iter().map(|&(_, bx)| bx).reduce(|h, bx| h.hull(&bx))
    };
    let hull = |covers: Vec<(FaceKey, crate::cover::FaceCovered<T>)>| {
        crate::cover::hull_of_covers(covers.into_iter().map(|(_, c)| c))
    };
    let region = match (box_hull(&a_boxes), box_hull(&b_boxes)) {
        (Some(ha), Some(hb)) if ha.overlaps(&hb) => hull(a_covers)
            .zip(hull(b_covers))
            .map(|(ca, cb)| crate::cover::meet_within(&ca, &cb, boxes::sweep_pad_width(band))),
        _ => None,
    };
    let served = |body: &Body<T>,
                  boxed: &[(FaceKey, bvh::Aabb)],
                  partner: &Body<T>|
     -> Vec<(FaceKey, bvh::Aabb)> {
        let partner_kinds = kinds(partner);
        boxed
            .iter()
            .filter(|&&(k, _)| face_read(surface(body, k).1.kind(), &partner_kinds))
            .copied()
            .collect()
    };
    let mut table = SectionTable::reader(lane, region, band);
    let mut rows = Vec::new();
    for (fa, fb) in pairs_among(
        SECTION_PAIRS,
        &served(a, &a_boxes, b),
        &served(b, &b_boxes, a),
    )? {
        let ((ka, sa), (kb, sb)) = (surface(a, fa), surface(b, fb));
        if !pair_read(&sa, &sb) {
            continue;
        }
        if geom_brep::SplineImplicitPose::of(&sa, &sb).is_some() {
            table.hold((ka, &sa), (kb, &sb));
            continue;
        }
        // A refusal adds no row: where the faces meet, a later reading of
        // the pair refuses (`honeone/coaxiality-of-two-revolution-carriers-is-tested-five-ways`).
        let Some(Ok(section)) = table.read((ka, &sa), (kb, &sb)) else {
            continue;
        };
        if recorded {
            for (decided, margin) in section.coincidences() {
                if let Some((relation, site)) = coincidence_site(decided) {
                    rows.push(row((fa, fb), relation, site, margin));
                }
            }
        }
    }
    // Each plane×cone surface pair whose faces' boxes meet, read once
    // for the operation at the surface pair's reach
    // (`join::surface_pair_reach`), taken over every met face pair on it,
    // so no one face's extent sets the lever its pieces and siblings
    // read at. A pair whose reach does not read is not held; the join
    // reads it face by face, and refuses there.
    let plane_or_cone = |s: &geom::Surface<T>| {
        matches!(s, geom::Surface::Plane { .. } | geom::Surface::Cone { .. })
    };
    let kept = |body: &Body<T>, boxed: &[(FaceKey, bvh::Aabb)]| -> Vec<(FaceKey, bvh::Aabb)> {
        boxed
            .iter()
            .filter(|&&(k, _)| plane_or_cone(&surface(body, k).1))
            .copied()
            .collect()
    };
    let mut met: std::collections::BTreeMap<_, (geom::Surface<T>, geom::Surface<T>, Vec<_>)> =
        std::collections::BTreeMap::new();
    for (fa, fb) in pairs_among(PLANE_CONE_PAIRS, &kept(a, &a_boxes), &kept(b, &b_boxes))? {
        let ((ka, sa), (kb, sb)) = (surface(a, fa), surface(b, fb));
        if super::join::plane_and_cone(&sa, &sb).is_none() {
            continue;
        }
        met.entry((ka, kb))
            .or_insert_with(|| (sa, sb, Vec::new()))
            .2
            .push((fa, fb));
    }
    for ((ka, kb), (sa, sb, faces)) in met {
        let cone_first = matches!(sa, geom::Surface::Cone { .. });
        let (bodies, pairs): (_, Vec<(FaceKey, FaceKey)>) = if cone_first {
            ((a, b), faces)
        } else {
            ((b, a), faces.into_iter().map(|(fa, fb)| (fb, fa)).collect())
        };
        let Some((plane, cone)) = super::join::plane_and_cone(&sa, &sb) else {
            continue;
        };
        let Ok(reach) = super::join::surface_pair_reach(bodies, &pairs, cone, band) else {
            continue;
        };
        table.read_plane_cone((ka, kb), || {
            super::join::pk_section(plane, cone, &reach, band)
        });
    }
    Ok((table.finish(), rows))
}

/// **Whether the section door reads a face of kind `kind`** against an
/// operand whose faces are of `partner` kinds: where some pair it forms
/// with one of them is a section the value builds
/// ([`geom_brep::pair_section::builds`]), so no face that is a side of a
/// read pair is filtered out before its pair is asked.
fn face_read(kind: geom::SurfaceKind, partner: &[geom::SurfaceKind]) -> bool {
    partner
        .iter()
        .any(|&k| geom_brep::pair_section::builds(kind, k))
}

/// **The record a coincidence the section value decided is kept as**:
/// the relation it decides and its own site. A cone's apex on its
/// partner keeps none: it is a point of the section, a node or a touch,
/// not a relation of the two carriers, and no carried component ends
/// there (`NoCarrier::ConeNode`, `NoCarrier::ApexTouch`), so the join
/// refuses the pair where the faces meet.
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
        C::ConeApex => return None,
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
/// theirs (`intent/a-face-pair-row-only-where-its-decision-shaped-the-result`).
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
    /// cylinder or a sphere against a body of spline walls (with planar
    /// caps or with cone faces) is read through the march door, as a
    /// plane is; against planes alone a torus forms the plane × torus
    /// pair, and against a cone the cone × torus pair; a cone against
    /// planes forms none. Red where the filter reads only classified
    /// pairs and excepts planes alone.
    #[test]
    fn a_face_is_read_wherever_a_pair_it_forms_is_built() {
        for kind in [Torus, Cylinder, Sphere, Plane] {
            for partner in [&[Nurbs, Plane][..], &[Approx], &[Nurbs, Cone]] {
                assert!(
                    super::face_read(kind, partner),
                    "{kind:?} against {partner:?}"
                );
            }
        }
        assert!(super::face_read(Torus, &[Plane]));
        assert!(!super::face_read(Cone, &[Plane]));
        assert!(super::face_read(Torus, &[Cone, Plane]));
        assert!(super::face_read(Cone, &[Torus]));
        assert!(!super::face_read(Nurbs, &[Nurbs, Cone]));
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod region_rows {
    use geom_core::{Band, Point3, Tol};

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
        let plane = geom::Surface::Plane {
            frame: geom::Frame::new(
                Point3::origin(),
                geom_core::Vec3::unit_z(),
                geom_core::Vec3::unit_x(),
            ),
        };
        let region = |b: &crate::body::Body<f64>| {
            let a = brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
            let (table, _) = super::section_door(&a, b, &super::Glue::none(), None, band).unwrap();
            table.region_for(&plane, &plane)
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
