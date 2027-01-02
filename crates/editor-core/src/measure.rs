//! The measurement vocabulary (ERROR-DESIGN E3, CONTACT-DESIGN C5).
//!
//! A [`Measure`](crate::Node::Measure) node is an operation holding ONE
//! [`MeasurePrimitive`]: a closed-form measurement of two sited
//! references (three where a part is projected), the diameter of one, or
//! the count of a body's solids. It
//! defines one scalar output of the primitive's
//! dimension, and that output is **observed** (D10): a function of the
//! built geometry rather than of what was written, read only by an
//! [`Assertion`](crate::Node::Assertion), directly or through a
//! definition.
//!
//! Arithmetic over measured values is an ordinary `Defined` variable
//! over the measures' outputs: there is one arithmetic language, the
//! formula's.

use geom_brep::recourse::{RefusedArm, RefusedSide, SizedDecision};
use geom_core::{Decide, SizedPass};

use crate::expr::Dimension;
use crate::node::SitedRef;

/// Which closed-form measurement a measure computes, over which
/// references `R`: two, three for the offset of a projection
/// ([`OffsetOf::Project`]), or one for a diameter or a count.
///
/// A [`crate::Node::Measure`] holds one over its reads (a stored
/// node's [`crate::VarId`]s, authored as [`SitedRef`]s); another
/// reference type is the same primitive read elsewhere, through
/// [`Self::try_map`].
///
/// The v1 carrier scope is stated on each door in
/// [`mod@crate::eval::measure`], where the closed forms live: this
/// enum names WHAT is measured, and a pair of carriers the closed form
/// has no arm for is a typed evaluation refusal
/// ([`MeasureUnsupported`](crate::eval::measure::MeasureUnsupported)), never a
/// guess.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(try_from = "MeasurePrimitiveWire<R>")]
#[serde(bound(deserialize = "R: serde::Deserialize<'de>"))]
pub enum MeasurePrimitive<R = SitedRef> {
    /// The distance between two referenced entities → [`Dimension::Length`]:
    /// a face, an edge or a vertex, or a pose (a point, a plane, a frame as
    /// its xy plane) read off a cell or a split's tool. Two flat faces read
    /// as their [`Self::Gap`], without its sign. An axis is endless, so
    /// nothing has one distance from it: it is read by [`Self::Offset`] and
    /// [`Self::MinDistance`].
    Distance {
        /// The first entity.
        a: R,
        /// The second.
        b: R,
    },
    /// The angle between two referenced entities → [`Dimension::Angle`].
    Angle {
        /// The first entity.
        a: R,
        /// The second.
        b: R,
    },
    /// C5's SIGNED gap between a mating pair → [`Dimension::Length`].
    ///
    /// **Argument order is the mating ROLE**, not a symmetry: `outer`
    /// is the containing carrier (the plane the offset is measured
    /// FROM, the outer of two nested faces) and `inner` the contained
    /// one, authored rather than inferred from which radius is larger.
    /// Two faces are read by both material sides: an opposed pair (a
    /// rod on a plate, two rods side by side, a pin in a bore) reads the
    /// same in either order, and an aligned one (a flush pair, two
    /// coaxial rods end to end) negates. Two flat faces are read over
    /// `inner` alone, as its mean height over `outer`'s whole plane, and
    /// refuse where its heights differ by more than the band.
    ///
    /// Each reference is a face, an edge or a vertex, so a gap is taken
    /// between two cells at whatever dimension they are
    /// (`[assertions.quiet]`), or a plane pose (a split's tool, a frame
    /// as its xy plane) against a point. Between a face and a
    /// lower-dimensional cell, or an edge and a vertex, the
    /// higher-dimensional cell's material reads the other in either
    /// seat; between two edges or two vertices the outer's reads the
    /// inner ([`mod@crate::eval::measure`]).
    Gap {
        /// The containing carrier.
        outer: R,
        /// The contained carrier.
        inner: R,
    },
    /// **How far `of` stands from the whole of `from`** →
    /// [`Dimension::Length`] (ERROR-DESIGN E3): the one distance that the
    /// points of `of` have from it, never negative since an axis has no
    /// side. `from` is an axis, the endless line.
    ///
    /// It goes one way: what is measured has to end, so an axis stands in
    /// `of` only projected, as the stretch of it beside a part. A stretch
    /// along which the distance is not one number, to within the band,
    /// refuses at evaluation.
    Offset {
        /// What is measured.
        of: OffsetOf<R>,
        /// What it is measured from, carried on past any part: an axis.
        from: R,
    },
    /// **How near two things pass** → [`Dimension::Length`] (ERROR-DESIGN
    /// E3): the least distance between two axes, each the endless line, or
    /// between a point and an axis. Two axes that meet are at 0, however
    /// far from their parts.
    MinDistance {
        /// The first axis or point.
        a: R,
        /// The second.
        b: R,
    },
    /// **The number of solids in a body** → [`Dimension::Count`]: `0` for
    /// ∅, the body of no solids (`docs/DESIGN.md`
    /// `[topology.conventions]`). An assertion over it states that a body
    /// exists (`solids(x) ≥ 1`) or is one piece (`solids(x) = 1`)
    /// (`[assertions]`).
    Solids {
        /// The body counted.
        of: R,
    },
    /// **The diameter of what is round** → [`Dimension::Length`]: twice
    /// the radius of a cylinder's or a sphere's face, or of a circular
    /// edge, whole or a part of its turn. A face or an edge of any other
    /// carrier has none and refuses at evaluation.
    Diameter {
        /// The face or the edge.
        of: R,
    },
}

/// **What an offset is taken of** ([`MeasurePrimitive::Offset`]).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(deny_unknown_fields)]
pub enum OffsetOf<R> {
    /// A point: a vertex, or a point pose.
    Cell(R),
    /// **`project(of, onto)`: the points of the axis `onto` nearest to the
    /// points of `of`**, the stretch of the line beside it. `of` is a face,
    /// several faces of one body, or a body, all of its faces.
    Project {
        /// The part beside the line.
        of: R,
        /// The axis, the endless line.
        onto: R,
    },
}

impl<R> OffsetOf<R> {
    /// The same over other references, in argument order.
    fn try_map<R2, E>(&self, f: &mut impl FnMut(&R) -> Result<R2, E>) -> Result<OffsetOf<R2>, E> {
        Ok(match self {
            Self::Cell(of) => OffsetOf::Cell(f(of)?),
            Self::Project { of, onto } => OffsetOf::Project {
                of: f(of)?,
                onto: f(onto)?,
            },
        })
    }
}

/// **The measure primitive as a file holds it**: the live primitives,
/// and the one a file saved before the clearance assertion may still
/// carry. One pass, no backtracking: the variant tag picks the arm.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
enum MeasurePrimitiveWire<R> {
    Distance {
        a: R,
        b: R,
    },
    Angle {
        a: R,
        b: R,
    },
    Gap {
        outer: R,
        inner: R,
    },
    Offset {
        of: OffsetOf<R>,
        from: R,
    },
    MinDistance {
        a: R,
        b: R,
    },
    Solids {
        of: R,
    },
    Diameter {
        of: R,
    },
    /// The retired measured minimum ([`RetiredMinClearance`]).
    MinClearance {
        #[allow(dead_code)]
        a: R,
        #[allow(dead_code)]
        b: R,
    },
}

