//! **A ball enclosing a face** ([`face_ball`]), which the readers that lever
//! a carrier's data take, and a body's face regions, each read once
//! ([`FaceRegions`]), which the face-pair door holds each face against the
//! other's carrier over.

use std::collections::BTreeMap;
use std::sync::Arc;

use geom_brep::{ExtentBall, Reach, ScalarLanes};
use geom_core::Band;
use geom_core::k_stats::{Got, Replayable, replay_or_derive};

use crate::body::Body;
use crate::entity::FaceKey;
use crate::face_boxes::Subject;
pub(crate) use crate::face_reach::FaceRegionUnread;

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
    // cover-reader: two-sided — the face's cover ball is the consumed extent a reader levers a carrier's angular data over (the two planes' ball verdict, a glued pair's extent, the ladder's arm and cylinder data; not the face-pair door, which reads the face's region), and such a reader grants on either sign: Margin::levered is x times the arm, so a longer arm leaves Zero sooner and decides nonzero sooner; no cover refuses the pair; the class reading (one_record::region_bound) only raises its bound on a bigger ball
    let cover = crate::cover::face_cover(body, face, band).ok()?;
    ExtentBall::of_cover(&cover).readable()
}

/// **A body's face regions ([`crate::face_reach::face_region`]) at one
/// band, each read, and what its reading decides logged, once**, when it is
/// first needed, for a sweep that meets a face in many pairs. A search, whose
/// pairs come and go with their boxes, takes them with every asker's log whole
/// ([`Self::of_a_search`]). `pub` for the engine doors that take it
/// ([`crate::carrier_pair::held_pair_decided`]; `[topo.homes]`), and made only
/// in this crate.
#[derive(Debug)]
pub struct FaceRegions<'b, T: ScalarLanes> {
    of: Subject<'b, T>,
    band: Band,
    read: BTreeMap<FaceKey, Result<Arc<Reach<T>>, FaceRegionUnread>>,
    /// Each region's record, where every asker replays it.
    replayed: Option<BTreeMap<FaceKey, Replayable>>,
}

impl<'b, T: ScalarLanes> FaceRegions<'b, T> {
    /// The regions of `body`'s faces at `band`, none read yet, each logged at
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
    /// each region is read once, and every pair that asks for it leaves on the
    /// log what reading it afresh would. A clear pair takes its record with
    /// it, so a region logged at its first asker alone would be missing from
    /// the next pair's wherever that asker was clear, and which pair asks
    /// first depends on the boxes.
    #[must_use]
    pub(crate) fn of_a_search(body: &'b Body<T>, band: Band) -> Self {
        Self {
            replayed: Some(BTreeMap::new()),
            ..Self::of(body, band)
        }
    }

    /// The body whose faces' regions these are.
    pub(crate) fn body(&self) -> &'b Body<T> {
        self.of.body()
    }

    /// The band they are read at.
    pub(crate) fn band(&self) -> Band {
        self.band
    }

    /// [`crate::face_reach::face_region`] of `face`, a face of the body.
    ///
    /// # Errors
    ///
    /// As [`crate::face_reach::face_region`].
    pub(crate) fn region(&mut self, face: FaceKey) -> Result<Arc<Reach<T>>, FaceRegionUnread> {
        use crate::face_reach::face_region;
        let (body, band) = (self.of.body(), self.band);
        let Some(records) = &mut self.replayed else {
            return self
                .read
                .entry(face)
                .or_insert_with(|| match self.of.finishing() {
                    Some(finishing) => finishing.region(face, band),
                    None => face_region(body, face, band),
                })
                .clone();
        };
        // A region whose record does not stand here is read again, and that
        // reading is the one kept.
        let held = (self.read.get(&face).cloned())
            .zip(records.get(&face))
            .filter(|(_, record)| record.stands_here());
        match replay_or_derive(held, || face_region(body, face, band)) {
            Got::Held(region) => region,
            Got::Derived(region, record) => {
                self.read.insert(face, region.clone());
                records.insert(face, record);
                region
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

    /// **Check 12 and the merge scan read a face's region once, however
    /// many edges it has.** A cone cap meets its rim plane along two
    /// edges. The readings are counted by the first predicate that one
    /// decides, the nappe a rim edge is read on, so the test relies on
    /// neither sweep deciding that one elsewhere.
    #[test]
    fn a_sweep_reads_a_faces_region_once() {
        let tol = Tol::witness();
        let (mut body, cap) = cone_cap(0.5, 1.0, tol);
        let band = Band::linear(tol).unwrap();
        assert_eq!(body.proven_face(cap).half_edges().len(), 2);
        let region = decided(|| crate::face_reach::face_region(&body, cap, band));
        let shows = *region.first().expect("the premise: a reading shows");
        let count = |log: &[geom_core::Predicate]| log.iter().filter(|&&p| p == shows).count();
        let check = decided(|| crate::merge_faces::unmerged_pairs(&body, band, tol));
        let scan = decided(|| body.merge_coplanar_faces_unjoined(tol).unwrap());
        for (what, sweep) in [("check 12", check), ("the merge scan", scan)] {
            assert_eq!(count(&sweep), count(&region), "{what}");
        }
    }

    /// **A search's askers each leave what reading a region afresh does**, so
    /// a pair read clear, whose record goes with it, takes nothing from the
    /// next pair's. Red with a search's regions logged at the first asker
    /// alone.
    #[test]
    fn a_search_logs_a_region_at_every_asker() {
        use geom_core::k_stats::{CandidateRead, SearchSite, read_candidate};
        const SEARCH: SearchSite = SearchSite::new("a_region_search", "a cap, twice");
        let tol = Tol::witness();
        let (body, cap) = cone_cap(0.5, 1.0, tol);
        let band = Band::linear(tol).unwrap();
        let afresh = decided(|| crate::face_reach::face_region(&body, cap, band));
        assert!(!afresh.is_empty(), "the premise: a reading shows");
        for first in [CandidateRead::Clear, CandidateRead::Stands] {
            let mut regions = FaceRegions::of_a_search(&body, band);
            let mut ask = |j, read| {
                decided(|| read_candidate(SEARCH, [0, j], || (read, _ = regions.region(cap))))
            };
            ask(1, first);
            assert_eq!(ask(2, CandidateRead::Stands), afresh, "after {first:?}");
        }
    }
}
