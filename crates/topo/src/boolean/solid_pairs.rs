//! **How two solids of one body stand to each other** ([`SolidPairs::read`]):
//! apart, touching and no more, overlapping, or not decided. The one reader of
//! that question for the Boolean: which of a cut's tool's solids are united
//! ([`super::nary`]), and whether an operand may be read in one run
//! ([`refuse_overlaps`]).
//!
//! A record between the two says that they touch there. It does not say that
//! they overlap nowhere else, so it answers nothing here.
//!
//! **The reading is a ladder**, each rung a proof of what it says:
//!
//! 1. the two are certified apart ([`crate::SolidSeparation`]);
//! 2. the at-rest census's own reading of the pair, whose finding is an
//!    interference, or which clears the two of one
//!    ([`crate::census_uncleared_solids`]). It decides every pair of
//!    planar-faced solids that no reading of it finds in band, and few pairs
//!    that meet on a curved face;
//! 3. a direction along which one lies no higher than the other begins
//!    ([`crate::separating::part_no_deeper`]): two balls that kiss;
//! 4. the two solids' own meet: they overlap exactly where it holds material.
//!
//! What none decides is not decided, with the meet's refusal.

use bvh::Aabb;
use geom_core::k_stats::{
    CandidateRead, SearchSite, TestSite, mark_outcome, mark_search, try_candidate,
};
use geom_core::{Bounds, Decide, Tol};

use super::ops::boolean_op_given;
use super::{
    BooleanError, BooleanInputs, BooleanOp, BooleanResult, Operand, OperandRecords, SweepStrategy,
};
use crate::SolidKey;
use crate::kept_reading::Kept;
use crate::merge_faces::WallCuts;
use crate::props::AtRestPolicy;

/// How two solids of one body stand to each other.
#[derive(Debug)]
pub(super) enum PairStands {
    /// They have no point in common.
    Apart,
    /// They touch, and hold no material in common.
    Touching,
    /// They hold material in common.
    Overlapping,
    /// No reading decides it: the refusal of the last, their own meet's, the
    /// first of the two its operand A.
    Undecided(Box<BooleanError>),
}

impl PairStands {
    /// What the reading comes to as a search's candidate for an overlap.
    fn candidate(&self) -> CandidateRead {
        match self {
            Self::Apart | Self::Touching => CandidateRead::Clear,
            Self::Overlapping => CandidateRead::Stands,
            Self::Undecided(_) => CandidateRead::Unread,
        }
    }
}

/// [`refuse_overlaps`]' search.
const OVERLAPS: SearchSite = SearchSite::new(
    "bool_solid_overlaps",
    "the solids of an operand that may overlap within the other's reach",
);

/// Whether two solids can hold material in common within what reaches them
/// ([`SolidPairs::within`]).
const WITHIN_REACH: TestSite = TestSite::new(
    "solid_pair_within_reach",
    "two solids' boxes share more than a sheet within a third",
);

/// Whether two solids and what reaches them have a point of their boxes in
/// common ([`SolidPairs::meet_at`]).
const MEET_AT: TestSite = TestSite::new("solid_pair_meets_at", "two solids' boxes meet at a third");

/// **The solids of one finished body, read pair by pair** (module docs).
pub(super) struct SolidPairs<'b, T: AtRestPolicy> {
    pub(super) body: &'b T::Finished,
    /// In the body's order.
    pub(super) solids: Vec<SolidKey>,
    separation: crate::SolidSeparation<'b, T>,
    pub(super) records: OperandRecords,
    /// The pairs the at-rest census does not clear, each with whether it
    /// decides that the two overlap; read once, when first asked, and every
    /// pair that rests on it leaves what it decided ([`Kept`]).
    census: Kept<Vec<([SolidKey; 2], bool)>>,
    /// How thin what padded boxes share is where what they were padded from
    /// shares no more than a sheet ([`Self::within`]).
    sheet: f64,
    strategy: SweepStrategy,
    tol: Tol,
}

// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the solids' certified boxes pick which
// pairs are read, and a pair they cannot part is read on; no bracket decides
impl<'b, T: Decide + Bounds + AtRestPolicy> SolidPairs<'b, T> {
    /// The solids of `body`, `records` its own.
    ///
    /// # Errors
    ///
    /// [`crate::SolidSeparation::of`]'s.
    pub(super) fn of(
        body: &'b T::Finished,
        records: &OperandRecords,
        strategy: SweepStrategy,
        tol: Tol,
    ) -> Result<Self, BooleanError> {
        let band = geom_core::Band::linear(tol)?;
        Ok(Self {
            sheet: 2.0 * crate::boxes::sweep_pad(band) + band.zero(),
            body,
            solids: body.solids().map(|(solid, _)| solid).collect(),
            separation: crate::SolidSeparation::of(body, tol)?,
            records: records.clone(),
            census: Kept::new(),
            strategy,
            tol,
        })
    }

    /// The box of the solid at `k`; `None` for one that has none.
    pub(super) fn hull(&self, k: usize) -> Option<Aabb> {
        self.separation.hull(self.solids[k])
    }

    /// Whether the solids at `i` and `j` can hold material in common within one
    /// of the boxes `reach`: whether what the three boxes share is thicker, on
    /// every axis, than the pads they were widened by and the band's zero.
    /// Where it is not, what the two share there lies in a sheet of no
    /// thickness, whatever they share elsewhere.
    pub(super) fn within(&self, pair: [usize; 2], reach: &[Aabb]) -> bool {
        mark_outcome(WITHIN_REACH, self.can_overlap(pair, reach))
    }

    /// [`Self::within`], for a search that hands the pair on and says nothing
    /// of one that it passes by.
    fn can_overlap(&self, pair: [usize; 2], reach: &[Aabb]) -> bool {
        self.shares(pair, reach, |thick| thick <= self.sheet)
    }

    /// Whether the solids at `i` and `j` and one of the boxes `reach` can have
    /// a point in common, be it in a sheet.
    pub(super) fn meet_at(&self, pair: [usize; 2], reach: &[Aabb]) -> bool {
        mark_outcome(MEET_AT, self.shares(pair, reach, |thick| thick < 0.0))
    }

    /// Whether what the boxes of the solids at `i` and `j` share with one of
    /// `reach` is on no axis so thin that it is `nothing`.
    fn shares(&self, [i, j]: [usize; 2], reach: &[Aabb], nothing: impl Fn(f64) -> bool) -> bool {
        let boxes = [self.hull(i), self.hull(j)];
        let thick = |on: &Aabb| {
            let all = boxes.iter().flatten().chain([on]);
            let spans = all.map(|b| [[b.min_x, b.max_x], [b.min_y, b.max_y], [b.min_z, b.max_z]]);
            let shared = spans
                .reduce(|x, y| [0, 1, 2].map(|k| [x[k][0].max(y[k][0]), x[k][1].min(y[k][1])]));
            // A poison box shares everything: its ends compare false.
            !shared
                .into_iter()
                .flatten()
                .any(|[lo, hi]| nothing(hi - lo))
        };
        reach.iter().any(thick)
    }

    /// Whether the boxes of the solids at `i` and `j` have no point in common.
    pub(super) fn apart_by_boxes(&self, [i, j]: [usize; 2]) -> bool {
        self.hull(i)
            .zip(self.hull(j))
            .is_some_and(|(x, y)| !x.overlaps(&y))
    }

    /// How the solids at `i` and `j` stand to each other, by what is read of
    /// the two at rest; `None` where that leaves it to their own meet.
    pub(super) fn at_rest(&self, [i, j]: [usize; 2]) -> Option<PairStands> {
        let pair = [self.solids[i], self.solids[j]];
        if self.separation.certify(pair[0], pair[1]).is_ok() {
            return Some(PairStands::Apart);
        }
        let mut of_the_pair = self
            .census()
            .iter()
            .filter(|(named, _)| *named == pair || [named[1], named[0]] == pair)
            .map(|&(_, overlap)| overlap)
            .peekable();
        if of_the_pair.peek().is_none() {
            return Some(PairStands::Touching);
        }
        if of_the_pair.any(|overlap| overlap) {
            return Some(PairStands::Overlapping);
        }
        let touching = self.separation.part_no_deeper(pair[0], pair[1]);
        touching.then_some(PairStands::Touching)
    }

