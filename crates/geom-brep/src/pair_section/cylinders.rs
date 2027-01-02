//! **Two cylinders on the section value** (C5): the pose decided once on
//! closed-form margins, read over the region its reader hands it (inside
//! the Boolean, the region the pair's own faces can share, held as a
//! cover, `crate::pair_section_over`), and the section's components over
//! the pair's ball cut by that region's ball (C3's domain rule).
//!
//! Neither side is bounded, so the pose reads the region the caller
//! hands it from its foot on each axis ([`Reach::foot_on`]): a cover's
//! the middle of its window along that axis, a ball's the foot of its
//! centre. Parallelism is `‖a₁ × a₂‖` levered from those feet
//! ([`crate::cylinder_axes_parallel`], [`Reach::lever_between`]: a
//! cover's farthest point from the foot, a ball's far side), and the
//! axis rows are read at the same feet. Parallel axes are then
//! read by their distance `d` against `r₁ + r₂` and `|r₁ − r₂|`, the
//! inner level's `Zero` one surface only where the radii are one too and
//! `d` is `Zero`, a tangent ruling inside otherwise; crossing axes by the
//! gap `e` along `a₁ × a₂` against the same two levels, the inner
//! level's `Zero` a node pose: the bisector ellipses where the radii
//! decide equal and the axes meet, the pinch otherwise. Where the walls
//! cross in one loop or two, the thinner wall's ruling sweep counts the
//! loops and cuts them by the region ([`ruling`]).
//!
//! **A cylinder here is round or elliptic.** Where the axes cross, the
//! two levels are read by the walls' half-widths along the common
//! perpendicular ([`Silhouette`]) in place of their radii: seen along it
//! each wall is a strip, and the walls stand clear, cross in one loop or
//! cross in two as the strips do, whatever the sections. With an elliptic
//! wall parallel axes are read by the two sections in the plane square to
//! them (`super::abreast`).
//!
//! **At the inner level's equal half-widths `h` on meeting axes** the section
//! is two plane conics through two nodes, whatever the walls' sections. With
//! `n` the common perpendicular, `z` the height along it and
//! `vᵢ = aᵢ × n`, a wall is `Lᵢ² + (z/h)² = 1`, `Lᵢ = (w·vᵢ − pᵢ z/h)/qᵢ`
//! linear in the place `w` from the axes' meeting point ([`Silhouette`]). So on
//! the first wall the second's residual is `(L₁ + L₂)(L₂ − L₁)`, and the
//! walls meet in the planes where a factor is nothing. Both hold the node
//! `N`, `Lᵢ = 0` at the height `h`, and in them the section is
//! `N·cos ψ + S∓·sin ψ` with `L₁ = 1` and `L₂ = ∓1` at `S∓` ([`Conjugates`]).
//! **For two round walls the planes bisect the axes, the nodes stand on the
//! common perpendicular and the planes are square to each other.** With an
//! elliptic wall none of the three holds, and a plane can be square to an axis:
//! a leaned post and an upright one drawn from one circle share that circle.

use geom::{Curve3, Surface};
use geom_core::{Band, Decide, Decided, Margin, MarginDiag, Point3, Real, Sign, Vec3};

use super::ruling::{self, Lean, RuledCylinders};
use super::{
    ClassCarrier, Coincident, ComponentEnds, ComponentShape, Components, NodeEnd, NodeEnds,
    NodeLine, PairPose, PairSection, PairSide, RaySense, SectionChoice, SectionComponent,
    SectionDecision, SectionNode, ZeroVerdict, node_joined,
};
use crate::extent::Reach;
use crate::intersect::{
    SectionError, cylinder_axes_parallel_reported, parallel_axes_at,
    parallel_cylinder_gap_reported, parallel_swing, tilted_section_major,
};
use crate::{ExtentBall, SectionDomain};
use geom_core::k_stats::{Pick, decide_across_reported};
use geom_core::scalar_map::{MapScalar as _, resting_on};

geom_core::decisions! {
    /// **The questions the cylinder pair's pose decides**, each on one
    /// margin in metres.
    pub enum CcDecision {
        /// `‖a₁ × a₂‖` levered across the region.
        Parallel,
        /// Parallel, the axes' distance `d` against zero.
        Coaxial,
        /// [`CcDecision::Coaxial`]'s reading across the swing,
        /// from below.
        CoaxialFloor,
        /// Parallel, `r₁ + r₂ − d`.
        ParallelGap,
        /// [`CcDecision::ParallelGap`]'s reading across the
        /// swing, from below.
        ParallelGapFloor,
        /// Parallel, `d − |r₁ − r₂|`.
        ParallelNest,
        /// [`CcDecision::ParallelNest`]'s reading across the
        /// swing, from below.
        ParallelNestFloor,
        /// Parallel, an elliptic wall among the two: the farthest that a
        /// point of one section can stand from the other, whose `Zero` is one
        /// surface.
        ParallelOval,
        /// So too, how far one section stands from the other wall: at a point
        /// of the turn, on the arc between two meetings, and where it turns in a
        /// stretch the walk left, whose `Zero` is a touch; and how far the
        /// section bends off the wall there.
        ParallelTurn,
        /// [`CcDecision::ParallelTurn`]'s reading across the
        /// swing, from below.
        ParallelTurnFloor,
        /// So too, how far a meeting of the sections stands from either wall.
        ParallelRuling,
        /// Crossing, `e − (r₁ + r₂)`, each `r` a radius or an elliptic
        /// wall's half-width along the common perpendicular.
        CrossingGap,
        /// Crossing, `e − |r₁ − r₂|`.
        CrossingNest,
        /// At the inner level, `r₁ − r₂`.
        RadiusEquality,
        /// At the inner level, the signed gap.
        AxesMeet,
        /// Two loops, `r₁ − r₂`, which wall they encircle.
        Thinner,
    }
}

impl CcDecision {
    /// The floor row of a decision read across the region's swing
    /// ([`decide_across_reported`]), which decides its definite side.
    #[must_use]
    pub const fn floor(self) -> Self {
        match self {
            Self::Coaxial => Self::CoaxialFloor,
            Self::ParallelGap => Self::ParallelGapFloor,
            Self::ParallelNest => Self::ParallelNestFloor,
            Self::ParallelTurn => Self::ParallelTurnFloor,
            other => other,
        }
    }
}

impl SectionError {
    /// **Whether this is two parallel walls' gap or nest read in band**
    /// ([`CcDecision::ParallelGap`], [`CcDecision::ParallelNest`], and an
    /// elliptic wall's [`CcDecision::ParallelTurn`]), or the
    /// gap of a plane parallel to a cylinder's axis (`SectionPoseRead::PlaneCylinderGap`):
    /// the surfaces meet in rulings, a tangent ruling or nothing, so every
    /// component the section could have is a line.
    #[must_use]
    pub fn parallel_walls_undecided(&self) -> bool {
        let Self::Escalated(diag) = self else {
            return false;
        };
        let p = diag.predicate;
        [
            CcDecision::ParallelGap,
            CcDecision::ParallelNest,
            CcDecision::ParallelTurn,
        ]
        .into_iter()
        .any(|d| p == d.erased() || p == d.floor().erased())
            || crate::intersect::PC_PARALLEL_GAP
                .into_iter()
                .any(|d| p == d.erased())
    }
}

/// **Where a ball stands against the region**: wholly inside it, wholly
/// clear of it, or across its boundary (or undecided there, which reads
/// as across: the region is padded, so nothing the operation uses lies
/// at its boundary).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegionPlacement {
    /// Wholly inside the region.
    Inside,
    /// Wholly clear of it.
    Outside,
    /// Across its boundary.
    Straddles,
}

/// **The parallel pose's section, in closed form**: nothing, the tangent
/// ruling through the point, or the two rulings through the two points,
/// each along the axes.
#[derive(Clone, Copy, Debug)]
pub(crate) enum ParallelSection<T: Real> {
    /// The walls clear each other, or one nests inside the other.
    Empty,
    /// They touch along one ruling, outside or inside.
    Tangent(Point3<T>),
    /// They cross along two rulings.
    Rulings([Point3<T>; 2]),
}

/// **The node pose at the inner level.**
#[derive(Clone, Copy, Debug)]
pub enum CcNode {
    /// Equal radii, or half-widths along the common perpendicular, and
    /// meeting axes: two plane conics crossing at two nodes (module docs),
    /// for round walls the bisector-plane ellipses.
    Bisector {
        /// `CcDecision::RadiusEquality`'s margin, a coincidence (D10).
        radii: MarginDiag,
        /// `CcDecision::AxesMeet`'s margin, a coincidence (D10).
        meet: MarginDiag,
    },
    /// The thinner wall inside the fatter one, touching it at one node.
    Pinch,
}

