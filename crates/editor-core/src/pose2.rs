//! **A line or a point of a profile** (DESIGN `[variables.poses]`,
//! PATHS-DESIGN §1b): the definition of an `Axis2` or a `Point2` variable
//! ([`crate::VarDef::Pose2`]), in its profile's own coordinates.
//!
//! A line is one of two things: the line along a straight piece, which
//! follows the piece, or the profile's x or y axis moved by two slides
//! and a spin. A revolve reads one whole ([`crate::Node::Revolve`]). A
//! point is one of three: written, as two `Length`s; the centre of an arc
//! an earlier step drew; or where an earlier piece starts, the loop's
//! entry included. A step of a profile or a path reads one whole
//! ([`crate::OperandSlot::Point`]).
//!
//! **A read of a piece is in program order** (VARIABLES VR3): the piece's
//! step stands before its reader ([`Doc::point_fault`]), and the read
//! takes its value from the replay of what stands before the reader
//! (`crate::program`).
//!
//! Either is scoped to its coordinates: one profile's, which every
//! profile drawn on the same frame shares and no other does. It is
//! stored with no profile: a piece names its own by its step's id, and
//! an axis or a written point is that of the profiles its readers are
//! in. A point read off a piece is read in the piece's own profile alone.
//! [`Doc::line_fault`] is the one check of a revolve's line against
//! its profile, and [`Doc::first_point_fault`] of every point two
//! profiles read, each asked at the edit door and at the load door.
//!
//! **A definition's numbers are addressed at each reader** and held once,
//! by the definition ([`Doc::definition_number`]): writing one at any
//! reader moves them all.

use crate::doc::Doc;
use crate::expr::{Dimension, Slot};
use crate::names::{MemberAt, PieceRole, ProfileEdgeRef};
use crate::node::{MintId, Node, RecipeNodeId, StepId};
use crate::program::ProfilePayload;
use crate::var::VarId;

/// **A 2-D pose definition**, its scalars held as `S`: a variable each
/// as stored, a formula as an edit writes it.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(bound = "")]
pub enum Pose2Def<S: Slot = VarId> {
    /// **The line along a straight piece**: through where the piece
    /// starts, along its ray. A read of the piece and not a copy, so it
    /// is where the piece is at each evaluation.
    Along {
        /// The piece.
        piece: PieceRead<S>,
    },
    /// **An axis of the profile, moved**: slid along the profile's x and
    /// y axes, and spun counterclockwise about the point it was slid to.
    /// With no moves it is the axis itself.
    Moved {
        /// The axis moved.
        axis: SketchAxis,
        /// How far along x and along y (Length).
        slides: [S; 2],
        /// The turn (Angle).
        spin: S,
    },
    /// **A point written by its coordinates**, along the profile's x and
    /// y axes (Length).
    Written {
        /// Its x and its y.
        at: [S; 2],
    },
    /// **The centre of an arc an earlier step drew**: of the circle, or
    /// of the ellipse, that the piece runs along.
    Centre {
        /// The arc.
        piece: PieceRead<S>,
    },
    /// **Where an earlier piece starts**.
    Vertex {
        /// The piece, or the entry of its loop.
        of: VertexRead<S>,
    },
}

/// **What a vertex is read off** ([`Pose2Def::Vertex`]).
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields, bound = "")]
pub enum VertexRead<S: Slot = VarId> {
    /// A piece: where it starts.
    Piece(PieceRead<S>),
    /// A loop's entry: the point its `start` step holds. It is a place
    /// and no piece, so it has no role.
    Entry {
        /// The `start` step.
        step: S::Step,
        /// Which copy of the loop ([`PieceRead::at`]).
        #[serde(default = "Vec::new", skip_serializing_if = "Vec::is_empty")]
        at: Vec<(VarId, S)>,
    },
}

/// **A read's locator of one piece**: the step that draws it, which of
/// the step's pieces it is, and which copy. A read holds a `Count` where
/// a name ([`DrawnPiece`]) holds an integer, so inside a block `[k]` is
/// the copy being drawn.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields, bound = "")]
pub struct PieceRead<S: Slot = VarId> {
    /// The step.
    pub step: S::Step,
    /// Which of the step's pieces.
    #[serde(with = "crate::names::PieceRoleWire")]
    pub role: PieceRole,
    /// The key: for each block around the step, its index and the value
    /// of it that the copy is drawn at. Empty outside any block, and then
    /// absent from the wire.
    #[serde(default = "Vec::new", skip_serializing_if = "Vec::is_empty")]
    pub at: Vec<(VarId, S)>,
}

/// **The step a written read names** ([`PieceRead::step`]): one the
/// document holds, or one of the program that the same edit writes,
/// which has no id before the edit mints it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum StepRef {
    /// A step the document minted.
    Held(StepId),
    /// The step at this place in the program that holds the reader, as
    /// the edit leaves it. The door puts the step's id in its place.
    Written {
        /// The written loop.
        loop_: u32,
        /// The step in it.
        step: u32,
    },
}

impl From<StepId> for StepRef {
    fn from(step: StepId) -> Self {
        match placeholder(step) {
            Some((loop_, step)) => Self::Written { loop_, step },
            None => Self::Held(step),
        }
    }
}

/// The id, or for a place its placeholder: an id at ordinal 0, which no
/// mint draws, holding the place. It stands in a definition from the
/// lowering of the edit's points to the mint of its steps, which reads
/// them, and no longer: [`Doc::place_steps`] puts the minted id in, and a
/// placeholder left over is a step the document never minted.
impl From<StepRef> for StepId {
    fn from(read: StepRef) -> Self {
        match read {
            StepRef::Held(step) => step,
            StepRef::Written { loop_, step } => {
                Self(MintId::new(0, (u64::from(loop_) << 32) | u64::from(step)))
            }
        }
    }
}

/// The place that the placeholder `step` holds; `None` for a minted id.
fn placeholder(step: StepId) -> Option<(u32, u32)> {
    let place = step.0.digest();
    let half = |bits: u64| u32::try_from(bits & u64::from(u32::MAX)).ok();
    (step.0.ordinal() == 0)
        .then(|| Some((half(place >> 32)?, half(place)?)))
        .flatten()
}

impl<S: Slot> PieceRead<S> {
    /// The piece `role` of `step`, outside any block.
    #[must_use]
    pub fn new(step: impl Into<S::Step>, role: PieceRole) -> Self {
        Self {
            step: step.into(),
            role,
            at: Vec::new(),
        }
    }

