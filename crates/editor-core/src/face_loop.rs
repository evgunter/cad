//! **A face's own loop, held by a profile drawn on that face**
//! ([`crate::LoopEntry::OfFace`]; `names/README.md`, N1 "a face's own
//! loop" and N5). The loop is read off the face's body at each evaluation
//! and lowered to steps of the lattice, each on its edge's own carrier
//! (`crate::eval`'s `wire::face_loop`). What each piece is named by is the
//! edge that it came from, so the lowering hands that on beside each step
//! ([`FaceSide`]).

use crate::doc::Doc;
use crate::names::{NameRef, ProfileEdgeRef, ProfileVertexRef};
use crate::pose::PoseDef;
use crate::spoken::Said;
use crate::var::VarDef;
use crate::{OperandSlot, VarId};
use profile::Step;

geom_core::decisions! {
    /// **What lowering a face's loop decides of its own.**
    pub enum FaceLoopRead {
        /// Which way a circle's or an ellipse's axis points, toward the
        /// sketch's normal or away: `±1` by construction, so its sign is
        /// the whole answer.
        Winding,
    }
}

/// **One side of a face's loop, as a sweep names what it builds over it**:
/// what a kernel step that draws a piece of the loop came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FaceSide {
    /// The side ([`ProfileEdgeRef::Edge`]).
    pub(crate) edge: ProfileEdgeRef,
    /// The corner it leaves ([`ProfileVertexRef::Between`]).
    pub(crate) corner: ProfileVertexRef,
    /// The sides that a wall over this one is named by: the side itself,
    /// or, where its edge is several that an operation joined, each of
    /// those, so a wall over them all keeps its name as they are joined.
    pub(crate) of: Vec<ProfileEdgeRef>,
}

/// **A face's loop, lowered at one evaluation's scalar**.
#[derive(Debug, Clone)]
pub struct FaceLoopSteps<T: geom_core::Real> {
    /// The steps, in drawing order.
    pub(crate) steps: Vec<Step<T>>,
    /// Per step, the side it draws; `None` for a step that draws nothing.
    pub(crate) sides: Vec<Option<FaceSide>>,
}

/// **Which of the face's loops** an entry holds, as a refusal says it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaceLoopKind {
    /// The outline.
    Outline,
    /// A hole.
    Hole,
}

/// **What an edge is to a profile that may take a loop of the face it is
/// drawn on** ([`crate::eval::loop_at_edge`]). A loop to take is one the
/// profile does not hold, so what is written from this holds none twice.
#[derive(Debug, Clone, PartialEq)]
pub enum LoopAtEdge<R> {
    /// No edge of the face the profile is drawn on, or the profile is drawn
    /// on no face.
    NotOnTheFace,
    /// The edge is on a loop of the face that the profile holds.
    Held {
        /// The written loop that holds it.
        loop_: u32,
        /// Which of the face's loops it is.
        of: FaceLoopKind,
    },
    /// The edge is on this loop of the face, which the profile does not
    /// hold: a hole is held by the edge itself.
    Free(crate::FaceLoop<R>),
}

/// **Why which loop an edge lies on could not be read**
/// ([`crate::eval::loop_at_edge`]).
#[derive(Debug, Clone)]
pub enum LoopAtEdgeError {
    /// The edge does not lower in the document.
    Lower(Box<crate::EditError>),
    /// The face or the edge does not read against the evaluation.
    Read(Box<crate::NodeErrorKind>),
    /// The edge is on the face, and its name is on another edge too, which
    /// is in another loop or off the face: the refusal of the name as one
    /// edge (`names/README.md`, N5).
    Tied(Box<crate::NodeErrorKind>),
    /// The edge is on the face, and picks out no one loop of it.
    NoOneLoop(Box<FaceLoopFault>),
}

impl LoopAtEdgeError {
    /// Whether the edge is on the face all the same.
    #[must_use]
    pub fn is_on_the_face(&self) -> bool {
        match self {
            Self::Tied(_) | Self::NoOneLoop(_) => true,
            Self::Lower(_) | Self::Read(_) => false,
        }
    }
}

impl crate::Say for LoopAtEdgeError {
    fn say(&self, f: &mut crate::Sentence, by: crate::Speaker<'_>) -> core::fmt::Result {
        match self {
            Self::Lower(error) => crate::say!(f, Said(&**error, by)),
            Self::Read(error) | Self::Tied(error) => crate::say!(f, Said(&**error, by)),
            Self::NoOneLoop(fault) => crate::say!(f, Said(&**fault, by)),
        }
    }
}

/// **Why a face's own loop, held by a profile, refused**, naming the loop.
/// It is written in one step, step 0.
#[derive(Debug, Clone, PartialEq)]
pub struct FaceLoopRefusal {
    /// The written loop.
    pub loop_: u32,
    /// Which of the face's loops it holds.
    pub of: FaceLoopKind,
    /// Why.
    pub fault: FaceLoopFault,
}

