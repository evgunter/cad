//! **A line of a profile** (DESIGN `[variables.poses]`, PATHS-DESIGN
//! §1b): the definition of an `Axis2` variable
//! ([`crate::VarDef::Pose2`]), in its profile's own coordinates.
//!
//! It is one of two things: the line along a straight piece, which
//! follows the piece, or the profile's x or y axis moved by two slides
//! and a spin. A revolve reads one whole ([`crate::Node::Revolve`]), and
//! so does a screw whose axis is in its section's plane
//! ([`crate::ScrewStance`]).
//!
//! A line is scoped to its coordinates: one profile's, which every
//! profile drawn on the same frame shares and no other does. It is
//! stored with no profile: a piece names its own by its step's id, and
//! an axis is that of the profile its reader reads. [`Doc::line_fault`]
//! is the one check of such a line against the section turned about it,
//! asked at the edit door and at the load door.

use crate::doc::Doc;
use crate::expr::Dimension;
use crate::names::{MemberAt, PieceRole, ProfileEdgeRef};
use crate::node::{Node, RecipeNodeId, StepId};
use crate::program::ProfilePayload;
use crate::var::VarId;

/// **A 2-D pose definition**, its scalars held as `S`: a variable each
/// as stored, a formula as an edit writes it.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Pose2Def<S = VarId> {
    /// **The line along a straight piece**: through where the piece
    /// starts, along its ray. A read of the piece and not a copy, so it
    /// is where the piece is at each evaluation.
    Along {
        /// The piece.
        piece: DrawnPiece,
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

impl From<DrawnPiece> for ProfileEdgeRef {
    fn from(piece: DrawnPiece) -> Self {
        let DrawnPiece { step, role, member } = piece;
        Self::Piece { step, role, member }
    }
}

impl ProfileEdgeRef {
    /// The piece an author drew, or `None` for a kernel-built section's
    /// and for a side of a face's own loop.
    #[must_use]
    pub fn drawn(&self) -> Option<DrawnPiece> {
        match self {
            Self::Piece { step, role, member } => Some(DrawnPiece {
                step: *step,
                role: *role,
                member: member.clone(),
            }),
            Self::Section { .. } | Self::Edge { .. } => None,
        }
    }
}

impl DrawnPiece {
    /// The vertex where this piece starts.
    #[must_use]
    pub fn start(&self) -> crate::ProfileVertexRef {
        let Self { step, role, member } = self.clone();
        crate::ProfileVertexRef::Piece { step, role, member }
    }
}

/// **One move of a line of a profile** ([`Pose2Def::Moved`]), the
/// address of its number: a slot of the node turning about the line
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

impl<S> Pose2Def<S> {
    /// The line along `piece`.
    #[must_use]
    pub fn along(piece: DrawnPiece) -> Self {
        Self::Along { piece }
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
        }
    }

    /// The piece it reads, for a line along one.
    #[must_use]
    pub fn piece(&self) -> Option<&DrawnPiece> {
        match self {
            Self::Along { piece } => Some(piece),
            Self::Moved { .. } => None,
        }
    }

    /// Every number it holds, in [`LineMove::ALL`]'s order; none for a
    /// line along a piece.
    #[must_use]
    pub fn scalars(&self) -> Vec<(LineMove, &S)> {
        match self {
            Self::Along { .. } => Vec::new(),
            Self::Moved { slides, spin, .. } => LineMove::ALL
                .into_iter()
                .zip(slides.iter().chain([spin]))
                .collect(),
        }
    }

    /// The number at `at`, writable; `None` for a line along a piece.
    pub(crate) fn scalar_mut(&mut self, at: LineMove) -> Option<&mut S> {
        match self {
            Self::Along { .. } => None,
            Self::Moved { slides, spin, .. } => Some(match at {
                LineMove::SlideX => &mut slides[0],
                LineMove::SlideY => &mut slides[1],
                LineMove::Spin => spin,
            }),
        }
    }

    /// **This definition with each number through `f`**, its axis or its
    /// piece kept.
    ///
    /// # Errors
    ///
    /// `f`'s first refusal.
    pub fn try_map<S2, E>(
        &self,
        f: &mut impl FnMut(LineMove, &S) -> Result<S2, E>,
    ) -> Result<Pose2Def<S2>, E> {
        Ok(match self {
            Self::Along { piece } => Pose2Def::Along {
                piece: piece.clone(),
            },
            Self::Moved {
                axis,
                slides: [x, y],
                spin,
            } => Pose2Def::Moved {
                axis: *axis,
                slides: [f(LineMove::SlideX, x)?, f(LineMove::SlideY, y)?],
                spin: f(LineMove::Spin, spin)?,
            },
        })
    }
}