/// **A cylinder seen along a direction square to its axis**: the strip it
/// fills there, and how its section leans across the strip.
#[derive(Clone, Copy, Debug)]
pub struct Silhouette<T: Real> {
    /// **Its half-width along the direction `n`**: how far the wall reaches
    /// from its axis that way, the radius where it is round and
    /// `√(a²(n·û)² + b²(n·v̂)²)` for an elliptic section.
    half: T,
    /// An elliptic section's `(p, q)`: with `v = axis × n`, the section is
    /// `half·cos ψ·n + (p cos ψ + q sin ψ)·v`, its conjugate diameters
    /// along the strip. `None` for a round one, where they are `(0, half)`.
    lean: Option<(T, T)>,
}

impl<T: Real> Silhouette<T> {
    /// The half-width along the direction.
    #[must_use]
    pub fn half(self) -> T {
        self.half
    }

    /// `(p, q)`.
    fn across(self) -> (T, T) {
        self.lean.unwrap_or((T::zero(), self.half))
    }
}

/// **A cylinder's section, round or elliptic.**
#[derive(Clone, Copy, Debug)]
enum Section<T: Real> {
    /// A circle of this radius.
    Round(geom_core::Size<T>),
    /// An ellipse, its semi-axes along the wall's own frame.
    Oval(geom::Frame<T>, geom::SectionAxes<T>),
}

impl<T: Real> Section<T> {
    /// The axis and the section of a cylinder of either kind.
    fn of(wall: &Surface<T>) -> Option<(geom::Line<T>, Self)> {
        let (frame, section) = match *wall {
            Surface::Cylinder { frame, radius } => (frame, Self::Round(radius.size())),
            Surface::EllipticCylinder { frame, section } => (frame, Self::Oval(frame, section)),
            _ => return None,
        };
        let axis = geom::Line {
            origin: frame.origin(),
            dir: frame.axis_unit(),
        };
        Some((axis, section))
    }

    /// The section of `wall` through the point `foot` of its axis, in its own
    /// frame's plane.
    fn cut(wall: &Surface<T>, foot: Point3<T>) -> Box<dyn geom::Conic<T>> {
        match *wall {
            Surface::Cylinder { frame, radius } => {
                Box::new(geom::Circle::new(frame.with_origin(foot), radius.size()))
            }
            Surface::EllipticCylinder { frame, section } => {
                Box::new(section.ellipse(&frame.with_origin(foot)))
            }
            _ => unreachable!("a cylinder pair's wall is a cylinder, round or elliptic"),
        }
    }

    /// Its radius, where it is round.
    fn round(self) -> Option<geom_core::Size<T>> {
        match self {
            Self::Round(r) => Some(r),
            Self::Oval(..) => None,
        }
    }

    /// The farthest the wall reaches from its axis.
    fn greatest(self) -> T {
        match self {
            Self::Round(r) => r.get(),
            Self::Oval(_, section) => section.greatest(),
        }
    }

    /// The wall seen along `n`, a unit direction square to its axis.
    fn along(self, n: Vec3<T>) -> Silhouette<T> {
        match self {
            Self::Round(r) => Silhouette {
                half: r.get(),
                lean: None,
            },
            Self::Oval(frame, section) => {
                let (a, b) = (section.semi_u(), section.semi_v());
                let (x, y) = (n.dot(frame.u_ref()), n.dot(frame.v_ref()));
                let half = ((a * x).powi(2) + (b * y).powi(2)).sqrt();
                Silhouette {
                    half,
                    lean: Some(((b - a) * (b + a) * (x * y / half), a * (b / half))),
                }
            }
        }
    }
}

/// **The section of two walls as wide as each other on meeting axes** (module
/// docs), by vectors from the axes' meeting point: its two conics are
/// `N·cos ψ + S₋·sin ψ` and `−(N·cos ψ + S₊·sin ψ)`, each a conjugate pair.
/// Signed as the round pair's ellipses are: the nodes are `−N` and `N`, in
/// [`CylinderCylinderPose::nodes`]' order, and the conics leave them along
/// `S₋` and `−S₊`, the second counterclockwise of the first about `−n` at the
/// first node.
#[derive(Clone, Copy, Debug)]
struct Conjugates<T: Real> {
    /// `N`.
    node: Vec3<T>,
    /// `[S₋, −S₊]`.
    sweeps: [Vec3<T>; 2],
    /// `∇L₁` and `∇L₂`.
    slopes: [Vec3<T>; 2],
}

impl<T: Real> Conjugates<T> {
    fn of([a1, a2]: [Vec3<T>; 2], n: Vec3<T>, [s1, s2]: [Silhouette<T>; 2]) -> Self {
        let (v1, v2) = (a1.cross(n), a2.cross(n));
        // The vector of the axes' plane whose heights along `v₁` and `v₂` are
        // these: `v₁·v₂ = a₁·a₂` and `a₁·v₂ = −a₂·v₁`.
        let (cos, sin) = (a1.dot(a2), a2.dot(v1));
        let within = |x: T, y: T| v1 * x + a1 * ((x * cos - y) / sin);
        let ((p1, q1), (p2, q2)) = (s1.across(), s2.across());
        let half = (s1.half + s2.half) / T::from_f64(2.0);
        let slope = |v: Vec3<T>, p: T, q: T| (v - n * (p / half)) / q;
        Self {
            node: n * half + within(p1, p2),
            sweeps: [within(q1, T::zero() - q2), -within(q1, q2)],
            slopes: [slope(v1, p1, q1), slope(v2, p2, q2)],
        }
    }

    /// Each conic's conjugate pair, from its node along its sweep, and wound
    /// about the plane's normal ([`NodePlane::normal`]).
    fn pairs(&self) -> [[Vec3<T>; 2]; 2] {
        [[self.node, self.sweeps[0]], [-self.node, self.sweeps[1]]]
    }
}

/// **One plane of the section of two walls as wide as each other on meeting
/// axes** ([`CylinderCylinderPose::node_planes`]).
#[derive(Clone, Copy, Debug)]
pub struct NodePlane<T: Real> {
    /// The axes' meeting point, on both planes.
    pub origin: Point3<T>,
    /// The unit normal. Along both, `d₀` and `d₁` a place's distances from
    /// the two, the second wall's residual on the first is `c·d₀·d₁`, `c > 0`.
    pub normal: Vec3<T>,
    /// By the wall that a curve lies on, a direction the plane does not stand
    /// square to: the wall's axis for round walls, and the node's own
    /// direction with an elliptic one, whose plane may be square to an axis.
    pub along: [Vec3<T>; 2],
    /// By the wall that a curve lies on, how far the other stands from it per
    /// metre off the plane, at the most and to first order: that factor's
    /// slope, by the other factor's `2` at the most, over the slope of the
    /// other wall's own form, `2` over its farthest reach at the least. For
    /// round walls it is `2|a × normal|`.
    pub lever: [T; 2],
}

/// **The two planes, and the way to the second node from the axes' meeting
/// point** along the line that they share, unit.
#[derive(Clone, Copy, Debug)]
pub struct NodePlanes<T: Real> {
    /// The first conic's plane and the second's.
    pub planes: [NodePlane<T>; 2],
    /// Toward the second of [`CylinderCylinderPose::nodes`].
    pub up: Vec3<T>,
}

/// The two conics of the bisector pose, each over its two arcs' spans, and
/// the way each leaves the first node.
struct NodeSection<T: Real> {
    curves: [Curve3<T>; 2],
    /// Each conic's first arc and its second: the first conic's first runs
    /// from the second node to the first, and the second's the other way.
    spans: [(T, T); 2],
    leaving: [Vec3<T>; 2],
}

