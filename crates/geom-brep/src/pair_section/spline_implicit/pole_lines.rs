//! **A spline wall with a pole on the plane, met in whole lines of its
//! chart.**
//!
//! A collapsed side is one point of space and a whole side of the chart, so
//! where that point is on the plane the height `φ` vanishes along the side,
//! and no search of the chart tells the section from it. On the plane is
//! structure there, decided once at the pole. What else the plane meets is
//! read here for the pose that a wall of revolution and a plane through its
//! axis make: the lines of the chart that run from the pole, each whole or not
//! at all. Any other pose is not read, and refuses.
//!
//! # The proof
//!
//! Let the lines run along `v` from the pole, `u` across them, with `Pᵢⱼ` and
//! `wᵢⱼ` the net. The chart is cut in `u` into cells, by knot insertion, until
//! each is one of two kinds.
//!
//! - **It holds one line, and `φ` rises across it.** Where the weights factor,
//!   `wᵢⱼ = αᵢ·βⱼ`, the wall is `Σⱼ Rⱼ(v)·Cⱼ(u)`, `Rⱼ` the rational basis of
//!   the `βⱼ` and `Cⱼ` the row `j`'s own rational curve, and
//!
//!   ```text
//!   α(u)²·Cⱼ′ = Σ_{i<k} (Nᵢ·Nₖ′ − Nₖ·Nᵢ′)·αᵢ·αₖ·(Pₖⱼ − Pᵢⱼ),
//!   ```
//!
//!   every factor nonnegative (the B-splines are totally positive). So the
//!   least height of the `Pₖⱼ − Pᵢⱼ` over their lengths is below the sine that
//!   the wall crosses the plane at, at every point of the cell. A pole's row
//!   is one point and adds nothing to `S_u`, so both the height and the speed
//!   vanish at the pole and their ratio does not. So `φ` has one zero on each
//!   line across the cell, and it is the line's. Weights written in floating
//!   point factor to a rounding, and what that moves the wall by is charged to
//!   the line (`known_line::unfactored`).
//! - **It holds none, and stands off the plane.** Every control point but the
//!   pole's is on one side. The least of their heights over their distances
//!   from the poles is the sine that the wall leaves the plane at there, and it
//!   is decided past the band. So the cell meets the plane at the pole alone.
//!
//! # What is listed
//!
//! Each line is a component that ends at the chart's two sides across it, a
//! pole's side as any other: where it ends is the wall's own point there, the
//! stored one. With no line the wall meets the plane at its poles, each a
//! touch.

use geom::NurbsSurface;
use geom_core::interval::{certified_hi, certified_lo, max_bound, min_bound};
use geom_core::k_stats::{decide, one_sided};
use geom_core::lift::InclusionTarget;
use geom_core::spline::KnotVector;
use geom_core::spline::algebra::{RingRefinement, dehomogenize, split_points};
use geom_core::{Band, Interval, Lever, Margin, Point3, Real, Sign, SizedPass, UnitVec3, Vec3};

use super::{NurbsSectionRead, SplineImplicitPose, known_lines};
use crate::intersect::SectionError;
use crate::pair_section::{
    ClassCarrier, ComponentShape, Components, NoCarrier, PairSection, SectionComponent,
    whole_reading_refused,
};
use crate::ssi::known_line::{KnownLine, unfactored};
use crate::ssi::{ChartAxis, ChartEnd, ChartSide};

/// The pieces that a knot span is cut into, each tried. A span of half a turn
/// reads in quarters.
// work-bound: cap — a cell that reads at none refuses the section, `Unaccounted`
const CUTS: [usize; 5] = [1, 2, 4, 8, 16];

/// The points a span is asked at for the lines in it. Only which lines are
/// tried rests on it: one that it misses leaves a cell that does not read.
// work-bound: unspendable — every place is asked, and how near two lines may be told apart turns on the number
const TRIED: usize = 16;

/// A line of the chart that the plane may hold.
#[derive(Clone, Copy, Debug)]
struct Line {
    at: f64,
    end: Option<ChartEnd>,
    /// Below the sine that the wall crosses the plane at beside it.
    across: f64,
}

