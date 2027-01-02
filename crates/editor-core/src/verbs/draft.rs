//! **The draft's slot join, pull reading, and refusal: its fold and its
//! sentence.**
//!
//! `Node::Draft` reads a selection of walls, a neutral plane and a pull,
//! and has one slot, its angle. The lowering (`crate::eval`'s
//! `wire_draft`) builds the [`verbs::Draft`] and calls its door through
//! the scalar's seam ([`topo::AtRestPolicy::draft_door`]), as the
//! shell's does ([`super::shell`], "The door value").
//!
//! A [`topo::DraftError`] carries lane scalars and names cells by kernel
//! key. [`fold_draft_error_at`] is its total fold to `f64`, arm by arm
//! with no wildcard, as the shell's is; [`say_refusal`] says it with
//! each cell under the name the operand's table holds for it.

use core::fmt;

use geom_core::Bounds;
use topo::{DraftError, EntityId, SayCell};
use verbs::ScalarParam;

use super::SlotJoin;
use super::shell::{BracketEnd, fold_replace_face_error};
use crate::eval::{Site, SiteEntry, SiteName};
use crate::node::SlotId;
use crate::spoken::{Sentence, Speaker};

/// The draft's join: the angle slot and the kernel parameter it is.
pub(crate) const DRAFT_SLOTS: SlotJoin = SlotJoin {
    size_slot: SlotId::DraftAngle,
    size_param: ScalarParam::DraftAngle,
};

/// **The `f64` witness of a draft refusal at any scalar**: each number
/// read at the bracket end that makes the refusal most true.
// sole-bounds: payload — the draft refusal's total fold to f64: each numeric field is read at the
// bracket end it declares and becomes an error field, displayed and tagged, never compared
pub(crate) fn fold_draft_error_at<T: Bounds>(error: DraftError<T>) -> DraftError<f64> {
    use BracketEnd::{Infimum, Supremum};
    use DraftError as E;
    let end: fn(T, BracketEnd) -> f64 = |x, end| match end {
        Infimum => geom_core::interval::certified_lo(x),
        Supremum => geom_core::interval::certified_hi(x),
    };
    match error {
        E::Band { error } => E::Band { error },
        E::NoWalls => E::NoWalls,
        E::WallStale { wall } => E::WallStale { wall },
        E::WallRepeated { wall } => E::WallRepeated { wall },
        E::NotPlanar { wall, kind } => E::NotPlanar { wall, kind },
        E::BlendSupport { wall, band } => E::BlendSupport { wall, band },
        E::NeighbourTangent {
            wall,
            neighbour,
            kind,
        } => E::NeighbourTangent {
            wall,
            neighbour,
            kind,
        },
        E::LeavesNeighbour {
            wall,
            neighbour,
            shallow,
        } => E::LeavesNeighbour {
            wall,
            neighbour,
            shallow,
        },
        E::NeighbourUnserved {
            wall,
            neighbour,
            kind,
            why,
        } => E::NeighbourUnserved {
            wall,
            neighbour,
            kind,
            why,
        },
        // Either sign refuses: the end farther from zero.
        E::Angle { angle } => {
            let (lo, hi) = (end(angle, Infimum), end(angle, Supremum));
            E::Angle {
                angle: if hi.abs() >= lo.abs() { hi } else { lo },
            }
        }
        E::ParallelToNeutral { wall } => E::ParallelToNeutral { wall },
        // The plane is at least this far off.
        E::PivotMissesWall { wall, gap } => E::PivotMissesWall {
            wall,
            gap: end(gap, Infimum),
        },
        E::FacesPull { wall } => E::FacesPull { wall },
        // The steepest the wall surely reaches.
        E::TooSteep {
            wall,
            steepest_sine,
        } => E::TooSteep {
            wall,
            steepest_sine: end(steepest_sine, Infimum),
        },
        E::MeetsNeutral { wall } => E::MeetsNeutral { wall },
        E::WallInPart { wall, left_out } => E::WallInPart { wall, left_out },
        E::Corner {
            vertex,
            walls,
            fault,
        } => E::Corner {
            vertex,
            walls,
            fault,
        },
        E::SweptPast {
            wall,
            neighbour,
            edge,
        } => E::SweptPast {
            wall,
            neighbour,
            edge,
        },
        E::Interfere { wall, moved, other } => E::Interfere { wall, moved, other },
        E::Passes { wall, feature } => E::Passes { wall, feature },
        E::PassEachOther { shell, other } => E::PassEachOther { shell, other },
        E::InterferenceUncertified {
            wall,
            moved,
            other,
            refusal,
        } => E::InterferenceUncertified {
            wall,
            moved,
            other,
            refusal,
        },
        E::BoundaryUnread { face, why } => E::BoundaryUnread { face, why },
        E::PassUnread { feature, error } => E::PassUnread { feature, error },
        E::RecordedTouch { wall, cell } => E::RecordedTouch { wall, cell },
        E::SharedPoint {
            wall,
            vertex,
            other,
        } => E::SharedPoint {
            wall,
            vertex,
            other,
        },
        E::Undecided {
            wall,
            question,
            source,
        } => E::Undecided {
            wall,
            question,
            source,
        },
        E::Restate { edge, error } => E::Restate {
            edge,
            error: Box::new(fold_replace_face_error(*error, end)),
        },
        E::Carry { refusal } => E::Carry { refusal },
        E::NotValid { findings } => E::NotValid { findings },
    }
}