/// **How the two axes stand**, decided.
#[derive(Clone, Copy, Debug)]
pub enum CcStance<T: Real> {
    /// Parallel axes: the section is rulings, or nothing.
    Parallel {
        /// [`CcDecision::Parallel`], decided `Zero`, which the rulings rest on
        /// ([`Decide::resting_on`]).
        parallel: Decided,
        /// The reach's pivot on the first axis ([`Reach::foot_on`]).
        foot: Point3<T>,
        /// From `foot` to the second axis, square to it.
        across: Vec3<T>,
        /// `CcDecision::ParallelGap`.
        gap: Decided,
        /// `CcDecision::ParallelNest`, where the gap is positive.
        nest: Option<Decided>,
    },
    /// Parallel axes, an elliptic wall among the two: the section is the
    /// rulings through the common points of the two sections
    /// ([`CylinderCylinderPose::rulings`]), four at most.
    Abreast {
        /// [`CcDecision::Parallel`], as [`CcStance::Parallel`]'s.
        parallel: Decided,
        /// `CcDecision::ParallelTurn`, where the walls touch along a ruling:
        /// the first of [`CylinderCylinderPose::touching`].
        touch: Option<Decided>,
    },
    /// Crossing axes.
    Crossing {
        /// The common perpendicular's foot on the first axis.
        foot: Point3<T>,
        /// `unit(a₁ × a₂)`.
        normal: Vec3<T>,
        /// `‖a₁ × a₂‖`.
        sin: T,
        /// The signed gap along `normal` from the first axis to the
        /// second.
        gap: T,
        /// Each wall seen along `normal`.
        strips: [Silhouette<T>; 2],
        /// `CcDecision::CrossingGap`.
        reach: Decided,
        /// `CcDecision::CrossingNest`, where the walls cross.
        nest: Option<Decided>,
        /// The node pose, where the nest is `Zero`.
        node: Option<CcNode>,
        /// `CcDecision::Thinner`, where there are two loops.
        thinner: Option<Sign>,
    },
}

/// **The cylinder pair's pose, decided once** over the region it was
/// asked across ([`Self::decide`]).
#[derive(Clone, Debug)]
pub struct CylinderCylinderPose<T: Real> {
    first: Surface<T>,
    second: Surface<T>,
    lines: [geom::Line<T>; 2],
    sections: [Section<T>; 2],
    region: ExtentBall<T>,
    domain: SectionDomain<T>,
    stance: CcStance<T>,
    placed: RegionPlacement,
    /// A point of each ruling the walls cross along at [`CcStance::Abreast`].
    rulings: Vec<Point3<T>>,
    /// A point of each ruling they touch along there.
    touching: Vec<Point3<T>>,
}

/// A decided stance, where the pair's ball stands against the region, and the
/// points of [`CylinderCylinderPose::rulings`] and of
/// [`CylinderCylinderPose::touching`].
type Stood<T> = (CcStance<T>, RegionPlacement, [Vec<Point3<T>>; 2]);

/// `Ok` where the margin decides, the predicate named.
fn read<T: Decide>(decision: CcDecision, value: T, band: Band) -> Result<Decided, SectionError> {
    geom_core::k_stats::decide_reported(decision, Margin::of(value), band)
        .map_err(SectionError::undecided)
}

impl<T: Decide> CylinderCylinderPose<T> {
    /// **Decides the pose of `a` and `b`**, two cylinders, round or
    /// elliptic, across `reach` (module docs): the region the pair's own
    /// faces can share ([`Reach::Region`], read by its window along each
    /// axis), a ball ([`Reach::Ball`], as [`crate::pair_section()`] hands
    /// it), or the consumed
    /// extent a pose question names
    /// ([`crate::route_pose`]). In order:
    ///
    /// 1. `CcDecision::Parallel`, levered across `reach`.
    /// 2. Parallel: `CcDecision::ParallelGap`, read across the region with the
    ///    axes' swing beside it; where it is positive,
    ///    `CcDecision::RadiusEquality`, then the inner level across the same
    ///    swing: for one radius `CcDecision::Coaxial` (`d` against zero), whose
    ///    `Zero` is one surface, and for two `CcDecision::ParallelNest`
    ///    (`d − |r₁ − r₂|`). Only both `Zero` are a coincidence: coaxial
    ///    walls of two radii nest.
    /// 3. Crossing: `CcDecision::CrossingGap`, then where the walls cross
    ///    `CcDecision::CrossingNest`; at its `Zero` the node pose, by
    ///    `CcDecision::RadiusEquality` and `CcDecision::AxesMeet`; at two loops
    ///    `CcDecision::Thinner`.
    ///
    /// `None` for a pair that is not two cylinders.
    ///
    /// # Errors
    ///
    /// [`SectionError::CoincidentSurfaces`] for one surface;
    /// [`SectionError::Pinched`] for widths that agree as lengths and not
    /// over an elliptic wall's farthest reach (module docs);
    /// [`SectionError::Escalated`] for a question in the band.
    pub fn decide(
        a: &Surface<T>,
        b: &Surface<T>,
        reach: &Reach<T>,
        band: Band,
    ) -> Option<Result<Self, SectionError>> {
        Self::decide_over(a, b, reach, reach.ball().into(), band)
    }

    /// [`Self::decide`], the section listed over `domain` and the pose
    /// levered across `reach` all the same.
    ///
    /// # Errors
    ///
    /// As [`Self::decide`].
    pub(crate) fn decide_over(
        a: &Surface<T>,
        b: &Surface<T>,
        reach: &Reach<T>,
        domain: SectionDomain<T>,
        band: Band,
    ) -> Option<Result<Self, SectionError>> {
        let ((l1, s1), (l2, s2)) = (Section::of(a)?, Section::of(b)?);
        let (lines, sections) = ([l1, l2], [s1, s2]);
        let region = reach.ball();
        Some(
            Self::decide_stance([a, b], (lines, sections), (reach, domain), band).map(|stood| {
                let (stance, placed, [rulings, touching]) = stood;
                Self {
                    first: a.clone(),
                    second: b.clone(),
                    lines,
                    sections,
                    region,
                    domain,
                    stance,
                    placed,
                    rulings,
                    touching,
                }
            }),
        )
    }

    fn decide_stance(
        walls: [&Surface<T>; 2],
        ([l1, l2], [s1, s2]): ([geom::Line<T>; 2], [Section<T>; 2]),
        (reach, domain): (&Reach<T>, SectionDomain<T>),
        band: Band,
    ) -> Result<Stood<T>, SectionError> {
        let parallel = cylinder_axes_parallel_reported(reach, l1, l2, band)
            .map_err(SectionError::axes_undecided)?;
        if parallel.sign == Sign::Zero {
            let at = parallel_axes_at(reach, l1, l2);
            let swing = parallel_swing(reach, l1, l2, at.d);
            let Some((r1, r2)) = s1.round().zip(s2.round()) else {
                // The two feet in one plane square to the first axis.
                let feet = [at.foot1, at.foot1 + at.d_vec];
                let [one, two] = [(walls[0], feet[0]), (walls[1], feet[1])]
                    .map(|(wall, foot)| Section::cut(wall, foot));
                let common =
                    super::abreast::rulings((&*one, walls[0]), (&*two, walls[1]), swing, band)?;
                let touch = common.touches.first().map(|&(_, gap)| gap);
                let touching = common.touches.into_iter().map(|(p, _)| p).collect();
                return Ok((
                    CcStance::Abreast { parallel, touch },
                    RegionPlacement::Straddles,
                    [common.crossings, touching],
                ));
            };
            let (r1, r2) = (r1.get(), r2.get());
            let across = |decision: CcDecision, value: T| {
                decide_across_reported([decision, decision.floor()], value, swing, band)
                    .map(|(sign, margin)| Decided {
                        sign,
                        margin,
                        predicate: decision.erased(),
                    })
                    .map_err(SectionError::undecided)
            };
            let gap = parallel_cylinder_gap_reported((r1, r2), at.d, swing, band)
                .map(|(sign, margin)| Decided {
                    sign,
                    margin,
                    predicate: CcDecision::ParallelGap.erased(),
                })
                .map_err(SectionError::undecided_on)?;
            // The inner level. Walls of one radius read it as their
            // axes' distance against zero, whose `Zero` is one surface;
            // walls of two radii as `d − |r₁ − r₂|`, whose `Zero` is a
            // tangent ruling inside and whose `Negative` nests them.
            let nest = match gap.sign {
                Sign::Positive => {
                    if read(CcDecision::RadiusEquality, r1 - r2, band)?.sign == Sign::Zero {
                        let coaxial = across(CcDecision::Coaxial, at.d)?;
                        if coaxial.sign == Sign::Zero {
                            return Err(SectionError::CoincidentSurfaces);
                        }
                        Some(coaxial)
                    } else {
                        Some(across(CcDecision::ParallelNest, at.d - (r1 - r2).abs())?)
                    }
                }
                Sign::Zero | Sign::Negative => None,
            };
            let stance = CcStance::Parallel {
                parallel,
                foot: at.foot1,
                across: at.d_vec,
                gap,
                nest,
            };
            return Ok((stance, RegionPlacement::Straddles, [Vec::new(), Vec::new()]));
        }
        // The common perpendicular and the pair's ball, read together.
        let (
            crate::extent::CommonPerpendicular {
                foot,
                normal,
                sin,
                gap,
            },
            ball,
        ) = crossing(([l1, l2], [s1, s2]), reach);
        let strips = [s1.along(normal), s2.along(normal)];
        let [r1, r2] = strips.map(Silhouette::half);
        let e = gap.abs();
        let reach_d = read(CcDecision::CrossingGap, e - (r1 + r2), band)?;
        let nest = match reach_d.sign {
            Sign::Negative => Some(read(CcDecision::CrossingNest, e - (r1 - r2).abs(), band)?),
            Sign::Zero | Sign::Positive => None,
        };
        let node = match nest.map(|n| n.sign) {
            Some(Sign::Zero) => {
                // Where the half-widths are off by `d`, the two conics stand
                // within `d` of both walls. A point of one wall in a conic's
                // plane does not: it stands off the other wall by up to about
                // `d` times that wall's farthest reach over its half-width,
                // once `d` for a round one and up to the ratio of the
                // semi-axes for an elliptic one. An edge is read against the
                // planes, so that is what has to be in the band.
                let oval = strips.iter().any(|s| s.lean.is_some());
                let off = if oval {
                    (r1 - r2) * (s1.greatest() / r1).max(s2.greatest() / r2)
                } else {
                    r1 - r2
                };
                let radii = read(CcDecision::RadiusEquality, off, band)?;
                // Definite there and not as widths: neither the conics lie on
                // both walls nor is the side the thinner one touches on told.
                if oval
                    && radii.sign != Sign::Zero
                    && read(CcDecision::RadiusEquality, r1 - r2, band)?.sign == Sign::Zero
                {
                    return Err(SectionError::Pinched {
                        predicate: CcDecision::RadiusEquality.erased(),
                    });
                }
                if radii.sign == Sign::Zero {
                    let meet = read(CcDecision::AxesMeet, gap, band)?;
                    match meet.sign {
                        Sign::Zero => Some(CcNode::Bisector {
                            radii: radii.margin,
                            meet: meet.margin,
                        }),
                        // Equal radii put the inner level at the gap
                        // itself, within the zero band of the nest's
                        // `Zero`: definite only under a band whose
                        // escalation edge stands within twice its zero,
                        // which `Band::new` admits.
                        Sign::Positive | Sign::Negative => {
                            return Err(SectionError::Pinched {
                                predicate: CcDecision::AxesMeet.erased(),
                            });
                        }
                    }
                } else {
                    Some(CcNode::Pinch)
                }
            }
            _ => None,
        };
        let thinner = match nest.map(|n| n.sign) {
            Some(Sign::Negative) => Some(read(CcDecision::Thinner, r1 - r2, band)?.sign),
            _ => None,
        };
        let stance = CcStance::Crossing {
            foot,
            normal,
            sin,
            gap,
            strips,
            reach: reach_d,
            nest,
            node,
            thinner,
        };
        let placed = placement(Occupant::ball(ball), domain, band);
        Ok((stance, placed, [Vec::new(), Vec::new()]))
    }

