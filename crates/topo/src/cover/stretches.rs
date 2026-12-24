//! **A face's loops as the chart window reads them**: each step's image cut
//! into stretches, read by their ends and their rates, off which a loop's
//! side ([`area_sense`]) and the window its images span
//! ([`StepRead::spanned`]) are both enclosed.
//!
//! **Which images are read by rate** ([`is_rated`]): the closed forms, a
//! circle's exact image on any chart among them. An image that ends on a
//! pole states no rate. A net's image states one, and a face's cover is
//! read too often for it: every pass over the image restricts the net to
//! each of its knot spans. Those two kinds are read by their boxes
//! ([`Pcurve::chart_box`]), which place them and decide no side.

use geom_brep::{ChartWindow, FaceSense, FramedCarrier, Pcurve, Period};
use geom_core::spline::SpanLocate;
use geom_core::{Decide, Point2, Real};

use super::{PIECES, WindowLoop, piece_cut};

/// REVIEW: mutant switch, `ZZ_MUT=<n>`.
pub(crate) fn zz(n: u32) -> bool {
    static M: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *M.get_or_init(|| std::env::var("ZZ_MUT").ok().and_then(|s| s.parse().ok()).unwrap_or(0)) == n
}


/// **A stretch of an image**: the image over a span, read by its two ends
/// and by its rate.
struct Stretch<T: Real> {
    span: (T, T),
    ends: (Point2<T>, Point2<T>),
    /// The image's rate over the span ([`Pcurve::rate_box`]), `None` where
    /// it states no bounded one, as over a long stretch beside a pole.
    rate: Option<ChartWindow<T>>,
}

impl<T: SpanLocate> Stretch<T> {
    fn of(image: &Pcurve<T>, span: (T, T), ends: (Point2<T>, Point2<T>)) -> Self {
        Self {
            span,
            ends,
            rate: image
                .rate_box(span.0, span.1)
                .ok()
                .filter(|r| ((r.u_max - r.u_min).abs() + (r.v_max - r.v_min).abs()).is_bounded()),
        }
    }

    /// The stretch in `n` equal cuts.
    fn cut(&self, image: &Pcurve<T>, n: u32) -> Vec<Self> {
        let mut from = (self.span.0, self.ends.0);
        (1..=n)
            .map(|k| {
                let to = if k == n {
                    (self.span.1, self.ends.1)
                } else {
                    let t = piece_cut(self.span, k, n);
                    (t, image.eval(t))
                };
                let stretch = Self::of(image, (from.0, to.0), (from.1, to.1));
                from = to;
                stretch
            })
            .collect()
    }

    /// **How far twice the area under the stretch can stand from twice its
    /// chord's**, from above; `None` where it has no rate.
    ///
    /// The two differ by twice the area the stretch and its chord back
    /// close, `∫ (P − P₀) × P′ dt` over the stretch: the chord runs along
    /// `P − P₀`, so it adds nothing, and no shape is asked of the stretch,
    /// which may wind or double back. `P(t₀ + s) − P₀` is `s` times a mean
    /// of the rate, so it is `s·r` for an `r` in the rate's box, a product
    /// of two ranges, which holds every mean of what it holds. About the
    /// box's middle `m`, any `r = m + h` and `r′ = m + h′` in it have
    /// `r × r′ = m × (h′ − h) + h × h′`, at most
    /// `w = |m_u|·ΔV + |m_v|·ΔU + ΔU·ΔV/2`, `Δ` a range's width. So the
    /// integral is at most `∫ s·w ds = w·dt²/2`: nothing for a straight
    /// image, and falling as the cube of `dt` for a smooth one.
    fn slack(&self) -> Option<T> {
        let rate = self.rate?;
        let half = T::from_f64(0.5);
        let mid = |lo: T, hi: T| ((lo + hi) * half).abs();
        let (du, dv) = (
            (rate.u_max - rate.u_min).abs(),
            (rate.v_max - rate.v_min).abs(),
        );
        let w =
            mid(rate.u_min, rate.u_max) * dv + mid(rate.v_min, rate.v_max) * du + du * dv * half;
        Some(w * (self.span.1 - self.span.0).powi(2) * half * if zz(13) { half } else { T::one() })
    }

    /// **The window the stretch spans**, from outside. A channel whose rate
    /// lies in `[−b, a]`, `a, b ≥ 0`, climbs past its greater end by at most
    /// `a·s` going on from the start and `b·(dt − s)` coming back from the
    /// end, so by at most `min(a, b)·dt`, and falls short of its lesser end
    /// by no more: a channel that does not turn spans what its ends do, and
    /// one that turns passes them by a part that falls as the square of
    /// `dt`. Where a channel may turn, or no rate is stated, the image's box
    /// ([`Pcurve::chart_box`]) is read too, the tighter where a long stretch
    /// runs by a pole.
    fn window(&self, image: &Pcurve<T>) -> ChartWindow<T> {
        let boxed = || image.chart_box(self.span.0, self.span.1);
        let Some(rate) = self.rate else {
            return boxed();
        };
        let dt = (self.span.1 - self.span.0).abs();
        let dt = if zz(4) { dt * T::from_f64(0.25) } else { dt };
        let past = |lo: T, hi: T| hi.max(T::zero()).min((T::zero() - lo).max(T::zero())) * dt;
        let (u, v) = (past(rate.u_min, rate.u_max), past(rate.v_min, rate.v_max));
        let ends = self.ends_window();
        if u.point_value() == Some(0.0) && v.point_value() == Some(0.0) {
            return ends;
        }
        let b = boxed();
        ChartWindow {
            u_min: (ends.u_min - u).max(b.u_min),
            u_max: (ends.u_max + u).min(b.u_max),
            v_min: (ends.v_min - v).max(b.v_min),
            v_max: (ends.v_max + v).min(b.v_max),
        }
    }

