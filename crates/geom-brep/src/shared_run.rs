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
    /// `radius`, and `toward` the chart's direction of increasing `at`
    /// there. Each side's run is the chart distance from the locus to the
    /// first boundary it crosses, times `radius`, and at most the quarter
    /// turn, where the circle across the locus turns back toward it: a side
    /// with no boundary before the quarter turn reads the quarter turn, and
    /// a sphere reaches its pole there.
    ///
    /// The run is an enclosure `(lo, hi)` of the first exit over the
    /// whole locus: its runs where they are read
    /// ([`ChartBoundary::locus_runs`]), or where the face stands along it.
    /// Each step is read at its own copy of the turn nearest the locus.
    ///
    /// - `lo` is the nearest any step on the side stands, Zero for one
    ///   whose box reaches the locus.
    /// - `hi` is, at each point along the locus, the nearest far reach of
    ///   the steps on the side over it, and the greatest of those; the
    ///   quarter turn where some stretch of the locus has no step on the
    ///   side.
    /// - A step on the locus is no exit. The face lies to its left under
    ///   its sense, and over the step's stretch the other side is a
    ///   boundary at Zero. A side such steps leave the face off over the
    ///   whole locus reads Zero at both ends; one they leave it off over
    ///   part of it reads from Zero.
    /// - A step that is a point along the locus at an end of the boundary
    ///   stands at an end of the locus, and a seam's two sides, one place
    ///   of the turn a whole number of turns apart, are where the sheet
    ///   runs on across. Neither bounds a run.
    /// - A step whose box reaches the locus but crosses it only at a run's
    ///   end meets that end vertex. It is read away from the end, on its
    ///   pieces ([`ChartStep::pieces`]), which reads `lo` from above beside
    ///   a tip: the end vertex's own reading answers there. A step crossing
    ///   the locus inside a run reads Zero.
    /// - A face its boundary bounds, with the locus outside its boundary's
    ///   hull, does not hold the locus and runs nowhere beside it.
    ///
    /// The run is read on the stored images' boxes, and its allowance is
    /// their chord slack ([`chord_slack`]) at the band's zero width, in
    /// metres: a box is placed on a side only where it stands past that
    /// slack, and [`shared_run()`] moves each end out by it before it
    /// levers the sagitta.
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
        // along it: at an end of the locus.
        let at_an_end = |s: &ChartStep<T>| {
            (tol - (s.along.1 - s.along.0)).structure_positive()
                && ((a_lo + tol - s.along.1).structure_positive()
                    || (s.along.0 - (a_hi - tol)).structure_positive())
        };
        let seams = seam_sides(boundary, at, slack);
        let mut plus = SideRead::default();
        let mut minus = SideRead::default();
        // Where along the locus the steps lying on it leave the face off
        // each side: the side reads Zero there.
        let mut off_plus: Vec<(T, T)> = Vec::new();
        let mut off_minus: Vec<(T, T)> = Vec::new();
        // The boundary's hull across the locus, each step at its own copy
        // nearest it: the one lift every reading here takes.
        let mut across_hull: Option<(T, T)> = None;
        for (i, lp) in boundary.loops.iter().enumerate() {
            for (j, step) in lp.iter().enumerate() {
                let shift = nearest_copy(step.across, at, boundary.across_periodic);
                let lifted = (step.across.0 + shift, step.across.1 + shift);
                across_hull = Some(across_hull.map_or(lifted, |(lo, hi): (T, T)| {
                    (lo.min(lifted.0), hi.max(lifted.1))
                }));
                if at_an_end(step) || seams.contains(&(i, j)) {
                    continue;
                }
                let (x0, x1) = (lifted.0 - at, lifted.1 - at);
                if (x0 + slack).structure_positive() && (slack - x1).structure_positive() {
                    // A step on the locus is no exit: the face lies to its
                    // left, and the other side is a boundary at the locus
                    // over its stretch.
                    let forward = step.travel.structure_positive();
                    let backward = (T::zero() - step.travel).structure_positive();
                    let (off_up, off_down) = match (forward, backward) {
                        (true, _) | (_, true) if forward != boundary.left_is_plus => (true, false),
                        (true, _) | (_, true) => (false, true),
                        _ => (true, true),
                    };
                    if off_up {
                        if forward || backward {
                            off_plus.push(step.along);
                        }
                        plus.near(T::zero());
                        plus.far(T::zero(), step.along);
                    }
                    if off_down {
                        if forward || backward {
                            off_minus.push(step.along);
                        }
                        minus.near(T::zero());
                        minus.far(T::zero(), step.along);
                    }
                    continue;
                }
                if (x0 - slack).structure_positive() {
                    plus.near(x0);
                    plus.far(x1, step.along);
                } else if (T::zero() - x1 - slack).structure_positive() {
                    minus.near(T::zero() - x1);
                    minus.far(T::zero() - x0, step.along);
                } else {
                    match crossing(step, shift, at, slack, boundary) {
                        Crossing::Along => {
                            plus.near(T::zero());
                            minus.near(T::zero());
                        }
                        Crossing::AtAnEnd {
                            plus: up,
                            minus: down,
                        } => {
                            up.into_iter().for_each(|x| plus.near(x));
                            down.into_iter().for_each(|x| minus.near(x));
                        }
                    }
                    plus.far(x1.max(T::zero()), step.along);
                    minus.far((T::zero() - x0).max(T::zero()), step.along);
                }
            }
        }
        // A face its boundary bounds lies within its boundary's hull: a
        // locus outside it is off the face, which runs nowhere beside it.
        if let (AlongDomain::Hull, Some((lo, hi))) = (boundary.along, across_hull)
            && ((lo - at - slack).structure_positive() || (at - hi - slack).structure_positive())
        {
            return Ok(Self {
                toward,
                runs: ((T::zero(), T::zero()), (T::zero(), T::zero())),
                pad: radius * slack,
            });
        }
        let domain = match boundary.along {
            AlongDomain::Hull => Some((a_lo + tol, a_hi - tol)),
            AlongDomain::Turn => None,
        };
        // Whether the steps on the locus leaving the face off a side cover
        // the whole locus: its runs, or, with none read, where the face
        // stands along it.
        let off_everywhere = |off: &[(T, T)]| {
            if off.is_empty() {
                return false;
            }
            if boundary.locus_runs.is_empty() {
                return covers(off, domain);
            }
            boundary
                .locus_runs
                .iter()
                .all(|&(r0, r1)| covers(off, Some((r0.min(r1) + tol, r0.max(r1) - tol))))
        };
        // Where the first exit is bounded: the locus's runs, or, with none
        // read, where the face stands along it.
        let exit_domains: Vec<Option<(T, T)>> = if boundary.locus_runs.is_empty() {
            vec![domain]
        } else {
            boundary
                .locus_runs
                .iter()
                .map(|&(r0, r1)| Some((r0.min(r1) + tol, r0.max(r1) - tol)))
                .collect()
        };
        let read = |side: SideRead<T>, off: &[(T, T)]| -> (T, T) {
            if off_everywhere(off) {
                return (T::zero(), T::zero());
            }
            let lo = side.lo.map_or(quarter, |lo| lo.min(quarter)).max(T::zero());
            let hi =
                farthest_first_exit(&side.far, &exit_domains).map_or(quarter, |hi| hi.min(quarter));
            (radius * lo, radius * hi.max(lo))
        };
        Ok(Self {
            toward,
            runs: (read(plus, &off_plus), read(minus, &off_minus)),
            pad: radius * slack,
        })
    }
}