    /// The copy of this piece drawn where the block's `index` is `k`.
    #[must_use]
    pub fn at(mut self, index: VarId, k: impl Into<S>) -> Self {
        self.at.push((index, k.into()));
        self
    }
}

/// A piece by its name: a read of that one copy.
impl From<DrawnPiece> for PieceRead<crate::Formula> {
    fn from(piece: DrawnPiece) -> Self {
        let count = |(index, k): (VarId, u32)| (index, crate::Formula::count(i64::from(k)));
        Self {
            step: piece.step.into(),
            role: piece.role,
            at: piece.member.into_iter().map(count).collect(),
        }
    }
}

/// Which copy a read is of ([`PieceRead::at`]).
type Key<S> = Vec<(VarId, S)>;

/// **A read of a drawn piece or a loop's entry, borrowed**: what
/// [`Pose2Def::drawn`] answers for each definition that is one.
#[derive(Debug, Clone, Copy)]
pub struct DrawnRead<'a, S: Slot = VarId> {
    /// The step.
    pub step: S::Step,
    /// The piece, or `None` for the loop's entry.
    pub role: Option<PieceRole>,
    /// The key ([`PieceRead::at`]).
    pub at: &'a [(VarId, S)],
}

/// One of a profile's own two axes.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum SketchAxis {
    /// The x axis.
    X,
    /// The y axis.
    Y,
}

impl SketchAxis {
    /// The axis as a reader says it.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::X => "x axis",
            Self::Y => "y axis",
        }
    }

    /// The axis's letter.
    #[must_use]
    pub fn letter(self) -> &'static str {
        match self {
            Self::X => "x",
            Self::Y => "y",
        }
    }

    /// Both axes, x first.
    pub const ALL: [Self; 2] = [Self::X, Self::Y];
}

/// **One piece an author drew**, by what made it: the arm
/// [`ProfileEdgeRef::Piece`] of a profile edge, alone.
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DrawnPiece {
    /// The step's minted id.
    pub step: StepId,
    /// Which of the step's pieces.
    #[serde(with = "crate::names::PieceRoleWire")]
    pub role: PieceRole,
    /// Which member of the block enclosing the step drew it; empty
    /// outside any block, and then absent from the wire.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub member: MemberAt,
}

impl core::fmt::Debug for DrawnPiece {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        ProfileEdgeRef::from(self.clone()).fmt(f)
    }
}

impl PieceRead {
    /// **The name of the piece this reads**, its key counted by `count`.
    ///
    /// # Errors
    ///
    /// `count`'s first refusal, with the key's place.
    pub(crate) fn named<E>(
        &self,
        mut count: impl FnMut(usize, VarId) -> Result<u32, E>,
    ) -> Result<DrawnPiece, E> {
        let member = (self.at.iter().enumerate())
            .map(|(at, &(index, k))| Ok((index, count(at, k)?)))
            .collect::<Result<_, E>>()?;
        Ok(DrawnPiece {
            step: self.step,
            role: self.role,
            member,
        })
    }
}

impl PieceRead<crate::Formula> {
    /// **The name of the one copy this reads**, where the document holds
    /// its step and its key is written numbers; `None` for the copy being
    /// drawn, and for a step the same edit adds.
    #[must_use]
    pub fn one_copy(&self) -> Option<DrawnPiece> {
        let StepRef::Held(step) = self.step else {
            return None;
        };
        let member = (self.at.iter())
            .map(|(index, k)| match k.kind() {
                crate::expr::ExprKind::Integer(k) => Some((*index, u32::try_from(*k).ok()?)),
                _ => None,
            })
            .collect::<Option<_>>()?;
        Some(DrawnPiece {
            step,
            role: self.role,
            member,
        })
    }
}

impl From<DrawnPiece> for ProfileEdgeRef {
    fn from(piece: DrawnPiece) -> Self {
        let DrawnPiece { step, role, member } = piece;
        Self::Piece { step, role, member }
    }
}

impl ProfileEdgeRef {
    /// The piece an author drew, or `None` for a kernel-built section's.
    #[must_use]
    pub fn drawn(&self) -> Option<DrawnPiece> {
        match self {
            Self::Piece { step, role, member } => Some(DrawnPiece {
                step: *step,
                role: *role,
                member: member.clone(),
            }),
            Self::Section { .. } => None,
        }
    }
}

/// **One move of a line of a profile** ([`Pose2Def::Moved`]), the
/// address of its number at the revolve reading the line
/// ([`crate::SlotId::AxisLine`]).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum LineMove {
    /// The slide along the profile's x axis (Length).
    SlideX,
    /// The slide along the profile's y axis (Length).
    SlideY,
    /// The turn, counterclockwise (Angle).
    Spin,
}

impl LineMove {
    /// Every move, in the order a reader lists them.
    pub const ALL: [Self; 3] = [Self::SlideX, Self::SlideY, Self::Spin];

    /// The dimension its number is read at.
    #[must_use]
    pub fn dimension(self) -> Dimension {
        match self {
            Self::SlideX | Self::SlideY => Dimension::Length,
            Self::Spin => Dimension::Angle,
        }
    }

    /// The move as a reader says it, of the axis it moves.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::SlideX => "axis slide x",
            Self::SlideY => "axis slide y",
            Self::Spin => "axis spin",
        }
    }
}

/// **Which number of a 2-D definition** ([`Pose2Def::scalars`]). A
/// reader's address for it is [`crate::OperandSlot::number`]'s.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Pose2Number {
    /// A move of an axis ([`Pose2Def::Moved`]).
    Move(LineMove),
    /// A written point's coordinate along the axis
    /// ([`Pose2Def::Written`]).
    Coordinate(SketchAxis),
    /// The value of the key at this place, of a read of a piece
    /// ([`PieceRead::at`]).
    Key(usize),
}

impl Pose2Number {
    /// The dimension it is read at.
    #[must_use]
    pub fn dimension(self) -> Dimension {
        match self {
            Self::Move(moved) => moved.dimension(),
            Self::Coordinate(_) => Dimension::Length,
            Self::Key(_) => Dimension::Count,
        }
    }

    /// The number as a reader says it, of the definition holding it.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Move(moved) => moved.label(),
            Self::Coordinate(along) => along.letter(),
            Self::Key(_) => "index",
        }
    }
}

impl<S: Slot> From<[S; 2]> for Pose2Def<S> {
    fn from(at: [S; 2]) -> Self {
        Self::Written { at }
    }
}

