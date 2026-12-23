//! Review rows of PR 10004 (never merge): the region door's pair reading
//! over boxes against its own `f64` members, on random grid outlines and on
//! made pairs. The two `review_grid_*` and `review_a_box_*` rows are green at
//! the reviewed head; the four `review_red_*` rows are red there.
use super::*;
use geom_core::k_stats::Bracket;
use geom_core::sym::{ParamSymbol, SymBudget, with_session};
use geom_core::{Interval, Real, Sym, Tol};

pub(super) type Pts = Vec<(f64, f64)>;

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// splitmix64.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

/// A connected set of half cells (`(x, y, half)`: lower-right 0, upper-left
/// 1, of the cell's rising diagonal) on an `n` grid, without a hole, and its
/// one outline walked with the interior on the left. `None` where it has a
/// hole or several outlines.
fn blob(rng: &mut Rng, n: usize, size: usize) -> Option<(Vec<bool>, Pts)> {
    let id = |x: usize, y: usize, h: usize| (y * n + x) * 2 + h;
    let mut on = vec![false; n * n * 2];
    on[id(rng.below(n), rng.below(n), rng.below(2))] = true;
    let neighbours = |k: usize| -> Vec<usize> {
        let (h, x, y) = (k % 2, (k / 2) % n, (k / 2) / n);
        let mut out = vec![k ^ 1];
        if h == 0 {
            if y > 0 {
                out.push(id(x, y - 1, 1));
            }
            if x + 1 < n {
                out.push(id(x + 1, y, 1));
            }
        } else {
            if y + 1 < n {
                out.push(id(x, y + 1, 0));
            }
            if x > 0 {
                out.push(id(x - 1, y, 0));
            }
        }
        out
    };
    let mut have = 1;
    let mut tries = 0;
    while have < size && tries < 4000 {
        tries += 1;
        let k = rng.below(on.len());
        if !on[k] && neighbours(k).iter().any(|&m| on[m]) {
            on[k] = true;
            have += 1;
        }
    }
    let mut edges: Vec<((i32, i32), (i32, i32))> = Vec::new();
    for (k, _) in on.iter().enumerate().filter(|(_, o)| **o) {
        let (h, x, y) = (k % 2, ((k / 2) % n) as i32, ((k / 2) / n) as i32);
        let t = if h == 0 {
            [(x, y), (x + 1, y), (x + 1, y + 1)]
        } else {
            [(x, y), (x + 1, y + 1), (x, y + 1)]
        };
        for i in 0..3 {
            let e = (t[i], t[(i + 1) % 3]);
            if let Some(at) = edges.iter().position(|&(p, q)| (q, p) == e) {
                edges.swap_remove(at);
            } else {
                edges.push(e);
            }
        }
    }
    // Walk, turning so as to keep the interior connected at a pinch.
    let first = edges[0];
    let mut walk = vec![first];
    edges.swap_remove(0);
    while walk.last().unwrap().1 != first.0 || edges.iter().any(|e| e.0 == first.0) {
        let (p, q) = *walk.last().unwrap();
        let d = (q.0 - p.0, q.1 - p.1);
        let turn = |e: &((i32, i32), (i32, i32))| {
            let f = (e.1.0 - e.0.0, e.1.1 - e.0.1);
            let (c, s) = (d.0 * f.0 + d.1 * f.1, d.0 * f.1 - d.1 * f.0);
            f64::from(s).atan2(f64::from(c))
        };
        // The leftmost turn keeps to the other side of the wedge of material
        // on the walk's left, so a pocket closed at a pinch is walked in one
        // outline with the outside, twice through the vertex.
        let next = (0..edges.len())
            .filter(|&i| edges[i].0 == q)
            .max_by(|&i, &j| turn(&edges[i]).total_cmp(&turn(&edges[j])))?;
        walk.push(edges.swap_remove(next));
    }
    if !edges.is_empty() {
        return None;
    }
    let pts: Vec<(i32, i32)> = walk.iter().map(|e| e.0).collect();
    let m = pts.len();
    let kept: Pts = (0..m)
        .filter(|&i| {
            let (o, p, q) = (pts[(i + m - 1) % m], pts[i], pts[(i + 1) % m]);
            (p.0 - o.0) * (q.1 - p.1) != (p.1 - o.1) * (q.0 - p.0)
        })
        .map(|i| (f64::from(pts[i].0), f64::from(pts[i].1)))
        .collect();
    Some((on, kept))
}

