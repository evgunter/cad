//! **What a claim about a mould answers** (DRAFT-DESIGN DR6): that a body
//! releases along a pull ([`crate::Claim::Releases`]), and that faces have
//! a least draft ([`crate::Claim::LeastDraft`]).
//!
//! The kernel decides both ([`topo::releases_along`],
//! [`topo::least_draft`]). A verdict here is its answer with every face
//! under its document name, every point in the body's space, and every
//! number at the end of its bracket that the answer is certain of. Each has
//! three states, and the third is no pass: [`ReleaseVerdict::holds`] and
//! [`DraftVerdict::holds`] are `None` for it.
//!
//! A claim that asks nothing, since it is of no face or at no angle a face
//! can lean by, is no verdict but a failed node ([`LeastDraftRefusal`]).

use core::fmt;

use geom_core::{Bounds, Dimension, Point3};
use topo::{Body, Bracket, DraftUndecided, EntityId, FaceKey, LeastDraft, Release, Unproven};

use crate::Sentence;
use crate::eval::{Framed, SiteName};
use crate::measure::state_label;
use crate::names::{EntityKey, EntityRef, NameTable};
use crate::sentence::Recourse;
use crate::spoken::{Say, Speaker};

/// **A face a verdict tells**: its key in the body the claim reads, and its
/// name in that body's table.
#[derive(Debug, Clone, PartialEq)]
pub struct ClaimedFace {
    /// The face, in the body the claim reads.
    pub key: FaceKey,
    /// Its name, or why it has none.
    pub cited: SiteName,
}

/// **Whether a body releases along a pull.**
#[derive(Debug, Clone, PartialEq)]
pub enum ReleaseVerdict {
    /// It does.
    Releases,
    /// It does not: this line shows it.
    Undercut(ReleaseUndercut),
    /// Neither was shown.
    NotDecided {
        /// Why the faces that lean against the pull did not prove it.
        against: ReleaseUnproven,
        /// Why the faces that lean with it did not.
        with: ReleaseUnproven,
    },
    /// It was not asked: this build's scalar cannot certify, and the
    /// question is a certified one. The claim is answered where the
    /// document is evaluated at one that can.
    NeedsCertifyingLane {
        /// The scalar this build ran at ([`geom_core::Real::NAME`]).
        scalar: &'static str,
    },
}

/// **A line along the pull that leaves a body and enters it again**
/// ([`topo::Undercut`]), in the pull's direction.
#[derive(Debug, Clone, PartialEq)]
pub struct ReleaseUndercut {
    /// The face it leaves by.
    pub leaves: ClaimedFace,
    /// Where, in the body's space.
    pub from: [f64; 3],
    /// The face it enters again by.
    pub enters: ClaimedFace,
    /// Where, in the body's space.
    pub to: [f64; 3],
    /// How far apart the two are at least, in metres: on this line, which
    /// need not be where the body overhangs the most.
    pub gap: f64,
    /// A distance within which every other line along the pull leaves and
    /// enters again too, in metres.
    pub reach: f64,
}

/// Why the faces that lean one way did not prove a release.
#[derive(Debug, Clone, PartialEq)]
pub struct ReleaseUnproven {
    /// The kernel's reason.
    pub why: Unproven,
    /// The faces it is about, in the reason's order; none where it is about
    /// all that lean that way.
    pub faces: Vec<ClaimedFace>,
}

/// **Whether faces lean from a pull by at least an angle.**
#[derive(Debug, Clone, PartialEq)]
pub enum DraftVerdict {
    /// Every one does, at every point.
    Drafted,
    /// This one does not.
    Short(DraftShort),
    /// None is shown short, and this one is not shown to hold.
    NotDecided {
        /// The face.
        face: ClaimedFace,
        /// The kernel's reason.
        why: DraftUndecided<f64>,
    },
}

/// **A face that leans by less than was asked** ([`topo::ShortFace`]).
#[derive(Debug, Clone, PartialEq)]
pub struct DraftShort {
    /// The face.
    pub face: ClaimedFace,
    /// The point of it that leans the least, of those read, in the body's
    /// space.
    pub at: [f64; 3],
    /// The angle it leans by there, in radians: no more than this.
    pub lean: f64,
    /// How far sideways it falls behind the asked angle, in metres.
    pub behind: Bracket<f64>,
    /// How tall the part of it that falls behind is, along the pull, in
    /// metres.
    pub tall: Bracket<f64>,
}

/// **A least draft that asks nothing**, which fails its node.
#[derive(Debug, Clone, PartialEq)]
pub enum LeastDraftRefusal {
    /// It is claimed of no face, of which any draft would hold. The edit
    /// and load doors refuse such a selection
    /// ([`crate::SelectionFault::Count`]), and this holds the evaluation to
    /// the same.
    NoFaces,
    /// It asks an angle that no least draft is asked at.
    Angle(topo::AskedDraft<f64>),
}

