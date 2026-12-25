//! A randomized hunt over [`super::stand_clear`], from the review of PR
//! 11047: two solids near each other, at `f64` and over a box, with a
//! distance of the two faces that shares no code with the census as the
//! judge. `CAD_RSC_N` is the number of poses, `CAD_RSC_SEED` the seed.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stderr)]

use super::*;
use crate::test_support_fixtures::{
    FaceGeometry, describe_as_intersections, holed_block, prism_ops,
};
use geom_core::k_stats::{MarkItem, Recorded};
use geom_core::{Interval, ParamSymbol, Sym, SymBudget};
use std::collections::BTreeMap;

const EPS: f64 = 1e-9;

fn band() -> Band {
    Band::new(EPS, 10.0 * EPS).unwrap()
}

/// splitmix64.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn within(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.unit()
    }
    fn pick(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

/// Lengths in ε a reading may turn at.
const AT: [f64; 14] = [
    0.0, 0.5, 1.0, 1.5, 5.0, 9.0, 10.0, 11.0, 12.5, 20.0, 24.5, 30.0, 60.0, 1000.0,
];

#[derive(Clone, Debug)]
struct Pose {
    lower: usize,
    upper: Vec<(f64, f64)>,
    /// The upper solid's face near the plane of the lower's top is its top.
    aligned: bool,
    /// Height in ε at the origin and its slopes in ε per metre.
    height: [f64; 3],
    /// How far the height slides, in ε, over a box.
    slide: (f64, f64),
    /// The slide is across, along `x`, and not of the height.
    across: bool,
}

const LOWERS: [&[(f64, f64)]; 4] = [
    &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
    &[(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)],
    &[(0.0, 0.0), (1.0, 0.0), (1.0, 0.4), (0.4, 0.4), (0.4, 1.0), (0.0, 1.0)],
    &[
        (0.0, 0.0),
        (1.0, 0.0),
        (1.0, 1.0),
        (0.7, 1.0),
        (0.7, 0.3),
        (0.3, 0.3),
        (0.3, 1.0),
        (0.0, 1.0),
    ],
];

fn pose(r: &mut Rng) -> Pose {
    let lower = r.pick(5);
    let off = |r: &mut Rng| if std::env::var("CAD_RSC_OFF").is_ok() { r.within(-0.37, 0.37) } else { 0.0 };
    let near = |r: &mut Rng| {
        let k = (AT[r.pick(AT.len())] + off(r)) * if r.pick(3) == 0 { -1.0 } else { 1.0 };
        k * EPS + if r.pick(3) == 0 { 0.1 * r.unit() } else { 0.0 }
    };
    let n = near(r);
    let m = near(r);
    let (w, h) = (r.within(0.05, 0.35), r.within(0.05, 0.35));
    let upper = match (lower, r.pick(4)) {
        // Beside a side, along its rim.
        (0 | 2 | 3, 0) => {
            let y = r.within(-0.3, 0.9);
            vec![(1.0 + n, y), (1.0 + n + w, y), (1.0 + n + w, y + h), (1.0 + n, y + h)]
        }
        // Beside the diagonal, corner on.
        (1, 0 | 1) => {
            let x = r.within(0.1, 0.9);
            let y = 1.0 - x + n * core::f64::consts::SQRT_2;
            vec![(x, y), (x + w, y), (x + w, y + h), (x, y + h)]
        }
        // In the notches.
        (2, 1) => vec![
            (0.4 + n, 0.4 + m),
            (0.4 + n + w, 0.4 + m),
            (0.4 + n + w, 0.4 + m + h),
            (0.4 + n, 0.4 + m + h),
        ],
        (3, 1) => vec![(0.3 + n, 0.5), (0.7 - m, 0.5), (0.7 - m, 0.5 + h), (0.3 + n, 0.5 + h)],
        // In the hole.
        (4, 0 | 1) => vec![(1.5 + n, 0.5 + m), (2.4, 0.6), (2.5 - n, 1.5 - m), (1.6, 1.4)],
        // Anywhere, a polygon about a point.
        _ => {
            let c = (r.within(-0.2, 1.2), r.within(-0.2, 1.2));
            let sides = 3 + r.pick(4);
            let (rad, at) = (r.within(0.05, 0.9), r.within(0.0, 6.28));
            (0..sides)
                .map(|i| {
                    let a = at + core::f64::consts::TAU * i as f64 / sides as f64;
                    (c.0 + rad * a.cos(), c.1 + rad * a.sin())
                })
                .collect()
        }
    };
    let signed = |r: &mut Rng| (AT[r.pick(13)] + off(r)) * if r.pick(2) == 0 { -1.0 } else { 1.0 };
    let height = match r.pick(3) {
        0 => [signed(r), 0.0, 0.0],
        1 => [signed(r), signed(r), 0.0],
        _ => [signed(r), signed(r), signed(r)],
    };
    let wide = AT[1 + r.pick(12)];
    let across = r.pick(2) == 0;
    let wide = if across && r.pick(2) == 0 { 5e7 } else { wide };
    Pose {
        across,
        lower,
        upper,
        aligned: r.pick(2) == 0,
        height,
        slide: (-wide * r.unit(), wide * r.unit()),
    }
}

fn build<T: crate::props::AtRestPolicy>(p: &Pose, slid: T) -> Body<T> {
    let tol = Tol::witness();
    let at = T::from_f64;
    let (mut body, top) = if p.lower == 4 {
        (holed_block::<T>(4.0, &[2.0], tol), 2.0)
    } else {
        let mut body = Body::<T>::new();
        prism_ops(
            &mut body,
            LOWERS[p.lower],
            (0.0, 1.0),
            |x, y, z| Point3::new(at(x), at(y), at(z)),
            FaceGeometry::Certified,
            tol,
        );
        (body, 1.0)
    };
    let [h, hx, hy] = p.height;
    let (slid, dx) = if p.across { (T::zero(), slid) } else { (slid, T::zero()) };
    let near = if p.aligned { 1.0 } else { 0.0 };
    let far = if p.aligned { top - 0.7 } else { top + 1.0 };
    prism_ops(
        &mut body,
        &p.upper,
        (0.0, 1.0),
        |x, y, z| {
            let foot = at(top) + at((h + hx * x + hy * y) * EPS) + slid;
            Point3::new(at(x) + dx, at(y), if z == near { foot } else { at(far) })
        },
        FaceGeometry::Certified,
        tol,
    );
    describe_as_intersections(&mut body, tol);
    body
}

type P = [f64; 3];
fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: P, b: P) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn along(a: P, d: P, t: f64) -> P {
    [a[0] + d[0] * t, a[1] + d[1] * t, a[2] + d[2] * t]
}
fn norm(a: P) -> f64 {
    dot(a, a).sqrt()
}
fn point_segment(p: P, (a, b): (P, P)) -> f64 {
    let d = sub(b, a);
    let t = (dot(sub(p, a), d) / dot(d, d)).clamp(0.0, 1.0);
    norm(sub(p, along(a, d, t)))
}
/// Two segments: where neither's end is nearest, the lines' own distance.
fn segments(s: (P, P), t: (P, P)) -> f64 {
    let ends = [point_segment(s.0, t), point_segment(s.1, t), point_segment(t.0, s), point_segment(t.1, s)];
    let least = ends.into_iter().fold(f64::INFINITY, f64::min);
    let (d, e, w) = (sub(s.1, s.0), sub(t.1, t.0), sub(s.0, t.0));
    let (a, b, c, f, g) = (dot(d, d), dot(d, e), dot(e, e), dot(d, w), dot(e, w));
    let det = a * c - b * b;
    if det <= 1e-12 * a * c {
        return least;
    }
    let (u, v) = ((b * g - c * f) / det, (a * g - b * f) / det);
    if (0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v) {
        least.min(norm(sub(along(s.0, d, u), along(t.0, e, v))))
    } else {
        least
    }
}
/// The loops of a face near level, and its Newell normal.
struct Poly(Vec<Vec<P>>);
impl Poly {
    fn sides(&self) -> impl Iterator<Item = (P, P)> + '_ {
        self.0
            .iter()
            .flat_map(|l| (0..l.len()).map(move |i| (l[i], l[(i + 1) % l.len()])))
    }
    fn plane(&self) -> (P, P) {
        let mut n = [0.0; 3];
        for (a, b) in self.sides().take(self.0[0].len()) {
            n[0] += (a[1] - b[1]) * (a[2] + b[2]);
            n[1] += (a[2] - b[2]) * (a[0] + b[0]);
            n[2] += (a[0] - b[0]) * (a[1] + b[1]);
        }
        let l = norm(n);
        (self.0[0][0], [n[0] / l, n[1] / l, n[2] / l])
    }
    /// Whether the foot of `p` lies inside, by crossings over the two
    /// axes the normal is least along.
    fn holds(&self, p: P) -> bool {
        let (_, n) = self.plane();
        let drop = (0..3).max_by(|&i, &j| n[i].abs().total_cmp(&n[j].abs())).unwrap();
        let (x, y) = ((drop + 1) % 3, (drop + 2) % 3);
        self.sides()
            .filter(|(a, b)| {
                (a[y] > p[y]) != (b[y] > p[y])
                    && p[x] < a[x] + (p[y] - a[y]) * (b[x] - a[x]) / (b[y] - a[y])
            })
            .count()
            % 2
            == 1
    }
}
/// The least distance of two faces.
fn apart_by(f: &Poly, g: &Poly) -> f64 {
    let mut least = f64::INFINITY;
    for s in f.sides() {
        for t in g.sides() {
            least = least.min(segments(s, t));
        }
    }
    for (x, y) in [(f, g), (g, f)] {
        let (o, n) = y.plane();
        for (a, b) in x.sides() {
            let (ha, hb) = (dot(sub(a, o), n), dot(sub(b, o), n));
            if y.holds(along(a, n, -ha)) {
                least = least.min(ha.abs());
            }
            if (ha > 0.0) != (hb > 0.0) && y.holds(along(a, sub(b, a), ha / (ha - hb))) {
                least = 0.0;
            }
        }
    }
    least
}
fn poly(geo: &Geo<f64>, f: FaceKey) -> Poly {
    let face = planar_face(geo, f).unwrap();
    let at = |v: &VertexKey| {
        let p = geo.vmap[v];
        [p.x, p.y, p.z]
    };
    Poly(face.loops.iter().map(|l| l.iter().map(at).collect()).collect())
}

