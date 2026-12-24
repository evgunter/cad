//! **Where a ball's growth stops**: a critical point of the locus the
//! centres grow over, enclosed, and the path in that locus which joins it
//! to a centre the growth reached.

use geom_core::interval::certification::Certification;
use geom_core::interval::middle_of;
use geom_core::{Interval, Vec3, bracket_mid};

use super::support::Support;
use super::tube::{Layer, Spot, carry, jets};
use super::{Run, Stop, StopKind, V3, Work, greatest, least, lift, middle, point_at, within};

/// How many pieces a path is first cut in, and how often one is halved.
const PIECES: usize = 8;
const HALVINGS: u32 = 10;
/// The first cube about a proposed critical point tried for an enclosure of
/// it, as a share of the size.
const FIRST_CUBE: f64 = 1.0 / (1u64 << 46) as f64;

/// An enclosed critical point.
struct Critical {
    kind: StopKind,
    x: V3,
    rho: Interval,
}

/// **The stop beside `at`, where a layer over `under` failed**, or `None`
/// where none is proved at a size the ball asked for reaches.
pub(super) fn beside(run: &Run, under: &Layer, at: Vec3<f64>, work: &mut Work) -> Option<Stop> {
    let near = under
        .cells
        .iter()
        .map(|c| middle(c.over(&run.pair, Interval::zero(), Interval::zero())))
        .min_by(|a, b| (*a - at).norm().total_cmp(&(*b - at).norm()))?;
    let found = [at, near]
        .into_iter()
        .filter_map(|x| pinch(run, x))
        .chain((0..2).filter_map(|i| on_the_axis(run, i, at)));
    let mut found: Vec<Critical> = found
        .filter(|c| greatest(c.rho) <= greatest(run.size) + run.band.escalate())
        .collect();
    found.sort_by(|a, b| greatest(a.rho).total_cmp(&greatest(b.rho)));
    found.into_iter().find_map(|c| {
        let most = joined(run, under, &c, work)?;
        Some(Stop {
            kind: c.kind,
            // Refuted at the size asked for where the path stays under
            // it, and otherwise only from the path's own largest on.
            size: if most <= least(run.size) {
                c.rho
            } else {
                Interval::hull(c.rho, Interval::point(most))
            },
            at: point_at(middle(c.x)),
        })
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

/// **A centre at which the two contacts are opposite each other, or one**:
/// `φ₁ = φ₂ = ρ` and `∇φ₁ × ∇φ₂ = 0`, whose two components square to
/// `∇φ₁` are the ones read, found from `x` by Newton's step and enclosed
/// by Krawczyk's.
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
    for _ in 0..30 {
        let (p, rho) = at(&z);
        let (value, slope) = system(p, rho);
        let inverse = crate::krawczyk::inverse(slope.map(|r| r.map(middle_of)))?;
        let mut size: f64 = 0.0;
        for (r, row) in inverse.iter().enumerate() {
            let step: f64 = (0..4).map(|k| row[k] * middle_of(value[k])).sum();
            z[r] -= step;
            size = size.max(step.abs());
        }
        if !size.is_finite() {
            return None;
        }
        if size < 1e-14 * greatest(run.size) {
            break;
        }
    }
    // Enclose: a cube about the proposal that its own image lies inside.
    let scale = z.iter().fold(greatest(run.size), |m, c| m.max(c.abs()));
    let mut r = FIRST_CUBE * scale;
    for _ in 0..24 {
        let (p, rho) = at(&z);
        let (value, slope) = system(p, rho);
        let inverse = crate::krawczyk::inverse(slope.map(|row| row.map(middle_of)))?;
        let room = Interval::from_bounds(-r, r);
        let wide = Vec3::new(p.x + room, p.y + room, p.z + room);
        let (_, over) = system(wide, rho + room);
        let image: [Interval; 4] = core::array::from_fn(|i| {
            (0..4).fold(Interval::zero(), |sum, col| {
                let mut left = Interval::point(if i == col { 1.0 } else { 0.0 });
                for k in 0..4 {
                    left = left - Interval::point(inverse[i][k]) * over[k][col];
                }
                sum + left * room - Interval::point(inverse[i][col]) * value[col]
            })
        });
        if image.iter().all(|i| within(*i, r)) {
            let x = Vec3::new(p.x + image[0], p.y + image[1], p.z + image[2]);
            let rho = rho + image[3];
            let m = jets(pair, x);
            let d = m[0].m.dot(m[1].m);
            // The two components read were square to the slope at `x`'s
            // seed, so the third is held to be clear of them here.
            let clear = least(m[0].m.dot(e[0].cross(e[1])).sqr()) > 0.0;
            let kind = if greatest(d) < 0.0 {
                StopKind::Pinched
            } else if least(d) > 0.0 {
                StopKind::ContactsMeet
            } else {
                return None;
            };
            return (clear && least(rho) > 0.0).then_some(Critical { kind, x, rho });
        }
        r *= 4.0;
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
    for _ in 0..30 {
        let step = middle_of(miss(Interval::point(a))) / middle_of(slope(Interval::point(a)));
        if !step.is_finite() {
            return None;
        }
        a -= step;
        if step.abs() < 1e-14 * greatest(run.size) {
            break;
        }
    }
    let mut r = FIRST_CUBE * greatest(run.size).max(a.abs());
    for _ in 0..24 {
        let whole = Interval::point(a) + Interval::from_bounds(-r, r);
        let step = miss(Interval::point(a)) / slope(whole);
        if within(step, r) {
            let a = Interval::point(a) - step;
            let rho = me.on_the_axis(a).0;
            return (least(rho) > 0.0).then_some(Critical {
                kind: StopKind::Headroom(i),
                x: at(a),
                rho,
            });
        }
        r *= 4.0;
    }
    None
}

/// **Whether a path in the locus of equal distances joins the critical
/// point to a centre of the layer the growth reached**, and for an open
/// edge without meeting the path of either end: the largest size on it,
/// which is over nothing and at most the size asked for by the band's
/// escalation half-width.
///
/// The path is laid over the straight segment from the one to the other:
/// at each point of the segment the locus is crossed once along a fixed
/// direction, as the difference of the distances rises along it from below
/// zero to above. It holds the critical point, since the difference is zero
/// there and the segment starts at it.
fn joined(run: &Run, under: &Layer, critical: &Critical, work: &mut Work) -> Option<f64> {
    let pair = &run.pair;
    let from = middle(critical.x);
    let mut near: Vec<usize> = (0..under.cells.len()).collect();
    near.sort_by(|a, b| {
        let far = |i: &usize| (under.cells[*i].c - from).norm();
        far(a).total_cmp(&far(b))
    });
    // An open edge's first and last cells run past its ends.
    let ends = &under.top.end;
    let inner = |i: usize| ends.is_none() || (i > 0 && i + 1 < under.cells.len());
    let Some(cell) = near
        .into_iter()
        .find(|i| inner(*i))
        .map(|i| &under.cells[i])
    else {
        return None;
    };
    let along = cell.c - from;
    let (t, length) = along.direction_and_length();
    let seed = from + along * 0.5;
    let up = middle(pair[0].slopes(lift(seed)) - pair[1].slopes(lift(seed)));
    let up = (up - t * up.dot(t)).normalize();
    if !up.x.is_finite() {
        return None;
    }
    let piece = |(a, b): (f64, f64)| -> Option<(V3, Interval)> {
        // The first piece starts from the enclosed critical point itself.
        let on = critical.x + (lift(cell.c) - critical.x) * Interval::from_bounds(a, b);
        let gap = |y: Interval| {
            let x = on + lift(up) * y;
            (x, pair[0].value(x) - pair[1].value(x))
        };
        let mut high = 0.02 * length * (b - a) + 1e-9 * length;
        for _ in 0..14 {
            let y = Interval::from_bounds(-high, high);
            let x = on + lift(up) * y;
            let rising = (pair[0].slopes(x) - pair[1].slopes(x)).dot(lift(up));
            if least(rising) <= 0.0 {
                return None;
            }
            // The difference over the piece from its middle by its slope,
            // which holds across a support's axis as elsewhere.
            let middle_on =
                critical.x + (lift(cell.c) - critical.x) * Interval::point(bracket_mid((a, b)));
            let slope = (pair[0].slopes(x) - pair[1].slopes(x)).dot(on - middle_on);
            let base = pair[0].value(middle_on) - pair[1].value(middle_on) + slope;
            let (below, above) = (
                base - rising * Interval::point(high),
                base + rising * Interval::point(high),
            );
            let direct = (gap(Interval::point(-high)).1, gap(Interval::point(high)).1);
            if greatest(below).min(greatest(direct.0)) < 0.0
                && least(above).max(least(direct.1)) > 0.0
            {
                return Some((x, pair[0].value(x)));
            }
            high *= 2.0;
        }
        None
    };
    let mut left: Vec<((f64, f64), u32)> = (0..PIECES)
        .rev()
        .map(|i| {
            let at = |i: usize| i as f64 / PIECES as f64;
            ((at(i), at(i + 1)), 0)
        })
        .collect();
    let mut path = Vec::new();
    let limit = greatest(run.size) + run.band.escalate();
    let mut most = greatest(critical.rho);
    while let Some(((a, b), halved)) = left.pop() {
        if !work.spend() {
            return None;
        }
        let good = piece((a, b)).filter(|(_, rho)| least(*rho) > 0.0 && greatest(*rho) <= limit);
        match good {
            Some((x, rho)) => {
                most = most.max(greatest(rho));
                path.push(x);
            }
            None if halved < HALVINGS => {
                let mid = 0.5 * (a + b);
                left.push(((mid, b), halved + 1));
                left.push(((a, mid), halved + 1));
            }
            None => return None,
        }
    }
    // The path's own end, on the cell it is joined to.
    let Some((x, rho)) = piece((1.0, 1.0)) else {
        return None;
    };
    if !cell.carries(x, rho) {
        return None;
    }
    let Some(end) = ends else {
        return Some(most);
    };
    // Within the layer the ends' paths are in its first and last cells,
    // and above it they are carried on.
    let mut beside: Vec<V3> = [under.cells.first(), under.cells.last()]
        .into_iter()
        .flatten()
        .map(|c| c.over(pair, c.stations(), c.radii()))
        .collect();
    let top = greatest(Interval::point(cell.rho) + cell.radii());
    for x in [&under.top.start, end] {
        let (all, _) = carry(pair, x.clone(), run.turn, (top, most), work)?;
        beside.extend(all.iter().map(Spot::place));
    }
    let clear = beside.iter().all(|e| path.iter().all(|p| !meet(*p, *e)));
    clear.then_some(most)
}

/// Whether two boxes may share a point.
fn meet(a: V3, b: V3) -> bool {
    let d = a - b;
    [d.x, d.y, d.z]
        .iter()
        .all(|c| !(least(*c) > 0.0 || greatest(*c) < 0.0))
}
