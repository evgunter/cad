//! **A ball enclosing a face**, the region a verdict about its carrier is
//! consumed over ([`face_ball`]), and a body's, each read once
//! ([`FaceBalls`]).

use std::collections::BTreeMap;

use geom_brep::{ExtentBall, ScalarLanes};
use geom_core::Band;
use geom_core::k_stats::{Got, Replayable, replay_or_derive};

use crate::body::Body;
use crate::entity::FaceKey;
use crate::face_boxes::Subject;

/// **A face's consumed extent**: a ball enclosing every point of it, the
/// region over which a verdict about its carrier is consumed: its
/// cover's ball ([`crate::cover::face_cover`]), the carrier's met with
/// what its trim proves. `None` where `face`, the caller's key, does not
/// resolve, where the face has no cover, or where the ball does not
/// read. The face's surface is a link, and its miss panics (on an
/// at-rest operand by tier 1, mid-operation by
/// [`crate::live::OPERATORS_KEEP_LINKS`]).
pub(crate) fn face_ball<T: ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    band: Band,
) -> Option<ExtentBall<T>> {
    body.face(face)?;
    // cover-reader: two-sided — the face's cover ball is the consumed extent the carrier doors lever their tilts over, and they grant on either sign (one carrier on Zero, distinct on nonzero): Margin::levered is x times the arm, so a longer arm leaves Zero sooner and decides nonzero sooner; no cover refuses the pair; the class reading (one_record::region_bound) only raises its bound on a bigger ball
    let cover = crate::cover::face_cover(body, face, band).ok()?;
    ExtentBall::of_cover(&cover).readable()
}

/// **A body's face balls ([`face_ball`]) at one band, each read, and what
/// its reading decides logged, once**, when it is first needed, for a
/// sweep that meets a face in many pairs. A search, whose pairs come and go
/// with their boxes, takes them with every asker's log whole
/// ([`Self::of_a_search`]). `pub` for the engine door that
/// takes it ([`crate::carrier_pair::held_pair_decided`]; `[topo.homes]`), and
/// made only in this crate.
#[derive(Debug)]
pub struct FaceBalls<'b, T: ScalarLanes> {
    of: Subject<'b, T>,
    band: Band,
    read: BTreeMap<FaceKey, geom_core::work::Held<Option<ExtentBall<T>>>>,
    /// Each ball's record, where every asker replays it.
    replayed: Option<BTreeMap<FaceKey, Replayable>>,
}

impl<'b, T: ScalarLanes> FaceBalls<'b, T> {
    /// The balls of `body`'s faces at `band`, none read yet, each logged at
    /// its first asker alone. That is whole for a sweep over the body's own
    /// structure, as check 12's and the merge scan's over its edges: they
    /// ask in one order in every run, and no pair's record is dropped. A
    /// body being finished has them off its finish's covers.
    #[must_use]
    pub(crate) fn of(body: impl Into<Subject<'b, T>>, band: Band) -> Self {
        Self {
            of: body.into(),
            band,
            read: BTreeMap::new(),
            replayed: None,
        }
    }

    /// [`Self::of`] for a search ([`geom_core::k_stats::read_candidate`]):
    /// each ball is read once, and every pair that asks for it leaves on the
    /// log what reading it afresh would. A clear pair takes its record with
    /// it, so a ball logged at its first asker alone would be missing from
    /// the next pair's wherever that asker was clear, and which pair asks
    /// first depends on the boxes.
    #[must_use]
    pub(crate) fn of_a_search(body: &'b Body<T>, band: Band) -> Self {
        Self {
            replayed: Some(BTreeMap::new()),
            ..Self::of(body, band)
        }
    }

    /// The body whose faces' balls these are.
    pub(crate) fn body(&self) -> &'b Body<T> {
        self.of.body()
    }

    /// The band they are read at.
    pub(crate) fn band(&self) -> Band {
        self.band
    }

    /// [`face_ball`] of `face`.
    pub(crate) fn ball(&mut self, face: FaceKey) -> Option<ExtentBall<T>> {
        let (body, band) = (self.of.body(), self.band);
        let Some(records) = &mut self.replayed else {
            return *self
                .read
                .entry(face)
                .or_insert_with(|| {
                    geom_core::work::Held::here(|| match self.of.finishing() {
                        Some(finishing) => finishing.ball(face, band),
                        None => face_ball(body, face, band),
                    })
                })
                .read();
        };
        // A ball whose record does not stand here is read again, and that
        // reading is the one kept.
        let held = (self.read.get(&face).map(|ball| *ball.read()))
            .zip(records.get(&face))
            .filter(|(_, record)| record.stands_here());
        match replay_or_derive(held, || face_ball(body, face, band)) {
            Got::Held(ball) => ball,
            Got::Derived(ball, record) => {
                // Its record charges it.
                self.read.insert(face, geom_core::work::Held::here(|| ball));
                records.insert(face, record);
                ball
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use crate::test_support_fixtures::cone_cap;
    use geom_core::Tol;
    use geom_core::k_stats::Bracket;

    /// The predicates `work` decides, in order.
    fn decided<R>(work: impl FnOnce() -> R) -> Vec<geom_core::Predicate> {
        let bracket = Bracket::open();
        work();
        let recorded = bracket.finish();
        recorded.verdicts.iter().map(|v| v.predicate).collect()
    }

    /// **Check 12 and the merge scan read a face's ball once, however
    /// many edges it has.** A cone cap meets its rim plane along two
    /// edges. The readings are counted by the first predicate that one
    /// decides, the nappe a rim edge is read on, so the test relies on
    /// neither sweep deciding that one elsewhere.
    #[test]
    fn a_sweep_reads_a_faces_ball_once() {
        let tol = Tol::witness();
        let (mut body, cap) = cone_cap(0.5, 1.0, tol);
        let band = Band::linear(tol).unwrap();
        assert_eq!(body.proven_face(cap).half_edges().len(), 2);
        let ball = decided(|| face_ball(&body, cap, band));
        let shows = *ball.first().expect("the premise: a reading shows");
        let count = |log: &[geom_core::Predicate]| log.iter().filter(|&&p| p == shows).count();
        let check = decided(|| crate::merge_faces::unmerged_pairs(&body, band, tol));
        let scan = decided(|| body.merge_coplanar_faces_unjoined(tol).unwrap());
        for (what, sweep) in [("check 12", check), ("the merge scan", scan)] {
            assert_eq!(count(&sweep), count(&ball), "{what}");
        }
    }

    /// **A search's askers each leave what reading a ball afresh does**, so
    /// a pair read clear, whose record goes with it, takes nothing from the
    /// next pair's. Red with a search's balls logged at the first asker
    /// alone.
    #[test]
    fn a_search_logs_a_ball_at_every_asker() {
        use geom_core::k_stats::{CandidateRead, SearchSite, read_candidate};
        const SEARCH: SearchSite = SearchSite::new("a_ball_search", "a cap, twice");
        let tol = Tol::witness();
        let (body, cap) = cone_cap(0.5, 1.0, tol);
        let band = Band::linear(tol).unwrap();
        let afresh = decided(|| face_ball(&body, cap, band));
        assert!(!afresh.is_empty(), "the premise: a reading shows");
        for first in [CandidateRead::Clear, CandidateRead::Stands] {
            let mut balls = FaceBalls::of_a_search(&body, band);
            let mut ask = |j, read| {
                decided(|| read_candidate(SEARCH, [0, j], || (read, _ = balls.ball(cap))))
            };
            ask(1, first);
            assert_eq!(ask(2, CandidateRead::Stands), afresh, "after {first:?}");
        }
    }
}