    /// How the solids at `i` and `j` stand to each other.
    ///
    /// # Errors
    ///
    /// As [`Self::part`].
    pub(super) fn read(&self, [i, j]: [usize; 2]) -> Result<PairStands, BooleanError> {
        if let Some(stands) = self.at_rest([i, j]) {
            return Ok(stands);
        }
        let (p, records_a) = self.part(&[i])?;
        let (q, records_b) = self.part(&[j])?;
        let inputs = BooleanInputs {
            records_a,
            records_b,
        };
        let met = boolean_op_given::<T>(
            BooleanOp::Intersect,
            &p,
            &q,
            &inputs,
            None,
            WallCuts::Settled,
            self.strategy,
            self.tol,
        );
        Ok(match met {
            Ok(BooleanResult::Empty) => PairStands::Touching,
            Ok(BooleanResult::Body(_)) => PairStands::Overlapping,
            Err(why) => PairStands::Undecided(Box::new(why)),
        })
    }

    /// [`Self::read`] of two solids by their keys.
    ///
    /// # Errors
    ///
    /// [`Self::read`]'s.
    pub(super) fn read_of(&self, pair: [SolidKey; 2]) -> Result<PairStands, BooleanError> {
        self.read(pair.map(|solid| self.place(solid)))
    }

    /// The place of `solid`, one of the body's.
    fn place(&self, solid: SolidKey) -> usize {
        let place = self.solids.iter().position(|&k| k == solid);
        place.unwrap_or_else(|| unreachable!("{solid:?} is a solid of the body read"))
    }

    /// **Whether the union of the two solids `pair`, each an operand, ends
    /// without a refusal and records no meeting**
    /// ([`super::nary::meet_nowhere`]). The census of a finished body reads two
    /// curved faces of two solids no further than their boxes, and a Boolean
    /// reads each face of one operand against the other's. `false` says
    /// nothing: a run that refuses leaves the pair as open as it was.
    ///
    /// The run's operands hold one solid each, so it joins no two solids of an
    /// operand and never asks this again.
    ///
    /// # Errors
    ///
    /// As [`Self::part`].
    pub(super) fn a_union_reads_apart(&self, pair: [SolidKey; 2]) -> Result<bool, BooleanError> {
        let [i, j] = pair.map(|solid| self.place(solid));
        let (p, records_a) = self.part(&[i])?;
        let (q, records_b) = self.part(&[j])?;
        let inputs = BooleanInputs {
            records_a,
            records_b,
        };
        let union = BooleanOp::Union;
        let run = boolean_op_given::<T>(
            union,
            &p,
            &q,
            &inputs,
            None,
            WallCuts::Settled,
            self.strategy,
            self.tol,
        );
        Ok(match run {
            Ok(BooleanResult::Body(out)) => super::nary::meet_nowhere(union, &out),
            Ok(BooleanResult::Empty) | Err(_) => false,
        })
    }

    fn census(&self) -> &[([SolidKey; 2], bool)] {
        self.census.get(|| {
            let records = crate::FinishedBody::records(self.body);
            T::census_at_rest(self.body, records, self.tol)
                .iter()
                .filter_map(|finding| {
                    let (a, b) = crate::census_uncleared_solids(self.body, finding)?;
                    let overlap = crate::census_interference_solids(self.body, finding).is_some();
                    Some(([a, b], overlap))
                })
                .collect()
        })
    }

    /// The records of the body within and between the solids at `at`, numbered
    /// as the body's.
    pub(super) fn records_of(&self, at: &[usize]) -> OperandRecords {
        let keep: Vec<SolidKey> = at.iter().map(|&k| self.solids[k]).collect();
        let of = |cell| crate::census_cell_solid(self.body, cell);
        let rows = self.records.rows().iter();
        rows.filter(|row| {
            let mut cells = row.contact.cells().into_iter().map(of);
            cells.all(|solid| solid.is_some_and(|s| keep.contains(&s)))
        })
        .copied()
        .collect()
    }