    /// **A point of each ruling the walls meet in**, an elliptic wall among
    /// the two on parallel axes; empty in every other pose.
    #[must_use]
    pub fn rulings(&self) -> &[Point3<T>] {
        &self.rulings
    }

    /// **A point of each ruling two parallel walls touch along**, one of them
    /// elliptic ([`CcStance::Abreast`]). Two round ones' is
    /// [`Self::tangency`]'s own pose.
    pub fn touching(&self) -> &[Point3<T>] {
        &self.touching
    }

    /// The two surfaces in the order the pose was asked of.
    pub fn operands(&self) -> (&Surface<T>, &Surface<T>) {
        (&self.first, &self.second)
    }

    /// The radii of two round walls as their witnesses hold them, in that
    /// order.
    pub fn sizes(&self) -> Option<[geom_core::Size<T>; 2]> {
        let [first, second] = self.sections.map(Section::round);
        Some([first?, second?])
    }

    /// The radii of two round walls, each decided positive.
    fn radii(&self) -> Option<[T; 2]> {
        self.sizes().map(|sizes| sizes.map(geom_core::Size::get))
    }

    /// The pair's curvature arm: the lesser of the walls'
    /// ([`crate::curvature_arm::cylinder_arm`]).
    fn lever(&self) -> geom_core::Lever<T> {
        let arm = crate::curvature_arm::cylinder_arm;
        arm(&self.first).min(arm(&self.second))
    }

    /// The axes as the operands store them (unit only to their
    /// rounding), in that order.
    pub fn axes(&self) -> [geom_core::UnitVec3<T>; 2] {
        self.lines.map(|l| l.dir)
    }

    /// **The region the pose was read across**: the ball its angles are
    /// levered at.
    pub fn region(&self) -> ExtentBall<T> {
        self.region
    }

    /// **The ball the section is listed over**, which the ruling sweep
    /// cuts it by and the march ends at: the region, or a wider one
    /// ([`crate::section_domain`]).
    pub fn domain(&self) -> SectionDomain<T> {
        self.domain
    }

    /// How the axes stand.
    pub fn stance(&self) -> CcStance<T> {
        self.stance
    }

    /// **The thinner wall's rulings against the other** ([`RuledCylinders`]),
    /// where the axes cross. Which wall is ruled is a selection on
    /// `r₁ − r₂`, the half-widths' difference, not a decision: either wall's sweep counts the section,
    /// the thinner's over fewer branch points.
    pub(crate) fn ruled(&self) -> Option<RuledCylinders<T>> {
        let CcStance::Crossing {
            foot,
            normal,
            gap,
            strips,
            ..
        } = self.stance
        else {
            return None;
        };
        let [r1, r2] = strips.map(Silhouette::half);
        let [a1, a2] = self.axes();
        let first = r1 - r2;
        let pick = |when_first: T, when_second: T| first.select_le_zero(when_first, when_second);
        let pick3 =
            |p: Vec3<T>, q: Vec3<T>| Vec3::new(pick(p.x, q.x), pick(p.y, q.y), pick(p.z, q.z));
        let other = foot + normal * gap;
        let foot = Point3::new(
            pick(foot.x, other.x),
            pick(foot.y, other.y),
            pick(foot.z, other.z),
        );
        let (axis, partner) = (pick3(a1.get(), a2.get()), pick3(a2.get(), a1.get()));
        // The picked axis and the common perpendicular, square to both
        // axes by its construction: squared about the axis, nothing
        // decided.
        // The picked axis is one of the two the cylinders' frames hold (a
        // hull of both where the pick is open, which holds each).
        let held = geom_core::UnitVec3::along(axis);
        debug_assert!(
            geom_core::RigidMotion::square_to_rounding(held, normal),
            "the common perpendicular is square to the picked axis"
        );
        let frame = geom::Frame::of_motion(&geom_core::RigidMotion::squared_about_stated(
            foot, held, normal,
        ));
        let v = frame.v_ref();
        let lean = strips.iter().any(|s| s.lean.is_some()).then(|| {
            let [(p1, q1), (p2, q2)] = strips.map(Silhouette::across);
            let over = pick(r2, r1);
            Lean {
                ruled: (pick(p1, p2), pick(q1, q2)),
                partner: (pick(p2, p1) / over, pick(q2, q1) / over),
                size: self.sections[0].greatest() + self.sections[1].greatest(),
            }
        });
        Some(RuledCylinders {
            frame,
            rho: pick(r1, r2),
            r: pick(r2, r1),
            gap: pick(gap, T::zero() - gap),
            cos: axis.dot(partner),
            beta: partner.dot(v),
            lever: self.lever(),
            lean,
        })
    }

    /// Where the pair's own ball stands against the region; parallel
    /// walls have none, and the region always cuts their rulings.
    pub fn placed(&self) -> RegionPlacement {
        self.placed
    }

    /// Whether the region cuts the section, so that a component may end
    /// on the domain's boundary.
    pub fn cut(&self) -> bool {
        self.placed != RegionPlacement::Inside
    }

    /// **The parallel pose's section in closed form** ([`parallel_rulings`]),
    /// where the axes are parallel: the one reading of the gap and the
    /// nest ladder, which [`cylinder_cylinder`] lists and
    /// [`crate::cylinder_cylinder_section`] mints, with the Zero the axes
    /// read parallel on, which the rulings rest on.
    pub(crate) fn parallel_section(&self) -> Option<(ParallelSection<T>, MarginDiag)> {
        let CcStance::Parallel {
            parallel,
            foot,
            across,
            gap,
            nest,
        } = self.stance
        else {
            return None;
        };
        let [p, q] = parallel_rulings(foot, across, self.lines[0].dir.get(), self.radii()?);
        let section = match (gap.sign, nest.map(|n| n.sign)) {
            (Sign::Negative, _) | (Sign::Positive, Some(Sign::Negative)) => ParallelSection::Empty,
            (Sign::Zero, _) | (Sign::Positive, Some(Sign::Zero)) => {
                ParallelSection::Tangent(p.mid(q))
            }
            (Sign::Positive, _) => ParallelSection::Rulings([p, q]),
        };
        Some((section, parallel.margin))
    }

