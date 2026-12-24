//! **The carrier runs its arc once** (C2's limb 3): a carrier proved to
//! lie along one arc of the section backs up along it by no more than ε.
//!
//! Limb 3 proves the section one arc through a chain of boxes, in each of
//! which it is a graph over an axis: it moves one way along the axis
//! through the box. That says where the section runs, and limb 2 that the
//! carrier is within ε of it. Neither says how the carrier runs along it:
//! a carrier may go past a point, back up, and go on, all of it within ε
//! of the arc, its turns hairpins narrower than ε.
//!
//! Two readings answer it, the second only where the first does not:
//!
//! - **It never backs up**, read on limb 3's own boxes and axes. The
//!   sign of a box's graph quantity is the section's sense along the
//!   box's axis, and the axis is the carrier's own tangent. So where the
//!   signs agree along the chain ([`one_sense`]) and the carrier's
//!   component along each box's axis never falls over the box's stretch
//!   ([`never_falls`]), the carrier runs with the section, or against it,
//!   from end to end.
//! - **How far it backs up**, in metres ([`backs_up`]): along the
//!   section's own direction in each box, the farthest the carrier falls
//!   behind a point it has reached, enclosed. A carrier that backs up by
//!   no more than ε is, at the tolerance, one that does not.
//!
//! **What a Bernstein row says of a fall.** Over a part of a span the
//! curve's component along an axis is a mean of its control values
//! `g₀ … g_p` with the rational basis for weights, and that basis moves
//! its weight toward the later values as the parameter grows (its
//! likelihood ratio is monotone, the weights being positive). So for
//! `s < t` the two means pair each earlier value with one no earlier:
//! `g(s) − g(t) ≤ max (gᵢ − gⱼ)` over `i ≤ j`. No derivative is read, and
//! a slow stretch reads as a fall of nothing.
//!
//! **A section that closes** is one arc however often the carrier goes
//! round it, and going round again is no fall. So the carrier is read
//! against its start as well ([`passes_start`]).

use geom::NurbsCurve2;
use geom_core::interval::certification::Certification;
use geom_core::spline::{Knots, restrict_segment};
use geom_core::{Bounds as _, CertifiedBounds, Ends, Interval};

use crate::descent::Work;

/// **One nonempty span of a rational curve as its Bernstein rows**: its
/// `N` homogeneous channels, each its coordinate times the weight, and
/// the weights.
pub(crate) struct Channels<const N: usize> {
    pub(crate) span: (f64, f64),
    pub(crate) homogeneous: [Vec<Interval>; N],
    pub(crate) weights: Vec<Interval>,
}

impl<const N: usize> Channels<N> {
    /// The spans of the curve of `coords` and `weights` on `knots`. `None`
    /// where a knot is no point, or a row does not read.
    pub(crate) fn of<T: CertifiedBounds>(
        knots: &Knots<T>,
        coords: &[Vec<Interval>],
        weights: &[T],
    ) -> Option<Vec<Self>> {
        if !knots.is_point() {
            return None;
        }
        let held: Vec<Interval> = lifted(knots.values());
        let weights = lifted(weights);
        let homogeneous: [Vec<Interval>; N] = coords
            .iter()
            .map(|c| c.iter().zip(&weights).map(|(x, w)| *x * *w).collect())
            .collect::<Vec<_>>()
            .try_into()
            .ok()?;
        let mut out = Vec::new();
        let structure = knots.structure();
        for index in structure.first_span()..=structure.last_span() {
            // An empty span has no window, and no stretch to read.
            let Some(span) = knots.span(index).map(geom_core::spline::KnotSpan::span) else {
                continue;
            };
            let held_ends = (held[index], held[index + 1]);
            let ends = (held_ends.0.ends()?.point()?, held_ends.1.ends()?.point()?);
            let row = |channel: &[Interval]| {
                let window = span.with_window(channel.get(span.window())?)?;
                window.restrict(held_ends).ok()
            };
            let rows: Option<Vec<_>> = homogeneous.iter().map(|c| row(c)).collect();
            out.push(Self {
                span: ends,
                homogeneous: rows?.try_into().ok()?,
                weights: row(&weights)?,
            });
        }
        Some(out)
    }