    /// The solids at `at` alone, in the body's keys, holding the records
    /// between and within them, and those records.
    ///
    /// # Errors
    ///
    /// [`BooleanError::ClassificationInvariant`] and
    /// [`BooleanError::ResultInvalid`] where solids carved out of the finished
    /// body do not finish, a kernel defect.
    pub(super) fn part(&self, at: &[usize]) -> Result<(T::Finished, OperandRecords), BooleanError> {
        let uncarved = || BooleanError::ClassificationInvariant {
            what: "a finished body's solids do not carve out of it",
        };
        let keep: Vec<SolidKey> = at.iter().map(|&k| self.solids[k]).collect();
        let records = self.records_of(at);
        let body = crate::carve::solids_alone(self.body, &keep).map_err(|_| uncarved())?;
        let held = records.records(&body, 0).map_err(|_| uncarved())?;
        // The accumulation's walls may still hold cuts that a later step
        // settles, and so do its solids'.
        let part = crate::Built::of(body)
            .with_wall_cuts(self.body.wall_cuts)
            .recording(held);
        let body = T::finish(part, self.tol).map_err(BooleanError::result_refused)?;
        Ok((body, records))
    }
}

/// **One run reads `body` whole, so no two of its solids may overlap within
/// `reach`**, the boxes of what it is run against ([`solid_boxes`]): a cut acts on its target
/// piece by piece, and a meet on both its operands
/// (`docs/DESIGN.md`, `[operations.operators]`), so material of the other
/// operand inside two solids is in the result with each, and one run holds it
/// once.
///
/// **A pair shown to be apart, or to touch and no more, leaves nothing on the
/// record** ([`try_candidate`]): nothing is built from it, so a member whose
/// boxes pass the pair by goes on as one that read it. It is shown so for every
/// member: a pair whose reading left anything open is not clear, whatever it
/// answered, and that counts a census that is open between two other solids. A
/// pair that is not clear refuses, so its name certifies no member whose boxes
/// pass it by.
///
/// # Errors
///
/// [`BooleanError::SolidsOverlap`] for the first pair that overlaps or is not
/// decided; [`SolidPairs::read`]'s.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: reads pairs through SolidPairs, no
// bracket of its own
pub(super) fn refuse_overlaps<T: Decide + Bounds + AtRestPolicy>(
    (operand, body, records): (Operand, &T::Finished, &OperandRecords),
    reach: &[Aabb],
    strategy: SweepStrategy,
    tol: Tol,
) -> Result<(), BooleanError> {
    if body.solids().nth(1).is_none() {
        return Ok(());
    }
    super::validate_carried(body, records, operand)?;
    let pairs = SolidPairs::<T>::of(body, records, strategy, tol)?;
    mark_search(OVERLAPS);
    for j in 0..pairs.solids.len() {
        for i in (0..j).filter(|&i| pairs.can_overlap([i, j], reach)) {
            let stands = try_candidate(OVERLAPS, [j, i], || {
                let stands = pairs.read([i, j])?;
                Ok::<_, BooleanError>((stands.candidate(), stands))
            })?;
            let unread = match stands {
                PairStands::Apart | PairStands::Touching => continue,
                PairStands::Overlapping => None,
                PairStands::Undecided(why) => Some(why),
            };
            return Err(BooleanError::SolidsOverlap {
                operand,
                solids: [pairs.solids[i], pairs.solids[j]],
                unread,
            });
        }
    }
    Ok(())
}