/// What one ordered pair reads: Door 1's own name, the door's, the record
/// of each, and whether the corners alone show it clear.
struct Read {
    own: &'static str,
    door: &'static str,
    left: Recorded,
    kept: bool,
}
fn name(one: &DoorOne) -> &'static str {
    match one {
        DoorOne::One { aligned: true, .. } => "aligned",
        DoorOne::One { .. } => "opposed",
        DoorOne::Undecided(_) => "undecided",
        DoorOne::Neither => "neither",
        DoorOne::Clear => "clear",
        DoorOne::Unread => "unread",
    }
}
/// Every planar pair across the two solids, by its places in `geo.faces`.
fn reads<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    swap: bool,
) -> BTreeMap<(usize, usize), Read> {
    let geo = snapshot(body);
    let mut out = BTreeMap::new();
    for (i, a) in geo.faces.iter().enumerate() {
        for (j, b) in geo.faces.iter().enumerate().skip(i + 1) {
            if body.solid_of_face(a.key) == body.solid_of_face(b.key) {
                continue;
            }
            let (x, y) = if swap { (b.key, a.key) } else { (a.key, b.key) };
            let mut balls = FaceBalls::of(body, band());
            let (own, had) = k_stats::detached(|| door_one_read(&mut balls, x, y));
            let mut balls = FaceBalls::of(body, band());
            let (door, left) = k_stats::detached(|| door_one(&mut balls, &geo, (x, y), || planar_face(&geo, x).zip(planar_face(&geo, y))));
            let kept = format!("{:?}", had.recorded()) == format!("{:?}", left.recorded());
            out.insert(
                (i, j),
                Read {
                    own: name(&own),
                    door: name(&door),
                    left: left.recorded().clone(),
                    kept,
                },
            );
        }
    }
    out
}
/// The pairs that the face-pair arm is handed.
fn candidates<T: crate::props::AtRestPolicy + Bounds>(body: &Body<T>) -> BTreeSet<(usize, usize)> {
    let geo = snapshot(body);
    let cands = Candidates::build(body, &geo, band(), CensusStrategy::Realized, None);
    (0..geo.faces.len())
        .flat_map(|i| cands.trees.faces.later(PLANAR_FACE_PAIRS, i).into_iter().map(move |j| (i, j)))
        .collect()
}
/// The pairs that the face-pair arm leaves a name for.
fn named<T: crate::props::AtRestPolicy + Bounds>(body: &Body<T>) -> BTreeSet<(usize, usize)> {
    let geo = snapshot(body);
    let cands = Candidates::build(body, &geo, band(), CensusStrategy::Realized, None);
    let ((), log) = k_stats::detached(|| {
        let _ = planar_face_pairs(body, &geo, band(), T::region_lane(), &cands);
    });
    log.recorded()
        .marks
        .iter()
        .filter_map(|m| match m.item {
            MarkItem::Named(_, [i, j]) => Some((i as usize, j as usize)),
            _ => None,
        })
        .collect()
}
fn findings<T: Decide + crate::props::AtRestPolicy + Bounds>(body: &Body<T>) -> usize {
    census_and_certify(body, &Default::default(), band(), Tol::witness(), T::region_lane()).len()
}

