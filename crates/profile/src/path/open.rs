//! **A path**: a PATHS chain that ends open, at a leg end, rather than
//! closing on `Start` (DESIGN `[variables.kinds]`, `Path`; PATHS-DESIGN
//! §2, "The open end").
//!
//! The lowering is the loop's own ([`super::Core`]), finished at the
//! chain's last vertex instead of back at its entry; only the shape of
//! the result differs. A [`PlanarChain`] holds its entry pose and its
//! legs in order, a joint between each two, so a chain with no leg, or
//! with a joint count that disagrees with its legs, cannot be written.

use geom_core::{Decide, Point2, Real, Tol, UnitVec2};

use super::{Ends, HasPos, NoAng, PartialPath, PathError, WithIncoming};
use crate::path::program::Step;
use crate::structure::ReplayStructure;
use crate::{ConstructedSegment, Link};

/// **A planar open chain of line, arc and ellipse-arc legs**, as a PATHS program
/// that ends at a leg end lowers it.
///
/// It reads as its entry pose ([`Self::start`], [`Self::heading`]),
/// its legs in order ([`Self::legs`]) and the joint between each two
/// ([`Self::joints`]). A leg starts where the one before it ends, so a
/// leg stores only where it ends; the entry is where the first starts.
#[derive(Clone, Debug)]
pub struct PlanarChain<T: Real> {
    start: Point2<T>,
    first: Stored<T>,
    rest: Vec<(Meeting, Stored<T>)>,
}

/// One leg as the chain stores it: where it ends, its segment with
/// the directions its construction made ([`ConstructedSegment`]), and the
/// directions the path holds its two ends to ([`Leg::departs`],
/// [`Leg::arrives`], [`Leg::own_turn`]).
#[derive(Clone, Copy, Debug)]
struct Stored<T: Real> {
    to: Point2<T>,
    segment: ConstructedSegment<T>,
    departs: UnitVec2<T>,
    arrives: UnitVec2<T>,
    own_turn: bool,
}

/// How a leg meets the one before it: [`JointKind`] without its
/// directions, which are the two legs' own.
#[derive(Clone, Copy, Debug)]
enum Meeting {
    Tangent,
    Cusp,
    Corner,
}

/// **One leg of a [`PlanarChain`]**, read off it.
#[derive(Clone, Copy, Debug)]
pub struct Leg<T: Real> {
    /// Where the leg starts: the entry, or the end of the leg before.
    pub from: Point2<T>,
    /// Where the leg ends.
    pub to: Point2<T>,
    /// The leg's segment as its construction built it: a line (the
    /// chord) or an arc's or ellipse arc's carrier and signed sweep, each with the unit
    /// directions its construction made ([`ConstructedSegment`]).
    pub segment: ConstructedSegment<T>,
    /// **The direction the path leaves `from` along**: the chain's
    /// heading at its first leg, and past a joint the direction the joint
    /// was made with, the arriving leg's at a tangent joint and the bound
    /// one at a corner.
    ///
    /// It is the segment's own start tangent where the one was built from
    /// the other. An arc whose own data fix its tangents (a bulge, a
    /// through-point, a centre) is checked against a direction already
    /// bound, and a line to a written point against its ray, so each may
    /// lie off it by up to the tolerance over the leg's arm. On a short
    /// leg that is a large angle, so what follows a leg takes its
    /// direction from here and not from the segment.
    pub departs: UnitVec2<T>,
    /// **The direction the path arrives at `to` along**, and goes on from:
    /// what the next leg's joint is read against. A line arrives along
    /// the direction it departs, and an arc along its own end tangent,
    /// except that a fillet's arc whose run out has no length arrives
    /// along the side it ends on.
    pub arrives: UnitVec2<T>,
    /// **Whether the leg turns the path by its own sweep**: over the
    /// reals, the turn from `departs` to `arrives` is the segment's signed
    /// sweep, zero on a line. False of a curve held to a direction by a
    /// decision, whose turn differs from its sweep by what the tolerance
    /// allows over its arm.
    pub own_turn: bool,
}

impl<T: Real> Leg<T> {
    /// The leg's length, read from its stored form: a line's recorded
    /// length ([`crate::Stride`]), an arc's radius times the magnitude
    /// of its sweep. `None` for an ellipse arc, whose length is an
    /// elliptic integral that its stored form does not give.
    #[must_use]
    pub fn length(&self) -> Option<T> {
        match self.segment {
            ConstructedSegment::Line { stride } => Some(stride.length()),
            ConstructedSegment::Arc { arc, .. } => Some(arc.radius * arc.sweep.abs()),
            ConstructedSegment::Ellipse { .. } => None,
        }
    }
}