/// **A file's `min_clearance` measure, refused by name.** A clearance is
/// a requirement, not a measurement (ERROR-DESIGN E3's amendment): the
/// measured minimum it once was is retired, and a document states the
/// requirement as a clearance assertion over the same two seats
/// ([`crate::Claim::Clearance`], `Node::clearance`). A file that still
/// holds the measure loads as this refusal, which says what replaced it,
/// rather than as an unknown variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetiredMinClearance;

impl core::fmt::Display for RetiredMinClearance {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(
            "the min_clearance measure is retired: a clearance is a requirement, not a \
             measurement. Recourse: re-author it as a clearance assertion over the same two \
             seats (`clearance(a, b) ≥ c`, `≤ c`, `= c` or a band)",
        )
    }
}

impl<R> TryFrom<MeasurePrimitiveWire<R>> for MeasurePrimitive<R> {
    type Error = RetiredMinClearance;

    fn try_from(wire: MeasurePrimitiveWire<R>) -> Result<Self, Self::Error> {
        match wire {
            MeasurePrimitiveWire::Distance { a, b } => Ok(Self::Distance { a, b }),
            MeasurePrimitiveWire::Angle { a, b } => Ok(Self::Angle { a, b }),
            MeasurePrimitiveWire::Gap { outer, inner } => Ok(Self::Gap { outer, inner }),
            MeasurePrimitiveWire::Offset { of, from } => Ok(Self::Offset { of, from }),
            MeasurePrimitiveWire::MinDistance { a, b } => Ok(Self::MinDistance { a, b }),
            MeasurePrimitiveWire::Solids { of } => Ok(Self::Solids { of }),
            MeasurePrimitiveWire::Diameter { of } => Ok(Self::Diameter { of }),
            MeasurePrimitiveWire::MinClearance { .. } => Err(RetiredMinClearance),
        }
    }
}

impl MeasurePrimitive<crate::Operand> {
    /// **How far the axis of the round face `of` stands from the axis of the
    /// round face `from`**, along the stretch of it beside `of`:
    /// `offset(project(of, onto axis of of), from axis of from)`. What the
    /// two faces of a pair of holes or pins are asked for the distance
    /// between their centres by.
    #[must_use]
    pub fn axes_apart(of: impl Into<crate::Operand>, from: impl Into<crate::Operand>) -> Self {
        let axis = |of| crate::Operand::Pose(Box::new(crate::pose::PoseDef::Axis { of }));
        let of = of.into();
        Self::Offset {
            of: OffsetOf::Project {
                of: of.clone(),
                onto: axis(of),
            },
            from: axis(from.into()),
        }
    }
}

impl<R> MeasurePrimitive<R> {
    /// The F1 dimension this primitive yields, fixed per primitive.
    pub fn dim(&self) -> Dimension {
        match self {
            Self::Distance { .. }
            | Self::Gap { .. }
            | Self::Offset { .. }
            | Self::MinDistance { .. }
            | Self::Diameter { .. } => Dimension::Length,
            Self::Angle { .. } => Dimension::Angle,
            Self::Solids { .. } => Dimension::Count,
        }
    }

    /// The references, in argument order: two for a pair's closed form,
    /// three for the offset of a projection (the part, the axis it is
    /// projected onto, the axis it is measured from), one for a diameter or
    /// a count.
    pub fn refs(&self) -> Vec<&R> {
        match self {
            Self::Distance { a, b } | Self::Angle { a, b } | Self::MinDistance { a, b } => {
                vec![a, b]
            }
            Self::Gap { outer, inner } => vec![outer, inner],
            Self::Offset {
                of: OffsetOf::Cell(of),
                from,
            } => vec![of, from],
            Self::Offset {
                of: OffsetOf::Project { of, onto },
                from,
            } => vec![of, onto, from],
            Self::Solids { of } | Self::Diameter { of } => vec![of],
        }
    }

    /// The references, in argument order, exclusive.
    pub fn refs_mut(&mut self) -> Vec<&mut R> {
        match self {
            Self::Distance { a, b } | Self::Angle { a, b } | Self::MinDistance { a, b } => {
                vec![a, b]
            }
            Self::Gap { outer, inner } => vec![outer, inner],
            Self::Offset {
                of: OffsetOf::Cell(of),
                from,
            } => vec![of, from],
            Self::Offset {
                of: OffsetOf::Project { of, onto },
                from,
            } => vec![of, onto, from],
            Self::Solids { of } | Self::Diameter { of } => vec![of],
        }
    }

    /// The same primitive over other references, `f` applied to each
    /// in argument order; the first refusal is the answer.
    ///
    /// # Errors
    ///
    /// `f`'s first.
    pub fn try_map<R2, E>(
        &self,
        mut f: impl FnMut(&R) -> Result<R2, E>,
    ) -> Result<MeasurePrimitive<R2>, E> {
        Ok(match self {
            Self::Distance { a, b } => MeasurePrimitive::Distance { a: f(a)?, b: f(b)? },
            Self::Angle { a, b } => MeasurePrimitive::Angle { a: f(a)?, b: f(b)? },
            Self::Gap { outer, inner } => MeasurePrimitive::Gap {
                outer: f(outer)?,
                inner: f(inner)?,
            },
            Self::Offset { of, from } => MeasurePrimitive::Offset {
                of: of.try_map(&mut f)?,
                from: f(from)?,
            },
            Self::MinDistance { a, b } => MeasurePrimitive::MinDistance { a: f(a)?, b: f(b)? },
            Self::Solids { of } => MeasurePrimitive::Solids { of: f(of)? },
            Self::Diameter { of } => MeasurePrimitive::Diameter { of: f(of)? },
        })
    }

    /// The same primitive over other references, `f` applied to each in
    /// argument order.
    pub fn map<R2>(&self, mut f: impl FnMut(&R) -> R2) -> MeasurePrimitive<R2> {
        match self.try_map(|r| Ok::<_, core::convert::Infallible>(f(r))) {
            Ok(mapped) => mapped,
            Err(never) => match never {},
        }
    }

    /// The primitive's name, for diagnostics and the wire.
    pub fn verb(&self) -> &'static str {
        self.kind().verb()
    }

    /// Which primitive this is, without its references.
    pub fn kind(&self) -> MeasureVerb {
        match self.reads() {
            MeasureReads::Pair { measure, .. } => measure.into(),
            MeasureReads::Stretch { .. } => MeasureVerb::OffsetOfProjection,
            MeasureReads::Solids { .. } => MeasureVerb::Solids,
            MeasureReads::Diameter { .. } => MeasureVerb::Diameter,
        }
    }

    /// **What this primitive reads**: a measure between two references,
    /// in argument order, the part and the two axes the offset of a
    /// projection does, the one body a count of solids reads, or the one
    /// face or edge a diameter does. The one split a reader of any
    /// shape makes, so a reader of two carriers holds a [`PairMeasure`]
    /// and needs no arm for the others.
    pub fn reads(&self) -> MeasureReads<'_, R> {
        match self {
            Self::Distance { a, b } => MeasureReads::Pair {
                measure: PairMeasure::Distance,
                refs: [a, b],
            },
            Self::Angle { a, b } => MeasureReads::Pair {
                measure: PairMeasure::Angle,
                refs: [a, b],
            },
            Self::Gap { outer, inner } => MeasureReads::Pair {
                measure: PairMeasure::Gap,
                refs: [outer, inner],
            },
            Self::MinDistance { a, b } => MeasureReads::Pair {
                measure: PairMeasure::MinDistance,
                refs: [a, b],
            },
            Self::Offset {
                of: OffsetOf::Cell(of),
                from,
            } => MeasureReads::Pair {
                measure: PairMeasure::Offset,
                refs: [of, from],
            },
            Self::Offset {
                of: OffsetOf::Project { of, onto },
                from,
            } => MeasureReads::Stretch { of, onto, from },
            Self::Solids { of } => MeasureReads::Solids { of },
            Self::Diameter { of } => MeasureReads::Diameter { of },
        }
    }
}

