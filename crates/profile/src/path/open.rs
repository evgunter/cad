//! **A path**: a PATHS chain that ends open, at a leg end, rather than
//! closing on `Start` (DESIGN `[variables.kinds]`, `Path`; PATHS-DESIGN
//! §2, "The open end").
//!
//! The lowering is the loop's own ([`super::Core`]), finished at the
//! chain's last vertex instead of back at its entry; only the shape of
//! the result differs. A [`PlanarChain`] holds its entry pose and its
//! legs in order, a joint between each two, so a chain with no leg, or
//! with a joint count that disagrees with its legs, cannot be written.

use geom_core::{Band, Decide, Point2, Real, Tol, UnitVec2};

use super::{Ends, HasPos, NoAng, PartialPath, PathError, WithIncoming};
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
    heading: UnitVec2<T>,
    first: Stored<T>,
    rest: Vec<(JointKind<T>, Stored<T>)>,
}

/// One leg as the chain stores it: where it ends, and its segment with
/// the directions its construction made ([`ConstructedSegment`]).
#[derive(Clone, Copy, Debug)]
struct Stored<T: Real> {
    to: Point2<T>,
    segment: ConstructedSegment<T>,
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
    /// arriving leg's end tangent (a fillet, a tangent continuation).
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
    /// The chain from the core's lowering: its entry `heading`, its
    /// stored `links` (each the vertex a leg leaves, with the leg), the
    /// vertex the last leg ends at, the constructed `joints` and
    /// `cusps` as vertex indices, and the `junctions` the chain read.
    /// Every other joint is a corner, turning by its junction's reading.
    ///
    /// A path's two ends join nothing, so a construction recorded at
    /// either is a door that claimed a joint it did not make; that, a
    /// corner no junction check read, and a chain with no leg refuse as
    /// the lowering's own defects.
    pub(in crate::path) fn of(
        heading: UnitVec2<T>,
        links: Vec<Link<T, ConstructedSegment<T>>>,
        end: Point2<T>,
        joints: &[usize],
        cusps: &[usize],
        junctions: &[(usize, UnitVec2<T>, UnitVec2<T>)],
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
        let ends = links.iter().skip(1).map(|link| link.0).chain([end]);
        let mut legs = links
            .iter()
            .zip(ends)
            .map(|(&(from, segment), to)| (from, Stored { to, segment }));
        let (start, first) = legs.next().ok_or(PathError::UnderdeterminedLeg {
            site: "an open chain with no leg",
        })?;
        let rest = legs
            .enumerate()
            .map(|(k, (_, leg))| {
                let j = k + 1;
                let kind = if cusps.contains(&j) {
                    JointKind::Cusp
                } else if joints.contains(&j) {
                    JointKind::Tangent
                } else {
                    let (_, arriving, leaving) = junctions
                        .iter()
                        .rev()
                        .find(|(at, ..)| *at == j)
                        .copied()
                        .ok_or(PathError::UnderdeterminedLeg {
                            site: "a joint of an open chain that is neither constructed nor read \
                                   by a junction check",
                        })?;
                    JointKind::Corner { arriving, leaving }
                };
                Ok((kind, leg))
            })
            .collect::<Result<_, PathError<T>>>()?;
        Ok(Self {
            start,
            heading,
            first,
            rest,
        })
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
        self.heading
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
        })
    }

    /// The joints, in order: joint `k` is where leg `k` meets leg
    /// `k + 1`, so there is one fewer than there are legs.
    pub fn joints(&self) -> impl Iterator<Item = Joint<T>> + '_ {
        let ats = core::iter::once(&self.first)
            .chain(self.rest.iter().map(|(_, leg)| leg))
            .map(|leg| leg.to);
        self.rest
            .iter()
            .zip(ats)
            .map(|(&(kind, _), at)| Joint { at, kind })
    }
}

impl<T: Decide> PlanarChain<T> {
    /// **The legs in the forms a sweep along them takes**: each as
    /// [`Self::legs`] gives it, but a nearly round ellipse arc as the
    /// circle's arc that stands in for it to within ε, chosen as
    /// validation chooses a closed loop's ([`crate::round_leg`]). No form
    /// moves a leg's ends, and the joints stay as they were written.
    ///
    /// Undecided, or beside a leg that is no segment at this band, the
    /// ellipse arc stays.
    #[must_use]
    pub fn legs_in_form(&self, band: Band) -> Vec<Leg<T>> {
        use crate::round_leg::{LegJoint, circle_for};
        let mut legs: Vec<Leg<T>> = self.legs().collect();
        let read: Vec<Option<seg::Seg<T>>> = (legs.iter())
            .map(|leg| {
                seg::build_constructed_seg(leg.from, leg.to, leg.segment.segment(), band).ok()
            })
            .collect();
        let smooth: Vec<bool> = (self.joints())
            .map(|joint| !matches!(joint.kind, JointKind::Corner { .. }))
            .collect();
        // Joint `j` is where leg `j` meets leg `j + 1`.
        let beside = |j: usize| {
            Some(LegJoint {
                arriving: read[j].as_ref()?,
                leaving: read[j + 1].as_ref()?,
                smooth: smooth[j],
            })
        };
        for (k, leg) in legs.iter_mut().enumerate() {
            let Some(own) = &read[k] else { continue };
            let ends = [k.checked_sub(1), Some(k).filter(|&k| k < smooth.len())];
            let Some(joints) = (ends.into_iter().flatten())
                .map(beside)
                .collect::<Option<Vec<_>>>()
            else {
                continue;
            };
            if let Ok(Some(seg::Seg {
                kind: seg::SegKind::Arc(round),
                ..
            })) = circle_for(own, &joints, band)
            {
                leg.segment = ConstructedSegment::Arc {
                    arc: round.arc,
                    radials: None,
                };
            }
        }
        legs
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
        self.core.build_open(tol)
    }
}