impl<S: Slot> Pose2Def<S> {
    /// The line along `piece`.
    #[must_use]
    pub fn along(piece: impl Into<PieceRead<S>>) -> Self {
        Self::Along {
            piece: piece.into(),
        }
    }

    /// The centre of the arc `piece`.
    #[must_use]
    pub fn centre(piece: impl Into<PieceRead<S>>) -> Self {
        Self::Centre {
            piece: piece.into(),
        }
    }

    /// Where `piece` starts.
    #[must_use]
    pub fn vertex(piece: impl Into<PieceRead<S>>) -> Self {
        Self::Vertex {
            of: VertexRead::Piece(piece.into()),
        }
    }

    /// The entry of the loop that the `start` step `step` opens, outside
    /// any block.
    #[must_use]
    pub fn entry(step: impl Into<S::Step>) -> Self {
        Self::Vertex {
            of: VertexRead::Entry {
                step: step.into(),
                at: Vec::new(),
            },
        }
    }

    /// `axis` slid by `slides` and turned by `spin`.
    #[must_use]
    pub fn moved(axis: SketchAxis, slides: [S; 2], spin: S) -> Self {
        Self::Moved { axis, slides, spin }
    }

    /// The kind this definition defines.
    #[must_use]
    pub fn kind(&self) -> crate::VarKind {
        match self {
            Self::Along { .. } | Self::Moved { .. } => crate::VarKind::Axis2,
            Self::Written { .. } | Self::Centre { .. } | Self::Vertex { .. } => {
                crate::VarKind::Point2
            }
        }
    }

    /// The piece it reads, if it reads one: none for a loop's entry.
    #[must_use]
    pub fn piece(&self) -> Option<&PieceRead<S>> {
        match self {
            Self::Along { piece }
            | Self::Centre { piece }
            | Self::Vertex {
                of: VertexRead::Piece(piece),
            } => Some(piece),
            Self::Vertex {
                of: VertexRead::Entry { .. },
            }
            | Self::Moved { .. }
            | Self::Written { .. } => None,
        }
    }

    /// The piece or the entry it reads; `None` for a definition by
    /// numbers alone.
    #[must_use]
    pub fn drawn(&self) -> Option<DrawnRead<'_, S>> {
        match self {
            Self::Vertex {
                of: VertexRead::Entry { step, at },
            } => Some(DrawnRead {
                step: *step,
                role: None,
                at,
            }),
            _ => self.piece().map(|piece| DrawnRead {
                step: piece.step,
                role: Some(piece.role),
                at: &piece.at,
            }),
        }
    }

    /// The step and the key of what it reads, writable ([`Self::drawn`]).
    pub(crate) fn drawn_mut(&mut self) -> Option<(&mut S::Step, &mut Key<S>)> {
        match self {
            Self::Along { piece }
            | Self::Centre { piece }
            | Self::Vertex {
                of: VertexRead::Piece(piece),
            } => Some((&mut piece.step, &mut piece.at)),
            Self::Vertex {
                of: VertexRead::Entry { step, at },
            } => Some((step, at)),
            Self::Moved { .. } | Self::Written { .. } => None,
        }
    }

    /// Every number it holds, in the order a reader lists them: for a
    /// definition that reads a piece, its key.
    #[must_use]
    pub fn scalars(&self) -> Vec<(Pose2Number, &S)> {
        match self {
            Self::Along { .. } | Self::Centre { .. } | Self::Vertex { .. } => {
                let key = self.drawn().map_or(&[][..], |read| read.at);
                (key.iter().enumerate())
                    .map(|(at, (_, k))| (Pose2Number::Key(at), k))
                    .collect()
            }
            Self::Moved { slides, spin, .. } => LineMove::ALL
                .into_iter()
                .map(Pose2Number::Move)
                .zip(slides.iter().chain([spin]))
                .collect(),
            Self::Written { at } => SketchAxis::ALL
                .into_iter()
                .map(Pose2Number::Coordinate)
                .zip(at)
                .collect(),
        }
    }

    /// [`Self::scalars`], exclusive.
    pub(crate) fn scalars_mut(&mut self) -> Vec<(Pose2Number, &mut S)> {
        match self {
            Self::Along { .. } | Self::Centre { .. } | Self::Vertex { .. } => {
                let key = self.drawn_mut().into_iter().flat_map(|(_, at)| at);
                (key.enumerate())
                    .map(|(at, (_, k))| (Pose2Number::Key(at), k))
                    .collect()
            }
            Self::Moved { slides, spin, .. } => LineMove::ALL
                .into_iter()
                .map(Pose2Number::Move)
                .zip(slides.iter_mut().chain([spin]))
                .collect(),
            Self::Written { at } => SketchAxis::ALL
                .into_iter()
                .map(Pose2Number::Coordinate)
                .zip(at)
                .collect(),
        }
    }

    /// The number at `at`, writable; `None` for one it does not hold.
    pub(crate) fn scalar_mut(&mut self, at: Pose2Number) -> Option<&mut S> {
        crate::node::find_row(self.scalars_mut(), at)
    }

    /// The two coordinates of a written point; `None` for anything else.
    #[must_use]
    pub fn written(&self) -> Option<&[S; 2]> {
        match self {
            Self::Written { at } => Some(at),
            Self::Along { .. } | Self::Moved { .. } | Self::Centre { .. } | Self::Vertex { .. } => {
                None
            }
        }
    }

    /// **This definition with each number through `f`**, its axis or
    /// what it reads kept.
    ///
    /// # Errors
    ///
    /// `f`'s first refusal.
    pub fn try_map<S2: Slot, E>(
        &self,
        f: &mut impl FnMut(Pose2Number, &S) -> Result<S2, E>,
    ) -> Result<Pose2Def<S2>, E> {
        let step = |step: S::Step| S2::Step::from(step.into());
        let mut key = |at: &[(VarId, S)]| {
            (at.iter().enumerate())
                .map(|(place, (index, k))| Ok((*index, f(Pose2Number::Key(place), k)?)))
                .collect::<Result<Vec<_>, E>>()
        };
        let mut piece = |piece: &PieceRead<S>| {
            Ok(PieceRead {
                step: step(piece.step),
                role: piece.role,
                at: key(&piece.at)?,
            })
        };
        Ok(match self {
            Self::Along { piece: read } => Pose2Def::Along {
                piece: piece(read)?,
            },
            Self::Centre { piece: read } => Pose2Def::Centre {
                piece: piece(read)?,
            },
            Self::Vertex {
                of: VertexRead::Piece(read),
            } => Pose2Def::Vertex {
                of: VertexRead::Piece(piece(read)?),
            },
            Self::Vertex {
                of: VertexRead::Entry { step: start, at },
            } => Pose2Def::Vertex {
                of: VertexRead::Entry {
                    step: step(*start),
                    at: key(at)?,
                },
            },
            Self::Moved {
                axis,
                slides: [x, y],
                spin,
            } => Pose2Def::Moved {
                axis: *axis,
                slides: [
                    f(Pose2Number::Move(LineMove::SlideX), x)?,
                    f(Pose2Number::Move(LineMove::SlideY), y)?,
                ],
                spin: f(Pose2Number::Move(LineMove::Spin), spin)?,
            },
            Self::Written { at: [x, y] } => Pose2Def::Written {
                at: [
                    f(Pose2Number::Coordinate(SketchAxis::X), x)?,
                    f(Pose2Number::Coordinate(SketchAxis::Y), y)?,
                ],
            },
        })
    }
}

