//! **How far two faces both run off a shared locus**
//! (`crates/topo/README.md`, tier 3′): the arm a face–face touch's
//! second order is levered at.
//!
//! Two faces tangent along a line, or round a coaxial circle, part where
//! they run beside each other off the locus. On each side of it, the
//! lesser of the two faces' runs across it, in the plane they share
//! there, is how far both run that way. The pair's arm, which its
//! census and table read, is the greater of the two sides
//! ([`shared_run()`]); a reading of one direction off the locus is
//! levered at its own side's run ([`shared_run_by_side()`]), decided from
//! the same ends and allowances.
//!
//! A face's run on a side is its **first exit**: how far its own sheet
//! runs from the locus, square to it in the chart, before it crosses its
//! boundary, up to the quarter turn past which a curved sheet turns back
//! ([`FaceRun`]). It is read as an enclosure `[lo, hi]` over the whole
//! locus, since a face's boundary may stand nearer the locus at one
//! point of it than at another. A plane's support along the direction
//! across the locus, its distance range from a coaxial circle's axis, and
//! a cylinder's axial support or a cone's along its ruling round a coaxial
//! circle are exact, and their enclosure is a point. A curved sheet's is read from its boundary's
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
//! [`SharedRun::Straddles`]. Over a box, a side whose boundary's stretches
//! cover the locus at some members and leave a gap at others holds both
//! readings in one end, which is then decided only where they decide alike,
//! and is left open otherwise. *Not yet*: a step that lies on the locus at
//! some members alone is read as on it at none, and the side is decided
//! (`work/boxfinish/a-step-on-the-locus-at-some-members-alone-is-read-as-on-it-at-none.md`).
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
use geom_core::decision::Escalation;
use geom_core::k_stats::decide_reported;
use geom_core::{Band, Decide, Indeterminate, Lever, Margin, Point3, Real, Sign, Vec3};

geom_core::decisions! {
    /// Whether two faces that touch share a run.
    pub enum SharedRunRead {
        /// The faces share a run of some length.
        Run,
    }
}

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