/// The section of `pose`, a plane and a wall whose collapsed sides `poles` are
/// on it.
///
/// # Errors
///
/// [`SectionError::Unaccounted`] where the section is not whole lines of the
/// chart; [`SectionError::Escalated`] where a cell's sine off the plane is in
/// band; and a line's certificate's refusal, mapped.
pub(super) fn section(
    pose: SplineImplicitPose<f64>,
    band: Band,
) -> Result<PairSection<f64>, SectionError> {
    let unread = |side: ChartSide| SectionError::Unaccounted {
        cause: format!(
            "{side} collapses to a point on the plane, and the plane does not cut the wall along \
             whole lines of its chart from there"
        ),
    };
    let poles = pose.poles.clone();
    let [first, rest @ ..] = poles.as_slice() else {
        unreachable!("the pose has a pole on the plane")
    };
    if rest.iter().any(|side| side.fixed != first.fixed) {
        return Err(unread(*first));
    }
    let extent = pose.ball().certified_diameter();
    let fixed = match first.fixed {
        ChartAxis::U => ChartAxis::V,
        ChartAxis::V => ChartAxis::U,
    };
    // The net with the lines along its `v`.
    let across = match fixed {
        ChartAxis::U => pose.net().clone(),
        ChartAxis::V => pose.net().transposed(),
    };
    let wall = Wall {
        net: &across,
        origin: pose.plane().origin(),
        facing: pose.plane().axis(),
        normal: UnitVec3::along(pose.plane().axis().map(Interval::point)),
        poles: [ChartEnd::Low, ChartEnd::High].map(|end| poles.iter().any(|p| p.end == end)),
    };
    let lines = wall.lines(extent, band)?.ok_or_else(|| unread(*first))?;
    let mut components = Vec::with_capacity(lines.len());
    for line in &lines {
        let known =
            KnownLine::of(pose.net(), (fixed, line.at), line.end).map_err(whole_reading_refused)?;
        let on = (pose.net(), (pose.plane(), line.across));
        let certified = crate::locus_certificate::LocusCertificate::of_pole_line(
            known.clone(),
            on,
            extent,
            band,
        )
        .map_err(whole_reading_refused)?;
        components.push(known_lines::listed(&pose, &known, certified));
    }
    if components.is_empty() {
        for side in &poles {
            let at = crate::chart_singularity::side_row(pose.net(), *side)
                .first()
                .map(|&i| pose.net().control()[i]);
            components.push(SectionComponent {
                shape: ComponentShape::Point,
                winds: [false, false],
                witness: at,
                pad: at.map_or(0.0, |p| certified_hi(wall.height(held(p)).abs())),
                carrier: ClassCarrier::Unminted(NoCarrier::Touch),
                cut_ends: None,
            });
        }
    }
    Ok(pose.section(Components::Counted(components)))
}

/// A wall whose lines run along `v` from its poles, and the plane they are on.
struct Wall<'a> {
    net: &'a NurbsSurface<f64>,
    origin: Point3<f64>,
    /// The plane's normal, and its enclosure at unit length.
    facing: Vec3<f64>,
    normal: UnitVec3<Interval>,
    /// Whether each end of `v`, low then high, is a pole on the plane.
    poles: [bool; 2],
}