/// **Why a line or a point of a profile is not one a document may hold, or
/// a line no axis of the revolve reading it**, decided from the
/// document alone ([`Doc::pose2_shape_fault`], [`Doc::line_fault`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pose2Fault {
    /// The line is of a profile in other coordinates than the one the
    /// revolve turns: neither that profile nor one drawn on its frame.
    OtherCoordinates {
        /// The profile the line is of.
        of: RecipeNodeId,
    },
    /// The piece's step draws no such piece.
    NoSuchPiece {
        /// The piece.
        piece: PieceRead,
    },
    /// The read names no one copy of the piece's step, or a copy of a
    /// step that is drawn once.
    Copy {
        /// The step.
        step: StepId,
        /// The index of the block around the step, if one is.
        block: Option<VarId>,
    },
    /// The piece is an arc, which has no line along it.
    Arc {
        /// The piece.
        piece: PieceRead,
    },
    /// The document's mint log does not hold the piece's step.
    Unminted {
        /// The step.
        step: StepId,
    },
    /// A number's variable is of another kind than the number, or the
    /// document's mint log does not hold it (a file's fault, never a
    /// door's).
    Scalar {
        /// The number.
        at: Pose2Number,
        /// The variable.
        var: VarId,
        /// Its kind, `None` where the log does not hold it.
        found: Option<crate::VarKind>,
    },
}

impl Pose2Fault {
    /// What to do about it, where the fault itself says no way out.
    pub(crate) fn recourse(&self) -> &'static str {
        match self {
            Self::OtherCoordinates { .. } => {
                "turn about a line of the profile being turned, or of a profile drawn on the \
                 same frame"
            }
            Self::Copy { block, .. } => copy_recourse(*block),
            Self::NoSuchPiece { .. } | Self::Arc { .. } | Self::Unminted { .. } => {
                "name a straight piece that the profile draws, or its x or y axis moved"
            }
            Self::Scalar {
                at: Pose2Number::Move(_),
                ..
            } => "write the slides as lengths and the spin as an angle",
            Self::Scalar {
                at: Pose2Number::Coordinate(_),
                ..
            } => "write a point's coordinates as lengths",
            Self::Scalar {
                at: Pose2Number::Key(_),
                ..
            } => "write the index of the copy as a count",
        }
    }
}

impl crate::Say for Pose2Fault {
    fn say(&self, f: &mut crate::Sentence, by: crate::Speaker<'_>) -> core::fmt::Result {
        match self {
            Self::OtherCoordinates { of } => crate::say!(
                f,
                "it is a line of ",
                by.node(*of),
                ", which is not in the coordinates of the profile being turned"
            ),
            Self::NoSuchPiece { piece } => write!(f, "the step it reads draws no {}", piece.role),
            Self::Copy { block, .. } => say_copy(*block, f, by),
            Self::Arc { piece } => write!(
                f,
                "the {} it runs along is an arc, and only a straight piece has a line along it",
                piece.role
            ),
            Self::Unminted { .. } => {
                f.write_str("it reads a step that the document's mint log does not hold")
            }
            Self::Scalar {
                at,
                found: Some(found),
                ..
            } => write!(
                f,
                "its {} holds {} {found}, where {} {} is read",
                at.label(),
                crate::sentence::article(&found.to_string()),
                crate::sentence::article(&at.dimension().to_string()),
                at.dimension()
            ),
            Self::Scalar { at, var, .. } => crate::say!(
                f,
                "its ",
                at.label(),
                " reads ",
                by.said_var(*var),
                ", which the document's mint log does not hold"
            ),
        }
    }
}

/// Its sentence, each id by its tag ([`crate::Speaker::TAG`]).
impl core::fmt::Display for Pose2Fault {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, crate::Speaker::TAG, f)
    }
}

/// What to do about a read that names no one copy
/// ([`Pose2Fault::Copy`], [`PointFault::Copy`]).
fn copy_recourse(block: Option<VarId>) -> &'static str {
    match block {
        Some(_) => "name the copy by its index, as in `[0]`, or `[k]` for the one being drawn",
        None => "name the piece with no index",
    }
}

/// Why it names no one copy.
fn say_copy(
    block: Option<VarId>,
    f: &mut crate::Sentence,
    by: crate::Speaker<'_>,
) -> core::fmt::Result {
    match block {
        Some(index) => crate::say!(
            f,
            "it names no one copy of a step that is drawn once for each value of ",
            by.said_var(index)
        ),
        None => f.write_str("it names a copy of a step that is drawn once"),
    }
}