/// **How two legs of a path meet.**
#[derive(Clone, Copy, Debug)]
pub enum JointKind<T: Real> {
    /// A declared tangent joint: the leaving leg departs along the
    /// arriving leg's end tangent (a fillet, a tangent continuation). It
    /// does so by construction or to a check at the tolerance
    /// ([`Leg::departs`]).
    Tangent,
    /// A declared cusp (`.cusp()`): the leaving leg departs along the
    /// arriving leg's end tangent reversed.
    Cusp,
    /// A corner: the leaving leg's direction was authored, and turns
    /// off the arriving leg's end tangent by a turn the junction check
    /// read as definitely nonzero. The two unit tangents are the ones
    /// that check read.
    Corner {
        /// The arriving leg's end tangent.
        arriving: UnitVec2<T>,
        /// The leaving leg's start tangent.
        leaving: UnitVec2<T>,
    },
}

impl<T: Real> JointKind<T> {
    /// The signed turn from the arriving tangent to the leaving one, as
    /// its sine and cosine (positive sine counterclockwise): `(0, 1)` at
    /// a tangent joint, and `None` at a cusp, whose half turn has no
    /// sign. An angle is read off the pair through the kernel's angle
    /// door, not here.
    #[must_use]
    pub fn turn(&self) -> Option<(T, T)> {
        match self {
            Self::Tangent => Some((T::from_f64(0.0), T::from_f64(1.0))),
            Self::Cusp => None,
            Self::Corner { arriving, leaving } => {
                let (a, l) = (arriving.get(), leaving.get());
                Some((a.perp_dot(l), a.dot(l)))
            }
        }
    }
}

/// **The joint between two legs of a [`PlanarChain`]**: where they
/// meet, and how.
#[derive(Clone, Copy, Debug)]
pub struct Joint<T: Real> {
    /// The vertex the two legs share.
    pub at: Point2<T>,
    /// How they meet there.
    pub kind: JointKind<T>,
}

impl<T: Real> PlanarChain<T> {
    /// The chain from the core's lowering: its entry `heading` and the
    /// direction its last leg `arrives` along, its
    /// stored `links` (each the vertex a leg leaves, with the leg), the
    /// vertex the last leg ends at, the constructed `joints` and
    /// `cusps` as vertex indices, and the `junctions`, the directions
    /// each joint was made with or read at. Every joint that is not
    /// constructed is a corner. The curves leaving the vertices
    /// `held_to_turn` turn by their joints' directions
    /// ([`Leg::own_turn`]).
    ///
    /// A path's two ends join nothing, so a construction recorded at
    /// either is a door that claimed a joint it did not make; that, a
    /// joint with no directions, and a chain with no leg refuse as
    /// the lowering's own defects.
    pub(in crate::path) fn of(
        [heading, arrives]: [UnitVec2<T>; 2],
        links: Vec<Link<T, ConstructedSegment<T>>>,
        end: Point2<T>,
        joints: &[usize],
        cusps: &[usize],
        junctions: &[(usize, UnitVec2<T>, UnitVec2<T>)],
        held_to_turn: &[usize],
    ) -> Result<Self, PathError<T>> {
        let verts = links.len() + 1;
        if joints
            .iter()
            .chain(cusps)
            .any(|&j| !Ends::Open.is_joint(j, verts))
        {
            return Err(PathError::UnderdeterminedLeg {
                site: "a joint constructed at an end of an open chain",
            });
        }
        let met: Vec<(Meeting, [UnitVec2<T>; 2])> = (1..links.len())
            .map(|j| {
                let &(_, arriving, leaving) =
                    junctions.iter().rev().find(|(at, ..)| *at == j).ok_or(
                        PathError::UnderdeterminedLeg {
                            site: "a joint of an open chain that is neither constructed nor read \
                               by a junction check",
                        },
                    )?;
                let how = if cusps.contains(&j) {
                    Meeting::Cusp
                } else if joints.contains(&j) {
                    Meeting::Tangent
                } else {
                    Meeting::Corner
                };
                Ok((how, [arriving, leaving]))
            })
            .collect::<Result<_, PathError<T>>>()?;
        // A leg departs where the joint before it leaves and arrives where
        // the one after it is arrived at; the path's ends bound the rest.
        let departing =
            core::iter::once(heading).chain(met.iter().map(|(_, [_, leaving])| *leaving));
        let arriving = met
            .iter()
            .map(|(_, [arriving, _])| *arriving)
            .chain([arrives]);
        let ends = links.iter().skip(1).map(|link| link.0).chain([end]);
        let mut legs = links
            .iter()
            .enumerate()
            .zip(ends)
            .zip(departing.zip(arriving))
            .map(|(((k, &(_, segment)), to), (departs, arrives))| Stored {
                to,
                segment,
                departs,
                arrives,
                own_turn: !held_to_turn.contains(&k),
            });
        let (start, first) = links.first().map(|link| link.0).zip(legs.next()).ok_or(
            PathError::UnderdeterminedLeg {
                site: "an open chain with no leg",
            },
        )?;
        let rest = met.iter().map(|(how, _)| *how).zip(legs).collect();
        Ok(Self { start, first, rest })
    }