/// What [`FaceLoopRefusal`] refuses.
#[derive(Debug, Clone, PartialEq)]
pub enum FaceLoopFault {
    /// The profile is not drawn on a face's chart, so there is no face
    /// whose loop it is.
    NotOnAFace,
    /// The hole's edge is selected on another body than the face.
    OtherBody,
    /// The loop was resolved outside an evaluation, which alone reads the
    /// face's body.
    Unevaluated,
    /// The hole's edge is on the face's outline.
    OnTheOutline,
    /// No edge of the face is the hole's edge, or part of it.
    NotOnTheFace,
    /// What is left of the hole's edge lies in several loops of the face.
    SeveralLoops {
        /// How many.
        loops: usize,
    },
    /// Part of what is left of the hole's edge is on the face, and part is
    /// not.
    PartlyOff,
    /// An operation cut the hole's edge and did not say where every
    /// stretch of it went.
    Unfollowed,
    /// A side of the loop runs along a curve no step of a profile draws.
    Curve {
        /// The curve's kind.
        kind: geom::CurveKind,
    },
    /// A side's curve cannot be read back off the body.
    Unread(topo::readback::ReadbackError),
    /// A joint of the loop does not read as a corner, a smooth joint or a
    /// cusp.
    Joint {
        /// The face's body, whose names the two sides' are.
        read: VarId,
        /// The side that arrives at the joint, and the one that leaves it.
        between: [NameRef; 2],
        /// Why it does not read; boxed, so a refusal stays small.
        why: Box<topo::LoopJointRefusal>,
    },
    /// Which way a round side turns cannot be told.
    Winding(geom_core::Indeterminate),
    /// Every joint of the loop is a cusp, and a profile's loop starts at
    /// none.
    AllCusps,
    /// This evaluation reads other sides, or another order of them, than
    /// the pass at the document's own values, which chose the profile's
    /// structure.
    AnotherWalk,
}

impl core::fmt::Display for FaceLoopKind {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::Outline => "the face's outline",
            Self::Hole => "a hole of the face",
        })
    }
}

impl crate::Say for FaceLoopRefusal {
    fn say(&self, f: &mut crate::Sentence, by: crate::Speaker<'_>) -> core::fmt::Result {
        crate::say!(
            f,
            format_args!("loop {} step 0 ({}): ", self.loop_, self.of),
            Said(&self.fault, by)
        )
    }
}

/// Its sentence, each id by its tag ([`crate::Speaker::TAG`]).
impl core::fmt::Display for FaceLoopRefusal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, crate::Speaker::TAG, f)
    }
}

impl core::error::Error for FaceLoopRefusal {}

/// What a joint that does not read is, between the sides `a` and `b` of the
/// loop, and the way on.
fn say_joint(
    f: &mut crate::Sentence,
    (a, b): (crate::SaidName<'_>, crate::SaidName<'_>),
    why: &topo::LoopJointRefusal,
) -> &'static str {
    use topo::LoopJointRefusal as J;
    let clearly = "take a loop whose sides meet clearly at a corner or clearly smoothly";
    let corner = |f: &mut crate::Sentence, a, b| {
        let _ = crate::say!(f, "where ", a, " meets ", b, ", ");
    };
    match *why {
        J::Valence { valence, .. } if valence > 3 => {
            corner(f, a, b);
            let _ = f.write_str(
                "another edge, often a fillet's, ends at that corner, so how the loop turns does \
                 not read",
            );
            "draw this loop's sides, or draw on the body before that edge was made"
        }
        J::Valence { valence, .. } => {
            corner(f, a, b);
            let _ = write!(
                f,
                "the body has {valence} edges and not 3, so no edge between the two walls says \
                 whether the loop turns"
            );
            "draw this loop's sides"
        }
        J::PassedTwice { .. } => {
            let _ = crate::say!(f, "the loop runs along ", a, " both ways");
            "take a loop that runs along each of its sides once"
        }
        J::Undecided { class, .. } => {
            corner(f, a, b);
            let _ = f.write_str(match class {
                geom_brep::WedgeClass::End { .. } => {
                    "the two walls close on each other, in a cusp or a slit"
                }
                geom_brep::WedgeClass::Lamina => "the two walls lie on each other",
                geom_brep::WedgeClass::Crease
                | geom_brep::WedgeClass::Seam { .. }
                | geom_brep::WedgeClass::Mixed(_)
                | geom_brep::WedgeClass::InBand(_) => {
                    "the two walls meet neither clearly at a crease nor clearly smoothly"
                }
            });
            clearly
        }
        J::Unread { .. } => {
            corner(f, a, b);
            let _ = f.write_str("the edge between the two walls has no curve or no reach to read");
            clearly
        }
        J::NoFace { .. } => unreachable!("the loop was read off the face"),
    }
}