impl Wall<'_> {
    fn height(&self, p: Point3<Interval>) -> Interval {
        (p - held(self.origin)).dot(self.normal.get())
    }

    /// **The lines of the chart that are the whole section**, in order;
    /// `None` where the cells do not all read (module docs).
    fn lines(
        &self,
        extent: Lever<Interval>,
        band: Band,
    ) -> Result<Option<Vec<Line>>, SectionError> {
        // Weights that are no product to within the band are no wall that the
        // proof reads.
        if unfactored(self.net, extent) > band.zero() {
            return Ok(None);
        }
        let Some(tried) = self.tried(band) else {
            return Ok(None);
        };
        let runs: Vec<f64> = self.net.knot_values_u().breakpoints().collect();
        // A coarse cell bends toward the plane's own direction and a narrow one
        // comes near a line, so either may show less of the wall's sine than
        // there is. The cut that shows the most is the one that is decided.
        // argmin-fold: refusal-only — not the decided argmin: every cut that reads shows a bound
        // below the wall's one sine, and the only reading decided is the kept one's, below
        let mut best: Option<(Vec<Line>, f64)> = None;
        for cuts in CUTS {
            let mut at: Vec<f64> = Vec::new();
            for run in runs.windows(2) {
                let clear = (run[1] - run[0]) / (2.0 * cuts as f64);
                let free = |x: &f64| tried.iter().all(|line| (line.at - x).abs() >= clear);
                at.extend(split_points(run[0], run[1], cuts).filter(free));
                at.push(run[1]);
            }
            at.pop();
            let Some(net) = self.refined(&at) else {
                return Ok(None);
            };
            if let Some((lines, sine)) = self.cells(&net, &tried)
                && best.as_ref().is_none_or(|(_, most)| sine > *most)
            {
                best = Some((lines, sine));
            }
        }
        let Some((lines, sine)) = best else {
            return Ok(None);
        };
        let margin = Margin::levered(Interval::point(sine), extent);
        match decide(NurbsSectionRead::PoleClear, margin, band) {
            Ok(Sign::Positive) => Ok(Some(lines)),
            Ok(_) => Ok(None),
            Err(diag) => Err(SectionError::undecided_on(diag.erased())),
        }
    }

    /// The lines worth trying: a knot's whose control points are all on the
    /// plane, and one wherever the height at the middle of `v` changes sign
    /// between knots that are none.
    fn tried(&self, band: Band) -> Option<Vec<Line>> {
        let line = |at, end| Line {
            at,
            end,
            across: f64::INFINITY,
        };
        let runs: Vec<f64> = self.net.knot_values_u().breakpoints().collect();
        let (low, high) = self.net.knot_values_v().domain();
        let middle = geom::mid_param(low, high);
        let above = |u: f64| (self.net.eval(u, middle) - self.origin).dot(self.facing) > 0.0;
        let last = runs.len() - 1;
        let mut lines = Vec::new();
        // The place tried last that is no line, and the side it is on.
        let mut before: Option<(f64, bool)> = None;
        for (k, &at) in runs.iter().enumerate() {
            let end = match k {
                0 => Some(ChartEnd::Low),
                _ if k == last => Some(ChartEnd::High),
                _ => None,
            };
            let known = KnownLine::of(self.net, (ChartAxis::U, at), end).ok()?;
            let far = (known.curve().control().iter())
                .map(|&p| certified_hi(self.height(held(p)).abs()))
                .fold(0.0, max_bound);
            // The height is a bound, which shows a line on the plane and never
            // one off it.
            let on = one_sided(
                NurbsSectionRead::PoleLine,
                Margin::<f64>::at_most(far),
                band,
                "a knot's line that is not shown on the plane is tried by the heights beside it, and the cells decide what is there",
            );
            let mut places: Vec<(f64, bool)> = Vec::new();
            if k > 0 {
                places.extend(split_points(runs[k - 1], at, TRIED).map(|u| (u, above(u))));
            }
            let is_line = on.prunes(SizedPass::Zero).is_some();
            if !is_line {
                places.push((at, above(at)));
            }
            for (u, side) in places {
                if let Some((a, was)) = before
                    && was != side
                {
                    lines.push(line(changes(a, u, was, above), None));
                }
                before = Some((u, side));
            }
            if is_line {
                lines.push(line(at, end));
                before = None;
            }
        }
        Some(lines)
    }

    /// The net cut in `u` at each of `at`, so that no cell between two of them
    /// shares a control point with another but at the cut: row by row, in
    /// certification arithmetic.
    fn refined(&self, at: &[f64]) -> Option<Refined> {
        let held = self.net.knot_values_u();
        let runs: Vec<_> = held.runs().collect();
        let add = crate::collapsed_normal::apart((&runs, held.degree()), at);
        let knots = KnotVector::clamped(held.values().to_vec(), held.degree()).ok()?;
        let ring = RingRefinement::new(&knots, &add).ok()?;
        let (nu, nv) = self.net.control_counts();
        let row = |j: usize| {
            let at = |i: usize| i * nv + j;
            let weight = |i: usize| Interval::point(self.net.held_weights()[at(i)]);
            let weights = ring.refine(&(0..nu).map(weight).collect::<Vec<_>>());
            let channel = |of: fn(&Point3<f64>) -> f64| {
                let c: Vec<_> = (0..nu)
                    .map(|i| Interval::point(of(&self.net.control()[at(i)])) * weight(i))
                    .collect();
                dehomogenize(&ring.refine(&c), &weights)
            };
            let (x, y, z) = (channel(|p| p.x)?, channel(|p| p.y)?, channel(|p| p.z)?);
            Some(
                (x.iter().zip(&y).zip(&z))
                    .map(|((&x, &y), &z)| Point3::new(x, y, z))
                    .collect(),
            )
        };
        let rows = (0..nv).map(row).collect::<Option<_>>()?;
        Some(Refined { ring, rows })
    }

    /// Every cell of `net`, this wall refined, read as one of the two kinds:
    /// the lines with the sine beside each, and the least sine of all the
    /// cells, across a line or off the plane; `None` where a cell is neither.
    fn cells(&self, net: &Refined, tried: &[Line]) -> Option<(Vec<Line>, f64)> {
        let knots = net.ring.knots();
        let ends = knots.knots();
        let degree = knots.degree();
        let mut lines = tried.to_vec();
        let mut least = f64::INFINITY;
        for span in knots.first_span()..=knots.last_span() {
            if !knots.span_is_nonempty(span) {
                continue;
            }
            let cell = span - degree..=span;
            let mut held_here = lines
                .iter_mut()
                .filter(|line| ends[span] <= line.at && line.at <= ends[span + 1]);
            let sine = match (held_here.next(), held_here.next()) {
                (Some(line), None) => {
                    let sine = self.rises(net, cell)?;
                    line.across = min_bound(line.across, sine);
                    sine
                }
                (None, _) => self.stands_off(net, cell)?,
                (Some(_), Some(_)) => return None,
            };
            least = min_bound(least, sine);
        }
        Some((lines, least))
    }

    /// The rows of `net` that are no pole on the plane.
    fn off_the_poles<'n>(&self, net: &'n Refined) -> &'n [Vec<Point3<Interval>>] {
        let [low, high] = self.poles.map(usize::from);
        net.rows.get(low..net.rows.len() - high).unwrap_or_default()
    }

    /// Below the sine that the height rises across the cell of the columns
    /// `cell` at, or falls at; `None` where neither is shown.
    fn rises(&self, net: &Refined, cell: Cell) -> Option<f64> {
        let mut sine = Leasts::default();
        for row in self.off_the_poles(net) {
            for k in cell.clone() {
                for i in *cell.start()..k {
                    let step = row[k] - row[i];
                    sine.with(step.dot(self.normal.get()) / step.norm());
                }
            }
        }
        sine.least()
    }

    /// Below the sine off the plane that the cell of the columns `cell` leaves
    /// its poles at, on one side of it; `None` where that is not shown.
    fn stands_off(&self, net: &Refined, cell: Cell) -> Option<f64> {
        let (_, nv) = self.net.control_counts();
        let poles: Vec<Point3<Interval>> = ([0, nv - 1].iter().zip(self.poles))
            .filter(|(_, on)| *on)
            .map(|(&j, _)| held(self.net.control()[j]))
            .collect();
        let mut sine = Leasts::default();
        for row in self.off_the_poles(net) {
            for &p in &row[cell.clone()] {
                for &pole in &poles {
                    sine.with(self.height(p) / (p - pole).norm());
                }
            }
        }
        sine.least()
    }
}