/// **The refusal's sentence, each cell said by its document name**: the
/// kernel's one text ([`DraftError::say`]), with `site` read from
/// [`DraftError::site`] in the operand's table. A refusal that has a site
/// and whose text spells no cell is said at the first it names.
pub(crate) fn say_refusal(
    f: &mut Sentence,
    by: Speaker<'_>,
    error: &DraftError<f64>,
    site: &Site,
) -> fmt::Result {
    let mut said = InNames::new(by, error.site(), &site.entries);
    // reads-at: build — a node's refusal is read at the build that ran it
    let at = geom_brep::recourse::Reading::Build.into();
    error.say(&mut said, Some(at))?;
    let InNames { out, spelled, .. } = said;
    let named = site.entries.iter().find_map(|e| match &e.cited {
        SiteName::Named(name) => Some(name),
        SiteName::NotNamed { .. } => None,
    });
    match named {
        Some(name) if !spelled => {
            crate::say!(
                f,
                "the draft op refused at ",
                by.here().name(name),
                ": ",
                &out
            )
        }
        _ => crate::say!(f, "the draft op refused: ", &out),
    }
}

/// A sentence that says each cell by its name in the operand's table.
pub(super) struct InNames<'a> {
    /// What is written so far.
    pub(super) out: Sentence,
    by: Speaker<'a>,
    /// The kernel's site, whose keys `entries` names in order: faces, edges
    /// and vertices alone, each of which is one entry.
    keys: Vec<EntityId>,
    entries: &'a [SiteEntry],
    /// Whether the text spelled a cell.
    spelled: bool,
}

impl<'a> InNames<'a> {
    /// Nothing written yet, said by `by`, with `entries` read from `keys`.
    pub(super) fn new(by: Speaker<'a>, keys: Vec<EntityId>, entries: &'a [SiteEntry]) -> Self {
        Self {
            out: Sentence::new(),
            by,
            keys,
            entries,
            spelled: false,
        }
    }
}

impl fmt::Write for InNames<'_> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        fmt::Write::write_str(&mut self.out, s)
    }
}

impl SayCell for InNames<'_> {
    fn cell(&mut self, key: EntityId) -> fmt::Result {
        self.spelled = true;
        let entry = self
            .keys
            .iter()
            .position(|&k| k == key)
            .and_then(|i| self.entries.get(i));
        match entry.map(|e| &e.cited) {
            Some(SiteName::Named(name)) => self.out.name(self.by.here().name(name)),
            // No name to say it by, so by what it is.
            Some(SiteName::NotNamed { .. }) | None => fmt::Write::write_str(
                &mut self.out,
                match key {
                    EntityId::Edge(_) => "an edge with no name",
                    EntityId::Vertex(_) => "a vertex with no name",
                    _ => "a face with no name",
                },
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use verbs::VerbKind;

    /// The draft's join names the draft's own scalar parameter.
    #[test]
    fn the_slot_join_names_the_drafts_parameter() {
        assert_eq!(DRAFT_SLOTS.size_param.verb(), VerbKind::Draft);
        assert_eq!(DRAFT_SLOTS.size_slot, SlotId::DraftAngle);
    }

    /// **Which end each number reports**: the angle farther from zero,
    /// the gap and the steepest reach at their least.
    #[test]
    #[allow(clippy::panic)]
    fn the_interval_witness_reports_the_end_each_field_declares() {
        use geom_core::Interval;
        let wall = topo::FaceKey::default();
        let at = |lo, hi| Interval::from_bounds(lo, hi);
        for (angle, want) in [(at(1.6, 1.7), 1.7), (at(-1.7, -1.6), -1.7)] {
            let DraftError::Angle { angle } = fold_draft_error_at(DraftError::Angle { angle })
            else {
                panic!("the arm moved")
            };
            assert_eq!(angle, want);
        }
        let DraftError::PivotMissesWall { gap, .. } =
            fold_draft_error_at(DraftError::PivotMissesWall {
                wall,
                gap: at(0.2, 0.3),
            })
        else {
            panic!("the arm moved")
        };
        assert_eq!(gap, 0.2);
        let DraftError::TooSteep { steepest_sine, .. } =
            fold_draft_error_at(DraftError::TooSteep {
                wall,
                steepest_sine: at(0.4, 0.5),
            })
        else {
            panic!("the arm moved")
        };
        assert_eq!(steepest_sine, 0.4);
    }
}