impl crate::Say for FaceLoopFault {
    fn say(&self, f: &mut crate::Sentence, by: crate::Speaker<'_>) -> core::fmt::Result {
        use crate::sentence::Recourse;
        let recourse = match self {
            Self::NotOnAFace => {
                f.write_str("the profile is not drawn on a face")?;
                "draw the profile on the chart of the face whose loop it takes"
            }
            Self::OtherBody => {
                f.write_str("the hole's edge is an edge of another body than the face")?;
                "name an edge of the face the profile is drawn on"
            }
            Self::Unevaluated => {
                f.write_str("the loop is read off the face's body, which only an evaluation has")?;
                "evaluate the document to read the loop"
            }
            Self::OnTheOutline => {
                f.write_str("the edge is on the face's outline, and not on a hole")?;
                "take the outline, or name an edge of the hole"
            }
            Self::NotOnTheFace => {
                f.write_str("the edge is no edge of the face the profile is drawn on")?;
                "name an edge of the hole"
            }
            Self::SeveralLoops { loops } => {
                write!(
                    f,
                    "the edge was cut, and what is left of it lies in {loops} loops of the face"
                )?;
                "name an edge that is in the one hole you mean"
            }
            Self::PartlyOff => {
                f.write_str(
                    "the edge was cut, and part of what is left of it is no longer on the face",
                )?;
                "name an edge that is in the one hole you mean"
            }
            Self::Unfollowed => {
                f.write_str(
                    "the edge was cut, and the operation that cut it does not say where every \
                     part went",
                )?;
                "name an edge that the hole has now"
            }
            Self::Curve { kind } => {
                write!(
                    f,
                    "a side runs along a {} curve, which no profile step draws",
                    kind.name()
                )?;
                "take a loop of straight, circular and elliptical sides"
            }
            Self::Unread(why) => {
                write!(f, "a side's curve cannot be read back: {why}")?;
                "rebuild the body the face is on"
            }
            Self::Joint {
                read,
                between: [a, b],
                why,
            } => {
                let by = by.through(*read);
                say_joint(f, (by.name(a), by.name(b)), why)
            }
            Self::Winding(why) => {
                write!(
                    f,
                    "which way a round side turns cannot be told ({})",
                    why.payload()
                )?;
                "narrow the range the variables are read over"
            }
            Self::AllCusps => {
                f.write_str("the loop turns back on itself at every joint")?;
                "take a loop with a corner or a smooth joint"
            }
            Self::AnotherWalk => {
                f.write_str(
                    "over these values the face's loop has other sides than at the document's own",
                )?;
                "narrow the range the variables are read over"
            }
        };
        write!(f, ". {}", Recourse(recourse))
    }
}

/// Its sentence, each id by its tag ([`crate::Speaker::TAG`]).
impl core::fmt::Display for FaceLoopFault {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, crate::Speaker::TAG, f)
    }
}

impl core::error::Error for FaceLoopFault {}

impl<P: crate::program::ProfilePayload> Doc<P> {
    /// **The first fault of the loops `program` holds of the face it is
    /// drawn on** ([`crate::FaceLoop`]), read off the document alone: a
    /// profile that is drawn on no face's chart, or a hole whose edge is
    /// selected on another body than the face. The load door asks it of
    /// each profile, and the edit door of each once any edit is written.
    ///
    /// A deleted read is no fault here, as it is none in a block
    /// ([`Self::block_fault`]). Two members of one family are told apart by
    /// their indices' values, so the evaluation asks that.
    pub(crate) fn face_loop_fault(&self, program: &P) -> Option<crate::ProgramRefusal> {
        let loops = program.loops().unwrap_or_default();
        if loops.iter().all(|lp| lp.of_face().is_none()) {
            return None;
        }
        let frame = program
            .read_rows()
            .into_iter()
            .find_map(|(slot, &var)| (slot == OperandSlot::Frame).then_some(var));
        let chart = match frame.map(|var| self.var(var).map(crate::Var::def)) {
            Some(Some(VarDef::Pose(PoseDef::FaceChart { face, .. }))) => Some(*face),
            Some(None) => return None,
            _ => None,
        };
        let body = |of: VarId| Some(self.selected_body(self.selection(of)?).read);
        let whole = |read: VarId| self.pick_path(read).unwrap_or((read, Vec::new()));
        loops.iter().enumerate().find_map(|(li, lp)| {
            let of = lp.of_face()?;
            let fault = match (chart, of.read()) {
                (None, _) => FaceLoopFault::NotOnAFace,
                (Some(face), Some(&edge))
                    if let (Some(a), Some(b)) = (body(face), body(edge))
                        && whole(a) != whole(b) =>
                {
                    FaceLoopFault::OtherBody
                }
                _ => return None,
            };
            Some(crate::ProgramRefusal::FaceLoop(FaceLoopRefusal {
                loop_: crate::program::program_index(li),
                of: of.kind(),
                fault,
            }))
        })
    }
}
