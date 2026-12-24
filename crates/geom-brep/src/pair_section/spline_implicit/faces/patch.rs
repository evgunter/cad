//! **An implicit face's surface as a spline wall**, for [`super`] to read
//! two implicit faces by its one rule: the rectangle of the surface's chart
//! that holds the face, as the rational patch it is.
//!
//! A cylinder, cone, sphere and torus are each a line or a circle turned
//! about an axis, so over a rectangle of its two parameters each is a
//! rational patch exactly, `σ`: a product of rational arcs of degree two,
//! or an arc and a line. The patch read is `σ` with its net rounded, and
//! each point of it stands within [`Patch::off`] metres of `σ`'s at the same
//! parameters.
//!
//! **What the rounding costs.** Let `γ` be a loop of the true section, `D`
//! the disc it bounds in the rectangle, and `φ`, `φ̃` the partner's form over
//! `σ` and over the patch, which differ by at most the pad `δ` in metres.
//! `γ` meets no cell excluded or set aside, whose margin is past the band
//! and `δ` within its zero. Where `φ` stands farther than `2δ` off zero
//! somewhere in `D`, `φ̃` there is farther off zero than on `γ`, so it has a
//! critical point inside `D`, and [`super`]'s argument holds of the patch as
//! it stands. Where it does not, the two surfaces part by no more than
//! `2δ` over all of `D`, a rounding, which is a touch at any band the pad is
//! within.

use core::f64::consts::{FRAC_PI_2, PI};

use geom::{Frame, NurbsSurface, Surface};
use geom_core::k_stats::decide;
use geom_core::period::Period;
use geom_core::spline::KnotVector;
use geom_core::{Band, Bounds, Interval, Margin, Point3, Real, Sign};

use super::ImplicitPatch;
use super::ends::FaceChart;
use crate::ssi::boundary::ChartEnd;
use crate::ssi::{ChartAxis, ChartSide};

/// The widest turn one arc of a patch takes, a third of a circle: its
/// middle weight is then a half at least.
const ARC: f64 = PI / 1.5;

/// A patch, and how far its net's rounding may put a point of it off the
/// surface, in metres.
pub(super) struct Patch {
    pub(super) wall: NurbsSurface<f64>,
    pub(super) off: f64,
    /// Whether each side of its rectangle bounds the face, so that no loop
    /// inside the face reaches it: `[about the axis, along the meridian]`,
    /// each `[low, high]`. A pole or an apex is no such side. No reading
    /// turns on that, so no row can tell it from a side that bounds: a loop
    /// round one crosses the seam, where the face is held a whole turn, and
    /// a loop through one runs along a meridian there, so that neither the
    /// turn, which moves no point there, nor the meridian leaves the
    /// partner, the cell that holds the place is not regular, and the sweep
    /// has declined.
    bounds: [[bool; 2]; 2],
}

/// A rational curve's clamped net of equal pieces: its degree, and its
/// points with their weights, `degree` of them a piece and one more.
struct Net {
    degree: usize,
    points: Vec<([Interval; 2], Interval)>,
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

/// A number read as the enclosure of itself.
fn exactly(x: f64) -> Interval {
    // from_f64: concrete — the patch is of the `f64` numbers it is handed, each its own point
    Interval::from_f64(x)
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
    let one = Interval::one();
    let on = |a: Interval| {
        let (s, c) = a.sin_cos();
        [c, s]
    };
    points.push((on(exactly(at(0))), one));
    for k in 0..count {
        let (a, b) = (exactly(at(k)), exactly(at(k + 1)));
        let half = exactly(0.5);
        let (_, w) = ((b - a) * half).sin_cos();
        points.push((on((a + b) * half).map(|x| x / w), w));
        points.push((on(b), one));
    }
    Net { degree: 2, points }
}

/// The segment from `a` to `b`.
fn segment(a: [Interval; 2], b: [Interval; 2]) -> Net {
    let one = Interval::one();
    Net {
        degree: 1,
        points: vec![(a, one), (b, one)],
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
            matches!(decide(ImplicitPatch::Gap, gap, band), Ok(Sign::Positive))
        };
        let (lo, hi) = (chart.along.0 - slack, chart.along.1 + slack);
        let p = exactly;
        // The meridian as `(distance off the axis, height)`.
        let (frame, meridian, along): (Frame<f64>, Net, _) = match *surface {
            Surface::Cylinder { frame, radius } => {
                let r = p(radius.get());
                (frame, segment([r, p(lo)], [r, p(hi)]), [true; 2])
            }
            Surface::Cone { frame, half_angle } => {
                let (s, c) = p(half_angle.get()).sin_cos();
                let at = |h: f64| [p(h) * s / c, p(h)];
                // One nappe, ended at the apex where the face's heights
                // reach it.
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
                    *at = at.map(|x| x * p(r));
                }
                (frame, arc, [from.1, to.1])
            }
            Surface::Torus { frame, ring } => {
                let (major, minor) = (p(ring.major_radius()), p(ring.minor_radius()));
                let mut arc = arcs(chart.along);
                for ([out, up], _) in &mut arc.points {
                    *out = major + *out * minor;
                    *up = *up * minor;
                }
                (frame, arc, [part(chart.along, ring.minor_radius()); 2])
            }
            _ => return None,
        };
        let turn = arcs(chart.turn);
        // The meridian's hull is no nearer the axis than the patch reaches.
        let mut widest = 0.0_f64;
        for ([out, _], _) in &meridian.points {
            widest = widest.max(out.ends()?.mag());
        }
        let turns = part(chart.turn, widest);
        let (o, x, y, z) = (
            frame.origin().map(p),
            frame.u_ref().map(p),
            frame.v_ref().map(p),
            frame.axis().map(p),
        );
        let (mut control, mut weights) = (Vec::new(), Vec::new());
        // How far a point of the net stands off its own, the widest a
        // weight is read of itself, and the net's reach from its first.
        let (mut off, mut loose, mut reach) = (0.0_f64, 0.0_f64, 0.0_f64);
        // An enclosure's middle, how far it reaches off that, and its least;
        // none of one that does not certify or is not finite.
        let read = |i: Interval| {
            let (lo, hi) = i.ends()?.pair();
            let mid = geom::mid_param(lo, hi);
            (lo.is_finite() && hi.is_finite()).then(|| (mid, (hi - mid).max(mid - lo), lo))
        };
        for ([c, s], wu) in &turn.points {
            for ([out, up], wv) in &meridian.points {
                let q = o + (x * *c + y * *s) * *out + z * *up;
                let [(px, dx, _), (py, dy, _), (pz, dz, _)] = [read(q.x)?, read(q.y)?, read(q.z)?];
                let (w, dw, least) = read(*wu * *wv)?;
                if least <= 0.0 {
                    return None;
                }
                let at = Point3::new(px, py, pz);
                off = off.max(dx + dy + dz);
                loose = loose.max(dw / least);
                let first = *control.first().unwrap_or(&at);
                reach = reach.max((at - first).norm());
                control.push(at);
                weights.push(w);
            }
        }
        // A point of the patch is a mean of the net's points by its weights.
        // Each weight off by a share `loose` of itself moves the mean by no
        // more than `2·loose/(1 − loose)` of the net's reach across.
        let off = off + 8.0 * loose * reach;
        let wall = NurbsSurface::new(turn.knots()?, meridian.knots()?, control, weights).ok()?;
        Some(Self {
            wall,
            off,
            bounds: [[turns; 2], along],
        })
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