    /// The curve's control points over `part` of the span. `None` where
    /// one does not read.
    pub(crate) fn points(&self, part: (f64, f64)) -> Option<Vec<[Interval; N]>> {
        let weights = restrict_segment(&self.weights, self.span, part);
        let rows: [Vec<Interval>; N] =
            core::array::from_fn(|k| restrict_segment(&self.homogeneous[k], self.span, part));
        (0..weights.len())
            .map(|i| {
                let p: [Interval; N] = core::array::from_fn(|k| rows[k][i] / weights[i]);
                p.iter().all(|c| c.is_certified()).then_some(p)
            })
            .collect()
    }

    /// The curve's point at `t` of the span.
    pub(crate) fn at(&self, t: f64) -> Option<[Interval; N]> {
        self.points((t, t))?.into_iter().next()
    }

    /// The control values of the curve's component along `axis` over
    /// `part` of the span, each channel read from its first value there,
    /// so that a value's width is the part's and not the place's. `None`
    /// where a value does not read.
    fn along(&self, axis: &[Interval; N], part: (f64, f64)) -> Option<Vec<Interval>> {
        let weights = restrict_segment(&self.weights, self.span, part);
        let mut out = vec![point(0.0); weights.len()];
        for (channel, a) in self.homogeneous.iter().zip(axis) {
            let row = restrict_segment(channel, self.span, part);
            let first = *row.first()? / *weights.first()?;
            let from = point(middle(first));
            if row.len() != weights.len() {
                return None;
            }
            for ((g, x), w) in out.iter_mut().zip(&row).zip(&weights) {
                *g = *g + *a * (*x / *w - from);
            }
        }
        out.iter().all(|g| g.is_certified()).then_some(out)
    }
}

/// `values` as certified enclosures.
fn lifted<T: CertifiedBounds>(values: &[T]) -> Vec<Interval> {
    values
        .iter()
        .map(|x| Interval::from_certified(*x))
        .collect()
}

pub(crate) fn point(x: f64) -> Interval {
    <Interval as Certification>::point(x)
}

/// The lower end of `x`. A reading that does not certify bounds nothing,
/// so no test of its ends is ever met.
pub(crate) fn low(x: Interval) -> f64 {
    x.ends().map_or(f64::NEG_INFINITY, Ends::lo)
}

/// The upper end of `x`, as [`low`].
pub(crate) fn high(x: Interval) -> f64 {
    x.ends().map_or(f64::INFINITY, Ends::hi)
}

/// The middle of `x`, for a choice that no bound rests on; no number
/// where `x` does not certify.
pub(crate) fn middle(x: Interval) -> f64 {
    x.ends()
        .map_or(f64::NAN, |x| geom::mid_param(x.lo(), x.hi()))
}

/// The spans of a two-chart state, its two pcurves' coordinates as one
/// curve in four. `None` where the two do not share knots and weights, or
/// a row does not read.
pub(crate) fn state_spans<T: CertifiedBounds>(
    (pa, pb): (&NurbsCurve2<T>, &NurbsCurve2<T>),
) -> Option<Vec<Channels<4>>> {
    let same = |a: &[T], b: &[T]| {
        a.len() == b.len()
            && a.iter()
                .zip(b)
                .all(|(a, b)| a.ends().is_some() && a.ends() == b.ends())
    };
    if !same(pa.knot_values().values(), pb.knot_values().values())
        || !same(pa.weights(), pb.weights())
    {
        return None;
    }
    let mut coords = pa.certified_coords();
    coords.extend(pb.certified_coords());
    Channels::of(pa.knot_values(), &coords, pa.weights())
}

/// The parts of `spans` over `stretch`, in order, each with its span.
pub(crate) fn parts<const N: usize>(
    spans: &[Channels<N>],
    stretch: (f64, f64),
) -> impl Iterator<Item = (&Channels<N>, (f64, f64))> {
    spans
        .iter()
        .filter(move |s| s.span.0 < stretch.1 && stretch.0 < s.span.1)
        .map(move |s| (s, (s.span.0.max(stretch.0), s.span.1.min(stretch.1))))
}

/// The two halves of `part`, where `work` has room for one more halving.
fn halved(part: (f64, f64), work: &mut Work) -> Option<[(f64, f64); 2]> {
    let mid = geom::mid_param(part.0, part.1);
    if !(part.0 < mid && mid < part.1 && work.admits(1)) {
        return None;
    }
    work.spend(1);
    Some([(part.0, mid), (mid, part.1)])
}