#[derive(Default, Debug)]
struct Tally {
    poses: usize,
    pairs: usize,
    open: usize,
    clear: usize,
    box_open: usize,
    box_clear: usize,
    members: usize,
    /// Least distance of a pair read clear, in ε.
    least: f64,
    least_box: f64,
    order: usize,
    order_box: usize,
    moved: usize,
    named_at_member: usize,
    silent: usize,
    old_new: usize,
    old_new_moved: usize,
    /// Boxes on which the proof asks for a split though Door 1 is final.
    asks: usize,
    /// Of those, the ones of which no part to depth 7 is clear, and the most splits one took.
    for_nothing: usize,
    most: usize,
    splits: Vec<usize>,
    /// What Door 1's own reading takes of the same boxes.
    alone: Vec<usize>,
    said_of: usize,
    /// Open pairs left open though more than 60 ε apart.
    missed: usize,
    missed_by_lower: [usize; 5],
    far: Vec<String>,
    said: Vec<String>,
}

/// The drive's walk for one pair: a box is split where the first escalation
/// that its reading leaves is not final.
fn walk(own: bool, p: &Pose, (i, j): (usize, usize), (lo, hi): (f64, f64), left: usize, splits: &mut usize, closed: &mut usize) {
    let budget = SymBudget { max_terms: 4096, max_degree: 128 };
    let (name, last) = geom_core::sym::with_session(budget, || {
        let slid = Sym::param_over(ParamSymbol::new(1), Interval::from_bounds(lo, hi), lo, hi);
        let body = build(p, slid);
        let geo = snapshot(&body);
        let (x, y) = (geo.faces[i].key, geo.faces[j].key);
        let mut balls = FaceBalls::of(&body, band());
        let planar = || planar_face(&geo, x).zip(planar_face(&geo, y));
        let (one, log) = k_stats::detached(|| {
            if own { door_one_read(&mut balls, x, y) } else { door_one(&mut balls, &geo, (x, y), planar) }
        });
        let last = log.recorded().escalations.first().is_none_or(|e| e.source.terminal_sliver);
        (name(&one), last)
    })
    .0;
    if name != "undecided" {
        *closed += 1;
    } else if !last && left > 0 {
        *splits += 1;
        let mid = 0.5 * (lo + hi);
        walk(own, p, (i, j), (lo, mid), left - 1, splits, closed);
        walk(own, p, (i, j), (mid, hi), left - 1, splits, closed);
    }
}