    /// **The tangency the pose decided**, if any: a tangent ruling, an
    /// outer touch, or a node pose, each decided `Zero`.
    pub fn tangency(&self) -> Option<ZeroVerdict> {
        let zero = |decision: CcDecision, d: Decided| {
            (d.sign == Sign::Zero).then_some(ZeroVerdict {
                decision: SectionDecision::Tangency(decision.erased()),
                margin: d.margin,
            })
        };
        match self.stance {
            CcStance::Parallel { gap, nest, .. } => zero(CcDecision::ParallelGap, gap)
                .or_else(|| nest.and_then(|n| zero(CcDecision::ParallelNest, n))),
            CcStance::Abreast { touch, .. } => {
                touch.and_then(|t| zero(CcDecision::ParallelTurn, t))
            }
            CcStance::Crossing { reach, nest, .. } => zero(CcDecision::CrossingGap, reach)
                .or_else(|| nest.and_then(|n| zero(CcDecision::CrossingNest, n))),
        }
    }

    /// **Whether the pose is the pinch** ([`CcNode::Pinch`]): the thinner
    /// wall touching the fatter from inside at one node, its lobes
    /// minting no carrier.
    pub fn pinched(&self) -> bool {
        matches!(
            self.stance,
            CcStance::Crossing {
                node: Some(CcNode::Pinch),
                ..
            }
        )
    }

    /// **The nodes the pose places in closed form**: the bisector's two,
    /// `p ∓ r·n̂` about the axes' meeting point `p` for round walls and
    /// `p ∓ N` with an elliptic one (module docs), or the pinch's one
    /// `r₁` off the first axis along the common perpendicular, on the side
    /// the fatter wall's axis stands for an outer, against it for an
    /// inner wall ([`Self::strips_touch`]).
    pub fn nodes(&self) -> Vec<Point3<T>> {
        let CcStance::Crossing {
            foot,
            normal,
            gap,
            strips,
            node: Some(node),
            ..
        } = self.stance
        else {
            return Vec::new();
        };
        let [r1, r2] = strips.map(Silhouette::half);
        match node {
            CcNode::Bisector { .. } => {
                let off = match self.conjugates() {
                    Some(c) => c.node,
                    None => normal * r1.abs(),
                };
                vec![foot - off, foot + off]
            }
            CcNode::Pinch => {
                // copysign-mint: asked — the pinch node, on the side the fatter wall's axis stands,
                // signed by gap·(r₁ − r₂), both clear of zero wherever the pose is the pinch
                let up = r1.copysign(gap * (r1 - r2));
                vec![self.strips_touch((foot, normal, gap), strips, up)]
            }
        }
    }

    /// The bisector pose's conjugate pairs with an elliptic wall among the
    /// two, `None` in any other pose: two round walls' closed form is its own
    /// ([`bisector_ellipses`]).
    fn conjugates(&self) -> Option<Conjugates<T>> {
        let CcStance::Crossing {
            normal,
            strips,
            node: Some(CcNode::Bisector { .. }),
            ..
        } = self.stance
        else {
            return None;
        };
        strips
            .iter()
            .any(|s| s.lean.is_some())
            .then(|| Conjugates::of(self.axes().map(geom_core::UnitVec3::get), normal, strips))
    }

    /// **The planes the section lies in**, where the walls are as wide as
    /// each other on meeting axes ([`CcNode::Bisector`], module docs); `None`
    /// otherwise. For two round walls they are the axes' bisector planes, the
    /// first's normal along `a₁ − a₂` and the second's along `a₁ + a₂`. The
    /// planes the counted conics lie in, and the one reading of them every
    /// consumer of the pair takes.
    pub fn node_planes(&self) -> Option<NodePlanes<T>> {
        let CcStance::Crossing {
            foot: origin,
            node: Some(CcNode::Bisector { .. }),
            ..
        } = self.stance
        else {
            return None;
        };
        let axes = self.axes().map(geom_core::UnitVec3::get);
        let Some(c) = self.conjugates() else {
            let (normals, _) = bisector_normals((axes[0], axes[1]));
            return Some(NodePlanes {
                planes: normals.map(|normal| NodePlane {
                    origin,
                    normal,
                    along: axes,
                    lever: axes.map(|a| a.cross(normal).norm() * T::from_f64(2.0)),
                }),
                up: normals[0].cross(normals[1]),
            });
        };
        let [l1, l2] = c.slopes;
        let [w1, w2] = self.sections.map(Section::greatest);
        let [first, second] = c.pairs().map(|[a, b]| a.cross(b).normalize());
        let plane = |normal, slope: Vec3<T>| NodePlane {
            origin,
            normal,
            along: [c.node; 2],
            lever: [slope.norm() * w2, slope.norm() * w1],
        };
        Some(NodePlanes {
            planes: [plane(first, l1 + l2), plane(second, l2 - l1)],
            up: c.node.normalize(),
        })
    }

    /// The bisector pose's two conics ([`NodeSection`]), `None` in any other
    /// pose.
    fn node_section(&self, band: Band) -> Result<Option<NodeSection<T>>, SectionError> {
        let CcStance::Crossing {
            foot,
            node: Some(CcNode::Bisector { .. }),
            ..
        } = self.stance
        else {
            return Ok(None);
        };
        let half = T::pi() * T::from_f64(0.5);
        if let Some(c) = self.conjugates() {
            let [first, second] = c.pairs();
            return Ok(Some(NodeSection {
                curves: [
                    crate::elliptic_wall::conjugate_conic(foot, first, band)?,
                    crate::elliptic_wall::conjugate_conic(foot, second, band)?,
                ],
                spans: [(T::zero(), T::pi()), (T::pi(), T::tau())],
                leaving: c.sweeps.map(Vec3::normalize),
            }));
        }
        let [size, _] = self
            .sizes()
            .unwrap_or_else(|| unreachable!("a pose with no conjugate pairs is two round walls'"));
        let [a1, a2] = self.axes().map(geom_core::UnitVec3::get);
        let curves = bisector_ellipses(foot, (a1, a2), size)?;
        let leaving = [&curves[0], &curves[1]].map(|e| match e {
            Curve3::Ellipse(e) => e.plane_basis().0,
            _ => unreachable!("two round walls' bisector sections are ellipses"),
        });
        Ok(Some(NodeSection {
            curves,
            spans: [(T::zero() - half, half), (half, half + T::pi())],
            leaving,
        }))
    }

    /// The bisector pose's two conics, `None` in any other pose.
    pub(crate) fn node_conics(&self, band: Band) -> Result<Option<[Curve3<T>; 2]>, SectionError> {
        Ok(self.node_section(band)?.map(|section| section.curves))
    }

    /// The point where the walls touch at an outer touch, `r₁` along the
    /// common perpendicular from the first axis toward the second.
    fn touch(
        &self,
        foot: Point3<T>,
        normal: Vec3<T>,
        gap: T,
        strips: [Silhouette<T>; 2],
    ) -> Point3<T> {
        let [r1, r2] = strips.map(Silhouette::half);
        self.strips_touch((foot, normal, gap), strips, gap * r1 / (r1 + r2))
    }

    /// **Where the walls touch, their strips' edges one at `up` along the
    /// common perpendicular from the first axis**: on the perpendicular
    /// for two round walls. An elliptic wall reaches its strip's edge along
    /// the ruling `p` across it ([`Silhouette`]), so the point is where the
    /// two edge rulings cross, in the plane at `up` that both axes run along.
    fn strips_touch(
        &self,
        (foot, normal, gap): (Point3<T>, Vec3<T>, T),
        strips: [Silhouette<T>; 2],
        up: T,
    ) -> Point3<T> {
        let at = foot + normal * up;
        if strips.iter().all(|s| s.lean.is_none()) {
            return at;
        }
        let [a1, a2] = self.axes().map(geom_core::UnitVec3::get);
        let [s1, s2] = strips;
        let across = |s: Silhouette<T>, offset: T| s.across().0 * (offset / s.half);
        let (y1, y2) = (across(s1, up), across(s2, up - gap));
        // `y₁·v₁ + t·a₁` against `v₂ = a₂ × n̂`: `v₁·v₂ = a₁·a₂` and
        // `a₁·v₂ = −a₂·v₁`.
        let v1 = a1.cross(normal);
        at + v1 * y1 + a1 * ((y1 * a1.dot(a2) - y2) / a2.dot(v1))
    }
}

/// What [`placement`] places against a region: the points within
/// `radius` of `center`, a closed form's own ball or one point of it.
#[derive(Clone, Copy)]
pub(super) struct Occupant<T: Real> {
    center: Point3<T>,
    radius: T,
}

