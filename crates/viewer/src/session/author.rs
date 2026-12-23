//! **The authoring specs and their lowering to nodes**: what one
//! creation form authors, in the vocabulary the form fills in.
//!
//! A VOCABULARY. These hold no session state at all — a spec is a
//! payload the panels build and the session lowers.
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use pncad::document::AuthoredNode;
use pncad::document::{Bodies, BodyRead, Formula, Node};
use pncad::topo::BooleanOp;

/// The payload of one pattern form (GAUTH-4), beside the other
/// authoring spec for the reason it is here at all: it names what a
/// form authors.
///
/// `Explicit` has no arm by the plan's ruling: a list of absolute
/// frames is not a form's job.
///
/// **The numbers are `Expr`, not numbers** — see [`super::SessionOp`]'s
/// note on the authoring vocabulary — and **a direction is never
/// numbers** (D10 `[variables.poses]`): it is one of the pattern's
/// space's axes, or picked geometry the pattern reads, so it follows
/// that geometry when it is edited ([`PatternDirection`]).
#[derive(Clone, Debug, PartialEq)]
pub enum PatternRuleSpec {
    /// Stepped along a direction ([`pncad::pattern::linear_pattern`]):
    /// each member slid `scalar(k)·spacing` along it.
    Linear {
        /// The direction stepped along.
        direction: PatternDirection,
        /// Distance between copies (`Length`).
        spacing: Formula,
    },
    /// Stepped around an axis ([`pncad::pattern::circular_pattern`]):
    /// each member spun `scalar(k)·step` about it, from where the body
    /// stands.
    Circular {
        /// The axis turned about: a picked edge's line or a round face's
        /// axis, or one of the space's axes through its origin.
        axis: PatternDirection,
        /// Angular step between copies (`Angle`).
        step: Formula,
    },
}

/// **A pattern's direction or axis, as the form names it**: one of the
/// pattern's space's axes, or geometry picked in the viewport, read in
/// the space the pattern places into.
#[derive(Clone, Debug, PartialEq)]
pub enum PatternDirection {
    /// One of the space's axes (through its origin, for a ring).
    Axis(pncad::document::TargetAxis),
    /// A picked edge's line: a straight edge's, or a round edge's axis.
    Edge(super::select::EdgeSelection),
    /// A picked face: a flat face's normal for a row; a round face's
    /// carrier axis for a row or a ring.
    Face(super::select::FaceSelection),
}

/// **Which copy of a pattern one part form selects** — the
/// authoring counterpart of an indexed read (`BodyRead::indexed`), beside
/// [`PatternRuleSpec`] for its reason: it names what a form authors,
/// in the numbers a form holds.
///
/// **The index is an `i64`, not an `Expr`**: a form holds a number,
/// and the session mints the `Formula::count` literal of the indexed
/// read ([`crate::combine::part_node`]), the same division of labour
/// [`super::SessionOp::AddPattern`]'s count already takes.
///
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartSelectSpec {
    /// The `i`-th member of a family.
    Instance(i64),
}

/// **What one boolean authors**: the operation and its operands, in
/// the shape the node it lowers to takes ([`BooleanSpec::node`]). Each
/// operand is a body read: a body, a split's half by its port, or one
/// member of a family by its indices (`xs[i]`, [`BodyRead::indexed`]).
///
/// Union and intersect take a LIST — any count is a document the door
/// accepts (one member builds that body, none the typed empty body,
/// and a node spelled twice glues) — while subtract's operands are not
/// interchangeable: `from` is the body KEPT and each `tool` a body
/// REMOVED, the cut the fold over them (DM4). Three arms rather than an
/// operation beside a list, so a subtraction with no body kept has no
/// spelling.
#[derive(Clone, Debug, PartialEq)]
pub enum BooleanSpec {
    /// The material in any member, members in fold order.
    Union(Vec<BodyRead<Formula>>),
    /// The material in every member, members in fold order.
    Intersect(Vec<BodyRead<Formula>>),
    /// `from` with every tool cut away, the tools in pick order.
    Subtract {
        /// The body kept.
        from: BodyRead<Formula>,
        /// The bodies removed.
        tool: Vec<BodyRead<Formula>>,
    },
}

impl BooleanSpec {
    /// The operation — the kernel's enum, the boolean form's choice.
    pub fn op(&self) -> BooleanOp {
        match self {
            Self::Union(_) => BooleanOp::Union,
            Self::Intersect(_) => BooleanOp::Intersect,
            Self::Subtract { .. } => BooleanOp::Subtract,
        }
    }

    /// Every operand, in the node's order: the members, or `from`
    /// then each tool.
    pub fn operands(&self) -> Vec<BodyRead<Formula>> {
        match self {
            Self::Union(members) | Self::Intersect(members) => members.clone(),
            Self::Subtract { from, tool } => core::iter::once(from.clone())
                .chain(tool.iter().cloned())
                .collect(),
        }
    }

