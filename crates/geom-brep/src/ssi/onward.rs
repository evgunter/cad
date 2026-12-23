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

use geom::NurbsCurve2;
use geom_core::interval::certification::Certification;
use geom_core::spline::{KnotVector, restrict_segment};
use geom_core::{Bounds as _, CertifiedBounds, Interval, Real as _};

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
    /// The spans of the curve of `coords` and `weights` on `kv`. `None`
    /// where a row does not read.
    pub(crate) fn of(
        kv: &KnotVector,
        coords: &[Vec<Interval>],
        weights: &[f64],
    ) -> Option<Vec<Self>> {
        let weights: Vec<Interval> = weights.iter().map(|w| point(*w)).collect();
        let homogeneous: [Vec<Interval>; N] = coords
            .iter()
            .map(|c| c.iter().zip(&weights).map(|(x, w)| *x * *w).collect())
            .collect::<Vec<_>>()
            .try_into()
            .ok()?;
        let mut out = Vec::new();
        for index in kv.first_span()..=kv.last_span() {
            // An empty span has no window, and no stretch to read.
            if kv.with_coeffs(&weights)?.span(index).is_none() {
                continue;
            }
            let span = (kv.knots()[index], kv.knots()[index + 1]);
            let row = |channel: &[Interval]| {
                let window = kv.with_coeffs(channel)?.span(index)?;
                window.restrict((point(span.0), point(span.1))).ok()
            };
            let rows: Option<Vec<_>> = homogeneous.iter().map(|c| row(c)).collect();
            out.push(Self {
                span,
                homogeneous: rows?.try_into().ok()?,
                weights: row(&weights)?,
            });
        }
        Some(out)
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
            let from = point(geom::mid_param(first.lo(), first.hi()));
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

fn point(x: f64) -> Interval {
    <Interval as Certification>::point(x)
}

/// The spans of a two-chart state, its two pcurves' coordinates as one
/// curve in four. `None` where the two do not share knots and weights, or
/// a row does not read.
pub(crate) fn state_spans<T: CertifiedBounds>(
    (pa, pb): (&NurbsCurve2<T>, &NurbsCurve2<T>),
) -> Option<Vec<Channels<4>>> {
    let (knots, weights) = (pa.knots_f64_interim(), pa.weights_f64_interim());
    if knots.knots() != pb.knots_f64_interim().knots() || weights != pb.weights_f64_interim() {
        return None;
    }
    let mut coords = pa.certified_coords();
    coords.extend(pb.certified_coords());
    Channels::of(knots, &coords, weights)
}

/// The parts of `spans` over `stretch`, in order, each with its span.
fn parts<const N: usize>(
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
            .is_some_and(|g| g.windows(2).all(|w| (w[1] - w[0]).lo() >= 0.0));
        rises || halved(part, work).is_some_and(|h| h.into_iter().all(|p| read(s, axis, p, work)))
    }
    parts(spans, stretch).all(|(s, part)| read(s, axis, part, work))
}

/// Whether the graph quantities `reads` are all of one strict sign: the
/// section runs one way along every box's axis.
pub(crate) fn one_sense(reads: impl IntoIterator<Item = Interval>) -> bool {
    let (mut with, mut against) = (true, true);
    for i in reads {
        with &= i.is_certified() && i.lo() > 0.0;
        against &= i.is_certified() && i.hi() < 0.0;
    }
    with || against
}

/// **A stretch of the carrier and the section beside it**: its parameter
/// range, and the cross product of the two surfaces' normals enclosed
/// over limb 3's box about it, `None` in a node's box, where the product
/// vanishes.
pub(crate) struct Stretch {
    pub(crate) params: (f64, f64),
    pub(crate) tangent: Option<[Interval; 3]>,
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
        let mid = tangent.map(|c| geom::mid_param(c.lo(), c.hi()));
        let length = mid.iter().map(|m| m.powi(2)).sum::<f64>().sqrt();
        if !(length.is_finite() && length > 0.0) {
            return None;
        }
        let axis = mid.map(|m| point(m / length));
        let along = geom_core::interval::dot(&axis, tangent);
        let norm = Certification::sqrt(geom_core::interval::norm_sq(tangent));
        let cosine = (point(along.lo()) / point(norm.hi())).lo();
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
        .map(|s| s.tangent.as_ref().map(Heading::of))
        .map(|h| h.map_or(Some(None), |h| h.map(Some)))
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
            forward += geom::mid_param(step.lo(), step.hi());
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
        let metres = |fall: f64| (point(fall) / point(heading.cosine)).hi();
        // The fall between any value and a later one, and to the last.
        let mut top = *g.first()?;
        let (mut fall, mut to_last) = (0.0f64, 0.0f64);
        for v in &g[1..] {
            to_last = (top - *v).hi().max(0.0);
            fall = fall.max(to_last);
            top = top.max(*v);
        }
        let net = (*g.last()? - *g.first()?).lo();
        let start = if net >= 0.0 {
            (point(self.now) - point(net)).hi().max(0.0)
        } else {
            (point(self.now) + point(metres(-net))).hi()
        };
        let whole = Self {
            now: start.max(metres(to_last)),
            most: self.most.max((point(self.now) + point(metres(fall))).hi()),
        };
        // Fine enough; or nothing falls here; or the part's own ends fall
        // by more than is asked, which no halving takes back.
        let sure = (*g.first()? - *g.last()?).lo();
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