impl<T: Real> Occupant<T> {
    pub(super) fn ball(ball: ExtentBall<T>) -> Self {
        Self {
            center: ball.center(),
            radius: ball.radius(),
        }
    }

    pub(super) fn point(center: Point3<T>) -> Self {
        Self {
            center,
            radius: T::zero(),
        }
    }
}

/// **The ball that holds two crossing cylinders' whole section**
/// ([`super::whole_section_ball`]): `None` where their axes are not decided
/// to cross over `reach`.
pub(super) fn whole_ball<T: Decide>(
    a: &Surface<T>,
    b: &Surface<T>,
    reach: &Reach<T>,
    band: Band,
) -> Option<ExtentBall<T>> {
    let ((l1, s1), (l2, s2)) = (Section::of(a)?, Section::of(b)?);
    let parallel = cylinder_axes_parallel_reported(reach, l1, l2, band).ok()?;
    if parallel.sign != Sign::Positive {
        return None;
    }
    Some(crossing(([l1, l2], [s1, s2]), reach).1)
}

/// The common perpendicular of two walls whose axes are decided to cross,
/// and the ball that holds their section.
fn crossing<T: Decide>(
    (axes, sections): ([geom::Line<T>; 2], [Section<T>; 2]),
    reach: &Reach<T>,
) -> (crate::extent::CommonPerpendicular<T>, ExtentBall<T>) {
    ExtentBall::of_crossing_cylinders(axes, sections.map(Section::greatest), reach)
}

/// **Where an occupant stands against `region`** ([`RegionPlacement`]), the one
/// reading every listing of the pair takes: the crossing loops are none
/// where the region is clear of the pair's ball, and the ruling sweep's
/// otherwise; a closed-form component is dropped where its own ball is
/// clear of the region, and carried whole, flagged cut, where the region
/// cuts it. A choice of listing,
/// not a decision about the pair ([`SectionChoice::Listing`]).
pub(super) fn placement<T: Decide>(
    Occupant { center, radius }: Occupant<T>,
    region: impl Into<SectionDomain<T>>,
    band: Band,
) -> RegionPlacement {
    let region = region.into();
    let apart = (center - region.center()).norm();
    let positive = |m: T| SectionChoice::Listing.by_length(m, band) == Pick::Positive;
    if positive(region.radius() - (apart + radius)) {
        RegionPlacement::Inside
    } else if positive(apart - (region.radius() + radius)) {
        RegionPlacement::Outside
    } else {
        RegionPlacement::Straddles
    }
}

/// [`super::covered_ball`] of a closed-form component's carrier.
pub(super) fn closed_form_ball<T: Decide>(curve: &Curve3<T>) -> ExtentBall<T> {
    super::covered_ball(&curve.cover())
}

/// **The parameter span of `line`** (its `dir` unit) inside `region`,
/// `None` where the line is clear of it. The foot is read on `dir` as
/// unit, not through `Line::param`'s `/|dir|²`: `dir` is a cylinder's
/// axis, unit by the frame convention, and the half-chord beside it is
/// built in the same unit metres (row
/// `an-axis-reads-its-direction-as-unit-by-convention-not-type`).
pub(super) fn region_span<T: Decide>(
    region: impl Into<SectionDomain<T>>,
    geom::Line { origin, dir }: geom::Line<T>,
    band: Band,
) -> Option<(T, T)> {
    let region = region.into();
    let to = region.center() - origin;
    let t = to.dot(dir.get());
    let off = (to.norm_squared() - t.powi(2)).max(T::zero()).sqrt();
    if placement(Occupant::point(origin + dir.get() * t), region, band) == RegionPlacement::Outside
    {
        return None;
    }
    let half = (region.radius().powi(2) - off.powi(2))
        .max(T::zero())
        .sqrt();
    Some((t - half, t + half))
}

/// **The bisector planes' unit normals** `[n₁, n₂]`, along `a₁ − a₂` and
/// `a₁ + a₂`, with the half-angle's sine and cosine (module docs of
/// [`bisector_ellipses`]): the one reading of the two planes, which the
/// ellipses and [`CylinderCylinderPose::node_planes`] both take.
fn bisector_normals<T: Real>((a1, a2): (Vec3<T>, Vec3<T>)) -> ([Vec3<T>; 2], [T; 2]) {
    let two = T::from_f64(2.0);
    let (d, s) = (a1 - a2, a1 + a2);
    let off_unit = |v: Vec3<T>, w: Vec3<T>| v - w * v.dot(w);
    let (dn, sn) = (d.normalize(), s.normalize());
    let d_shorter = d.norm() - s.norm();
    let pick = |when_le: Vec3<T>, when_gt: Vec3<T>| {
        Vec3::new(
            d_shorter.select_le_zero(when_le.x, when_gt.x),
            d_shorter.select_le_zero(when_le.y, when_gt.y),
            d_shorter.select_le_zero(when_le.z, when_gt.z),
        )
    };
    let (d, s) = (pick(off_unit(d, sn), d), pick(s, off_unit(s, dn)));
    (
        [d.normalize(), s.normalize()],
        [d.norm() / two, s.norm() / two],
    )
}

/// The two bisector-plane ellipses through the axes' meeting point `p`,
/// `e₁` in the `a₁ − a₂`-normal plane and `e₂` in the `a₁ + a₂`-normal
/// one: each the tilted plane cut of the first wall, on the second by the
/// mirror symmetry. The nodes stand at `e₁(±π/2)` and `e₂(∓π/2)`.
///
/// The normals are `a₁ ∓ a₂`, whose halved lengths are the half-angle's
/// sine and cosine read without cancellation. The shorter is made square
/// to the longer: an axis a hair off unit turns `a₁ − a₂` toward
/// `a₁ + a₂` by `u / φ`, and the long ellipse's plane must not tilt by
/// that.
pub(crate) fn bisector_ellipses<T: Decide>(
    p: Point3<T>,
    (a1, a2): (Vec3<T>, Vec3<T>),
    r: geom_core::Size<T>,
) -> Result<[Curve3<T>; 2], SectionError> {
    let ([n1, n2], [sin_half, cos_half]) = bisector_normals((a1, a2));
    // The minor semi-axis is the first wall's radius witness; the major
    // is it over the half-angle's sine or cosine, at most one, which the
    // node pose decided apart from zero (the axes meet off parallel).
    let mk = |n: Vec3<T>, c: T| -> Result<Curve3<T>, SectionError> {
        let u_major = tilted_section_major(n, a1.cross(n));
        let major =
            crate::intersect::section_size(r.get() / c, "bisector ellipse's major semi-axis")?;
        Ok(Curve3::ellipse(p, n, major, r, u_major)?)
    };
    Ok([mk(n1, sin_half)?, mk(n2, cos_half)?])
}