pub(super) fn face<T: Decide + Bounds>(p: Vec<Point2<T>>) -> ScaledFace<T> {
    let (outer_2a, outer_p) = loop_measures(&p);
    ScaledFace {
        outer: p,
        outer_2a,
        outer_p,
        rings: Vec::new(),
    }
}

/// The door's class, and whether anything is left escalated.
pub(super) fn ask<T: Decide + Bounds>(
    a: Vec<Point2<T>>,
    b: Vec<Point2<T>>,
    witnessed: bool,
) -> (&'static str, bool) {
    let (fa, fb) = (face(a), face(b));
    let uv = |f: &ScaledFace<T>| FaceUv {
        outer: f.outer.clone(),
        first_row: None,
        rings: Vec::new(),
    };
    let (ua, ub) = (uv(&fa), uv(&fb));
    let inside = |x: T, y: T| {
        [&ua.outer, &ub.outer].iter().all(|o| {
            matches!(
                point_in_polygon(o, Point2::new(x, y), band()),
                Ok(PolyContainment::In)
            )
        })
    };
    let witness = || {
        for poly in [&ua.outer, &ub.outer] {
            for c in candidate_points(poly) {
                if inside(c.x, c.y) {
                    return WitnessOutcome::Certified;
                }
            }
        }
        decomposition_witness(&ua, &ub, |x, y| inside(T::from_f64(x), T::from_f64(y)))
    };
    let w: Option<&dyn Fn() -> WitnessOutcome> = if witnessed { Some(&witness) } else { None };
    let bracket = Bracket::open();
    let got = shared_area(&fa, &fb, false, w, band());
    let log = bracket.finish();
    let class = match got {
        Ok(ChartOverlap::PositiveArea) => "Positive",
        Ok(ChartOverlap::Empty) => "Empty",
        Err(ChartRegionError::TouchingBoundary) => "Touching",
        Err(ChartRegionError::Escalated(_)) => "Escalated",
        Err(ChartRegionError::RayExhausted) => "RayExhausted",
        Err(ChartRegionError::WitnessSegmentCapExceeded { .. }) => "SegCap",
        Err(ChartRegionError::WitnessCellCapExceeded { .. }) => "CellCap",
        Err(ChartRegionError::Corrupt) => "Corrupt",
        Err(_) => "Other",
    };
    (class, !log.escalations.is_empty())
}

fn rot(p: &Pts, k: usize) -> Pts {
    let mut p = p.clone();
    let n = p.len();
    p.rotate_left(k % n);
    p
}

fn at_f64(p: &Pts, turn: f64) -> Vec<Point2<f64>> {
    let (s, c) = turn.sin_cos();
    p.iter()
        .map(|&(x, y)| Point2::new(x * c - y * s, x * s + y * c))
        .collect()
}