/// The box of each solid of `body`, for [`refuse_overlaps`].
///
/// # Errors
///
/// [`crate::SolidSeparation::of`]'s.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: SolidSeparation's boxes handed on; no
// bracket decides
pub(super) fn solid_boxes<T: Decide + Bounds + AtRestPolicy>(
    body: &crate::Body<T>,
    tol: Tol,
) -> Result<Vec<Aabb>, BooleanError> {
    let separation = crate::SolidSeparation::of(body, tol)?;
    let boxes = body.solids().map(|(solid, _)| separation.hull(solid));
    Ok(boxes.map(|b| b.unwrap_or_else(Aabb::poison)).collect())
}

/// Places joined into groups, each known by its least.
pub(super) struct Links(Vec<usize>);

impl Links {
    /// `n` places, each a group of its own.
    pub(super) fn new(n: usize) -> Self {
        Self((0..n).collect())
    }

    /// How many places it holds.
    pub(super) fn len(&self) -> usize {
        self.0.len()
    }

    /// The least place of `k`'s group.
    pub(super) fn root(&self, mut k: usize) -> usize {
        while self.0[k] != k {
            k = self.0[k];
        }
        k
    }

    /// Makes the groups of `x` and `y` one.
    pub(super) fn join(&mut self, x: usize, y: usize) {
        let (x, y) = (self.root(x), self.root(y));
        self.0[x.max(y)] = x.min(y);
    }

    /// Each group's places, in the order of its least.
    pub(super) fn groups(&self) -> Vec<Vec<usize>> {
        let mut out: std::collections::BTreeMap<usize, Vec<usize>> = Default::default();
        for k in 0..self.0.len() {
            out.entry(self.root(k)).or_default().push(k);
        }
        out.into_values().collect()
    }
}

#[cfg(test)]
mod solid_pairs_rows {
    #![allow(clippy::unwrap_used, clippy::panic)]

    use geom_core::Tol;
    use geom_core::k_stats::{Bracket, CandidateRead, Recorded};

    use super::{
        Aabb, BooleanError, OVERLAPS, Operand, OperandRecords, PairStands, SolidPairs,
        SweepStrategy, refuse_overlaps,
    };
    use crate::test_support::meeting::{Pose, posed_boxes};

    type Spans = [(f64, f64); 3];
    /// The pairs that a record names, with what each came to.
    type Names = Vec<(CandidateRead, [u32; 2])>;
    const UNIT: (f64, f64) = (0.0, 1.0);

    /// What [`refuse_overlaps`] of `solids` answers where the other operand reaches
    /// the span `x`, what it records, and the pairs it names. The bricks are
    /// turned about z, so that two that share a side have boxes that share more
    /// than a sheet.
    fn asked(solids: &[Spans], x: (f64, f64)) -> (Result<(), BooleanError>, Recorded, Names) {
        let tol = Tol::witness();
        let turned = Pose::turn("turned", [0.0, 0.0, 1.0], 0.65, [0.0; 3]);
        let body = posed_boxes("bricks", solids, &turned, tol);
        let corners = [(x.0, -9.0), (x.1, 9.0)].map(|(x, w)| geom_core::Point3::new(x, w, w));
        let reach = Aabb::from_points(corners).unwrap();
        let records = OperandRecords::default();
        let of = (Operand::A, &body, &records);
        let bracket = Bracket::open();
        let answer = refuse_overlaps::<f64>(of, &[reach], SweepStrategy::Realized, tol);
        let record = bracket.finish();
        let named = record.marks.iter().filter(|m| m.site == OVERLAPS.site());
        let named = named.filter_map(|m| m.candidate()).collect();
        (answer, record, named)
    }