/// **The bisector pose's nodes as the value lists them** ([`SectionNode`]),
/// each where the region holds it (a node decided outside it is not
/// listed, and an arc's end there is `None`), and the four arcs' node
/// ends in [`cylinder_cylinder`]'s order: `e₁` over `(−π/2, π/2)` and
/// `(π/2, 3π/2)`, then `e₂` likewise.
///
/// All of it is closed form, read off the walls' relative second
/// fundamental form at a node. The node `i` is the pose's `p ∓ r·ν̂`
/// ([`CylinderCylinderPose::nodes`]), `ν̂` the unit
/// `a₁ × a₂`, and the walls' outward radials there are both `n̂ = ∓ν̂`,
/// their common normal. On the tangent plane, spanned by the axes,
/// `IIₖ(v) = (|v|² − (v·aₖ)²)/r`, so `Q(v) = ((v·a₂)² − (v·a₁)²)/r`:
/// its null lines are along `a₁ + a₂` and `a₁ − a₂`, the ellipses'
/// tangents there, and the first wall stands on `n̂`'s side of the second
/// (`Q < 0`, it curves away less) in the sectors about `±a₁`.
///
/// Each ellipse's `u_ref` is that line, exactly: `e₁`'s
/// `tilted_section_major(n₁, a₁ × n₁) = ν̂ × n₁ … = −n₂` and `e₂`'s
/// `−n₁`, `(n₁, n₂, ν̂)` right-handed since `(a₁ − a₂) × (a₁ + a₂) =
/// 2·a₁ × a₂`. With `v_ref = n × u_ref`, `e₁(π/2) = p − r·ν̂` and
/// `e₂(−π/2) = p − r·ν̂`: node 0. So the arc over `(−π/2, π/2)` of
/// either leaves both its nodes along `+u_ref`, the other along
/// `−u_ref`. The lines are `[u₁, u₂]` at node 0 and `[u₁, −u₂]` at node 1,
/// `u₁ × u₂ = n₂ × n₁ = −ν̂` turning counterclockwise about each node's
/// `n̂`; the first sector, from `u₁` to `±u₂`, holds `−a₁` at node 0 and
/// `−a₂` at node 1.
///
/// **With an elliptic wall** the nodes are `p ∓ N` and the lines the sweeps'
/// ([`Conjugates`]). There `Q` is `L₁² − L₂²` on the tangent plane, by a
/// positive factor, and the lines are where `L₁ = ∓L₂`: the round pair's
/// picture by the linear map that takes its `(L₁, L₂)` to these, which keeps
/// the plane's sense (each `vᵢ` keeps its side, `qᵢ > 0`), so the turns, the
/// sectors and the arc ends below are the same ones.
fn bisector_nodes<T: Decide>(
    pose: &CylinderCylinderPose<T>,
    normal: Vec3<T>,
    [u1, u2]: [Vec3<T>; 2],
    against: &dyn Fn(Occupant<T>) -> RegionPlacement,
    band: Band,
) -> (Vec<SectionNode<T>>, [NodeEnds; 4]) {
    let points = pose.nodes();
    let mut nodes = Vec::new();
    let mut index = [None, None];
    for (i, side) in [(0, T::one()), (1, -T::one())] {
        let n_hat = normal * (T::zero() - side);
        let point = points[i];
        if against(Occupant::point(point)) == RegionPlacement::Outside {
            continue;
        }
        // At a node the section lists each wall reaches its half-width
        // along `n̂` to within the band, which is where its outward normal is
        // `n̂`: the walls agree on the normal the node carries. A node the
        // region does not hold is read nowhere, and where the axes meet at a
        // hair's angle it stands far past the region, its coordinates
        // rounding by more than the band.
        debug_assert!(
            pose.lines.iter().zip(pose.sections).all(|(line, section)| {
                let off = line.offset(point);
                let off = match section.round() {
                    Some(r) => (off - n_hat * r.get().abs()).norm(),
                    None => (off.dot(n_hat) - section.along(normal).half).abs(),
                };
                off.point_value().is_none_or(|d| d <= band.escalate())
            }),
            "both walls' outward normals at a bisector node are its common normal"
        );
        index[i] = Some(nodes.len());
        nodes.push(SectionNode {
            point,
            normal: n_hat,
            lines: [u1, if i == 0 { u2 } else { -u2 }],
            above: Some(if i == 0 {
                PairSide::First
            } else {
                PairSide::Second
            }),
        });
    }
    let end = |i: usize, line, sense| index[i].map(|node| NodeEnd { node, line, sense });
    let (along, against_) = (RaySense::Along, RaySense::Against);
    let (first, second) = (NodeLine::First, NodeLine::Second);
    let ends = [
        // `e₁` over `(−π/2, π/2)`, from node 1 to node 0, along `+u₁`.
        NodeEnds {
            start: end(1, first, along),
            end: end(0, first, along),
        },
        // `e₁` over `(π/2, 3π/2)`, from node 0 to node 1, along `−u₁`.
        NodeEnds {
            start: end(0, first, against_),
            end: end(1, first, against_),
        },
        // `e₂` over `(−π/2, π/2)`, from node 0 to node 1, along `+u₂`.
        NodeEnds {
            start: end(0, second, along),
            end: end(1, second, against_),
        },
        // `e₂` over `(π/2, 3π/2)`, from node 1 to node 0, along `−u₂`.
        NodeEnds {
            start: end(1, second, along),
            end: end(0, second, against_),
        },
    ];
    (nodes, ends)
}

/// **The rulings of parallel walls**, in closed form: the chord of the
/// two cross-section circles, `x` along `û` from the first axis's foot
/// and `±h` across, `x = (d² + r₁² − r₂²)/(2d)` and `h² = r₁² − x²`, `d`
/// the axes' distance square to them. At a tangency the two coincide.
pub(crate) fn parallel_rulings<T: Real>(
    foot: Point3<T>,
    across: Vec3<T>,
    axis: Vec3<T>,
    [r1, r2]: [T; 2],
) -> [Point3<T>; 2] {
    let (at, u, x) = radical_foot(foot, across, [r1, r2]);
    let h = (r1.powi(2) - x.powi(2)).max(T::zero()).sqrt();
    let side = axis.cross(u);
    [at + side * h, at - side * h]
}

/// **The parallel pose's radical plane**: its point `x` along `û` from
/// the first axis's foot, `û`, and `x` ([`parallel_rulings`]).
fn radical_foot<T: Real>(
    foot: Point3<T>,
    across: Vec3<T>,
    [r1, r2]: [T; 2],
) -> (Point3<T>, Vec3<T>, T) {
    let (u, d) = across.direction_and_length();
    let x = (d.powi(2) + r1.powi(2) - r2.powi(2)) / (d * T::from_f64(2.0));
    (foot + u * x, u, x)
}