/// **Why a step's point is none it may read off a drawn piece**
/// (VARIABLES VR3): one vocabulary for the edit door, the load door and
/// evaluation. The doors decide it from the document alone
/// ([`Doc::point_fault`]). Evaluation asks again where a key's count says
/// which copy is read: [`Self::NotBefore`], [`Self::ClosesByRead`] and
/// [`Self::SeamMovesStart`]. The last three are evaluation's alone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PointFault {
    /// The document's mint log does not hold the step.
    Unminted {
        /// The step.
        step: StepId,
    },
    /// The read names a place in the program that writes no step.
    NoSuchStep {
        /// The written loop.
        loop_: u32,
        /// The step in it.
        step: u32,
    },
    /// The step is one of another profile's.
    OtherProfile {
        /// The profile or path that holds it.
        of: RecipeNodeId,
    },
    /// The step draws no such piece.
    NoSuchPiece {
        /// The step.
        step: StepId,
        /// The piece.
        role: PieceRole,
    },
    /// The piece is straight, which has no centre.
    NoCentre {
        /// The step.
        step: StepId,
        /// The piece.
        role: PieceRole,
    },
    /// The step is no `start`, which alone opens a loop.
    NoEntry {
        /// The step.
        step: StepId,
    },
    /// The read names no one copy of the step, or a copy of a step that
    /// is drawn once.
    Copy {
        /// The step.
        step: StepId,
        /// The index of the block around the step, if one is.
        block: Option<VarId>,
    },
    /// What it reads is not drawn before the step that reads it: a later
    /// step, or the reader's own; a step of a later loop or of a later
    /// copy.
    NotBefore {
        /// The step read.
        step: StepId,
    },
    /// A leg ends at the entry of its own loop by a read of it, and only
    /// a target at `Start` closes a loop.
    ClosesByRead {
        /// The step read.
        step: StepId,
    },
    /// The read is of where the loop's first piece starts, and the
    /// loop's closing fillet moves that start after the reader is drawn.
    SeamMovesStart {
        /// The step.
        step: StepId,
    },
    /// No step of the program is the step it reads: an edit dropped it.
    Dropped {
        /// The step.
        step: StepId,
    },
    /// The loop has no copy at the value the read counts.
    NoSuchCopy {
        /// The step.
        step: StepId,
        /// The index.
        index: VarId,
        /// The value.
        at: i64,
    },
    /// The step stands before the reader and has not drawn the piece
    /// there: a fillet draws its pieces where its arrival is bound.
    NotYetDrawn {
        /// The step.
        step: StepId,
        /// The piece.
        role: PieceRole,
    },
}

impl PointFault {
    /// What to do about it.
    #[must_use]
    pub fn recourse(&self) -> &'static str {
        match self {
            Self::Unminted { .. } | Self::Dropped { .. } | Self::NoSuchStep { .. } => {
                "read a step that the program holds, or write the point by its coordinates"
            }
            Self::OtherProfile { .. } => {
                "read a piece of the same profile, or write the point by its coordinates"
            }
            Self::NoSuchPiece { .. } => "name a piece that the step draws",
            Self::NoCentre { .. } => "name an arc, or read where the piece starts",
            Self::NoEntry { .. } => "name the loop's `start` step",
            Self::Copy { block, .. } => copy_recourse(*block),
            Self::NotBefore { .. } => {
                "move the step that reads it after the one that draws it, or name a point \
                 that both read"
            }
            Self::ClosesByRead { .. } => {
                "in a profile end the leg at `Start`, and in a path write the point by its \
                 coordinates"
            }
            Self::SeamMovesStart { .. } => {
                "read the loop's entry, or name the point that its `start` holds"
            }
            Self::NoSuchCopy { .. } => "name a copy that the loop draws",
            Self::NotYetDrawn { .. } => "read it after the step that binds the fillet's arrival",
        }
    }
}

impl crate::Say for PointFault {
    fn say(&self, f: &mut crate::Sentence, by: crate::Speaker<'_>) -> core::fmt::Result {
        match self {
            Self::Unminted { .. } => {
                f.write_str("it reads a step that the document's mint log does not hold")
            }
            Self::NoSuchStep { loop_, step } => write!(
                f,
                "it reads step {step} of loop {loop_}, which the program does not write"
            ),
            Self::OtherProfile { of } => {
                crate::say!(f, "it reads a piece of ", by.node(*of), ", another profile")
            }
            Self::NoSuchPiece { role, .. } => write!(f, "the step it reads draws no {role}"),
            Self::NoCentre { role, .. } => {
                write!(f, "the {role} it reads is straight and has no centre")
            }
            Self::NoEntry { .. } => {
                f.write_str("it reads a loop's entry off a step that starts no loop")
            }
            Self::Copy { block, .. } => say_copy(*block, f, by),
            Self::NotBefore { .. } => {
                f.write_str("what it reads is not drawn before the step that reads it")
            }
            Self::ClosesByRead { .. } => f.write_str(
                "it ends a leg at its own loop's entry by a read of it, which closes no loop",
            ),
            Self::SeamMovesStart { .. } => f.write_str(
                "it reads where the loop's first piece starts, which the fillet that closes the \
                 loop moves",
            ),
            Self::Dropped { .. } => f.write_str("the program no longer holds the step it reads"),
            Self::NoSuchCopy { index, at, .. } => crate::say!(
                f,
                "it reads the copy at ",
                by.said_var(*index),
                format!(" = {at}, which the loop does not draw")
            ),
            Self::NotYetDrawn { role, .. } => write!(
                f,
                "the {role} it reads is not drawn yet there: a fillet draws its pieces where its \
                 arrival is bound"
            ),
        }
    }
}

/// Its sentence, each id by its tag ([`crate::Speaker::TAG`]).
impl core::fmt::Display for PointFault {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, crate::Speaker::TAG, f)
    }
}

/// **A step's point refused** ([`PointFault`]), at the seat that reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PointRefusal {
    /// The seat.
    pub slot: crate::OperandSlot,
    /// Why.
    pub fault: PointFault,
}

impl crate::Say for PointRefusal {
    fn say(&self, f: &mut crate::Sentence, by: crate::Speaker<'_>) -> core::fmt::Result {
        let Self { slot, fault } = self;
        write!(f, "its {} cannot be read: ", slot.label())?;
        fault.say(f, by)?;
        write!(f, ". {}", crate::sentence::Recourse(fault.recourse()))
    }
}

/// Its sentence, each id by its tag ([`crate::Speaker::TAG`]).
impl core::fmt::Display for PointRefusal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, crate::Speaker::TAG, f)
    }
}

/// **Where a step stands**: the program that writes it, and its place
/// there. What a read of the step's pieces is judged by, from the step
/// alone: an outline out of order before it moves nothing here, since the
/// doors judge no outline (`crates/profile/README.md` V2).
pub(crate) struct StepPlace<'a> {
    /// The profile or path.
    pub node: RecipeNodeId,
    /// The written loop, and its place in the program.
    pub loop_: u32,
    pub written: &'a crate::LoopProgram,
    /// The step's place in the loop.
    pub step: u32,
}