// sole-bounds: payload — the end of its enclosure that each number a verdict carries is certain at,
// displayed and tagged, never compared
/// No less than this.
fn least<T: Bounds>(x: T) -> f64 {
    geom_core::interval::certified_lo(x)
}

// sole-bounds: payload — as `least`
/// No more than this.
fn most<T: Bounds>(x: T) -> f64 {
    geom_core::interval::certified_hi(x)
}

// sole-bounds: payload — as `least` and `most`
fn bracket<T: Bounds>(x: &Bracket<T>) -> Bracket<f64> {
    Bracket {
        below: least(x.below),
        above: most(x.above),
    }
}

// sole-bounds: payload — a point told and drawn, never compared
/// `p`, at the middle of its enclosure.
fn at<T: Bounds>(p: Point3<T>) -> [f64; 3] {
    let middle = |x: T| geom_core::bracket_mid((least(x), most(x)));
    [middle(p.x), middle(p.y), middle(p.z)]
}

/// **The body a claim reads**, as its verdict tells faces and points of it.
pub(crate) struct ClaimedBody<'a, T: topo::AtRestPolicy> {
    /// The body in its space.
    pub(crate) operand: &'a Framed<T>,
    /// Its names.
    pub(crate) table: &'a NameTable,
    /// The body whose keys the kernel cites.
    pub(crate) body: &'a Body<T>,
}

// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: a lowering's own answer at the
// boolean lane's header; each number the kernel decided on is read off its enclosure to be told,
// and none is compared
impl<T: topo::AtRestPolicy + Bounds> ClaimedBody<'_, T> {
    fn face(&self, key: FaceKey) -> ClaimedFace {
        let entity = EntityRef {
            body: 0,
            key: EntityKey::Face(key),
        };
        ClaimedFace {
            key,
            cited: match self.table.name_of(&entity) {
                Some(name) => SiteName::Named(name.clone()),
                None => SiteName::NotNamed {
                    key: EntityId::Face(key),
                    why: if self.body.face(key).is_some() {
                        crate::eval::NotNamed::Unnamed
                    } else {
                        crate::eval::NotNamed::Minted
                    },
                },
            },
        }
    }

    fn point(&self, p: Point3<T>) -> [f64; 3] {
        at(self.operand.point_in_space(p))
    }

    fn unproven(&self, why: Unproven) -> ReleaseUnproven {
        let faces = match &why {
            Unproven::Unread { face, .. }
            | Unproven::Unsettled { face }
            | Unproven::NotConvex { face }
            | Unproven::Uncounted { face } => vec![self.face(*face)],
            Unproven::Several { faces } => faces.iter().map(|&f| self.face(f)).collect(),
            Unproven::Together => Vec::new(),
        };
        ReleaseUnproven { why, faces }
    }

    /// The kernel's answer of a release, told.
    pub(crate) fn release(&self, answer: Release<T>) -> ReleaseVerdict {
        match answer {
            Release::Proven => ReleaseVerdict::Releases,
            Release::Refuted(found) => ReleaseVerdict::Undercut(ReleaseUndercut {
                leaves: self.face(found.leaves),
                from: self.point(found.from),
                enters: self.face(found.enters),
                to: self.point(found.to),
                gap: least(found.gap),
                reach: least(found.reach),
            }),
            Release::NotDecided { against, with } => ReleaseVerdict::NotDecided {
                against: self.unproven(against),
                with: self.unproven(with),
            },
        }
    }

    /// The kernel's answer of a least draft, told.
    pub(crate) fn least_draft(&self, answer: LeastDraft<T>) -> DraftVerdict {
        match answer {
            LeastDraft::Held => DraftVerdict::Drafted,
            LeastDraft::Short(short) => DraftVerdict::Short(DraftShort {
                face: self.face(short.face),
                at: self.point(short.at),
                lean: geom_core::Real::asin(most(short.sine).clamp(0.0, 1.0)),
                behind: bracket(&short.short),
                tall: bracket(&short.tall),
            }),
            LeastDraft::NotDecided { face, why } => DraftVerdict::NotDecided {
                face: self.face(face),
                why: match why {
                    DraftUndecided::Unread(why) => DraftUndecided::Unread(why),
                    DraftUndecided::Unsettled(short) => DraftUndecided::Unsettled(bracket(&short)),
                },
            },
        }
    }
}

impl LeastDraftRefusal {
    // sole-bounds: payload — a refused angle, told
    /// The kernel's refusal of an angle, at the end of its enclosure that
    /// is out of range.
    pub(crate) fn angle<T: Bounds>(refused: topo::AskedDraft<T>) -> Self {
        let (lo, hi) = (least(refused.angle), most(refused.angle));
        Self::Angle(topo::AskedDraft {
            angle: if lo < 0.0 { lo } else { hi },
        })
    }
}