/// **Why a line is no axis of the node turning about it**, decided from the
/// document alone ([`Doc::line_fault`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LineFault {
    /// The line is of a profile in other coordinates than the section the
    /// node turns: neither that section nor one drawn on its frame.
    OtherCoordinates {
        /// The profile the line is of.
        of: RecipeNodeId,
    },
    /// The piece is one of the section that a screw turns, which would
    /// lie on its own axis.
    OwnPiece {
        /// The piece.
        piece: DrawnPiece,
    },
    /// The piece's step draws no such piece.
    NoSuchPiece {
        /// The piece.
        piece: DrawnPiece,
    },
    /// The piece is an arc, which has no line along it.
    Arc {
        /// The piece.
        piece: DrawnPiece,
    },
    /// The document's mint log does not hold the piece's step.
    Unminted {
        /// The step.
        step: StepId,
    },
    /// A move's variable is of another kind than the move's number, or
    /// the document's mint log does not hold it (a file's fault, never a
    /// door's).
    Scalar {
        /// The move.
        at: LineMove,
        /// The variable.
        var: VarId,
        /// Its kind, `None` where the log does not hold it.
        found: Option<crate::VarKind>,
    },
}

/// **How a node turns its section about a line** ([`Doc::line_fault`]),
/// which decides the lines that can be its axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineReader {
    /// A revolve, which a side of its own profile may be the axis of.
    Revolve,
    /// A screw with its section beside the axis and clear of it, so no
    /// piece of the section is the axis.
    ScrewBeside,
    /// A screw with an outline round the axis. The outline lies along each
    /// piece of its own and no profile is drawn in its coordinates, so the
    /// lines left are its x and y axes, moved.
    ScrewAround,
}

impl LineFault {
    /// What to do about it for `reader`, where the fault itself says no
    /// way out.
    pub(crate) fn recourse(&self, reader: LineReader) -> &'static str {
        match (self, reader) {
            (Self::Scalar { .. }, _) => "write the slides as lengths and the spin as an angle",
            (_, LineReader::ScrewAround) => {
                "turn about the outline's own x or y axis, moved clear of it"
            }
            (_, LineReader::ScrewBeside) => {
                "turn about the profile's own x or y axis, moved clear of it, or about a straight \
                 piece of another profile drawn on the same frame"
            }
            (Self::OtherCoordinates { .. }, LineReader::Revolve) => {
                "turn about a line of the profile being turned, or of a profile drawn on the \
                 same frame"
            }
            (
                Self::OwnPiece { .. }
                | Self::NoSuchPiece { .. }
                | Self::Arc { .. }
                | Self::Unminted { .. },
                LineReader::Revolve,
            ) => "name a straight piece that the profile draws, or its x or y axis moved",
        }
    }
}

impl crate::Say for LineFault {
    fn say(&self, f: &mut crate::Sentence, by: crate::Speaker<'_>) -> core::fmt::Result {
        match self {
            Self::OtherCoordinates { of } => crate::say!(
                f,
                "it is a line of ",
                by.node(*of),
                ", which is drawn in other coordinates"
            ),
            Self::OwnPiece { piece } => write!(
                f,
                "the {} it runs along is the section's own, and a screw's section is clear of \
                 its axis",
                piece.role
            ),
            Self::NoSuchPiece { piece } => write!(f, "the step it reads draws no {}", piece.role),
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
impl core::fmt::Display for LineFault {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, crate::Speaker::TAG, f)
    }
}

impl<P: ProfilePayload> Doc<P> {
    /// **What is wrong with the line `def` whoever reads it**: a piece of
    /// a step the document never minted, or a move holding another kind
    /// than its number's. A variable or a step the document minted and no
    /// longer holds is legal: its reader is unresolved, refused at
    /// evaluation (VR7).
    pub(crate) fn line_shape_fault(&self, def: &Pose2Def) -> Option<LineFault> {
        if let Some(piece) = def.piece()
            && !self.mint.has_step(piece.step)
        {
            return Some(LineFault::Unminted { step: piece.step });
        }
        def.scalars().into_iter().find_map(|(at, &var)| {
            let found = match self.var(var) {
                None if self.mint.has_var(var) => return None,
                held => held.map(crate::Var::kind),
            };
            let holds = found.is_some_and(|kind| kind.dimension() == Some(at.dimension()));
            (!holds).then_some(LineFault::Scalar { at, var, found })
        })
    }