/// Claims 1 and 2 at `f64`: the rule against the cells the two share.
#[test]
fn review_grid_outlines_read_as_their_cells_say() {
    let mut rng = Rng(7);
    let (mut asked, mut pinched, mut apart, mut undecided) = (0, 0, 0, 0);
    let mut wrong = Vec::new();
    while asked < 1500 {
        let n = 3 + rng.below(3);
        let (sa, sb) = (1 + rng.below(n * n), 1 + rng.below(n * n));
        let Some((on_a, a)) = blob(&mut rng, n, sa) else {
            continue;
        };
        let Some((mut on_b, mut b)) = blob(&mut rng, n, sb) else {
            continue;
        };
        // Half the pairs: `b` grown in what `a` leaves free.
        if rng.below(2) == 0 {
            let mut found = None;
            for _ in 0..60 {
                let s = 1 + rng.below(n * n);
                if let Some((o, p)) = blob(&mut rng, n, s)
                    && o.iter().zip(&on_a).all(|(x, y)| !(*x && *y))
                {
                    found = Some((o, p));
                    break;
                }
            }
            let Some((o, p)) = found else { continue };
            (on_b, b) = (o, p);
        }
        asked += 1;
        pinched += usize::from(
            [&a, &b]
                .iter()
                .any(|p| (0..p.len()).any(|i| p[..i].contains(&p[i]))),
        );
        let share = on_a.iter().zip(&on_b).any(|(x, y)| *x && *y);
        apart += usize::from(!share);
        let turn = [0.0, 0.7][rng.below(2)];
        let mut said = std::collections::BTreeSet::new();
        for (i, j) in [(0, 0), (1, 2), (3, 1)] {
            let (x, y) = (at_f64(&rot(&a, i), turn), at_f64(&rot(&b, j), turn));
            for (x, y) in [(&x, &y), (&y, &x)] {
                let outside = |o: &[Point2<f64>], q| {
                    point_in_polygon(o, q, band()).map(|at| at == PolyContainment::Out)
                };
                let got =
                    outline_apart::interiors((x, y), outside, ChartRegionError::refusal, band());
                said.insert(match got {
                    Ok(Interiors::Disjoint { touching: true }) => "touching",
                    Ok(Interiors::Disjoint { touching: false }) => "clear",
                    Ok(Interiors::Unproven) => "unproven",
                    Err(_) => "undecided",
                });
            }
        }
        undecided += usize::from(said.contains("undecided"));
        let fits = |s: &&str| match *s {
            "touching" | "clear" => !share,
            "unproven" => share,
            _ => false,
        };
        if said.len() != 1 || !said.iter().all(fits) {
            wrong.push(format!(
                "share {share} turn {turn} {said:?}\n  a {a:?}\n  b {b:?}"
            ));
        }
    }
    assert!(
        pinched > 20 && apart > 100 && undecided == 0,
        "{pinched} pinched, {apart} apart, {undecided} undecided"
    );
    assert!(wrong.is_empty(), "{} wrong\n{}", wrong.len(), wrong[0]);
}

pub(super) fn symbolically<R>(work: impl FnOnce() -> R) -> R {
    let budget = SymBudget {
        max_terms: 256,
        max_degree: 16,
    };
    with_session(budget, work).0
}

pub(super) fn over(lo: f64, hi: f64) -> Sym<Interval> {
    let symbol = ParamSymbol::new(test_utils::symbol_id("review_outline_apart"));
    Sym::param_over(symbol, Interval::from_bounds(lo, hi), lo, hi)
}

/// `p` with the corners `moves` names carried by `t` along `dir`, turned.
fn placed<T: Real>(p: &Pts, moves: &[bool], dir: (f64, f64), t: T, turn: f64) -> Vec<Point2<T>> {
    let (s, c) = turn.sin_cos();
    let (s, c) = (T::from_f64(s), T::from_f64(c));
    p.iter()
        .zip(moves)
        .map(|(&(x, y), &m)| {
            let by = |d: f64| if m { t * T::from_f64(d) } else { T::zero() };
            let (x, y) = (T::from_f64(x) + by(dir.0), T::from_f64(y) + by(dir.1));
            if turn == 0.0 {
                Point2::new(x, y)
            } else {
                Point2::new(x * c - y * s, x * s + y * c)
            }
        })
        .collect()
}

