//! **How far two faces both run off a shared locus**
//! (`crates/topo/README.md`, tier 3′): the arm a face–face touch's
//! second order is levered at.
//!
//! Two faces tangent along a line, or round a coaxial circle, part where
//! they run beside each other off the locus. On each side of it, the
//! lesser of the two faces' runs across it, in the plane they share
//! there, is how far both run that way, and the arm is the greater of the
//! two sides ([`shared_run()`]).
//!
//! A face's run on a side is its **first exit**: how far its own sheet
//! runs from the locus, square to it in the chart, before it crosses its
//! boundary, up to the quarter turn past which a curved sheet turns back
//! ([`FaceRun`]). It is read as an enclosure `[lo, hi]` over the whole
//! locus, since a face's boundary may stand nearer the locus at one
//! point of it than at another. A plane's support along the direction
//! across the locus, its distance range from a coaxial circle's axis, and
//! a cylinder's axial support round a coaxial circle are exact, and their
//! enclosure is a point. A curved sheet's is read from its boundary's
//! boxes in its chart ([`FaceRun::of_chart`]), padded by its chord slack.
//! A face the reading does not measure is [`SharedRun::Unread`]: no wider
//! extent stands in for the run.
//!
//! The run is a margin like any other ([`SagittaArm`]), decided at both
//! ends of the enclosure: Zero at both, read about each face's own stated
//! allowance, is two faces that meet only on the locus, with no second
//! order to read; in the sliver band at both is [`SharedRun::InBand`];
//! definite at both levers the sagitta at each end, and the table answers
//! only where the two agree. Ends that decide apart are
//! [`SharedRun::Straddles`].
//!
//! Two words are kept apart here. A curve's **inner bound** is where it
//! provably stands (between its ends along the locus), and its **outer
//! bound** is where it may stand (its box). A number's bracket has a
//! **low end** and a **high end**, and is read at its **inward ends** (the
//! narrower interval it surely holds) or its **outward ends** (the wider
//! one it may reach).
//!
//! Every test that grants cover, or skips or removes a boundary, reads
//! the bound that proves its claim about the curve. A claim that the
//! curve stands only within some place (wholly on a side, off the
//! locus's runs, within the slack of the locus, at an end) reads its
//! outer bound, the box, which holds the curve. A claim that it stands
//! over some place (a stretch it covers, a seam it is the whole of) reads
//! its inner bound, between its ends. A test that can only refuse or
//! widen may read either ([`FaceRun::of_chart`]).

use geom::Line;
use geom::cover::{Around, Core, Cover};
use geom_core::k_stats::decide_reported;
use geom_core::{Band, Decide, Indeterminate, Lever, Margin, Point3, Real, Sign, Vec3};

/// The predicate the run is decided on, as its refusal names it.
pub const SHARED_RUN: &str = "contact_tangent_shared_run";

/// **The arm a face–face touch's second order is levered at**, minted
/// only by [`shared_run()`]: the faces run beside each other a definite
/// length off the locus at both ends of its enclosure, or they meet only
/// on it. A zero-length arm is not a value of this type.
#[derive(Clone, Copy, Debug)]
pub struct SagittaArm<T: Real>(Beside<T>);

#[derive(Clone, Copy, Debug)]
enum Beside<T: Real> {
    /// The faces both run off the locus at least `near` and at most
    /// `far`, both definite.
    Run { near: Lever<T>, far: Lever<T> },
    /// The faces meet only on the locus: their run is Zero.
    LocusOnly,
}

impl<T: Real> SagittaArm<T> {
    /// The ends of the run the second order is levered at, the nearer
    /// first; `None` where the faces meet only on the locus, so there is
    /// no second order to read. Where the faces' runs are exact, the two
    /// are one length.
    #[must_use]
    pub fn beside(self) -> Option<(Lever<T>, Lever<T>)> {
        match self.0 {
            Beside::Run { near, far } => Some((near, far)),
            Beside::LocusOnly => None,
        }
    }
}

/// **What [`shared_run()`] read.**
#[derive(Clone, Copy, Debug)]
pub enum SharedRun<T: Real> {
    /// The run, decided alike at both ends of its enclosure.
    Arm(SagittaArm<T>),
    /// The run is in the band at both ends: the two faces run beside each
    /// other a sliver off the locus.
    InBand(Indeterminate),
    /// The run's two ends decide apart (Zero at one, in band or definite
    /// at the other): the faces' boundaries stand nearer the locus at one
    /// point of it than the second order can be read at.
    Straddles,
    /// The run cannot be read across the locus.
    Unread(RunUnread),
}

/// **Why a face's run off a locus does not read** ([`SharedRun::Unread`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunUnread {
    /// The locus is neither a line nor a coaxial circle.
    Locus,
    /// A face of the pair has no surface to read its run off.
    NoSurface,
    /// A face's surface has no frame to read its window or row in.
    NoFrame,
    /// A face's axis (a cylinder's ruling, a surface of revolution's
    /// axis, a plane's normal) is not decided along the locus's.
    AxisOff,
    /// A face's boundary does not box in its chart: a step with no chart
    /// image, or a face with no step.
    Boundary,
    /// Where the two faces' boundaries cross a tangent line is left unread
    /// on a run of it, so the locus's ends are unknown.
    Crossings,
    /// A chart's allowance exceeds what its radius bounds.
    Allowance,
    /// A face that is neither a plane, a cylinder along the locus nor a
    /// torus or sphere about it.
    Kind,
}

impl RunUnread {
    /// Why, as a clause.
    #[must_use]
    pub const fn what(self) -> &'static str {
        match self {
            Self::Locus => "the locus is neither a line nor a coaxial circle",
            Self::NoSurface => "a face of the pair has no surface to read its run off",
            Self::NoFrame => "a face's surface has no frame to read its window or row in",
            Self::AxisOff => "a face's axis is not decided along the locus's",
            Self::Boundary => "a face's boundary does not box in its chart",
            Self::Crossings => "where the faces' boundaries cross the tangent line is left unread",
            Self::Allowance => "a chart's allowance exceeds what its radius bounds",
            Self::Kind => {
                "a face that is neither a plane, a cylinder along the locus nor a torus or \
                 sphere about it reads no run off the locus"
            }
        }
    }
}

impl<T: Real> SharedRun<T> {
    /// **Two faces whose interiors share no run of a tangent line**: they
    /// meet along no length of it, so there is no second order to read,
    /// as for a run that is Zero.
    #[must_use]
    pub fn on_no_run() -> Self {
        Self::Arm(SagittaArm(Beside::LocusOnly))
    }
}

/// **The direction across a locus** the two faces' runs are read along:
/// in the plane the faces share there, square to the locus.
#[derive(Clone, Copy, Debug)]
pub struct RunLocus<T: Real> {
    across: Vec3<T>,
}

impl<T: Real> RunLocus<T> {
    /// Across a tangent line, `dir × normal`, normalized. A normal along
    /// the line leaves it no length, and every run reads poison, which
    /// refuses in band.
    #[must_use]
    pub fn line(line: Line<T>, normal: Vec3<T>) -> Self {
        Self {
            across: line.dir.get().cross(normal).normalize(),
        }
    }

    /// Across a coaxial circle at `at`, a point of it: the meridian, the
    /// direction in the tangent plane square to the circle.
    #[must_use]
    pub fn circle(core: Core<T>, at: Point3<T>, normal: Vec3<T>) -> Self {
        let axis = core.axis.dir.get().normalize();
        let offset = at - core.axis.origin;
        let radial = (offset - axis * offset.dot(axis)).normalize();
        Self {
            across: normal.cross(axis.cross(radial)).normalize(),
        }
    }
}

/// **How far one face runs off a locus**, toward `toward` and away from
/// it: on each side an enclosure `(lo, hi)` of its first exit over the
/// locus, and the allowance its reading states (`pad`). Minted only by
/// its readings, each of which states its own pad.
#[derive(Clone, Copy, Debug)]
pub struct FaceRun<T: Real> {
    toward: Vec3<T>,
    runs: ((T, T), (T, T)),
    pad: T,
}

impl<T: Real> FaceRun<T> {
    /// The face's enclosure toward `toward`, then away from it: each
    /// `(lo, hi)` in metres.
    #[must_use]
    pub fn runs(&self) -> ((T, T), (T, T)) {
        self.runs
    }
}

impl<T: Decide> FaceRun<T> {
    /// A face's support either way along `dir` from `base`, the locus's
    /// coordinate along it: a plane's run across a line it holds, or a
    /// cylinder's along the axis from a coaxial circle. Exact, so its
    /// enclosure is a point and it states no allowance.
    #[must_use]
    pub fn of_support(cover: &Cover<T>, dir: Vec3<T>, base: T) -> Self {
        let (with, against) = (cover.support(dir) - base, cover.support(-dir) + base);
        Self {
            toward: dir,
            runs: ((with, with), (against, against)),
            pad: T::zero(),
        }
    }

    /// A plane face's distance range from a coaxial circle's axis, out
    /// past the circle's radius (toward `radial`, the circle's outward
    /// direction at the point read) and in below it. Exact on a plane
    /// face, so its enclosure is a point and it states no allowance.
    #[must_use]
    pub fn of_radial_row(cover: &Cover<T>, core: Core<T>, radial: Vec3<T>) -> Self {
        let r = core.radius.abs();
        let (near, far) = cover.range_about(&Around::Line(core.axis));
        let (out, inward) = (far - r, r - near);
        Self {
            toward: radial,
            runs: ((out, out), (inward, inward)),
            pad: T::zero(),
        }
    }

    /// **A curved face's first exit from a locus on a circle of its
    /// chart**, read off its boundary's boxes ([`ChartBoundary`]): the
    /// locus at `at` in the chart parameter across it, on a circle of
    /// `radius`, `toward` the chart's direction of increasing `at` there.
    /// On each side the run is an enclosure `(lo, hi)`, times `radius`, of
    /// the chart distance from the locus to the first boundary crossed,
    /// over the locus's runs ([`ChartBoundary::locus_runs`]) or, with none,
    /// where the face stands along it. The rules:
    ///
    /// - The quarter turn caps both ends: the circle across the locus turns
    ///   back there, and a sphere reaches its pole.
    /// - **Each test reads the bound that proves its claim** (the module's
    ///   rule): cover over a stretch is granted only on an inner bound, and
    ///   `lo` reads only outer ones (`SideRead`). Each box, step or piece alike, is an outer
    ///   bound of its curve, read at every copy round the turn within the
    ///   quarter turn of the locus, the nearest always (`copies_within`,
    ///   placed by `placed`, read by `Sides`).
    /// - `lo` is the nearest any box on the side stands, Zero where a step's
    ///   box reaches the locus. A step reaching it only at a run's end is
    ///   read away from that end, on its pieces (`crossing`).
    /// - A stretch along the locus is covered on a side only where a box
    ///   lying wholly on that side (its box, an outer bound) stands over it
    ///   (the curve between its two ends, an inner bound). A step whose box
    ///   reaches the locus, or whose side is undecided, covers neither side;
    ///   its pieces lying wholly on a side cover the stretches between their
    ///   own ends. A step that turns back along the locus covers less than
    ///   it reaches, and its side reads the cap there.
    /// - `hi` is the farthest any covering box reaches where the side's
    ///   covers stand over the whole locus, and the quarter turn wherever
    ///   they do not: each covered place's first exit is at most the far
    ///   edge of a box over it, so `hi` bounds it.
    /// - A step on the locus is no exit. The face lies to its left under
    ///   its sense; between its ends the other side is a boundary at Zero,
    ///   and a side such steps leave off along the whole locus reads Zero at
    ///   both ends. Where its travel is undecided, it is Zero to `lo` on
    ///   both sides and covers neither.
    /// - A seam's two sides (`seam_sides`), a step standing wholly off the
    ///   locus's runs along it, and a step that is a point along the locus
    ///   at an end of the boundary, bound no run. A pair that may be a
    ///   seam's sides but is not matched bounds `lo` and covers nothing.
    /// - A face its boundary bounds, with the locus outside its hull, runs
    ///   nowhere beside it.
    ///
    /// Boxes are the stored images', and their chord slack ([`chord_slack`])
    /// at the band's zero width, in metres, is the run's allowance: a box is
    /// placed on a side only past it, and [`shared_run()`] moves each end
    /// out by it before levering the sagitta.
    ///
    /// # Errors
    ///
    /// [`SharedRun::Unread`] where the allowance exceeds what the radius
    /// bounds, or the boundary holds no step.
    pub fn of_chart(
        toward: Vec3<T>,
        boundary: &ChartBoundary<T>,
        (at, radius): (T, T),
        band: Band,
    ) -> Result<Self, SharedRun<T>> {
        // cover-reader: namesake — the token is geom_brep's own chord_slack, the window widening's one spelling, which topo's cover door of that name wraps; this reads no cover of topo's
        let slack = chord_slack(band.zero_width().at::<T>(), radius)
            .ok_or(SharedRun::Unread(RunUnread::Allowance))?;
        let quarter = T::pi() * T::from_f64(0.5);
        let steps = || boundary.loops.iter().flatten();
        let mut along_hull: Option<(T, T)> = None;
        for step in steps() {
            along_hull = Some(along_hull.map_or(step.along, |(lo, hi)| {
                (lo.min(step.along.0), hi.max(step.along.1))
            }));
        }
        let Some((a_lo, a_hi)) = along_hull else {
            return Err(SharedRun::Unread(RunUnread::Boundary));
        };
        let tol = boundary.along_tol;
        // A step along the locus a point at an end of the boundary's hull
        // along it: at an end of the locus. A skip, read on the box, an
        // outer bound: a box within the allowance of the hull's end holds a
        // curve there, off every run the allowance shrinks the domain by.
        let at_an_end = |s: &ChartStep<T>| {
            (tol - (s.along.1 - s.along.0)).structure_positive()
                && ((a_lo + tol - s.along.1).structure_positive()
                    || (s.along.0 - (a_hi - tol)).structure_positive())
        };
        // Where the run is read: the locus's runs, or, with none read,
        // where the face stands along it.
        let domains: Vec<Option<(T, T)>> = if boundary.locus_runs.is_empty() {
            vec![match boundary.along {
                AlongDomain::Hull => Some((a_lo + tol, a_hi - tol)),
                AlongDomain::Turn => None,
            }]
        } else {
            boundary
                .locus_runs
                .iter()
                .map(|&(r0, r1)| Some((r0.min(r1) + tol, r0.max(r1) - tol)))
                .collect()
        };
        // A step whose box stands along the locus wholly off its runs
        // bounds no ray square to the locus from them: the run's first
        // exit never reads it. A skip, read on the box, an outer bound: a
        // box off the runs holds a curve off them. The runs' parameter
        // does not wrap (`ChartBoundary::locus_runs`), so off is off.
        debug_assert!(
            boundary.locus_runs.is_empty() || boundary.along == AlongDomain::Hull,
            "a locus with runs is read along a parameter that does not wrap"
        );
        let off_the_runs = |s: &ChartStep<T>| {
            !boundary.locus_runs.is_empty()
                && boundary.locus_runs.iter().all(|&(r0, r1)| {
                    (s.along.0 - (r0.max(r1) + tol)).structure_positive()
                        || ((r0.min(r1) - tol) - s.along.1).structure_positive()
                })
        };
        let seams = seam_sides(boundary, slack, |s| !off_the_runs(s));
        let covers_all =
            |stretches: &[(T, T)]| domains.iter().all(|&domain| covers(stretches, domain));
        let mut sides = Sides::default();
        // The face's boundary's hull across the locus, from `at`, and
        // whether some box wraps the whole turn, which holds `at`.
        let mut across_hull: Option<(T, T)> = None;
        let mut hull_wraps = false;
        let unplaced = || SharedRun::Unread(RunUnread::Boundary);
        let turn_width =
            |s: &ChartStep<T>| (s.across.1 - s.across.0 - T::tau()).structure_positive();
        for (i, lp) in boundary.loops.iter().enumerate() {
            for (j, step) in lp.iter().enumerate() {
                let far_off = off_the_runs(step);
                if far_off && boundary.across_periodic && turn_width(step) {
                    hull_wraps = true;
                    continue;
                }
                let copies = copies_within(step.across, at, boundary.across_periodic, quarter)
                    .ok_or_else(unplaced)?;
                for &shift in &copies {
                    let (x0, x1) = placed(step.across, shift, at);
                    across_hull = Some(
                        across_hull.map_or((x0, x1), |(lo, hi): (T, T)| (lo.min(x0), hi.max(x1))),
                    );
                }
                if far_off || at_an_end(step) || seams.matched.contains(&(i, j)) {
                    continue;
                }
                if seams.unmatched.contains(&(i, j)) {
                    // A pair that may be a seam's two sides, unmatched:
                    // it may be no boundary, so it grants no cover, and
                    // where it stands still bounds `lo`.
                    for &shift in &copies {
                        sides.near_only(placed(step.across, shift, at), slack);
                    }
                    continue;
                }
                let nearest = placed(step.across, copies[0], at);
                if (nearest.0 + slack).structure_positive()
                    && (slack - nearest.1).structure_positive()
                {
                    // The face lies left of the step's travel: whether that
                    // is the plus side, `None` where the travel is
                    // undecided.
                    let travel = step.travel();
                    let holds_plus = (travel.structure_positive()
                        || (T::zero() - travel).structure_positive())
                    .then(|| travel.structure_positive() == boundary.left_is_plus);
                    sides.on_locus(holds_plus, step.ends);
                    continue;
                }
                let mut straddles = false;
                for &shift in &copies {
                    straddles |= sides.enter(placed(step.across, shift, at), step.ends, slack);
                }
                if straddles {
                    crossing(step, (at, slack, quarter), boundary, &mut sides)
                        .ok_or_else(unplaced)?;
                }
            }
        }
        // A face its boundary bounds lies within its boundary's hull: a
        // locus outside it is off the face, which runs nowhere beside it.
        // A grant, read on the boxes, outer bounds: their hull holds the
        // boundary's, so a locus outside it is outside the face.
        if let (AlongDomain::Hull, Some((lo, hi)), false) =
            (boundary.along, across_hull, hull_wraps)
            && ((lo - slack).structure_positive() || (T::zero() - hi - slack).structure_positive())
        {
            return Ok(Self {
                toward,
                runs: ((T::zero(), T::zero()), (T::zero(), T::zero())),
                pad: radius * slack,
            });
        }
        let read = |side: SideRead<T>| -> (T, T) {
            if !side.off.is_empty() && covers_all(&side.off) {
                return (T::zero(), T::zero());
            }
            let lo = side.lo.map_or(quarter, |lo| lo.min(quarter)).max(T::zero());
            // The one way an uncovered stretch reads the cap. Where the
            // side is covered, every cover entered its near edge to `lo`
            // and its far edge to `hi`, so `hi` stands at or past `lo`.
            let hi = match side.hi {
                Some(hi) if covers_all(&side.along) => hi.min(quarter),
                _ => quarter,
            };
            (radius * lo, radius * hi)
        };
        Ok(Self {
            toward,
            runs: (read(sides.plus), read(sides.minus)),
            pad: radius * slack,
        })
    }
}