/// `thin_overlap` and `opposed_sink` as they stood at 4fa0f720f6, beside
/// what they are, over every pair whose coincidence is undecided.
fn old_and_new(body: &Body<f64>, t: &mut Tally) {
    let geo = snapshot(body);
    for (i, a) in geo.faces.iter().enumerate() {
        for b in geo.faces.iter().skip(i + 1) {
            if body.solid_of_face(a.key) == body.solid_of_face(b.key) {
                continue;
            }
            for (a, b) in [(a, b), (b, a)] {
                let mut balls = FaceBalls::of(body, band());
                let DoorOne::Undecided(err) = door_one_read(&mut balls, a.key, b.key) else {
                    continue;
                };
                let diag = err.reported();
                let was = k_stats::detached(|| {
                    (old::thin_overlap(&geo, a, b, band()), old::opposed_sink(body, &geo, (a, b), &diag, band()))
                });
                let is = k_stats::detached(|| {
                    (thin_overlap(&geo, a, b, band()), opposed_sink(body, &geo, (a, b), &diag, band()))
                });
                t.old_new += 1;
                if was.0 != is.0 || was.1.recorded() != is.1.recorded() {
                    t.old_new_moved += 1;
                    t.said.push(format!("old {:?} new {:?}", was.0, is.0));
                }
            }
        }
    }
}
mod old {
    use super::*;
pub(super) fn thin_overlap<T: Decide>(geo: &Geo<T>, fa: &FaceGeo<T>, fb: &FaceGeo<T>, band: Band) -> bool {
    if !(fa.polygon && fb.polygon) {
        return false;
    }
    let points = |f: &FaceGeo<T>| -> Option<Vec<Point3<T>>> {
        f.boundary
            .iter()
            .map(|v| geo.vmap.get(v).copied())
            .collect()
    };
    let (Some(pa), Some(pb)) = (points(fa), points(fb)) else {
        return false;
    };
    let span = |pts: &[Point3<T>], d: Vec3<T>| {
        let along = pts
            .iter()
            .map(|&p| Point3::new((p - fa.origin).dot(d), T::zero(), T::zero()));
        point_hull(along).map(|(lo, hi)| (lo.x, hi.x))
    };
    geo.sides_of(fa.key).chain(geo.sides_of(fb.key)).any(|e| {
        let d = fa.normal.cross(e.dir.get()).normalize();
        let (Some((la, ha)), Some((lb, hb))) = (span(&pa, d), span(&pb, d)) else {
            return false;
        };
        matches!(
            geom_core::k_stats::decide_reported(
                CensusRead::UnreadSlab,
                Margin::of(ha.min(hb) - la.max(lb)),
                band
            ),
            Ok(geom_core::Decided {
                sign: Sign::Negative | Sign::Zero,
                ..
            })
        )
    })
}

pub(super) fn opposed_sink<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    geo: &Geo<T>,
    (fa, fb): (&FaceGeo<T>, &FaceGeo<T>),
    door_one: &Indeterminate,
    band: Band,
) -> Sink {
    use geom_core::k_stats::{AttemptEnd, Ended};
    let deepest = |x: &FaceGeo<T>, y: &FaceGeo<T>| -> Option<T> {
        let n = crate::face_normal::face_outward_normal(body, y.key)?.vec();
        let mut depths = x
            .boundary
            .iter()
            .map(|v| geo.vmap.get(v).map(|&p| -(p - y.origin).dot(n)));
        let first = depths.next()??;
        depths.try_fold(first, |deepest, depth| Some(deepest.max(depth?)))
    };
    let faces: Vec<T> = [(fa, fb), (fb, fa)]
        .into_iter()
        .filter(|(x, _)| x.polygon)
        .filter_map(|(x, y)| deepest(x, y))
        .collect();
    if faces.is_empty() {
        return if door_one.edge_reach().inside() {
            Sink::Shallow
        } else {
            Sink::Spread
        };
    }
    let attempt = |depth: T| -> Result<Sign, Ended<Sink>> {
        let decided = geom_core::k_stats::decide_reported(
            CensusRead::OpposedSinkCorner,
            Margin::of(depth),
            band,
        )
        .map_err(|diag| Ended {
            report: if diag.source().edge_reach().above {
                Sink::Spread
            } else {
                Sink::Shallow
            },
            ending: AttemptEnd::Undecided(diag.erased()),
        })?;
        match decided.sign {
            Sign::Positive => Err(Ended {
                ending: AttemptEnd::Unread,
                report: Sink::Past,
            }),
            sign @ (Sign::Zero | Sign::Negative) => Ok(sign),
        }
    };
    let read = geom_core::k_stats::read_in_turn(CensusRead::OpposedSink, faces, |depth| {
        Ok::<_, core::convert::Infallible>(attempt(depth))
    });
    let unanswered = match read {
        Ok(Ok(_)) => return Sink::Shallow,
        Ok(Err(unanswered)) => unanswered,
        Err(never) => match never {},
    };
    // reader_door: refusal — the pair's one finding (`unread_finding`), whose words the reports choose; no answer is read off them
    let reports: Vec<Sink> = unanswered
        .into_attempts()
        .into_iter()
        .map(|(_, r)| r)
        .collect();
    if reports.contains(&Sink::Shallow) {
        Sink::Shallow
    } else {
        reports.first().copied().unwrap_or(Sink::Spread)
    }
}

}