/// Whether the curve's component along `axis` is proved never to fall
/// over `stretch` of its domain.
pub(crate) fn never_falls<const N: usize>(
    spans: &[Channels<N>],
    axis: &[Interval; N],
    stretch: (f64, f64),
    work: &mut Work,
) -> bool {
    fn read<const N: usize>(
        s: &Channels<N>,
        axis: &[Interval; N],
        part: (f64, f64),
        work: &mut Work,
    ) -> bool {
        let rises = s
            .along(axis, part)
            .is_some_and(|g| g.windows(2).all(|w| low(w[1] - w[0]) >= 0.0));
        rises || halved(part, work).is_some_and(|h| h.into_iter().all(|p| read(s, axis, p, work)))
    }
    parts(spans, stretch).all(|(s, part)| read(s, axis, part, work))
}

/// Whether the graph quantities `reads` are all of one strict sign: the
/// section runs one way along every box's axis.
pub(crate) fn one_sense(reads: impl IntoIterator<Item = Interval>) -> bool {
    let (mut with, mut against) = (true, true);
    for i in reads {
        with &= low(i) > 0.0;
        against &= high(i) < 0.0;
    }
    with || against
}

/// **A stretch of the carrier and the section beside it**: its parameter
/// range, and the two surfaces' normals enclosed over limb 3's box about
/// it, `None` in a node's box, where their cross product vanishes.
pub(crate) struct Stretch {
    pub(crate) params: (f64, f64),
    pub(crate) normals: Option<[[Interval; 3]; 2]>,
}

impl Stretch {
    /// The heading of the section in the box; `None` too in a node's.
    fn heading(&self) -> Option<Heading> {
        let [a, b] = self.normals.as_ref()?;
        Heading::of(&geom_core::interval::cross(a, b))
    }
}

/// A lower bound on the sine between the normals enclosed by `n1` and
/// `n2`; zero where none reads.
pub(crate) fn sine(n1: &[Interval; 3], n2: &[Interval; 3]) -> f64 {
    let norm = |v: &[Interval; 3]| Certification::sqrt(geom_core::interval::norm_sq(v));
    let s = norm(&geom_core::interval::cross(n1, n2)) / (norm(n1) * norm(n2));
    s.ends().map_or(0.0, |s| s.lo().clamp(0.0, 1.0))
}

/// The section's direction over a stretch: a unit axis, and a lower bound
/// on the cosine between the section's tangent and it over the box.
#[derive(Clone, Copy)]
struct Heading {
    axis: [Interval; 3],
    cosine: f64,
}

impl Heading {
    /// The heading of `tangent`'s middle; `None` where the enclosure
    /// reaches square to it.
    fn of(tangent: &[Interval; 3]) -> Option<Self> {
        let mid = tangent.map(middle);
        let length = mid.iter().map(|m| m.powi(2)).sum::<f64>().sqrt();
        if !(length.is_finite() && length > 0.0) {
            return None;
        }
        let axis = mid.map(|m| point(m / length));
        let along = geom_core::interval::dot(&axis, tangent);
        let norm = Certification::sqrt(geom_core::interval::norm_sq(tangent));
        let cosine = low(point(low(along)) / point(high(norm)));
        (cosine.is_finite() && cosine > 0.0).then_some(Self { axis, cosine })
    }
}

/// **How far the carrier backs up along the section**, in metres: an upper
/// bound on the farthest it falls behind a point it has reached, read with
/// the section's direction or against it, as its net progress runs. `None` where
/// no bound reads: the section turns square to its own middle direction
/// inside some box, or a row does not read.
///
/// `enough` is the fall that need not be read finer: a part whose fall
/// takes the carrier no farther back than that is not halved.
///
/// A fall along a box's axis is one along the section over the cosine
/// between them ([`Heading`]), and what the carrier regains is credited as
/// it reads along the axis, which the section's own length is no less
/// than. A node's box is read along the axis of the box beside it.
pub(crate) fn backs_up(
    spans: &[Channels<3>],
    stretches: &[Stretch],
    enough: f64,
    halvings: usize,
) -> Option<f64> {
    let own: Vec<Option<Heading>> = stretches
        .iter()
        .map(|s| match s.normals {
            Some(_) => s.heading().map(Some),
            None => Some(None),
        })
        .collect::<Option<_>>()?;
    let last = own.len().checked_sub(1)?;
    let headings: Vec<Heading> = own
        .iter()
        .enumerate()
        .map(|(k, h)| {
            let beside = if k == 0 { 1.min(last) } else { k - 1 };
            h.or(own[beside])
        })
        .collect::<Option<_>>()?;
    // Which way the carrier runs is read off its net progress: a structure
    // choice, since the bound holds for either.
    let whole = || stretches.iter().zip(&headings);
    let mut forward = 0.0;
    for (stretch, heading) in whole() {
        for (s, part) in parts(spans, stretch.params) {
            let g = s.along(&heading.axis, part)?;
            let step = *g.last()? - *g.first()?;
            forward += middle(step);
        }
    }
    let sense = point(if forward < 0.0 { -1.0 } else { 1.0 });
    let mut work = Work::new(halvings);
    let mut behind = Behind {
        now: 0.0,
        most: 0.0,
    };
    for (stretch, heading) in whole() {
        let heading = Heading {
            axis: heading.axis.map(|a| a * sense),
            ..*heading
        };
        for (s, part) in parts(spans, stretch.params) {
            behind = behind.over(s, heading, part, enough, &mut work)?;
        }
    }
    Some(behind.most)
}