/// **One boundary step of a face, boxed in its chart**
/// (`Pcurve::chart_box`, conservative), as [`FaceRun::of_chart`] reads
/// it: its box in the chart parameter across the locus and in the one
/// along it, its two ends' places along it in its loop's order, and its
/// pieces.
#[derive(Clone, Debug)]
pub struct ChartStep<T> {
    /// The box in the parameter across the locus: an outer bound.
    pub across: (T, T),
    /// The box in the parameter along it: an outer bound.
    pub along: (T, T),
    /// Where along the locus the step starts and ends, in its loop's
    /// order: the curve's own end points, so the step, a connected curve,
    /// stands over every place between them (an inner bound).
    pub ends: (T, T),
    /// The step's pieces, its span cut in equal parts: where along the
    /// locus the step crosses it. Empty where they are not read, and a
    /// step that reaches the locus then reads Zero there.
    pub pieces: Vec<ChartPiece<T>>,
    /// The edge the step is a use of, named by the boundary's reader: two
    /// steps naming one edge are its two uses on the face, its two sides.
    /// `None` where it is not named.
    pub edge: Option<usize>,
}

/// **A curve's two ends along the locus in its loop's order**: the
/// image's ends `(start, end)` over its span as stored, flipped where the
/// loop runs the image backward. The one way a [`ChartStep`]'s or a
/// [`ChartPiece`]'s ends are assembled.
#[must_use]
pub fn loop_ends<T>((start, end): (T, T), forward: bool) -> (T, T) {
    if forward { (start, end) } else { (end, start) }
}

impl<T: Real> ChartStep<T> {
    /// The travel along the locus, end less start in the loop's order.
    #[must_use]
    pub fn travel(&self) -> T {
        self.ends.1 - self.ends.0
    }
}

/// **One piece of a [`ChartStep`]**: its box across the locus and along
/// it, outer bounds, and its two ends' places along the locus, the
/// curve's own end points over its part of the span.
#[derive(Clone, Copy, Debug)]
pub struct ChartPiece<T> {
    /// The box in the parameter across the locus: an outer bound.
    pub across: (T, T),
    /// The box in the parameter along it: an outer bound.
    pub along: (T, T),
    /// Where along the locus the piece starts and ends.
    pub ends: (T, T),
}

/// **Where a face stands along the locus**, as its boundary's steps
/// bound it ([`ChartBoundary`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlongDomain {
    /// Within its boundary's hull along the locus: a face bounded in that
    /// parameter by its boundary, the bounded side of its loop.
    Hull,
    /// Anywhere round the turn: a face whose loops wind, or one that may
    /// be its loop's complement.
    Turn,
}

/// **A face's boundary in its chart**, for [`FaceRun::of_chart`]: its
/// loops' steps, a seam's two sides left out, since the sheet runs on
/// across a seam; whether the parameter across the locus is periodic;
/// where the face stands along the locus; the allowance along it, in
/// that parameter; and whether the face lies toward increasing `across`
/// on the left of a step that travels toward increasing `along`, under
/// its sense.
#[derive(Clone, Debug)]
pub struct ChartBoundary<T> {
    /// Each loop's steps.
    pub loops: Vec<Vec<ChartStep<T>>>,
    /// Whether the parameter across the locus is periodic.
    pub across_periodic: bool,
    /// Where the face stands along the locus.
    pub along: AlongDomain,
    /// The allowance along the locus, in its parameter.
    pub along_tol: T,
    /// Whether the face lies toward increasing `across` left of a step
    /// that travels toward increasing `along`.
    pub left_is_plus: bool,
    /// The locus's runs along it, in its parameter, each by its two ends:
    /// where the two faces' interiors share it, between their boundaries'
    /// crossings of it. Empty where it has no ends (a coaxial circle over
    /// its whole turn). Where it has runs, the parameter along the locus
    /// does not wrap (`along` is [`AlongDomain::Hull`]: a line's runs, read
    /// along a cylinder's axis), so a box off the runs along it is off them
    /// at every copy; [`FaceRun::of_chart`] asserts it in debug builds.
    pub locus_runs: Vec<(T, T)>,
}

/// One side's reading in [`FaceRun::of_chart`]. **Cover is granted only
/// by inner bounds, and `lo` reads only outer ones**:
///
/// - `lo` is the nearest any box on the side, or reaching it, stands: the
///   box is an outer bound, so nothing of the step stands nearer.
/// - A cover is a stretch along the locus (`along`) that a box lying
///   wholly on the side stands over, with the farthest any such box
///   reaches (`hi`). "Wholly on the side" reads the box, an outer bound;
///   "stands over" reads the curve's own ends' places along the locus, an
///   inner bound: a connected curve stands over every place between its
///   ends. So the ray from each covered place crosses the boundary by
///   the box's far edge, and where covers stand over the whole locus,
///   `hi` bounds the first exit there.
/// - `off` are the stretches, read the same inner way, where a step lying
///   on the locus leaves the face off the side.
#[derive(Clone, Debug)]
struct SideRead<T> {
    lo: Option<T>,
    hi: Option<T>,
    along: Vec<(T, T)>,
    off: Vec<(T, T)>,
}

impl<T> Default for SideRead<T> {
    fn default() -> Self {
        Self {
            lo: None,
            hi: None,
            along: Vec::new(),
            off: Vec::new(),
        }
    }
}

impl<T: Real> SideRead<T> {
    /// A box on the side, or reaching it, standing `x` from the locus.
    fn near(&mut self, x: T) {
        self.lo = Some(self.lo.map_or(x, |lo| lo.min(x)));
    }

    /// A box lying wholly on the side, reaching `x`, whose curve's ends
    /// stand at `ends` along the locus.
    fn far(&mut self, x: T, ends: (T, T)) {
        self.hi = Some(self.hi.map_or(x, |hi| hi.max(x)));
        self.along.push(stretch(ends));
    }
}

/// The stretch along the locus between a curve's two ends, the lesser
/// first: the places a connected curve between them stands over. The ends
/// are the image's evaluated end points, which may overreach the curve's
/// own by a rounding. That reaches only a gap narrower than a rounding,
/// far inside the allowance along the locus the run is read to, by which
/// its domain is already shrunk at its ends; at a vertex two steps share
/// there is no gap, the boundary being one curve through it.
fn stretch<T: Real>((a, b): (T, T)) -> (T, T) {
    (a.min(b), a.max(b))
}

/// **A box across the locus at one copy round the turn**, from `at`:
/// `across` shifted by `shift` whole turns, less `at`. The one placement
/// every box of [`FaceRun::of_chart`] is read through.
fn placed<T: Real>(across: (T, T), shift: T, at: T) -> (T, T) {
    (across.0 + shift - at, across.1 + shift - at)
}

/// Both sides' readings in [`FaceRun::of_chart`], and the one site that
/// says who covers what: a method per kind of box.
#[derive(Clone, Debug)]
struct Sides<T> {
    plus: SideRead<T>,
    minus: SideRead<T>,
}

impl<T> Default for Sides<T> {
    fn default() -> Self {
        Self {
            plus: SideRead::default(),
            minus: SideRead::default(),
        }
    }
}

impl<T: Decide> Sides<T> {
    /// **A step's or a piece's box, placed** (`x0, x1`, from [`placed`]),
    /// its curve's ends at `ends` along the locus. A box lying wholly on a
    /// side, past the slack, stands there from its near edge to its far,
    /// and covers the stretch between its ends. One reaching the locus is
    /// entered nowhere here and answers `true`, for its caller to read
    /// where it crosses.
    fn enter(&mut self, (x0, x1): (T, T), ends: (T, T), slack: T) -> bool {
        if (x0 - slack).structure_positive() {
            self.plus.near(x0);
            self.plus.far(x1, ends);
            false
        } else if (T::zero() - x1 - slack).structure_positive() {
            self.minus.near(T::zero() - x1);
            self.minus.far(T::zero() - x0, ends);
            false
        } else {
            true
        }
    }

    /// **A box that may be no boundary**, placed: where it stands bounds
    /// `lo` on each side it reaches, and it covers nothing.
    fn near_only(&mut self, (x0, x1): (T, T), slack: T) {
        if (x0 - slack).structure_positive() {
            self.plus.near(x0);
        } else if (T::zero() - x1 - slack).structure_positive() {
            self.minus.near(T::zero() - x1);
        } else {
            self.plus.near(T::zero());
            self.minus.near(T::zero());
        }
    }

    /// **A step lying on the locus**, its curve's ends at `ends` along
    /// it, holding the plus side (`Some(true)`), the minus side, or one
    /// undecided (`None`). The side it does not hold has its boundary
    /// there, at Zero, over the stretch between its ends, and the face is
    /// off that side there. One whose side is undecided stands wholly on
    /// neither: Zero to `lo` on both sides, and it covers neither.
    fn on_locus(&mut self, holds_plus: Option<bool>, ends: (T, T)) {
        let off = match holds_plus {
            Some(true) => &mut self.minus,
            Some(false) => &mut self.plus,
            None => {
                self.plus.near(T::zero());
                self.minus.near(T::zero());
                return;
            }
        };
        off.near(T::zero());
        off.far(T::zero(), ends);
        off.off.push(stretch(ends));
    }
}

/// **The steps that are, or may be, a seam's two sides**
/// ([`seam_sides`]), as `(loop, step)` indices.
struct Seams {
    /// Pairs certainly a seam's two sides, each whole: the sheet runs on
    /// across them, so neither bounds its run.
    matched: Vec<(usize, usize)>,
    /// Pairs that may be a seam's two sides but are not matched: each may
    /// be no boundary, so it grants no cover, and where it stands bounds
    /// `lo`.
    unmatched: Vec<(usize, usize)>,
}

/// **The two sides of a seam the boundary holds as two steps**, each read
/// whole: a match drops both steps from cover and from `lo`, so it is a
/// grant, and is read only where it is certain.
///
/// - Two steps naming one edge ([`ChartStep::edge`]) are its two uses on
///   the face, one curve: a seam where their places on the stored lift
///   are certainly a nonzero whole number of turns apart, a slit (a
///   boundary on both sides) where they are certainly at one place, and
///   unmatched where neither is certain.
/// - Two steps naming no one edge are matched where each is a point across
///   within the slack, the two a nonzero whole number of turns apart
///   under either end of the turn's bracket by less than the slack,
///   travelling opposite ways, each over the very stretch the other stands
///   over between its ends: a pair standing over two stretches only
///   partly shared is not matched, rather than split. A pair whose boxes
///   might so stand, and that is not matched, is unmatched: a demotion
///   that only refuses, so it reads the boxes, outer bounds.
///
/// Places are read as stored, not at their copies nearest the locus: the
/// turns between a seam's two sides say they are one place of the sheet,
/// and at their nearest copies they stand together. Steps `read` leaves
/// out (wholly off the locus's runs) are never a partner, so a step off
/// the runs cannot drop one over them.
fn seam_sides<T: Decide>(
    boundary: &ChartBoundary<T>,
    slack: T,
    read: impl Fn(&ChartStep<T>) -> bool,
) -> Seams {
    let mut seams = Seams {
        matched: Vec::new(),
        unmatched: Vec::new(),
    };
    if !boundary.across_periodic {
        return seams;
    }
    let bracket = |x: T| x.structure_bracket();
    let (Some((slack_lo, slack_hi)), Some((turn_lo, turn_hi))) =
        (bracket(slack), turn_bracket::<T>())
    else {
        return seams;
    };
    let indexed = || {
        boundary
            .loops
            .iter()
            .enumerate()
            .flat_map(|(i, lp)| lp.iter().enumerate().map(move |(j, s)| ((i, j), s)))
    };
    // Each edge's two uses, by its name.
    let mut uses: Vec<(usize, (usize, usize), &ChartStep<T>)> = indexed()
        .filter_map(|(at, s)| s.edge.map(|e| (e, at, s)))
        .collect();
    uses.sort_by_key(|&(e, at, _)| (e, at));
    for pair in uses.chunk_by(|a, b| a.0 == b.0) {
        let [(_, a, sa), (_, b, sb)] = pair else {
            continue;
        };
        // The two places apart, outward: lower and upper ends of the
        // midpoints' difference.
        let mid = |s: &ChartStep<T>| bracket(geom_core::mid_param(s.across.0, s.across.1));
        let (Some((a0, a1)), Some((b0, b1))) = (mid(sa), mid(sb)) else {
            seams.unmatched.extend([*a, *b]);
            continue;
        };
        let (apart_lo, apart_hi) = (
            (a0 - b1).abs().min((a1 - b0).abs()),
            (a0 - b1).abs().max((a1 - b0).abs()),
        );
        let straddles_zero = a0 - b1 <= 0.0 && a1 - b0 >= 0.0;
        let apart_lo = if straddles_zero { 0.0 } else { apart_lo };
        if apart_lo > 0.5 * turn_hi {
            seams.matched.extend([*a, *b]);
        } else if apart_hi >= 0.5 * turn_lo {
            seams.unmatched.extend([*a, *b]);
        }
    }
    // Each other step whose way is decided, and that is read: its box
    // across, outer; its stretch between its ends, outward and inward;
    // its box along, outer; its way.
    let named_twice =
        |e: Option<usize>| e.is_some_and(|e| uses.iter().filter(|u| u.0 == e).count() == 2);
    let mut sides = Vec::new();
    for (at, step) in indexed() {
        if named_twice(step.edge) || !read(step) {
            continue;
        }
        let travel = step.travel();
        let way = if travel.structure_positive() {
            1
        } else if (T::zero() - travel).structure_positive() {
            -1
        } else {
            continue;
        };
        let (e0, e1) = stretch(step.ends);
        let (
            Some((lo, _)),
            Some((_, hi)),
            Some((e0o, e0i)),
            Some((e1i, e1o)),
            Some((b0, _)),
            Some((_, b1)),
        ) = (
            bracket(step.across.0),
            bracket(step.across.1),
            bracket(e0),
            bracket(e1),
            bracket(step.along.0),
            bracket(step.along.1),
        )
        else {
            continue;
        };
        sides.push((at, (lo, hi), ((e0o, e1o), (e0i, e1i)), (b0, b1), way));
    }
    for (n, &(a, (alo, ahi), (a_out, a_in), a_box, way)) in sides.iter().enumerate() {
        for &(b, (blo, bhi), (b_out, b_in), b_box, other) in &sides[n + 1..] {
            if way == other || a_box.0.max(b_box.0) > a_box.1.min(b_box.1) {
                continue;
            }
            // The turns `k` that might put `a`'s box on `b`'s within the
            // slack, on the turn's end that reaches farthest each way.
            let near = slack_hi
                + (alo.abs().max(ahi.abs()) + blo.abs().max(bhi.abs())) * (turn_hi - turn_lo)
                    / turn_lo;
            let first = ((blo - ahi - near) / turn_hi)
                .min((blo - ahi - near) / turn_lo)
                .ceil();
            let last = ((bhi - alo + near) / turn_lo)
                .max((bhi - alo + near) / turn_hi)
                .floor();
            if !(first <= last && (first != 0.0 || last != 0.0)) {
                continue;
            }
            // Matched: each a point, apart under either end of the turn by
            // less than the slack, a nonzero whole number of turns, each
            // over the very stretch the other stands over.
            let points = ahi - alo < slack_lo && bhi - blo < slack_lo;
            let apart = |turn: f64| {
                let turns = ((alo - blo) / turn).round();
                (turns, (alo - blo - turns * turn).abs())
            };
            let ((k_lo, apart_lo), (k_hi, apart_hi)) = (apart(turn_lo), apart(turn_hi));
            let within =
                |out: (f64, f64), inside: (f64, f64)| inside.0 <= out.0 && out.1 <= inside.1;
            let matched = points
                && k_lo == k_hi
                && k_lo != 0.0
                && apart_lo.max(apart_hi) < slack_lo
                && within(a_out, b_in)
                && within(b_out, a_in);
            let into = if matched {
                &mut seams.matched
            } else {
                &mut seams.unmatched
            };
            into.extend([a, b]);
        }
    }
    seams
}