/// **One boundary step of a face, boxed in its chart**
/// (`Pcurve::chart_box`, conservative), as [`FaceRun::of_chart`] reads
/// it: its box in the chart parameter across the locus and in the one
/// along it, and its signed travel along it in its loop's order.
#[derive(Clone, Debug)]
pub struct ChartStep<T> {
    /// The box in the parameter across the locus.
    pub across: (T, T),
    /// The box in the parameter along it.
    pub along: (T, T),
    /// The travel along the locus, end less start in the loop's order.
    pub travel: T,
    /// The step's pieces, its span cut in equal parts, each boxed
    /// `(across, along)`: where along the locus the step crosses it.
    /// Empty where they are not read, and a step that reaches the locus
    /// then reads Zero there.
    pub pieces: Vec<((T, T), (T, T))>,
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
    /// its whole turn).
    pub locus_runs: Vec<(T, T)>,
}

/// One side's reading in [`FaceRun::of_chart`]: the nearest step, the
/// farthest, and the stretches along the locus the steps on it stand at.
#[derive(Clone, Debug)]
struct SideRead<T> {
    lo: Option<T>,
    /// Each step on the side: its stretch along the locus, and the
    /// farthest it reaches across it.
    far: Vec<((T, T), T)>,
}

impl<T> Default for SideRead<T> {
    fn default() -> Self {
        Self {
            lo: None,
            far: Vec::new(),
        }
    }
}

impl<T: Real> SideRead<T> {
    fn near(&mut self, x: T) {
        self.lo = Some(self.lo.map_or(x, |lo| lo.min(x)));
    }