/// **What a [`MeasurePrimitive`] reads** ([`MeasurePrimitive::reads`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeasureReads<'a, R> {
    /// A measure between two references, in argument order (a gap's
    /// outer, then its inner).
    Pair {
        /// The measure.
        measure: PairMeasure,
        /// Its two references.
        refs: [&'a R; 2],
    },
    /// The offset of a projection ([`OffsetOf::Project`]).
    Stretch {
        /// The part whose stretch of `onto` is measured.
        of: &'a R,
        /// The axis it is projected onto.
        onto: &'a R,
        /// The axis it is measured from.
        from: &'a R,
    },
    /// A count of the solids of one body.
    Solids {
        /// The body counted.
        of: &'a R,
    },
    /// The diameter of one face or edge.
    Diameter {
        /// The face or the edge.
        of: &'a R,
    },
}

/// **A measure between two references**: every [`MeasureVerb`] but the
/// count of solids and the diameter, which read one, and the offset of a
/// projection, which reads three. A reader that
/// compares two carriers (the closed forms, the quieting rule, a
/// two-seat assertion) holds one of these, so neither reaches it.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum PairMeasure {
    /// [`MeasurePrimitive::Distance`].
    Distance,
    /// [`MeasurePrimitive::Angle`].
    Angle,
    /// [`MeasurePrimitive::Gap`].
    Gap,
    /// [`MeasurePrimitive::Offset`] of a point.
    Offset,
    /// [`MeasurePrimitive::MinDistance`].
    MinDistance,
}

impl PairMeasure {
    /// The primitive's name, as [`MeasureVerb::verb`] says it.
    #[must_use]
    pub const fn verb(self) -> &'static str {
        self.kind().verb()
    }

    /// This measure as a [`MeasureVerb`].
    #[must_use]
    pub const fn kind(self) -> MeasureVerb {
        match self {
            Self::Distance => MeasureVerb::Distance,
            Self::Angle => MeasureVerb::Angle,
            Self::Gap => MeasureVerb::Gap,
            Self::Offset => MeasureVerb::Offset,
            Self::MinDistance => MeasureVerb::MinDistance,
        }
    }

    /// The F1 dimension it yields: an angle's is `Angle`, every other's
    /// `Length`.
    #[must_use]
    pub const fn dim(self) -> Dimension {
        match self {
            Self::Angle => Dimension::Angle,
            Self::Distance | Self::Gap | Self::Offset | Self::MinDistance => Dimension::Length,
        }
    }

    /// **The primitive this measure names over `a` and `b`**, in
    /// argument order (a gap's outer, then its inner; an offset's point,
    /// then what it is measured from).
    #[must_use]
    pub fn over<R>(self, a: R, b: R) -> MeasurePrimitive<R> {
        match self {
            Self::Distance => MeasurePrimitive::Distance { a, b },
            Self::Angle => MeasurePrimitive::Angle { a, b },
            Self::Gap => MeasurePrimitive::Gap { outer: a, inner: b },
            Self::Offset => MeasurePrimitive::Offset {
                of: OffsetOf::Cell(a),
                from: b,
            },
            Self::MinDistance => MeasurePrimitive::MinDistance { a, b },
        }
    }
}

impl From<PairMeasure> for MeasureVerb {
    fn from(measure: PairMeasure) -> Self {
        measure.kind()
    }
}

/// **Which primitive a measure is, and what its references admit**
/// (FORK-VTX): the kinds a reference of each primitive may read, fixed
/// by the primitive and checked at the edit and load doors as any
/// operand seat's kind is, since a selection's kind is fixed when it is
/// minted.
///
/// | primitive | a reference reads |
/// | --- | --- |
/// | `distance` | a `Face`, an `Edge` or a `Vertex`, or a `Point`, `Plane` or `Frame` pose |
/// | `angle` | a `Face` or an `Edge` |
/// | `gap` | a `Face`, an `Edge` or a `Vertex`, or a `Plane` or `Frame` pose |
/// | `offset` of a point | a `Vertex` or a `Point`, then an `Axis` |
/// | `offset` of a projection | a `Face`, a `Faces` or a `Body`, then an `Axis`, then an `Axis` |
/// | `min distance` | an `Axis`, a `Vertex` or a `Point` |
/// | `solids` | a `Body` |
/// | `diameter` | a `Face` or an `Edge` |
///
/// What stays at evaluation is the carrier CLASS (a cone face in a
/// `distance`, a pair with no closed form): a surface class is not a
/// kind ([`MeasureUnsupported`](crate::eval::measure::MeasureUnsupported)).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum MeasureVerb {
    /// [`MeasurePrimitive::Distance`].
    Distance,
    /// [`MeasurePrimitive::Angle`].
    Angle,
    /// [`MeasurePrimitive::Gap`].
    Gap,
    /// [`MeasurePrimitive::Offset`] of a point.
    Offset,
    /// [`MeasurePrimitive::Offset`] of a projection
    /// ([`OffsetOf::Project`]).
    OffsetOfProjection,
    /// [`MeasurePrimitive::MinDistance`].
    MinDistance,
    /// [`MeasurePrimitive::Solids`].
    Solids,
    /// [`MeasurePrimitive::Diameter`].
    Diameter,
}