/// **Why a step may not read what its own copy of its own loop draws**
/// (VARIABLES VR3): `read`, a centre where `centre`, is of the step
/// `drawn_at` of `written`, and the step at `seat` of that copy reads it.
/// The doors ask it where the document says that the copy is the
/// reader's own, and evaluation at every read that comes to be.
///
/// What is drawn is drawn before its reader. Two places are at the loop's
/// own start: its entry, and where its first piece starts. A leg that
/// ends at either would close the loop; and the second is moved, after
/// the reader is drawn, by a fillet that closes the loop.
pub(crate) fn own_copy_fault(
    written: &crate::LoopProgram,
    (read, centre): (DrawnRead<'_>, bool),
    drawn_at: u32,
    (step, arg): (u32, crate::PointArg),
) -> Option<PointFault> {
    if drawn_at >= step {
        return Some(PointFault::NotBefore { step: read.step });
    }
    let first = match read.role {
        None => true,
        Some(role) => written.first_piece() == Some((drawn_at, role)),
    };
    if centre || !first {
        return None;
    }
    if written.lands_at(step, arg) {
        return Some(PointFault::ClosesByRead { step: read.step });
    }
    (read.role.is_some() && written.closes_by_a_fillet())
        .then_some(PointFault::SeamMovesStart { step: read.step })
}

impl StepPlace<'_> {
    /// The index of the block around the step, if one is.
    pub(crate) fn block(&self) -> Option<VarId> {
        self.written.block().map(|(&index, _)| index)
    }

    /// The step, values erased.
    pub(crate) fn shape(&self) -> crate::StepShape {
        self.written.shape()[self.step as usize]
    }

    /// Whether a key over `indices` names one copy of the step: one
    /// value for the block around it, and none outside any.
    pub(crate) fn takes(&self, indices: impl Iterator<Item = VarId>) -> bool {
        indices.eq(self.block())
    }
}

/// **A point read in two sets of coordinates**
/// ([`Doc::first_point_fault`]): a `Point2` is scoped to its coordinates,
/// so its readers are steps of one profile, or of profiles drawn on one
/// frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PointElsewhere {
    /// The later reader, in document order.
    pub node: RecipeNodeId,
    /// The seat it reads the point at.
    pub slot: crate::OperandSlot,
    /// The point.
    pub var: VarId,
    /// The first reader, in other coordinates.
    pub of: RecipeNodeId,
}

impl<P: ProfilePayload> Doc<P> {
    /// **The number of a 2-D definition that `slot` addresses at `node`**:
    /// the definition's variable, and which number of it, as the node
    /// reads it now. The one map from a reader's address to the number,
    /// for a line's and a point's alike; [`crate::OperandSlot::number`]
    /// is its inverse. `None` for any other slot, and where the seat's
    /// definition holds no such number.
    pub(crate) fn definition_number(
        &self,
        node: &Node<P>,
        slot: crate::SlotId,
    ) -> Option<(VarId, Pose2Number)> {
        let (seat, number) = slot.definition_number()?;
        let (_, read) = node
            .operand_rows()
            .into_iter()
            .find(|&(there, _)| there == seat)?;
        let def = self.var(read)?.def().pose2()?;
        def.scalars()
            .into_iter()
            .any(|(there, _)| there == number)
            .then_some((read, number))
    }

    /// The numbers of the 2-D definition `read`, each at its address at
    /// `seat`; none where `read` is no such definition.
    pub(crate) fn numbers_at(
        &self,
        seat: crate::OperandSlot,
        read: VarId,
    ) -> impl Iterator<Item = (crate::SlotId, &VarId)> {
        self.var(read)
            .and_then(|held| held.def().pose2())
            .into_iter()
            .flat_map(Pose2Def::scalars)
            .filter_map(move |(at, var)| Some((seat.number(at)?, var)))
    }

    /// **The first point read in coordinates that are not its own**, in
    /// document order: one that a step reads in a profile or path whose
    /// coordinates an earlier reader's are not
    /// ([`Self::share_coordinates`]).
    pub(crate) fn first_point_fault(&self) -> Option<PointElsewhere> {
        let mut read_in: std::collections::BTreeMap<VarId, RecipeNodeId> =
            std::collections::BTreeMap::new();
        for (&node, held) in self.nodes.iter() {
            if !matches!(held, Node::Profile(_) | Node::Path(_)) {
                continue;
            }
            for (slot, var) in held.operand_rows() {
                if !matches!(slot, crate::OperandSlot::Point { .. }) {
                    continue;
                }
                let of = *read_in.entry(var).or_insert(node);
                if !self.share_coordinates(of, node) {
                    return Some(PointElsewhere {
                        node,
                        slot,
                        var,
                        of,
                    });
                }
            }
        }
        None
    }

    /// **What is wrong with the definition `def` whoever reads it**: a piece of
    /// a step the document never minted, or a number holding another kind
    /// than its own. A variable or a step the document minted and no
    /// longer holds is legal: its reader is unresolved, refused at
    /// evaluation (VR7).
    pub(crate) fn pose2_shape_fault(&self, def: &Pose2Def) -> Option<Pose2Fault> {
        if let Some(read) = def.drawn()
            && !self.mint.has_step(read.step)
        {
            return Some(Pose2Fault::Unminted { step: read.step });
        }
        def.scalars().into_iter().find_map(|(at, &var)| {
            let found = match self.var(var) {
                None if self.mint.has_var(var) => return None,
                held => held.map(crate::Var::kind),
            };
            let holds = found.is_some_and(|kind| kind.dimension() == Some(at.dimension()));
            (!holds).then_some(Pose2Fault::Scalar { at, var, found })
        })
    }

    /// **Why the line `node` turns its profile about is no line in that
    /// profile's coordinates**: `None` for a node that reads no line, one
    /// that turns about a line in its profile's coordinates, and one with a read the document
    /// no longer resolves, which evaluation refuses. No value moves it, so
    /// the edit door and the load door both ask it.
    ///
    /// A line is scoped to its coordinates (DESIGN `[variables.poses]`),
    /// which profiles share where they are drawn on one frame
    /// ([`Self::share_coordinates`]): a piece is of the profile holding
    /// its step, and an axis is of the profiles the line's readers read,
    /// which all share theirs.
    pub(crate) fn line_fault(&self, id: RecipeNodeId, node: &Node<P>) -> Option<Pose2Fault> {
        let Node::Revolve { profile, axis, .. } = node else {
            return None;
        };
        let (_, line) = self.axis_line(node)?;
        let turned = self.operation_of(*profile)?;
        let Some(piece) = line.piece() else {
            let of = self.nodes.iter().find_map(|(&at, other)| match other {
                Node::Revolve {
                    profile,
                    axis: read,
                    ..
                } if at != id && read == axis => self
                    .operation_of(*profile)
                    .filter(|&of| !self.share_coordinates(of, turned)),
                _ => None,
            })?;
            return Some(Pose2Fault::OtherCoordinates { of });
        };
        let at = self.step_place(piece.step)?;
        if !self.share_coordinates(at.node, turned) {
            return Some(Pose2Fault::OtherCoordinates { of: at.node });
        }
        match at.shape().runs_along(piece.role) {
            None => Some(Pose2Fault::NoSuchPiece {
                piece: piece.clone(),
            }),
            Some(_) if !at.takes(piece.at.iter().map(|&(index, _)| index)) => {
                Some(Pose2Fault::Copy {
                    step: piece.step,
                    block: at.block(),
                })
            }
            Some(profile::PieceCurve::Arc | profile::PieceCurve::Ellipse) => {
                Some(Pose2Fault::Arc {
                    piece: piece.clone(),
                })
            }
            Some(profile::PieceCurve::Straight) => None,
        }
    }

