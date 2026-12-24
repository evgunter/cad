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
        Some(w * (self.span.1 - self.span.0).powi(2) * half)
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
        if image.harmonic_rates().is_some() {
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
        for halvings in 0..=TURN_HALVINGS {
            for stretch in core::mem::take(&mut fresh) {
                held = held.hull(stretch.ends_window());
                let window = stretch.window(image);
                read.push((stretch, window));
            }
            if halvings < TURN_HALVINGS {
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
    let mut gaps = Vec::new();
    let mut about = None;
    for lp in &*loops {
        let ends: Vec<_> = lp.steps.iter().map(StepRead::ends).collect();
        let (first, last) = (ends.first()?.0, ends.last()?.1);
        about.get_or_insert(first.y);
        gaps.extend(ends.windows(2).map(|pair| (pair[0].1, pair[1].0)));
        let turns = T::integer(lp.turns?.unsigned_abs()) * Period::angle().length();
        let exit = if lp.turns? < 0 {
            first.x - turns
        } else {
            first.x + turns
        };
        gaps.push((last, Point2::new(exit, first.y)));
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
        }
        // No stretch has a slack left to fall, or there are as many as
        // are read.
        if widest <= 0.0 || stretches().count() >= STRETCHES {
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

#[cfg(test)]
#[allow(clippy::all, clippy::print_stdout, clippy::unwrap_used, clippy::panic)]
mod random_rows {
    use super::*;
    use geom_core::Vec2;
    /// Random harmonic stretches: the area from the chord lies within the
    /// slack, and every sampled place in the stretch's window.
    #[test]
    fn a_random_harmonic_stretch_is_within_its_slack_and_window() {
        let mut x = 0x1234_5678_9abc_def1u64;
        let mut n = || { x ^= x << 13; x ^= x >> 7; x ^= x << 17; (x >> 11) as f64 / (1u64 << 53) as f64 };
        for _ in 0..20_000 {
            let mut c = || (n() * 2.0 - 1.0) * 10f64.powf(n() * 3.0 - 2.0);
            let (a, b, l) = ((c(), c()), (c(), c()), (c(), c()));
            let image = Pcurve::<f64>::free_harmonic(Point2::new(c(), c()), Vec2::new(a.0, a.1), Vec2::new(b.0, b.1), Vec2::new(l.0, l.1));
            let t0 = c();
            let dt = 10f64.powf(n() * 4.0 - 3.0);
            let s = Stretch::of(&image, (t0, t0 + dt), (image.eval(t0), image.eval(t0 + dt)));
            let (slack, w) = (s.slack().unwrap(), s.window(&image));
            let (m, o) = (400, image.eval(t0));
            let (mut p, mut tw) = (o, 0.0);
            for k in 1..=m {
                let q = image.eval(t0 + dt * k as f64 / m as f64);
                tw += (p.x - o.x) * (q.y - o.y) - (q.x - o.x) * (p.y - o.y);
                for past in [w.u_min - q.x, q.x - w.u_max, w.v_min - q.y, q.y - w.v_max] {
                    assert!(past <= 1e-12 * (1.0 + q.x.abs() + q.y.abs()), "window {past:e}");
                }
                p = q;
            }
            assert!(tw.abs() <= slack * (1.0 + 1e-3) + 1e-11, "{tw} {slack}");
        }
    }
}