/// **Where a step whose box reaches the locus crosses it**, read on its
/// pieces ([`ChartStep::pieces`]), each placed as the steps are, at every
/// copy round the turn within `reach` ([`Sides::enter`]). A piece lying
/// wholly on a side stands there and covers the stretch between its own
/// ends. Where every
/// piece reaching the locus runs, for each of the locus's runs
/// ([`ChartBoundary::locus_runs`]), through one of its ends or wholly past
/// it, the step meets no point inside a run, only an end: that crossing
/// is the end vertex's, and the step's run is read away from it, on its
/// other pieces. Otherwise, and wherever the pieces or the ends are not
/// read, the step crosses the locus along it, and its first exit there is
/// Zero on both sides. `None` where a piece is not placed round the turn.
fn crossing<T: Decide>(
    step: &ChartStep<T>,
    (at, slack, reach): (T, T, T),
    boundary: &ChartBoundary<T>,
    sides: &mut Sides<T>,
) -> Option<()> {
    let mut along_it = || {
        sides.plus.near(T::zero());
        sides.minus.near(T::zero());
    };
    if boundary.locus_runs.is_empty() || step.pieces.is_empty() {
        along_it();
        return Some(());
    }
    let bracket = |x: T| x.structure_bracket();
    let ends = || {
        let (_, tol) = bracket(boundary.along_tol)?;
        let mut runs = Vec::with_capacity(boundary.locus_runs.len());
        for &(r0, r1) in &boundary.locus_runs {
            let ((r0, _), (r1, _)) = (bracket(r0)?, bracket(r1)?);
            runs.push((r0.min(r1), r0.max(r1)));
        }
        Some((tol, runs))
    };
    let Some((tol, runs)) = ends() else {
        along_it();
        return Some(());
    };
    // A piece through a run's end, or wholly past each run: it crosses the
    // locus at no point inside a run but that end. A removal from `lo`,
    // read on the box: past a run, the outer bound holds the curve past
    // it; through an end, the runs are the faces' crossings of the line,
    // so the piece's curve crosses inside a run nowhere, and only a touch
    // inside the run within the piece's box of the end goes unread.
    let at_an_end = |(b0, b1): (T, T)| match (bracket(b0), bracket(b1)) {
        (Some((lo, _)), Some((_, hi))) => runs.iter().all(|&(first, last)| {
            let through = [first, last]
                .iter()
                .any(|&e| lo - tol <= e && e <= hi + tol);
            through || hi <= first + tol || lo >= last - tol
        }),
        _ => false,
    };
    let mut inside = false;
    for piece in &step.pieces {
        for shift in copies_within(piece.across, at, boundary.across_periodic, reach)? {
            // A piece reaching the locus at a run's end is left out:
            // beside the tip `lo` is read from above, which the end
            // vertex's own reading answers.
            inside |= sides.enter(placed(piece.across, shift, at), piece.ends, slack)
                && !at_an_end(piece.along);
        }
    }
    if inside {
        sides.plus.near(T::zero());
        sides.minus.near(T::zero());
    }
    Some(())
}

/// **The turn's bracket**, `(below, above)`, the one every reading here
/// that places a box round the turn reads. Each use says at its site
/// which end it takes and why that errs its own safe way.
fn turn_bracket<T: Decide>() -> Option<(f64, f64)> {
    T::tau().structure_bracket()
}

/// The most turns [`copies_within`] reads one box at: past them it
/// refuses, and [`FaceRun::of_chart`] fails loud. It is asked only of a
/// box that might stand over the locus's runs, or of any box where the
/// run has none, since a box standing wholly off the runs along the
/// locus bounds none of their first exits (a box that wraps the whole
/// turn there only holds the locus in the face's hull).
const MOST_COPIES: f64 = 64.0;

/// **The copies of a box round a periodic chart that bound a run from
/// `at`**, as the whole turns each is shifted by: the nearest first, then
/// every other within `reach` of `at`, each a boundary on its own side
/// (a box reaching round the back of the turn stands on both). Zero alone
/// off a periodic parameter. The turns read run over those the box spans
/// from `at`, out by `reach` and one more either way, so the nearest is
/// among them. Each copy's distance is read at its bracket's low end,
/// the turn's end taken per sign of the shift so that the shift's
/// bracket is held whole, so a copy that might be within reach is read; every copy
/// is the boundary itself, so a copy read more only bounds the run where
/// the boundary does. The nearest is by the fewest turns on a tie. `None`
/// where a bracket is not read or the turns run past [`MOST_COPIES`].
fn copies_within<T: Decide>((lo, hi): (T, T), at: T, periodic: bool, reach: T) -> Option<Vec<T>> {
    if !periodic {
        return Some(vec![T::zero()]);
    }
    let ((lo, _), (_, hi), (at_lo, at_hi), (turn_lo, turn_hi), (_, reach)) = (
        lo.structure_bracket()?,
        hi.structure_bracket()?,
        at.structure_bracket()?,
        turn_bracket::<T>()?,
        reach.structure_bracket()?,
    );
    // The shift `k` turns: below and above, by the sign of `k`.
    let shift = |k: i32| {
        let k = f64::from(k);
        if k >= 0.0 {
            (k * turn_lo, k * turn_hi)
        } else {
            (k * turn_hi, k * turn_lo)
        }
    };
    let distance = |k: i32| {
        let (below, above) = shift(k);
        (lo + below - at_hi).max(at_lo - hi - above).max(0.0)
    };
    let first = ((at_lo - hi - reach) / turn_hi).floor() - 1.0;
    let last = ((at_hi - lo + reach) / turn_lo).ceil() + 1.0;
    let bound = f64::from(i32::MAX / 2);
    if !(first.abs() < bound && last.abs() < bound && last - first <= MOST_COPIES) {
        return None;
    }
    // Every turn in range, fewest turns first, so a tie takes the fewest.
    let mut turns: Vec<i32> = (first as i32..=last as i32).collect();
    turns.sort_by_key(|&k| (k.unsigned_abs(), k));
    let nearest = turns
        .iter()
        .copied()
        .min_by(|&a, &b| distance(a).total_cmp(&distance(b)))?;
    let at_turns = |k: i32| T::integer(k) * T::tau();
    let mut copies = vec![at_turns(nearest)];
    copies.extend(
        turns
            .into_iter()
            .filter(|&k| k != nearest && distance(k) <= reach)
            .map(at_turns),
    );
    Some(copies)
}

/// Whether `stretches` cover `domain` along the locus, or the whole turn
/// where `domain` is `None`: each stretch at its brackets' inward ends and
/// the domain at its outward ends, so a cover that is only possible reads
/// none. A whole-turn ring's stretch, its ends a turn apart, may read
/// short of the turn by its bracket and then covers no more than it
/// reaches round: the side reads the cap, which only refuses.
fn covers<T: Decide>(stretches: &[(T, T)], domain: Option<(T, T)>) -> bool {
    let inward = |(lo, hi): (T, T)| match (lo.structure_bracket(), hi.structure_bracket()) {
        (Some((_, lo)), Some((hi, _))) => Some((lo, hi)),
        _ => None,
    };
    let Some(mut spans) = stretches
        .iter()
        .map(|&s| inward(s))
        .collect::<Option<Vec<_>>>()
    else {
        return false;
    };
    let (from, to) = match domain {
        Some(d) => match (d.0.structure_bracket(), d.1.structure_bracket()) {
            (Some((lo, _)), Some((_, hi))) => (lo, hi),
            _ => return false,
        },
        None => {
            let Some((turn_lo, turn_hi)) = turn_bracket::<T>() else {
                return false;
            };
            // Round the turn: each stretch at its place in the turn and a
            // turn either side of it, each shifted to its inward ends
            // (shifted `k` turns, its start by the turn's end that moves
            // it least and its end by the end that moves it most), so that
            // it holds at the turn itself, wherever in its bracket that
            // stands. The domain runs to the turn's upper end, past the
            // turn itself, which only asks more.
            let shifted = |(lo, hi): (f64, f64), k: f64| {
                let (a, b) = (k * turn_lo, k * turn_hi);
                (lo + a.max(b), hi + a.min(b))
            };
            let mut round = Vec::with_capacity(3 * spans.len());
            for (lo, hi) in spans {
                if hi - lo >= turn_hi {
                    return true;
                }
                let k = -(lo / turn_hi).floor();
                round.extend([k - 1.0, k, k + 1.0].map(|k| shifted((lo, hi), k)));
            }
            spans = round;
            (0.0, turn_hi)
        }
    };
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut reach = from;
    for (lo, hi) in spans {
        if lo > reach {
            break;
        }
        reach = reach.max(hi);
    }
    reach >= to
}

/// **The chord slack of an allowance on a circle**: `π·a/r` radians, the
/// widening a chart window takes at an allowance of `a` metres on a circle
/// of radius `r`; `radius` times it, `π·a`, is the slack in metres along
/// the circle. `None` where the allowance exceeds half the radius, which
/// no window bounds. Spelled through the totality policy, since a generic
/// scalar has no ordering: `√(r/2 − a)` is poison exactly when the
/// allowance exceeds the bound, and at a bracketed scalar as soon as it
/// might.
#[must_use]
pub fn chord_slack<T: Real>(allowance: T, radius: T) -> Option<T> {
    let exceeded = (radius * T::from_f64(0.5) - allowance).sqrt().is_poison();
    (!exceeded).then(|| T::from_f64(core::f64::consts::PI) * allowance / radius)
}