impl MeasureVerb {
    /// The primitive's name, for diagnostics and the wire.
    #[must_use]
    pub const fn verb(self) -> &'static str {
        match self {
            Self::Distance => "distance",
            Self::Angle => "angle",
            Self::Gap => "gap",
            Self::Offset | Self::OffsetOfProjection => "offset",
            Self::MinDistance => "min distance",
            Self::Solids => "solids",
            Self::Diameter => "diameter",
        }
    }

    /// Whether the reference of this primitive at `seat`, its place in
    /// argument order ([`MeasurePrimitive::refs`]), may read a variable of
    /// `kind`.
    #[must_use]
    pub const fn admits(self, seat: u8, kind: crate::VarKind) -> bool {
        use crate::VarKind as K;
        match self {
            Self::Distance => matches!(
                kind,
                K::Face | K::Edge | K::Vertex | K::Point | K::Plane | K::Frame
            ),
            Self::Angle | Self::Diameter => matches!(kind, K::Face | K::Edge),
            Self::Gap => matches!(kind, K::Face | K::Edge | K::Vertex | K::Plane | K::Frame),
            Self::Offset if seat == 0 => matches!(kind, K::Vertex | K::Point),
            Self::OffsetOfProjection if seat == 0 => {
                matches!(kind, K::Face | K::Faces | K::Body)
            }
            Self::Offset | Self::OffsetOfProjection => matches!(kind, K::Axis),
            Self::MinDistance => matches!(kind, K::Axis | K::Vertex | K::Point),
            Self::Solids => matches!(kind, K::Body),
        }
    }

    /// **What to write instead where `kind` is not admitted at `seat`**: the
    /// measure that reads an axis, where one stands in a seat that reads
    /// none. `None` where the admitted kinds already say it.
    #[must_use]
    pub const fn instead(self, seat: u8, kind: crate::VarKind) -> Option<&'static str> {
        use crate::VarKind as K;
        match (self, kind) {
            (Self::Distance, K::Axis) => Some(READ_AN_AXIS_BY),
            (Self::Offset, K::Axis) if seat == 0 => Some(
                "measure the stretch of the axis beside a part, since the axis itself is \
                 endless: `offset(project(part, onto axis), from the other axis)`",
            ),
            _ => None,
        }
    }

    /// The admitted kinds as a reader says them, read off
    /// [`Self::admits`]: "a face, an edge or a vertex".
    #[must_use]
    pub fn admitted(self, seat: u8) -> String {
        use crate::VarKind as K;
        let said: Vec<String> = [
            K::Body,
            K::Face,
            K::Faces,
            K::Edge,
            K::Vertex,
            K::Point,
            K::Axis,
            K::Plane,
            K::Frame,
        ]
        .into_iter()
        .filter(|&kind| self.admits(seat, kind))
        .map(|kind| {
            let word = kind.to_string();
            format!("{} {word}", crate::sentence::article(&word))
        })
        .collect();
        match said.as_slice() {
            [] => String::new(),
            [one] => one.clone(),
            [init @ .., last] => format!("{} or {last}", init.join(", ")),
        }
    }
}

/// What a `distance` offers for an axis, which is endless, where one is
/// written and where a round face brings one: the measures that read it.
pub(crate) const READ_AN_AXIS_BY: &str = "for a point, write `offset(point, from axis)` or \
     `min distance(point, axis)`; for two axes, `offset(project(part, onto its axis), from the \
     other axis)` says how far apart they are beside the part, and `min distance(axis, other \
     axis)` how near the two endless lines pass";

/// One seat of a clearance assertion ([`Claim::Clearance`]), resolved:
/// the body the reference landed in, where it was read, and the faces
/// its entity kind selects.
///
/// The resolution is the evaluator's — it already walked the N5 ladder
/// to read the carrier of every other primitive's reference — so this
/// carries the ANSWER of that walk and no naming machinery.
pub struct ClearanceSeat<'b, T: geom_core::Real> {
    /// The node the body was read at.
    pub at: crate::node::RecipeNodeId,
    /// Which of that node's output bodies.
    pub index: u32,
    /// The path of the pick the body was read by, where it is one piece
    /// of the node's copy ([`crate::Doc::pick_path`]); `None` where it is
    /// the output itself.
    pub pick: Option<Vec<crate::VarId>>,
    /// The body, at this lane's scalar, as the question reads it: in its
    /// own coordinates, and the motion into the frame the question is
    /// read in ([`topo::clearance::Side::windows_at`]).
    pub read: topo::Seat<'b, T>,
    /// The faces in scope: every face of the body for a body-kind
    /// reference, the one face for a face-kind reference.
    pub faces: Vec<topo::entity::FaceKey>,
}

impl<'b, T: geom_core::Real> ClearanceSeat<'b, T> {
    /// The seat as the engine's side: the body and its faces, without
    /// the address.
    pub fn side(&self) -> topo::clearance::Side<'b, T> {
        topo::clearance::Side {
            body: self.read.body(),
            faces: self.faces.clone(),
        }
    }

    /// Whether two seats read one body: the same output of the same
    /// node, or the same piece of it. Two such seats that meet are at
    /// separation 0, read off the topology they share.
    pub fn same_body(&self, other: &Self) -> bool {
        self.at == other.at && self.index == other.index && self.pick == other.pick
    }
}

/// The relation an [`Assertion`](crate::Node::Assertion) states
/// between its value and its bound (D10: `≤`, `≥`, `=`).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum AssertionRelation {
    /// The measured quantity must be at least the bound.
    AtLeast,
    /// The measured quantity must be at most the bound.
    AtMost,
    /// The measured quantity must equal the bound, at the document's
    /// tolerance (a Zero margin, D4).
    Equal,
}

impl AssertionRelation {
    /// The relation as it reads in a report.
    pub fn symbol(self) -> &'static str {
        match self {
            Self::AtLeast => ">=",
            Self::AtMost => "<=",
            Self::Equal => "=",
        }
    }
}

/// **How an assertion bounds what it checks**: from below, from above,
/// at one value, or a band, which only a clearance's [`ClearanceBounds`]
/// has. [`crate::DocEdit::SetBoundShape`] writes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum BoundShape {
    /// `m ≥ c`.
    AtLeast,
    /// `m ≤ c`.
    AtMost,
    /// `m = c`.
    Equal,
    /// `lo ≤ clearance(a, b) ≤ hi`.
    Within,
}

impl BoundShape {
    /// The relation this shape holds a value to, `None` for a band.
    pub fn relation(self) -> Option<AssertionRelation> {
        match self {
            Self::AtLeast => Some(AssertionRelation::AtLeast),
            Self::AtMost => Some(AssertionRelation::AtMost),
            Self::Equal => Some(AssertionRelation::Equal),
            Self::Within => None,
        }
    }

    /// The shape in prose: `at least`, `at most`, `exactly`, `a band`.
    pub fn words(self) -> &'static str {
        match self {
            Self::AtLeast => "at least",
            Self::AtMost => "at most",
            Self::Equal => "exactly",
            Self::Within => "a band",
        }
    }

    /// **The ends of a clearance's band this shape holds**, low to high
    /// ([`ClearanceBounds::rows`]' order): `= c` holds the low end.
    pub fn ends(self) -> &'static [BoundEnd] {
        match self {
            Self::AtLeast | Self::Equal => &[BoundEnd::Low],
            Self::AtMost => &[BoundEnd::High],
            Self::Within => &[BoundEnd::Low, BoundEnd::High],
        }
    }
}

impl From<AssertionRelation> for BoundShape {
    fn from(relation: AssertionRelation) -> Self {
        match relation {
            AssertionRelation::AtLeast => Self::AtLeast,
            AssertionRelation::AtMost => Self::AtMost,
            AssertionRelation::Equal => Self::Equal,
        }
    }
}