/// What [`passes_start`] read.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Closing {
    /// The carrier runs past its start by no more than ε.
    Once,
    /// It runs past by at least this many metres.
    Past(f64),
    /// Neither is proved.
    Unread,
}

/// **Whether the carrier, once it has left its start, runs past it
/// again** by more than ε: round a section that closes, limb 3's arc is
/// one arc however often the carrier goes round.
///
/// Two points that stand for one point of the section lie within
/// `2 ε / sin θ` of each other, `θ` the least angle the surfaces cross at
/// in the box, and within `slack`, how far apart two points of the tube
/// that stand for one can be at all; and the carrier's lead over its start
/// there is read along the section's direction in the box ([`Heading`]).
/// The boxes from the first on that touch the start are the carrier
/// leaving it: the section is a graph in each, over which the carrier
/// stands ahead of its start however far it goes, and the first box off
/// the start ends them. A chain that starts in a node's box does not pass its start, since the
/// tube holds no node but at an end.
pub(crate) fn passes_start(
    spans: &[Channels<3>],
    stretches: &[Stretch],
    (eps, slack): (f64, f64),
    halvings: usize,
) -> Closing {
    let (Some(span), Some(first)) = (spans.first(), stretches.first()) else {
        return Closing::Unread;
    };
    if first.normals.is_none() {
        return Closing::Once;
    }
    let Some(from) = span.at(span.span.0.max(first.params.0)) else {
        return Closing::Unread;
    };
    let mut work = Work::new(halvings);
    let mut left = false;
    let mut said = Closing::Once;
    for stretch in stretches {
        // At a node's box, the chain's last, the arc ends.
        let Some(normals) = &stretch.normals else {
            continue;
        };
        let near = |points: &[[Interval; 3]], reach: f64| {
            points
                .iter()
                .copied()
                .reduce(|a, b| core::array::from_fn(|k| Interval::hull(a[k], b[k])))
                .is_none_or(|h| {
                    let off = core::array::from_fn(|k| h[k] - from[k]);
                    let far = Certification::sqrt(geom_core::interval::norm_sq(&off));
                    low(far) <= reach
                })
        };
        let sine = sine(&normals[0], &normals[1]);
        let reach = high(point(2.0) * point(eps) / point(sine));
        // `min` takes the slack where no angle reads.
        let reach = reach.min(slack);
        let mut open: Vec<_> = parts(spans, stretch.params).collect();
        let whole: Option<Vec<_>> = open.iter().map(|(s, p)| s.points(*p)).collect();
        let touches = whole.is_none_or(|w| near(&w.concat(), reach));
        if !left {
            left = !touches;
            continue;
        }
        if !touches {
            continue;
        }
        let Some(heading) = stretch.heading() else {
            return Closing::Unread;
        };
        // The carrier's way along the heading, over the stretch.
        let step = |(s, p): &(&Channels<3>, (f64, f64))| {
            let g = s.along(&heading.axis, *p)?;
            Some(middle(*g.last()? - *g.first()?))
        };
        let run = open.iter().map(step).sum::<Option<f64>>();
        let Some(run) = run.filter(|r| r.is_finite()) else {
            return Closing::Unread;
        };
        let sense = point(if run < 0.0 { -1.0 } else { 1.0 });
        let lead = |p: &[Interval; 3]| {
            let off = core::array::from_fn(|k| p[k] - from[k]);
            geom_core::interval::dot(&off, &heading.axis) * sense
        };
        while let Some((s, part)) = open.pop() {
            let Some(points) = s.points(part) else {
                return Closing::Unread;
            };
            let most = points.iter().map(|p| high(lead(p))).fold(0.0, f64::max);
            if !near(&points, reach) || high(point(most) / point(heading.cosine)) <= eps {
                continue;
            }
            // A point beside the start and surely past it.
            if let Some(p) = s.at(geom::mid_param(part.0, part.1)) {
                let off = core::array::from_fn(|k| p[k] - from[k]);
                let far = Certification::sqrt(geom_core::interval::norm_sq(&off));
                if high(far) <= reach && low(lead(&p)) > eps {
                    return Closing::Past(low(lead(&p)));
                }
            }
            match halved(part, &mut work) {
                Some(halves) => open.extend(halves.map(|h| (s, h))),
                // No finer: what else is open may still say it surely.
                None => said = Closing::Unread,
            }
        }
    }
    said
}

