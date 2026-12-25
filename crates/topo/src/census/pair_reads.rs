//! What the pair sweeps hand back, and the one door they hand it through.

use super::{PairFindings, UnreadPass};
use crate::entity::EntityId;
use crate::validate::ValidationError;
use geom_core::k_stats::{CandidateRead, SearchSite, read_candidate};

/// **What a run of the pair sweeps found** ([`super::sweep_pairs`]).
///
/// The fields are this module's, so a sweep has nowhere to put a finding
/// but [`Self::pair`], which reads each pair as its search's candidate and
/// sees what it left. So a run that comes back with no pair noted
/// ([`Self::unclean`]) decided every pair clear, whatever its sweeps are.
///
/// That it left nothing undecided rests on the sweeps: the door sees what
/// is decided while it reads, and not a decision taken before it. **So a
/// sweep decides nothing about a pair outside it.** What a sweep passes a
/// pair by on before it is topology (two cells that share an end, an edge
/// bounding the face), or a confirmed pair of faces that answers for it,
/// which decides nothing.
pub(super) struct PairReads {
    findings: Vec<ValidationError>,
    pass: UnreadPass,
    /// One cell of each pair not decided clear, where the run is asked only
    /// that.
    unclean: Option<Vec<EntityId>>,
}

impl PairReads {
    /// A run that reports what it finds.
    pub(super) fn reporting() -> Self {
        Self {
            findings: Vec::new(),
            pass: UnreadPass::default(),
            unclean: None,
        }
    }

    /// A run asked only which pairs are not decided clear
    /// ([`Self::unclean`]): each pair's decisions are held off the log.
    pub(super) fn noting() -> Self {
        Self {
            unclean: Some(Vec::new()),
            ..Self::reporting()
        }
    }

    /// **One pair's reading**, as a candidate of its search
    /// ([`read_candidate`]). `cells` are its two, which an escalation of the
    /// reading names. Returns whether it found anything, a finding held or
    /// answered for included.
    pub(super) fn pair(
        &mut self,
        cells: (EntityId, EntityId),
        (site, pair): (SearchSite, [usize; 2]),
        read: impl FnOnce(&mut PairFindings, &mut UnreadPass) -> CandidateRead,
    ) -> bool {
        let Self {
            findings,
            pass,
            unclean,
        } = self;
        let size = |findings: &Vec<_>, pass: &UnreadPass| {
            findings.len() + pass.answered.len() + pass.held.len()
        };
        let before = size(findings, pass);
        let read = |findings: &mut Vec<_>, pass: &mut UnreadPass| {
            let mut found = PairFindings::of(cells.0, cells.1);
            let came = read_candidate(site, pair, || {
                let came = read(&mut found, pass);
                (came, came)
            });
            findings.extend(found);
            // An unread pair is one finding however many touches of its
            // cells it answers for, each a pair of its own.
            findings.extend(pass.answer.take().filter(|e| {
                (super::mutant("kind") && !matches!(e, ValidationError::CensusUndecidable { .. }))
                    || !findings.contains(e)
            }));
            came
        };
        let Some(unclean) = unclean else {
            let _named = read(findings, pass);
            return size(findings, pass) > before;
        };
        let scope = geom_core::k_stats::Bracket::open();
        let came = read(findings, pass);
        let undecided = !scope.finish().escalations.is_empty();
        let found = size(findings, pass) > before;
        if found || undecided || came != CandidateRead::Clear {
            unclean.push(cells.0);
        }
        found
    }

    /// The findings, and what the unread pairs answered for and hold.
    pub(super) fn into_findings(self) -> (Vec<ValidationError>, UnreadPass) {
        (self.findings, self.pass)
    }

    /// One cell of each pair not decided clear, of a run that notes them
    /// ([`Self::noting`]).
    pub(super) fn unclean(self) -> Vec<EntityId> {
        self.unclean
            .unwrap_or_else(|| unreachable!("a run that reports is asked for its findings"))
    }
}