fn hunt(seed: u64, n: usize) -> Tally {
    let mut r = Rng(seed);
    let mut t = Tally {
        least: f64::INFINITY,
        least_box: f64::INFINITY,
        ..Tally::default()
    };
    for _ in 0..n {
        let p = pose(&mut r);
        let built = std::panic::catch_unwind(|| build::<f64>(&p, 0.0));
        let Ok(body) = built else { continue };
        t.poses += 1;
        let geo = snapshot(&body);
        let (one, two) = (reads(&body, false), reads(&body, true));
        let faces: Vec<FaceKey> = geo.faces.iter().map(|f| f.key).collect();
        let mut touching = false;
        for (&(i, j), read) in &one {
            t.pairs += 1;
            let d = apart_by(&poly(&geo, faces[i]), &poly(&geo, faces[j])) / EPS;
            touching |= d < 1.0;
            let open = matches!(read.own, "undecided" | "unread");
            t.open += usize::from(open);
            if two[&(i, j)].door != read.door
                || two[&(i, j)].left.escalations.len() != read.left.escalations.len()
            {
                t.order += 1;
                t.said.push(format!("order f64 {} {} {p:?}", read.door, two[&(i, j)].door));
            }
            if open && read.door == "clear" {
                t.clear += 1;
                t.least = t.least.min(d);
                if d < 9.0 || !read.left.verdicts.is_empty() || !read.left.escalations.is_empty() {
                    t.said.push(format!("clear at {d} {p:?}"));
                }
            } else {
                t.moved += usize::from(!read.kept);
                if open && d > 60.0 {
                    t.missed += 1;
                    t.missed_by_lower[p.lower] += 1;
                    if d > 1e6 && t.far.len() < 6 {
                        t.far.push(format!("{d:e} {p:?}"));
                    }
                }
            }
        }
        old_and_new(&body, &mut t);
        if touching && findings(&body) == 0 {
            t.silent += 1;
            t.said.push(format!("touching and silent {p:?}"));
        }
        // Over a box, and at three members of it.
        let (lo, hi) = (p.slide.0 * EPS, p.slide.1 * EPS);
        let budget = SymBudget {
            max_terms: 4096,
            max_degree: 128,
        };
        let over = std::panic::catch_unwind(|| {
            geom_core::sym::with_session(budget, || {
                let slid =
                    Sym::param_over(ParamSymbol::new(1), Interval::from_bounds(lo, hi), lo, hi);
                let body = build(&p, slid);
                (reads(&body, false), reads(&body, true), named(&body), candidates(&body))
            })
            .0
        });
        let Ok((one, two, names, cands)) = over else { continue };
        let mut cleared = Vec::new();
        for (&at, read) in &one {
            if matches!(read.own, "undecided" | "unread") {
                t.box_open += 1;
                if read.door == "clear" {
                    t.box_clear += 1;
                    cleared.push(at);
                }
            }
            if two[&at].door != read.door
                || two[&at].left.escalations.len() != read.left.escalations.len()
            {
                t.order_box += 1;
                t.said.push(format!("order box {} {} {p:?}", read.door, two[&at].door));
            }
        }
        for (&at, read) in &one {
            let final_of = |l: &Recorded| l.escalations.first().is_some_and(|e| e.source.terminal_sliver);
            if read.own == "undecided" && read.door == "undecided" && !read.kept && !final_of(&read.left) {
                t.asks += 1;
                let (mut splits, mut closed) = (0, 0);
                walk(false, &p, at, (lo, hi), 7, &mut splits, &mut closed);
                t.splits.push(splits);
                let (mut alone, mut shut) = (0, 0);
                walk(true, &p, at, (lo, hi), 7, &mut alone, &mut shut);
                t.alone.push(alone);
                if splits > 40 && t.said_of < 8 {
                    t.said_of += 1;
                    let first: Vec<_> = read.left.escalations.iter().take(2)
                        .map(|e| format!("{:?} {:?} final {}", e.source.predicate, e.source.margin, e.source.terminal_sliver)).collect();
                    eprintln!("MANY {splits} closed {closed} alone {alone} {at:?} candidate {} {first:?} {p:?}", cands.contains(&at));
                }
                if closed == 0 {
                    t.for_nothing += 1;
                    if splits > t.most {
                        t.most = splits;
                        t.far.push(format!("ASKS {splits} {at:?} {p:?}"));
                    }
                }
            }
        }
        if cleared.is_empty() {
            continue;
        }
        for h in [lo, 0.5 * (lo + hi), hi] {
            let Ok(member) = std::panic::catch_unwind(|| build::<f64>(&p, h)) else {
                continue;
            };
            t.members += 1;
            let geo = snapshot(&member);
            let at_member = named(&member);
            for &(i, j) in &cleared {
                let d = apart_by(&poly(&geo, geo.faces[i].key), &poly(&geo, geo.faces[j].key)) / EPS;
                t.least_box = t.least_box.min(d);
                if d < 9.0 {
                    t.said.push(format!("box clear, member at {d} {p:?}"));
                }
                if at_member.contains(&(i, j)) || names.contains(&(i, j)) {
                    t.named_at_member += 1;
                    t.said.push(format!("clear over the box, named {h:e} {p:?}"));
                }
            }
        }
    }
    t
}