    /// **The same operation over `operands`**, in the node's order —
    /// [`Self::operands`]' inverse, for a door that reads an operand
    /// through a placement.
    ///
    /// # Panics
    ///
    /// A subtraction given no operand: the list is always one
    /// [`Self::operands`] answered, re-read.
    #[must_use]
    pub fn with_operands(&self, operands: Vec<BodyRead<Formula>>) -> Self {
        match self {
            Self::Union(_) => Self::Union(operands),
            Self::Intersect(_) => Self::Intersect(operands),
            Self::Subtract { .. } => {
                let mut operands = operands.into_iter();
                let Some(from) = operands.next() else {
                    unreachable!("a subtraction's operands hold its body kept")
                };
                Self::Subtract {
                    from,
                    tool: operands.collect(),
                }
            }
        }
    }

    /// Lower to the node.
    pub fn node(&self) -> AuthoredNode {
        let spelled = |members: &[BodyRead<Formula>]| Bodies::spelled(members.to_vec());
        match self {
            Self::Union(members) => Node::Union {
                members: spelled(members),
            },
            Self::Intersect(members) => Node::Intersect {
                members: spelled(members),
            },
            Self::Subtract { from, tool } => Node::Subtract {
                from: from.clone(),
                tool: spelled(tool),
            },
        }
    }
}

/// **One placement a combine writes so that its operands share a
/// space** (D10 `[placement.spaces]`): what the control that presses it
/// names (`crates/viewer/README.md`, *Place*), carried by the op so the
/// door writes no other.
#[derive(Clone, Debug, PartialEq)]
pub enum Relation {
    /// An operand nothing places, one member of a family (`xs[i]`)
    /// included: a copy of it is placed into `into` by the identity
    /// bundle, and the combine reads the copy.
    Place {
        /// The body placed.
        body: BodyRead<Formula>,
        /// The space the operands are brought into.
        into: pncad::document::VarId,
    },
    /// A copy, or a pattern's family read whole: its placement's target
    /// becomes `into`, its bundle as written.
    Move {
        /// The placement moved: a copy's own, or the pattern's.
        placement: pncad::document::RecipeNodeId,
        /// The space the operands are brought into.
        into: pncad::document::VarId,
    },
}

impl Relation {
    /// The space it brings its operand into.
    pub fn into_space(&self) -> pncad::document::VarId {
        match self {
            Self::Place { into, .. } | Self::Move { into, .. } => *into,
        }
    }
}

/// **The offer a seat for one body makes of a family it refuses**: the
/// creation once per member, and the words of the control that takes it,
/// which name every relation it writes.
#[derive(Clone, Debug, PartialEq)]
pub struct EachOffer {
    /// The creation.
    pub creation: EachMember,
    /// The control's label.
    pub label: String,
}

/// **A creation written once per member of the family its seat for one
/// body reads** ([`super::SessionOp::EachMember`], D10
/// `[repetition]`): `{k in xs: op(xs[k])}`. The creation is written
/// inside the binder the family is yielded from, its seat reading the
/// member at the binder's own indices, and the binder yields what it
/// makes. One arm per creation whose seat for one body a graph pick
/// fills, each holding that creation's payload with the family at the
/// seat.
#[derive(Clone, Debug, PartialEq)]
pub enum EachMember {
    /// A split of each member ([`super::SessionOp::AddSplit`]).
    Split {
        /// The family split.
        target: pncad::document::Operand,
        /// The plane each member is cut along.
        plane: super::ToolPlane,
    },
    /// A mirror image of each member ([`super::SessionOp::AddMirror`]).
    Mirror {
        /// The family reflected.
        body: pncad::document::Operand,
        /// The plane each member is reflected across.
        plane: super::ToolPlane,
    },
    /// Each member with every tool cut away
    /// ([`super::SessionOp::AddBoolean`]'s subtract).
    Subtract {
        /// The family kept.
        from: pncad::document::Operand,
        /// The bodies removed from each member.
        tool: Vec<BodyRead<Formula>>,
        /// The placements it writes to bring the tools into the family's
        /// space.
        relates: Vec<Relation>,
    },
}

impl EachMember {
    /// **The creation once**, its seat reading the family whole: the
    /// op whose refusal offers this.
    #[must_use]
    pub fn op(&self) -> super::SessionOp {
        use super::SessionOp;
        match self {
            Self::Split { target, plane } => SessionOp::AddSplit {
                target: target.clone(),
                plane: plane.clone(),
            },
            Self::Mirror { body, plane } => SessionOp::AddMirror {
                body: body.clone(),
                plane: plane.clone(),
            },
            Self::Subtract {
                from,
                tool,
                relates,
            } => SessionOp::AddBoolean {
                spec: BooleanSpec::Subtract {
                    from: BodyRead::plain(from.clone()),
                    tool: tool.clone(),
                },
                relates: relates.clone(),
            },
        }
    }

    /// The family the seat for one body reads.
    #[must_use]
    pub fn family(&self) -> &pncad::document::Operand {
        match self {
            Self::Split { target: family, .. }
            | Self::Mirror { body: family, .. }
            | Self::Subtract { from: family, .. } => family,
        }
    }
}
