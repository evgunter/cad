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
//! What answers it is **how far it backs up**, in metres ([`backs_up`]):
//! the farthest the carrier moves back against the section, read over
//! every direction the section takes in the box ([`Heading`]). One
//! direction would not do: within the tube a carrier has room beside the
//! section, and one that crosses that room while it backs up runs forward
//! along any axis that leans far enough toward the crossing. A carrier
//! that backs up by no more than ε is, at the tolerance, one that does
//! not.
//!
//! **What a Bernstein row says of a fall.** Over a part of a span the
//! curve's component along an axis is a mean of its control values
//! `g₀ … g_p` with the rational basis for weights, and that basis moves
//! its weight toward the later values as the parameter grows (its
//! likelihood ratio is monotone, the weights being positive). So for
//! `s < t` the two means pair each earlier value with one no earlier:
//! `g(s) − g(t) ≤ max (gᵢ − gⱼ)` over `i ≤ j`. That holds along each
//! direction, so the most over all of them is read point by point. No
//! derivative is read, and a slow stretch reads as a fall of nothing.
//!
//! **A section that closes** is one arc however often the carrier goes
//! round it, and going round again is no fall. So the carrier is read
//! against its start as well ([`passes_start`]).

use std::cell::LazyCell;

use geom::NurbsCurve3;
use geom_core::interval::certification::Certification;
use geom_core::spline::{Knots, restrict_segment};
use geom_core::work::{Allowed, Cap, Counted, Counter};
use geom_core::{Bounds as _, CertifiedBounds, Ends, Interval};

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
        weights: &[Interval],
    ) -> Option<Vec<Self>> {
        if !knots.is_point() {
            return None;
        }
        let held: Vec<Interval> = lifted(knots.values());
        let homogeneous: [Vec<Interval>; N] = coords
            .iter()
            .map(|c| c.iter().zip(weights).map(|(x, w)| *x * *w).collect())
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
                weights: row(weights)?,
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
}

/// The spans of `net` about its own start, which is what a [`Run`] reads:
/// its moves are differences, and a coordinate far from the origin is
/// rounded no finer than its own spacing. `None` where a row does not
/// read.
pub(crate) fn net_spans<T: CertifiedBounds>(net: &NurbsCurve3<T>) -> Option<Vec<Channels<3>>> {
    let mut coords = net.certified_coords();
    for channel in &mut coords {
        let start = point(middle(*channel.first()?));
        for x in channel {
            *x = *x - start;
        }
    }
    Channels::of(net.knot_values(), &coords, &net.certified_weights())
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

/// The parts of `spans`, which run in order, over `stretch`, each with its
/// span.
pub(crate) fn parts<const N: usize>(
    spans: &[Channels<N>],
    stretch: (f64, f64),
) -> impl Iterator<Item = (&Channels<N>, (f64, f64))> {
    let from = spans.partition_point(|s| s.span.1 <= stretch.0);
    spans[from..]
        .iter()
        .take_while(move |s| s.span.0 < stretch.1)
        .map(move |s| (s, (s.span.0.max(stretch.0), s.span.1.min(stretch.1))))
}

/// The box of the control points of `spans` over `part`. `None` where one
/// does not read, or no span meets the part.
pub(crate) fn hull_over<const N: usize>(
    spans: &[Channels<N>],
    part: (f64, f64),
) -> Option<[Interval; N]> {
    let rows: Option<Vec<_>> = parts(spans, part).map(|(s, p)| s.points(p)).collect();
    rows?
        .into_iter()
        .flatten()
        .reduce(|a, b| core::array::from_fn(|k| Interval::hull(a[k], b[k])))
}

/// A count of `halvings` of the carrier's parts, none spent. No call hands
/// limb 3 an allowance.
fn counter(halvings: usize) -> Counter {
    Counter::new(Allowed::fixed(Cap::new(
        &Counted {
            name: "onward_work",
            unit: "halvings",
        },
        halvings,
    )))
}

/// The two halves of `part`, where `work` has room for one more halving.
fn halved(part: (f64, f64), work: &mut Counter) -> Option<[(f64, f64); 2]> {
    let mid = geom::mid_param(part.0, part.1);
    if !(part.0 < mid && mid < part.1 && work.admits(1)) {
        return None;
    }
    work.spend(1);
    Some([(part.0, mid), (mid, part.1)])
}

/// The lengths a carrier is read by, in metres.
#[derive(Clone, Copy)]
pub(crate) struct Reach {
    /// The most it may back up, or run past its start.
    pub(crate) eps: f64,
    /// How far any of its points stands from either surface at most: ε, or
    /// limb 2's bound where that is read and is less.
    pub(crate) off: f64,
    /// The rung's: how far limb 3's tube reaches about it.
    pub(crate) radius: f64,
}

/// **How two surfaces cross over a box**: the section's direction there,
/// the cross product of their normals, not normalised, and a lower bound
/// on the sine between them.
#[derive(Clone, Copy)]
pub(crate) struct Crossing {
    tangent: [Interval; 3],
    sine: f64,
}

impl Crossing {
    /// Of the normals' cross product, enclosed as `tangent`, and a lower
    /// bound on the `sine` between them; no number bounds nothing.
    pub(crate) fn new(tangent: [Interval; 3], sine: f64) -> Self {
        Self {
            tangent,
            // `max` takes zero where no sine reads.
            sine: sine.clamp(0.0, 1.0).max(0.0),
        }
    }

    /// Of the cross product `tangent` of the `normals`, whose lengths alone
    /// are read.
    pub(crate) fn across(tangent: [Interval; 3], normals: &[[Interval; 3]; 2]) -> Self {
        let norm = |v: &[Interval; 3]| Certification::sqrt(geom_core::interval::norm_sq(v));
        let lengths = norm(&normals[0]) * norm(&normals[1]);
        Self::new(tangent, low(norm(&tangent) / lengths))
    }

    /// Of two normals enclosed apart.
    pub(crate) fn of(normals: &[[Interval; 3]; 2]) -> Self {
        let tangent = geom_core::interval::cross(&normals[0], &normals[1]);
        Self::across(tangent, normals)
    }

    /// **How far from a point of the carrier the section beside it can
    /// lie**, as a share of the tube's `radius`, one at most: half of
    /// [`tube_width`].
    pub(crate) fn section_beside(&self, reach: Reach) -> f64 {
        let half = 0.5 * tube_width(reach.off, self.sine);
        // `min` takes the tube where no angle reads.
        high(point(half) / point(reach.radius)).min(1.0)
    }
}

/// **A stretch of the carrier and the section beside it**: its parameter
/// range, and how the surfaces cross over limb 3's box about it, `None` in
/// a node's box, where they touch.
pub(crate) struct Stretch<'a> {
    pub(crate) params: (f64, f64),
    pub(crate) across: Option<Across<'a>>,
}