    /// The entry: where the first leg starts.
    #[must_use]
    pub fn start(&self) -> Point2<T> {
        self.start
    }

    /// The entry direction: the unit tangent the first leg leaves the
    /// entry along, as the program bound it.
    #[must_use]
    pub fn heading(&self) -> UnitVec2<T> {
        self.first.departs
    }

    /// Where the last leg ends.
    #[must_use]
    pub fn end(&self) -> Point2<T> {
        self.rest.last().map_or(self.first.to, |(_, leg)| leg.to)
    }

    /// The legs, in order; there is at least one.
    pub fn legs(&self) -> impl Iterator<Item = Leg<T>> + '_ {
        let stored = core::iter::once(&self.first).chain(self.rest.iter().map(|(_, leg)| leg));
        let froms = core::iter::once(self.start).chain(stored.clone().map(|leg| leg.to));
        stored.zip(froms).map(|(leg, from)| Leg {
            from,
            to: leg.to,
            segment: leg.segment,
            departs: leg.departs,
            arrives: leg.arrives,
            own_turn: leg.own_turn,
        })
    }

    /// The joints, in order: joint `k` is where leg `k` meets leg
    /// `k + 1`, so there is one fewer than there are legs.
    pub fn joints(&self) -> impl Iterator<Item = Joint<T>> + '_ {
        let before = core::iter::once(&self.first).chain(self.rest.iter().map(|(_, leg)| leg));
        self.rest
            .iter()
            .zip(before)
            .map(|((meets, after), before)| Joint {
                at: before.to,
                kind: match meets {
                    Meeting::Tangent => JointKind::Tangent,
                    Meeting::Cusp => JointKind::Cusp,
                    Meeting::Corner => JointKind::Corner {
                        arriving: before.arrives,
                        leaving: after.departs,
                    },
                },
            })
    }
}

/// **An ended path's result**: the chain AND the program that produced
/// it, and the structure its lowering chose — what a closing verb's
/// [`ClosedLoop`](crate::ClosedLoop) is for a loop.
#[derive(Clone, Debug)]
pub struct OpenPath<T: Real> {
    /// The lowered chain.
    pub chain: PlanarChain<T>,
    /// The recorded program: replaying it as a path
    /// ([`crate::replay_open`]) reproduces `chain` exactly.
    pub program: Vec<Step<T>>,
    /// The discrete choices this lowering made, ready to guide a replay
    /// at another scalar ([`crate::replay_open_guided`]).
    pub structure: ReplayStructure,
}

impl<T: Decide> PartialPath<T, HasPos<WithIncoming>, NoAng> {
    /// **Ends the path here, open**: the chain lowers as it stands, its
    /// last leg ending at this tip. Only a leg end with nothing bound
    /// after it ends a path — every other tip state is a step half
    /// taken (a fillet's arrival, a director with no leg) — so this is
    /// the one state that has the method.
    ///
    /// # Errors
    ///
    /// [`PathError`]: what a closing verb's check refuses of the stored
    /// form (a fillet whose declaration the stored segments do not
    /// carry, an arc that does not read back through its authored
    /// points, a cusp that doubles back over a straight leg).
    pub fn end(self, tol: Tol) -> Result<OpenPath<T>, PathError<T>> {
        let arriving = self.arriving().ok_or(PathError::UnderdeterminedLeg {
            site: "a chain ended open at a tip without incoming data",
        })?;
        self.core.build_open(arriving, tol)
    }
}
