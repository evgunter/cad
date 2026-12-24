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

/// The two halves of `part`, where `work` has room for one more halving.
fn halved(part: (f64, f64), work: &mut Work) -> Option<[(f64, f64); 2]> {
    let mid = geom::mid_param(part.0, part.1);
    if !(part.0 < mid && mid < part.1 && work.admits(1)) {
        return None;
    }
    work.spend(1);
    Some([(part.0, mid), (mid, part.1)])
}

/// **A stretch of the carrier and the section beside it**: its parameter
/// range, and the two surfaces' normals enclosed over limb 3's box about
/// it, `None` in a node's box, where their cross product vanishes.
pub(crate) struct Stretch {
    pub(crate) params: (f64, f64),
    pub(crate) normals: Option<[[Interval; 3]; 2]>,
}

/// The two surfaces' normals beside a part of stretch `k`, enclosed over
/// limb 3's box about that part alone: what a halving reads finer. `None`
/// where they do not read.
pub(crate) type Beside<'a> = &'a dyn Fn(usize, (f64, f64)) -> Option<[[Interval; 3]; 2]>;

/// The carrier's `spans`, its `stretches`, and the normals `beside` a
/// part of one.
#[derive(Clone, Copy)]
pub(crate) struct Run<'a> {
    pub(crate) spans: &'a [Channels<3>],
    pub(crate) stretches: &'a [Stretch],
    pub(crate) beside: Beside<'a>,
}