/// How the surfaces cross over a box: read cheaply, and as finely as limb 3
/// reads its margin. The finer costs many times the other, and is asked
/// only where it is needed.
pub(crate) struct Across<'a> {
    /// The section's directions over the box: what most stretches are read
    /// by.
    heading: Option<Heading>,
    /// The crossing, read when first asked.
    pub(crate) crossing: LazyCell<Crossing, Box<dyn FnOnce() -> Crossing + 'a>>,
}

impl<'a> Across<'a> {
    pub(crate) fn new(direction: [Interval; 3], crossing: impl FnOnce() -> Crossing + 'a) -> Self {
        Self {
            heading: Heading::of(&direction),
            crossing: LazyCell::new(Box::new(crossing)),
        }
    }
}

/// How the surfaces cross beside a part of stretch `k`, enclosed over
/// limb 3's box about that part alone: what a halving reads finer. `None`
/// where that does not read.
pub(crate) type Beside<'a> = &'a dyn Fn(usize, (f64, f64)) -> Option<Crossing>;

/// The carrier's `spans` about its own start ([`net_spans`]), its
/// `stretches`, and the crossing `beside` a part of one.
#[derive(Clone, Copy)]
pub(crate) struct Run<'a, 's> {
    pub(crate) spans: &'a [Channels<3>],
    pub(crate) stretches: &'a [Stretch<'s>],
    pub(crate) beside: Beside<'a>,
}

impl Run<'_, '_> {
    /// The section's heading beside `part` of stretch `k`.
    fn heading(&self, k: usize, part: (f64, f64)) -> Option<Heading> {
        Heading::of(&(self.beside)(k, part)?.tangent)
    }

    /// **The heading a node's box `k` is read along**: the section's where it
    /// enters the box, the narrowest cone read at that end of the box beside
    /// it, opened to every direction within 45° of it.
    ///
    /// At the node the surfaces are tangent, so no direction is enclosed
    /// inside, and a second branch leaves it. The section's own direction
    /// is in the cone wherever it turns by less than 45° in the box. And a
    /// carrier that runs out along either branch and back falls on one of
    /// the two legs, at whatever angle the branches cross: one of two
    /// opposite moves runs square to the axis or against it, and falls by
    /// `1/√2` of its length or more along some direction of the cone.
    fn at_node(&self, k: usize) -> Option<Heading> {
        let (from, after) = match k.checked_sub(1) {
            Some(before) => (before, false),
            None => (1, true),
        };
        let mut part = self.stretches.get(from)?.params;
        let mut best: Option<Heading> = None;
        for _ in 0..NODE_HALVINGS {
            if let Some(h) = self.heading(from, part)
                && h.reads()
                && best.is_none_or(|b| h.cosine > b.cosine)
            {
                best = Some(h);
            }
            let mid = geom::mid_param(part.0, part.1);
            part = if after { (part.0, mid) } else { (mid, part.1) };
        }
        let open = core::f64::consts::FRAC_1_SQRT_2;
        best.map(|h| Heading {
            cosine: h.cosine.min(open.next_down()),
            sine: h.sine.max(open.next_up()),
            tangent: None,
            ..h
        })
    }