/// **What an [`Assertion`](crate::Node::Assertion) claims** (E10, E3's
/// clearance amendment, DRAFT-DESIGN DR6): a relation between a scalar
/// variable and a bound, a clearance between two seats bounded below,
/// above or both, that a body releases along a pull, or that faces have
/// a least draft.
///
/// They are one node kind because they are one thing to every
/// reader but the evaluator: a report-only verdict that checks and
/// never places. A band is a clearance's alone, so the type admits it
/// nowhere else.
///
/// **On the wire a claim's fields are the node's** (`ClaimWire`): a
/// value claim reads `{value, bound, relation}`, a clearance `{a, b,
/// bounds}`, a release `{body, pull}` and a least draft `{faces, pull,
/// angle}`, read in one pass with no variant tried and abandoned.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(try_from = "ClaimWire<S>", into = "ClaimWire<S>")]
#[serde(bound(serialize = "", deserialize = ""))]
pub enum Claim<S: crate::expr::Slot = crate::VarId> {
    /// `value relation bound`.
    Value {
        /// The value checked: any scalar variable, typically an observed
        /// one (a measure's output, or a definition over outputs). Not a
        /// slot: it says what the claim is about, and its dimension is
        /// whatever the variable's is.
        value: S,
        /// The bound ([`crate::SlotId::Bound`]), in the value's
        /// dimension; a mismatch is a typed document error at every
        /// door, never a silent comparison of radians with metres.
        bound: S,
        /// How the value must relate to the bound: `>=`, `<=` or `=`.
        relation: AssertionRelation,
    },
    /// **`clearance(a, b)` within `bounds`.** Each seat reads a `Body`
    /// (all of its faces) or a `Face` (that one), the two seats of
    /// [`crate::OperandSlot::Cleared`]. No clearance value exists: the
    /// verdict comes from E7's sweep at the bounds, and the minimum is
    /// never computed.
    Clearance {
        /// The first seat.
        a: S::Read,
        /// The second.
        b: S::Read,
        /// The bounds, each a length.
        bounds: ClearanceBounds<S>,
    },
    /// **`body` releases along `pull`** (DRAFT-DESIGN DR6): some mould in
    /// two parts, opening along it, lets the body go. It has no bound: it
    /// holds where no part of the body overhangs another by more than ε
    /// ([`topo::releases_along`]).
    Releases {
        /// The body: a `Body` read.
        body: S::Read,
        /// The direction it is pulled in, read as a draft's own is
        /// ([`crate::Node::Draft`]). Which way along it does not change
        /// whether the body releases, and can change whether that is
        /// decided.
        pull: crate::pose::RoleRead<S::Read>,
    },
    /// **`faces` lean from `pull` by at least `angle` at every point**
    /// (DRAFT-DESIGN DR6, [`topo::least_draft`]).
    LeastDraft {
        /// The faces ([`crate::OperandSlot::Leaning`]): a `Faces` read, or
        /// a `Body` for all of its faces.
        faces: S::Read,
        /// The direction they are pulled in, as [`Self::Releases`]'s.
        pull: crate::pose::RoleRead<S::Read>,
        /// The angle asked ([`crate::SlotId::LeastDraft`], Angle), the
        /// quantity a draft's angle is.
        angle: S,
    },
}

impl<S: crate::expr::Slot> Claim<S> {
    /// **How the claim bounds what it checks** ([`BoundShape`]); `None`
    /// for one that has no choice of bound.
    pub fn shape(&self) -> Option<BoundShape> {
        match self {
            Self::Value { relation, .. } => Some((*relation).into()),
            Self::Clearance { bounds, .. } => Some(bounds.shape()),
            Self::Releases { .. } | Self::LeastDraft { .. } => None,
        }
    }

    /// The expression no slot addresses: a value claim's value. A
    /// claim's bounds are slots.
    pub(crate) fn payload(&self) -> Option<&S> {
        match self {
            Self::Value { value, .. } => Some(value),
            Self::Clearance { .. } | Self::Releases { .. } | Self::LeastDraft { .. } => None,
        }
    }

    /// The claim's expressions in their one order: a value claim's value
    /// then bound, a clearance's bounds low to high, a least draft's angle.
    pub fn exprs(&self) -> Vec<&S> {
        match self {
            Self::Value { value, bound, .. } => vec![value, bound],
            Self::Clearance { bounds, .. } => bounds.exprs(),
            Self::Releases { .. } => Vec::new(),
            Self::LeastDraft { angle, .. } => vec![angle],
        }
    }

    /// [`Self::exprs`], exclusive.
    pub fn exprs_mut(&mut self) -> Vec<&mut S> {
        match self {
            Self::Value { value, bound, .. } => vec![value, bound],
            Self::Clearance { bounds, .. } => bounds.exprs_mut(),
            Self::Releases { .. } => Vec::new(),
            Self::LeastDraft { angle, .. } => vec![angle],
        }
    }

    /// The same claim with every payload expression rewritten by `f` and
    /// every seat by `read`; the first refusal is the answer.
    ///
    /// # Errors
    ///
    /// `f`'s or `read`'s first.
    pub fn try_map<S2: crate::expr::Slot, E>(
        &self,
        mut f: impl FnMut(&S) -> Result<S2, E>,
        mut read: impl FnMut(crate::OperandSlot, &S::Read) -> Result<S2::Read, E>,
    ) -> Result<Claim<S2>, E> {
        Ok(match self {
            Self::Value {
                value,
                bound,
                relation,
            } => Claim::Value {
                value: f(value)?,
                bound: f(bound)?,
                relation: *relation,
            },
            Self::Clearance { a, b, bounds } => Claim::Clearance {
                a: read(crate::OperandSlot::Cleared(0), a)?,
                b: read(crate::OperandSlot::Cleared(1), b)?,
                bounds: bounds.try_map(&mut f)?,
            },
            Self::Releases { body, pull } => Claim::Releases {
                body: read(crate::OperandSlot::Released, body)?,
                pull: pull.try_map(|r| read(crate::OperandSlot::Pull, r))?,
            },
            Self::LeastDraft { faces, pull, angle } => Claim::LeastDraft {
                faces: read(crate::OperandSlot::Leaning, faces)?,
                pull: pull.try_map(|r| read(crate::OperandSlot::Pull, r))?,
                angle: f(angle)?,
            },
        })
    }
}

/// **A [`Claim`] as the wire spells it**: every field any claim
/// carries, each present for its own claim and absent for the others, so
/// one pass reads each and a mix refuses by name.
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(bound(serialize = "", deserialize = ""))]
pub(crate) struct ClaimWire<S: crate::expr::Slot> {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    value: Option<S>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    bound: Option<S>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    relation: Option<AssertionRelation>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    a: Option<S::Read>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    b: Option<S::Read>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    bounds: Option<ClearanceBounds<S>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    body: Option<S::Read>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    faces: Option<S::Read>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pull: Option<crate::pose::RoleRead<S::Read>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    angle: Option<S>,
}

impl<S: crate::expr::Slot> ClaimWire<S> {
    /// No field present: what each claim's own fields are written over.
    fn blank() -> Self {
        Self {
            value: None,
            bound: None,
            relation: None,
            a: None,
            b: None,
            bounds: None,
            body: None,
            faces: None,
            pull: None,
            angle: None,
        }
    }
}

impl<S: crate::expr::Slot> From<Claim<S>> for ClaimWire<S> {
    fn from(claim: Claim<S>) -> Self {
        match claim {
            Claim::Value {
                value,
                bound,
                relation,
            } => Self {
                value: Some(value),
                bound: Some(bound),
                relation: Some(relation),
                ..Self::blank()
            },
            Claim::Clearance { a, b, bounds } => Self {
                a: Some(a),
                b: Some(b),
                bounds: Some(bounds),
                ..Self::blank()
            },
            Claim::Releases { body, pull } => Self {
                body: Some(body),
                pull: Some(pull),
                ..Self::blank()
            },
            Claim::LeastDraft { faces, pull, angle } => Self {
                faces: Some(faces),
                pull: Some(pull),
                angle: Some(angle),
                ..Self::blank()
            },
        }
    }
}

