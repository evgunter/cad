//! **A path**: a PATHS chain that ends open, at a leg end, rather than
//! closing on `Start` (DESIGN `[variables.kinds]`, `Path`; PATHS-DESIGN
//! §2, "The open end").
//!
//! The lowering is the loop's own ([`super::Core`]), finished at the
//! chain's last vertex instead of back at its entry; only the shape of
//! the result differs. A [`PlanarChain`] holds its entry pose and its
//! legs in order, a joint between each two, so a chain with no leg, or
//! with a joint count that disagrees with its legs, cannot be written.

use geom_core::{BandWidth, Decide, Point2, Real, Tol, UnitVec2, Vec2};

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
/// directions the path holds its two ends to and what it runs as between
/// them ([`Leg::departs`], [`Leg::arrives`], [`Leg::course`]).
#[derive(Clone, Copy, Debug)]
struct Stored<T: Real> {
    to: Point2<T>,
    segment: ConstructedSegment<T>,
    departs: UnitVec2<T>,
    arrives: UnitVec2<T>,
    course: Course<T>,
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
    /// **What the path runs as from `departs` to `arrives`**: what a
    /// consumer that carries something along the path carries it by.
    pub course: Course<T>,
}

/// **How the path runs along a leg**: the drawn segment, held to the
/// directions of the leg's two joints ([`Leg::departs`],
/// [`Leg::arrives`]), so that legs run end to end with no angle between
/// them.
///
/// It ends off the drawn end by about the tolerance on a line. On an arc
/// it is off by the angle between the two directions at a joint times the
/// arc's radius, up to the distance that reads as apart, and on a flatter
/// arc times half its length. That angle is at most the tolerance over
/// the arm that the joint was read over, the shorter of its two legs', so
/// a long arc after a short leg may end off by the tolerance times the
/// ratio of their lengths.
#[derive(Clone, Copy, Debug)]
pub enum Course<T: Real> {
    /// Straight, for `length`.
    Straight {
        /// The line's own length.
        length: T,
    },
    /// Around a circle.
    Turn {
        /// The signed turn from [`Leg::departs`] to [`Leg::arrives`],
        /// counterclockwise positive. The arc's own sweep wherever the two
        /// are equal over the reals; of an arc whose tangents were checked,
        /// its sweep and what the check let through.
        angle: T,
        /// Where the centre stands, to the left of the leg's start: the
        /// circle's radius, negative on a clockwise turn. It is the drawn
        /// arc's own, so that two arcs drawn on one circle run on one,
        /// unless turning by `angle` on it would move the leg's end by more
        /// than the distance that reads as apart (the tolerance times its
        /// ambiguity ratio). Then the arc is flat, and it runs on the circle
        /// on which it keeps its length.
        centre_left: T,
    },
    /// Along an ellipse, which turns about no one axis.
    Ellipse,
}

impl<T: Decide> Course<T> {
    /// The course of `segment` from `from` to `to`, held to `departs` and
    /// `arrives`, whose turn is the segment's own sweep over the reals
    /// unless it was `checked`. `apart` is the least distance that reads as
    /// one.
    fn of(
        segment: &ConstructedSegment<T>,
        [from, to]: [Point2<T>; 2],
        [departs, arrives]: [UnitVec2<T>; 2],
        checked: bool,
        apart: BandWidth,
    ) -> Self {
        let arc = match segment {
            ConstructedSegment::Line { stride } => {
                return Self::Straight {
                    length: stride.length(),
                };
            }
            ConstructedSegment::Ellipse { .. } => return Self::Ellipse,
            ConstructedSegment::Arc { arc, .. } => arc,
        };
        // The start tangent is the chord turned back by half the sweep, and
        // the centre's offset to its left is the arc's signed radius, read
        // off the leg's own ends.
        let chord = to - from;
        let (sin, cos) = (T::zero() - arc.sweep / T::from_f64(2.0)).sin_cos();
        let start = Vec2::new(chord.x * cos - chord.y * sin, chord.x * sin + chord.y * cos);
        let own = start.perp_dot(arc.centre - from) / chord.norm();
        if !checked {
            return Self::Turn {
                angle: arc.sweep,
                centre_left: own,
            };
        }
        let (departs, arrives) = (departs.get(), arrives.get());
        let angle =
            geom::Azimuth::of(departs.perp_dot(arrives), departs.dot(arrives)).near(arc.sweep);
        // What the turn adds to the length on the arc's own circle, and the
        // part of it to take back: none up to the allowance, all of it from
        // twice the allowance on, and evenly more between. It is continuous,
        // so nothing is decided, and exactly zero within the allowance, so
        // a box within keeps the arc's own circle.
        let longer = own * (angle - arc.sweep);
        let allowed = apart.at::<T>();
        let taken =
            |over: T| (T::from_f64(2.0) * (over - allowed).max(T::zero())).min(over.max(T::zero()));
        let back = taken(longer) - taken(T::zero() - longer);
        Self::Turn {
            angle,
            centre_left: own - back / angle,
        }
    }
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

impl<T: Decide> PlanarChain<T> {
    /// The chain from the core's lowering: its entry `heading` and the
    /// direction its last leg `arrives` along, its
    /// stored `links` (each the vertex a leg leaves, with the leg), the
    /// vertex the last leg ends at, the constructed `joints` and
    /// `cusps` as vertex indices, and the `junctions`, the directions
    /// each joint was made with or read at. Every joint that is not
    /// constructed is a corner. `turns_checked` says of each vertex
    /// whether the arc leaving it had its tangents checked
    /// ([`Leg::course`]).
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
        turns_checked: &[bool],
        tol: Tol,
    ) -> Result<Self, PathError<T>> {
        let apart = super::linear_band(tol)?.escalate_width();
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
            .map(|(((k, &(from, segment)), to), (departs, arrives))| Stored {
                to,
                segment,
                departs,
                arrives,
                course: Course::of(
                    &segment,
                    [from, to],
                    [departs, arrives],
                    turns_checked.get(k).copied().unwrap_or(false),
                    apart,
                ),
            });
        let (start, first) = links.first().map(|link| link.0).zip(legs.next()).ok_or(
            PathError::UnderdeterminedLeg {
                site: "an open chain with no leg",
            },
        )?;
        let rest = met.iter().map(|(how, _)| *how).zip(legs).collect();
        Ok(Self { start, first, rest })
    }
}

impl<T: Real> PlanarChain<T> {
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
            course: leg.course,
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