    /// Which way the carrier runs along the section, `true` against it,
    /// read off its net progress: a structure choice, since the bounds
    /// hold for either. So a stretch's own directions do where they read,
    /// and only one that turns too far for them is halved.
    fn against(&self, work: &mut Counter) -> bool {
        let mut forward = 0.0;
        for (k, stretch) in self.stretches.iter().enumerate() {
            let Some(across) = &stretch.across else {
                continue;
            };
            let whole = across.heading.filter(Heading::reads);
            let mut open: Vec<_> = parts(self.spans, stretch.params).collect();
            while let Some((s, part)) = open.pop() {
                let heading = whole.or_else(|| self.heading(k, part));
                match heading.and_then(|h| run(s, &h, part)) {
                    Some(on) => forward += on,
                    None => {
                        open.extend(halved(part, work).into_iter().flatten().map(|p| (s, p)));
                    }
                }
            }
        }
        forward < 0.0
    }
}

/// How often the box beside a node is halved toward it for a heading.
// work-bound: unspendable — every halving is read, and how narrow a cone is kept turns on how many
const NODE_HALVINGS: usize = 16;

/// The section's direction over a stretch: a unit axis, and the cone about
/// it that holds the section's tangent over the box, by a lower bound on
/// its cosine and an upper one on its sine; and the enclosure `tangent` of
/// that tangent, not normalised, with its length, where one is read.
#[derive(Clone, Copy)]
struct Heading {
    axis: [Interval; 3],
    cosine: f64,
    sine: f64,
    tangent: Option<([Interval; 3], Interval)>,
}

impl Heading {
    /// The cone of `tangent` about its middle, and `tangent` itself; `None`
    /// where it does not read.
    ///
    /// An enclosure that reaches square to its middle has no such cone, and
    /// is held as every direction there is ([`Self::reads`] says no). Its
    /// product with a move may still have one sign: where the wall is at
    /// rest at an end, so that the enclosure holds zero there however short
    /// the part is, a carrier that runs on from the end does not fall.
    fn of(tangent: &[Interval; 3]) -> Option<Self> {
        if !tangent.iter().all(|t| t.is_certified()) {
            return None;
        }
        let norm = |v: &[Interval; 3]| Certification::sqrt(geom_core::interval::norm_sq(v));
        let whole = norm(tangent);
        let mid = tangent.map(middle);
        let length = mid.iter().map(|m| m.powi(2)).sum::<f64>().sqrt();
        let any = Self {
            axis: [1.0, 0.0, 0.0].map(point),
            cosine: -1.0,
            sine: 1.0,
            tangent: Some((*tangent, whole)),
        };
        if !(length.is_finite() && length > 0.0) {
            return Some(any);
        }
        let axis = mid.map(|m| point(m / length));
        let along = geom_core::interval::dot(&axis, tangent);
        let cosine = low(point(low(along)) / point(high(whole)));
        if !(cosine.is_finite() && cosine > 0.0) {
            return Some(Self { axis, ..any });
        }
        let across = high(norm(&geom_core::interval::cross(&axis, tangent)));
        // `min` takes one where no length reads.
        let sine = high(point(across) / point(low(whole))).min(1.0);
        Some(Self {
            axis,
            cosine,
            sine,
            ..any
        })
    }

    /// Whether the section's directions lie within a cone narrower than a
    /// half-space.
    fn reads(&self) -> bool {
        self.cosine > 0.0
    }

    /// The least and the most of the move `d` along any direction the
    /// section takes, by two bounds that each hold: over the cone, `d`'s
    /// part along the axis and all that is left of `d` times the sine; and
    /// `d`'s product with the tangent's own enclosure, over its length.
    /// The cone's axis is the middle of that enclosure, and leans where the
    /// enclosure is one-sided, as beside an end near a node: a move that no
    /// direction there takes back falls along the cone and not along the
    /// tangent.
    fn moves(&self, d: &[Interval; 3]) -> (f64, f64) {
        let along = geom_core::interval::dot(d, &self.axis);
        let rest = core::array::from_fn(|k| d[k] - self.axis[k] * along);
        let rest = high(Certification::sqrt(geom_core::interval::norm_sq(&rest)));
        let room = point(high(point(rest) * point(self.sine)));
        let cosine = Interval::hull(point(self.cosine), point(1.0));
        let part = along * cosine;
        let (least, most) = (low(part - room), high(part + room));
        let Some((tangent, length)) = &self.tangent else {
            return (least, most);
        };
        let product = geom_core::interval::dot(d, tangent);
        // Each end over the length that takes it farthest out.
        let over = |x: f64, length: f64| point(x) / point(length);
        let (short, long) = (low(*length), high(*length));
        let (lo, hi) = (low(product), high(product));
        let own_least = low(over(lo, if lo < 0.0 { short } else { long }));
        let own_most = high(over(hi, if hi < 0.0 { long } else { short }));
        // `max` and `min` take the bound that reads.
        (least.max(own_least), most.min(own_most))
    }

    /// Whether the move `d` is shown, off the tangent alone, to fall along
    /// no direction the section takes. Moves that all advance add up to one
    /// that does.
    fn advances(&self, d: &[Interval; 3]) -> bool {
        self.tangent
            .is_some_and(|(t, _)| low(geom_core::interval::dot(d, &t)) >= 0.0)
    }

