//! **A path**: a PATHS chain that ends open, at a leg end, rather than
//! closing on `Start` (DESIGN `[variables.kinds]`, `Path`; PATHS-DESIGN
//! §2, "The open end").
//!
//! The lowering is the loop's own ([`super::Core`]), finished at the
//! chain's last vertex instead of back at its entry; only the shape of
//! the result differs. A [`PlanarChain`] holds its entry pose and its
//! legs in order, a joint between each two, so a chain with no leg, or
//! with a joint count that disagrees with its legs, cannot be written.

use geom_core::k_stats::one_sided;
use geom_core::{Arc2, Band, BandWidth, Decide, Margin, Point2, Real, Sign, Tol, UnitVec2, Vec2};

use super::{Ends, HasPos, NoAng, PartialPath, PathError, WithIncoming};
use crate::gate::Gate;
use crate::path::program::Step;
use crate::structure::ReplayStructure;
use crate::{ConstructedSegment, Link, seg};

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
        /// its sweep and what the check let through; and of one that stands
        /// in for an ellipse arc ([`PlanarChain::legs_in_form`]), its own
        /// sweep, which ends off [`Leg::arrives`] by what the two forms part.
        angle: T,
        /// Where the centre stands, to the left of the leg's start: the
        /// circle's radius, negative on a clockwise turn. It is the drawn
        /// arc's own, so that two arcs drawn on one circle run on one,
        /// unless turning by `angle` on it would move the leg's end by more
        /// than the distance that reads as apart (the tolerance times its
        /// ambiguity ratio). Then the arc is flat, and it runs on the circle
        /// on which it keeps its length.
        centre_left: T,
        /// **How much length keeping to a circle of another radius takes
        /// off the turn**: exactly zero where the leg runs on the drawn
        /// arc's own circle, positive where it runs on a tighter one, and
        /// negative on a wider. It says whether the circle is the arc's
        /// own, which comparing two radii cannot, since they part by a
        /// rounding.
        taken_back: T,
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
        let own = Self::centre_left(arc, [from, to]);
        if !checked {
            return Self::own_turn(arc, [from, to]);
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
            taken_back: back,
        }
    }

    /// The course of `arc` by its own sweep, on its own circle.
    fn own_turn(arc: &Arc2<T>, ends: [Point2<T>; 2]) -> Self {
        Self::Turn {
            angle: arc.sweep,
            centre_left: Self::centre_left(arc, ends),
            taken_back: T::zero(),
        }
    }

    /// How far the centre of `arc`, from `from` to `to`, stands to the left
    /// of its start. The start tangent is the chord turned back by half the
    /// sweep, and the centre's offset to its left is the arc's signed
    /// radius, read off the leg's own ends.
    fn centre_left(arc: &Arc2<T>, [from, to]: [Point2<T>; 2]) -> T {
        let chord = to - from;
        let (sin, cos) = (T::zero() - arc.sweep / T::from_f64(2.0)).sin_cos();
        let start = Vec2::new(chord.x * cos - chord.y * sin, chord.x * sin + chord.y * cos);
        start.perp_dot(arc.centre - from) / chord.norm()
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
    /// direction its last leg `arrives` along, its stored `links` (each the
    /// vertex a leg leaves, with the leg), each with whether it is an arc
    /// whose tangents were checked ([`Leg::course`]), the vertex the last
    /// leg ends at, the constructed `joints` and `cusps` as vertex indices,
    /// and the `junctions`, the directions each joint was made with or read
    /// at. Every joint that is not constructed is a corner.
    ///
    /// A path's two ends join nothing, so a construction recorded at
    /// either is a door that claimed a joint it did not make; that, a
    /// joint with no directions, and a chain with no leg refuse as
    /// the lowering's own defects.
    pub(in crate::path) fn of(
        [heading, arrives]: [UnitVec2<T>; 2],
        links: Vec<(Link<T, ConstructedSegment<T>>, bool)>,
        end: Point2<T>,
        joints: &[usize],
        cusps: &[usize],
        junctions: &[(usize, UnitVec2<T>, UnitVec2<T>)],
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
        let ends = links.iter().skip(1).map(|(link, _)| link.0).chain([end]);
        let mut legs = links.iter().zip(ends).zip(departing.zip(arriving)).map(
            |((&((from, segment), checked), to), (departs, arrives))| Stored {
                to,
                segment,
                departs,
                arrives,
                course: Course::of(&segment, [from, to], [departs, arrives], checked, apart),
            },
        );
        let (start, first) = links
            .first()
            .map(|(link, _)| link.0)
            .zip(legs.next())
            .ok_or(PathError::UnderdeterminedLeg {
                site: "an open chain with no leg",
            })?;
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

impl<T: Decide> PlanarChain<T> {
    /// **The legs in the forms a sweep along them takes**: each as
    /// [`Self::legs`] gives it, but a nearly round ellipse arc as the
    /// circle's arc that stands in for it to within ε, chosen as
    /// validation chooses a closed loop's ([`crate::round_leg`]). No form
    /// moves a leg's ends, and the joints stay as they were written.
    ///
    /// **A path adds a reader with a lever of its own: the rest of the
    /// path.** A sweep lays each leg from the frame that the one before it
    /// left, so what an arc turns its end tangent by moves everything after
    /// it, by more the further that runs. The arcs stand in only where every
    /// vertex, and a section reaching `reach` from the path with it, is swept
    /// to within ε of where it was drawn (`Gate::EllipseRoundPath`,
    /// [`Self::strays`]). They stand in together or not at all: each moves
    /// what follows it, and one ellipse arc is enough that the path is not
    /// swept.
    ///
    /// Undecided, or where the leg or one beside it is no segment at this band
    /// (its own longer semi-axis past what the kernel reads among the causes),
    /// the ellipse arc stays.
    #[must_use]
    pub fn legs_in_form(&self, reach: T, band: Band) -> Vec<Leg<T>> {
        use crate::round_leg::{Meets, circle_for, joints_of};
        let written: Vec<Leg<T>> = self.legs().collect();
        let n = written.len();
        let read: Vec<Option<seg::Seg<T>>> = (written.iter())
            .map(|leg| {
                seg::build_constructed_seg(leg.from, leg.to, leg.segment.segment(), band).ok()
            })
            .collect();
        let kinds: Vec<Meets> = (self.joints())
            .map(|joint| match joint.kind {
                JointKind::Corner { .. } => Meets::Corner,
                JointKind::Tangent => Meets::Smooth,
                JointKind::Cusp => Meets::Cusp,
            })
            .collect();
        let round = |k: usize| {
            let own = read[k].as_ref()?;
            let beside = joints_of(k, n, false, |j| read[j].as_ref(), |j| kinds[j - 1])?;
            Some(circle_for(own, &beside, band).unwrap_or(None)?.arc)
        };
        let mut formed = written.clone();
        let mut any = false;
        for (k, leg) in formed.iter_mut().enumerate() {
            if let Some(arc) = round(k) {
                any = true;
                leg.course = Course::own_turn(&arc, [leg.from, leg.to]);
                leg.segment = ConstructedSegment::Arc { arc, radials: None };
            }
        }
        if !any {
            return written;
        }
        let strays = Margin::of(Self::strays(&formed, &read, reach));
        // The form taken rests on this reading whichever way it goes: a path
        // that keeps an ellipse arc is refused for want of it.
        let laid_alike = one_sided(
            Gate::EllipseRoundPath,
            strays,
            band,
            "a path whose arcs are not shown to lay it as drawn keeps its ellipse arcs, which are exact",
        )
        .rests()
        .is_ok_and(|read| read.sign == Sign::Zero);
        if laid_alike { formed } else { written }
    }

    /// **How far a sweep along `formed` strays from the path as drawn**, in
    /// metres, `read` its legs as they were written: the greatest, over the
    /// vertices, of how far the vertex is off with the sine of how far the
    /// frame there is turned, over `reach`, added to it. A point of the
    /// section meets both, and they run one way where a bend follows a run.
    ///
    /// Only an arc in an ellipse arc's place strays of itself. Every leg
    /// after it is laid as it was drawn, from a frame that has moved.
    fn strays(formed: &[Leg<T>], read: &[Option<seg::Seg<T>>], reach: T) -> T {
        let turn =
            |v: Vec2<T>, by: Vec2<T>| Vec2::new(v.x * by.x - v.y * by.y, v.x * by.y + v.y * by.x);
        let mut off = Vec2::zero();
        // The frame's turn off the drawn one, as its cosine and sine.
        let mut turned = Vec2::new(T::one(), T::zero());
        let mut most = T::zero();
        for (leg, own) in formed.iter().zip(read) {
            let drawn = leg.to - leg.from;
            let mut swept = drawn;
            let mut by = Vec2::new(T::one(), T::zero());
            if let (
                Course::Turn {
                    angle, centre_left, ..
                },
                Some(own),
            ) = (leg.course, own)
                && matches!(own.kind, seg::SegKind::Ellipse(_))
            {
                let (sin, cos) = angle.sin_cos();
                let (arrives, leaves) = (own.heading_at(own.a), own.heading_at(own.b));
                let out = Vec2::new(-arrives.y, arrives.x) * centre_left;
                swept = out - turn(out, Vec2::new(cos, sin));
                let ends = turn(arrives, Vec2::new(cos, sin));
                by = Vec2::new(leaves.dot(ends), leaves.perp_dot(ends));
            }
            off = off + turn(swept, turned) - drawn;
            turned = turn(turned, by);
            most = most.max(off.norm() + turned.y.abs() * reach);
        }
        most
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