/// Two outlines, some corners of the second carried by the parameter.
struct Pair<'a> {
    a: &'a Pts,
    still: &'a [bool],
    b: &'a Pts,
    moved: &'a [bool],
    dir: (f64, f64),
    turn: f64,
    swap: bool,
    witnessed: bool,
}

impl Pair<'_> {
    fn ask<T: Decide + Bounds>(&self, t: T) -> (&'static str, bool) {
        let a = placed(self.a, self.still, self.dir, t, self.turn);
        let b = placed(self.b, self.moved, self.dir, t, self.turn);
        let (x, y) = if self.swap { (b, a) } else { (a, b) };
        ask(x, y, self.witnessed)
    }
}

/// Claims 2, 3, 4, 7: a box answer with nothing escalated against members.
#[test]
fn review_a_box_silent_on_an_overlap_has_no_overlapping_member() {
    let (seed, want) = (101, 300);
    let zero = band().zero();
    let mut rng = Rng(seed);
    let mut asked = 0;
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    let mut bad = Vec::new();
    while asked < want {
        let n = 2 + rng.below(2);
        let (sa, sb) = (1 + rng.below(n * n), 1 + rng.below(n * n));
        let (Some((on_a, a)), Some((on_b, b))) = (blob(&mut rng, n, sa), blob(&mut rng, n, sb))
        else {
            continue;
        };
        let share = on_a.iter().zip(&on_b).any(|(x, y)| *x && *y);
        if share && rng.below(5) != 0 {
            continue;
        }
        asked += 1;
        let dir = [(1.0, 0.0), (0.0, 1.0), (1.0, 1.0), (1.0, -0.5)][rng.below(4)];
        let line = f64::from(rng.below(n + 1) as u32);
        let how = rng.below(3);
        let pick = |p: &Pts| -> Vec<bool> {
            p.iter()
                .map(|&(x, y)| match how {
                    0 => true,
                    1 => x == line,
                    _ => y == line,
                })
                .collect()
        };
        let still = vec![false; a.len()];
        let mb = pick(&b);
        let w = [1e-3, 1e-5, 100.0 * zero, 20.0 * zero, 3.0 * zero][rng.below(5)];
        let (lo, hi) = [(-w, w), (0.0, w), (-w, 0.0), (0.5 * w, w)][rng.below(4)];
        let turn = [0.0, 0.0, 0.7][rng.below(3)];
        let witnessed = rng.below(4) != 0;
        let sym = rng.below(4) != 0;
        let mut boxes = std::collections::BTreeSet::new();
        for (i, j) in [(0, 0), (1, 1), (2, 3)] {
            let (a, b) = (rot(&a, i), rot(&b, j));
            let mut mb = mb.clone();
            mb.rotate_left(j % b.len());
            for swap in [false, true] {
                let pair = Pair {
                    a: &a,
                    still: &still,
                    b: &b,
                    moved: &mb,
                    dir,
                    turn,
                    swap,
                    witnessed,
                };
                let leaf = if sym {
                    symbolically(|| pair.ask(over(lo, hi)))
                } else {
                    pair.ask(Interval::from_bounds(lo, hi))
                };
                boxes.insert(leaf);
                let members: std::collections::BTreeSet<_> = [0.0, 0.25, 0.5, 0.75, 1.0]
                    .iter()
                    .map(|f| pair.ask(lo + (hi - lo) * f))
                    .collect();
                if !leaf.1 {
                    let differs = leaf.0 != "Positive" && members.iter().any(|m| m.0 == "Positive");
                    let key = format!(
                        "silent {} members {:?} witnessed {witnessed}",
                        leaf.0, members
                    );
                    *tally.entry(key.clone()).or_default() += 1;
                    if differs {
                        bad.push(format!("{key} sym {sym} t [{lo:e},{hi:e}] dir {dir:?} turn {turn} swap {swap}\n a {a:?}\n b {b:?} moved {mb:?}"));
                    }
                } else {
                    *tally.entry("escalated".into()).or_default() += 1;
                }
            }
        }
    }
    assert!(
        bad.is_empty(),
        "{} of {asked}: {tally:?}\n{}",
        bad.len(),
        bad[0]
    );
}