/// **What [`shared_run()`] read**, and what a reader of the locus's runs
/// reads before it: [`SharedRun::NoLength`], minted by the caller that
/// reads where the two faces' boundaries cross a tangent line.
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
    /// The two faces' interiors share no length of a tangent line: they
    /// meet only where they cross it, at a point. Not a run that is Zero,
    /// which is two faces sharing a length of the locus and running off
    /// it on opposite sides. Never minted here: the caller that reads the
    /// line's runs through both faces mints it, as it reads none.
    NoLength,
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
    /// cone, torus or sphere about it.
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
                "a face that is neither a plane, a cylinder along the locus nor a cone, torus \
                 or sphere about it reads no run off the locus"
            }
        }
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

    /// The unit direction across the locus the runs are read along: the
    /// first side of [`shared_run_by_side`] runs this way.
    #[must_use]
    pub fn across(&self) -> Vec3<T> {
        self.across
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
    /// A face's support either way along `dir` from `at`, a point of the
    /// locus: a plane's run across a line it holds, or a
    /// cylinder's along the axis from a coaxial circle. Exact, so its
    /// enclosure is a point and it states no allowance.
    #[must_use]
    pub fn of_support(cover: &Cover<T>, at: Point3<T>, dir: Vec3<T>) -> Self {
        let (lo, with) = cover.range_along(at, dir);
        let against = T::zero() - lo;
        Self {
            toward: dir,
            runs: ((with, with), (against, against)),
            pad: T::zero(),
        }
    }

    /// **A cone face's run off a coaxial circle along the ruling through
    /// `at`**, a point of the circle: its support along the axis either way
    /// from the circle, lengthened from the axis onto the ruling. `offset`
    /// is `at` from the apex, `axis` the cone's unit axis. A cone face
    /// stands on one nappe, so toward the apex its support stops there with
    /// the face. As exact as a cylinder's axial support, so its enclosure is
    /// a point and it states no allowance. A circle at the apex has no
    /// ruling, and reads poison, which refuses in band.
    #[must_use]
    pub fn of_ruling_support(
        cover: &Cover<T>,
        axis: Vec3<T>,
        offset: Vec3<T>,
        at: Point3<T>,
    ) -> Self {
        let climb = offset.dot(axis);
        let away = axis * (climb / climb.abs());
        let stretch = offset.norm() / climb.abs();
        let (lo, with) = cover.range_along(at, away);
        let (out, inward) = (with * stretch, (T::zero() - lo) * stretch);
        Self {
            toward: offset.normalize(),
            runs: ((out, out), (inward, inward)),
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
    /// locus at `at` in the chart parameter across it, `toward` the chart's
    /// direction of increasing `at` there, on a curve whose rate in that
    /// parameter lies in `rates`, least and greatest: a circle's radius
    /// twice, an ellipse's two semi-axes.
    /// On each side the run is an enclosure `(lo, hi)`, each end times its rate, of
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
    ///   covers stand over the whole locus (`widest_gap`), and the quarter
    ///   turn wherever they do not: each covered place's first exit is at
    ///   most the far edge of a box over it, so `hi` bounds it.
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
        (at, rates): (T, (T, T)),
        band: Band,
    ) -> Result<Self, SharedRun<T>> {
        // cover-reader: namesake — the token is geom_brep's own chord_slack, the window widening's one spelling, which topo's cover door of that name wraps; this reads no cover of topo's
        let slack = chord_slack(band.zero_width().at::<T>(), rates.0)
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
        // curve there, and what it would cover is nearer that end than the
        // allowance, since the runs lie inside the face and so inside the
        // hull.
        let at_an_end = |s: &ChartStep<T>| {
            (tol - (s.along.1 - s.along.0)).structure_positive()
                && ((a_lo + tol - s.along.1).structure_positive()
                    || (s.along.0 - (a_hi - tol)).structure_positive())
        };
        // Where the run is read: the locus's runs, or, with none read,
        // where the face stands along it.
        let domains: Vec<Option<(T, T)>> = if boundary.locus_runs.is_empty() {
            vec![match boundary.along {
                AlongDomain::Hull => Some((a_lo, a_hi)),
                AlongDomain::Turn => None,
            }]
        } else {
            boundary
                .locus_runs
                .iter()
                .map(|&(r0, r1)| Some((r0.min(r1), r0.max(r1))))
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
        // The widest gap that `stretches` leave in any of the domains; `None`
        // where one of them is not read, as where there is no stretch.
        let gap_of = |stretches: &[(T, T)]| -> Option<T> {
            let gaps: Option<Vec<T>> = domains
                .iter()
                .map(|&domain| widest_gap(stretches, domain, tol))
                .collect();
            gaps?.into_iter().reduce(T::max)
        };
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
                pad: rates.1 * slack,
            });
        }
        // Over a box that some members' steps cover and others' do not, each
        // end is the hull of both readings, and no decision of it says which.
        let read = |side: SideRead<T>| -> (T, T) {
            let lo = side.lo.map_or(quarter, |lo| lo.min(quarter)).max(T::zero());
            // The one way an uncovered stretch reads the cap. Where the
            // side is covered, every cover entered its near edge to `lo`
            // and its far edge to `hi`, so `hi` stands at or past `lo`.
            let hi = match (side.hi, gap_of(&side.along)) {
                (Some(hi), Some(gap)) => gap.select_le_zero(hi.min(quarter), quarter),
                _ => quarter,
            };
            let (lo, hi) = gap_of(&side.off).map_or((lo, hi), |gap| {
                (
                    gap.select_le_zero(T::zero(), lo),
                    gap.select_le_zero(T::zero(), hi),
                )
            });
            (rates.0 * lo, rates.1 * hi)
        };
        Ok(Self {
            toward,
            runs: (read(sides.plus), read(sides.minus)),
            pad: rates.1 * slack,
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
/// own by a rounding, or fall short of it, as at a vertex that two steps'
/// images each place: far inside the allowance along the locus, which every
/// gap is read less ([`widest_gap`]).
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
    let bracket = |x: T| x.structure_ends().map(geom_core::Ends::pair);
    let (Some((slack_lo, slack_hi)), Some((turn_lo, turn_hi))) =
        (bracket(slack), turn_bracket::<T>())
    else {
        // No pair can be told a seam, and any step may be one's side.
        seams.unmatched.extend(
            (boundary.loops.iter().enumerate())
                .flat_map(|(i, lp)| (0..lp.len()).map(move |j| (i, j))),
        );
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
        // Certainly a turn or more apart: a seam. Certainly at one place:
        // a strut or a slit, the face on both sides of one edge, which
        // bounds it there and is read as any boundary. Neither: unmatched.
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
    let bracket = |x: T| x.structure_ends().map(geom_core::Ends::pair);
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
    T::tau().structure_ends().map(geom_core::Ends::pair)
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
        lo.structure_ends().map(geom_core::Ends::pair)?,
        hi.structure_ends().map(geom_core::Ends::pair)?,
        at.structure_ends().map(geom_core::Ends::pair)?,
        turn_bracket::<T>()?,
        reach.structure_ends().map(geom_core::Ends::pair)?,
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

/// **The widest gap that `stretches` leave in `domain` along the locus**, or
/// in the whole turn where `domain` is `None`, less `within`: at most zero
/// where they cover it. Of the chains of stretches from the domain's start to
/// its end it reads the one whose widest gap is least. `None` where no stretch
/// has a place to be read at.
///
/// A length, and not a verdict: over a box that holds it on both sides of zero
/// the run holds what either side gives, and is decided as a run. That is why
/// this is not `topo::census::curved`'s `runs_cover`, which decides, on the
/// record, whether curves in space cover another.
///
/// Two places nearer along the locus than `within`, the band's width, are one
/// place, so what lies between them is no place that is left out: a
/// vertex that two steps' images place a last bit apart, and a ring's own
/// start. It is taken off each gap and never summed over them.
///
/// Each gap is a difference of two places, taken in the scalar. A step's end
/// and the locus's end that is read off it move together over a box, and
/// their difference holds still: two brackets, each read at the end that
/// grants less, would lose by the box's width a cover that every member has.
fn widest_gap<T: Decide>(stretches: &[(T, T)], domain: Option<(T, T)>, within: T) -> Option<T> {
    // The least place a value may stand at: it orders the stretches and
    // chooses their copies, and grants nothing.
    let place = |x: T| x.structure_ends().map(|ends| ends.lo());
    let placed = || (stretches.iter()).filter_map(|&(lo, hi)| place(lo).map(|at| (at, (lo, hi))));
    let mut spans: Vec<(f64, (T, T))> = Vec::with_capacity(3 * stretches.len());
    let (from, to) = if let Some(domain) = domain {
        spans.extend(placed());
        domain
    } else {
        // The turn is read round from the start of a stretch, so no gap is
        // cut in two, and each stretch at its place in it and a turn either
        // side.
        let (start, (from, _)) = placed().next()?;
        let turn = place(T::tau())?;
        for (at, (lo, hi)) in placed() {
            #[allow(clippy::cast_possible_truncation)]
            let nearest = ((start - at) / turn).round() as i32;
            for k in nearest - 1..=nearest + 1 {
                let by = T::integer(k) * T::tau();
                spans.push((at + f64::from(k) * turn, (lo + by, hi + by)));
            }
        }
        (from, from + T::tau())
    };
    // The widest gap up to each stretch, on the chain that keeps it least:
    // from the domain's start to it, or on from the end of another. The order
    // only settles most of them in one pass, and passes go on until none
    // moves, so what is read does not depend on it. A chain passes a stretch
    // once, so there are no more passes than stretches.
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut widest: Vec<T> = spans.iter().map(|&(_, (lo, _))| lo - from).collect();
    for _ in 0..spans.len() {
        let mut moved = false;
        for i in 0..spans.len() {
            let (_, (lo, _)) = spans[i];
            let on = |j: usize| widest[j].max(lo - spans[j].1.1);
            let least = (0..spans.len())
                .filter(|&j| j != i)
                .map(on)
                .fold(widest[i], T::min);
            let same = |a: T, b: T| {
                let ends = |x: T| x.structure_ends().map(geom_core::Ends::pair);
                ends(a) == ends(b)
            };
            moved |= !same(least, widest[i]);
            widest[i] = least;
        }
        if !moved {
            break;
        }
    }
    widest
        .iter()
        .zip(&spans)
        .map(|(&widest, &(_, (_, hi)))| widest.max(to - hi))
        .reduce(T::min)
        .map(|least| least - within)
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
    run_on((a, b), locus, RunSide::Greater, band)
}

/// **How far faces `a` and `b` both run across `locus` on each side of
/// it**, `[along across, against it]` ([`RunLocus::across`]): on each, the
/// lesser of the two faces' runs ([`FaceRun`]), decided as [`shared_run()`]
/// decides the greater, from the same ends and allowances. The arm a
/// reading of one direction off the locus is levered at.
#[must_use]
pub fn shared_run_by_side<T: Decide>(
    (a, b): (FaceRun<T>, FaceRun<T>),
    locus: &RunLocus<T>,
    band: Band,
) -> [SharedRun<T>; 2] {
    [
        run_on((a, b), locus, RunSide::Along, band),
        run_on((a, b), locus, RunSide::Against, band),
    ]
}

/// Which side of the locus a run is read on ([`run_on`]).
#[derive(Clone, Copy)]
enum RunSide {
    /// The side `across` points to.
    Along,
    /// The other side.
    Against,
    /// The greater of the two.
    Greater,
}

/// [`shared_run()`] and [`shared_run_by_side()`]: the run on `sides`.
fn run_on<T: Decide>(
    (a, b): (FaceRun<T>, FaceRun<T>),
    locus: &RunLocus<T>,
    sides: RunSide,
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
    let pick = |up: T, down: T| match sides {
        RunSide::Along => up,
        RunSide::Against => down,
        RunSide::Greater => up.max(down),
    };
    let at_end = |end: fn((T, T)) -> T, widen: T| {
        let run = |x: (T, T), y: (T, T)| end(x).min(end(y));
        let read = pick(run(a_up, b_up), run(a_down, b_down));
        let out = |x: (T, T), pad: T| end(x) + widen * pad;
        let lever = |x: (T, T), y: (T, T)| out(x, a_pad).min(out(y, b_pad));
        let levered = pick(lever(a_up, b_up), lever(a_down, b_down));
        (read.max(zero), levered.max(zero))
    };
    let (near, near_raw) = at_end(|x| x.0, -T::one());
    let (far, far_raw) = at_end(|x| x.1, T::one());
    let near = decide_reported(SharedRunRead::Run, Margin::of(near), band);
    let far = decide_reported(SharedRunRead::Run, Margin::of(far), band);
    let zero_run = |d: &Result<geom_core::Decided, Escalation<SharedRunRead>>| matches!(d, Ok(decided) if decided.sign == Sign::Zero);
    let zeros = (zero_run(&near), zero_run(&far));
    match (near, far) {
        _ if zeros == (true, true) => SharedRun::Arm(SagittaArm(Beside::LocusOnly)),
        (Ok(_), Ok(_)) if zeros == (false, false) => SharedRun::Arm(SagittaArm(Beside::Run {
            near: crate::extent::shared_run_lever(near_raw),
            far: crate::extent::shared_run_lever(far_raw),
        })),
        (Err(_), Err(diag)) => SharedRun::InBand(diag.erased()),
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

    /// **A cone face's run off a circle is the length of its ruling to
    /// each rim**, away from the apex first: a frustum of either nappe, and
    /// a face whose apex is its tip, where the run toward the apex is the
    /// circle's whole slant distance from it.
    #[test]
    fn a_cones_run_off_a_circle_is_its_rulings_length_to_each_rim() {
        let half = std::f64::consts::FRAC_PI_6;
        let (sin, cos) = half.sin_cos();
        let axis = Vec3::new(0.0, 0.6, 0.8);
        let apex = Point3::new(1.0, 2.0, 3.0);
        let cone = geom::Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(apex, axis, Vec3::unit_x()),
            geom::ConeSlope::fixture_half_angle(half),
        ));
        // Slants from the apex, signed by nappe: the rims, and the circle.
        for (rims, s) in [((1.0, 4.0), 1.5), ((-4.0, -1.0), -1.5), ((0.0, 4.0), 1.5)] {
            let at = apex + axis * (s * cos) + Vec3::unit_x() * (s.abs() * sin);
            let on_rim = |v: f64| cone.eval(0.0, v);
            let height = |v: f64| (on_rim(v) - apex).dot(axis) / cos;
            // The chart's own parameter for a slant.
            let scale = height(1.0);
            let cover = cone
                .cover_over(
                    ParamWindow::new(0.0, std::f64::consts::TAU),
                    ParamWindow::new(rims.0 / scale, rims.1 / scale),
                )
                .unwrap();
            let run = FaceRun::of_ruling_support(&cover, axis, at - apex, at);
            let (far, near) = if s > 0.0 {
                (rims.1 - s, s - rims.0)
            } else {
                (s - rims.0, rims.1 - s)
            };
            let ((a, b), (c, d)) = run.runs();
            for (got, want) in [(a, far), (b, far), (c, near), (d, near)] {
                assert!(
                    (got - want).abs() < 1e-12,
                    "rims {rims:?}, circle {s}: {got}, want {want}"
                );
            }
            assert!(
                (run.toward - (at - apex).normalize()).norm() < 1e-12,
                "toward runs away from the apex"
            );
        }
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
            FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), b, (0.0, (1.0, 1.0)), band)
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
            FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), b, (0.0, (1.0, 1.0)), band)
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
            FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), b, (0.0, (1.0, 1.0)), band)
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
            FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), b, (0.0, (1.0, 1.0)), band).unwrap()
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
            FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), b, (0.0, (1.0, 1.0)), band)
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
        let run = FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), &b, (0.0, (1.0, 1.0)), band).unwrap();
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
        let run = FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), &b, (0.0, (1.0, 1.0)), band).unwrap();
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
        let run = FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), &b, (0.0, (1.0, 1.0)), band).unwrap();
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
            FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), b, (0.0, (1.0, 1.0)), band).unwrap()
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
            FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), &back, (0.0, (1.0, 1.0)), band)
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
            (1.0, (radius, radius)),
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
        let run =
            FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), b, (0.0, (1.0, 1.0)), band()).unwrap();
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
        let run =
            FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), &b, (0.0, (1.0, 1.0)), band()).unwrap();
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
            FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), b, (0.0, (1.0, 1.0)), band).unwrap()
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
                FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), &b, (0.0, (1.0, 1.0)), band)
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
        let plain = FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), &b, (0.0, (1.0, 1.0)), band)
            .unwrap()
            .runs();
        b.loops.push(vec![chart_step(
            (0.0, 70.0 * TAU),
            (5.0, 6.0),
            1.0,
            Vec::new(),
        )]);
        let read = FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), &b, (0.0, (1.0, 1.0)), band);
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
                FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), &face(e1), (0.0, (1.0, 1.0)), band)
                    .unwrap();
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
            FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), &partly, (0.0, (1.0, 1.0)), band)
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
            FaceRun::of_chart(Vec3::new(0.0, 1.0, 0.0), b, (0.0, (1.0, 1.0)), band)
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
                FaceRun::of_support(a, Point3::origin(), t),
                FaceRun::of_support(b, Point3::origin(), t),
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

    /// **Each side reads its own run** ([`shared_run_by_side`]): across
    /// the line along `y`, a face running 0.5 one way and 0.3 the other
    /// against one running 0.2 one way and 0.4 the other share 0.2 along
    /// `across` and 0.3 against it, and the pair's run is the greater,
    /// 0.3. A face on one side only leaves the other side Zero. A swap of
    /// the two sides reads 0.3 along and 0.2 against.
    #[test]
    fn each_side_reads_its_own_run_and_the_pair_the_greater() {
        let line = Line {
            origin: Point3::new(0.0, 0.0, 0.0),
            dir: UnitVec3::exact_z(),
        };
        let locus = RunLocus::line(line, Vec3::new(1.0, 0.0, 0.0));
        let t = locus.across();
        let sides = |a: &Cover<f64>, b: &Cover<f64>| {
            shared_run_by_side(
                (
                    FaceRun::of_support(a, Point3::origin(), t),
                    FaceRun::of_support(b, Point3::origin(), t),
                ),
                &locus,
                band(),
            )
        };
        let length = |run: SharedRun<f64>| match run {
            SharedRun::Arm(arm) => arm.beside().map(|(near, _)| near.length()),
            other => panic!("a run that reads: {other:?}"),
        };
        // `t` points along −y or +y; read each slab's runs that way.
        let sign = t.y.signum();
        let slab_runs = |along: f64, against: f64| {
            let (lo, hi) = if sign > 0.0 {
                (-against, along)
            } else {
                (-along, against)
            };
            slab([0.0, lo, -1.0], [0.0, hi, 1.0])
        };
        let a = slab_runs(0.5, 0.3);
        let b = slab_runs(0.2, 0.4);
        let [along, against] = sides(&a, &b);
        assert!(
            (length(along).unwrap() - 0.2).abs() < 1e-12,
            "along: {along:?}"
        );
        assert!(
            (length(against).unwrap() - 0.3).abs() < 1e-12,
            "against: {against:?}"
        );
        let pair = shared_run(
            (
                FaceRun::of_support(&a, Point3::origin(), t),
                FaceRun::of_support(&b, Point3::origin(), t),
            ),
            &locus,
            band(),
        );
        assert!(
            (length(pair).unwrap() - 0.3).abs() < 1e-12,
            "pair: {pair:?}"
        );
        let one_side = slab_runs(0.5, 0.0);
        let [along, against] = sides(&one_side, &b);
        assert!(
            (length(along).unwrap() - 0.2).abs() < 1e-12,
            "along: {along:?}"
        );
        assert_eq!(length(against), None, "against: Zero, {against:?}");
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
            (FRAC_PI_2, (small, small)),
            band,
        )
        .unwrap();
        let upper = FaceRun::of_chart(
            Vec3::new(small, 0.0, 0.0),
            &patch_boundary((-FRAC_PI_2, 0.0)),
            (-FRAC_PI_2, (small, small)),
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

    /// Half the width of the boxes below: a thousand times the band's zero.
    fn half() -> f64 {
        1e3 * band().zero()
    }

    /// `of` over the box `[-half, half]` of one parameter, on its symbol.
    fn over<R>(of: impl FnOnce(geom_core::Sym<geom_core::Interval>) -> R) -> R {
        let budget = geom_core::SymBudget {
            max_terms: 256,
            max_degree: 16,
        };
        let v = geom_core::ParamSymbol::new(test_utils::symbol_id("along"));
        let half = half();
        let box_ = geom_core::Interval::from_bounds(-half, half);
        geom_core::sym::with_session(budget, || {
            of(geom_core::Sym::param_over(v, box_, -half, half))
        })
        .0
    }

    fn ends<T: Decide>(x: T) -> (f64, f64) {
        x.structure_ends().unwrap().pair()
    }

    /// A wall over `u` in `[0, 0.5]` and `z` in `[0, 1 + v]`, whose edge lies
    /// on the locus `u = 0`, read over `run` or, with none, where it stands:
    /// its runs toward `u` and away, and what the pair of it with itself reads
    /// on the side that it leaves. Another edge stands `beyond` on that side,
    /// where there is one, along the whole locus.
    fn edge_on_the_locus<T: Decide>(
        v: T,
        run: Option<(T, T)>,
        beyond: Option<f64>,
    ) -> ((T, T), (T, T), SharedRun<T>) {
        let k = T::from_f64;
        let top = T::one() + v;
        let step = |across: (f64, f64), ends: (T, T)| ChartStep {
            across: (k(across.0), k(across.1)),
            along: stretch(ends),
            ends,
            pieces: Vec::new(),
            edge: None,
        };
        let beyond = beyond.map(|at| vec![step((-at, -at), (k(0.0), top))]);
        let own = vec![
            step((0.0, 0.5), (k(0.0), k(0.0))),
            step((0.5, 0.5), (k(0.0), top)),
            step((0.0, 0.5), (top, top)),
            step((0.0, 0.0), (top, k(0.0))),
        ];
        let wall = ChartBoundary {
            loops: [own].into_iter().chain(beyond).collect(),
            across_periodic: true,
            along: AlongDomain::Hull,
            along_tol: k(band().zero()),
            left_is_plus: false,
            locus_runs: run.into_iter().collect(),
        };
        let toward = Vec3::new(T::zero(), T::one(), T::zero());
        let read = FaceRun::of_chart(toward, &wall, (T::zero(), (T::one(), T::one())), band());
        let read = read.unwrap();
        let (plus, minus) = read.runs();
        let locus = RunLocus { across: toward };
        let [_, against] = shared_run_by_side((read, read), &locus, band());
        (plus, minus, against)
    }

    /// **An edge on the locus that ends where the locus does covers it over a
    /// box that moves both.** The side it leaves runs nowhere at each member,
    /// and over the box. Red where each end is read by its own bracket: the
    /// side then reads the quarter turn.
    #[test]
    fn an_edge_that_ends_with_the_locus_covers_it_over_a_box() {
        for v in [-half(), 0.0, half()] {
            let (_, minus, _) = edge_on_the_locus(v, None, None);
            assert_eq!(minus, (0.0, 0.0), "at {v:e}");
        }
        let (plus, minus) = over(|v| {
            let (plus, minus, _) = edge_on_the_locus(v, None, None);
            let read = |(lo, hi)| (ends(lo), ends(hi));
            (read(plus), read(minus))
        });
        assert_eq!(minus, ((0.0, 0.0), (0.0, 0.0)), "the side it leaves");
        assert!(plus.1.0 > 0.4 && plus.1.1 < 0.6, "{plus:?}");
    }

    /// **A box that holds the place where an edge stops covering the locus
    /// leaves the run open**, on the run's own question: at some members the
    /// side runs nowhere, and at others the cap stands for it. Red where a
    /// cover not shown reads the cap, which is decided.
    #[test]
    fn a_cover_that_some_members_have_leaves_the_run_open() {
        use geom_core::k_stats::Bracket;
        let at = |v: f64| {
            let frame = Bracket::open();
            let (_, _, against) = edge_on_the_locus(v, Some((0.0, 1.0)), None);
            assert!(frame.finish().escalations.is_empty(), "at {v:e}");
            matches!(against, SharedRun::Arm(arm) if arm.beside().is_none())
        };
        assert!(at(half()) && at(0.0) && !at(-half()), "it turns in the box");
        let (open, armed) = over(|v| {
            let (from, to) = (geom_core::Sym::zero(), geom_core::Sym::one());
            let frame = Bracket::open();
            let (_, _, against) = edge_on_the_locus(v, Some((from, to)), None);
            let open = frame.finish().escalations;
            (open, matches!(against, SharedRun::Arm(_)))
        });
        assert!(!armed, "no arm is read");
        let run = SharedRunRead::Run.erased();
        assert!(!open.is_empty(), "the run is left open");
        assert!(open.iter().all(|e| e.predicate() == run), "{open:?}");
    }

    /// What [`FaceRun::of_chart`] takes for a side by `gap`: 0 where it is
    /// covered, and 1 where it is not.
    fn taken<T: Decide>(gap: T) -> (f64, f64) {
        ends(gap.select_le_zero(T::zero(), T::one()))
    }

    /// **An edge on the locus leaves its side at once, whatever stands farther
    /// on that side.** Red where the side's run is read off the farther edge's
    /// cover: it is 0.3 there.
    #[test]
    fn an_edge_on_the_locus_leaves_its_side_before_a_farther_edge() {
        let (_, minus, against) = edge_on_the_locus(0.0, None, Some(0.3));
        assert_eq!(minus, (0.0, 0.0));
        assert!(matches!(against, SharedRun::Arm(arm) if arm.beside().is_none()));
    }

    /// **A ring on the locus covers its turn wherever it starts**, whole or in
    /// arcs, at a member and over a box that moves its start: the side that it
    /// leaves runs nowhere, and nothing is left open. Red at a member where a
    /// gap is read with no allowance: the ring's end stands a last bit short
    /// of its own start.
    #[test]
    fn a_ring_covers_its_turn_wherever_it_starts() {
        fn nowhere<T: Decide>(start: T, cuts: &[f64]) -> bool {
            let k = T::from_f64;
            let step = |across: f64, ends: (T, T)| ChartStep {
                across: (k(across), k(across)),
                along: stretch(ends),
                ends,
                pieces: Vec::new(),
                edge: None,
            };
            let places: Vec<T> = [start]
                .into_iter()
                .chain(cuts.iter().map(|&cut| start + k(cut)))
                .chain([start + T::tau()])
                .collect();
            let ring = places.windows(2).map(|w| step(0.0, (w[0], w[1])));
            let band_of_two_rings = ChartBoundary {
                loops: vec![ring.collect(), vec![step(0.5, (start + T::tau(), start))]],
                across_periodic: false,
                along: AlongDomain::Turn,
                along_tol: k(band().zero()),
                left_is_plus: true,
                locus_runs: Vec::new(),
            };
            let toward = Vec3::new(T::zero(), T::one(), T::zero());
            let at = (T::zero(), (T::one(), T::one()));
            let read = FaceRun::of_chart(toward, &band_of_two_rings, at, band()).unwrap();
            let frame = geom_core::k_stats::Bracket::open();
            let locus = RunLocus { across: toward };
            let [_, against] = shared_run_by_side((read, read), &locus, band());
            matches!(against, SharedRun::Arm(arm) if arm.beside().is_none())
                && frame.finish().escalations.is_empty()
        }
        for start in [0.0, 0.3, 1.0, -7.3, 6.2] {
            for cuts in [&[][..], &[3.0], &[1.0, 2.0, 4.5]] {
                assert!(nowhere(start, cuts), "from {start} by {cuts:?}");
                let moved = over(|v| nowhere(geom_core::Sym::from_f64(start) + v, cuts));
                assert!(moved, "from {start} by {cuts:?}, over a box");
            }
        }
    }

    /// **A chain that a box reorders is read to its end.** The last step starts
    /// ahead of the middle one at some members, by the bracket that orders
    /// them, and is reached through the middle one at every member. Red where
    /// the steps are passed over once.
    #[test]
    fn a_chain_whose_order_a_box_does_not_hold_covers_the_locus() {
        fn read<T: Decide>(v: T) -> (f64, f64) {
            let k = T::from_f64;
            let (joint, middles_end) = (k(0.5 + 0.5 * half()), k(0.5 + 2.0 * half()));
            let steps = [
                (k(0.0), joint),
                (joint, middles_end),
                (k(0.5 + half()) + v, k(1.0)),
            ];
            let within = k(band().zero());
            taken(widest_gap(&steps, Some((k(0.0), k(1.0))), within).unwrap())
        }
        for v in [-half(), 0.0, half()] {
            assert_eq!(read(v), (0.0, 0.0), "at {v:e}");
        }
        assert_eq!(over(read), (0.0, 0.0), "over the box");
    }

    /// **A vertex that two steps' images place each its own way is one
    /// place**, at a member and over a box that moves it. Red where a gap is
    /// read with no allowance: its two places stand a last bit apart.
    #[test]
    fn a_vertex_that_two_steps_place_apart_by_a_rounding_leaves_no_gap() {
        fn read<T: Decide>(v: T) -> (f64, f64) {
            let k = T::from_f64;
            let top = k(1.0) + v;
            let (c, s) = (k(0.3).cos(), k(0.3).sin());
            let turned = top * c * c + top * s * s;
            let steps = [(k(0.0), k(0.1) + (top - k(0.1)) * k(1.0)), (turned, k(2.0))];
            let within = k(band().zero());
            taken(widest_gap(&steps, Some((k(0.0), k(2.0))), within).unwrap())
        }
        for i in -10..=10 {
            let v = 0.1 * f64::from(i) * half();
            assert_eq!(read(v), (0.0, 0.0), "at {v:e}");
        }
        assert_eq!(over(read), (0.0, 0.0), "over the box");
    }

    /// **The allowance is taken off each gap, and never summed.** Steps that
    /// each stand 0.9 of it from the next cover the locus, and the turn, and
    /// one gap of 1.1 of it does not, wherever round the turn it stands. Red
    /// where the gaps are added up, or where the turn is cut through a gap.
    #[test]
    fn a_gap_is_read_less_the_allowance_each_alone() {
        let within = band().zero();
        let (inside, past) = (0.9 * within, 1.1 * within);
        let left = |steps: &[(f64, f64)], domain| widest_gap(steps, domain, within).unwrap();
        let steps =
            |gap: f64| (0..8).map(move |i| (0.25 * f64::from(i) + gap, 0.25 * f64::from(i + 1)));
        let narrow: Vec<_> = steps(inside).collect();
        assert!(left(&narrow, Some((0.0, 2.0))) <= 0.0, "eight narrow gaps");
        let turn = core::f64::consts::TAU;
        let round: Vec<_> = (narrow.iter().copied())
            .chain([(2.0 + inside, turn)])
            .collect();
        assert!(left(&round, None) <= 0.0, "nine of them round the turn");
        for at in 0..8 {
            let one: Vec<_> = steps(inside)
                .zip(steps(past))
                .enumerate()
                .map(|(i, (narrow, wide))| if i == at { wide } else { narrow })
                .collect();
            assert!(left(&one, Some((0.0, 2.0))) > 0.0, "a wide gap at {at}");
        }
        // A ring's one gap reads alike wherever on the turn it stands, across
        // the turn's zero too.
        for at in [0.0, 1.0, 3.5, 6.0] {
            for (gap, covered) in [(inside, true), (past, false)] {
                let (from, to) = (at + 0.5 * gap, at + turn - 0.5 * gap);
                let one = left(&[(from, to)], None);
                let two = left(&[(from, 3.0 + at), (3.0 + at, to)], None);
                assert_eq!(
                    (one <= 0.0, two <= 0.0),
                    (covered, covered),
                    "{gap:e} at {at}"
                );
                // The same ring, its boundary starting on the zero's other side.
                let split = left(&[(0.5 * gap, 3.0), (3.0, turn - 0.5 * gap)], None);
                assert_eq!(split <= 0.0, covered, "{gap:e} across the zero");
            }
        }
    }

    /// **A box that holds the place where a gap passes the allowance leaves
    /// the cover open**, and holds what each member reads.
    #[test]
    fn a_gap_that_passes_the_allowance_in_a_box_is_open() {
        fn read<T: Decide>(v: T) -> (f64, f64) {
            let k = T::from_f64;
            let within = k(band().zero());
            let gap = within * (k(1.0) + v * k(0.5 / half()));
            let steps = [(k(0.0), k(1.0)), (k(1.0) + gap, k(2.0))];
            taken(widest_gap(&steps, Some((k(0.0), k(2.0))), within).unwrap())
        }
        assert_eq!(read(-half()), (0.0, 0.0), "half the allowance");
        assert_eq!(read(-0.5 * half()), (0.0, 0.0), "three quarters of it");
        assert_eq!(read(half()), (1.0, 1.0), "half as much again");
        assert_eq!(over(read), (0.0, 1.0), "over the box");
    }

    /// **What is read is the least widest gap, in whatever order the
    /// stretches come**, and over a box it holds every member's. Drawn
    /// stretches on a coarse lattice, some of whose ends move, against a cover
    /// read by the lattice's cells.
    #[test]
    fn a_cover_is_read_alike_in_any_order_and_over_a_box() {
        /// The cells that a stretch runs between, and which of them move.
        type Drawn = ((i32, i32), (bool, bool));
        fn at<T: Decide>(stretches: &[Drawn], v: T) -> T {
            let place = |i: i32, moves: bool| {
                T::from_f64(f64::from(i) * 0.25) + if moves { v } else { T::zero() }
            };
            let read: Vec<_> = stretches
                .iter()
                .map(|&((a, b), (ma, mb))| (place(a, ma), place(b, mb)))
                .collect();
            widest_gap(&read, Some((T::zero(), T::from_f64(2.0))), T::zero()).unwrap()
        }
        let mut rng = test_utils::fuzz::start("shared-run-cover");
        let (mut covered, mut straddled) = (0, 0);
        for case in 0..test_utils::fuzz::scaled(400) {
            let n = 1 + (rng.range(0.0, 5.0) as usize);
            let mut stretches: Vec<_> = (0..n)
                .map(|_| {
                    let a = rng.range(-1.0, 7.0).floor() as i32;
                    let b = a + 1 + rng.range(0.0, 6.0).floor() as i32;
                    let moves = (rng.range(0.0, 1.0) < 0.4, rng.range(0.0, 1.0) < 0.4);
                    ((a, b), moves)
                })
                .collect();
            let cell = |i: i32| stretches.iter().any(|&((a, b), _)| a <= i && i < b);
            let all = (0..8).all(cell);
            let said = at(&stretches, 0.0);
            assert_eq!(said <= 0.0, all, "case {case}: {stretches:?} leaves {said}");
            covered += usize::from(all);
            let box_ = over(|v| ends(at(&stretches, v)));
            straddled += usize::from(box_.0 <= 0.0 && box_.1 > 0.0);
            for v in [-half(), -0.3 * half(), 0.0, half()] {
                let member = at(&stretches, v);
                assert!(
                    box_.0 - 1e-15 <= member && member <= box_.1 + 1e-15,
                    "case {case}: {member:e} at {v:e} outside {box_:?}: {stretches:?}"
                );
            }
            stretches.reverse();
            assert_eq!(at(&stretches, 0.0), said, "case {case}: reversed");
            stretches.rotate_left(n / 2);
            assert_eq!(at(&stretches, 0.0), said, "case {case}: turned");
        }
        assert!(covered > 40 && straddled > 10, "{covered}, {straddled}");
    }
}