impl<S: crate::expr::Slot> TryFrom<ClaimWire<S>> for Claim<S> {
    type Error = String;

    fn try_from(wire: ClaimWire<S>) -> Result<Self, String> {
        match wire {
            ClaimWire {
                value: Some(value),
                bound: Some(bound),
                relation: Some(relation),
                a: None,
                b: None,
                bounds: None,
                body: None,
                faces: None,
                pull: None,
                angle: None,
            } => Ok(Claim::Value {
                value,
                bound,
                relation,
            }),
            ClaimWire {
                value: None,
                bound: None,
                relation: None,
                a: Some(a),
                b: Some(b),
                bounds: Some(bounds),
                body: None,
                faces: None,
                pull: None,
                angle: None,
            } => Ok(Claim::Clearance { a, b, bounds }),
            ClaimWire {
                value: None,
                bound: None,
                relation: None,
                a: None,
                b: None,
                bounds: None,
                body: Some(body),
                faces: None,
                pull: Some(pull),
                angle: None,
            } => Ok(Claim::Releases { body, pull }),
            ClaimWire {
                value: None,
                bound: None,
                relation: None,
                a: None,
                b: None,
                bounds: None,
                body: None,
                faces: Some(faces),
                pull: Some(pull),
                angle: Some(angle),
            } => Ok(Claim::LeastDraft { faces, pull, angle }),
            _ => Err(
                "an assertion carries `value`, `bound` and `relation`, a clearance's `a`, `b` \
                 and `bounds`, a release's `body` and `pull`, or a least draft's `faces`, `pull` \
                 and `angle`, and nothing of another"
                    .to_owned(),
            ),
        }
    }
}

/// **A clearance's bounds**: below, above, or both. `= c` keeps its own
/// spelling, so a report reads the equation the author wrote, and is
/// decided as the band with `lo = hi = c`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub enum ClearanceBounds<S> {
    /// `clearance(a, b) ≥ c`.
    AtLeast(S),
    /// `clearance(a, b) ≤ c`.
    AtMost(S),
    /// `clearance(a, b) = c`.
    Equal(S),
    /// `lo ≤ clearance(a, b) ≤ hi`.
    Within {
        /// The lower bound.
        lo: S,
        /// The upper bound.
        hi: S,
    },
}

/// **Which end of a clearance's band a bound is**: the address of its
/// slot ([`crate::SlotId::ClearanceBound`]). `≥ c` and `= c` hold a low
/// end, `≤ c` a high one, and a band both.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum BoundEnd {
    /// The lower end.
    Low,
    /// The upper end.
    High,
}

impl BoundEnd {
    /// The end as a prose word.
    pub fn label(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::High => "high",
        }
    }
}

/// **What an end of reshaped bounds holds**
/// ([`ClearanceBounds::reshaped`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReshapedEnd<S> {
    /// The expression the end held before.
    Kept(S),
    /// Nothing: the end is new, and its writer chooses what it reads.
    Gained,
    /// What the given end reads, again: `= c` made a band is `[c, c]`.
    Echo(BoundEnd),
}

impl<S> ClearanceBounds<S> {
    /// **The shape these bounds have** ([`BoundShape`]).
    pub fn shape(&self) -> BoundShape {
        match self {
            Self::AtLeast(_) => BoundShape::AtLeast,
            Self::AtMost(_) => BoundShape::AtMost,
            Self::Equal(_) => BoundShape::Equal,
            Self::Within { .. } => BoundShape::Within,
        }
    }

    /// **Bounds in `shape`, each end what `end` answers for it**, asked
    /// low to high: the one map from a shape to its constructor, read
    /// through [`BoundShape::ends`].
    pub fn from_ends(shape: BoundShape, end: impl FnMut(BoundEnd) -> S) -> Self {
        let mut held = shape.ends().iter().copied().map(end);
        let mut next = || {
            held.next().unwrap_or_else(|| {
                unreachable!("a shape's constructor takes the ends `BoundShape::ends` names")
            })
        };
        match shape {
            BoundShape::AtLeast => Self::AtLeast(next()),
            BoundShape::AtMost => Self::AtMost(next()),
            BoundShape::Equal => Self::Equal(next()),
            BoundShape::Within => {
                let lo = next();
                Self::Within { lo, hi: next() }
            }
        }
    }

    /// The bounds' expressions, low to high, owned.
    fn into_parts(self) -> Vec<S> {
        match self {
            Self::AtLeast(c) | Self::AtMost(c) | Self::Equal(c) => vec![c],
            Self::Within { lo, hi } => vec![lo, hi],
        }
    }

    /// **These bounds in `shape`**, each end of the answer what it
    /// holds ([`ReshapedEnd`]), and beside them the ends only these
    /// bounds held, dropped, low to high.
    ///
    /// An end both shapes hold is kept. `= c` is both ends at `c`: made
    /// `≥` or `≤` it keeps `c` at the end the new shape holds, and made
    /// a band it keeps `c` low and echoes it high. Made `=`, bounds keep
    /// their low end, else their high one, and a band drops its high
    /// end. Any other end the new shape holds is gained.
    pub fn reshaped(
        self,
        shape: BoundShape,
    ) -> (ClearanceBounds<ReshapedEnd<S>>, Vec<(BoundEnd, S)>) {
        let was = self.shape();
        let mut held: Vec<(BoundEnd, S)> =
            was.ends().iter().copied().zip(self.into_parts()).collect();
        let either = was == BoundShape::Equal || shape == BoundShape::Equal;
        let mut kept: Option<BoundEnd> = None;
        let bounds = ClearanceBounds::from_ends(shape, |end| {
            let at = if either {
                (!held.is_empty()).then_some(0)
            } else {
                held.iter().position(|(at, _)| *at == end)
            };
            match (at, kept) {
                (Some(i), _) => {
                    kept = Some(end);
                    ReshapedEnd::Kept(held.remove(i).1)
                }
                (None, Some(first)) if was == BoundShape::Equal => ReshapedEnd::Echo(first),
                (None, _) => ReshapedEnd::Gained,
            }
        });
        (bounds, held)
    }

    /// **The bounds as slot rows**, low to high, in [`Self::exprs`]
    /// order: each at the end of the band it holds ([`BoundShape::ends`]).
    pub(crate) fn rows(&self) -> Vec<(crate::SlotId, &S)> {
        let parts = match self {
            Self::AtLeast(c) | Self::AtMost(c) | Self::Equal(c) => vec![c],
            Self::Within { lo, hi } => vec![lo, hi],
        };
        let ends = self.shape().ends().iter().copied();
        ends.map(crate::SlotId::ClearanceBound).zip(parts).collect()
    }

    /// [`Self::rows`], exclusive.
    pub(crate) fn rows_mut(&mut self) -> Vec<(crate::SlotId, &mut S)> {
        let ends = self.shape().ends().iter().copied();
        let parts = match self {
            Self::AtLeast(c) | Self::AtMost(c) | Self::Equal(c) => vec![c],
            Self::Within { lo, hi } => vec![lo, hi],
        };
        ends.map(crate::SlotId::ClearanceBound).zip(parts).collect()
    }

    /// The bound expressions, low to high (`= c` reads one): the
    /// [`Self::rows`]' expressions, in their order.
    pub fn exprs(&self) -> Vec<&S> {
        self.rows().into_iter().map(|(_, e)| e).collect()
    }

