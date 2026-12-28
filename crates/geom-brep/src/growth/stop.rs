//! **Where a ball's growth stops**: a critical point of the locus the
//! centres grow over, enclosed, and the path in that locus which joins it
//! to a centre the growth reached. Why that refutes every larger ball is
//! the [`super`] page's.

use geom_core::interval::certification::Certification;
use geom_core::interval::middle_of;
use geom_core::{Interval, Vec3, bracket_mid};

use super::support::Support;
use super::tube::{Layer, Spot, carry, jets};
use super::{Ceiling, GrowthEnd, Run, V3, Work, greatest, least, lift, middle, point_at, within};
use crate::krawczyk;

/// How many pieces a path is first cut in, and how often one is halved.
// work-bound: unspendable — every piece is read, and where the later cuts fall turns on how many
const PIECES: usize = 8;
// work-bound: cap — the critical point is not shown to be joined to the growth, so no stop is told by it
const HALVINGS: u32 = 10;
/// How far across the segment a piece of the path is first looked for, as a
/// share of the piece's own length and of the whole segment's, and how often
/// that is doubled.
const ACROSS: (f64, f64) = (0.02, 1e-9);
// work-bound: construction — the piece of the path is halved and looked for again, up to `HALVINGS`
const DOUBLINGS: u32 = 14;
/// The first cube about a proposed critical point tried for an enclosure of
/// it, as a share of the size; each next one is [`LARGER`] times it.
const FIRST_CUBE: f64 = 1.0 / (1u64 << 46) as f64;
const LARGER: f64 = 4.0;
// work-bound: cap — the critical point is not enclosed, so no stop is told by it
const CUBES: u32 = 24;
/// How many of Newton's steps a proposal takes, and the step, as a share of
/// the size, at which it has settled.
// work-bound: construction — the point reached is the one tried for an enclosure
const PROPOSING: u32 = 30;
const SETTLED: f64 = 1e-14;
/// How far over its critical point's size a path is let rise, as a share of
/// it, before it is let rise as far as the growth is asked to go. Most fall
/// away from there, and cut short enough are shown to.
const RISES: [f64; 2] = [1e-6, 1e-3];
/// The shares of a cell's stretch at which a path may be joined to it.
const JOINTS: [f64; 3] = [0.25, 0.5, 0.75];

/// An enclosed critical point.
#[derive(Clone, Copy, Debug)]
pub(super) struct Critical {
    kind: GrowthEnd,
    x: V3,
    rho: Interval,
}

/// **What a path to a critical point is laid against**: the last layer that
/// the growth passed, and every place that it took an open edge's two ends
/// on the way there.
pub(super) struct Reached<'a> {
    pub(super) layer: &'a Layer,
    pub(super) trail: &'a [V3],
}

/// **The least size that a critical point beside `at` refutes**, `at` being
/// where a layer over `reached` failed; `None` where none is proved at a
/// size the ball asked for reaches.
pub(super) fn beside(
    run: &Run,
    reached: &Reached,
    at: Vec3<f64>,
    work: &mut Work,
) -> Option<(Critical, Ceiling)> {
    let near = reached
        .layer
        .cells
        .iter()
        .map(|c| middle(c.over(&run.pair, Interval::zero(), Interval::zero())))
        .min_by(|a, b| (*a - at).norm().total_cmp(&(*b - at).norm()))?;
    let found = [at, near]
        .into_iter()
        .filter_map(|x| pinch(run, x))
        .chain((0..2).filter_map(|i| on_the_axis(run, i, at)));
    let mut found: Vec<Critical> = found
        .filter(|c| greatest(c.rho) <= run.furthest())
        .collect();
    found.sort_by(|a, b| greatest(a.rho).total_cmp(&greatest(b.rho)));
    found
        .into_iter()
        .find_map(|c| Some((c, refuted(run, reached, &c, work)?)))
}

/// The ceiling that `critical` is to the growth past `reached`.
pub(super) fn refuted(
    run: &Run,
    reached: &Reached,
    critical: &Critical,
    work: &mut Work,
) -> Option<Ceiling> {
    Some(Ceiling {
        kind: critical.kind,
        limit: joined(run, reached, critical, work)?,
        at: point_at(middle(critical.x)),
    })
}