    /// The window of the stretch's two ends.
    fn ends_window(&self) -> ChartWindow<T> {
        let (p, q) = self.ends;
        ChartWindow {
            u_min: p.x.min(q.x),
            u_max: p.x.max(q.x),
            v_min: p.y.min(q.y),
            v_max: p.y.max(q.y),
        }
    }
}

/// **One half-edge's image, in stretches**: the steps of a [`LoopRead`].
pub(super) struct StepRead<'a, T: Real> {
    image: &'a Pcurve<T>,
    span: (T, T),
    forward: bool,
    ends: (Point2<T>, Point2<T>),
    /// None for an image not read by rate ([`is_rated`]).
    stretches: Vec<Stretch<T>>,
}

/// Whether an image is read by its rate (module docs).
fn is_rated<T: Real>(image: &Pcurve<T>) -> bool {
    match image {
        Pcurve::General(_) | Pcurve::Fitted(_) => false,
        Pcurve::Projected(image) => {
            image.pole().is_none() && !matches!(image.carrier(), FramedCarrier::Net(_))
        }
        Pcurve::Harmonic { .. }
        | Pcurve::IsoLine { .. }
        | Pcurve::IsoArc { .. }
        | Pcurve::Spiric { .. }
        | Pcurve::FocalSection(_) => true,
    }
}

impl<'a, T: SpanLocate> StepRead<'a, T> {
    fn of(image: &'a Pcurve<T>, span: (T, T), forward: bool) -> Self {
        let ends = (image.eval(span.0), image.eval(span.1));
        Self {
            image,
            span,
            forward,
            ends,
            stretches: is_rated(image)
                .then(|| Stretch::of(image, span, ends))
                .into_iter()
                .collect(),
        }
    }

    /// The image's two ends, in the loop's order.
    fn ends(&self) -> (Point2<T>, Point2<T>) {
        let (p, q) = self.ends;
        if self.forward { (p, q) } else { (q, p) }
    }

    /// Cuts every stretch `asked` for in `n`.
    fn cut(&mut self, n: u32, asked: impl Fn(&Stretch<T>) -> bool) {
        let image = self.image;
        self.stretches = core::mem::take(&mut self.stretches)
            .into_iter()
            .flat_map(|stretch| {
                if asked(&stretch) {
                    stretch.cut(image, n)
                } else {
                    vec![stretch]
                }
            })
            .collect();
    }

    /// **The chart window the image spans**, from outside. A harmonic
    /// image's box ([`Pcurve::chart_box`]) is exact, and is read; an image
    /// not read by rate ([`is_rated`]) is boxed in [`PIECES`] equal pieces.
    /// Any other's is the hull of its stretches' windows
    /// ([`Stretch::window`]), those that reach more than [`TURN_ROOM`] past
    /// every stretch's ends halved first, at most [`TURN_HALVINGS`] times
    /// over.
    pub(super) fn spanned(self) -> ChartWindow<T> {
        let image = self.image;
        if image.harmonic_rates().is_some() && !zz(11) {
            return image.chart_box(self.span.0, self.span.1);
        }
        // The hull of the places read, and the stretches' windows.
        let first = self.ends.0;
        let mut held = ChartWindow {
            u_min: first.x,
            u_max: first.x,
            v_min: first.y,
            v_max: first.y,
        };
        if self.stretches.is_empty() {
            let at = |k| piece_cut(self.span, k, PIECES);
            return (0..PIECES)
                .map(|k| image.chart_box(at(k), at(k + 1)))
                .fold(held, ChartWindow::hull);
        }
        let mut read = Vec::new();
        let mut fresh = self.stretches;
        for halvings in 0..=(if zz(14) { 0 } else { TURN_HALVINGS }) {
            for stretch in core::mem::take(&mut fresh) {
                held = held.hull(stretch.ends_window());
                let window = stretch.window(image);
                read.push((stretch, window));
            }
            if halvings < (if zz(14) { 0 } else { TURN_HALVINGS }) {
                // Whether a stretch is worth halving, and no part of what is
                // read.
                let reaches = |w: &ChartWindow<T>| {
                    [
                        held.u_min - w.u_min,
                        w.u_max - held.u_max,
                        held.v_min - w.v_min,
                        w.v_max - held.v_max,
                    ]
                    .into_iter()
                    .any(|past| {
                        past.structure_ends()
                            .is_none_or(|ends| ends.hi() > TURN_ROOM)
                    })
                };
                read.retain(|(stretch, window)| {
                    let far = reaches(window);
                    if far {
                        fresh.extend(stretch.cut(image, 2));
                    }
                    !far
                });
            }
            if fresh.is_empty() {
                break;
            }
        }
        if zz(3) {
            return held;
        }
        read.into_iter()
            .fold(held, |held, (_, window)| held.hull(window))
    }
}

/// How far, in radians, [`StepRead::spanned`] lets a stretch be read past
/// the image's own places before it is halved.
const TURN_ROOM: f64 = 1.0 / 64.0;

/// How many times over [`StepRead::spanned`] halves the stretches that a
/// channel turns on.
const TURN_HALVINGS: u32 = 8;

/// **A loop, its steps in stretches.**
pub(super) struct LoopRead<'a, T: Real> {
    pub(super) steps: Vec<StepRead<'a, T>>,
    pub(super) turns: Option<i32>,
}

impl<'a, T: SpanLocate> LoopRead<'a, T> {
    /// `None` for a loop with a step that has no image, and for one with no
    /// step: it carries no chart image to read.
    pub(super) fn of(lp: &'a WindowLoop<T>) -> Option<Self> {
        let steps = lp
            .steps
            .iter()
            .map(|step| {
                step.as_ref()
                    .map(|(span, image, forward)| StepRead::of(image, *span, *forward))
            })
            .collect::<Option<Vec<_>>>()?;
        (!steps.is_empty()).then_some(Self {
            steps,
            turns: lp.turns,
        })
    }
}