fn lift<T: Real>(p: &[(f64, f64)]) -> Vec<Point2<T>> {
    p.iter()
        .map(|&(x, y)| Point2::new(T::from_f64(x), T::from_f64(y)))
        .collect()
}

fn turned<T: Real>(mut p: Vec<Point2<T>>, k: usize) -> Vec<Point2<T>> {
    let n = p.len();
    p.rotate_left(k % n);
    p
}

/// Every start of either and both orders: the classes said, with counts.
fn every_way<T: Decide + Bounds>(
    make: impl Fn() -> (Vec<Point2<T>>, Vec<Point2<T>>),
    witnessed: bool,
) -> std::collections::BTreeMap<(&'static str, bool), usize> {
    let (na, nb) = (make().0.len(), make().1.len());
    let mut out = std::collections::BTreeMap::new();
    for i in 0..na {
        for j in 0..nb {
            for swap in [false, true] {
                let (a, b) = make();
                let (a, b) = (turned(a, i), turned(b, j));
                let (x, y) = if swap { (b, a) } else { (a, b) };
                *out.entry(ask(x, y, witnessed)).or_default() += 1;
            }
        }
    }
    out
}

/// A wide corner half a zero over a flat, and a far edge that turns through
/// the direction of the flat's side.
fn shallow<T: Real>(g: T) -> (Vec<Point2<T>>, Vec<Point2<T>>) {
    let y = 1.0 + 0.5 * band().zero();
    let mut b = lift::<T>(&[(0.5, y), (5.0, 1.0045), (5.0, 2.0), (-4.0, 1.0045)]);
    b[2].x = b[2].x + g;
    (lift(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]), b)
}

/// Two that cross at every member, share a run, and have a side in band.
fn crossed<T: Real>(g: T) -> (Vec<Point2<T>>, Vec<Point2<T>>) {
    let a = lift(&[
        (0.0, 0.0),
        (4.0, 0.0),
        (4.0, 4.0),
        (3.0, 4.0),
        (3.0, 2.0),
        (0.0, 2.0),
    ]);
    let mut b = lift::<T>(&[
        (1.0, 2.0),
        (3.0, 2.0),
        (3.0, 3.0),
        (5.0, 3.0),
        (5.0, 5.0),
        (1.0, 5.0),
    ]);
    b[1].x = b[1].x + g;
    b[2].x = b[2].x + g;
    (a, b)
}

/// The needle apart from the lap: the body's upper arm laps the block's side.
fn needled_apart<T: Real>(g: T) -> (Vec<Point2<T>>, Vec<Point2<T>>) {
    let e = band().zero();
    let mut a = lift::<T>(&[
        (-1.0, -1.0),
        (-0.5, -1.0),
        (-0.3, -0.9 * e),
        (2.0, -0.5 * e),
        (-0.2, -0.1 * e),
        (-0.2, 0.5),
        (0.0, 0.5),
        (0.0, 1.0),
        (-1.0, 1.0),
    ]);
    a[6].x = a[6].x + g;
    a[7].x = a[7].x + g;
    (a, lift(&[(0.0, 0.0), (3.0, 0.0), (3.0, 1.0), (0.0, 1.0)]))
}