/// **How far faces `a` and `b` both run across `locus`**: on each side of
/// it, the lesser of the two faces' runs ([`FaceRun`]), and the greater of
/// the two sides, at each end of the runs' enclosures; each end decided as
/// a margin, and the run answered only where the two decide alike. The
/// arm a definite run levers is each end moved out by each face's own
/// allowance, the near end in and the far end out.
#[must_use]
pub fn shared_run<T: Decide>(
    (a, b): (FaceRun<T>, FaceRun<T>),
    locus: &RunLocus<T>,
    band: Band,
) -> SharedRun<T> {
    let zero = T::zero();
    // A face's run along `across` and against it, with its allowance.
    let along = |f: FaceRun<T>| {
        let sense = f.toward.dot(locus.across);
        let (with, against) = f.runs;
        (
            (
                sense.select_le_zero(against.0, with.0),
                sense.select_le_zero(against.1, with.1),
            ),
            (
                sense.select_le_zero(with.0, against.0),
                sense.select_le_zero(with.1, against.1),
            ),
            f.pad,
        )
    };
    let ((a_up, a_down, a_pad), (b_up, b_down, b_pad)) = (along(a), along(b));
    // The run at one end of the enclosures (`end` picks it, and `widen`
    // moves a face's end out by its allowance, `-1` at the near end and
    // `1` at the far): as read, and as levered.
    let at_end = |end: fn((T, T)) -> T, widen: T| {
        let run = |x: (T, T), y: (T, T)| end(x).min(end(y));
        let read = run(a_up, b_up).max(run(a_down, b_down));
        let out = |x: (T, T), pad: T| end(x) + widen * pad;
        let lever = |x: (T, T), y: (T, T)| out(x, a_pad).min(out(y, b_pad));
        let levered = lever(a_up, b_up).max(lever(a_down, b_down));
        (read.max(zero), levered.max(zero))
    };
    let (near, near_raw) = at_end(|x| x.0, -T::one());
    let (far, far_raw) = at_end(|x| x.1, T::one());
    let near = decide_reported("contact_tangent_shared_run", Margin::of(near), band);
    let far = decide_reported("contact_tangent_shared_run", Margin::of(far), band);
    let zero_run = |d: &Result<geom_core::Decided, Indeterminate>| matches!(d, Ok(decided) if decided.sign == Sign::Zero);
    let zeros = (zero_run(&near), zero_run(&far));
    match (near, far) {
        _ if zeros == (true, true) => SharedRun::Arm(SagittaArm(Beside::LocusOnly)),
        (Ok(_), Ok(_)) if zeros == (false, false) => SharedRun::Arm(SagittaArm(Beside::Run {
            near: crate::extent::shared_run_lever(near_raw),
            far: crate::extent::shared_run_lever(far_raw),
        })),
        (Err(_), Err(diag)) => SharedRun::InBand(diag),
        _ => SharedRun::Straddles,
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use geom::cover::ParamWindow;
    use geom_core::{Tol, UnitVec3};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// A step boxed `across` and `along`, travelling `travel` along the
    /// locus from the box's low end (or, travelling back, its high end):
    /// a curve monotone along the locus, whose ends span its box there
    /// where it travels its box's length. Its pieces are each read as
    /// monotone too, their ends their boxes' ends along.
    fn chart_step(
        across: (f64, f64),
        along: (f64, f64),
        travel: f64,
        pieces: Vec<((f64, f64), (f64, f64))>,
    ) -> ChartStep<f64> {
        // Its image's ends as stored, low to high along, and whether the
        // loop runs it forward.
        let ends = if travel >= 0.0 {
            loop_ends((along.0, along.0 + travel), true)
        } else {
            loop_ends((along.1 + travel, along.1), false)
        };
        ChartStep {
            across,
            along,
            ends,
            pieces: pieces
                .into_iter()
                .map(|(across, along)| ChartPiece {
                    across,
                    along,
                    ends: loop_ends(along, true),
                })
                .collect(),
            edge: None,
        }
    }

    fn slab(lo: [f64; 3], hi: [f64; 3]) -> Cover<f64> {
        Cover::points(vec![
            Point3::new(lo[0], lo[1], lo[2]),
            Point3::new(hi[0], hi[1], hi[2]),
        ])
        .unwrap()
        .convex()
    }

    /// A torus patch over `u ∈ [−0.5, 0.5]` and `vs`, its loop
    /// counterclockwise in the chart and its face to the loop's left: the
    /// boundary a run across a parallel reads (`across` is `v`).
    fn patch_boundary((v0, v1): (f64, f64)) -> ChartBoundary<f64> {
        let step = |across, along, travel| chart_step(across, along, travel, Vec::new());
        ChartBoundary {
            loops: vec![vec![
                step((v0, v0), (-0.5, 0.5), 1.0),
                step((v0, v1), (0.5, 0.5), 0.0),
                step((v1, v1), (-0.5, 0.5), -1.0),
                step((v0, v1), (-0.5, -0.5), 0.0),
            ]],
            across_periodic: true,
            along: AlongDomain::Hull,
            along_tol: 1e-9,
            left_is_plus: true,
            locus_runs: Vec::new(),
        }
    }

    /// A cylinder wall over `u ∈ us`, `v ∈ [0, 1]`, its loop
    /// counterclockwise in the chart and its face to the loop's left: the
    /// boundary a run across a ruling reads (`across` is `u`, `along` is
    /// `v`, and left of a step up the wall is toward decreasing `u`).
    fn wall_boundary((u0, u1): (f64, f64), seamless: bool) -> ChartBoundary<f64> {
        let step = |across, along, travel| chart_step(across, along, travel, Vec::new());
        let mut steps = vec![
            step((u0, u1), (0.0, 0.0), 0.0),
            step((u0, u1), (1.0, 1.0), 0.0),
        ];
        if !seamless {
            steps.push(step((u1, u1), (0.0, 1.0), 1.0));
            steps.push(step((u0, u0), (0.0, 1.0), -1.0));
        }
        ChartBoundary {
            loops: vec![steps],
            across_periodic: true,
            along: AlongDomain::Hull,
            along_tol: 1e-9,
            left_is_plus: false,
            locus_runs: Vec::new(),
        }
    }

    /// **A face's first exit is the side its step on the locus leaves it
    /// on, out to its far boundary**: a wall over `u ∈ [−0.5, 0]` read
    /// across its ruling at `u = 0`, which it ends on, holds the side
    /// toward decreasing `u` out to `0.5` and reads Zero toward
    /// increasing `u`; over `[0, 0.3]`, the other way round. A wall over
    /// `[−0.5, 0.5]` read at `u = 0` runs both ways, and one whose far
    /// edge leans along the locus reads the enclosure of its first exit:
    /// its nearest point, and its farthest, as does one with a ring beside
    /// the locus: from the ring to the outer loop.
    #[test]
    fn a_faces_first_exit_reads_the_side_its_step_on_the_locus_leaves_it_on() {
        let band = band();
        let read = |b: &ChartBoundary<f64>| {
            FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), b, (0.0, 1.0), band)
                .unwrap()
                .runs()
        };
        let slack = chord_slack(band.zero(), 1.0).unwrap();
        let near = |x: f64, want: f64| (x - want).abs() <= 2.0 * slack + 1e-15;
        let ((plus_lo, plus_hi), (minus_lo, minus_hi)) = read(&wall_boundary((-0.5, 0.0), false));
        assert_eq!((plus_lo, plus_hi), (0.0, 0.0), "the side it does not hold");
        assert!(
            near(minus_lo, 0.5) && near(minus_hi, 0.5),
            "{minus_lo} {minus_hi}"
        );
        let ((plus_lo, plus_hi), (minus_lo, minus_hi)) = read(&wall_boundary((0.0, 0.3), false));
        assert_eq!(
            (minus_lo, minus_hi),
            (0.0, 0.0),
            "the side it does not hold"
        );
        assert!(
            near(plus_lo, 0.3) && near(plus_hi, 0.3),
            "{plus_lo} {plus_hi}"
        );
        let ((plus_lo, _), (minus_lo, _)) = read(&wall_boundary((-0.5, 0.5), false));
        assert!(near(plus_lo, 0.5) && near(minus_lo, 0.5));
        let mut leaning = wall_boundary((-0.5, 0.5), false);
        leaning.loops[0][2] = chart_step((0.2, 0.5), (0.0, 1.0), 1.0, Vec::new());
        let ((plus_lo, plus_hi), _) = read(&leaning);
        assert!(
            near(plus_lo, 0.2) && near(plus_hi, 0.5),
            "{plus_lo} {plus_hi}"
        );
        // A ring beside the locus, over `u ∈ [0.1, 0.2]` and part of the
        // locus's length: the run toward it reads from the ring to the
        // outer loop's far edge.
        let mut ringed = wall_boundary((-0.5, 0.5), false);
        let step = |across, along, travel| chart_step(across, along, travel, Vec::new());
        ringed.loops.push(vec![
            step((0.1, 0.2), (0.4, 0.4), 0.0),
            step((0.1, 0.1), (0.4, 0.6), 1.0),
            step((0.1, 0.2), (0.6, 0.6), 0.0),
            step((0.2, 0.2), (0.4, 0.6), -1.0),
        ]);
        let ((plus_lo, plus_hi), (minus_lo, minus_hi)) = read(&ringed);
        assert!(
            near(plus_lo, 0.1) && near(plus_hi, 0.5),
            "{plus_lo} {plus_hi}"
        );
        assert!(
            near(minus_lo, 0.5) && near(minus_hi, 0.5),
            "{minus_lo} {minus_hi}"
        );
    }

    /// **A step meeting the locus only at its end is read away from that
    /// end; one crossing it along it reads Zero**: a wall over
    /// `u ∈ [−0.5, 0.5]` whose bottom rim leans, `v = 0.3 + 0.6·u`, read
    /// across its ruling at `u = 0`. Where the locus runs over
    /// `v ∈ [0.3, 1]`, the rim crosses the ruling at the locus's end, the
    /// end vertex's, and the run is the nearest of its other pieces, a
    /// sixteenth of the rim off the ruling. Where the locus runs over
    /// `v ∈ [0, 1]`, the rim crosses it at 0.3, inside it, and the run
    /// reads Zero. A wall over `u ∈ [0.2, 0.5]` does not hold the ruling
    /// and runs nowhere beside it.
    #[test]
    fn a_step_meeting_the_locus_only_at_its_end_is_read_away_from_it() {
        let band = band();
        let read = |b: &ChartBoundary<f64>| {
            FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), b, (0.0, 1.0), band)
                .unwrap()
                .runs()
        };
        let rim = |u: f64| 0.3 + 0.6 * u;
        let pieces = (0..16)
            .map(|i| {
                let (u0, u1) = (-0.5 + f64::from(i) / 16.0, -0.5 + f64::from(i + 1) / 16.0);
                ((u0, u1), (rim(u0), rim(u1)))
            })
            .collect::<Vec<_>>();
        let mut leaning = wall_boundary((-0.5, 0.5), false);
        leaning.loops[0][0] = chart_step((-0.5, 0.5), (rim(-0.5), rim(0.5)), 0.6, pieces);
        leaning.locus_runs = vec![(rim(0.0), 1.0)];
        let ((plus_lo, _), (minus_lo, _)) = read(&leaning);
        assert!(
            (plus_lo - 1.0 / 16.0).abs() < 1e-12 && (minus_lo - 1.0 / 16.0).abs() < 1e-12,
            "read away from the end: {plus_lo} {minus_lo}"
        );
        leaning.locus_runs = vec![(0.0, 1.0)];
        let ((plus_lo, _), (minus_lo, _)) = read(&leaning);
        assert_eq!(
            (plus_lo, minus_lo),
            (0.0, 0.0),
            "a crossing along the locus"
        );
        assert_eq!(
            read(&wall_boundary((0.2, 0.5), false)),
            ((0.0, 0.0), (0.0, 0.0)),
            "a face off the locus"
        );
    }

    /// **Inside a run, only a boundary along the locus or touching it reads
    /// Zero**: once a crossing ends a run ([`ChartBoundary::locus_runs`]),
    /// a step's box reaching the locus inside a run is a boundary that lies
    /// along it or touches it without crossing. A wall over
    /// `u ∈ [−0.5, 0.5]` whose bottom edge dips to touch the ruling at
    /// `v = 0.5`, inside the run `v ∈ [0, 1]`, reads Zero on both sides.
    /// A step lying along the ruling over `v ∈ [0.4, 0.6]`, inside the run,
    /// leaves the face on one side there: the other side reads from Zero
    /// to the wall's far edge, 0.5, since the face holds it elsewhere
    /// along the run.
    #[test]
    fn inside_a_run_a_boundary_along_or_touching_the_locus_reads_zero() {
        let band = band();
        let read = |b: &ChartBoundary<f64>| {
            FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), b, (0.0, 1.0), band)
                .unwrap()
                .runs()
        };
        let piece = |u0: f64, u1: f64, v0: f64, v1: f64| {
            ((u0.min(u1), u0.max(u1)), (v0.min(v1), v0.max(v1)))
        };
        let mut touching = wall_boundary((-0.5, 0.5), false);
        touching.loops[0][0] = chart_step(
            (-0.5, 0.0),
            (0.5, 0.8),
            0.0,
            vec![piece(-0.5, -0.25, 0.8, 0.6), piece(-0.25, 0.0, 0.6, 0.5)],
        );
        touching.loops[0].push(chart_step(
            (0.0, 0.5),
            (0.5, 0.8),
            0.0,
            vec![piece(0.0, 0.25, 0.5, 0.6), piece(0.25, 0.5, 0.6, 0.8)],
        ));
        touching.locus_runs = vec![(0.0, 1.0)];
        let ((plus_lo, _), (minus_lo, _)) = read(&touching);
        assert_eq!(
            (plus_lo, minus_lo),
            (0.0, 0.0),
            "a boundary touching the locus"
        );
        let mut along = wall_boundary((-0.5, 0.5), false);
        along.loops[0].push(chart_step((0.0, 0.0), (0.4, 0.6), 0.2, Vec::new()));
        along.locus_runs = vec![(0.0, 1.0)];
        let ((plus_lo, plus_hi), (minus_lo, _)) = read(&along);
        assert_eq!(plus_lo, 0.0, "the side it leaves over part of the run");
        assert!(
            (plus_hi - 0.5).abs() < 1e-12,
            "and holds elsewhere, to its far edge: {plus_hi}"
        );
        assert!(minus_lo > 0.0, "the side it holds: {minus_lo}");
    }

    /// **A notch along part of the locus does not hide the run beside it**
    /// (delta review 3's P1): a wall over `u ∈ [−0.5, 0.5]` that holds both
    /// sides of the ruling but over `v ∈ [0.4, 0.6]`, where a notch's edge
    /// lies along it on the plus side. Its plus side reads from Zero, over
    /// the notch, to 0.5, beside it: an enclosure, not Zero. Against a wall
    /// over `[0, 0.5]` holding the plus side alone, the pair shares a strip
    /// on the plus side elsewhere and Zero over the notch: the two ends
    /// disagree, and the run straddles.
    #[test]
    fn a_notch_along_part_of_the_locus_does_not_hide_the_run_beside_it() {
        let band = band();
        let read = |b: &ChartBoundary<f64>| {
            FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), b, (0.0, 1.0), band).unwrap()
        };
        let step = |across, along, travel| chart_step(across, along, travel, Vec::new());
        let mut notched = wall_boundary((-0.5, 0.5), false);
        notched.loops = vec![vec![
            step((-0.5, 0.5), (0.0, 0.0), 0.0),
            step((0.5, 0.5), (0.0, 0.4), 0.4),
            step((0.0, 0.5), (0.4, 0.4), 0.0),
            step((0.0, 0.0), (0.4, 0.6), 0.2),
            step((0.0, 0.5), (0.6, 0.6), 0.0),
            step((0.5, 0.5), (0.6, 1.0), 0.4),
            step((-0.5, 0.5), (1.0, 1.0), 0.0),
            step((-0.5, -0.5), (0.0, 1.0), -1.0),
        ]];
        notched.locus_runs = vec![(0.0, 1.0)];
        let b = read(&notched);
        let ((plus_lo, plus_hi), _) = b.runs();
        assert_eq!(plus_lo, 0.0, "Zero over the notch");
        assert!((plus_hi - 0.5).abs() < 1e-12, "0.5 beside it: {plus_hi}");
        let mut half = wall_boundary((0.0, 0.5), false);
        half.locus_runs = vec![(0.0, 1.0)];
        let a = read(&half);
        let locus = RunLocus::line(
            Line {
                origin: Point3::new(0.0, 0.0, 0.0),
                dir: UnitVec3::exact_z(),
            },
            Vec3::new(0.0, 1.0, 0.0),
        );
        let shared = shared_run((a, b), &locus, band);
        assert!(
            matches!(shared, SharedRun::Straddles),
            "a strip beside the locus but over the notch: {shared:?}"
        );
    }

    /// A whole-turn wall's boundary in the chart over `us`, seamless, its
    /// bottom rim rising in a bump over `bump` to `v = 0.8`.
    fn bumped_wall(us: (f64, f64), (b0, b1): (f64, f64)) -> ChartBoundary<f64> {
        let step = |across, along, travel| chart_step(across, along, travel, Vec::new());
        let mut wall = wall_boundary(us, true);
        wall.loops = vec![
            vec![
                step((us.0, b0), (0.0, 0.0), 0.0),
                step((b0, b0), (0.0, 0.8), 0.8),
                step((b0, b1), (0.8, 0.8), 0.0),
                step((b1, b1), (0.0, 0.8), -0.8),
                step((b1, us.1), (0.0, 0.0), 0.0),
            ],
            vec![step(us, (1.0, 1.0), 0.0)],
        ];
        wall.locus_runs = vec![(0.0, 1.0)];
        wall
    }

    /// **Each step is placed round the turn on its own, not with its
    /// loop** (delta review 3's P2, P3 and its seam off the ruling): a
    /// whole-turn wall, its bottom rim rising in a bump beside the ruling
    /// at `u = 0`. Over `(0, 2π)`, seamed on the ruling, a bump over
    /// `(2π − 0.3, 2π − 0.1)` stands 0.1 off it toward decreasing `u`, and
    /// one over `(0.1, 0.3)` 0.1 off it toward increasing `u`. Over `(−1, 2π − 1)`, seamed 1 rad
    /// off the ruling, a bump over `(2π − 1.3, 2π − 1.1)` stands 1.1 off it
    /// past the seam. Each side reads from its bump: a loop lifted as one
    /// block reads it a turn away.
    #[test]
    fn each_step_is_placed_round_the_turn_on_its_own() {
        use core::f64::consts::TAU;
        let band = band();
        let read = |b: &ChartBoundary<f64>| {
            FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), b, (0.0, 1.0), band)
                .unwrap()
                .runs()
        };
        let near = |x: f64, want: f64| (x - want).abs() < 1e-12;
        let (_, (minus_lo, _)) = read(&bumped_wall((0.0, TAU), (TAU - 0.3, TAU - 0.1)));
        assert!(near(minus_lo, 0.1), "a bump across the seam: {minus_lo}");
        let ((plus_lo, _), _) = read(&bumped_wall((0.0, TAU), (0.1, 0.3)));
        assert!(near(plus_lo, 0.1), "a bump past the seam: {plus_lo}");
        let (_, (minus_lo, _)) = read(&bumped_wall((-1.0, TAU - 1.0), (TAU - 1.3, TAU - 1.1)));
        assert!(
            near(minus_lo, 1.1),
            "a bump past a seam off the ruling: {minus_lo}"
        );
    }

    /// **A step touching the locus from one side does not cap the other**
    /// (delta review 4's P1): a wall whose minus-side boundary rises to
    /// touch the ruling at `v = 0.5`, and whose plus side reaches 0.6 over
    /// `v ∈ (0.3, 0.7)`. The plus side's `hi` holds 0.6: the farthest any
    /// box lying wholly on the plus side reaches, the touch's steps
    /// covering neither side.
    #[test]
    fn a_touch_from_the_far_side_does_not_cap_the_near_side() {
        let band = band();
        let step = |across, along, travel| chart_step(across, along, travel, Vec::new());
        let mut b = wall_boundary((-0.5, 0.3), false);
        b.loops = vec![vec![
            step((-0.5, 0.3), (0.0, 0.0), 0.0),
            step((0.3, 0.3), (0.0, 0.3), 0.3),
            step((0.3, 0.6), (0.3, 0.3), 0.0),
            step((0.6, 0.6), (0.3, 0.7), 0.4),
            step((0.3, 0.6), (0.7, 0.7), 0.0),
            step((0.3, 0.3), (0.7, 1.0), 0.3),
            step((-0.5, 0.3), (1.0, 1.0), 0.0),
            step((-0.5, -0.5), (0.7, 1.0), -0.3),
            step((-0.5, 0.0), (0.5, 0.7), -0.2),
            step((-0.5, 0.0), (0.3, 0.5), -0.2),
            step((-0.5, -0.5), (0.0, 0.3), -0.3),
        ]];
        b.locus_runs = vec![(0.0, 1.0)];
        let run = FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), &b, (0.0, 1.0), band).unwrap();
        let ((_, plus_hi), _) = run.runs();
        {
            assert!(
                plus_hi >= 0.6 - 1e-9,
                "the plus side runs to 0.6 over v ∈ (0.3, 0.7): {plus_hi}"
            );
        }
    }

    /// **An oblique rim crossing at the run's end does not cap the far
    /// side** (delta review 4's P2): a face trimmed obliquely across the
    /// ruling at the run's end, its plus side reaching 0.6 beside it. The
    /// plus side's `hi` holds 0.6.
    #[test]
    fn an_oblique_rim_at_the_runs_end_does_not_cap_the_far_side() {
        let band = band();
        let step = |across, along, travel, pieces| chart_step(across, along, travel, pieces);
        let oblique = vec![
            ((0.1, 0.2), (1.1, 1.2)),
            ((0.0, 0.1), (1.0, 1.1)),
            ((-0.1, 0.0), (0.9, 1.0)),
            ((-0.2, -0.1), (0.8, 0.9)),
        ];
        let mut b = wall_boundary((-0.8, 0.6), false);
        b.loops = vec![vec![
            step((-0.8, 0.3), (0.0, 0.0), 0.0, vec![]),
            step((0.3, 0.3), (0.0, 0.8), 0.8, vec![]),
            step((0.3, 0.6), (0.8, 0.8), 0.0, vec![]),
            step((0.6, 0.6), (0.8, 1.2), 0.4, vec![]),
            step((0.2, 0.6), (1.2, 1.2), 0.0, vec![]),
            step((-0.2, 0.2), (0.8, 1.2), -0.4, oblique),
            step((-0.8, -0.2), (0.8, 0.8), 0.0, vec![]),
            step((-0.8, -0.8), (0.0, 0.8), -0.8, vec![]),
        ]];
        b.locus_runs = vec![(0.0, 1.0)];
        let run = FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), &b, (0.0, 1.0), band).unwrap();
        let ((_, plus_hi), _) = run.runs();
        {
            assert!(
                plus_hi >= 0.6 - 1e-9,
                "the plus side runs to 0.6 over v ∈ (0.8, 1): {plus_hi}"
            );
        }
    }

    /// **Each piece of a step is read at its own copy** (delta review 4's
    /// P3): one step winds from the run's end round the plus side to stand
    /// 0.78 to 0.98 rad off the ruling on the minus side. Its last piece,
    /// at its own copy, bounds the minus side at 0.98.
    #[test]
    fn a_winding_steps_piece_past_the_seam_is_read_on_its_own_side() {
        use core::f64::consts::TAU;
        let band = band();
        let step = |across, along, travel, pieces| chart_step(across, along, travel, pieces);
        let far = TAU - 0.98;
        let winding = vec![
            ((-0.05, 0.05), (0.95, 1.05)),
            ((0.05, 2.7), (0.6, 0.95)),
            ((2.7, far), (0.5, 0.6)),
            ((far, TAU - 0.78), (0.4, 0.6)),
        ];
        let mut b = wall_boundary((-1.2, 0.6), false);
        b.across_periodic = true;

        b.loops = vec![vec![
            step((-1.2, -1.2), (0.0, 1.2), -1.2, vec![]),
            step((-1.2, 0.6), (0.0, 0.0), 0.0, vec![]),
            step((0.6, 0.6), (0.0, 1.2), 1.2, vec![]),
            step((-0.05, TAU - 0.78), (0.4, 1.05), -0.5, winding),
        ]];
        b.locus_runs = vec![(0.0, 1.0)];
        let run = FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), &b, (0.0, 1.0), band).unwrap();
        let (_, (minus_lo, _)) = run.runs();
        {
            assert!(
                minus_lo <= 0.98 + 1e-9,
                "the winding step's last piece bounds the minus side at 0.98: {minus_lo}"
            );
        }
    }

    /// **A touch from one side reads the far side's run, not Zero** (delta
    /// review 4's P4; S7): a wall whose minus-side boundary rises to touch
    /// the ruling at `v = 0.5` and holds the plus side out to 0.3 over the
    /// whole run. Its plus side reads from Zero (the touch) to 0.3, and
    /// against a wall holding the plus side alone the pair straddles: never
    /// a silent LocusOnly.
    #[test]
    fn a_touch_from_below_over_the_run_reads_no_locus_only() {
        let band = band();
        let step = |across, along, travel| chart_step(across, along, travel, Vec::new());
        let mut touched = wall_boundary((-0.5, 0.3), false);
        touched.loops = vec![vec![
            step((-0.5, 0.3), (0.0, 0.0), 0.0),
            step((0.3, 0.3), (0.0, 1.0), 1.0),
            step((-0.5, 0.3), (1.0, 1.0), 0.0),
            step((-0.5, 0.0), (0.5, 1.0), -0.5),
            step((-0.5, 0.0), (0.0, 0.5), -0.5),
        ]];
        touched.locus_runs = vec![(0.0, 1.0)];
        let read = |b: &ChartBoundary<f64>| {
            FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), b, (0.0, 1.0), band).unwrap()
        };
        let b = read(&touched);
        let ((plus_lo, plus_hi), _) = b.runs();
        assert_eq!(plus_lo, 0.0, "the touch");
        assert!(
            (plus_hi - 0.3).abs() < 1e-12,
            "the far side of the touch holds its reach: {plus_hi}"
        );
        let mut half = wall_boundary((0.0, 0.5), false);
        half.locus_runs = vec![(0.0, 1.0)];
        let a = read(&half);
        let locus = RunLocus::line(
            Line {
                origin: Point3::new(0.0, 0.0, 0.0),
                dir: UnitVec3::exact_z(),
            },
            Vec3::new(0.0, 1.0, 0.0),
        );
        let shared = shared_run((a, b), &locus, band);
        {
            assert!(
                !matches!(shared, SharedRun::Arm(ref arm) if arm.beside().is_none()),
                "the pair shares a strip 0.3 wide on the plus side: {shared:?}"
            );
        }
    }

    /// **A step reaching round the back of the turn bounds both sides**:
    /// a seamless whole-turn wall read across its ruling at `u = 0`, with a
    /// ring whose one step's box spans `u ∈ (π − 2, π + 2)`, straddling the
    /// antipode. Its two nearest copies stand 1.14 off the ruling, one each
    /// way, a tie; both bound the run, whichever the tie takes as nearest.
    #[test]
    fn a_step_round_the_back_of_the_turn_bounds_both_sides() {
        use core::f64::consts::{PI, TAU};
        let band = band();
        let step = |across, along, travel| chart_step(across, along, travel, Vec::new());
        let mut back = wall_boundary((0.0, TAU), true);
        back.loops
            .push(vec![step((PI - 2.0, PI + 2.0), (0.4, 0.6), 0.0)]);
        back.locus_runs = vec![(0.0, 1.0)];
        let ((plus_lo, _), (minus_lo, _)) =
            FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), &back, (0.0, 1.0), band)
                .unwrap()
                .runs();
        let want = PI - 2.0;
        assert!(
            (plus_lo - want).abs() < 1e-12 && (minus_lo - want).abs() < 1e-12,
            "both sides stop at the step: {plus_lo} {minus_lo}"
        );
    }

    /// **A sheet runs a quarter turn at most**: a seamless wall, whose only
    /// boundary is its two rims at the ends of the locus, runs the
    /// quarter turn either way, `r·π/2`, and no farther.
    #[test]
    fn a_seamless_wall_runs_a_quarter_turn_either_way_and_no_farther() {
        let band = band();
        let radius = 2.0;
        let run = FaceRun::of_chart(
            Vec3::new(0.0, 1.0, 0.0),
            &wall_boundary((0.0, core::f64::consts::TAU), true),
            (1.0, radius),
            band,
        )
        .unwrap();
        let quarter = radius * core::f64::consts::FRAC_PI_2;
        assert_eq!(run.runs(), ((quarter, quarter), (quarter, quarter)));
    }

    /// A whole-turn band `v ∈ [0, 1]` read across its ruling at `u = 0`
    /// (run `[0, 1]`) with a strip cut out between `c1` and `c1 + 0.2`,
    /// so that the face runs from the strip's far edge the long way round
    /// to `c1`. Nothing bounds its minus side within the quarter turn but a
    /// small hole over `u ∈ [−0.4, −0.3]`, `v ∈ [0.7, 0.9]`: the minus
    /// side's first exit is 0.3 beside the hole and the quarter turn
    /// everywhere else along the run.
    fn strip_cut(c1: ChartStep<f64>) -> ChartBoundary<f64> {
        use core::f64::consts::TAU;
        let step = |across, along, travel| chart_step(across, along, travel, Vec::new());
        let c2 = chart_step(
            (c1.across.0 + 0.2, c1.across.1 + 0.2),
            c1.along,
            -c1.travel(),
            Vec::new(),
        );
        ChartBoundary {
            loops: vec![
                vec![
                    step((0.2, TAU), (0.0, 0.0), 0.0),
                    c1,
                    step((0.7, TAU + 0.5), (1.0, 1.0), 0.0),
                    c2,
                ],
                vec![
                    step((-0.4, -0.3), (0.7, 0.7), 0.0),
                    step((-0.3, -0.3), (0.7, 0.9), 0.2),
                    step((-0.4, -0.3), (0.9, 0.9), 0.0),
                    step((-0.4, -0.4), (0.7, 0.9), -0.2),
                ],
            ],
            across_periodic: true,
            along: AlongDomain::Hull,
            along_tol: 1e-9,
            left_is_plus: false,
            locus_runs: vec![(0.0, 1.0)],
        }
    }

    /// The minus side's `hi` of a [`strip_cut`] band.
    fn strip_cut_minus_hi(b: &ChartBoundary<f64>) -> f64 {
        let run = FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), b, (0.0, 1.0), band()).unwrap();
        let (_, (_, minus_hi)) = run.runs();
        minus_hi
    }

    /// **A step not wholly on a side covers neither** (delta review 5's
    /// P1, P2 and its on-locus twin): a [`strip_cut`] band whose strip's
    /// near edge reaches the ruling, as a step from the run's end at
    /// `(0, 0)` up to `(0.5, 1)`, as a bulge in to touch the ruling at
    /// `(0, 0.5)`, or as a step lying along the ruling with its travel
    /// undecided. Each step's box reaches the locus, so it stands wholly on
    /// neither side, and none covers the minus side: away from the hole
    /// nothing bounds it there, and its `hi` reads the quarter turn. Red
    /// where such a step is entered as a far reach on both sides, and `hi`
    /// is the hole's 0.4.
    #[test]
    fn a_step_not_wholly_on_a_side_covers_neither() {
        use core::f64::consts::{FRAC_PI_2, TAU};
        let step = |across, along, travel| chart_step(across, along, travel, Vec::new());
        let pieces = (0..16)
            .map(|i| {
                let (s0, s1) = (f64::from(i) / 16.0, f64::from(i + 1) / 16.0);
                ((0.5 * s0, 0.5 * s1), (s0, s1))
            })
            .collect::<Vec<_>>();
        let from_the_end = strip_cut(chart_step((0.0, 0.5), (0.0, 1.0), 1.0, pieces));
        let mut touching = strip_cut(step((0.0, 0.3), (0.0, 0.5), 0.5));
        touching.loops[0].insert(2, step((0.0, 0.3), (0.5, 1.0), 0.5));
        touching.loops[0][3] = step((0.7, TAU + 0.3), (1.0, 1.0), 0.0);
        touching.loops[0][4] = step((0.2, 0.5), (0.0, 1.0), -1.0);
        let mut undecided = strip_cut(step((0.0, 0.0), (0.0, 1.0), 0.0));
        undecided.loops[0][2] = step((0.2, TAU), (1.0, 1.0), 0.0);
        for (what, b) in [
            ("from the run's end", from_the_end),
            ("touching", touching),
            ("along it, undecided", undecided),
        ] {
            let hi = strip_cut_minus_hi(&b);
            assert!(
                hi >= FRAC_PI_2 - 1e-9,
                "a step {what}: the minus side runs to the cap away from the hole: {hi}"
            );
        }
    }

    /// **A piece is read at every copy within the quarter turn, as a step
    /// is** (delta review 5's P3): a step winding once round from the run's
    /// start `(0, 0)` to `(2π, 1)`, its end, with a middle piece whose box
    /// is `[0.04, 2π − 0.04]` over `v ∈ [0.05, 0.95]`. That piece may stand
    /// at `2π − 0.04 ≡ −0.04`, on the minus side, inside the run, so `lo`
    /// there is at most 0.04. Red where a piece is placed at its nearest
    /// copy alone, on the plus side, and the minus side reads the cap.
    #[test]
    fn a_piece_is_read_at_every_copy_within_the_quarter_turn() {
        use core::f64::consts::TAU;
        let pieces = vec![
            ((-0.05, 0.05), (0.0, 0.05)),
            ((0.04, TAU - 0.04), (0.05, 0.95)),
            ((TAU - 0.05, TAU + 0.05), (0.95, 1.0)),
        ];
        let b = ChartBoundary {
            loops: vec![vec![chart_step(
                (-0.05, TAU + 0.05),
                (0.0, 1.0),
                1.0,
                pieces,
            )]],
            across_periodic: true,
            along: AlongDomain::Hull,
            along_tol: 1e-9,
            left_is_plus: false,
            locus_runs: vec![(0.0, 1.0)],
        };
        let run = FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), &b, (0.0, 1.0), band()).unwrap();
        let ((plus_lo, _), (minus_lo, _)) = run.runs();
        assert!(
            plus_lo <= 0.04 + 1e-9 && minus_lo <= 0.04 + 1e-9,
            "the wide piece may bound either side at 0.04: {plus_lo} {minus_lo}"
        );
    }

    /// A face's step off a NURBS image over its whole span, as topo's
    /// `chart_boundary` boxes it across `u`: its box (`Pcurve::chart_box`,
    /// the control hull) and its ends' places along the locus, the image's
    /// own end points.
    fn nurbs_step(points: &[(f64, f64)]) -> (ChartStep<f64>, f64) {
        use crate::pcurve_cache::Pcurve;
        use geom::NurbsCurve2;
        use geom_core::Point2;
        use geom_core::spline::KnotVector;
        use std::sync::Arc;
        let degree = points.len() - 1;
        let knots = [vec![0.0; degree + 1], vec![1.0; degree + 1]].concat();
        let image = Pcurve::General(Arc::new(
            NurbsCurve2::new(
                KnotVector::clamped(knots, degree).unwrap(),
                points.iter().map(|&(u, v)| Point2::new(u, v)).collect(),
                vec![1.0; points.len()],
            )
            .unwrap(),
        ));
        let b = image.chart_box(0.0, 1.0);
        let (p, q) = (image.eval(0.0), image.eval(1.0));
        // The image's farthest place along the locus, sampled: where its
        // curve reaches, not its box.
        let reach = (0..=1000)
            .map(|i| image.eval(f64::from(i) / 1000.0).y)
            .fold(f64::NEG_INFINITY, f64::max);
        let step = ChartStep {
            across: (b.u_min, b.u_max),
            along: (b.v_min, b.v_max),
            ends: loop_ends((p.y, q.y), true),
            pieces: Vec::new(),
            edge: None,
        };
        (step, reach)
    }

    /// The face of [`a_box_covers_only_between_its_curves_ends`]'s first
    /// pose: a whole-turn band over `v ∈ [−1, 2]` with a strip cut out
    /// over `u ∈ [0.3, 0.5]`, and two holes on the ruling's minus side,
    /// over `u ∈ [−0.4, −0.3]`: one over `v ∈ [−0.5, ≈0.5]`, its top a
    /// curve `top`, one over `v ∈ [0.55, 1.5]`.
    fn two_holes(top: ChartStep<f64>) -> ChartBoundary<f64> {
        use core::f64::consts::TAU;
        let step = |across, along, travel| chart_step(across, along, travel, Vec::new());
        ChartBoundary {
            loops: vec![
                vec![
                    step((0.5, TAU + 0.3), (-1.0, -1.0), 0.0),
                    step((0.3, 0.3), (-1.0, 2.0), 3.0),
                    step((0.5, TAU + 0.3), (2.0, 2.0), 0.0),
                    step((0.5, 0.5), (-1.0, 2.0), -3.0),
                ],
                vec![
                    step((-0.4, -0.3), (-0.5, -0.5), 0.0),
                    step((-0.3, -0.3), (-0.5, 0.5), 1.0),
                    top,
                    step((-0.4, -0.4), (-0.5, 0.5), -1.0),
                ],
                vec![
                    step((-0.4, -0.3), (0.55, 0.55), 0.0),
                    step((-0.3, -0.3), (0.55, 1.5), 0.95),
                    step((-0.4, -0.3), (1.5, 1.5), 0.0),
                    step((-0.4, -0.4), (0.55, 1.5), -0.95),
                ],
            ],
            across_periodic: true,
            along: AlongDomain::Hull,
            along_tol: 1e-9,
            left_is_plus: false,
            locus_runs: vec![(0.0, 1.0)],
        }
    }

    /// **A box covers only between its curve's ends** (delta review 6's
    /// P1, and its twin on the locus). A box's extent along the locus is an
    /// outer bound, the control hull, which over-states where the curve
    /// stands wherever its control points reach past it.
    ///
    /// - Off the locus: a band whose minus side holds two holes, the first
    ///   topped by a quadratic from `(−0.3, 0.5)` through `(−0.35, 0.56)` to
    ///   `(−0.4, 0.5)`, which peaks at `v = 0.53` while its box reaches
    ///   0.56. Over `v ∈ (0.53, 0.55)`, between the holes, nothing bounds
    ///   the minus side within the quarter turn, so its `hi` reads the cap,
    ///   and against a partner holding the minus side to 1.0 the pair's far
    ///   end reaches 1.0.
    /// - On the locus: a wall holding the plus side, whose edge on the
    ///   ruling runs down from `v = 1` to 0.7, bows 0.05 onto the minus side
    ///   to 0.6, and runs on down the ruling to 0 as a cubic, monotone along
    ///   it, whose control points reach 0.7. Over `(0.6, 0.7)` the face
    ///   stands on the minus side, so that side's `hi` reaches the bow.
    ///
    /// Red where a step covers its box's extent along the locus: the first
    /// minus side reads the holes' 0.4, and the second reads Zero.
    #[test]
    fn a_box_covers_only_between_its_curves_ends() {
        use core::f64::consts::FRAC_PI_2;
        let band = band();
        let read = |b: &ChartBoundary<f64>| {
            FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), b, (0.0, 1.0), band).unwrap()
        };
        let (top, peak) = nurbs_step(&[(-0.3, 0.5), (-0.35, 0.56), (-0.4, 0.5)]);
        assert!(top.along.1 > peak + 0.02, "the box over-states the curve");
        let holed = read(&two_holes(top));
        let (_, (_, minus_hi)) = holed.runs();
        assert!(
            minus_hi >= FRAC_PI_2 - 1e-9,
            "between the holes the minus side runs to the cap: {minus_hi}"
        );
        let mut half = wall_boundary((-1.0, 0.0), false);
        half.locus_runs = vec![(0.0, 1.0)];
        let locus = RunLocus {
            across: Vec3::new(0.0, 1.0, 0.0),
        };
        let shared = shared_run((holed, read(&half)), &locus, band);
        let SharedRun::Arm(arm) = shared else {
            panic!("the pair's run is definite at both ends: {shared:?}");
        };
        let (_, far) = arm.beside().expect("the pair runs beside the locus");
        assert!(far.length() >= 1.0 - 1e-6, "the pair's far end: {far:?}");
        let (ruled, reach) = nurbs_step(&[(0.0, 0.6), (0.0, 0.55), (0.0, 0.7), (0.0, 0.0)]);
        assert!(
            ruled.along.1 > reach + 0.05 && ruled.across == (0.0, 0.0),
            "the box on the ruling over-states the curve along it"
        );
        let step = |across, along, travel| chart_step(across, along, travel, Vec::new());
        let mut bowed = wall_boundary((0.0, 0.3), false);
        bowed.loops[0].pop();
        bowed.loops[0].extend([
            step((0.0, 0.0), (0.7, 1.0), -0.3),
            step((-0.05, 0.0), (0.6, 0.7), -0.1),
            ruled,
        ]);
        bowed.locus_runs = vec![(0.0, 1.0)];
        let (_, (_, minus_hi)) = read(&bowed).runs();
        assert!(
            minus_hi >= 0.05,
            "over (0.6, 0.7) the face bows onto the minus side: {minus_hi}"
        );
    }

    /// **A pair that may be a seam's two sides, unmatched, covers nothing**
    /// (delta review 6's P3): a whole-turn wall seamed on the ruling, whose
    /// seam's two sides box a little wider than the slack, so they are not
    /// matched. Each may be no boundary, so neither covers a side, and both
    /// sides run to the cap; matched, they bound no run and read the same.
    /// Red where an unmatched pair reads as two steps on the locus holding
    /// opposite sides, and each side reads Zero.
    #[test]
    fn an_unmatched_seam_pair_covers_nothing() {
        use core::f64::consts::{FRAC_PI_2, TAU};
        let band = band();
        let slack = chord_slack(band.zero(), 1.0).unwrap();
        let w = 0.6 * slack;
        let mut b = wall_boundary((0.0, TAU), false);
        b.loops[0][2].across = (TAU - w, TAU + w);
        b.loops[0][3].across = (-w, w);
        b.locus_runs = vec![(0.0, 1.0)];
        let mut matched = wall_boundary((0.0, TAU), false);
        matched.locus_runs = vec![(0.0, 1.0)];
        for (what, b) in [("unmatched", b), ("matched", matched)] {
            let ((_, plus_hi), (_, minus_hi)) =
                FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), &b, (0.0, 1.0), band)
                    .unwrap()
                    .runs();
            assert!(
                plus_hi >= FRAC_PI_2 - 1e-9 && minus_hi >= FRAC_PI_2 - 1e-9,
                "{what}: both sides run to the cap: {plus_hi} {minus_hi}"
            );
        }
    }

    /// **A step wholly off the run along the locus is not read** (delta
    /// review 6's P4): a helical step winding seventy turns, far along the
    /// axis from the run, bounds none of its first exits, and the run's
    /// far end reads as the wall's without it. Red where every box is placed round
    /// the turn before its place along the locus is read, and the helix's
    /// turns refuse the reading.
    #[test]
    fn a_step_wholly_off_the_run_along_the_locus_is_not_read() {
        use core::f64::consts::TAU;
        let band = band();
        let mut b = wall_boundary((-0.5, 0.5), false);
        b.locus_runs = vec![(0.0, 1.0)];
        let plain = FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), &b, (0.0, 1.0), band)
            .unwrap()
            .runs();
        b.loops.push(vec![chart_step(
            (0.0, 70.0 * TAU),
            (5.0, 6.0),
            1.0,
            Vec::new(),
        )]);
        let read = FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), &b, (0.0, 1.0), band);
        // Its `hi` is the wall's. Its `lo` may read nearer: the helix
        // moves the boundary's hull along the locus, so the wall's top rim
        // is no longer a point at the hull's end, and reaching the locus,
        // it reads Zero there, which only refuses.
        let his = |r: ((f64, f64), (f64, f64))| (r.0.1, r.1.1);
        assert!(
            matches!(read, Ok(ref run) if his(run.runs()) == his(plain)),
            "the helix far off bounds no run: {:?} against {plain:?}",
            read.as_ref().map(FaceRun::runs)
        );
    }

    /// **A seam is matched only where both its sides are the whole of one
    /// stretch** (delta review 7's P1). A face on a cylinder lifted over
    /// `u ∈ [−0.1, 2π − 0.1]`, its one loop the polygon
    /// `(−0.1, −1) → (2π − 0.5, −1) → (2π − 0.5, 1.1) → (2π − 0.1, 1.1) →
    /// (2π − 0.1, 1.3) → (0.2, 1.3) → (0.2, 1.05) → (−0.1, 1.05) → (−0.1, −1)`.
    /// Its last edge `E1` runs down `u = −0.1` over `v ∈ [−1, 1.05]`, a cubic
    /// monotone along it whose box reaches `v ≈ 1.39`. Its edge `E2` runs up
    /// the same line a turn on, over `v ∈ [1.1, 1.3]`. The curves share no
    /// place, so both are boundaries, though their boxes overlap along. Read
    /// across the ruling `u = 0` over `v ∈ [0, 1]`, the minus side's first
    /// exit is E1, 0.1 off it everywhere, so `lo` there is at most 0.1,
    /// with E1 curved or straight; E2 stands off the run, so it is no
    /// partner. Two sides a turn apart sharing only part of their stretches
    /// over the run are not matched, and the first still bounds `lo`. Red
    /// where a seam is matched on the boxes' extent along the locus and
    /// dropped from `lo`, with a step off the runs a partner (the first),
    /// or on its own (the second): each reads 0.5.
    #[test]
    fn a_seam_is_matched_only_where_both_sides_are_one_stretch() {
        use core::f64::consts::TAU;
        let band = band();
        let s = |across, along, travel| chart_step(across, along, travel, Vec::new());
        let scale = |x: f64| -1.0 + x / 0.6 * 2.05;
        let (e1, e1_reach) = nurbs_step(&[
            (-0.1, scale(0.6)),
            (-0.1, scale(0.55)),
            (-0.1, scale(0.7)),
            (-0.1, scale(0.0)),
        ]);
        assert!(
            e1_reach <= 1.05 + 1e-9 && e1.along.1 > 1.3,
            "E1 monotone, its box past E2's"
        );
        let face = |e1: ChartStep<f64>| ChartBoundary {
            loops: vec![vec![
                s((-0.1, TAU - 0.5), (-1.0, -1.0), 0.0),
                s((TAU - 0.5, TAU - 0.5), (-1.0, 1.1), 2.1),
                s((TAU - 0.5, TAU - 0.1), (1.1, 1.1), 0.0),
                s((TAU - 0.1, TAU - 0.1), (1.1, 1.3), 0.2),
                s((0.2, TAU - 0.1), (1.3, 1.3), 0.0),
                s((0.2, 0.2), (1.05, 1.3), -0.25),
                s((-0.1, 0.2), (1.05, 1.05), 0.0),
                e1,
            ]],
            across_periodic: true,
            along: AlongDomain::Hull,
            along_tol: 1e-9,
            left_is_plus: false,
            locus_runs: vec![(0.0, 1.0)],
        };
        for (what, e1) in [
            ("curved", e1),
            ("straight", s((-0.1, -0.1), (-1.0, 1.05), -2.05)),
        ] {
            let run =
                FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), &face(e1), (0.0, 1.0), band).unwrap();
            let (_, (minus_lo, _)) = run.runs();
            assert!(
                minus_lo <= 0.1 + 1e-9,
                "{what} E1 bounds the minus side at 0.1: lo {minus_lo}"
            );
        }
        // Two sides a turn apart over the run, sharing only part of their
        // stretches: down `u = −0.1` over `[0, 0.6]` and up `u = 2π − 0.1`
        // over `[0.3, 1]`, with a wall 0.5 off the ruling on the minus side.
        // They are not matched, rather than split, so the first still
        // bounds `lo` at 0.1.
        let partly = ChartBoundary {
            loops: vec![vec![
                s((-0.1, TAU - 0.1), (0.0, 0.0), 0.0),
                s((TAU - 0.1, TAU - 0.1), (0.3, 1.0), 0.7),
                s((-0.1, TAU - 0.1), (1.0, 1.0), 0.0),
                s((-0.1, -0.1), (0.0, 0.6), -0.6),
                s((TAU - 0.5, TAU - 0.5), (0.0, 1.0), 1.0),
            ]],
            ..face(s((-0.1, -0.1), (-1.0, 1.05), -2.05))
        };
        let (_, (minus_lo, _)) =
            FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), &partly, (0.0, 1.0), band)
                .unwrap()
                .runs();
        assert!(
            minus_lo <= 0.1 + 1e-9,
            "sides partly shared bound the minus side at 0.1: lo {minus_lo}"
        );
    }

    /// **An edge's two uses on the face are a seam a turn apart, and a slit
    /// at one place**: a whole-turn wall seamed on the ruling, its seam's
    /// two sides naming one edge ([`ChartStep::edge`]), one side's ends
    /// read a rounding off the other's. Named, they are matched whatever
    /// their ends read, so the wall runs the quarter turn both ways, as an
    /// unseamed wall does. Two uses of one edge at one place, `u = 0.3`, are
    /// a slit, a boundary on both sides, which bounds the plus side there.
    /// Red where the seam is matched only on its ends' places, and reads
    /// Zero; and where a slit is read as a seam, and runs to the cap.
    #[test]
    fn an_edges_two_uses_are_a_seam_a_turn_apart_and_a_slit_at_one_place() {
        use core::f64::consts::{FRAC_PI_2, TAU};
        let band = band();
        let read = |b: &ChartBoundary<f64>| {
            FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), b, (0.0, 1.0), band)
                .unwrap()
                .runs()
        };
        let mut seamed = wall_boundary((0.0, TAU), false);
        seamed.locus_runs = vec![(0.0, 1.0)];
        seamed.loops[0][2].edge = Some(7);
        seamed.loops[0][3].edge = Some(7);
        seamed.loops[0][3].ends.0 += 4.0 * f64::EPSILON;
        let ((plus_lo, _), (minus_lo, _)) = read(&seamed);
        assert!(
            plus_lo >= FRAC_PI_2 - 1e-9 && minus_lo >= FRAC_PI_2 - 1e-9,
            "a named seam bounds no run: {plus_lo} {minus_lo}"
        );
        let mut slit = wall_boundary((-0.5, 0.5), false);
        slit.locus_runs = vec![(0.0, 1.0)];
        let step = |travel| chart_step((0.3, 0.3), (0.2, 0.8), travel, Vec::new());
        slit.loops.push(vec![
            ChartStep {
                edge: Some(3),
                ..step(0.6)
            },
            ChartStep {
                edge: Some(3),
                ..step(-0.6)
            },
        ]);
        let ((plus_lo, _), _) = read(&slit);
        assert!(
            (plus_lo - 0.3).abs() < 1e-9,
            "a slit bounds the plus side at 0.3: {plus_lo}"
        );
    }

    fn line_run(a: &Cover<f64>, b: &Cover<f64>) -> SharedRun<f64> {
        let line = Line {
            origin: Point3::new(0.0, 0.0, 0.0),
            dir: UnitVec3::exact_z(),
        };
        let across = RunLocus::line(line, Vec3::new(1.0, 0.0, 0.0));
        let t = across.across;
        shared_run(
            (
                FaceRun::of_support(a, t, 0.0),
                FaceRun::of_support(b, t, 0.0),
            ),
            &across,
            band(),
        )
    }

    /// Two faces each running off the line on its own side meet only on
    /// it; two running off it on one side share the lesser run; a sliver
    /// shared run is in band.
    #[test]
    fn the_run_is_the_lesser_on_a_side_and_the_greater_of_the_sides() {
        let up = slab([0.0, 0.0, -1.0], [0.0, 0.5, 1.0]);
        let down = slab([0.0, -0.5, -1.0], [0.0, 0.0, 1.0]);
        let short_up = slab([0.0, 0.0, -1.0], [0.0, 0.2, 1.0]);
        assert!(matches!(
            line_run(&up, &down),
            SharedRun::Arm(arm) if arm.beside().is_none()
        ));
        match line_run(&up, &short_up) {
            SharedRun::Arm(arm) => {
                let (near, far) = arm.beside().expect("a definite run");
                assert!((near.length() - 0.2).abs() < 1e-12, "{near:?}");
                assert!((far.length() - 0.2).abs() < 1e-12, "{far:?}");
            }
            other => panic!("{other:?}"),
        }
        let s = 0.6 * band().escalate();
        let sliver = slab([0.0, -s, -1.0], [0.0, 0.0, 1.0]);
        let sliver_up = slab([0.0, -1.0, -1.0], [0.0, 0.0, 1.0]);
        assert!(
            matches!(line_run(&sliver, &sliver_up), SharedRun::InBand(_)),
            "a run of 0.6·Kε off the line is in band: {:?}",
            line_run(&sliver, &sliver_up)
        );
    }

    /// **An exact torus kiss reads Zero, not refusing on its boundaries'
    /// allowance**: two tori `R = 2, r = 0.5` about `z`, one centred at
    /// `z = 0` and one at `z = 1`, kissing along the circle `ρ = 2` at
    /// `z = 0.5`, where the meridian is radial. The lower torus's inner top
    /// patch, `v ∈ [π/2, π]`, and the upper's outer bottom patch,
    /// `v ∈ [−π/2, 0]`, end on that circle on opposite sides. Each one's
    /// step on the circle leaves it on its own side, the other side reads
    /// Zero, and their run is Zero: they meet only on the circle. A patch's
    /// radial row reads its whole tube, so the same patches read by their
    /// rows share the tube's radius, 0.5.
    #[test]
    fn an_exact_torus_kiss_meets_only_on_its_circle() {
        use core::f64::consts::{FRAC_PI_2, PI, TAU};
        let tol = Tol::witness();
        let band = band();
        let (big, small) = (2.0, 0.5);
        let widen = chord_slack(band.zero(), small).unwrap();
        let window = |(v0, v1): (f64, f64)| ParamWindow::new(v0 - widen, v1 + widen);
        let core = Core {
            axis: Line {
                origin: Point3::new(0.0, 0.0, 0.5),
                dir: UnitVec3::exact_z(),
            },
            radius: big,
        };
        let at = Point3::new(big, 0.0, 0.5);
        let locus = RunLocus::circle(core, at, Vec3::new(0.0, 0.0, 1.0));
        // The lower patch runs from `v = π/2` toward `π`, its `∂/∂v` there
        // `−r·ρ̂`; the upper from `−π/2` toward `0`, its `∂/∂v` there `r·ρ̂`.
        let lower = FaceRun::of_chart(
            Vec3::new(-small, 0.0, 0.0),
            &patch_boundary((FRAC_PI_2, PI)),
            (FRAC_PI_2, small),
            band,
        )
        .unwrap();
        let upper = FaceRun::of_chart(
            Vec3::new(small, 0.0, 0.0),
            &patch_boundary((-FRAC_PI_2, 0.0)),
            (-FRAC_PI_2, small),
            band,
        )
        .unwrap();
        let read = shared_run((lower, upper), &locus, band);
        assert!(
            matches!(read, SharedRun::Arm(arm) if arm.beside().is_none()),
            "the kiss meets only on its circle: {read:?}"
        );
        let torus = |z: f64| geom::Surface::Torus {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, z),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            ring: geom::RingTorus::fixture(big, small, tol),
        };
        let patch = |z: f64, vs: (f64, f64)| {
            torus(z)
                .cover_over(ParamWindow::new(0.0, TAU), window(vs))
                .unwrap()
        };
        let radial = Vec3::new(1.0, 0.0, 0.0);
        let rows = shared_run(
            (
                FaceRun::of_radial_row(&patch(0.0, (FRAC_PI_2, PI)), core, radial),
                FaceRun::of_radial_row(&patch(1.0, (-FRAC_PI_2, 0.0)), core, radial),
            ),
            &locus,
            band,
        );
        match rows {
            SharedRun::Arm(arm) => {
                let (run, _) = arm.beside().expect("the rows read a definite run");
                assert!(
                    (run.length() - small).abs() < 1e-9,
                    "the rows read the tube's radius: {run:?}"
                );
            }
            other => panic!("the rows read {other:?}"),
        }
    }
    /// REVIEW PROBE D3-P1: a wall holding both sides of the ruling except
    /// over `v ∈ [0.4, 0.6]`, where a notch on the plus side has its edge
    /// lying along the ruling. Its first exit on the plus side is 0.5 over
    /// `[0, 0.4]` and `[0.6, 1]`, Zero over `[0.4, 0.6]`: an enclosure
    /// must hold 0.5 at hi. Paired with a face holding the plus side only
    /// (its boundary along the whole ruling), the pair shares a strip on
    /// the plus side, so the arm must not read LocusOnly.
    #[test]
    fn review_d3_p1_a_notch_along_the_locus_hides_the_run_beside_it() {
        let band = band();
        let read = |b: &ChartBoundary<f64>| {
            FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), b, (0.0, 1.0), band).unwrap()
        };
        let step = |across, along, travel| ChartStep {
            across,
            along,
            ends: d7_ends(along, travel),
            edge: None,
            pieces: Vec::new(),
        };
        let mut notched = wall_boundary((-0.5, 0.5), false);
        notched.loops = vec![vec![
            step((-0.5, 0.5), (0.0, 0.0), 0.0),
            step((0.5, 0.5), (0.0, 0.4), 0.4),
            step((0.0, 0.5), (0.4, 0.4), 0.0),
            step((0.0, 0.0), (0.4, 0.6), 0.2),
            step((0.0, 0.5), (0.6, 0.6), 0.0),
            step((0.5, 0.5), (0.6, 1.0), 0.4),
            step((-0.5, 0.5), (1.0, 1.0), 0.0),
            step((-0.5, -0.5), (0.0, 1.0), -1.0),
        ]];
        notched.locus_runs = vec![(0.0, 1.0)];
        let b = read(&notched);
        // The plus side holding only: a wall over u ∈ [0, 0.5] whose
        // left edge lies along the ruling, travelling down (face to its
        // left is increasing u under left_is_plus = false).
        let mut half = wall_boundary((0.0, 0.5), false);
        half.locus_runs = vec![(0.0, 1.0)];
        let a = read(&half);
        eprintln!("notched B runs {:?}", b.runs());
        eprintln!("half A runs {:?}", a.runs());
        let locus = RunLocus::line(
            Line {
                origin: Point3::new(0.0, 0.0, 0.0),
                dir: UnitVec3::exact_z(),
            },
            Vec3::new(0.0, 1.0, 0.0),
        );
        let shared = shared_run((a, b), &locus, band);
        eprintln!("shared {shared:?}");
        let ((_, plus_hi), _) = b.runs();
        if std::env::var("REVIEW_ASSERT").is_ok() {
            assert!(
                plus_hi >= 0.5 - 1e-9,
                "hi must hold the run over [0, 0.4]: {plus_hi}"
            );
            assert!(
                !matches!(shared, SharedRun::Arm(arm) if arm.beside().is_none()),
                "the pair shares a strip on the plus side: {shared:?}"
            );
        }
    }

    /// REVIEW PROBE D3-P2: a whole-turn wall, seam on the ruling at u = 0
    /// (chart u over (0, 2π)), whose bottom rim rises in a bump over
    /// u ∈ (2π − 0.3, 2π − 0.1) to v = 0.8: 0.1 to 0.3 rad on the minus
    /// side of the ruling. Over v ∈ (0, 0.8) the first exit toward
    /// decreasing u is the bump's near wall, 0.1. The enclosure's minus side
    /// must hold 0.1.
    #[test]
    fn review_d3_p2_a_bump_just_across_the_seam_is_read_on_its_own_side() {
        use core::f64::consts::TAU;
        let band = band();
        let step = |across, along, travel| ChartStep {
            across,
            along,
            ends: d7_ends(along, travel),
            edge: None,
            pieces: Vec::new(),
        };
        let mut wall = wall_boundary((0.0, TAU), true);
        let (b0, b1) = (TAU - 0.3, TAU - 0.1);
        wall.loops = vec![
            vec![
                step((0.0, b0), (0.0, 0.0), 0.0),
                step((b0, b0), (0.0, 0.8), 0.8),
                step((b0, b1), (0.8, 0.8), 0.0),
                step((b1, b1), (0.0, 0.8), -0.8),
                step((b1, TAU), (0.0, 0.0), 0.0),
            ],
            vec![step((0.0, TAU), (1.0, 1.0), 0.0)],
        ];
        wall.locus_runs = vec![(0.0, 1.0)];
        let run = FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), &wall, (0.0, 1.0), band).unwrap();
        eprintln!("bumped wall runs {:?}", run.runs());
        let (_, (minus_lo, _)) = run.runs();
        if std::env::var("REVIEW_ASSERT").is_ok() {
            assert!(
                minus_lo <= 0.1 + 1e-9,
                "the bump bounds the minus side at 0.1: {minus_lo}"
            );
        }
    }

    /// REVIEW PROBE D3-P3: P2's mirror, the bump over u ∈ (0.1, 0.3) on
    /// the plus side of the seam at the ruling. The plus side must hold 0.1.
    #[test]
    fn review_d3_p3_a_bump_just_past_the_seam_is_read_on_its_own_side() {
        use core::f64::consts::TAU;
        let band = band();
        let step = |across, along, travel| ChartStep {
            across,
            along,
            ends: d7_ends(along, travel),
            edge: None,
            pieces: Vec::new(),
        };
        let mut wall = wall_boundary((0.0, TAU), true);
        let (b0, b1) = (0.1, 0.3);
        wall.loops = vec![
            vec![
                step((0.0, b0), (0.0, 0.0), 0.0),
                step((b0, b0), (0.0, 0.8), 0.8),
                step((b0, b1), (0.8, 0.8), 0.0),
                step((b1, b1), (0.0, 0.8), -0.8),
                step((b1, TAU), (0.0, 0.0), 0.0),
            ],
            vec![step((0.0, TAU), (1.0, 1.0), 0.0)],
        ];
        wall.locus_runs = vec![(0.0, 1.0)];
        let run = FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), &wall, (0.0, 1.0), band).unwrap();
        eprintln!("mirrored bumped wall runs {:?}", run.runs());
        let ((plus_lo, _), _) = run.runs();
        if std::env::var("REVIEW_ASSERT").is_ok() {
            assert!(
                plus_lo <= 0.1 + 1e-9,
                "the bump bounds the plus side at 0.1: {plus_lo}"
            );
        }
    }

    /// REVIEW PROBE D4-P1 (the new `hi` against a step touching the locus):
    /// a wall over `v ∈ [0, 1]`, run `[0, 1]`, ruling at `u = 0`. Its plus
    /// side's far edge is `u = 0.3`, rising to `u = 0.6` over
    /// `v ∈ [0.3, 0.7]`. Its minus side's far edge is `u = −0.5`, with a bump
    /// over `v ∈ [0.3, 0.7]` rising to touch the ruling at `v = 0.5` only.
    /// At `v = 0.4` the bump stands at `u = −0.1`, so the ray toward plus
    /// exits at 0.6: the plus side's true first exit reaches 0.6, and `hi`
    /// must hold it. The bump's steps are recorded as far reach 0 on the
    /// plus side over their whole stretch, though they stand on the minus
    /// side there.
    #[test]
    fn review_d4_p1_a_touch_from_below_does_not_cap_the_plus_side() {
        let band = band();
        let step = |across, along, travel| ChartStep {
            across,
            along,
            ends: d7_ends(along, travel),
            edge: None,
            pieces: Vec::new(),
        };
        let mut b = wall_boundary((-0.5, 0.3), false);
        b.loops = vec![vec![
            step((-0.5, 0.3), (0.0, 0.0), 0.0),
            step((0.3, 0.3), (0.0, 0.3), 0.3),
            step((0.3, 0.6), (0.3, 0.3), 0.0),
            step((0.6, 0.6), (0.3, 0.7), 0.4),
            step((0.3, 0.6), (0.7, 0.7), 0.0),
            step((0.3, 0.3), (0.7, 1.0), 0.3),
            step((-0.5, 0.3), (1.0, 1.0), 0.0),
            step((-0.5, -0.5), (0.7, 1.0), -0.3),
            step((-0.5, 0.0), (0.5, 0.7), -0.2),
            step((-0.5, 0.0), (0.3, 0.5), -0.2),
            step((-0.5, -0.5), (0.0, 0.3), -0.3),
        ]];
        b.locus_runs = vec![(0.0, 1.0)];
        let run = FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), &b, (0.0, 1.0), band).unwrap();
        eprintln!("D4-P1 runs {:?}", run.runs());
        let ((_, plus_hi), _) = run.runs();
        if std::env::var("REVIEW_ASSERT").is_ok() {
            assert!(
                plus_hi >= 0.6 - 1e-9,
                "the plus side runs to 0.6 over v ∈ (0.3, 0.7): {plus_hi}"
            );
        }
    }

    /// REVIEW PROBE D4-P2 (the new `hi` against a step crossing at a run's
    /// end): a face whose top is an oblique edge from `(u, v) = (−0.2, 0.8)`
    /// to `(0.2, 1.2)`, crossing the ruling `u = 0` at `v = 1`, the run's
    /// end (run `[0, 1]`). Its plus side's far edge is `u = 0.3` below
    /// `v = 0.8` and `u = 0.6` above it. Over `v ∈ (0.8, 1)` the oblique
    /// edge stands on the minus side, so the ray toward plus exits at 0.6.
    /// `hi` on the plus side must hold 0.6; the oblique step is recorded as
    /// far reach 0.2 on the plus side over its whole stretch `(0.8, 1.2)`.
    /// The common shape: any face trimmed obliquely across the ruling.
    #[test]
    fn review_d4_p2_an_oblique_rim_at_the_runs_end_does_not_cap_the_far_side() {
        let band = band();
        let step = |across, along, travel, pieces| ChartStep {
            across,
            along,
            ends: d7_ends(along, travel),
            pieces: d7_pieces(pieces),
            edge: None,
        };
        let oblique = vec![
            ((0.1, 0.2), (1.1, 1.2)),
            ((0.0, 0.1), (1.0, 1.1)),
            ((-0.1, 0.0), (0.9, 1.0)),
            ((-0.2, -0.1), (0.8, 0.9)),
        ];
        let mut b = wall_boundary((-0.8, 0.6), false);
        b.loops = vec![vec![
            step((-0.8, 0.3), (0.0, 0.0), 0.0, vec![]),
            step((0.3, 0.3), (0.0, 0.8), 0.8, vec![]),
            step((0.3, 0.6), (0.8, 0.8), 0.0, vec![]),
            step((0.6, 0.6), (0.8, 1.2), 0.4, vec![]),
            step((0.2, 0.6), (1.2, 1.2), 0.0, vec![]),
            step((-0.2, 0.2), (0.8, 1.2), -0.4, oblique),
            step((-0.8, -0.2), (0.8, 0.8), 0.0, vec![]),
            step((-0.8, -0.8), (0.0, 0.8), -0.8, vec![]),
        ]];
        b.locus_runs = vec![(0.0, 1.0)];
        let run = FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), &b, (0.0, 1.0), band).unwrap();
        eprintln!("D4-P2 runs {:?}", run.runs());
        let ((_, plus_hi), _) = run.runs();
        if std::env::var("REVIEW_ASSERT").is_ok() {
            assert!(
                plus_hi >= 0.6 - 1e-9,
                "the plus side runs to 0.6 over v ∈ (0.8, 1): {plus_hi}"
            );
        }
    }

    /// REVIEW PROBE D4-P3 (a step's pieces lifted as one block, the
    /// step-scale twin of MAJOR-B): a periodic chart, ruling at `u = 0`, run
    /// `[0, 1]`. One step winds from `(0, 1)`, the run's end, round through
    /// the plus side to `(2π − 0.88, 0.5)`, which stands 0.78 to 0.98 rad
    /// off the ruling on the MINUS side, beside the run. The face's other
    /// minus boundary is a wall at `u = −1.2`. The minus side's first exit
    /// over `v ∈ (0.4, 0.6)` is at most 0.98, so `lo` must be at most
    /// 0.98; its last piece is read at the step's copy, `5.3` on the plus
    /// side, and the minus side never sees it.
    #[test]
    fn review_d4_p3_a_winding_steps_piece_past_the_seam_is_read_on_its_own_side() {
        use core::f64::consts::TAU;
        let band = band();
        let step = |across, along, travel, pieces| ChartStep {
            across,
            along,
            ends: d7_ends(along, travel),
            pieces: d7_pieces(pieces),
            edge: None,
        };
        let far = TAU - 0.98;
        let winding = vec![
            ((-0.05, 0.05), (0.95, 1.05)),
            ((0.05, 2.7), (0.6, 0.95)),
            ((2.7, far), (0.5, 0.6)),
            ((far, TAU - 0.78), (0.4, 0.6)),
        ];
        let mut b = wall_boundary((-1.2, 0.6), false);
        b.across_periodic = true;
        b.along = AlongDomain::Hull; // d8 port: runs imply Hull (S6)
        b.loops = vec![vec![
            step((-1.2, -1.2), (0.0, 1.2), -1.2, vec![]),
            step((-1.2, 0.6), (0.0, 0.0), 0.0, vec![]),
            step((0.6, 0.6), (0.0, 1.2), 1.2, vec![]),
            step((-0.05, TAU - 0.78), (0.4, 1.05), -0.5, winding),
        ]];
        b.locus_runs = vec![(0.0, 1.0)];
        let run = FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), &b, (0.0, 1.0), band).unwrap();
        eprintln!("D4-P3 runs {:?}", run.runs());
        let (_, (minus_lo, _)) = run.runs();
        if std::env::var("REVIEW_ASSERT").is_ok() {
            assert!(
                minus_lo <= 0.98 + 1e-9,
                "the winding step's last piece bounds the minus side at 0.98: {minus_lo}"
            );
        }
    }

    /// REVIEW PROBE D4-P4 (P1 carried to a silent LocusOnly): a wall over
    /// `u ∈ [−0.5, 0.3]`, `v ∈ [0, 1]`, run `[0, 1]`, whose minus-side
    /// boundary rises from `(−0.5, 0)` to touch the ruling at `(0, 0.5)`
    /// and falls back to `(−0.5, 1)`: it touches the ruling at one point
    /// and holds the plus side out to 0.3 over the whole run. Against a
    /// wall over `[0, 0.5]`, holding the plus side alone, the pair shares a
    /// strip 0.3 wide beside the ruling. The shared run must not read
    /// LocusOnly. Each touch step's box spans its stretch and reaches the
    /// locus, so the plus side reads far reach 0 over the whole run.
    #[test]
    fn review_d4_p4_a_touch_from_below_over_the_run_reads_no_locus_only() {
        let band = band();
        let step = |across, along, travel| ChartStep {
            across,
            along,
            ends: d7_ends(along, travel),
            edge: None,
            pieces: Vec::new(),
        };
        let mut touched = wall_boundary((-0.5, 0.3), false);
        touched.loops = vec![vec![
            step((-0.5, 0.3), (0.0, 0.0), 0.0),
            step((0.3, 0.3), (0.0, 1.0), 1.0),
            step((-0.5, 0.3), (1.0, 1.0), 0.0),
            step((-0.5, 0.0), (0.5, 1.0), -0.5),
            step((-0.5, 0.0), (0.0, 0.5), -0.5),
        ]];
        touched.locus_runs = vec![(0.0, 1.0)];
        let read = |b: &ChartBoundary<f64>| {
            FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), b, (0.0, 1.0), band).unwrap()
        };
        let b = read(&touched);
        eprintln!("D4-P4 touched runs {:?}", b.runs());
        let mut half = wall_boundary((0.0, 0.5), false);
        half.locus_runs = vec![(0.0, 1.0)];
        let a = read(&half);
        let locus = RunLocus::line(
            Line {
                origin: Point3::new(0.0, 0.0, 0.0),
                dir: UnitVec3::exact_z(),
            },
            Vec3::new(0.0, 1.0, 0.0),
        );
        let shared = shared_run((a, b), &locus, band);
        eprintln!("D4-P4 shared {shared:?}");
        if std::env::var("REVIEW_ASSERT").is_ok() {
            assert!(
                !matches!(shared, SharedRun::Arm(ref arm) if arm.beside().is_none()),
                "the pair shares a strip 0.3 wide on the plus side: {shared:?}"
            );
        }
    }

    fn d5_report(name: &str, b: &ChartBoundary<f64>) {
        let band = band();
        let run = FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), b, (0.0, 1.0), band).unwrap();
        eprintln!("{name} runs {:?}", run.runs());
        // Against a wall holding the minus side alone out to 1.0: the pair
        // shares a strip on the minus side whose width reaches 1.0 over
        // most of the run.
        let mut half = wall_boundary((-1.0, 0.0), false);
        half.locus_runs = vec![(0.0, 1.0)];
        let a = FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), &half, (0.0, 1.0), band).unwrap();
        eprintln!("{name} half runs {:?}", a.runs());
        let locus = RunLocus::line(
            Line {
                origin: Point3::new(0.0, 0.0, 0.0),
                dir: UnitVec3::exact_z(),
            },
            Vec3::new(0.0, 1.0, 0.0),
        );
        let shared = shared_run((a, run), &locus, band);
        eprintln!("{name} shared {shared:?}");
        let (_, (_, minus_hi)) = run.runs();
        if std::env::var("REVIEW_ASSERT").is_ok() {
            assert!(
                minus_hi >= core::f64::consts::FRAC_PI_2 - 1e-9,
                "{name}: the minus side runs to the cap away from the hole: {minus_hi}"
            );
        }
    }

    /// REVIEW PROBE D5-P1 (hi: a step that ends on the locus at a run's end
    /// is entered as a cover on the side it does not stand on). The strip's
    /// near edge `c1` runs from the run's end `(0, 0)` up to `(0.5, 1)`, on
    /// the plus side everywhere but its end piece. Its box reaches the locus,
    /// so the minus side is handed far reach 0 over the whole run, the
    /// stretch is "covered", and `hi` is the hole's 0.4, not the cap.
    #[test]
    fn review_d5_p1_a_step_from_the_runs_end_covers_the_far_side_at_zero() {
        let pieces = (0..16)
            .map(|i| {
                let (s0, s1) = (f64::from(i) / 16.0, f64::from(i + 1) / 16.0);
                ((0.5 * s0, 0.5 * s1), (s0, s1))
            })
            .collect::<Vec<_>>();
        d5_report(
            "D5-P1",
            &strip_cut(ChartStep {
                across: (0.0, 0.5),
                along: (0.0, 1.0),
                ends: d7_ends((0.0, 1.0), 1.0),
                edge: None,
                pieces: d7_pieces(pieces),
            }),
        );
    }

    /// REVIEW PROBE D5-P2 (the same through a touch): `c1` bulges from
    /// `(0.3, 0)` in to touch the ruling at `(0, 0.5)` and out to `(0.3, 1)`,
    /// two steps, each a box `[0, 0.3]` reaching the locus. Each hands the
    /// minus side far reach 0 over its stretch, so `hi` is the hole's 0.4.
    #[test]
    fn review_d5_p2_a_touch_from_the_plus_side_covers_the_minus_side_at_zero() {
        use core::f64::consts::TAU;
        let step = |across, along, travel| ChartStep {
            across,
            along,
            ends: d7_ends(along, travel),
            edge: None,
            pieces: Vec::new(),
        };
        let mut b = strip_cut(step((0.0, 0.3), (0.0, 0.5), 0.5));
        // The bulge's second half, and the strip's far edge bulging with it.
        b.loops[0].insert(2, step((0.0, 0.3), (0.5, 1.0), 0.5));
        b.loops[0][3] = step((0.7, TAU + 0.3), (1.0, 1.0), 0.0);
        b.loops[0][4] = step((0.2, 0.5), (0.0, 1.0), -1.0);
        d5_report("D5-P2", &b);
    }

    /// REVIEW PROBE D5-P3 (lo: a piece is lifted to its nearest copy only,
    /// where its step is lifted to every copy within the quarter turn). A
    /// step from the run's start `(0, 0)` winding once round to `(2π, 1)`,
    /// the run's end, with a middle piece whose box is `[0.04, 2π − 0.04]`
    /// over `v ∈ [0.05, 0.95]`: it may stand at `2π − 0.04 ≡ −0.04`, on the
    /// minus side, inside the run.
    /// The step's box straddles the locus at both of its copies, so only
    /// `crossing` reads it there, and `crossing` places the wide piece at its
    /// nearest copy alone, on the plus side. No other step bounds the minus
    /// side, so `lo` there reads the cap, above the 0.04 the piece allows.
    /// (A piece that wide needs a coarse box or a step cut in few pieces.)
    #[test]
    fn review_d5_p3_a_wide_piece_is_read_at_its_nearest_copy_alone() {
        use core::f64::consts::TAU;
        let band = band();
        let pieces = vec![
            ((-0.05, 0.05), (0.0, 0.05)),
            ((0.04, TAU - 0.04), (0.05, 0.95)),
            ((TAU - 0.05, TAU + 0.05), (0.95, 1.0)),
        ];
        let b = ChartBoundary {
            loops: vec![vec![ChartStep {
                across: (-0.05, TAU + 0.05),
                along: (0.0, 1.0),
                ends: d7_ends((0.0, 1.0), 1.0),
                edge: None,
                pieces: d7_pieces(pieces),
            }]],
            across_periodic: true,
            along: AlongDomain::Hull, // d8 port: runs imply Hull (S6)
            along_tol: 1e-9,
            left_is_plus: false,
            locus_runs: vec![(0.0, 1.0)],
        };
        let run = FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), &b, (0.0, 1.0), band).unwrap();
        eprintln!("D5-P3 runs {:?}", run.runs());
        let (_, (minus_lo, _)) = run.runs();
        if std::env::var("REVIEW_ASSERT").is_ok() {
            assert!(
                minus_lo <= 0.04 + 1e-9,
                "the wide piece may bound the minus side at 0.04: {minus_lo}"
            );
        }
    }
    // ---------------------------------------------------------------
    // REVIEW PROBES, delta review 6 (head 280418bf52).
    // ---------------------------------------------------------------

    /// A whole-turn band over `v ∈ [−1, 2]`, read across its ruling at
    /// `u = 0` over the run `[0, 1]`, with a strip cut out over
    /// `u ∈ [0.3, 0.5]` on the plus side, so the face runs from `0.5` the
    /// long way round to `0.3`: nothing bounds its minus side within the
    /// quarter turn but two holes over `u ∈ [−0.4, −0.3]`, hole A over
    /// `v ∈ [−0.5, 0.5]` with a curved top whose BOX reaches `top_box`,
    /// and hole B over `v ∈ [0.55, 1.5]`.
    fn d6_two_holes(top_box: f64) -> ChartBoundary<f64> {
        use core::f64::consts::TAU;
        let step = |across, along, travel| ChartStep {
            across,
            along,
            ends: d7_ends(along, travel),
            edge: None,
            pieces: Vec::new(),
        };
        ChartBoundary {
            loops: vec![
                vec![
                    step((0.5, TAU + 0.3), (-1.0, -1.0), 0.0),
                    step((0.3, 0.3), (-1.0, 2.0), 3.0),
                    step((0.5, TAU + 0.3), (2.0, 2.0), 0.0),
                    step((0.5, 0.5), (-1.0, 2.0), -3.0),
                ],
                vec![
                    step((-0.4, -0.3), (-0.5, -0.5), 0.0),
                    step((-0.3, -0.3), (-0.5, 0.5), 1.0),
                    // The curved top: its curve peaks at v = 0.53, its
                    // box (the control hull) at `top_box`.
                    step((-0.4, -0.3), (0.5, top_box), 0.0),
                    step((-0.4, -0.4), (-0.5, 0.5), -1.0),
                ],
                vec![
                    step((-0.4, -0.3), (0.55, 0.55), 0.0),
                    step((-0.3, -0.3), (0.55, 1.5), 0.95),
                    step((-0.4, -0.3), (1.5, 1.5), 0.0),
                    step((-0.4, -0.4), (0.55, 1.5), -0.95),
                ],
            ],
            across_periodic: true,
            along: AlongDomain::Hull,
            along_tol: 1e-9,
            left_is_plus: false,
            locus_runs: vec![(0.0, 1.0)],
        }
    }

    /// REVIEW PROBE D6-P1: **a box wholly on a side covers a stretch its
    /// step does not stand over.** `Pcurve::chart_box` is conservative: a
    /// NURBS image's box is its control hull, which over-states the curve's
    /// extent ALONG the locus wherever the curve turns back along it. A
    /// quadratic top from `(−0.3, 0.5)` through control `(−0.35, 0.56)` to
    /// `(−0.4, 0.5)` peaks at `v = 0.53`, and its box reaches `0.56`. Over
    /// `v ∈ (0.53, 0.55)`, between the holes, nothing bounds the minus side
    /// within the quarter turn: the first exit there is the cap, π/2. The
    /// box's along extent closes the covers over the whole run, so `hi`
    /// reads the holes' 0.4: too narrow. Against a partner holding the
    /// minus side to 1.0, the pair's far end reads 0.4 where it is 1.0.
    #[test]
    fn review_d6_p1_a_boxs_along_overreach_covers_a_gap_between_two_holes() {
        use crate::pcurve_cache::Pcurve;
        use core::f64::consts::FRAC_PI_2;
        use geom::NurbsCurve2;
        use geom_core::Point2;
        use geom_core::spline::KnotVector;
        use std::sync::Arc;
        let top = Pcurve::General(Arc::new(
            NurbsCurve2::new(
                KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
                vec![
                    Point2::new(-0.3, 0.5),
                    Point2::new(-0.35, 0.56),
                    Point2::new(-0.4, 0.5),
                ],
                vec![1.0; 3],
            )
            .unwrap(),
        ));
        let b = top.chart_box(0.0, 1.0);
        let peak = (0..=1000)
            .map(|i| top.eval(f64::from(i) / 1000.0).y)
            .fold(f64::NEG_INFINITY, f64::max);
        eprintln!(
            "D6-P1 chart_box v [{}, {}], curve's v peak {peak}",
            b.v_min, b.v_max
        );
        let band = band();
        let read = |b: &ChartBoundary<f64>| {
            FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), b, (0.0, 1.0), band).unwrap()
        };
        let boxed = read(&d6_two_holes(b.v_max));
        let tight = read(&d6_two_holes(peak));
        eprintln!(
            "D6-P1 runs, top boxed to {}: {:?}; boxed to its peak {peak}: {:?}",
            b.v_max,
            boxed.runs(),
            tight.runs()
        );
        let mut half = wall_boundary((-1.0, 0.0), false);
        half.locus_runs = vec![(0.0, 1.0)];
        let partner = read(&half);
        let locus = RunLocus {
            across: Vec3::new(0.0, 1.0, 0.0),
        };
        let shared = shared_run((boxed, partner), &locus, band);
        eprintln!("D6-P1 partner {:?}, shared {shared:?}", partner.runs());
        if std::env::var("REVIEW_ASSERT").is_ok() {
            assert!(b.v_max > peak + 0.02, "the box over-states the curve along");
            let (_, (_, minus_hi)) = boxed.runs();
            assert!(
                minus_hi >= FRAC_PI_2 - 1e-9,
                "between the holes the minus side runs to the cap: hi {minus_hi}"
            );
            if let SharedRun::Arm(arm) = shared
                && let Some((_, far)) = arm.beside()
            {
                assert!(far.length() >= 1.0 - 1e-6, "the pair's far end: {far:?}");
            }
        }
    }

    /// REVIEW PROBE D6-P2: `copies_within` against a brute force over
    /// ±200 turns: every turn whose copy stands within `reach` is read, and
    /// the nearest is the brute force's.
    #[test]
    fn review_d6_p2_copies_within_reads_every_copy_within_reach() {
        use core::f64::consts::{FRAC_PI_2, TAU};
        let mut seed = 0x9E37_79B9_7F4A_7C15_u64;
        let mut next = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed >> 11) as f64 / (1u64 << 53) as f64
        };
        let mut misses = 0;
        for _ in 0..20_000 {
            let lo = (next() - 0.5) * 60.0 * TAU;
            let hi = lo + next().powi(3) * 40.0 * TAU;
            let at = (next() - 0.5) * 8.0 * TAU;
            let reach = if next() < 0.3 { 0.0 } else { FRAC_PI_2 };
            let Some(copies) = copies_within((lo, hi), at, true, reach) else {
                continue;
            };
            let dist = |k: i32| {
                let s = f64::from(k) * TAU;
                (lo + s - at).max(at - hi - s).max(0.0)
            };
            let best = (-200..=200).map(dist).fold(f64::INFINITY, f64::min);
            let want: Vec<i32> = (-200..=200).filter(|&k| dist(k) <= reach).collect();
            let got: Vec<i32> = copies.iter().map(|s| (s / TAU).round() as i32).collect();
            let ok = want.iter().all(|k| got.contains(k)) && (dist(got[0]) - best).abs() < 1e-9;
            if !ok {
                misses += 1;
                if misses < 5 {
                    eprintln!(
                        "D6-P2 miss: box ({lo}, {hi}) at {at} reach {reach}: want {want:?} got {got:?}"
                    );
                }
            }
        }
        eprintln!("D6-P2 misses {misses}");
        if std::env::var("REVIEW_ASSERT").is_ok() {
            assert_eq!(misses, 0);
        }
    }

    /// REVIEW PROBE D6-P3 (NOTE): a whole-turn wall seamed ON the ruling
    /// whose seam sides box a little wider than the slack, so
    /// `seam_sides` leaves them unmatched. `seam_sides`'s doc says an
    /// unmatched pair "only reads the run shorter"; on the locus the two
    /// read as steps holding opposite sides, and each side reads (0, 0)
    /// where the wall runs to the cap both ways.
    #[test]
    fn review_d6_p3_an_unmatched_seam_on_the_locus_reads_both_sides_zero() {
        use core::f64::consts::TAU;
        let band = band();
        let slack = chord_slack(band.zero(), 1.0).unwrap();
        let w = 0.6 * slack;
        let mut b = wall_boundary((0.0, TAU), false);
        b.loops[0][2].across = (TAU - w, TAU + w);
        b.loops[0][3].across = (-w, w);
        b.locus_runs = vec![(0.0, 1.0)];
        let run = FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), &b, (0.0, 1.0), band).unwrap();
        let mut matched = wall_boundary((0.0, TAU), false);
        matched.locus_runs = vec![(0.0, 1.0)];
        let m = FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), &matched, (0.0, 1.0), band).unwrap();
        eprintln!(
            "D6-P3 slack {slack}: unmatched {:?}; matched {:?}",
            run.runs(),
            m.runs()
        );
        if std::env::var("REVIEW_ASSERT").is_ok() {
            let ((_, plus_hi), (_, minus_hi)) = run.runs();
            assert!(plus_hi > 1.0 && minus_hi > 1.0, "{:?}", run.runs());
        }
    }

    /// REVIEW PROBE D6-P4 (NOTE): a helical step winding seventy turns
    /// in one edge, far along the axis from the run, refuses the whole
    /// reading past `MOST_COPIES`, though it bounds nothing near the
    /// locus.
    #[test]
    fn review_d6_p4_a_long_helix_far_from_the_run_refuses_the_reading() {
        use core::f64::consts::TAU;
        let band = band();
        let mut b = wall_boundary((-0.5, 0.5), false);
        b.locus_runs = vec![(0.0, 1.0)];
        b.loops.push(vec![ChartStep {
            across: (0.0, 70.0 * TAU),
            along: (5.0, 6.0),
            ends: d7_ends((5.0, 6.0), 1.0),
            edge: None,
            pieces: Vec::new(),
        }]);
        let read = FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), &b, (0.0, 1.0), band);
        eprintln!("D6-P4 {:?}", read.as_ref().map(FaceRun::runs));
    }

    /// d7 port: a straight step's ends from its box along and its travel.
    fn d7_ends(along: (f64, f64), travel: f64) -> (f64, f64) {
        if travel >= 0.0 {
            (along.0, along.0 + travel)
        } else {
            (along.1, along.1 + travel)
        }
    }

    /// d7 port: pieces as straight runs, their ends their box along.
    fn d7_pieces(p: Vec<((f64, f64), (f64, f64))>) -> Vec<ChartPiece<f64>> {
        p.into_iter()
            .map(|(across, along)| ChartPiece {
                across,
                along,
                ends: along,
            })
            .collect()
    }

    /// REVIEW PROBE D7-P1: **a seam match reads the boxes' along extent, an
    /// outer bound, and a matched pair is dropped from `lo` as well as from
    /// cover.** A face on a cylinder lifted over `u ∈ [−0.1, 2π − 0.1]`, its
    /// one loop the simple polygon
    /// `(−0.1,−1) → (2π−0.5,−1) → (2π−0.5,1.1) → (2π−0.1,1.1) → (2π−0.1,1.3)
    /// → (0.2,1.3) → (0.2,1.05) → (−0.1,1.05) → (−0.1,−1)`.
    /// Its last edge `E1` runs down the line `u = −0.1` over `v ∈ [−1, 1.05]`
    /// as a cubic monotone along it whose control points reach `v ≈ 1.39`
    /// (the shape of the PR's own `ruled` pin); its edge `E2` runs up the
    /// same line, lifted to `2π − 0.1`, over `v ∈ [1.1, 1.3]`. The two curves
    /// share no place (E1 tops out at 1.05), so both are real boundaries, but
    /// their boxes overlap along on `(1.1, 1.3)`, so `seam_sides` matches
    /// them and `of_chart` drops E1. Read across the ruling `u = 0` over
    /// `v ∈ [0, 1]`, the minus side's first exit is E1, at 0.1, everywhere;
    /// the reading's minus `lo` is the next edge's 0.5.
    #[test]
    fn review_d7_p1_a_seam_match_on_the_box_drops_a_real_boundary_from_lo() {
        use core::f64::consts::TAU;
        let band = band();
        let s = |across, along, travel| chart_step(across, along, travel, Vec::new());
        let scale = |x: f64| -1.0 + x / 0.6 * 2.05;
        let (e1, e1_reach) = nurbs_step(&[
            (-0.1, scale(0.6)),
            (-0.1, scale(0.55)),
            (-0.1, scale(0.7)),
            (-0.1, scale(0.0)),
        ]);
        let face = |e1: ChartStep<f64>| ChartBoundary {
            loops: vec![vec![
                s((-0.1, TAU - 0.5), (-1.0, -1.0), 0.0),
                s((TAU - 0.5, TAU - 0.5), (-1.0, 1.1), 2.1),
                s((TAU - 0.5, TAU - 0.1), (1.1, 1.1), 0.0),
                s((TAU - 0.1, TAU - 0.1), (1.1, 1.3), 0.2),
                s((0.2, TAU - 0.1), (1.3, 1.3), 0.0),
                s((0.2, 0.2), (1.05, 1.3), -0.25),
                s((-0.1, 0.2), (1.05, 1.05), 0.0),
                e1,
            ]],
            across_periodic: true,
            along: AlongDomain::Hull,
            along_tol: 1e-9,
            left_is_plus: false,
            locus_runs: vec![(0.0, 1.0)],
        };
        let read = |b: &ChartBoundary<f64>| {
            FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), b, (0.0, 1.0), band).unwrap()
        };
        let curved = read(&face(e1.clone()));
        let straight = read(&face(s((-0.1, -0.1), (-1.0, 1.05), -2.05)));
        eprintln!(
            "D7-P1 E1 box along {:?}, ends {:?}, curve reach {e1_reach}; \
             curved E1 runs {:?}; straight E1 runs {:?}",
            e1.along,
            e1.ends,
            curved.runs(),
            straight.runs()
        );
        let mut half = wall_boundary((-1.0, 0.0), false);
        half.locus_runs = vec![(0.0, 1.0)];
        let locus = RunLocus {
            across: Vec3::new(0.0, 1.0, 0.0),
        };
        let shared = shared_run((curved, read(&half)), &locus, band);
        eprintln!("D7-P1 against a partner holding the minus side to 1.0: {shared:?}");
        if std::env::var("REVIEW_ASSERT").is_ok() {
            assert!(
                e1_reach <= 1.05 + 1e-9 && e1.along.1 > 1.3,
                "E1 monotone, its box past E2's"
            );
            let (_, (minus_lo, _)) = curved.runs();
            assert!(
                minus_lo <= 0.1 + 1e-9,
                "E1 bounds the minus side at 0.1: lo {minus_lo}"
            );
        }
    }

    /// REVIEW PROBE D7-P2 (rings): a torus band over `v ∈ [−0.3, 0.3]`
    /// whose two loops are whole-turn rings along the locus (the parallel
    /// `v = 0`), each one step whose ends stand a turn apart, its stored
    /// lift starting at `start`. Both sides should read 0.3 (the rings are
    /// the only boundary), not the cap and not Zero.
    #[test]
    fn review_d7_p2_a_whole_turn_ring_covers_the_whole_turn() {
        use core::f64::consts::TAU;
        let band = band();
        for start in [0.0, 0.1, -2.5, 3.7, 100.0] {
            let ring = |v: f64, forward: bool| ChartStep {
                across: (v, v),
                along: (start, start + TAU),
                ends: if forward {
                    (start, start + TAU)
                } else {
                    (start + TAU, start)
                },
                edge: None,
                pieces: Vec::new(),
            };
            let b = ChartBoundary {
                loops: vec![vec![ring(-0.3, true)], vec![ring(0.3, false)]],
                across_periodic: true,
                along: AlongDomain::Turn,
                along_tol: 1e-9,
                left_is_plus: true,
                locus_runs: Vec::new(),
            };
            let run = FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), &b, (0.0, 1.0), band).unwrap();
            eprintln!("D7-P2 start {start}: runs {:?}", run.runs());
            if std::env::var("REVIEW_ASSERT").is_ok() {
                let ((_, p), (_, m)) = run.runs();
                assert!(
                    p < 1.0 && m < 1.0,
                    "start {start}: a ring covers the turn: {p} {m}"
                );
            }
        }
    }
}