    /// **A pair that touches leaves nothing, and the next that rests on the
    /// body's census leaves it whole**, as where it is asked alone. Red where
    /// the census is left with the pair that asks it first.
    #[test]
    fn a_later_pair_holds_the_census_that_a_clear_one_read_first() {
        let touch = [[UNIT, UNIT, UNIT], [(1.0, 2.0), UNIT, UNIT]];
        let (answer, record, named) = asked(&touch, (-9.0, 9.0));
        assert!(answer.is_ok() && named.is_empty(), "{answer:?} {named:?}");
        assert_eq!((record.verdicts.len(), record.escalations.len()), (0, 0));
        // It is read, and not passed by: read alone it decides.
        let bracket = Bracket::open();
        let tol = Tol::witness();
        let turned = Pose::turn("turned", [0.0, 0.0, 1.0], 0.65, [0.0; 3]);
        let body = posed_boxes("bricks", &touch, &turned, tol);
        let records = OperandRecords::default();
        let pairs = SolidPairs::<f64>::of(&body, &records, SweepStrategy::Realized, tol).unwrap();
        let reach = Aabb::from_points([-9.0, 9.0].map(|w| geom_core::Point3::new(w, w, w)));
        assert!(pairs.can_overlap([0, 1], &[reach.unwrap()]));
        assert!(matches!(pairs.read([0, 1]), Ok(PairStands::Touching)));
        assert!(!bracket.finish().verdicts.is_empty());

        let third = [touch[0], touch[1], [(1.5, 3.0), UNIT, UNIT]];
        let (all, after, named) = asked(&third, (-9.0, 9.0));
        // Past the first brick, whose corners end at `x = cos 0.65`.
        let (alone, first, alone_named) = asked(&third, (0.9, 9.0));
        for answer in [&all, &alone] {
            let overlap = matches!(
                answer,
                Err(BooleanError::SolidsOverlap { unread: None, .. })
            );
            assert!(overlap, "{answer:?}");
        }
        assert_eq!(named, [(CandidateRead::Stands, [2, 1])]);
        assert_eq!(named, alone_named);
        assert!(!after.verdicts.is_empty(), "the census is on the record");
        assert_eq!(after.verdicts, first.verdicts);
    }

    /// **A pair that touches is not clear while the census it rests on is open**,
    /// be it between two others: it is named undecided, and what is open is on
    /// the record for a split. So the refusal of the pair that is open, which
    /// comes after, never stands alone. Red where a clear answer drops what it
    /// left open.
    #[test]
    fn a_pair_that_touches_beside_an_open_one_is_not_clear() {
        let tol = Tol::witness();
        let gap = 2.0 + 4.0 * tol.eps();
        let solids = [
            [UNIT, UNIT, UNIT],
            [(1.0, 2.0), UNIT, UNIT],
            [(gap, 3.0), UNIT, UNIT],
        ];
        let (answer, record, named) = asked(&solids, (-9.0, 9.0));
        let unread = matches!(
            answer,
            Err(BooleanError::SolidsOverlap {
                unread: Some(_),
                ..
            })
        );
        assert!(unread, "{answer:?}");
        assert!(!record.escalations.is_empty(), "what is open is said");
        let undecided = |pair| (CandidateRead::Undecided, pair);
        assert_eq!(named, [undecided([1, 0]), undecided([2, 1])]);
    }

    /// **The four answers**, of bricks beside the unit cube with no record
    /// between the two: clear of it, on its side,
    /// through it, and four ε off its side.
    #[test]
    fn a_pair_of_solids_stands_in_one_of_four_ways() {
        let tol = Tol::witness();
        let gap = 1.0 + 4.0 * tol.eps();
        let stands = |x: (f64, f64)| {
            let cube = [(0.0, 1.0); 3];
            let pair = [cube, [x, (0.0, 1.0), (0.0, 1.0)]];
            let body = posed_boxes("a pair", &pair, &Pose::rest(), tol);
            let records = OperandRecords::default();
            let pairs = SolidPairs::<f64>::of(&body, &records, SweepStrategy::Realized, tol);
            pairs.unwrap().read([0, 1]).unwrap()
        };
        for (x, want) in [
            ((1.1, 2.0), "Apart"),
            ((1.0, 2.0), "Touching"),
            ((0.5, 2.0), "Overlapping"),
            ((gap, 2.0), "Undecided"),
        ] {
            let read = stands(x);
            let is = match read {
                PairStands::Apart => "Apart",
                PairStands::Touching => "Touching",
                PairStands::Overlapping => "Overlapping",
                PairStands::Undecided(_) => "Undecided",
            };
            assert_eq!(is, want, "{x:?}: {read:?}");
        }
    }
}