    fn far(&mut self, x: T, along: (T, T)) {
        self.far.push((along, x));
    }
}

/// **The farthest the first exit stands over `domains`**: at each point
/// along the locus, the nearest far reach of the steps whose stretch
/// covers it (a ray from the locus there crosses each of them within its
/// box, so it exits no later), and the greatest of those over the
/// domains, each a stretch along the locus, or the whole turn where
/// `None`. `None` where some stretch of a domain no step covers. Read on
/// the values' inner brackets along, so a cover that is only possible
/// reads none.
fn farthest_first_exit<T: Decide>(steps: &[((T, T), T)], domains: &[Option<(T, T)>]) -> Option<T> {
    let inner = |(lo, hi): (T, T)| match (lo.structure_bracket(), hi.structure_bracket()) {
        (Some((_, lo)), Some((hi, _))) => Some((lo, hi)),
        _ => None,
    };
    let (_, turn) = T::tau().structure_bracket()?;
    let mut worst: Option<T> = None;
    for domain in domains {
        let (from, to, round) = match domain {
            Some(d) => match (d.0.structure_bracket(), d.1.structure_bracket()) {
                (Some((lo, _)), Some((_, hi))) => (lo, hi, false),
                _ => return None,
            },
            None => (0.0, turn, true),
        };
        // Each step's stretch, round the turn where the domain is: from
        // its start's place in the turn, past the turn's end again from
        // its start.
        let mut spans: Vec<(f64, f64, T)> = Vec::new();
        for &(along, x) in steps {
            let (lo, hi) = inner(along)?;
            if !round {
                spans.push((lo, hi, x));
            } else if hi - lo >= turn {
                spans.push((0.0, turn, x));
            } else {
                let start = lo.rem_euclid(turn);
                let end = start + (hi - lo);
                spans.push((start, end.min(turn), x));
                if end > turn {
                    spans.push((0.0, end - turn, x));
                }
            }
        }
        let mut cuts: Vec<f64> = vec![from, to];
        cuts.extend(
            spans
                .iter()
                .flat_map(|&(lo, hi, _)| [lo, hi])
                .filter(|&c| from < c && c < to),
        );
        cuts.sort_by(f64::total_cmp);
        cuts.dedup();
        for pair in cuts.windows(2) {
            let (p, q) = (pair[0], pair[1]);
            let nearest = spans
                .iter()
                .filter(|&&(lo, hi, _)| lo <= p && q <= hi)
                .map(|&(_, _, x)| x)
                .reduce(|a, b| a.min(b))?;
            worst = Some(worst.map_or(nearest, |w| w.max(nearest)));
        }
    }
    worst
}

/// **The two sides of a seam the boundary holds as two steps**, as
/// `(loop, step)` indices: across the locus each a point, at one place of
/// a periodic chart a whole number of turns apart, travelling opposite
/// ways over one stretch along it. The sheet runs on across a seam, so
/// neither side bounds its run. Matched on the values' brackets, and only
/// where the match is certain: a pair left unmatched reads as a boundary,
/// which only reads the run shorter.
fn seam_sides<T: Decide>(boundary: &ChartBoundary<T>, at: T, slack: T) -> Vec<(usize, usize)> {
    let mut seams = Vec::new();
    if !boundary.across_periodic {
        return seams;
    }
    let bracket = |x: T| x.structure_bracket();
    let (Some((slack_lo, _)), Some((turn, _))) = (bracket(slack), bracket(T::tau())) else {
        return seams;
    };
    // Each step a point across: its place, its stretch along, its way.
    let mut points = Vec::new();
    for (i, lp) in boundary.loops.iter().enumerate() {
        for (j, step) in lp.iter().enumerate() {
            let shift = nearest_copy(step.across, at, true);
            let (Some((lo, _)), Some((_, hi)), Some((_, b0)), Some((b1, _))) = (
                bracket(step.across.0 + shift),
                bracket(step.across.1 + shift),
                bracket(step.along.0),
                bracket(step.along.1),
            ) else {
                continue;
            };
            let way = if step.travel.structure_positive() {
                1
            } else if (T::zero() - step.travel).structure_positive() {
                -1
            } else {
                continue;
            };
            if hi - lo < slack_lo {
                points.push(((i, j), lo, (b0, b1), way));
            }
        }
    }
    for (n, &(a, x, (a0, a1), way)) in points.iter().enumerate() {
        for &(b, y, (b0, b1), other) in &points[n + 1..] {
            let turns = ((x - y) / turn).round();
            let apart = (x - y - turns * turn).abs();
            if way != other && apart < slack_lo && a0.max(b0) < a1.min(b1) {
                seams.extend([a, b]);
            }
        }
    }
    seams
}