/// **The cylinder pair's section over its decided pose** (module docs),
/// listed over the domain ([`placement`]): a closed form clear of the
/// region is not listed, nor is its tangency among the verdicts
/// ([`PairSection::decided`]), and one the region cuts is carried whole, its
/// carrier exact past the region, flagged cut; the crossing loops are
/// none where the region is clear of the pair's ball, and otherwise
/// counted and cut by the region in the ruling sweep ([`ruling`]): each
/// a loop the region holds or an arc between two cut ends, witnessed,
/// carried by the march.
///
/// # Errors
///
/// [`SectionError::Carrier`] where a bisector ellipse refuses;
/// [`SectionError::Escalated`] where the sweep escalates, and
/// [`SectionError::Unaccounted`] where its readings disagree.
pub(super) fn cylinder_cylinder<T: Decide>(
    pose: CylinderCylinderPose<T>,
    band: Band,
) -> Result<PairSection<T>, SectionError> {
    let axis = pose.lines[0].dir;
    let mut decided = Vec::new();
    let component = SectionComponent::closed_form;
    let cut = ComponentShape::Open {
        ends: ComponentEnds::cut(),
    };
    // A closed form's own ball against the region; inside throughout
    // where the region holds the pair's ball.
    let against = |occupant: Occupant<T>| match pose.placed {
        RegionPlacement::Inside => RegionPlacement::Inside,
        RegionPlacement::Outside | RegionPlacement::Straddles => {
            placement(occupant, pose.domain, band)
        }
    };
    // A ruling through `p`, cut to the region, where it reaches it.
    let ruling = |p: Point3<T>, parallel: MarginDiag| {
        let line = geom::Line {
            origin: p,
            dir: axis,
        };
        region_span(pose.domain, line, band).map(|span| {
            let line = resting_on(&Curve3::Line(line), parallel);
            let witness = line.eval(geom::mid_param(span.0, span.1));
            (line, span, witness)
        })
    };
    let mut set_winds = [false, false];
    let mut nodes = Vec::new();
    let along = |p: Point3<T>, parallel: MarginDiag| {
        ruling(p, parallel).map(|(curve, span, witness)| {
            component(
                cut,
                [false, false],
                Some(witness),
                ClassCarrier::Span { curve, span },
            )
        })
    };
    let touching = |p: Point3<T>, parallel: MarginDiag| {
        ruling(p, parallel).map(|(_, _, witness)| {
            component(
                cut,
                [false, false],
                Some(witness),
                ClassCarrier::Unminted(super::NoCarrier::Tangent),
            )
        })
    };
    let components = match pose.stance {
        CcStance::Abreast { parallel, .. } => {
            let crossed = pose
                .rulings
                .iter()
                .filter_map(|&p| along(p, parallel.margin));
            let touched = pose
                .touching
                .iter()
                .filter_map(|&p| touching(p, parallel.margin));
            Components::Counted(crossed.chain(touched).collect())
        }
        CcStance::Parallel { .. } => Components::Counted(match pose.parallel_section() {
            Some((ParallelSection::Rulings(points), parallel)) => points
                .into_iter()
                .filter_map(|p| along(p, parallel))
                .collect(),
            Some((ParallelSection::Tangent(p), parallel)) => {
                touching(p, parallel).into_iter().collect()
            }
            Some((ParallelSection::Empty, _)) | None => Vec::new(),
        }),
        CcStance::Crossing {
            foot,
            normal,
            gap,
            strips,
            reach,
            nest,
            node,
            thinner,
            ..
        } => match (reach.sign, nest.map(|n| n.sign)) {
            (Sign::Positive, _) => Components::Counted(Vec::new()),
            (Sign::Zero, _) => {
                let at = pose.touch(foot, normal, gap, strips);
                Components::Counted(match against(Occupant::point(at)) {
                    RegionPlacement::Outside => Vec::new(),
                    RegionPlacement::Inside | RegionPlacement::Straddles => vec![component(
                        ComponentShape::Point,
                        [false, false],
                        Some(at),
                        ClassCarrier::Unminted(super::NoCarrier::Tangent),
                    )],
                })
            }
            (Sign::Negative, Some(Sign::Zero)) => match node {
                Some(CcNode::Bisector { radii, meet }) => {
                    let sizes = match pose.sizes() {
                        Some(_) => Coincident::CylinderRadii,
                        None => Coincident::CylinderWidths,
                    };
                    for (c, margin) in [(sizes, radii), (Coincident::CylinderAxesMeet, meet)] {
                        decided.push(ZeroVerdict {
                            decision: SectionDecision::Coincidence(c),
                            margin,
                        });
                    }
                    let NodeSection {
                        curves: [e1, e2],
                        spans: [near, far],
                        leaving,
                    } = pose
                        .node_section(band)?
                        .unwrap_or_else(|| unreachable!("the stance is the bisector pose"));
                    let (bisector, ends) = bisector_nodes(&pose, normal, leaving, &against, band);
                    nodes = bisector;
                    let arcs = [(&e1, near), (&e1, far), (&e2, near), (&e2, far)];
                    let mut listed = Vec::new();
                    for ((curve, span), at) in arcs.into_iter().zip(ends) {
                        let placed = against(Occupant::ball(closed_form_ball(curve)));
                        if placed == RegionPlacement::Outside {
                            continue;
                        }
                        listed.push(component(
                            ComponentShape::Open {
                                ends: ComponentEnds {
                                    // An end at a node the region does not
                                    // hold runs past the region, so its
                                    // ellipse straddles it: the node,
                                    // decided outside, is a point of it.
                                    cut: placed == RegionPlacement::Straddles,
                                    nodes: at,
                                    ..ComponentEnds::default()
                                },
                            },
                            // The winding is the node-joined set's.
                            [false, false],
                            Some(curve.eval(geom::mid_param(span.0, span.1))),
                            ClassCarrier::Span {
                                curve: curve.clone(),
                                span,
                            },
                        ));
                    }
                    // The two ellipses joined at their nodes, each a plane
                    // section round both axes.
                    set_winds = [true, true];
                    Components::Counted(listed)
                }
                Some(CcNode::Pinch) | None => Components::Counted(match pose.placed {
                    RegionPlacement::Outside => Vec::new(),
                    // The pinch's node is not listed while its lobes
                    // mint no carrier.
                    placed @ (RegionPlacement::Inside | RegionPlacement::Straddles) => (0..2)
                        .map(|_| {
                            component(
                                ComponentShape::Open {
                                    ends: ComponentEnds {
                                        cut: placed == RegionPlacement::Straddles,
                                        ..ComponentEnds::default()
                                    },
                                },
                                [false, false],
                                None,
                                ClassCarrier::Unminted(super::NoCarrier::Pinch),
                            )
                        })
                        .collect(),
                }),
            },
            // One loop or two: the ruling sweep counts them and cuts them
            // by the region, the ball the march ends at.
            _ => Components::Counted(match pose.placed {
                RegionPlacement::Outside => Vec::new(),
                RegionPlacement::Inside | RegionPlacement::Straddles => {
                    let ruled = pose.ruled().unwrap_or_else(|| {
                        unreachable!("a crossing stance's pose reads its ruled side")
                    });
                    let swept = ruling::sweep(&ruled.projected(), pose.domain.projected(), band)?;
                    debug_assert_eq!(
                        swept.loops,
                        if nest.map(|n| n.sign) == Some(Sign::Positive) {
                            1
                        } else {
                            2
                        },
                        "the ruling sweep's arcs of a positive discriminant are the loops the \
                         pose's nest margin counts: one arc bounded by two branch points where \
                         the walls cross in one loop, the whole turn where the thinner passes \
                         through the fatter"
                    );
                    let encircling = match thinner {
                        Some(Sign::Negative) => [true, false],
                        _ => [false, true],
                    };
                    swept
                        .components
                        .into_iter()
                        .map(|c| SectionComponent {
                            cut_ends: c.cut_ends(),
                            ..SectionComponent::witnessed(
                                match c.cut_ends() {
                                    Some(_) => cut,
                                    None => ComponentShape::Loop,
                                },
                                if c.encircles {
                                    encircling
                                } else {
                                    [false, false]
                                },
                                Some(c.witness),
                                ClassCarrier::General,
                            )
                        })
                        .collect()
                }
            }),
        },
    };
    // A tangency stands among the verdicts only where the region reaches
    // its locus, which the listing holds wherever it does: the tangent
    // ruling, the outer touch, the pinch's lobes (its node on the pair's
    // ball), and the bisector's nodes. Past the region the pair cannot
    // meet inside it.
    let listed = match pose.stance {
        CcStance::Crossing {
            node: Some(CcNode::Bisector { .. }),
            ..
        } => !nodes.is_empty(),
        CcStance::Parallel { .. } | CcStance::Abreast { .. } | CcStance::Crossing { .. } => {
            !matches!(&components, Components::Counted(listed) if listed.is_empty())
        }
    };
    decided.extend(super::where_reached(pose.tangency(), listed));
    let node_sets = match &components {
        Components::Counted(listed) => node_joined(listed, nodes.len(), set_winds),
        Components::Marched | Components::Reaching(_) => Vec::new(),
    };
    Ok(PairSection {
        lever: pose.lever(),
        nodes,
        node_sets,
        joints: Vec::new(),
        pose: PairPose::CylinderCylinder(pose),
        decided,
        components,
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::*;

    /// **Two walls a small angle apart are nested or not by their stored
    /// numbers.** Their axes' sine is about 1e-7, and in exact arithmetic
    /// their gap passes the radii's difference by 31ε. Red where the common
    /// normal is the plain cross product's, tilted by a roundoff over the
    /// sine: the walls then read nested by 236ε.
    #[test]
    fn a_nest_at_a_small_sine_is_read_on_its_side() {
        let lean = 1e-7;
        let wall = |[x, y, z]: [f64; 3], axis: Vec3<f64>, radius| Surface::Cylinder {
            frame: geom::Frame::new(Point3::new(x, y, z), axis, axis.orthonormal_basis().0),
            radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
        };
        let a = wall([97.0, -200.0, -298.0], Vec3::new(-4.0, -5.0, 1.0), 3.0);
        let b = wall(
            [117.0, -111.0, 247.0],
            Vec3::new(-4.0 - 3.0 * lean, -5.0 - 4.0 * lean, 1.0),
            73.209_582,
        );
        let reach = Reach::Ball(ExtentBall::fixture(Point3::origin(), 600.0));
        let band = Band::new(1e-9, 1e-8).unwrap();
        for (x, y) in [(&a, &b), (&b, &a)] {
            let pose = CylinderCylinderPose::decide(x, y, &reach, band)
                .unwrap()
                .unwrap();
            let line = |of: usize| {
                let (o, d) = (pose.lines[of].origin, pose.lines[of].dir.get());
                ([o.x, o.y, o.z], [d.x, d.y, d.z])
            };
            let [(lo, hi), ..] = geom_core::test_support::exact_pass(line(0), line(1), 0.0);
            let past = lo.abs().min(hi.abs()) - (73.209_582 - 3.0);
            assert!(past > 2.0 * band.escalate(), "{past:e}");
            let CcStance::Crossing { nest, .. } = pose.stance() else {
                panic!("crossing axes");
            };
            let nest = nest.unwrap();
            assert_eq!(nest.sign, Sign::Positive, "{:?}", nest.margin);
        }
    }

    /// **A point stands against a region as a ball of no radius does**:
    /// inside the unit ball at half its radius, outside at twice, and
    /// neither on its boundary. Red against a point read with a radius of
    /// its own (the half-radius point then straddles at any radius of a
    /// half or more), and against the two definite arms exchanged.
    #[test]
    fn a_point_is_placed_against_the_region_by_its_distance_alone() {
        let band = Band::linear(geom_core::Tol::witness()).unwrap();
        let frame = geom::Frame::new(
            Point3::new(1.0, 2.0, 3.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let region = ExtentBall::of_cover(&geom::cover::Cover::sphere(&frame, 1.0).unwrap());
        let at = |x: f64| Point3::new(1.0 + x, 2.0, 3.0);
        for (x, want) in [
            (0.5, RegionPlacement::Inside),
            (2.0, RegionPlacement::Outside),
            (1.0, RegionPlacement::Straddles),
        ] {
            assert_eq!(
                placement(Occupant::point(at(x)), region, band),
                want,
                "at {x}"
            );
        }
    }
}