/// **Which way loops run round their area in their chart**: `ALONG` where
/// `−∮ v du`, summed over `loops`, is positive, so the area they bound lies
/// to their left; `AGAINST` where it is negative; `None` where the sign is
/// not decided, for a loop with an image not read by rate ([`is_rated`]),
/// and for one with no lift. Each loop is followed from its
/// first corner round to that corner again, moved by the turns it winds.
///
/// Each stretch is read by its chord, and the area between the two is
/// bounded ([`Stretch::slack`]). Every gap between one image's end and the
/// next one's start is straight: a joint, where the gap is nothing, and the
/// run a lift makes along a pole's or an apex's latitude between two
/// meridians, which no row stores. So twice the area lies within the
/// polygon's shoelace, widened by the stretches' slacks, and its sign is
/// decided band-free on that whole range
/// ([`SpanLocate::structure_positive`]): at an enclosure scalar over the
/// enclosure of every term, at a point scalar on the values its terms
/// round to.
///
/// Where the range holds zero the widest stretches are cut, until there are
/// [`STRETCHES`]: `n` equal cuts divide a stretch's slack by about `n²`,
/// which says how many the area read so far asks for. Beside a pole an
/// image's azimuth turns fast, and its slack falls only once its stretches
/// are as short as its distance from the pole, which cutting reaches in as
/// many rounds as that distance has digits.
///
/// `v` is read about the loops' first corner: over loops whose turns sum
/// to none, the one kind read here, the integral is the same about any
/// `v`, and its terms then scale with the loops, not with their distance
/// from the chart's origin.
pub(super) fn area_sense<T: Decide>(loops: &mut [LoopRead<'_, T>]) -> Option<FaceSense> {
    let mut steps = loops.iter().flat_map(|lp| &lp.steps);
    if steps.any(|step| step.stretches.is_empty()) {
        return None;
    }
    // REVIEW mutant 20: the reading as it stood before (straight and
    // harmonic images alone).
    if zz(20)
        && loops.iter().flat_map(|lp| &lp.steps).any(|step| {
            step.image.harmonic_rates().is_none()
                && step.image.iso_line_form().is_none()
                && step.image.iso_arc_segment().is_none()
        })
    {
        return None;
    }
    let mut gaps = Vec::new();
    let mut about = None;
    for lp in &*loops {
        let ends: Vec<_> = lp.steps.iter().map(StepRead::ends).collect();
        let (first, last) = (ends.first()?.0, ends.last()?.1);
        about.get_or_insert(first.y);
        if !zz(1) {
            gaps.extend(ends.windows(2).map(|pair| (pair[0].1, pair[1].0)));
        }
        let turns = T::integer(lp.turns?.unsigned_abs()) * Period::angle().length();
        let exit = if lp.turns? < 0 && !zz(7) {
            first.x - turns
        } else {
            first.x + turns
        };
        if !zz(2) {
            gaps.push((last, Point2::new(exit, first.y)));
        }
    }
    let about = about?;
    let under =
        |(p, q): (Point2<T>, Point2<T>)| T::zero() - ((p.y - about) + (q.y - about)) * (q.x - p.x);
    let gaps = gaps
        .into_iter()
        .fold(T::zero(), |acc, gap| acc + under(gap));
    // Upper ends, unbounded where there is none: which stretches to cut and
    // in how many, and no part of the area read.
    let upper = |x: T| x.structure_ends().map_or(f64::INFINITY, |ends| ends.hi());
    let width = |stretch: &Stretch<T>| stretch.slack().map_or(f64::INFINITY, upper);
    loop {
        let steps = || loops.iter().flat_map(|lp| &lp.steps);
        let stretches = || steps().flat_map(|step| &step.stretches);
        let widest = stretches().map(width).fold(0.0, f64::max);
        let mut cuts = MOST_CUTS;
        if widest < f64::INFINITY {
            let slack = stretches()
                .filter_map(Stretch::slack)
                .fold(T::zero(), |acc, own| acc + own);
            let twice = steps().fold(gaps, |acc, step| {
                step.stretches.iter().fold(acc, |acc, stretch| {
                    let along = under(stretch.ends);
                    if step.forward {
                        acc + along
                    } else {
                        acc - along
                    }
                })
            });
            if (twice - slack).structure_positive() {
                return Some(FaceSense::ALONG);
            }
            if (T::zero() - twice - slack).structure_positive() {
                return Some(FaceSense::AGAINST);
            }
            let short = (upper(slack) / upper(twice.abs())).sqrt();
            cuts = (2..MOST_CUTS)
                .find(|&n| f64::from(n) >= short)
                .unwrap_or(MOST_CUTS);
            if zz(12) {
                cuts = 2;
            }
        }
        // No stretch has a slack left to fall, or there are as many as
        // are read.
        if widest <= 0.0 || stretches().count() >= if zz(9) { 8 } else { STRETCHES } {
            return None;
        }
        for step in loops.iter_mut().flat_map(|lp| &mut lp.steps) {
            step.cut(cuts, |stretch| width(stretch) >= widest * 0.25);
        }
    }
}

/// How many cuts [`area_sense`] makes of a stretch at once, at most.
const MOST_CUTS: u32 = 8;

/// How many stretches [`area_sense`] cuts its loops into before it leaves
/// their side undecided.
const STRETCHES: usize = 256;

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used)]
mod rows {
    use geom::{Curve3, Surface};
    use geom_brep::Pcurve;
    use geom_core::{CertifiedEnclosure, Interval, Point2, Point3, Real, Tol, Vec2, Vec3};

    use geom_brep::FaceSense;

    use super::super::{WindowLoop, WindowStep};
    use super::{LoopRead, StepRead, Stretch, area_sense};