/// The wall's net with points inserted in `u`: its knots there, and its control
/// points by their row along `v`.
struct Refined {
    ring: RingRefinement,
    rows: Vec<Vec<Point3<Interval>>>,
}

/// The columns of a refined net that one cell reads.
type Cell = core::ops::RangeInclusive<usize>;

/// The least of some sines, and of their negations.
struct Leasts {
    above: f64,
    below: f64,
}

impl Default for Leasts {
    fn default() -> Self {
        Self {
            above: f64::INFINITY,
            below: f64::INFINITY,
        }
    }
}

impl Leasts {
    fn with(&mut self, x: Interval) {
        self.above = min_bound(self.above, certified_lo(x));
        self.below = min_bound(self.below, certified_lo(-x));
    }

    /// How far off zero they all are, where they are all of one sign.
    fn least(&self) -> Option<f64> {
        let least = max_bound(self.above, self.below);
        (least > 0.0 && least.is_finite()).then_some(least)
    }
}

/// Where `above` changes from `was`, which it is at `a`, between `a` and `b`,
/// to the last bit.
fn changes(mut a: f64, mut b: f64, was: bool, above: impl Fn(f64) -> bool) -> f64 {
    let search = geom_core::work::Search::open();
    loop {
        search.round();
        let middle = geom::mid_param(a, b);
        if middle <= a || middle >= b {
            return a;
        }
        if above(middle) == was {
            a = middle;
        } else {
            b = middle;
        }
    }
}

fn held(p: Point3<f64>) -> Point3<Interval> {
    p.map(Interval::point)
}