/// Where a step whose box reaches the locus crosses it ([`crossing`]).
enum Crossing<T> {
    /// Along the locus, or nowhere it is shown not to: the first exit
    /// there is Zero.
    Along,
    /// At an end of the locus alone, where the step meets the locus's end
    /// vertex: read away from that end, the nearest its other pieces
    /// stand on each side.
    AtAnEnd { plus: Option<T>, minus: Option<T> },
}

/// **Where a step whose box reaches the locus crosses it**, read on its
/// pieces ([`ChartStep::pieces`]) at the loop's copy `shift`: where every
/// piece that reaches the locus across it runs along it, for each of the
/// locus's runs ([`ChartBoundary::locus_runs`]), through one of its ends
/// or wholly past it, the step meets no point inside a run, only an end. That crossing is the end
/// vertex's, and the step's run is read away from it, on its other
/// pieces. Otherwise, and wherever the pieces or the ends are not read,
/// the step crosses the locus along it.
fn crossing<T: Decide>(
    step: &ChartStep<T>,
    shift: T,
    at: T,
    slack: T,
    boundary: &ChartBoundary<T>,
) -> Crossing<T> {
    if boundary.locus_runs.is_empty() || step.pieces.is_empty() {
        return Crossing::Along;
    }
    let bracket = |x: T| x.structure_bracket();
    let Some((_, tol)) = bracket(boundary.along_tol) else {
        return Crossing::Along;
    };
    let mut runs = Vec::with_capacity(boundary.locus_runs.len());
    for &(r0, r1) in &boundary.locus_runs {
        let (Some((r0, _)), Some((r1, _))) = (bracket(r0), bracket(r1)) else {
            return Crossing::Along;
        };
        runs.push((r0.min(r1), r0.max(r1)));
    }
    // A piece through a run's end, or wholly past each run: it crosses the
    // locus at no point inside a run but that end.
    let at_an_end = |(b0, b1): (T, T)| match (bracket(b0), bracket(b1)) {
        (Some((lo, _)), Some((_, hi))) => runs.iter().all(|&(first, last)| {
            let through = [first, last]
                .iter()
                .any(|&e| lo - tol <= e && e <= hi + tol);
            through || hi <= first + tol || lo >= last - tol
        }),
        _ => false,
    };
    let (mut plus, mut minus): (Option<T>, Option<T>) = (None, None);
    for &((a0, a1), along) in &step.pieces {
        let (x0, x1) = (a0 + shift - at, a1 + shift - at);
        if (x0 - slack).structure_positive() {
            plus = Some(plus.map_or(x0, |p| p.min(x0)));
        } else if (T::zero() - x1 - slack).structure_positive() {
            let x = T::zero() - x1;
            minus = Some(minus.map_or(x, |m| m.min(x)));
        } else if !at_an_end(along) {
            return Crossing::Along;
        }
        // Else a piece at a run's end, left out: beside the tip `lo` is
        // read from above, which the end vertex's own reading answers.
    }
    Crossing::AtAnEnd { plus, minus }
}

/// **The whole turns a box is shifted by to its copy nearest `at`**, Zero
/// off a periodic parameter. The copy is chosen on the values' brackets:
/// any copy is the boundary, so the choice is a reading's precision, never
/// its soundness.
fn nearest_copy<T: Decide>((lo, hi): (T, T), at: T, periodic: bool) -> T {
    if !periodic {
        return T::zero();
    }
    let (Some((lo, _)), Some((_, hi)), Some((at, _)), Some((turn, _))) = (
        lo.structure_bracket(),
        hi.structure_bracket(),
        at.structure_bracket(),
        T::tau().structure_bracket(),
    ) else {
        return T::zero();
    };
    let distance = |k: f64| (lo + k * turn - at).max(at - hi - k * turn).max(0.0);
    // The fewest turns first, so a tie (a box reaching the locus a whole
    // turn wide) keeps the copy the box was stored at.
    let best = [0_i32, -1, 1, -2, 2, -3, 3]
        .into_iter()
        .min_by(|&a, &b| distance(f64::from(a)).total_cmp(&distance(f64::from(b))));
    best.map_or(T::zero(), |k| T::integer(k) * T::tau())
}