    /// [`Self::exprs`], exclusive.
    pub fn exprs_mut(&mut self) -> Vec<&mut S> {
        self.rows_mut().into_iter().map(|(_, e)| e).collect()
    }

    /// The same bounds over other expressions.
    ///
    /// # Errors
    ///
    /// `f`'s first.
    pub fn try_map<S2, E>(
        &self,
        mut f: impl FnMut(&S) -> Result<S2, E>,
    ) -> Result<ClearanceBounds<S2>, E> {
        Ok(match self {
            Self::AtLeast(c) => ClearanceBounds::AtLeast(f(c)?),
            Self::AtMost(c) => ClearanceBounds::AtMost(f(c)?),
            Self::Equal(c) => ClearanceBounds::Equal(f(c)?),
            Self::Within { lo, hi } => ClearanceBounds::Within {
                lo: f(lo)?,
                hi: f(hi)?,
            },
        })
    }

    /// The same shape over the bounds' evaluated values, in
    /// [`Self::exprs`] order.
    ///
    /// # Panics
    ///
    /// When `values` is not one value per expression: the evaluator
    /// hands back what [`Self::exprs`] asked for.
    pub fn with<T: Copy>(&self, values: &[T]) -> ClearanceBounds<T> {
        match (self, values) {
            (Self::AtLeast(_), [c]) => ClearanceBounds::AtLeast(*c),
            (Self::AtMost(_), [c]) => ClearanceBounds::AtMost(*c),
            (Self::Equal(_), [c]) => ClearanceBounds::Equal(*c),
            (Self::Within { .. }, [lo, hi]) => ClearanceBounds::Within { lo: *lo, hi: *hi },
            _ => unreachable!("one evaluated value per bound expression"),
        }
    }

    /// The relation as the row reads it: `clearance(a, b) ≥ c`, with each
    /// bound said by `say`.
    pub fn equation(&self, a: &str, b: &str, mut say: impl FnMut(&S) -> String) -> String {
        match self {
            Self::AtLeast(c) => format!("clearance({a}, {b}) ≥ {}", say(c)),
            Self::AtMost(c) => format!("clearance({a}, {b}) ≤ {}", say(c)),
            Self::Equal(c) => format!("clearance({a}, {b}) = {}", say(c)),
            Self::Within { lo, hi } => {
                format!("{} ≤ clearance({a}, {b}) ≤ {}", say(lo), say(hi))
            }
        }
    }
}

impl ClearanceBounds<geom_core::Interval> {
    /// The engine's question at these bounds.
    #[must_use]
    pub fn sweep_bound(&self) -> topo::clearance::ClearanceBound {
        use topo::clearance::ClearanceBound as B;
        match *self {
            Self::AtLeast(c) => B::AtLeast(c),
            Self::AtMost(c) => B::AtMost(c),
            Self::Equal(c) => B::Within { lo: c, hi: c },
            Self::Within { lo, hi } => B::Within { lo, hi },
        }
    }
}

/// **An assertion's evaluated verdict — REPORT ONLY (D10, E10).**
///
/// This is the whole of an assertion's product. Nothing downstream
/// reads it: no gate consults it, no op takes it as an operand, and no
/// product or export changes shape because of it. That is structural
/// rather than promised — an assertion node denotes no body, so the
/// product gather skips it exactly as it skips a declaration, and its
/// value payload is not an admissible operand for any op in the
/// vocabulary. A `Violated` verdict is therefore a fact a REPORT reads:
/// an assertion checks and never places (D10).
#[derive(Debug, Clone, PartialEq)]
pub enum AssertionVerdict<T> {
    /// The measured value satisfies the bound.
    Holds {
        /// What the measure evaluated to.
        measured: T,
        /// What the bound evaluated to.
        bound: T,
    },
    /// The measured value violates the bound — BOTH numbers, because a
    /// verdict without them cannot be acted on.
    Violated {
        /// What the measure evaluated to.
        measured: T,
        /// What the bound evaluated to.
        bound: T,
    },
    /// No verdict is available: the comparison itself could not be
    /// decided at the run's tolerance, so the assertion says so rather
    /// than picking a side.
    Unevaluated {
        /// Why, in the reporting layer's own words.
        reason: UnevaluatedReason,
    },
    /// **A clearance requirement's answer** ([`Claim::Clearance`]): the
    /// sweep's report, whose verdict holds (with an upper bound's
    /// proving pair), is violated (with the pair below the lower bound,
    /// or with every pair clear of the upper one), or refuses typed —
    /// the third state, never a poisoned node. At a scalar that cannot
    /// certify, that third state names the lane that can
    /// ([`crate::clearance::ClearanceRefusal::NeedsCertifyingLane`]).
    Clearance(Box<crate::clearance::ClearanceReport>),
    /// **Whether the body releases** ([`Claim::Releases`]), as the kernel
    /// answers it.
    Releases(Box<crate::mould::ReleaseVerdict>),
    /// **Whether the faces have the draft** ([`Claim::LeastDraft`]), as
    /// the kernel answers it.
    LeastDraft(Box<crate::mould::DraftVerdict>),
}

impl<T> AssertionVerdict<T> {
    /// The same verdict with both numbers taken through `f` — the door
    /// a lane that evaluated at a WRAPPED scalar reports through, so a
    /// consumer sees the enclosure and not the wrapper.
    pub fn map<U>(self, f: impl Fn(T) -> U) -> AssertionVerdict<U> {
        match self {
            Self::Holds { measured, bound } => AssertionVerdict::Holds {
                measured: f(measured),
                bound: f(bound),
            },
            Self::Violated { measured, bound } => AssertionVerdict::Violated {
                measured: f(measured),
                bound: f(bound),
            },
            Self::Unevaluated { reason } => AssertionVerdict::Unevaluated { reason },
            Self::Clearance(report) => AssertionVerdict::Clearance(report),
            Self::Releases(verdict) => AssertionVerdict::Releases(verdict),
            Self::LeastDraft(verdict) => AssertionVerdict::LeastDraft(verdict),
        }
    }
}

/// Why an assertion produced no verdict.
///
/// The upstream-FAILURE lanes are NOT here: a failed or poisoned
/// measure poisons its assertion through the ordinary DAG edge (F2),
/// so the assertion has no value at all rather than an
/// `Unevaluated` one. What is left is the case where the measure node
/// itself came out fine and the COMPARISON still has no answer: the
/// margin was undecidable.
// `Eq` is not derived: the undecided arm keeps the escalation, whose
// reporting margin is floating point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum UnevaluatedReason {
    /// The measured value is past its bound by a length in the sliver
    /// band, or its enclosure reaches there: the run's tolerance cannot
    /// separate the two, and guessing a side would manufacture the
    /// certainty the band exists to deny. Short of a `≥` or `≤` bound it
    /// is never this ([`decide_assertion`]); `=` is bounded on both
    /// sides, so either side of it is past it.
    ///
    /// **It keeps the escalation**, so the refusal ends through
    /// [`ASSERT_BOUND_DECISION`] with the value its own margin gives
    /// (D4 ¶1 (i)) rather than offering an unvalued tighten that a
    /// poisoned margin and an enclosure straddling zero would both
    /// receive.
    Indeterminate {
        /// The escalation of the measured-versus-bound decision, with
        /// the reporting margin it was classified on.
        cause: geom_core::Indeterminate,
    },
}