/// The door itself on two prism ends.
// bounds: chart-region — the door under test, at its own bound
fn door<T: crate::props::AtRestPolicy + geom_brep::ScalarLanes + CertifiedBounds>(
    make: impl Fn() -> (Vec<Point2<T>>, Vec<Point2<T>>),
    premise: CarrierPremise,
) -> std::collections::BTreeMap<String, usize> {
    use crate::test_support_fixtures::{FaceGeometry, prism_ops};
    let end = |p: &[Point2<T>]| {
        let mut body = Body::<T>::new();
        let names: Pts = (0..p.len()).map(|i| (i as f64, 0.0)).collect();
        let map = |i: f64, _: f64, z: f64| {
            let q = p[i as usize];
            geom_core::Point3::new(q.x, q.y, T::from_f64(z))
        };
        let faces = prism_ops(
            &mut body,
            &names,
            (0.0, 1.0),
            map,
            FaceGeometry::Certified,
            Tol::witness(),
        );
        (body, faces.seed.face)
    };
    let mut out = std::collections::BTreeMap::new();
    let (na, nb) = (make().0.len(), make().1.len());
    for (i, j) in [(0, 0), (1, 1), (2, 0), (3, 3), (4, 1), (5, 2)] {
        let (a, b) = make();
        let (a, b) = (end(&turned(a, i % na)), end(&turned(b, j % nb)));
        for (x, y) in [(&a, &b), (&b, &a)] {
            let bracket = Bracket::open();
            let got = glued_pair_overlap(&x.0, x.1, &y.0, y.1, premise, band());
            let log = bracket.finish();
            let said = match got {
                Ok(o) => format!("{o:?}"),
                Err(ChartRegionError::Escalated(_)) => "Escalated".into(),
                Err(e) => format!("{e:?}"),
            };
            *out.entry(format!("{said}, {} escalated", log.escalations.len()))
                .or_default() += 1;
        }
    }
    out
}

/// Red at the reviewed head: 4 of 12 ways answer `TouchingBoundary` with
/// nothing escalated, though the member `g = 1e-3` is `PositiveArea`. A run
/// walked the same way is taken for a proof that the interiors meet, which a
/// needle thinner than the band is not, and it answers past the lap.
#[test]
fn review_red_a_needle_answers_past_a_lap_in_silence() {
    let member = door(|| needled_apart(1e-3), CarrierPremise::Decided);
    assert!(
        member.keys().all(|k| k.starts_with("PositiveArea")),
        "{member:?}"
    );
    let leaf = symbolically(|| door(|| needled_apart(over(-1e-3, 1e-3)), CarrierPremise::Decided));
    assert!(
        leaf.keys().all(|k| !k.ends_with(", 0 escalated")),
        "{leaf:?}"
    );
}

/// Red at the reviewed head, green on main: every member is `Empty`, the box
/// `TouchingBoundary`, with nothing escalated.
#[test]
fn review_red_a_box_reads_a_shallow_touch_as_its_members_do() {
    let leaf = symbolically(|| door(|| shallow(over(-1e-3, 1e-3)), CarrierPremise::Decided));
    for g in [-1e-3, 0.0, 1e-3] {
        let member = door(|| shallow(g), CarrierPremise::Decided);
        assert!(
            leaf == member || leaf.keys().all(|k| !k.ends_with(", 0 escalated")),
            "{leaf:?} {member:?}"
        );
    }
}

/// Red at the reviewed head and on main: `Escalated` 10 ways and
/// `TouchingBoundary` 2, on where the loops start.
#[test]
fn review_red_a_proven_meeting_does_not_turn_on_a_loops_start() {
    let near = 3.0 * band().zero();
    let said = door(|| crossed(near), CarrierPremise::InBand);
    assert_eq!(said.len(), 1, "{said:?}");
}

/// Red at the reviewed head, green on main: a shared run decided longer than
/// the band is asked again at its middle, half as far from its ends.
#[test]
fn review_red_a_shared_run_decided_long_is_read() {
    for k in [11.0, 15.0, 19.0, 21.0] {
        let y = 1.0 - k * band().zero();
        let said = every_way(
            || {
                (
                    lift::<f64>(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]),
                    lift(&[(1.0, y), (2.0, y), (2.0, 3.0), (1.0, 3.0)]),
                )
            },
            true,
        );
        assert!(
            said.keys().all(|k| *k == ("Touching", false)),
            "{k} zeros: {said:?}"
        );
    }
}