/// The unit directions square to `m`.
fn square_to(m: Vec3<f64>) -> [Vec3<f64>; 2] {
    let least = [m.x.abs(), m.y.abs(), m.z.abs()];
    let e = if least[0] <= least[1] && least[0] <= least[2] {
        Vec3::new(1.0, 0.0, 0.0)
    } else if least[1] <= least[2] {
        Vec3::new(0.0, 1.0, 0.0)
    } else {
        Vec3::new(0.0, 0.0, 1.0)
    };
    let u = m.cross(e).normalize();
    [u, m.cross(u)]
}

/// **A centre at which the two contacts are opposite each other**:
/// `φ₁ = φ₂ = ρ` and `∇φ₁ × ∇φ₂ = 0`, whose two components square to
/// `∇φ₁` are the ones read, found from `x` by Newton's step and enclosed
/// by Krawczyk's.
///
/// Where the two contacts are one the slopes are parallel too, but no such
/// point is found: it stays one as the ball grows along the common normal,
/// so none stands alone.
fn pinch(run: &Run, x: Vec3<f64>) -> Option<Critical> {
    let pair = &run.pair;
    let start = jets(pair, lift(x));
    let e = square_to(middle(start[0].m)).map(lift);
    let system = |x: V3, rho: Interval| -> ([Interval; 4], [[Interval; 4]; 4]) {
        let [a, b] = jets(pair, x);
        let t = a.m.cross(b.m);
        let value = [
            pair[0].value(x) - rho,
            pair[1].value(x) - rho,
            t.dot(e[0]),
            t.dot(e[1]),
        ];
        let axes = [
            Vec3::new(Interval::one(), Interval::zero(), Interval::zero()),
            Vec3::new(Interval::zero(), Interval::one(), Interval::zero()),
            Vec3::new(Interval::zero(), Interval::zero(), Interval::one()),
        ];
        let turned = axes.map(|v| a.turned(v).cross(b.m) + a.m.cross(b.turned(v)));
        let column = |i: usize| {
            [
                a.m.dot(axes[i]),
                b.m.dot(axes[i]),
                turned[i].dot(e[0]),
                turned[i].dot(e[1]),
            ]
        };
        let (c0, c1, c2) = (column(0), column(1), column(2));
        let slope = core::array::from_fn(|r| {
            let last = if r < 2 {
                -Interval::one()
            } else {
                Interval::zero()
            };
            [c0[r], c1[r], c2[r], last]
        });
        (value, slope)
    };
    let mut z = [x.x, x.y, x.z, middle_of(pair[0].value(lift(x)))];
    let at = |z: &[f64; 4]| (lift(Vec3::new(z[0], z[1], z[2])), Interval::point(z[3]));
    for _ in 0..PROPOSING {
        let (p, rho) = at(&z);
        let (value, slope) = system(p, rho);
        let inverse = krawczyk::inverse(krawczyk::midpoints(&slope))?;
        let mut size: f64 = 0.0;
        for (r, row) in inverse.iter().enumerate() {
            let step: f64 = (0..4).map(|k| row[k] * middle_of(value[k])).sum();
            z[r] -= step;
            size = size.max(step.abs());
        }
        if !size.is_finite() {
            return None;
        }
        if size < SETTLED * run.scale(greatest(run.size)) {
            break;
        }
    }
    // Enclose: a cube about the proposal that its own image lies inside.
    let scale = z
        .iter()
        .fold(run.scale(greatest(run.size)), |m, c| m.max(c.abs()));
    let mut r = FIRST_CUBE * scale;
    for _ in 0..CUBES {
        let (p, rho) = at(&z);
        let (value, slope) = system(p, rho);
        let inverse = krawczyk::inverse(krawczyk::midpoints(&slope))?;
        let room = Interval::from_bounds(-r, r);
        let wide = Vec3::new(p.x + room, p.y + room, p.z + room);
        let (_, over) = system(wide, rho + room);
        let none = [Interval::zero(); 4];
        let image = krawczyk::step(&inverse, none, value, &over, [room; 4]);
        if image.iter().all(|i| within(*i, r)) {
            let x = Vec3::new(p.x + image[0], p.y + image[1], p.z + image[2]);
            let rho = rho + image[3];
            let m = jets(pair, x);
            let d = m[0].m.dot(m[1].m);
            // The two components read were square to the slope at `x`'s
            // seed, so the third is held to be clear of them here.
            let clear = least(m[0].m.dot(e[0].cross(e[1])).sqr()) > 0.0;
            let opposite = greatest(d) < 0.0;
            return (opposite && clear && least(rho) > 0.0).then_some(Critical {
                kind: GrowthEnd::BallDoesNotFit,
                x,
                rho,
            });
        }
        r *= LARGER;
    }
    None
}