impl UnevaluatedReason {
    fn write(
        &self,
        f: &mut core::fmt::Formatter<'_>,
        at: Option<geom_brep::recourse::ReadAt>,
    ) -> core::fmt::Result {
        match self {
            Self::Indeterminate { cause } => write!(
                f,
                "the measured value and the bound are not separated at this tolerance, so the \
                 assertion has no verdict{}",
                at.map(|at| format!(
                    ". {}",
                    ASSERT_BOUND_DECISION.recourse(RefusedArm::Undecided(cause), at)
                ))
                .unwrap_or_default()
            ),
        }
    }
}

geom_brep::ended_by_write!(UnevaluatedReason);

/// **The word for a verdict's state**, whatever it is a verdict on: what a
/// claim that holds and one that fails are called, and `open`, each claim's
/// own word for having no verdict.
pub(crate) fn state_label(holds: Option<bool>, open: &'static str) -> &'static str {
    match holds {
        Some(true) => "Holds",
        Some(false) => "Violated",
        None => open,
    }
}

impl<T> AssertionVerdict<T> {
    /// Does the assertion hold? `None` when there is no verdict — the
    /// three states stay three at every reader, so nothing collapses
    /// `Unevaluated` into a silent pass.
    pub fn holds(&self) -> Option<bool> {
        match self {
            Self::Holds { .. } => Some(true),
            Self::Violated { .. } => Some(false),
            Self::Unevaluated { .. } => None,
            Self::Clearance(report) => report.verdict().holds(),
            Self::Releases(verdict) => verdict.holds(),
            Self::LeastDraft(verdict) => verdict.holds(),
        }
    }

    /// The verdict's state as a word, for reports.
    pub fn label(&self) -> &'static str {
        match self {
            Self::Holds { .. } | Self::Violated { .. } | Self::Unevaluated { .. } => {
                state_label(self.holds(), "Unevaluated")
            }
            Self::Clearance(report) => report.verdict().label(),
            Self::Releases(verdict) => verdict.label(),
            Self::LeastDraft(verdict) => verdict.label(),
        }
    }
}

/// **The comparison an assertion makes**, decided through the one
/// `k_stats` funnel under [`AssertionRead::Bound`], in the
/// MEASURE's own dimension.
///
/// `AtLeast` and `AtMost` are claims on a bound (DESIGN
/// `[verdicts.bound]`), read one-sided
/// ([`geom_core::k_stats::decide_bound_flagged`]) on how far the value
/// stands on the allowed side: short of the bound they hold, however
/// near. `Equal` is both at once: it holds on a Zero margin
/// `measured − bound` and is violated by either definite sign. What is
/// left, a value in the sliver band past its bound or an enclosure that
/// reaches there, is `Unevaluated`.
///
/// # Dimension (audit F16, `docs/predicate-dimension-audit.md`)
///
/// Length measures make that comparand honest metres against the
/// linear band; Angle measures make it RADIANS against the same band,
/// which is the audit's dimensionless-comparand shape. E3 forecloses
/// the obvious repair — a lever arm would need a chosen length scale,
/// which it rejects by name — so the site is FLAGGED, not cast, and
/// the row argues it.
///
/// An `Indeterminate` escalation becomes
/// [`AssertionVerdict::Unevaluated`] rather than a node failure: a
/// bound the run cannot separate from the measurement is a fact about
/// the report, not a broken document.
pub(crate) fn decide_assertion<T: Decide>(
    measured: T,
    bound: T,
    relation: AssertionRelation,
    band: geom_core::Band,
) -> AssertionVerdict<T> {
    use geom_core::k_stats::{Kept, decide_bound_flagged, decide_flagged};
    let claim = |within: T| {
        decide_bound_flagged(AssertionRead::Bound, within, band, "F16")
            .map(|kept| kept == Kept::Holds)
    };
    let holds = match relation {
        AssertionRelation::AtLeast => claim(measured - bound),
        AssertionRelation::AtMost => claim(bound - measured),
        AssertionRelation::Equal => {
            decide_flagged(AssertionRead::Bound, measured - bound, band, "F16")
                .map(|sign| sign == geom_core::Sign::Zero)
        }
    };
    match holds {
        Ok(true) => AssertionVerdict::Holds { measured, bound },
        Ok(false) => AssertionVerdict::Violated { measured, bound },
        Err(cause) => AssertionVerdict::Unevaluated {
            reason: UnevaluatedReason::Indeterminate {
                cause: cause.erased(),
            },
        },
    }
}

geom_core::decisions! {
    /// **What an assertion decides.**
    pub enum AssertionRead {
        /// Which side of its bound the measured value lies.
        Bound,
    }
}

/// **The assertion's own decision**, as the one ending table reads it
/// (D4 ¶1 (i)): BOTH definite answers are verdicts, so the only refused
/// arm is the undecided one, and the lever is the bound the document
/// names. An undecided value lies past its bound ([`decide_assertion`]),
/// so a smaller tolerance decides it, as broken, and the offer is valued
/// from its margin; an enclosure that also reaches short of the sliver
/// band and an unreadable margin get the lever alone.
pub const ASSERT_BOUND_DECISION: SizedDecision = SizedDecision {
    lever: "move the bound",
    size: "difference",
    passes: SizedPass::AnySign,
    // The stored description the lever edits IS the asserted bound.
    side: RefusedSide::Lever,
    no_size: None,
};

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::{AssertionRelation, AssertionVerdict, UnevaluatedReason};
    use geom_core::{Band, Tol};

    fn band() -> Band {
        Band::linear(Tol::witness()).expect("the run's band")
    }

    fn decide(measured: f64, bound: f64, relation: AssertionRelation) -> &'static str {
        super::decide_assertion(measured, bound, relation, band()).label()
    }

    /// `=` holds on a Zero margin, is violated by either definite sign,
    /// and leaves the sliver band undecided. Breaks if `Equal` reuses an
    /// end of `AtLeast` (`10 = 9` holds) or loses the band arm (a margin
    /// of a few ε is called `Violated`).
    #[test]
    fn equal_decides_zero_both_signs_and_the_band() {
        use AssertionRelation::{AtLeast, AtMost, Equal};
        let eps = Tol::witness().eps();
        let ten = 0.010;
        assert_eq!(decide(ten, ten, Equal), "Holds");
        assert_eq!(decide(ten, ten + eps / 2.0, Equal), "Holds");
        // Past the band at every ε row (K·ε is 10ε).
        let off = 100.0 * eps;
        assert_eq!(decide(ten, ten + off, Equal), "Violated");
        assert_eq!(decide(ten, ten - off, Equal), "Violated");
        assert_eq!(decide(ten, 0.009, Equal), "Violated");
        assert_eq!(decide(ten, 0.009, AtLeast), "Holds");
        assert_eq!(decide(ten, 0.009, AtMost), "Violated");
        let sliver = ten + 3.0 * eps;
        match super::decide_assertion(ten, sliver, Equal, band()) {
            AssertionVerdict::Unevaluated {
                reason: UnevaluatedReason::Indeterminate { .. },
            } => {}
            other => panic!("a margin of 3ε is undecided under `=`, not {other:?}"),
        }
    }
}