    /// The slack of a stretch of `image` over `span`.
    fn slack<T: geom_core::Decide>(image: &Pcurve<T>, span: (T, T)) -> Option<T> {
        Stretch::of(image, span, (image.eval(span.0), image.eval(span.1))).slack()
    }

    /// The side of one loop that closes in the chart.
    fn side(steps: Vec<WindowStep<f64>>) -> Option<FaceSense> {
        let lp = WindowLoop {
            steps,
            turns: Some(0),
        };
        area_sense(&mut [LoopRead::of(&lp).expect("every step has an image")])
    }

    /// Twice the area the image and its chord close over the span: a
    /// shoelace over `20 000` places about its first.
    fn twice_area(image: &Pcurve<f64>, (t0, t1): (f64, f64)) -> f64 {
        let n = 20_000;
        let point = |k: i32| image.eval(t0 + (t1 - t0) * f64::from(k) / f64::from(n));
        let o = point(0);
        let (mut twice, mut p) = (0.0, o);
        for k in 1..=n {
            let q = point(k);
            twice += (p.x - o.x) * (q.y - o.y) - (q.x - o.x) * (p.y - o.y);
            p = q;
        }
        twice.abs()
    }

    /// A harmonic piece's coefficients: `cos t`, `sin t` and `t`, each a
    /// `(u, v)` pair.
    type Coefficients = ((f64, f64), (f64, f64), (f64, f64));

    /// A harmonic piece: its coefficients, its place at `0` and its span.
    type Piece = (Coefficients, (f64, f64), (f64, f64));

    fn harmonic<T: Real>((a, b, l): Coefficients, at: (f64, f64)) -> Pcurve<T> {
        let v = |(x, y)| Vec2::new(T::from_f64(x), T::from_f64(y));
        Pcurve::free_harmonic(
            Point2::new(T::from_f64(at.0), T::from_f64(at.1)),
            v(a),
            v(b),
            v(l),
        )
    }

    /// **Twice the area between a harmonic piece and its chord is within
    /// its slack**, at `f64` and at `Interval`, over a table of pieces:
    /// amplitudes in either channel or both, with and without a linear
    /// term, over spans from a sliver to past a whole turn, two of which
    /// wind and double back. The parabola's arc, whose area is a third of
    /// its slack, is where the bound is tightest; the last is `1e-6` long
    /// and `1e5` up the axis, where its ends would round to one value.
    ///
    /// *Breaks if* the bound drops a term or loses a factor of four, or
    /// if it reads places and not rates.
    #[test]
    fn a_harmonic_pieces_area_from_its_chord_is_within_its_slack() {
        let pieces: [Piece; 7] = [
            (
                ((1.0, 0.0), (0.0, 1.0), (0.0, 0.0)),
                (0.4, -0.2),
                (0.0, 1.0),
            ),
            (
                ((0.0, 0.3), (0.0, 0.0), (1.0, 0.0)),
                (0.4, -0.2),
                (0.0, 0.5),
            ),
            (
                ((0.2, -1.4), (0.7, 0.9), (0.3, 0.0)),
                (0.4, -0.2),
                (0.2, 3.0),
            ),
            (
                ((0.0, 2.0), (0.0, -1.0), (-1.0, 0.0)),
                (0.4, -0.2),
                (-3.0, 3.0),
            ),
            (
                ((3.0, 0.1), (-2.0, 0.4), (0.0, 0.2)),
                (0.4, -0.2),
                (1.0, 1.0 + core::f64::consts::TAU),
            ),
            (
                ((0.0, 0.05), (0.0, 0.0), (1.0, 0.0)),
                (0.4, -0.2),
                (6.0, 6.01),
            ),
            (
                ((0.0, 1.0), (0.0, 0.0), (1.0, 0.0)),
                (3.0, 1e5),
                (0.0, 1e-6),
            ),
        ];
        for (c, at, (t0, t1)) in pieces {
            // Read at the origin, so nothing far rounds it.
            let area = twice_area(&harmonic(c, (0.0, 0.0)), (t0, t1));
            let read = slack(&harmonic::<f64>(c, at), (t0, t1)).expect("a rate");
            let wide = slack(
                &harmonic::<Interval>(c, at),
                (Interval::from_f64(t0), Interval::from_f64(t1)),
            )
            .expect("a rate")
            .certified_bracket()
            .expect("a bracket")
            .pair()
            .1;
            assert!(
                0.0 < area && area <= read && read <= wide * (1.0 + 1e-12),
                "{c:?} at {at:?} over {t0}..{t1}: area {area:e}, slack {read:e}, {wide:e}"
            );
        }
    }