/// **A centre on the axis of support `i`**, where the support's offset is
/// singular, resting on the other too: one equation in the place along the
/// axis.
fn on_the_axis(run: &Run, i: usize, near: Vec3<f64>) -> Option<Critical> {
    let (me, other): (&Support, &Support) = (&run.pair[i], &run.pair[1 - i]);
    let (origin, axis) = me.axis()?;
    let at = |a: Interval| origin + axis * a;
    let miss = |a: Interval| me.on_the_axis(a).0 - other.value(at(a));
    let slope = |a: Interval| me.on_the_axis(a).1 - other.slopes(at(a)).dot(axis);
    let mut a = middle_of((lift(near) - origin).dot(axis));
    for _ in 0..PROPOSING {
        let step = middle_of(miss(Interval::point(a))) / middle_of(slope(Interval::point(a)));
        if !step.is_finite() {
            return None;
        }
        a -= step;
        if step.abs() < SETTLED * run.scale(greatest(run.size)) {
            break;
        }
    }
    let mut r = FIRST_CUBE * run.scale(greatest(run.size)).max(a.abs());
    for _ in 0..CUBES {
        let whole = Interval::point(a) + Interval::from_bounds(-r, r);
        let step = miss(Interval::point(a)) / slope(whole);
        if within(step, r) {
            let a = Interval::point(a) - step;
            let rho = me.on_the_axis(a).0;
            return (least(rho) > 0.0).then_some(Critical {
                kind: GrowthEnd::Headroom { support: i },
                x: at(a),
                rho,
            });
        }
        r *= LARGER;
    }
    None
}

/// **A path in the locus of equal distances from the critical point to a
/// centre on the edge's own stretch of the layer reached**, clear of the
/// growth's own lines from an open edge's two ends at every size that it
/// takes: the largest size on it, which is over nothing and at most the size
/// asked for by the band's escalation half-width.
///
/// The path is laid over the straight segment from the one to the other:
/// at each point of the segment the locus is crossed once along a fixed
/// direction, as the difference of the distances rises along it from below
/// zero to above. It holds the critical point, since the difference is zero
/// there and the segment starts at it.
fn joined(run: &Run, reached: &Reached, critical: &Critical, work: &mut Work) -> Option<f64> {
    let pair = &run.pair;
    let from = middle(critical.x);
    let layer = reached.layer;
    // The nearest centre certainly between the edge's ends.
    let joints = layer
        .cells
        .iter()
        .zip(&layer.spans)
        .filter_map(|(cell, span)| Some((cell, span.inner()?)))
        .flat_map(|(cell, (a, b))| {
            JOINTS.map(|share| {
                let s = Interval::point(a + share * (b - a));
                let x = middle(cell.over(pair, s, Interval::zero()));
                (cell, (a, b), x)
            })
        });
    let (cell, (first, last), to) =
        joints.min_by(|a, b| (a.2 - from).norm().total_cmp(&(b.2 - from).norm()))?;
    let laid = Laid::over(run, critical, to)?;
    // The path's own end, on the edge's stretch of the cell it is joined to.
    // `to` is only a proposal, taken today from that very cell; one taken
    // another way is held to the same here.
    let (x, rho) = laid.piece((1.0, 1.0))?;
    let station = cell.carries(x, rho)?;
    if least(station) <= first || greatest(station) >= last {
        return None;
    }
    let limit = run.furthest();
    let caps = RISES.map(|share| (greatest(critical.rho) * (1.0 + share)).min(limit));
    let pieces = caps
        .into_iter()
        .chain([limit])
        .find_map(|cap| laid.cut(work, |_, rho| least(rho) > 0.0 && greatest(rho) <= cap))?;
    let most = pieces
        .iter()
        .fold(greatest(critical.rho), |most, (_, rho)| {
            most.max(greatest(*rho))
        });
    let Some(end) = &layer.top.end else {
        return Some(most);
    };
    // The ends' lines below the layer's top are the trail, and above it they
    // are carried on.
    let mut lines = reached.trail.to_vec();
    let top = greatest(layer.radii);
    for x in [&layer.top.start, end] {
        let (all, _) = carry(pair, x.clone(), run.turn, (top, most), work)?;
        lines.extend(all.iter().map(Spot::place));
    }
    laid.cut(work, |x, rho| {
        greatest(rho) <= most && lines.iter().all(|line| !meet(x, *line))
    })?;
    Some(most)
}