    /// The other way along the section.
    fn turned(self) -> Self {
        Self {
            axis: self.axis.map(|a| -a),
            tangent: self.tangent.map(|(t, length)| (t.map(|t| -t), length)),
            ..self
        }
    }
}

fn less(a: &[Interval; 3], b: &[Interval; 3]) -> [Interval; 3] {
    core::array::from_fn(|k| a[k] - b[k])
}

/// **How far the carrier backs up along the section**, in metres: an upper
/// bound on the farthest it moves back from a point it has reached, read with
/// the section's direction or against it, as its net progress runs.
/// [`Fall::Past`] where it surely falls by more than `enough`, at the first
/// place that shows it; [`Fall::Unread`] where
/// no bound reads: the budget ends with the section still turning square to
/// its own middle direction beside some part, or a row does not read.
///
/// `enough` is the fall that need not be read finer: a part whose fall
/// takes the carrier no farther back than that is not halved.
///
/// Each move is read at the worst over every direction the section takes
/// beside the part ([`Heading::moves`]): a fall at its most, and what the
/// carrier regains at its least. A part halved has its section's
/// directions enclosed again. A node's box is read along the section in
/// the box beside it.
///
/// What is bounded is the largest drop from any point to any later one,
/// along the whole run ([`Behind`]): an advance closes a drop that is open,
/// down to nothing, and earns no credit for a later one.
pub(crate) fn backs_up(run: Run<'_, '_>, enough: f64, halvings: usize) -> Fall {
    let mut work = counter(halvings);
    let against = run.against(&mut work);
    let mut walk = Walk {
        run,
        against,
        enough,
        work,
    };
    let mut behind = Behind {
        now: 0.0,
        most: 0.0,
        sure: 0.0,
    };
    for (k, stretch) in run.stretches.iter().enumerate() {
        let along = match &stretch.across {
            Some(across) => across.heading.map_or(Along::Part, Along::Whole),
            None => match run.at_node(k) {
                Some(h) => Along::Node(h),
                None => return Fall::Unread,
            },
        };
        for (s, part) in parts(run.spans, stretch.params) {
            match walk.over(behind, s, (k, along), part) {
                Some(b) if b.sure > enough => return Fall::Past(b.sure),
                Some(b) => behind = b,
                None => return Fall::Unread,
            }
        }
    }
    if behind.most.is_finite() {
        Fall::Within(behind.most)
    } else {
        Fall::Unread
    }
}

/// How far the carrier runs over `part` along the middle of `heading`, for
/// a choice that no bound rests on. `None` where the heading is no cone and
/// the move not of one sign along it.
fn run(s: &Channels<3>, heading: &Heading, part: (f64, f64)) -> Option<f64> {
    let points = s.points(part)?;
    let d = less(points.last()?, points.first()?);
    let along = middle(geom_core::interval::dot(&d, &heading.axis));
    if heading.reads() {
        return Some(along);
    }
    let (least, most) = heading.moves(&d);
    if least >= 0.0 {
        Some(along.abs())
    } else if most <= 0.0 {
        Some(-along.abs())
    } else {
        None
    }
}