#[test]
fn hunt_stand_clear() {
    let var = |k: &str, d: u64| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
    let (seed, n) = (var("CAD_RSC_SEED", 11047), var("CAD_RSC_N", 40));
    std::panic::set_hook(Box::new(|_| {}));
    let t = hunt(seed, n as usize);
    let _ = std::panic::take_hook();
    for s in t.said.iter().take(12) {
        eprintln!("{s}");
    }
    let said = t.said.len();
    let t = Tally { said: Vec::new(), ..t };
    eprintln!("seed {seed}: {said} said, {t:?}");
    assert_eq!(said, 0);
}

/// What the reading costs: a plate with a grid of `n` by `n` bosses `up` ε
/// over it, every one a solid, the bosses `gap` apart. Seconds in Door 1's
/// own reading and in the door over the face-pair arm's candidates, and in
/// the census whole.
fn price<T: Decide + crate::props::AtRestPolicy + Bounds>(what: &str, n: usize, up: T, gap: f64) {
    let tol = Tol::witness();
    let at = T::from_f64;
    let side = n as f64;
    let mut body = Body::<T>::new();
    prism_ops(
        &mut body,
        &[(0.0, 0.0), (side, 0.0), (side, side), (0.0, side)],
        (0.0, 1.0),
        |x, y, z| Point3::new(at(x), at(y), at(z)),
        FaceGeometry::Certified,
        tol,
    );
    for i in 0..n {
        for j in 0..n {
            let (x, y, w) = (i as f64 + 0.5 * gap, j as f64 + 0.5 * gap, 1.0 - gap);
            // Every other boss is raised by the height: a boss beside it has
            // its foot and its top near one plane with it.
            let up = if (i + j) % 2 == 0 { up } else { up + up };
            prism_ops(
                &mut body,
                &[(x, y), (x + w, y), (x + w, y + w), (x, y + w)],
                (0.0, 1.0),
                |x, y, z| Point3::new(at(x), at(y), at(1.0 + z) + up),
                FaceGeometry::Certified,
                tol,
            );
        }
    }
    describe_as_intersections(&mut body, tol);
    let geo = snapshot(&body);
    let cands = Candidates::build(&body, &geo, band(), CensusStrategy::Realized, None);
    let mut pairs = Vec::new();
    for (i, a) in geo.faces.iter().enumerate() {
        for j in cands.trees.faces.later(PLANAR_FACE_PAIRS, i) {
            let b = candidate(&geo.faces, j);
            if body.solid_of_face(a.key) != body.solid_of_face(b.key) {
                pairs.push((a.key, b.key));
            }
        }
    }
    let mut asked = 0;
    let mut clear = 0;
    let clock = std::time::Instant::now();
    let mut balls = FaceBalls::of_a_search(&body, band());
    for &(a, b) in &pairs {
        let own = door_one_read(&mut balls, a, b);
        asked += usize::from(matches!(own, DoorOne::Undecided(_) | DoorOne::Unread));
    }
    let own = clock.elapsed().as_secs_f64();
    let clock = std::time::Instant::now();
    let mut balls = FaceBalls::of_a_search(&body, band());
    for &(a, b) in &pairs {
        clear += usize::from(matches!(door_one(&mut balls, &geo, (a, b), || planar_face(&geo, a).zip(planar_face(&geo, b))), DoorOne::Neither | DoorOne::Clear));
    }
    let door = clock.elapsed().as_secs_f64();
    let clock = std::time::Instant::now();
    let found = findings(&body);
    let census = clock.elapsed().as_secs_f64();
    eprintln!(
        "PRICE {what} n {n}: faces {} pairs {} asked {asked} neither {clear} own {own:.4}s door {door:.4}s census {census:.4}s findings {found}",
        geo.faces.len(),
        pairs.len()
    );
}

#[test]
fn price_of_stand_clear() {
    for n in [4, 8, 14] {
        price("f64 spaced", n, 5.0 * EPS, 0.2);
        price("f64 close", n, 5.0 * EPS, 15.0 * EPS);
    }
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let (lo, hi) = (4.0 * EPS, 6.0 * EPS);
    for gap in [0.2, 15.0 * EPS] {
        geom_core::sym::with_session(budget, || {
            let up = Sym::param_over(ParamSymbol::new(1), Interval::from_bounds(lo, hi), lo, hi);
            price(&format!("box gap {gap:e}"), 5, up, gap);
        });
    }
}