    /// **Why the point `def`, read at `seat` of the profile or path
    /// `node`, is none its step may read**, from the document alone:
    /// `None` for a written point, for one whose step an edit dropped,
    /// which evaluation refuses ([`PointFault::Dropped`]), and for a read
    /// in program order (VARIABLES VR3). No value moves it but a written
    /// count, so the edit door and the load door both ask it.
    ///
    /// The order is the program's: loops, then steps, and a block's
    /// copies one after another. A key that is the reader's own index
    /// is the copy being drawn, a written count that copy, and any
    /// other, whose value the document alone does not say, is
    /// evaluation's to judge.
    pub(crate) fn point_fault(
        &self,
        node: RecipeNodeId,
        seat: crate::OperandSlot,
        def: &Pose2Def,
    ) -> Option<PointFault> {
        let crate::OperandSlot::Point { loop_, step, arg } = seat else {
            return None;
        };
        let read = def.drawn()?;
        let Some(at) = self.step_place(read.step) else {
            let unminted = PointFault::Unminted { step: read.step };
            return (!self.mint.has_step(read.step)).then_some(unminted);
        };
        if at.node != node {
            return Some(PointFault::OtherProfile { of: at.node });
        }
        let shape = at.shape();
        match (read.role, def) {
            (None, _) if shape != crate::StepShape::Start => {
                return Some(PointFault::NoEntry { step: read.step });
            }
            (None, _) => {}
            (Some(role), def) => match (shape.runs_along(role), def) {
                (None, _) => {
                    return Some(PointFault::NoSuchPiece {
                        step: read.step,
                        role,
                    });
                }
                (Some(profile::PieceCurve::Straight), Pose2Def::Centre { .. }) => {
                    return Some(PointFault::NoCentre {
                        step: read.step,
                        role,
                    });
                }
                (Some(_), _) => {}
            },
        }
        if !at.takes(read.at.iter().map(|&(index, _)| index)) {
            return Some(PointFault::Copy {
                step: read.step,
                block: at.block(),
            });
        }
        let not_before = PointFault::NotBefore { step: read.step };
        if at.loop_ != loop_ {
            return (at.loop_ > loop_).then_some(not_before);
        }
        // One loop. A key that is the reader's own index, or none, is
        // the copy being drawn. The first copy that a loop draws is its
        // own at a written 0, and stands before any other. What another
        // count comes to is evaluation's to say.
        let own = match read.at {
            [] => true,
            &[(index, k), ..] if k == index => true,
            &[(_, k), ..] => match self.literal_count(k) {
                Some(0) => true,
                Some(k) if k > 0 => return Some(not_before),
                _ => return None,
            },
        };
        let centre = matches!(def, Pose2Def::Centre { .. });
        own.then(|| own_copy_fault(at.written, (read, centre), at.step, (step, arg)))
            .flatten()
    }

    /// The count that `var` holds and keeps: one written as a number
    /// where it is read. A named count is none, since an edit of its
    /// value moves it ([`crate::edit::written_count`] answers that one
    /// too).
    fn literal_count(&self, var: VarId) -> Option<i64> {
        self.var_name(var)
            .is_none()
            .then(|| crate::edit::written_count(self, var))
            .flatten()
    }

    /// **The first point read off a piece that its step may not read**
    /// ([`Self::point_fault`]), in document order.
    pub(crate) fn first_read_fault(&self) -> Option<(RecipeNodeId, PointRefusal)> {
        self.nodes.iter().find_map(|(&node, held)| {
            let fault = self.points_read(held).find_map(|(slot, _, def)| {
                let fault = self.point_fault(node, slot, def)?;
                Some(PointRefusal { slot, fault })
            })?;
            Some((node, fault))
        })
    }