/// **How far apart two points that stand for one point of the section can
/// lie**, each within `off` of both surfaces, which cross at no less than
/// the angle of `sine`.
///
/// Within `d` of two planes at the angle `θ` is a rhombus about their line,
/// its half diagonals `d / sin(θ/2)` and `d / cos(θ/2)`: two of its points
/// are at most `2 d / sin(θ/2)` apart, no more than `4 d / sin θ`, since
/// `sin θ ≤ 2 sin(θ/2)`, and the same holds of `cos(θ/2)`.
fn tube_width(off: f64, sine: f64) -> f64 {
    high(point(4.0) * point(off) / point(sine))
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
/// Two points that stand for one point of the section are at most
/// [`tube_width`] apart at the least angle the surfaces cross at in the
/// box, and no farther than the tube's `radius` lets two of its points
/// that stand for one be at all. One that leads the start by up to
/// `2 ε` is that much farther. The carrier's lead over its start there is
/// read over every direction of the section in the box ([`Heading`]).
///
/// **Leaving the start** is no lap. The carrier has left it where it has
/// stood farther from it than two such points can lie. Until then it has
/// gone round nothing while every box so far turns the section by less
/// than square to where it set out, since it moves on along that one
/// direction; past that, a loop smaller than the tube can have closed, and
/// nothing is proved. The first box alone closes nothing: the section is a
/// graph in it.
///
/// **It is surely past** where it has stood farther from its start than
/// the tube reaches, and is back beside it, ahead, in a box that holds the
/// two: the section is a graph there, so they stand on one piece of it. A
/// box whose angle does not read tells no lap from the section beside it.
///
/// A chain that starts in a node's box does not pass its start, since the
/// tube holds no node but at an end.
pub(crate) fn passes_start(
    along: Run<'_, '_>,
    Reach { eps, off, radius }: Reach,
    halvings: usize,
) -> Closing {
    // A point of the section stands beside the carrier's within the tube's
    // pad, the radius along each axis: so two of the carrier's that stand
    // for one are at most `2√3` radii apart.
    let slack = 4.0 * radius;
    let Run {
        spans, stretches, ..
    } = along;
    let (Some(span), Some(first)) = (spans.first(), stretches.first()) else {
        return Closing::Unread;
    };
    let Some(setting_out) = &first.across else {
        return Closing::Once;
    };
    let Some(from) = span.at(span.span.0.max(first.params.0)) else {
        return Closing::Unread;
    };
    let mut work = counter(halvings);
    // Asked only where the carrier comes back beside its start.
    let mut against = None;
    // The farthest a whole box's carrier has stood from the start, and
    // whether the section has turned by less than square since.
    let mut farthest = 0.0f64;
    let set_out = setting_out.heading;
    let mut onward = true;
    let mut said = Closing::Once;
    for (k, stretch) in stretches.iter().enumerate() {
        // At a node's box, the chain's last, the arc ends.
        let Some(across) = &stretch.across else {
            continue;
        };
        // How far the hull of `points` stands from the start.
        let away = |points: &[[Interval; 3]]| {
            let hull = points
                .iter()
                .copied()
                .reduce(|a, b| core::array::from_fn(|k| Interval::hull(a[k], b[k])));
            hull.map_or(0.0, |h| {
                low(Certification::sqrt(geom_core::interval::norm_sq(&less(
                    &h, &from,
                ))))
                .max(0.0)
            })
        };
        let beside = |apart: f64| high(point(apart) + point(2.0) * point(eps));
        let mut open: Vec<_> = parts(spans, stretch.params).collect();
        let whole: Option<Vec<_>> = open.iter().map(|(s, p)| s.points(*p)).collect();
        let whole = whole.map_or(0.0, |w| away(&w.concat()));
        let far = beside(slack);
        // Until the carrier has gone past every reach there is.
        if farthest <= far {
            onward &=
                set_out.is_some_and(|h| across.heading.is_some_and(|on| on.advances(&h.axis)));
        }
        // Past it no angle need be read.
        if whole > far {
            farthest = farthest.max(whole);
            continue;
        }
        let wide = tube_width(off, across.crossing.sine);
        // `min` takes the slack where no angle reads. The lead is past ε
        // before the reach ends.
        let reach = beside(wide.min(slack));
        let left = farthest > reach;
        // A lap goes farther than any two points that stand for one, and
        // the start is in this box.
        let laps = farthest > far && beside(wide) <= radius;
        farthest = farthest.max(whole);
        if whole > reach {
            continue;
        }
        if !left {
            if k > 0 && !onward {
                said = Closing::Unread;
            }
            continue;
        }
        let against = *against.get_or_insert_with(|| along.against(&mut work));
        while let Some((s, part)) = open.pop() {
            let Some(points) = s.points(part) else {
                return Closing::Unread;
            };
            if away(&points) > reach {
                continue;
            }
            let heading = along.heading(k, part);
            let heading = heading.map(|h| if against { h.turned() } else { h });
            let lead = |p: &[Interval; 3]| heading.map(|h| h.moves(&less(p, &from)));
            let most = points
                .iter()
                .map(|p| lead(p).map_or(f64::INFINITY, |l| l.1));
            if most.fold(0.0, f64::max) <= eps {
                continue;
            }
            // A point beside the start and surely past it.
            if let Some(p) = s.at(geom::mid_param(part.0, part.1)) {
                let far = Certification::sqrt(geom_core::interval::norm_sq(&less(&p, &from)));
                if let Some((least, _)) = lead(&p)
                    && laps
                    && high(far) <= reach
                    && least > eps
                {
                    return Closing::Past(least);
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

/// What [`backs_up`] read, in metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Fall {
    /// The carrier backs up by no more than this.
    Within(f64),
    /// It backs up by at least this, more than was asked.
    Past(f64),
    /// No bound reads.
    Unread,
}

/// How far the carrier stands behind the farthest point it has reached,
/// and the most it has yet, upper bounds in metres; and how far it surely
/// stands behind some point it has reached.
#[derive(Clone, Copy)]
struct Behind {
    now: f64,
    most: f64,
    sure: f64,
}

/// What directions a part of a stretch is read along.
#[derive(Clone, Copy)]
enum Along {
    /// Those in the stretch's whole box, read once for all its parts. They
    /// show that nothing falls, or that something surely does; a fall they
    /// leave open is read along [`Self::Part`].
    Whole(Heading),
    /// Those beside the part itself.
    Part,
    /// A node's box, whole ([`Run::at_node`]).
    Node(Heading),
}

/// The walk of [`backs_up`] over the parts of its run.
struct Walk<'a, 's> {
    run: Run<'a, 's>,
    against: bool,
    enough: f64,
    work: Counter,
}

impl Walk<'_, '_> {
    /// `behind` after `part` of the span `s` in stretch `k`, read `along`;
    /// `None` where a row does not read.
    fn over(
        &mut self,
        behind: Behind,
        s: &Channels<3>,
        (k, along): (usize, Along),
        part: (f64, f64),
    ) -> Option<Behind> {
        let heading = match along {
            Along::Whole(h) | Along::Node(h) => Some(h),
            Along::Part => self.run.heading(k, part),
        };
        let Some(heading) = heading else {
            let halves = halved(part, &mut self.work)?;
            return self.over_halves(behind, s, (k, along), halves);
        };
        let heading = if self.against {
            heading.turned()
        } else {
            heading
        };
        let points = s.points(part)?;
        let end = points.len().checked_sub(1)?;
        // The fall from a point here to a later one, and from the part's
        // start, and to its last point.
        let (mut fall, mut from_start, mut to_last) = (0.0f64, 0.0f64, 0.0f64);
        let (net, at_most) = heading.moves(&less(points.last()?, points.first()?));
        // Where each step advances so does the move between any two.
        let mut steps = points.windows(2);
        if !steps.all(|w| heading.advances(&less(&w[1], &w[0]))) {
            for (i, p) in points.iter().enumerate() {
                for (j, q) in points.iter().enumerate().skip(i + 1) {
                    let (least, _) = heading.moves(&less(q, p));
                    fall = fall.max(-least);
                    if i == 0 {
                        from_start = from_start.max(-least);
                    }
                    if j == end {
                        to_last = to_last.max(-least);
                    }
                }
            }
        }
        let start = high(point(behind.now) - point(net));
        let whole = Behind {
            now: start.max(to_last),
            most: behind
                .most
                .max(fall)
                .max(high(point(behind.now) + point(from_start))),
            // The mouth's directions prove nothing of the section in a
            // node's box, so no fall there is sure.
            sure: match along {
                Along::Whole(_) | Along::Part => low(point(behind.sure) - point(at_most)).max(0.0),
                Along::Node(_) => 0.0,
            },
        };
        // Nothing falls here; or the carrier surely falls by more than is
        // asked, which no finer reading takes back.
        if fall <= 0.0 || whole.sure > self.enough {
            return Some(whole);
        }
        if let Along::Whole(_) = along {
            return self.over(behind, s, (k, Along::Part), part);
        }
        // Fine enough.
        if whole.most <= self.enough {
            return Some(whole);
        }
        match halved(part, &mut self.work) {
            Some(halves) => self.over_halves(behind, s, (k, along), halves),
            None => Some(whole),
        }
    }

    /// [`Self::over`] each of two halves of a part in turn, up to where a
    /// fall is sure.
    fn over_halves(
        &mut self,
        behind: Behind,
        s: &Channels<3>,
        (k, along): (usize, Along),
        [a, b]: [(f64, f64); 2],
    ) -> Option<Behind> {
        let behind = self.over(behind, s, (k, along), a)?;
        if behind.sure > self.enough {
            return Some(behind);
        }
        self.over(behind, s, (k, along), b)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    /// A carrier of straight spans through `net`, one a unit of parameter.
    fn through(net: &[[f64; 3]]) -> Vec<Channels<3>> {
        net.windows(2)
            .enumerate()
            .map(|(at, w)| Channels {
                span: (at as f64, at as f64 + 1.0),
                homogeneous: core::array::from_fn(|k| w.iter().map(|p| point(p[k])).collect()),
                weights: vec![point(1.0); 2],
            })
            .collect()
    }

    /// One crossing, read as finely at either asking.
    fn across(crossing: Crossing) -> Option<Across<'static>> {
        Some(Across::new(crossing.tangent, move || crossing))
    }

    /// How far a carrier through `net` backs up where the normals' cross
    /// product is `(1, turn, 0)` throughout, asked of `enough`.
    fn read(net: &[[f64; 3]], turn: Interval, enough: f64) -> f64 {
        let normals = [
            [point(0.0), point(0.0), point(1.0)],
            [turn, point(-1.0), point(0.0)],
        ];
        let stretch = Stretch {
            params: (0.0, (net.len() - 1) as f64),
            across: across(Crossing::of(&normals)),
        };
        let run = Run {
            spans: &through(net),
            stretches: &[stretch],
            beside: &|_, _| Some(Crossing::of(&normals)),
        };
        match backs_up(run, enough, 1 << 8) {
            Fall::Within(most) => most,
            Fall::Past(sure) => sure,
            Fall::Unread => panic!("the box has a heading"),
        }
    }

    /// The fall read is the carrier's own along a section that does not
    /// turn, however far aside the carrier runs as it falls.
    #[test]
    fn a_fall_is_read_whatever_room_it_crosses() {
        for aside in [0.0, 1e-3, 1.0] {
            let net = [
                [0.0; 3],
                [1.0, 0.0, 0.0],
                [0.9, aside, 0.0],
                [2.0, aside, 0.0],
            ];
            let most = read(&net, point(0.0), 0.0);
            assert!((most - 0.1).abs() < 1e-12, "{aside} aside: {most}");
        }
    }

    /// A move square to the middle of the directions a section takes in its
    /// box is a fall along some of them. Red under a fall read along the
    /// middle alone, over whatever cosine.
    #[test]
    fn a_move_aside_is_a_fall_where_the_section_turns() {
        let net = [
            [0.0; 3],
            [1.0, 0.0, 0.0],
            [1.0, 1e-3, 0.0],
            [2.0, 1e-3, 0.0],
        ];
        let most = read(&net, Interval::hull(point(-1.0), point(1.0)), 1.0);
        let fall = 1e-3 * core::f64::consts::FRAC_1_SQRT_2;
        assert!(most >= fall, "bounded by {most}");
    }

    /// The drop read is the largest from any point to any later one: a long
    /// advance earns nothing for a fall after it, and one between two falls
    /// closes only what it takes back.
    #[test]
    fn a_drop_is_open_until_an_advance_closes_it() {
        for (stations, drop) in [
            (&[0.0, 100.0, 98.5, 200.0][..], 1.5),
            (&[0.0, 10.0, 9.3, 9.4, 8.7, 20.0][..], 1.3),
            (&[0.0, 10.0, 9.3, 11.0, 10.3, 20.0][..], 0.7),
        ] {
            // Over the whole run: no `enough` stops it at the first fall.
            let net: Vec<_> = stations.iter().map(|x| [*x, 0.0, 0.0]).collect();
            let most = read(&net, point(0.0), 1e3);
            assert!((most - drop).abs() < 1e-9, "{stations:?}: {most}");
        }
    }

    /// In a node's box a carrier that runs back by 2 ε is not bounded by ε,
    /// along the section it came in on, or out along the node's other
    /// branch and back, at whatever angle that crosses; one that runs on to
    /// the node is, though its section turns in the box. Neither is said to
    /// be sure. Red under a node's box read along the mouth's direction
    /// alone, and under a sure fall read in one.
    #[test]
    fn a_node_box_holds_no_way_back() {
        let eps = 1e-3;
        let normals = [
            [point(0.0), point(0.0), point(1.0)],
            [point(0.0), point(-1.0), point(0.0)],
        ];
        let said = |inside: &[[f64; 3]]| {
            let mut net = vec![[0.0; 3], [1.0, 0.0, 0.0]];
            net.extend(inside);
            let stretches = [
                Stretch {
                    params: (0.0, 1.0),
                    across: across(Crossing::of(&normals)),
                },
                Stretch {
                    params: (1.0, (net.len() - 1) as f64),
                    across: None,
                },
            ];
            let run = Run {
                spans: &through(&net),
                stretches: &stretches,
                beside: &|_, _| Some(Crossing::of(&normals)),
            };
            match backs_up(run, eps, 1 << 10) {
                Fall::Within(by) => by <= eps,
                other => panic!("nothing is sure in a node's box: {other:?}"),
            }
        };
        assert!(said(&[[1.1, 0.0, 0.0]]), "straight on");
        assert!(said(&[[1.05, 0.02, 0.0], [1.1, 0.06, 0.0]]), "turning");
        let node = [1.1, 0.0, 0.0];
        for angle in [0.0f64, 0.3, 0.9, 1.6, 2.2, 3.1] {
            let (sin, cos) = angle.sin_cos();
            let out = [node[0] + 2.0 * eps * cos, 2.0 * eps * sin, 0.0];
            assert!(!said(&[node, out, node]), "out at {angle} and back");
        }
    }

    /// The square lap of side 2, each side one box, as [`passes_start`]
    /// reads it in a tube of `radius`, its sides crossing at `sine`.
    fn laps(times: usize, (sine, radius): (f64, f64)) -> Closing {
        let eps = 1e-3;
        let corners = [[1.0, 1.0], [-1.0, 1.0], [-1.0, -1.0], [1.0, -1.0]];
        let mut net = vec![[1.0, 0.0, 0.0]];
        for _ in 0..times {
            net.extend(corners.map(|[x, y]| [x, y, 0.0]));
        }
        net.push([1.0, 0.0, 0.0]);
        let crossing = |k: usize| {
            let (sin, cos) = (k as f64 * core::f64::consts::FRAC_PI_2).sin_cos();
            let tangent = [-sin.round(), cos.round(), 0.0].map(point);
            Crossing::new(tangent, sine)
        };
        let stretches: Vec<_> = (0..net.len() - 1)
            .map(|k| Stretch {
                params: (k as f64, k as f64 + 1.0),
                across: across(crossing(k)),
            })
            .collect();
        let run = Run {
            spans: &through(&net),
            stretches: &stretches,
            beside: &|k, _| Some(crossing(k)),
        };
        let off = eps;
        passes_start(run, Reach { eps, off, radius }, 1 << 10)
    }

    /// A loop that never leaves the reach of its start is not told from two
    /// of it, and neither is said: a narrower tube is. Where no angle reads,
    /// that reach is the tube's.
    #[test]
    fn a_loop_inside_the_reach_of_its_start_is_not_told_from_two() {
        for times in [1, 2] {
            assert_eq!(laps(times, (0.0, 1.0)), Closing::Unread, "{times} laps");
        }
        assert_eq!(laps(1, (1.0, 0.25)), Closing::Once);
        assert!(matches!(laps(2, (1.0, 0.25)), Closing::Past(_)));
    }

    /// A box whose angle does not read, on the carrier's first way out and
    /// within the tube's reach of its start, is no second lap.
    #[test]
    fn a_box_with_no_angle_on_the_way_out_is_no_second_lap() {
        let net = [0.0, 1.0, 2.0, 3.0].map(|x| [x, 0.0, 0.0]);
        let crossing = |k: usize| Crossing::new([1.0, 0.0, 0.0].map(point), [1.0, 1.0, 0.0][k]);
        let stretches: Vec<_> = (0..3)
            .map(|k| Stretch {
                params: (k as f64, k as f64 + 1.0),
                across: across(crossing(k)),
            })
            .collect();
        let run = Run {
            spans: &through(&net),
            stretches: &stretches,
            beside: &|k, _| Some(crossing(k)),
        };
        let (eps, off, radius) = (1e-3, 1e-3, 1.0);
        assert_eq!(
            passes_start(run, Reach { eps, off, radius }, 1 << 10),
            Closing::Once
        );
    }

    /// A square spiral whose last side runs beside its start, half a metre
    /// out and ahead of it, in a box whose angle does not read: it is not
    /// said to be a second lap, nor to be none.
    #[test]
    fn a_strand_beside_the_start_with_no_angle_is_not_said_to_pass_it() {
        let net = [
            [1.0, 0.0],
            [1.0, 1.0],
            [-1.0, 1.0],
            [-1.0, -1.0],
            [1.5, -1.0],
            [1.5, 1.0],
        ]
        .map(|[x, y]| [x, y, 0.0]);
        let crossing = |k: usize| {
            let (sin, cos) = (k as f64 * core::f64::consts::FRAC_PI_2).sin_cos();
            let tangent = [-sin.round(), cos.round(), 0.0].map(point);
            Crossing::new(tangent, if k == 4 { 0.0 } else { 1.0 })
        };
        let stretches: Vec<_> = (0..5)
            .map(|k| Stretch {
                params: (k as f64, k as f64 + 1.0),
                across: across(crossing(k)),
            })
            .collect();
        let run = Run {
            spans: &through(&net),
            stretches: &stretches,
            beside: &|k, _| Some(crossing(k)),
        };
        let (eps, off, radius) = (1e-3, 1e-3, 0.25);
        assert_eq!(
            passes_start(run, Reach { eps, off, radius }, 1 << 10),
            Closing::Unread
        );
    }

    /// Two laps of a square section, each side one box, on opposite sides of
    /// the tube of two surfaces crossing at `0.1`: `1 / sin(0.05)` ε either
    /// way at the start. The second is past it, and one lap that ends
    /// at its start is not. Red under two points of the tube taken to lie
    /// within `2 ε / sin θ`.
    #[test]
    fn a_second_lap_on_the_far_side_of_the_tube_passes_the_start() {
        let (eps, angle) = (1e-3, 0.1f64);
        let edge = eps / (0.5 * angle).sin();
        let corners = [[1.0, -1.0], [1.0, 1.0], [-1.0, 1.0], [-1.0, -1.0]];
        let lap = |out: f64| corners.map(|c| c.map(|x| x * (1.0 + out)));
        let said = |net: Vec<[f64; 3]>| {
            let tangent = |k: usize| {
                let (sin, cos) = (k as f64 * core::f64::consts::FRAC_PI_2).sin_cos();
                [-sin.round(), cos.round()]
            };
            // Square to the tangent, half the angle either side of upright.
            let normals = |k: usize| {
                let [x, y] = tangent(k % 4);
                let (sin, cos) = (0.5 * angle).sin_cos();
                [sin, -sin].map(|s| [point(s * y), point(-s * x), point(cos)])
            };
            let stretches: Vec<_> = (0..net.len() - 1)
                .map(|k| Stretch {
                    params: (k as f64, k as f64 + 1.0),
                    across: across(Crossing::of(&normals(k))),
                })
                .collect();
            let run = Run {
                spans: &through(&net),
                stretches: &stretches,
                beside: &|k, _| Some(Crossing::of(&normals(k))),
            };
            passes_start(
                run,
                Reach {
                    eps,
                    off: eps,
                    radius: 0.25,
                },
                1 << 10,
            )
        };
        let at = |[x, y]: [f64; 2]| [x, y, 0.0];
        let start = |out: f64| [1.0 + out, 0.0, 0.0];
        let mut once = vec![start(0.0)];
        once.extend(lap(0.0)[1..].iter().chain(&lap(0.0)[..1]).map(|c| at(*c)));
        once.push(start(0.0));
        let mut twice = vec![start(-edge)];
        twice.extend(lap(-edge)[1..].iter().map(|c| at(*c)));
        twice.extend(lap(edge).map(at));
        assert_eq!(said(once), Closing::Once);
        assert!(matches!(said(twice), Closing::Past(by) if by > eps));
    }
}