impl ReleaseVerdict {
    /// Whether the claim holds; `None` where it was not decided.
    #[must_use]
    pub fn holds(&self) -> Option<bool> {
        match self {
            Self::Releases => Some(true),
            Self::Undercut(_) => Some(false),
            Self::NotDecided { .. } | Self::NeedsCertifyingLane { .. } => None,
        }
    }

    /// The verdict's state as a word, for reports.
    #[must_use]
    pub fn label(&self) -> &'static str {
        state_label(self.holds(), "NotDecided")
    }
}

impl DraftVerdict {
    /// Whether the claim holds; `None` where it was not decided.
    #[must_use]
    pub fn holds(&self) -> Option<bool> {
        match self {
            Self::Drafted => Some(true),
            Self::Short(_) => Some(false),
            Self::NotDecided { .. } => None,
        }
    }

    /// The verdict's state as a word, for reports.
    #[must_use]
    pub fn label(&self) -> &'static str {
        state_label(self.holds(), "NotDecided")
    }
}

impl Say for ClaimedFace {
    fn say(&self, f: &mut Sentence, by: Speaker<'_>) -> fmt::Result {
        match &self.cited {
            SiteName::Named(name) => f.name(by.here().name(name)),
            SiteName::NotNamed { .. } => fmt::Write::write_str(f, "a face with no name"),
        }
    }
}

fn length(x: f64) -> impl fmt::Display {
    geom_core::prose::computed(&x, Dimension::Length)
}

impl Say for ReleaseUnproven {
    fn say(&self, f: &mut Sentence, by: Speaker<'_>) -> fmt::Result {
        write!(f, "{}", self.why)?;
        for (i, face) in self.faces.iter().enumerate() {
            fmt::Write::write_str(f, if i == 0 { ": " } else { " and " })?;
            face.say(f, by)?;
        }
        Ok(())
    }
}

impl Say for ReleaseVerdict {
    fn say(&self, f: &mut Sentence, by: Speaker<'_>) -> fmt::Result {
        match self {
            Self::Releases => fmt::Write::write_str(f, "the body releases along the pull"),
            Self::Undercut(found) => {
                fmt::Write::write_str(
                    f,
                    "the body does not release: a line along the pull leaves it by ",
                )?;
                found.leaves.say(f, by)?;
                fmt::Write::write_str(f, " and enters it again by ")?;
                found.enters.say(f, by)?;
                write!(
                    f,
                    ", {} on, and so does every such line within {} of it",
                    length(found.gap),
                    length(found.reach)
                )
            }
            Self::NotDecided { against, with } => {
                fmt::Write::write_str(
                    f,
                    "whether the body releases is not decided. Of the faces that lean against \
                     the pull, ",
                )?;
                against.say(f, by)?;
                fmt::Write::write_str(f, ". Of those that lean with it, ")?;
                with.say(f, by)
            }
            Self::NeedsCertifyingLane { scalar } => write!(
                f,
                "whether the body releases is not decided: the {scalar} scalar cannot certify \
                 it. {}",
                Recourse("read the claim where the document is evaluated at f64")
            ),
        }
    }
}

impl Say for DraftVerdict {
    fn say(&self, f: &mut Sentence, by: Speaker<'_>) -> fmt::Result {
        match self {
            Self::Drafted => fmt::Write::write_str(f, "every face has the draft"),
            Self::Short(short) => {
                short.face.say(f, by)?;
                write!(
                    f,
                    " leans by {} where it leans the least, and falls {} behind the draft",
                    geom_core::prose::computed(&short.lean, Dimension::Angle),
                    length(short.behind.below)
                )
            }
            Self::NotDecided { face, why } => {
                fmt::Write::write_str(f, "whether ")?;
                face.say(f, by)?;
                write!(f, " has the draft is not decided: {why}")
            }
        }
    }
}

impl fmt::Display for LeastDraftRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoFaces => write!(
                f,
                "the least draft is claimed of no face. {}",
                Recourse("select the faces, or claim it of the whole body")
            ),
            Self::Angle(refused) => {
                write!(f, "{refused}. {}", Recourse("ask an angle in that range"))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::LeastDraftRefusal;
    use geom_core::Interval;

    /// **A refused angle is told by its end that is out of range**: a
    /// negative one by its least, and one past a right angle by its most.
    #[test]
    fn a_refused_angle_is_told_by_its_end_that_is_out_of_range() {
        for (lo, hi, told) in [(-0.2, 0.1, -0.2), (1.5, 1.7, 1.7)] {
            let angle = Interval::from_bounds(lo, hi);
            let refused = LeastDraftRefusal::angle(topo::AskedDraft { angle });
            assert_eq!(
                refused,
                LeastDraftRefusal::Angle(topo::AskedDraft { angle: told })
            );
        }
    }
}
