//! **An implicit face's surface as a spline wall**, for [`super`] to read
//! two implicit faces by its one rule: the rectangle of the surface's chart
//! that holds the face, as the rational patch it is.
//!
//! A cylinder, cone, sphere and torus are each a line or a circle turned
//! about an axis, so over a rectangle of its two parameters each is a
//! rational patch exactly, `σ`: a product of rational arcs of degree two,
//! or an arc and a line. Its net is computed at `f64` and trusted. A body
//! holds no face on which that is short of the band: a face's edges certify
//! on its surface, and those of a cylinder so wide that its points round past
//! ε do not.

use core::f64::consts::{FRAC_PI_2, PI};

use geom::{Frame, NurbsSurface, Surface};
use geom_core::k_stats::{OneSided, ShownBy, Wanting, one_sided};
use geom_core::period::Period;
use geom_core::spline::KnotVector;
use geom_core::{Band, Margin, Real};

use super::ImplicitPatch;
use super::ends::FaceChart;
use crate::pair_section::ChartReach;
use crate::ssi::boundary::ChartEnd;
use crate::ssi::{ChartAxis, ChartSide};

/// The widest turn one arc of a patch takes, a third of a circle: its
/// middle weight is then a half at least.
const ARC: f64 = PI / 1.5;

/// Why a gap not shown costs no member its answer.
const AT_A_POINT: &str = "a proof: the patch is read at `f64` alone, which has no other member";

/// An implicit surface's patch over a rectangle of its chart.
pub(super) struct Patch {
    pub(super) wall: NurbsSurface<f64>,
    /// Whether each side of its rectangle bounds the face, so that no loop
    /// inside the face reaches it: `[about the axis, along the meridian]`,
    /// each `[low, high]`. A pole or an apex is no such side. No loop's
    /// reading turns on that, though the sides are held to it: a loop round
    /// one crosses the seam, where the face is held a whole turn, and
    /// a loop through one runs along a meridian there, so that neither the
    /// turn, which moves no point there, nor the meridian leaves the
    /// partner, the cell that holds the place is not regular, and the sweep
    /// has declined.
    bounds: [[bool; 2]; 2],
    /// The gap that each angle leaves of a whole turn, `[about the axis,
    /// along the meridian]`, the second a torus's alone. It is off the
    /// record until an answer rests on it ([`Self::holds`]).
    gaps: [Option<OneSided>; 2],
}

/// A rational curve's clamped net of equal pieces: its degree, and its
/// points with their weights, `degree` of them a piece and one more.
struct Net {
    degree: usize,
    points: Vec<([f64; 2], f64)>,
}

impl Net {
    /// Its knots: a break after each piece, repeated `degree` times.
    fn knots(&self) -> Option<KnotVector> {
        let pieces = (self.points.len() - 1) / self.degree;
        let breaks = (0..=pieces).map(|k| k as f64 / pieces as f64);
        let mut knots = vec![0.0];
        knots.extend(breaks.flat_map(|x| core::iter::repeat_n(x, self.degree)));
        knots.push(1.0);
        KnotVector::clamped(knots, self.degree).ok()
    }
}

/// The rational arcs `(cos a, sin a)` for `a` over `(lo, hi)`.
fn arcs((lo, hi): (f64, f64)) -> Net {
    let n = ((hi - lo) / ARC).ceil().max(1.0);
    let count = n as usize;
    let at = |k: usize| {
        if k == count {
            hi
        } else {
            lo + (hi - lo) * (k as f64 / n)
        }
    };
    let mut points = Vec::with_capacity(2 * count + 1);
    let on = |a: f64| {
        let (s, c) = Real::sin_cos(a);
        [c, s]
    };
    points.push((on(at(0)), 1.0));
    for k in 0..count {
        let (a, b) = (at(k), at(k + 1));
        let w = Real::cos(0.5 * (b - a));
        points.push((on(geom::mid_param(a, b)).map(|x| x / w), w));
        points.push((on(b), 1.0));
    }
    Net { degree: 2, points }
}

/// The segment from `a` to `b`.
fn segment(a: [f64; 2], b: [f64; 2]) -> Net {
    Net {
        degree: 1,
        points: vec![(a, 1.0), (b, 1.0)],
    }
}