    /// The unit sphere poled on `z`, and the chart image over `(-3, 3.2)`
    /// of its circle of angular radius `0.7` about a point `tilt` from the
    /// north pole, which the parameter `0` is nearest.
    fn tilted(tilt: f64) -> Pcurve<f64> {
        // A band that a circle `1e-6` from the pole clears.
        let band = geom_core::test_support::default_k_band(1e-9);
        let sphere = Surface::Sphere {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, Tol::witness()),
        };
        let axis = Vec3::new(tilt.sin(), 0.0, tilt.cos());
        let circle = Curve3::circle(
            Point3::origin() + axis * 0.7_f64.cos(),
            axis,
            geom_core::Size::fixture(0.7_f64.sin()),
            Vec3::new(-tilt.cos(), 0.0, tilt.sin()),
        );
        geom_brep::chart_pcurve_over(&circle, -3.0, 3.2, &sphere, band).unwrap()
    }

    /// REVIEW: `tilted` at any scalar.
    fn tilted_at<T: geom_core::Decide>(tilt: f64) -> Pcurve<T> {
        let band = geom_core::test_support::default_k_band(1e-9);
        let f = T::from_f64;
        let v3 = |x: f64, y: f64, z: f64| Vec3::new(f(x), f(y), f(z));
        let sphere: Surface<T> = Surface::Sphere {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(T::one(), Tol::witness()),
        };
        let axis = (tilt.sin(), 0.0, tilt.cos());
        let c = 0.7_f64.cos();
        let circle = Curve3::circle(
            Point3::new(f(axis.0 * c), f(0.0), f(axis.2 * c)),
            v3(axis.0, axis.1, axis.2),
            geom_core::Size::fixture(f(0.7_f64.sin())),
            v3(-tilt.cos(), 0.0, tilt.sin()),
        );
        geom_brep::chart_pcurve_over(&circle, f(-3.0), f(3.2), &sphere, band).unwrap()
    }

    /// REVIEW: the readings at `Interval` enclose the `f64` image's.
    #[test]
    fn zz_interval_readings_enclose_the_image() {
        let hi = |x: Interval| x.certified_bracket().expect("a bracket").pair().1;
        let lo = |x: Interval| x.certified_bracket().expect("a bracket").pair().0;
        let mut sides = Vec::new();
        for off in [1e-6_f64, 1e-3, 0.1, 0.9] {
            for tilt in [0.7 + off, 0.7 - off] {
                let image = tilted(tilt);
                let boxed = tilted_at::<Interval>(tilt);
                let mut rated = 0;
                for (t0, len) in [-2.9, -1.0, -0.1, -0.5 * off, 0.0, 0.3, 1.7]
                    .into_iter()
                    .flat_map(|t0| (0..24).step_by(3).map(move |k| (t0, 1.3 * 0.5_f64.powi(k))))
                {
                    let span = (t0, t0 + len);
                    let ispan = (Interval::from_f64(span.0), Interval::from_f64(span.1));
                    let s = Stretch::of(&boxed, ispan, (boxed.eval(ispan.0), boxed.eval(ispan.1)));
                    let n = 400;
                    let at = |k: i32| image.eval(span.0 + (span.1 - span.0) * f64::from(k) / f64::from(n));
                    let (mut plo, mut phi) = ((f64::MAX, f64::MAX), (f64::MIN, f64::MIN));
                    for p in (0..=n).map(at) {
                        plo = (plo.0.min(p.x), plo.1.min(p.y));
                        phi = (phi.0.max(p.x), phi.1.max(p.y));
                    }
                    let w = s.window(&boxed);
                    let out = (lo(w.u_min) - plo.0)
                        .max(phi.0 - hi(w.u_max))
                        .max(lo(w.v_min) - plo.1)
                        .max(phi.1 - hi(w.v_max));
                    assert!(out <= 1e-12, "off {off} tilt {tilt} {span:?}: window misses by {out:e}");
                    if let Some(slack) = s.slack() {
                        rated += 1;
                        let area = twice_area(&image, span);
                        assert!(area <= hi(slack) + 1e-15 * len, "off {off} tilt {tilt} {span:?}: area {area:e} slack {:e}", hi(slack));
                        let f = slack_f(&image, span);
                        assert!(f.is_none_or(|f| f <= hi(slack) * (1.0 + 1e-9)), "f64 slack {f:?} past Interval's {:e}", hi(slack));
                    }
                }
                // the whole step's window
                for span in [(-3.0, 3.2), (-1.0, 0.4), (0.3, 2.9)] {
                    let ispan = (Interval::from_f64(span.0), Interval::from_f64(span.1));
                    let w = StepRead::of(&boxed, ispan, true).spanned();
                    let wf = StepRead::of(&image, span, true).spanned();
                    let n = 4000;
                    let at = |k: i32| image.eval(span.0 + (span.1 - span.0) * f64::from(k) / f64::from(n));
                    for p in (0..=n).map(at) {
                        assert!(
                            lo(w.u_min) <= p.x + 1e-12 && p.x <= hi(w.u_max) + 1e-12 && lo(w.v_min) <= p.y + 1e-12 && p.y <= hi(w.v_max) + 1e-12,
                            "off {off} tilt {tilt} {span:?}: spanned misses {p:?}"
                        );
                    }
                    println!("off {off} tilt {tilt} {span:?}: f64 {wf:?} interval u[{:.6},{:.6}] v[{:.6},{:.6}]", lo(w.u_min), hi(w.u_max), lo(w.v_min), hi(w.v_max));
                }
                // the side of the loop the circle and its chord close
                for forward in [true, false] {
                    let lp = WindowLoop { steps: vec![Some(((Interval::from_f64(-3.0), Interval::from_f64(3.2)), boxed.clone(), forward))], turns: Some(0) };
                    let read = area_sense(&mut [LoopRead::of(&lp).expect("an image")]);
                    let lpf = WindowLoop { steps: vec![Some(((-3.0, 3.2), image.clone(), forward))], turns: Some(0) };
                    let readf = area_sense(&mut [LoopRead::of(&lpf).expect("an image")]);
                    sides.push(format!("off {off} tilt {tilt} forward {forward}: interval {read:?} f64 {readf:?} rated {rated}"));
                    if tilt > 0.7 {
                        let want = if forward { FaceSense::ALONG } else { FaceSense::AGAINST };
                        assert!(read.is_none_or(|r| r == want), "{sides:?}");
                    }
                }
            }
        }
        for s in sides {
            println!("{s}");
        }
    }

    fn slack_f(image: &Pcurve<f64>, span: (f64, f64)) -> Option<f64> {
        slack(image, span)
    }

    /// **And so is a circle's tilted to a sphere's poles**, whose image is
    /// projected: over pieces of every length of circles standing from
    /// `1e-6` to `0.9` off the pole, the pieces beside the pole among them,
    /// where the azimuth turns half a turn within the circle's distance
    /// from it.
    /// A piece long beside its distance from the pole may have none.
    #[test]
    fn a_tilted_circles_area_from_its_chord_is_within_its_slack() {
        let mut read = 0;
        for off in [1e-6_f64, 1e-3, 0.1, 0.9] {
            for tilt in [0.7 + off, 0.7 - off] {
                let image = tilted(tilt);
                for (t0, len) in [-2.9, -1.0, -0.1, -0.5 * off, 0.0, 0.3, 1.7]
                    .into_iter()
                    .flat_map(|t0| (0..24).map(move |k| (t0, 1.3 * 0.5_f64.powi(k))))
                {
                    let span = (t0, t0 + len);
                    let Some(read_slack) = slack(&image, span) else {
                        continue;
                    };
                    let area = twice_area(&image, span);
                    // The shoelace's own rounding beside a sliver's area.
                    let round = 1e-15 * len;
                    assert!(
                        area <= read_slack + round,
                        "off {off}, tilt {tilt}, {span:?}: area {area:e}, slack {read_slack:e}"
                    );
                    read += 1;
                }
            }
        }
        assert!(read > 800, "{read} pieces read");
    }

    /// **A tilted circle's side is read however near a pole it passes**, run
    /// either way: a circle that leaves the pole outside, by `1e-6` to
    /// `0.9`, and closes in the chart, its ends joined by their chord.
    ///
    /// *Breaks if* the stretches are not cut down to the circle's
    /// distance from the pole, or the traversal is not read.
    #[test]
    fn a_circle_beside_a_pole_reads_its_side() {
        for off in [1e-6, 1e-3, 0.1, 0.9] {
            for (forward, sense) in [(true, FaceSense::ALONG), (false, FaceSense::AGAINST)] {
                let read = side(vec![Some(((-3.0, 3.2), tilted(0.7 + off), forward))]);
                assert_eq!(read, Some(sense), "{off} off the pole, forward {forward}");
            }
        }
    }

    /// **A loop's side is its curves', not its chords'.** The loop runs
    /// along `v = cos t` and back along a level line. Between the chord's
    /// level, `cos 1`, and the curve's mean, `sin 1`, the chord's polygon
    /// has the area of one sign and the loop the other. A level at the mean
    /// bounds no area that any count of stretches decides. The curve is
    /// read the same with no rate over its first stretch, which is then cut.
    ///
    /// *Breaks if* the stretches' slack is dropped from the area, or a
    /// stretch with no rate is read as straight.
    #[test]
    fn a_loops_side_is_its_curves_and_not_its_chords() {
        let free = |c, a, l| geom_brep::Channel::Free { c, a, b: 0.0, l };
        let line = |c, a, l| geom_brep::Pcurve::Harmonic {
            u: free(0.0, 0.0, 1.0),
            v: free(c, a, l),
        };
        let read = |level: f64, rated: bool| {
            let lp = WindowLoop {
                steps: vec![
                    Some(((-1.0, 1.0), line(0.0, 1.0, 0.0), true)),
                    Some(((-1.0, 1.0), line(level, 0.0, 0.0), false)),
                ],
                turns: Some(0),
            };
            let mut lp = LoopRead::of(&lp).expect("every step has an image");
            if !rated {
                lp.steps[0].stretches[0].rate = None;
            }
            area_sense(&mut [lp])
        };
        let (chord, mean) = (1.0_f64.cos(), 1.0_f64.sin());
        for rated in [true, false] {
            for (level, sense) in [
                (chord - 0.1, FaceSense::AGAINST),
                (f64::midpoint(chord, mean), FaceSense::AGAINST),
                (mean - 1e-3, FaceSense::AGAINST),
                (mean + 1e-3, FaceSense::ALONG),
            ] {
                assert_eq!(read(level, rated), Some(sense), "level {level}, {rated}");
            }
            assert_eq!(read(mean, rated), None, "a loop round no area, {rated}");
        }
    }

    /// **A tilted circle's window holds it and stands a hair past it**,
    /// whether a channel turns on it or not: over spans of circles beside a
    /// pole and off it, sampled between.
    ///
    /// *Breaks if* a channel that turns inside a stretch is read off the
    /// stretch's ends.
    #[test]
    fn a_tilted_circles_window_holds_it() {
        for (off, room) in [
            (1e-3, 0.1),
            (0.1, 0.05),
            (0.5, 0.02),
            (0.9, 0.02),
            (1.5, 0.05),
        ] {
            let image = tilted(0.7 + off);
            for span in [(-3.0, 3.2), (-1.0, 0.4), (0.3, 2.9), (1.0, 1.2)] {
                let w = StepRead::of(&image, span, true).spanned();
                let n = 4000;
                let at =
                    |k: i32| image.eval(span.0 + (span.1 - span.0) * f64::from(k) / f64::from(n));
                let (mut lo, mut hi) = ((f64::MAX, f64::MAX), (f64::MIN, f64::MIN));
                for p in (0..=n).map(at) {
                    lo = (lo.0.min(p.x), lo.1.min(p.y));
                    hi = (hi.0.max(p.x), hi.1.max(p.y));
                }
                for (what, past) in [
                    ("u below", lo.0 - w.u_min),
                    ("u above", w.u_max - hi.0),
                    ("v below", lo.1 - w.v_min),
                    ("v above", w.v_max - hi.1),
                ] {
                    assert!(
                        (-1e-12..room).contains(&past),
                        "{off} off the pole over {span:?}, {what}: the window stands {past:e} past"
                    );
                }
            }
        }
    }
}