    /// Every point that a step of `node` reads, at its seat; none for a
    /// node that is no profile and no path.
    pub(crate) fn points_read<'a>(
        &'a self,
        node: &'a Node<P>,
    ) -> impl Iterator<Item = (crate::OperandSlot, VarId, &'a Pose2Def)> {
        let rows = match node {
            Node::Profile(_) | Node::Path(_) => node.operand_rows(),
            _ => Vec::new(),
        };
        rows.into_iter().filter_map(|(slot, var)| {
            let def = self.var(var)?.def().pose2()?;
            matches!(slot, crate::OperandSlot::Point { .. }).then_some((slot, var, def))
        })
    }

    /// **The ids the steps of `node` were minted, put in the reads that
    /// named their places** ([`StepRef::Written`]): asked once the steps
    /// of a program an edit writes are minted.
    ///
    /// # Errors
    ///
    /// [`PointFault::NoSuchStep`] for a place the program does not write.
    pub(crate) fn place_steps(&mut self, node: RecipeNodeId) -> Result<(), PointRefusal> {
        let Some(held) = self.nodes.get(&node) else {
            return Ok(());
        };
        let (Node::Profile(program) | Node::Path(program)) = held else {
            return Ok(());
        };
        let ids = program.step_ids().unwrap_or_default();
        let placed = self
            .points_read(held)
            .filter_map(|(slot, var, def)| {
                let (loop_, step) = placeholder(def.drawn()?.step)?;
                let id = ids
                    .get(loop_ as usize)
                    .and_then(|steps| steps.get(step as usize))
                    .copied();
                Some(id.map(|id| (var, id)).ok_or(PointRefusal {
                    slot,
                    fault: PointFault::NoSuchStep { loop_, step },
                }))
            })
            .collect::<Result<Vec<_>, _>>()?;
        for (var, id) in placed {
            let read = self
                .vars_mut()
                .get_mut(&var)
                .and_then(|held| held.pose2_mut());
            if let Some((step, _)) = read.and_then(Pose2Def::drawn_mut) {
                *step = id;
            }
        }
        Ok(())
    }

    /// **Whether the profiles `a` and `b` are in one set of 2-D
    /// coordinates**: one profile, or two drawn on one frame. A free
    /// profile shares its coordinates with no other.
    pub(crate) fn share_coordinates(&self, a: RecipeNodeId, b: RecipeNodeId) -> bool {
        let frame = |id| {
            self.nodes
                .get(&id)?
                .operand_rows()
                .into_iter()
                .find_map(|(seat, read)| (seat == crate::OperandSlot::Frame).then_some(read))
        };
        a == b
            || match (self.nodes.get(&a), self.nodes.get(&b)) {
                (Some(Node::Profile(_)), Some(Node::Profile(_))) => {
                    frame(a).is_some() && frame(a) == frame(b)
                }
                _ => false,
            }
    }

    /// The first revolve whose line is no line of its profile's
    /// coordinates ([`Self::line_fault`]).
    pub(crate) fn first_line_fault(&self) -> Option<(RecipeNodeId, Pose2Fault)> {
        self.nodes
            .iter()
            .find_map(|(&id, node)| Some((id, self.line_fault(id, node)?)))
    }

    /// **The profile or path whose program draws the piece `role` of
    /// `step`, at the indices of `key`**; `None` where none does: the
    /// step is in no program, or draws no such piece where it stands. It
    /// is read off the step alone ([`StepPlace`]), so no value moves it.
    pub(crate) fn profile_drawing<K>(
        &self,
        step: StepId,
        role: PieceRole,
        key: &[(VarId, K)],
    ) -> Option<RecipeNodeId> {
        let at = self.step_place(step)?;
        let indices = key.iter().map(|&(index, _)| index);
        (at.shape().runs_along(role).is_some() && at.takes(indices)).then_some(at.node)
    }

    /// **The name of the piece `read` reads now**, its key at the
    /// document's nominal values; `None` where a count of the key does not
    /// evaluate there, and for the copy being drawn.
    #[must_use]
    pub fn piece_read(&self, read: &PieceRead) -> Option<DrawnPiece> {
        read.named(|_, k| {
            let k = crate::expr::eval_var_count(k, self.nominal_env()).ok();
            k.and_then(|k| u32::try_from(k).ok()).ok_or(())
        })
        .ok()
    }

    /// Where the step `step` stands, if a program holds it.
    pub(crate) fn step_place(&self, step: StepId) -> Option<StepPlace<'_>> {
        self.nodes.iter().find_map(|(&node, held)| {
            let (Node::Profile(program) | Node::Path(program)) = held else {
                return None;
            };
            let ids = program.step_ids()?;
            let (loop_, at) = place_of(ids, step)?;
            Some(StepPlace {
                node,
                loop_,
                written: program.loops()?.get(loop_ as usize)?,
                step: at,
            })
        })
    }

    /// The profile or path whose program holds the step `step`, if one
    /// does.
    pub(crate) fn profile_of_step(&self, step: StepId) -> Option<RecipeNodeId> {
        Some(self.step_place(step)?.node)
    }

    /// **What the line or the point `var` lowers to** (VARIABLES VR8);
    /// `None` for a variable that is neither.
    ///
    /// A read of a piece is a leaf of its own: a value of its document,
    /// as a free variable is one, which no formula of the drawing's
    /// numbers stands for. The centre of an arc whose verb holds the
    /// centre is no such leaf, since the point is held already: it lowers
    /// to that point, where the read is of the copy that reads it.
    pub(crate) fn pose2_lowering(&self, var: VarId) -> Option<Pose2Lowering> {
        let mut var = var;
        let mut def = self.var(var)?.def().pose2()?;
        // Each centre is of an arc before the last, so the walk ends; a
        // point met twice, which no door admits, ends it too.
        let mut met = std::collections::BTreeSet::new();
        while met.insert(var)
            && let Pose2Def::Centre { piece } = def
            && piece.at.iter().all(|&(index, k)| index == k)
            && let Some(at) = self.step_place(piece.step)
            && let Some(held) = at.written.centre_held(at.step, piece.role)
            && let Some(point) = self.var(held).and_then(|held| held.def().pose2())
        {
            (var, def) = (held, point);
        }
        let defs = crate::param_source::definitions_of(self);
        let head = match def {
            Pose2Def::Written { .. } => Pose2Head::Written,
            Pose2Def::Moved { axis, .. } => Pose2Head::Moved(*axis),
            Pose2Def::Along { piece } => Pose2Head::Along(piece.step, piece.role),
            Pose2Def::Centre { piece } => Pose2Head::Centre(piece.step, piece.role),
            Pose2Def::Vertex {
                of: VertexRead::Piece(piece),
            } => Pose2Head::Vertex(piece.step, Some(piece.role)),
            Pose2Def::Vertex {
                of: VertexRead::Entry { step, .. },
            } => Pose2Head::Vertex(*step, None),
        };
        let indices = def.drawn().map_or(&[][..], |read| read.at);
        Some(Pose2Lowering {
            head,
            indices: indices.iter().map(|&(index, _)| index).collect(),
            numbers: (def.scalars().into_iter())
                .map(|(_, &number)| crate::param_source::var_spelling(&defs, number))
                .collect(),
        })
    }
}

/// **What a line or a point lowers to** ([`Doc::pose2_lowering`]): what
/// it is, and the lowering of each number it holds, in order.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Pose2Lowering {
    head: Pose2Head,
    /// The key's indices, whose values are the numbers.
    indices: Vec<VarId>,
    numbers: Vec<Vec<u8>>,
}

/// The part of a [`Pose2Lowering`] that is no number.
#[derive(Debug, PartialEq, Eq)]
enum Pose2Head {
    Written,
    Moved(SketchAxis),
    Along(StepId, PieceRole),
    Centre(StepId, PieceRole),
    /// A piece's start, or with no role a loop's entry.
    Vertex(StepId, Option<PieceRole>),
}

/// The place of `step` in a program whose steps are `ids`: its loop, and
/// where in the loop.
pub(crate) fn place_of(ids: &[Vec<StepId>], step: StepId) -> Option<(u32, u32)> {
    ids.iter().enumerate().find_map(|(loop_, steps)| {
        let at = steps.iter().position(|&held| held == step)?;
        Some((
            crate::program::program_index(loop_),
            crate::program::program_index(at),
        ))
    })
}