impl Patch {
    /// The patch of `surface` over `chart`, the band's outer width longer
    /// along the meridian at each end the surface goes on past. A face's
    /// heights are rounded where it stands, and no tolerance is admitted
    /// whose band does not hold the rounding of the session box's farthest
    /// coordinates (`geom_core::tolerance::ADMISSION_FLOOR`), so the patch holds the face,
    /// and one that comes within the band of a pole or an apex is read as
    /// holding it. `None` for a plane, a
    /// spindle and a spline, for a cone's face on both its nappes, and for a
    /// rectangle that is not finite.
    pub(super) fn of(surface: &Surface<f64>, chart: &FaceChart<f64>, band: Band) -> Option<Self> {
        let slack = band.escalate();
        let finite = |(a, b): (f64, f64)| a.is_finite() && b.is_finite() && a < b;
        if !finite(chart.turn) || !finite(chart.along) {
            return None;
        }
        // Less than a whole turn, by a gap past the band on the circle of
        // radius `r`: a whole turn from `a` can round to less than one.
        let whole = Period::<f64>::angle().length();
        let part = |(a, b): (f64, f64), r: f64| {
            let gap = Margin::of((whole - (b - a)) * r);
            one_sided(
                ImplicitPatch::Gap,
                gap,
                band,
                "a gap not shown leaves the sides there no edge of the face, and a loop free to cross them",
            )
        };
        let (lo, hi) = (chart.along.0 - slack, chart.along.1 + slack);
        // The meridian as `(distance off the axis, height)`.
        let mut tube = None;
        let (frame, meridian, along): (Frame<f64>, Net, _) = match *surface {
            Surface::Cylinder { frame, radius } => {
                let r = radius.get();
                (frame, segment([r, lo], [r, hi]), [true; 2])
            }
            Surface::Cone { frame, slope } => {
                let slope = slope.get();
                let at = |h: f64| [h * slope, h];
                // One nappe, ended at the apex where the face's heights
                // reach it. A finished face meets its apex only at a
                // vertex (tier 3's check 6), so heights past the apex by
                // the band are clipped to it, and heights past the band
                // on both sides are not read.
                let (lo, hi, bounds) = if chart.along.0 > slack || chart.along.1 < -slack {
                    (lo, hi, [true; 2])
                } else if chart.along.0 >= -slack && hi > 0.0 {
                    (0.0, hi, [false, true])
                } else if chart.along.1 <= slack && lo < 0.0 {
                    (lo, 0.0, [true, false])
                } else {
                    return None;
                };
                (frame, segment(at(lo), at(hi)), bounds)
            }
            Surface::Sphere { frame, radius } => {
                let r = radius.get();
                let latitude = |h: f64| {
                    if h <= -r {
                        (-FRAC_PI_2, false)
                    } else if h >= r {
                        (FRAC_PI_2, false)
                    } else {
                        (Real::asin(h / r), true)
                    }
                };
                let (from, to) = (latitude(lo), latitude(hi));
                if from.0 >= to.0 {
                    return None;
                }
                let mut arc = arcs((from.0, to.0));
                for (at, _) in &mut arc.points {
                    *at = at.map(|x| x * r);
                }
                (frame, arc, [from.1, to.1])
            }
            Surface::Torus { frame, ring } => {
                let (major, minor) = (ring.major_radius(), ring.minor_radius());
                let mut arc = arcs(chart.along);
                for ([out, up], _) in &mut arc.points {
                    *out = major + *out * minor;
                    *up *= minor;
                }
                let gap = part(chart.along, ring.minor_radius());
                let shown = gap.prunes(ShownBy::Positive, AT_A_POINT).is_some();
                tube = Some(gap);
                (frame, arc, [shown; 2])
            }
            _ => return None,
        };
        let turn = arcs(chart.turn);
        // The meridian's hull is no nearer the axis than the patch reaches.
        let mut widest = 0.0_f64;
        for ([out, _], _) in &meridian.points {
            widest = widest.max(out.abs());
        }
        let turns = part(chart.turn, widest);
        let (o, x, y, z) = (frame.origin(), frame.u_ref(), frame.v_ref(), frame.axis());
        let (mut control, mut weights) = (Vec::new(), Vec::new());
        for ([c, s], wu) in &turn.points {
            for ([out, up], wv) in &meridian.points {
                control.push(o + (x * *c + y * *s) * *out + z * *up);
                weights.push(wu * wv);
            }
        }
        let wall = NurbsSurface::new(turn.knots()?, meridian.knots()?, control, weights).ok()?;
        Some(Self {
            wall,
            bounds: [
                [turns.prunes(ShownBy::Positive, AT_A_POINT).is_some(); 2],
                along,
            ],
            gaps: [Some(turns), tube],
        })
    }

    /// **Whether every side of `reach` bounds the face**, `reach` those that
    /// the sweep leaves a loop free to cross. The answer rests on the gaps
    /// at those sides, and on no other, so they go on the record here: one
    /// shown is why no loop crosses there, and those not shown are why the
    /// reading declines, the undecided ones as one escalation.
    pub(super) fn holds(self, reach: ChartReach) -> bool {
        let held = reach.sides().all(|side| self.bounds(side));
        let mut wanting = Wanting::default();
        for (axis, gap) in [ChartAxis::U, ChartAxis::V].into_iter().zip(self.gaps) {
            let Some(gap) = gap.filter(|_| reach.sides().any(|side| side.fixed == axis)) else {
                continue;
            };
            if gap.undecided().is_some() {
                wanting.note(&gap);
            } else {
                let _ = gap.rests();
            }
        }
        let _ = wanting.rests();
        held
    }

    /// Whether `side` of the patch's rectangle bounds the face.
    pub(super) fn bounds(&self, side: ChartSide) -> bool {
        let sides = match side.fixed {
            ChartAxis::U => self.bounds[0],
            ChartAxis::V => self.bounds[1],
        };
        match side.end {
            ChartEnd::Low => sides[0],
            ChartEnd::High => sides[1],
        }
    }
}