    /// **Why the line `node` turns its section about is no axis of it**:
    /// not in the section's coordinates, or, for a screw, a piece of the
    /// section itself. `None` for a node that reads no line, one that
    /// turns about a line that can be its axis, and one with a read the
    /// document no longer resolves, which evaluation refuses. No value moves it, so
    /// the edit door and the load door both ask it.
    ///
    /// A line is scoped to its coordinates (DESIGN `[variables.poses]`),
    /// which profiles share where they are drawn on one frame
    /// ([`Self::share_coordinates`]): a piece is of the profile holding
    /// its step, and an axis is of the profiles the line's readers read,
    /// which all share theirs.
    pub(crate) fn line_fault(&self, id: RecipeNodeId, node: &Node<P>) -> Option<LineFault> {
        let (section, axis) = node.turned()?;
        let (_, line) = self.axis_line(node)?;
        let turned = self.operation_of(section)?;
        let Some(piece) = line.piece() else {
            let of = self
                .nodes
                .iter()
                .filter(|&(&at, _)| at != id)
                .filter_map(|(_, other)| other.turned())
                .filter(|&(_, read)| read == axis)
                .find_map(|(section, _)| {
                    self.operation_of(section)
                        .filter(|&of| !self.share_coordinates(of, turned))
                })?;
            return Some(LineFault::OtherCoordinates { of });
        };
        let of = self.profile_of_step(piece.step)?;
        if !self.share_coordinates(of, turned) {
            return Some(LineFault::OtherCoordinates { of });
        }
        if of == turned && node.line_reader() != Some(LineReader::Revolve) {
            return Some(LineFault::OwnPiece {
                piece: piece.clone(),
            });
        }
        let Some(Node::Profile(payload)) = self.nodes.get(&of) else {
            unreachable!("a path shares its coordinates with no other section")
        };
        // A program that draws nothing is refused as a program.
        match payload.partition().ok()?.straight(piece) {
            None => Some(LineFault::NoSuchPiece {
                piece: piece.clone(),
            }),
            Some(false) => Some(LineFault::Arc {
                piece: piece.clone(),
            }),
            Some(true) => None,
        }
    }

    /// **Whether the profiles `a` and `b` are in one set of 2-D
    /// coordinates**: one profile, or two drawn on one frame. A free
    /// profile shares its coordinates with no other.
    fn share_coordinates(&self, a: RecipeNodeId, b: RecipeNodeId) -> bool {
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

    /// The first node whose line can be no axis of its section
    /// ([`Self::line_fault`]), and how it reads the line.
    pub(crate) fn first_line_fault(&self) -> Option<(RecipeNodeId, LineReader, LineFault)> {
        self.nodes
            .iter()
            .find_map(|(&id, node)| Some((id, node.line_reader()?, self.line_fault(id, node)?)))
    }

    /// **The profile or path whose program draws `piece`**, `None` where
    /// none does: its step is in no program, or the program holding the
    /// step draws no such piece at it. It is read off the program's
    /// structure ([`ProfilePayload::partition`]), so no value moves it.
    pub(crate) fn profile_drawing(&self, piece: &DrawnPiece) -> Option<RecipeNodeId> {
        let of = self.profile_of_step(piece.step)?;
        let Some(Node::Profile(payload) | Node::Path(payload)) = self.nodes.get(&of) else {
            unreachable!("a step is held by the program found holding it")
        };
        payload.partition().ok()?.straight(piece).map(|_| of)
    }

    /// The profile or path whose program holds the step `step`, if one
    /// does.
    pub(crate) fn profile_of_step(&self, step: StepId) -> Option<RecipeNodeId> {
        self.nodes.iter().find_map(|(&id, node)| match node {
            Node::Profile(p) | Node::Path(p) => p
                .step_ids()?
                .iter()
                .flatten()
                .any(|&held| held == step)
                .then_some(id),
            _ => None,
        })
    }
}