/// REVIEW PROBE (not part of the change): what a face's loops read,
/// against dense samples of their images. Returns (bad, info).
pub(super) fn review_probe_loops(
    loops: &[WindowLoop<f64>],
    sense: FaceSense,
    end: Option<f64>,
) -> (Vec<String>, Vec<String>) {
    let at_end = |v: f64| end.is_some_and(|e| (v.abs() - e).abs() < 1e-6);
    let mut bad = Vec::new();
    let mut info = Vec::new();
    let n = 2048_usize;
    let kind = |image: &Pcurve<f64>| match image {
        Pcurve::General(_) => "general",
        Pcurve::Fitted(_) => "fitted",
        Pcurve::Projected(i) => {
            if i.pole().is_some() {
                "projected-pole"
            } else if matches!(i.carrier(), FramedCarrier::Net(_)) {
                "projected-net"
            } else {
                "projected"
            }
        }
        Pcurve::Harmonic { .. } => "harmonic",
        Pcurve::IsoLine { .. } => "isoline",
        Pcurve::IsoArc { .. } => "isoarc",
        Pcurve::Spiric { .. } => "spiric",
        Pcurve::FocalSection(_) => "focal",
    };
    for (li, lp) in loops.iter().enumerate() {
        let mut poly: Vec<Point2<f64>> = Vec::new();
        let mut all_images = true;
        for (si, step) in lp.steps.iter().enumerate() {
            let Some((span, image, forward)) = step else {
                all_images = false;
                info.push(format!("loop {li} step {si}: no image"));
                continue;
            };
            let at = |k: usize| span.0 + (span.1 - span.0) * (k as f64) / (n as f64);
            let pts: Vec<Point2<f64>> = (0..=n).map(|k| image.eval(at(k))).collect();
            let name = kind(image);
            // continuity
            let jump = pts
                .windows(2)
                .map(|w| (w[1].x - w[0].x).abs().max((w[1].y - w[0].y).abs()))
                .fold(0.0, f64::max);
            let (mut lo, mut hi) = ((f64::MAX, f64::MAX), (f64::MIN, f64::MIN));
            for p in &pts {
                lo = (lo.0.min(p.x), lo.1.min(p.y));
                hi = (hi.0.max(p.x), hi.1.max(p.y));
            }
            info.push(format!(
                "loop {li} step {si}: {name} span {span:?} fwd {forward} rated {} u[{:.6},{:.6}] v[{:.6},{:.6}] maxjump {jump:.3e} turns {:?}",
                is_rated(image), lo.0, hi.0, lo.1, hi.1, lp.turns
            ));
            if jump > 0.5 {
                // refine between the two samples: a continuous image's jump
                // falls as the samples close
                let mut worst = 0.0_f64;
                for k in 0..n {
                    let d = (pts[k + 1].x - pts[k].x).abs().max((pts[k + 1].y - pts[k].y).abs());
                    if d > 0.5 {
                        let (mut a, mut b) = (at(k), at(k + 1));
                        let (mut pa, mut pb) = (pts[k], pts[k + 1]);
                        for _ in 0..60 {
                            let m = 0.5 * (a + b);
                            if m <= a || m >= b {
                                break;
                            }
                            let pm = image.eval(m);
                            let da = (pm.x - pa.x).abs().max((pm.y - pa.y).abs());
                            let db = (pb.x - pm.x).abs().max((pb.y - pm.y).abs());
                            if da >= db {
                                b = m;
                                pb = pm;
                            } else {
                                a = m;
                                pa = pm;
                            }
                        }
                        worst = worst.max((pb.x - pa.x).abs().max((pb.y - pa.y).abs()));
                    }
                }
                if worst > 1e-3 {
                    bad.push(format!("loop {li} step {si} {name}: eval jumps {worst} however near"));
                }
            }
            // the whole step's window
            let w = StepRead::of(image, *span, *forward).spanned();
            let out = (w.u_min - lo.0).max(hi.0 - w.u_max).max(w.v_min - lo.1).max(hi.1 - w.v_max);
            if !(out <= 1e-11) {
                bad.push(format!(
                    "loop {li} step {si} {name} span {span:?}: spanned misses a sample by {out:e}: {w:?} vs u[{},{}] v[{},{}]",
                    lo.0, hi.0, lo.1, hi.1
                ));
            }
            let loose = (lo.0 - w.u_min).max(w.u_max - hi.0).max(lo.1 - w.v_min).max(w.v_max - hi.1);
            info.push(format!("   spanned excess {loose:.3e}"));
            if image.harmonic_rates().is_none() {
                // the reading as it stood: the image's boxes over PIECES pieces
                let cut = |k| piece_cut(*span, k, PIECES);
                let old = (0..PIECES)
                    .map(|k| image.chart_box(cut(k), cut(k + 1)))
                    .reduce(ChartWindow::hull)
                    .unwrap_or(w);
                let new_v = (lo.1 - w.v_min).max(w.v_max - hi.1);
                let old_v = (lo.1 - old.v_min).max(old.v_max - hi.1);
                let new_u = (lo.0 - w.u_min).max(w.u_max - hi.0);
                let old_u = (lo.0 - old.u_min).max(old.u_max - hi.0);
                info.push(format!("   OLDNEW {name} v excess old {old_v:.4e} new {new_v:.4e} | u excess old {old_u:.4e} new {new_u:.4e}"));
            }
            if is_rated(image) {
                // sub-stretches: dyadic
                let mut rated = 0;
                let mut unrated = 0;
                for level in 0..=9_u32 {
                    let m = 1_usize << level;
                    let stride = n / m;
                    for j in 0..m {
                        // only some at deep levels
                        if level > 5 && j % 7 != 0 && j != m - 1 && j != 0 {
                            continue;
                        }
                        let (a, b) = (j * stride, (j + 1) * stride);
                        let s = Stretch::of(image, (at(a), at(b)), (pts[a], pts[b]));
                        let Some(rate) = s.rate else {
                            unrated += 1;
                            continue;
                        };
                        rated += 1;
                        let dt = at(b) - at(a);
                        // mean rates within the stretch
                        let mag = rate.u_min.abs().max(rate.u_max.abs()).max(rate.v_min.abs()).max(rate.v_max.abs());
                        let step_k = ((b - a) / 16).max(1);
                        let mut k = a;
                        while k + step_k <= b {
                            let h = at(k + step_k) - at(k);
                            let (ru, rv) = ((pts[k + step_k].x - pts[k].x) / h, (pts[k + step_k].y - pts[k].y) / h);
                            let tol = 1e-9 * (1.0 + mag) + 4e-15 / h;
                            if ru < rate.u_min - tol || ru > rate.u_max + tol || rv < rate.v_min - tol || rv > rate.v_max + tol {
                                bad.push(format!(
                                    "loop {li} step {si} {name}: mean rate ({ru},{rv}) over [{},{}] outside rate box {rate:?} of [{},{}]",
                                    at(k), at(k + step_k), at(a), at(b)
                                ));
                            }
                            k += step_k;
                        }
                        // area against chord
                        let o = pts[a];
                        let mut twice = 0.0;
                        for k in a..b {
                            let (p, q) = (pts[k], pts[k + 1]);
                            twice += (p.x - o.x) * (q.y - o.y) - (q.x - o.x) * (p.y - o.y);
                        }
                        let slack = s.slack().unwrap_or(f64::NAN);
                        if !(twice.abs() <= slack * (1.0 + 1e-9) + 1e-15 * dt) {
                            bad.push(format!(
                                "loop {li} step {si} {name}: area {:e} past slack {slack:e} over [{},{}]",
                                twice.abs(), at(a), at(b)
                            ));
                        }
                        // window
                        let w = s.window(image);
                        let (mut lo, mut hi) = ((f64::MAX, f64::MAX), (f64::MIN, f64::MIN));
                        for p in &pts[a..=b] {
                            lo = (lo.0.min(p.x), lo.1.min(p.y));
                            hi = (hi.0.max(p.x), hi.1.max(p.y));
                        }
                        let out = (w.u_min - lo.0).max(hi.0 - w.u_max).max(w.v_min - lo.1).max(hi.1 - w.v_max);
                        if !(out <= 1e-11) {
                            bad.push(format!(
                                "loop {li} step {si} {name}: stretch window misses by {out:e} over [{},{}]: {w:?}",
                                at(a), at(b)
                            ));
                        }
                    }
                }
                info.push(format!("   stretches rated {rated} unrated {unrated}"));
            }
            if *forward {
                poly.extend(pts.iter().copied());
            } else {
                poly.extend(pts.iter().rev().copied());
            }
        }
        if !all_images || poly.is_empty() {
            continue;
        }
        if let Some(turns) = lp.turns {
            let first = poly[0];
            let exit = Point2::new(first.x + f64::from(turns) * core::f64::consts::TAU, first.y);
            let last = *poly.last().unwrap_or(&first);
            let gap_close = (last.x - exit.x).abs().max((last.y - exit.y).abs());
            // joints
            let mut worst_joint: f64 = 0.0;
            let ends: Vec<_> = lp
                .steps
                .iter()
                .flatten()
                .map(|(span, image, forward)| {
                    let (p, q) = (image.eval(span.0), image.eval(span.1));
                    if *forward { (p, q) } else { (q, p) }
                })
                .collect();
            for pair in ends.windows(2) {
                let d = (pair[0].1.x - pair[1].0.x).abs().max((pair[0].1.y - pair[1].0.y).abs());
                // a run along a pole's latitude is not a joint gap
                let polar = at_end(pair[0].1.y)
                    && (pair[0].1.y - pair[1].0.y).abs() < 1e-6;
                if !polar {
                    worst_joint = worst_joint.max(d);
                } else {
                    info.push(format!("   loop {li}: a polar run of {} in u", pair[1].0.x - pair[0].1.x));
                }
            }
            let polar_close = at_end(last.y) && (last.y - exit.y).abs() < 1e-6;
            info.push(format!(
                "loop {li}: turns {turns}, closing gap {gap_close:.3e} (polar {polar_close}), worst joint {worst_joint:.3e}"
            ));
            if worst_joint > 1e-5 || (gap_close > 1e-5 && !polar_close) {
                bad.push(format!(
                    "loop {li}: a gap off a pole: joint {worst_joint:e}, closing {gap_close:e}"
                ));
            }
            if turns == 0 {
                poly.push(exit);
                let about = first.y;
                let twice: f64 = poly
                    .windows(2)
                    .map(|w| -((w[0].y - about) + (w[1].y - about)) * (w[1].x - w[0].x))
                    .sum();
                let read = LoopRead::of(lp).and_then(|mut l| {
                    let s = area_sense(core::slice::from_mut(&mut l));
                    let count: usize = l.steps.iter().map(|s| s.stretches.len()).sum();
                    info.push(format!("   area_sense stretches after: {count}"));
                    s
                });
                info.push(format!(
                    "loop {li}: numeric twice area {twice:e}, area_sense {read:?}, face sense {sense:?}"
                ));
                // the same loop begun at each of its steps
                for rot in 1..lp.steps.len() {
                    let mut steps = lp.steps.clone();
                    steps.rotate_left(rot);
                    let turned = WindowLoop { steps, turns: lp.turns };
                    let again = LoopRead::of(&turned).and_then(|mut l| area_sense(core::slice::from_mut(&mut l)));
                    if again != read {
                        bad.push(format!("loop {li}: area_sense {read:?} begun at step 0, {again:?} begun at step {rot}"));
                    }
                }
                if let Some(s) = read {
                    let numeric = if twice > 0.0 { FaceSense::ALONG } else { FaceSense::AGAINST };
                    if s != numeric {
                        bad.push(format!("loop {li}: area_sense {s:?} but numeric twice area {twice:e}"));
                    }
                }
            }
        }
    }
    (bad, info)
}