impl Run<'_> {
    /// The section's heading beside `part` of stretch `k`.
    fn heading(&self, k: usize, part: (f64, f64)) -> Option<Heading> {
        let [a, b] = (self.beside)(k, part)?;
        Heading::of(&geom_core::interval::cross(&a, &b))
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
            ..h
        })
    }

    /// Which way the carrier runs along the section, `true` against it,
    /// read off its net progress: a structure choice, since the bounds
    /// hold for either.
    fn against(&self, work: &mut Work) -> bool {
        let mut forward = 0.0;
        for (k, stretch) in self.stretches.iter().enumerate() {
            if stretch.normals.is_none() {
                continue;
            }
            let mut open: Vec<_> = parts(self.spans, stretch.params).collect();
            while let Some((s, part)) = open.pop() {
                match self.heading(k, part) {
                    Some(h) => forward += run(s, &h, part).unwrap_or(0.0),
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
const NODE_HALVINGS: usize = 16;

/// The halvings a node's box may take of its own.
const NODE_WORK: usize = 256;

/// A lower bound on the sine between the normals enclosed by `n1` and
/// `n2`; zero where none reads.
pub(crate) fn sine(n1: &[Interval; 3], n2: &[Interval; 3]) -> f64 {
    let norm = |v: &[Interval; 3]| Certification::sqrt(geom_core::interval::norm_sq(v));
    let s = norm(&geom_core::interval::cross(n1, n2)) / (norm(n1) * norm(n2));
    s.ends().map_or(0.0, |s| s.lo().clamp(0.0, 1.0))
}

/// The section's direction over a stretch: a unit axis, and the cone about
/// it that holds the section's tangent over the box, by a lower bound on
/// its cosine and an upper one on its sine.
#[derive(Clone, Copy)]
struct Heading {
    axis: [Interval; 3],
    cosine: f64,
    sine: f64,
}

impl Heading {
    /// The cone of `tangent` about its middle; `None` where the enclosure
    /// reaches square to it.
    fn of(tangent: &[Interval; 3]) -> Option<Self> {
        let mid = tangent.map(middle);
        let length = mid.iter().map(|m| m.powi(2)).sum::<f64>().sqrt();
        if !(length.is_finite() && length > 0.0) {
            return None;
        }
        let axis = mid.map(|m| point(m / length));
        let norm = |v: &[Interval; 3]| Certification::sqrt(geom_core::interval::norm_sq(v));
        let along = geom_core::interval::dot(&axis, tangent);
        let cosine = low(point(low(along)) / point(high(norm(tangent))));
        let across = high(norm(&geom_core::interval::cross(&axis, tangent)));
        // `min` takes one where no length reads.
        let sine = high(point(across) / point(low(norm(tangent)))).min(1.0);
        (cosine.is_finite() && cosine > 0.0).then_some(Self { axis, cosine, sine })
    }

    /// The least and the most of the move `d` along any direction of the
    /// cone, which is at most `d`'s part along the axis and all that is
    /// left of `d` times the sine.
    fn moves(&self, d: &[Interval; 3]) -> (f64, f64) {
        let along = geom_core::interval::dot(d, &self.axis);
        let rest = core::array::from_fn(|k| d[k] - self.axis[k] * along);
        let rest = high(Certification::sqrt(geom_core::interval::norm_sq(&rest)));
        let room = point(high(point(rest) * point(self.sine)));
        let cosine = Interval::hull(point(self.cosine), point(1.0));
        let part = along * cosine;
        (low(part - room), high(part + room))
    }

    /// The other way along the section.
    fn turned(self) -> Self {
        Self {
            axis: self.axis.map(|a| -a),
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
pub(crate) fn backs_up(run: Run<'_>, enough: f64, halvings: usize) -> Fall {
    let mut work = Work::new(halvings);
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
        let fixed = match stretch.normals {
            Some(_) => None,
            None => match run.at_node(k) {
                Some(h) => Some(h),
                None => return Fall::Unread,
            },
        };
        // A node's box takes no more of the budget than its share, so that
        // what it leaves unread starves no other.
        let whole = fixed.is_some().then(|| walk.lend(NODE_WORK));
        for (s, part) in parts(run.spans, stretch.params) {
            match walk.over(behind, s, (k, fixed), part) {
                Some(b) if b.sure > enough => return Fall::Past(b.sure),
                Some(b) => behind = b,
                None => return Fall::Unread,
            }
        }
        if let Some(whole) = whole {
            walk.work = whole;
        }
    }
    Fall::Within(behind.most)
}

/// How far the carrier runs over `part` along the middle of `heading`, for
/// a choice that no bound rests on.
fn run(s: &Channels<3>, heading: &Heading, part: (f64, f64)) -> Option<f64> {
    let d = less(&s.at(part.1)?, &s.at(part.0)?);
    Some(middle(geom_core::interval::dot(&d, &heading.axis)))
}

/// **How far apart two points that stand for one point of the section can
/// lie**, each within `eps` of both surfaces, which cross at no less than
/// the angle of `sine`.
///
/// Within ε of two planes at the angle `θ` is a rhombus about their line,
/// its half diagonals `ε / sin(θ/2)` and `ε / cos(θ/2)`: two of its points
/// are at most `2 ε / sin(θ/2)` apart, no more than `4 ε / sin θ`, since
/// `sin θ ≤ 2 sin(θ/2)`, and the same holds of `cos(θ/2)`.
fn tube_width(eps: f64, sine: f64) -> f64 {
    high(point(4.0) * point(eps) / point(sine))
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
/// box, and at most `slack`, how far apart two points of the tube
/// that stand for one can be at all. One that leads the start by up to
/// `2 ε` is that much farther. The carrier's lead over its start there is
/// read over every direction of the section in the box ([`Heading`]).
/// The boxes from the first on that touch the start are the carrier
/// leaving it: the section is a graph in each, over which the carrier
/// stands ahead of its start however far it goes, and the first box off
/// the start ends them. A chain that starts in a node's box does not pass its start, since the
/// tube holds no node but at an end.
pub(crate) fn passes_start(along: Run<'_>, (eps, slack): (f64, f64), halvings: usize) -> Closing {
    let Run {
        spans, stretches, ..
    } = along;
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
    let against = along.against(&mut work);
    let mut left = false;
    let mut said = Closing::Once;
    for (k, stretch) in stretches.iter().enumerate() {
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
        let wide = tube_width(eps, sine);
        // `min` takes the slack where no angle reads. The lead is past ε
        // before the reach ends.
        let reach = high(point(wide.min(slack)) + point(2.0) * point(eps));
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
        while let Some((s, part)) = open.pop() {
            let Some(points) = s.points(part) else {
                return Closing::Unread;
            };
            if !near(&points, reach) {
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

/// The walk of [`backs_up`] over the parts of its run.
struct Walk<'a> {
    run: Run<'a>,
    against: bool,
    enough: f64,
    work: Work,
}

impl Walk<'_> {
    /// Sets the budget aside for one of `halvings`, and returns it.
    fn lend(&mut self, halvings: usize) -> Work {
        core::mem::replace(&mut self.work, Work::new(halvings))
    }

    /// `behind` after `part` of the span `s` in stretch `k`, read along
    /// `fixed` in a node's box; `None` where a row does not read.
    fn over(
        &mut self,
        behind: Behind,
        s: &Channels<3>,
        (k, fixed): (usize, Option<Heading>),
        part: (f64, f64),
    ) -> Option<Behind> {
        let heading = fixed.or_else(|| self.run.heading(k, part));
        let Some(heading) = heading else {
            let halves = halved(part, &mut self.work)?;
            return self.over_halves(behind, s, k, halves);
        };
        let heading = if self.against {
            heading.turned()
        } else {
            heading
        };
        let points = s.points(part)?;
        let (first, last) = (points.first()?, points.last()?);
        let ahead = |from: &[Interval; 3], to: &[Interval; 3]| heading.moves(&less(to, from));
        // The fall from a point here to a later one, and from the part's
        // start, and to its last point.
        let (mut fall, mut from_start, mut to_last) = (0.0f64, 0.0f64, 0.0f64);
        for (i, p) in points.iter().enumerate() {
            for q in &points[i + 1..] {
                fall = fall.max(-ahead(p, q).0);
            }
            from_start = from_start.max(-ahead(first, p).0);
            to_last = to_last.max(-ahead(p, last).0);
        }
        let (net, at_most) = ahead(first, last);
        let start = high(point(behind.now) - point(net));
        let whole = Behind {
            now: start.max(to_last),
            most: behind
                .most
                .max(fall)
                .max(high(point(behind.now) + point(from_start))),
            // The mouth's directions prove nothing of the section in a
            // node's box, so no fall there is sure.
            sure: match fixed {
                None => low(point(behind.sure) - point(at_most)).max(0.0),
                Some(_) => 0.0,
            },
        };
        // Fine enough; or nothing falls here; or the carrier surely falls by
        // more than is asked, which no halving takes back.
        if whole.most <= self.enough || fall <= 0.0 || whole.sure > self.enough {
            return Some(whole);
        }
        match halved(part, &mut self.work) {
            Some([a, b]) if fixed.is_some() => {
                let behind = self.over(behind, s, (k, fixed), a)?;
                self.over(behind, s, (k, fixed), b)
            }
            Some(halves) => self.over_halves(behind, s, k, halves),
            None => Some(whole),
        }
    }

    /// [`Self::over`] each of two halves of a part in turn, up to where a
    /// fall is sure.
    fn over_halves(
        &mut self,
        behind: Behind,
        s: &Channels<3>,
        k: usize,
        [a, b]: [(f64, f64); 2],
    ) -> Option<Behind> {
        let behind = self.over(behind, s, (k, None), a)?;
        if behind.sure > self.enough {
            return Some(behind);
        }
        self.over(behind, s, (k, None), b)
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

    /// How far a carrier through `net` backs up where the normals' cross
    /// product is `(1, turn, 0)` throughout, asked of `enough`.
    fn read(net: &[[f64; 3]], turn: Interval, enough: f64) -> f64 {
        let normals = [
            [point(0.0), point(0.0), point(1.0)],
            [turn, point(-1.0), point(0.0)],
        ];
        let stretch = Stretch {
            params: (0.0, (net.len() - 1) as f64),
            normals: Some(normals),
        };
        let run = Run {
            spans: &through(net),
            stretches: &[stretch],
            beside: &|_, _| Some(normals),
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
    /// the node is, though its section turns in the box. Red under a
    /// node's box read along the mouth's direction alone.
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
                    normals: Some(normals),
                },
                Stretch {
                    params: (1.0, (net.len() - 1) as f64),
                    normals: None,
                },
            ];
            let run = Run {
                spans: &through(&net),
                stretches: &stretches,
                beside: &|_, _| Some(normals),
            };
            matches!(backs_up(run, eps, 1 << 10), Fall::Within(by) if by <= eps)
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
                    normals: Some(normals(k)),
                })
                .collect();
            let run = Run {
                spans: &through(&net),
                stretches: &stretches,
                beside: &|k, _| Some(normals(k)),
            };
            passes_start(run, (eps, 1.0), 1 << 10)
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