/// Whether `stretches` cover `domain` along the locus, or the whole turn
/// where `domain` is `None`: on the values' inner brackets, so a cover
/// that is only possible reads none.
fn covers<T: Decide>(stretches: &[(T, T)], domain: Option<(T, T)>) -> bool {
    let inner = |(lo, hi): (T, T)| match (lo.structure_bracket(), hi.structure_bracket()) {
        (Some((_, lo)), Some((hi, _))) => Some((lo, hi)),
        _ => None,
    };
    let Some(mut spans) = stretches
        .iter()
        .map(|&s| inner(s))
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
            let Some((_, turn)) = T::tau().structure_bracket() else {
                return false;
            };
            // Round the turn: each stretch from its start's place in the
            // turn, a stretch past the turn's end again from its start.
            let mut round = Vec::with_capacity(2 * spans.len());
            for (lo, hi) in spans {
                if hi - lo >= turn {
                    return true;
                }
                let start = lo.rem_euclid(turn);
                let end = start + (hi - lo);
                round.push((start, end.min(turn)));
                if end > turn {
                    round.push((0.0, end - turn));
                }
            }
            spans = round;
            (0.0, turn)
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
        let step = |across, along, travel| ChartStep {
            across,
            along,
            travel,
            pieces: Vec::new(),
        };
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
        let step = |across, along, travel| ChartStep {
            across,
            along,
            travel,
            pieces: Vec::new(),
        };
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
        leaning.loops[0][2] = ChartStep {
            across: (0.2, 0.5),
            along: (0.0, 1.0),
            travel: 1.0,
            pieces: Vec::new(),
        };
        let ((plus_lo, plus_hi), _) = read(&leaning);
        assert!(
            near(plus_lo, 0.2) && near(plus_hi, 0.5),
            "{plus_lo} {plus_hi}"
        );
        // A ring beside the locus, over `u ∈ [0.1, 0.2]` and part of the
        // locus's length: the run toward it reads from the ring to the
        // outer loop's far edge.
        let mut ringed = wall_boundary((-0.5, 0.5), false);
        let step = |across, along, travel| ChartStep {
            across,
            along,
            travel,
            pieces: Vec::new(),
        };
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
        leaning.loops[0][0] = ChartStep {
            across: (-0.5, 0.5),
            along: (rim(-0.5), rim(0.5)),
            travel: 0.6,
            pieces,
        };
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
        touching.loops[0][0] = ChartStep {
            across: (-0.5, 0.0),
            along: (0.5, 0.8),
            travel: 0.0,
            pieces: vec![piece(-0.5, -0.25, 0.8, 0.6), piece(-0.25, 0.0, 0.6, 0.5)],
        };
        touching.loops[0].push(ChartStep {
            across: (0.0, 0.5),
            along: (0.5, 0.8),
            travel: 0.0,
            pieces: vec![piece(0.0, 0.25, 0.5, 0.6), piece(0.25, 0.5, 0.6, 0.8)],
        });
        touching.locus_runs = vec![(0.0, 1.0)];
        let ((plus_lo, _), (minus_lo, _)) = read(&touching);
        assert_eq!(
            (plus_lo, minus_lo),
            (0.0, 0.0),
            "a boundary touching the locus"
        );
        let mut along = wall_boundary((-0.5, 0.5), false);
        along.loops[0].push(ChartStep {
            across: (0.0, 0.0),
            along: (0.4, 0.6),
            travel: 0.2,
            pieces: Vec::new(),
        });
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
        let step = |across, along, travel| ChartStep {
            across,
            along,
            travel,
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
        let step = |across, along, travel| ChartStep {
            across,
            along,
            travel,
            pieces: Vec::new(),
        };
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

    /// **Each step is read at its own copy nearest the locus** (delta
    /// review 3's P2, P3 and its seam off the ruling): a whole-turn wall,
    /// its bottom rim rising in a bump beside the ruling at `u = 0`. Over
    /// `(0, 2π)`, seamed on the ruling, a bump over `(2π − 0.3, 2π − 0.1)`
    /// stands 0.1 off it toward decreasing `u`, and one over `(0.1, 0.3)`
    /// 0.1 off it toward increasing `u`. Over `(−1, 2π − 1)`, seamed 1 rad
    /// off the ruling, a bump over `(2π − 1.3, 2π − 1.1)` stands 1.1 off it
    /// past the seam. Each side reads from its bump: a loop lifted as one
    /// block reads it a turn away.
    #[test]
    fn each_step_is_read_at_its_own_copy_nearest_the_locus() {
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
            travel,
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
            travel,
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
            travel,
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
            travel,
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
            travel,
            pieces,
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
            travel,
            pieces,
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
        b.along = AlongDomain::Turn;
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
            travel,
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
}
