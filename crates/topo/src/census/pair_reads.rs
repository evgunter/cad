//! What the pair sweeps hand back, and the one door they hand it through.

use super::UnreadPass;
use crate::entity::EntityId;
use crate::validate::ValidationError;

/// **What a run of the pair sweeps found** ([`super::sweep_pairs`]).
///
/// The fields are this module's, so a sweep has nowhere to put a finding
/// but [`Self::pair`], which sees what each pair left. So a run that comes
/// back with no pair noted ([`Self::unclean`]) found nothing and left
/// nothing undecided, whatever its sweeps are.
pub(super) struct PairReads {
    findings: Vec<ValidationError>,
    pass: UnreadPass,
    /// One cell of each pair that found something or escalated, where the
    /// run is asked only that.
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

    /// A run asked only which pairs found something or escalated
    /// ([`Self::unclean`]): each pair's decisions are held off the log.
    pub(super) fn noting() -> Self {
        Self {
            unclean: Some(Vec::new()),
            ..Self::reporting()
        }
    }

    /// **One pair's reading**, `cell` one of its two; whether it found
    /// anything, a finding held or answered for included.
    pub(super) fn pair(
        &mut self,
        cell: EntityId,
        read: impl FnOnce(&mut Vec<ValidationError>, &mut UnreadPass),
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
        let Some(unclean) = unclean else {
            read(findings, pass);
            return size(findings, pass) > before;
        };
        let scope = geom_core::k_stats::Bracket::open();
        read(findings, pass);
        let undecided = !scope.finish().escalations.is_empty();
        let found = size(findings, pass) > before;
        if found || undecided {
            unclean.push(cell);
        }
        found
    }

    /// The findings, and what the unread pairs answered for and hold.
    pub(super) fn into_findings(self) -> (Vec<ValidationError>, UnreadPass) {
        (self.findings, self.pass)
    }

    /// One cell of each pair that found something or escalated, of a run
    /// that notes them ([`Self::noting`]).
    pub(super) fn unclean(self) -> Vec<EntityId> {
        self.unclean
            .unwrap_or_else(|| unreachable!("a run that reports is asked for its findings"))
    }
}