/// A path in the locus of equal distances, laid over the segment from a
/// critical point to a centre.
struct Laid<'a> {
    run: &'a Run,
    from: V3,
    to: V3,
    length: f64,
    /// The direction the locus is crossed along.
    up: V3,
}

impl<'a> Laid<'a> {
    fn over(run: &'a Run, critical: &Critical, to: Vec3<f64>) -> Option<Self> {
        let from = middle(critical.x);
        let (t, length) = (to - from).direction_and_length();
        let seed = lift((from + to) * 0.5);
        let up = middle(run.pair[0].slopes(seed) - run.pair[1].slopes(seed));
        let up = (up - t * up.dot(t)).normalize();
        up.x.is_finite().then_some(Self {
            run,
            from: critical.x,
            to: lift(to),
            length,
            up: lift(up),
        })
    }

    /// The path over the shares `(a, b)` of the segment, and its sizes.
    fn piece(&self, (a, b): (f64, f64)) -> Option<(V3, Interval)> {
        let [one, other] = &self.run.pair;
        let on = |share: Interval| self.from + (self.to - self.from) * share;
        let (all, centre) = (
            on(Interval::from_bounds(a, b)),
            on(Interval::point(bracket_mid((a, b)))),
        );
        let gap = |x: V3| one.value(x) - other.value(x);
        let mut high = ACROSS.0 * self.length * (b - a) + ACROSS.1 * self.length;
        for _ in 0..DOUBLINGS {
            let x = all + self.up * Interval::from_bounds(-high, high);
            let slope = one.slopes(x) - other.slopes(x);
            let rising = slope.dot(self.up);
            if least(rising) <= 0.0 {
                return None;
            }
            // The difference over the piece from its middle by its slope,
            // which holds across a support's axis as elsewhere.
            let base = gap(centre) + slope.dot(all - centre);
            let far = Interval::point(high);
            let (below, above) = (base - rising * far, base + rising * far);
            let direct = [-far, far].map(|y| gap(all + self.up * y));
            if greatest(below).min(greatest(direct[0])) < 0.0
                && least(above).max(least(direct[1])) > 0.0
            {
                // Both distances are the size on the path, so half of their
                // sum is, whose slope is nothing at the critical point.
                let sum = one.value(centre)
                    + other.value(centre)
                    + (one.slopes(x) + other.slopes(x)).dot(x - centre);
                let rho = sum * Interval::point(0.5);
                return Some((x, rho.meet_sound(one.value(x))));
            }
            high *= 2.0;
        }
        None
    }

    /// The whole path in pieces that are each `good`, halved until they are;
    /// `None` where one cannot be shown to be.
    fn cut(
        &self,
        work: &mut Work,
        good: impl Fn(V3, Interval) -> bool,
    ) -> Option<Vec<(V3, Interval)>> {
        let share = |i: usize| i as f64 / PIECES as f64;
        let mut left: Vec<((f64, f64), u32)> =
            (0..PIECES).map(|i| ((share(i), share(i + 1)), 0)).collect();
        let mut path = Vec::new();
        while let Some(((a, b), halved)) = left.pop() {
            if !work.spend() {
                return None;
            }
            if let Some((x, rho)) = self.piece((a, b)).filter(|(x, rho)| good(*x, *rho)) {
                path.push((x, rho));
            } else if halved < HALVINGS {
                let mid = 0.5 * (a + b);
                left.push(((mid, b), halved + 1));
                left.push(((a, mid), halved + 1));
            } else {
                return None;
            }
        }
        Some(path)
    }
}

/// Whether two boxes may share a point.
fn meet(a: V3, b: V3) -> bool {
    let d = a - b;
    [d.x, d.y, d.z]
        .iter()
        .all(|c| !(least(*c) > 0.0 || greatest(*c) < 0.0))
}