/// How far the carrier stands behind the farthest point it has reached,
/// and the most it has yet, upper bounds in metres.
#[derive(Clone, Copy)]
struct Behind {
    now: f64,
    most: f64,
}

impl Behind {
    /// After `part` of the span `s`, read along `heading`; `None` where
    /// a row does not read.
    fn over(
        self,
        s: &Channels<3>,
        heading: Heading,
        part: (f64, f64),
        enough: f64,
        work: &mut Work,
    ) -> Option<Self> {
        let g = s.along(&heading.axis, part)?;
        let metres = |fall: f64| high(point(fall) / point(heading.cosine));
        // The fall between any value and a later one, and to the last.
        let mut top = high(*g.first()?);
        let (mut fall, mut to_last) = (0.0f64, 0.0f64);
        for v in &g[1..] {
            to_last = high(point(top) - *v).max(0.0);
            fall = fall.max(to_last);
            top = top.max(high(*v));
        }
        let net = low(*g.last()? - *g.first()?);
        let start = if net >= 0.0 {
            high(point(self.now) - point(net)).max(0.0)
        } else {
            high(point(self.now) + point(metres(-net)))
        };
        let whole = Self {
            now: start.max(metres(to_last)),
            most: self.most.max(high(point(self.now) + point(metres(fall)))),
        };
        // Fine enough; or nothing falls here; or the part's own ends fall
        // by more than is asked, which no halving takes back.
        let sure = low(*g.first()? - *g.last()?);
        if whole.most <= enough || fall <= 0.0 || sure > enough {
            return Some(whole);
        }
        let Some([a, b]) = halved(part, work) else {
            return Some(whole);
        };
        self.over(s, heading, a, enough, work)?
            .over(s, heading, b, enough, work)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    /// A box in which the section turns by 45° either way of its middle:
    /// a carrier that backs up by `d` along a direction 40° off that
    /// middle falls by `d cos 40°` along it, and the bound is `d`'s all the
    /// same. Red under a fall along the axis read as one along the
    /// section.
    #[test]
    fn a_fall_is_bounded_along_the_section_wherever_it_turns_in_the_box() {
        let d = 1e-3;
        let (sin, cos) = 40f64.to_radians().sin_cos();
        // Out by one, back by `d`, and out again, a line each.
        let stations = [0.0, 1.0, 1.0 - d, 2.0];
        let spans: Vec<Channels<3>> = stations
            .windows(2)
            .zip([0.0, 1.0, 2.0])
            .map(|(w, at)| Channels {
                span: (at, at + 1.0),
                homogeneous: [cos, sin, 0.0].map(|c| w.iter().map(|x| point(c * x)).collect()),
                weights: vec![point(1.0); 2],
            })
            .collect();
        let wide = Interval::hull(point(-1.0), point(1.0));
        // The normals' cross product is `(1, [-1, 1], 0)`.
        let normals = [
            [point(0.0), point(0.0), point(1.0)],
            [wide, point(-1.0), point(0.0)],
        ];
        let stretch = Stretch {
            params: (0.0, 3.0),
            normals: Some(normals),
        };
        let most = backs_up(&spans, &[stretch], 0.0, 1 << 8).expect("the box has a heading");
        assert!(most >= d, "bounded by {most}");
        assert!(
            most <= 1.5 * d,
            "bounded by {most}, no nearer than √2 allows"
        );
    }
}
