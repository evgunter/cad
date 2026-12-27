//! **Every point of the face in a cell is in the rectangle that presents it,
//! and a cell read empty holds none.** Random rectilinear faces on a cylinder,
//! slots and holes among them, their lines and their corners enclosed at random
//! about the values the face really has. Each cell's reading is held against
//! that face, rectangle by rectangle.
//!
//! Before them, the faces that such a search found, each built by hand.

use super::*;
use test_utils::fuzz;

/// The most places along an axis a random face has.
const GRID: usize = 5;

/// A face by its values and the boundary a lift would hold of it.
struct Truth {
    /// The places its corners take on each axis, in order.
    at: [Vec<f64>; 2],
    /// Whether the face holds the rectangle from place `i`, `j` to the next.
    on: [[bool; GRID]; GRID],
    boundary: Boundary,
}

/// The ring of `corners`, the face on its left, as edges from the key `first`
/// up. `lines[i]` encloses the line of the edge from corner `i`, and
/// `ends[i]` the corner, one enclosure for both edges there. `None` where an
/// edge's ends do not certify which way it runs.
fn ring(
    first: u64,
    corners: &[(f64, f64)],
    lines: &[Interval],
    ends: &[(Interval, Interval)],
) -> Option<Vec<Rim>> {
    let (s, n) = (cylinder(), corners.len());
    (0..n)
        .map(|i| {
            let j = (i + 1) % n;
            let held = if corners[i].0 == corners[j].0 {
                Axis::U
            } else {
                Axis::V
            };
            let along = |p: (Interval, Interval)| if held == Axis::U { p.1 } else { p.0 };
            let place = |p: (f64, f64)| if held == Axis::U { p.1 } else { p.0 };
            let forward = place(corners[i]) < place(corners[j]);
            let (a, z) = if forward { (i, j) } else { (j, i) };
            let (lo, hi) = (along(ends[a]), along(ends[z]));
            if certified_hi(lo) >= certified_lo(hi) {
                return None;
            }
            let key = |k: usize| first + k as u64;
            let mut e = rim(key(i), [key(a), key(z)], held, 0.0, (0.0, 0.0), (0.0, 0.0));
            let u = &mut e.uses[0];
            u.iso.as_mut().unwrap().at = lines[i];
            u.image = Some([a, z].map(|k| Point2::new(ends[k].0, ends[k].1)));
            u.plus = forward;
            e.arc = Some(RunEdge::new(
                match held {
                    Axis::U => {
                        Curve3::line(s.eval(lines[i], iv0(0.0)), geom_core::UnitVec3::exact_z())
                    }
                    Axis::V => Curve3::circle(
                        Point3::new(iv0(0.0), iv0(0.0), lines[i]),
                        Vec3::new(iv0(0.0), iv0(0.0), iv0(1.0)),
                        geom_core::Size::fixture(iv0(1.0)),
                        Vec3::new(iv0(1.0), iv0(0.0), iv0(0.0)),
                    ),
                },
                (lo, hi),
            ));
            Some(e)
        })
        .collect()
}

/// The boundary of `edges`, their corners' places in `ends`, keys from 1 up,
/// and the extent they reach.
fn bounded(edges: Vec<Rim>, ends: &[(Interval, Interval)]) -> Boundary {
    let s = cylinder();
    let mut b = staircase(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);
    b.edges = edges;
    let wide = |x: &dyn Fn(&(Interval, Interval)) -> Interval| {
        ends.iter().map(x).fold((f64::MAX, f64::MIN), |(a, z), x| {
            (a.min(certified_lo(x)), z.max(certified_hi(x)))
        })
    };
    b.extent = Some([wide(&|p| p.0), wide(&|p| p.1)]);
    for (i, p) in ends.iter().enumerate() {
        b.vertices.insert(vertex(1 + i as u64), s.eval(p.0, p.1));
    }
    b.with_tier_3_read()
}

/// The edges of `b` that the cell's ball does not clear.
fn listed(b: &Boundary, cell: ChartRect) -> Vec<usize> {
    let ball = chart_ball(&cylinder(), cell.0, cell.1);
    (0..b.edges.len())
        .filter(|&i| !ball.clear_of_edge(b.edges[i].arc.as_ref().unwrap(), StopError::Band, band()))
        .collect()
}

/// A random face: a connected part of a grid of up to five places a side, with
/// no corner of two parts meeting at a point.
fn random_face(r: &mut fuzz::Rng) -> Option<Truth> {
    let g = 2 + r.below(GRID - 1);
    let fill = r.range(0.5, 0.95);
    let mut drawn = [[false; GRID]; GRID];
    for row in drawn.iter_mut().take(g) {
        for c in row.iter_mut().take(g) {
            *c = r.unit() < fill;
        }
    }
    let on = |m: &[[bool; GRID]; GRID], i: isize, j: isize| {
        let at = |k: isize| usize::try_from(k).ok().filter(|&k| k < g);
        at(i).zip(at(j)).is_some_and(|(i, j)| m[i][j])
    };
    let first = (0..g * g).find(|&k| drawn[k / g][k % g])?;
    let mut face = [[false; GRID]; GRID];
    let mut todo = vec![((first / g) as isize, (first % g) as isize)];
    while let Some((i, j)) = todo.pop() {
        if on(&drawn, i, j) && !on(&face, i, j) {
            face[i as usize][j as usize] = true;
            todo.extend([(i, j + 1), (i + 1, j), (i, j - 1), (i - 1, j)]);
        }
    }
    let n = g as isize;
    for (i, j) in (0..=n).flat_map(|i| (0..=n).map(move |j| (i, j))) {
        let around = [(i - 1, j - 1), (i, j - 1), (i, j), (i - 1, j)].map(|(i, j)| on(&face, i, j));
        if around[0] == around[2] && around[1] == around[3] && around[0] != around[1] {
            return None;
        }
    }
    let eps = band().zero();
    let steps = [0.25, 0.25, 0.1, 0.02, 1e-3, 30.0 * eps, 6.0 * eps];
    let start = [0.0, 0.0, 5.6, 6.1, -0.3][r.below(5)];
    let mut places = |from: f64| {
        let mut v = vec![from];
        for _ in 0..g {
            v.push(v[v.len() - 1] + steps[r.below(steps.len())]);
        }
        v
    };
    let at = [places(start), places(0.0)];
    // Unit steps with the face on the left, then the rings they make.
    let mut next: BTreeMap<(isize, isize), (isize, isize)> = BTreeMap::new();
    for (i, j) in (0..n).flat_map(|i| (0..n).map(move |j| (i, j))) {
        if on(&face, i, j) {
            for (beside, from, to) in [
                ((i, j - 1), (i, j), (i + 1, j)),
                ((i + 1, j), (i + 1, j), (i + 1, j + 1)),
                ((i, j + 1), (i + 1, j + 1), (i, j + 1)),
                ((i - 1, j), (i, j + 1), (i, j)),
            ] {
                if !on(&face, beside.0, beside.1) {
                    next.insert(from, to);
                }
            }
        }
    }
    let widths = [
        0.0,
        1e-13,
        0.3 * eps,
        1.5 * eps,
        3.0 * eps,
        5.0 * eps,
        1e-6,
        1e-3,
        0.02,
        0.1,
    ];
    // A third of the faces hold no enclosure wider than a joint, and a third
    // no corner wider than the lines it is on.
    let kind = r.below(3);
    let widths = if kind == 0 { &widths[..5] } else { &widths[..] };
    let mut about = |x: f64, p: f64| {
        if r.unit() > p {
            return iv0(x);
        }
        let w = widths[r.below(widths.len())];
        let below = [0.0, 0.5, 1.0][r.below(3)] * w;
        Interval::from_bounds(x - below, x + (w - below))
    };
    let hull = |a: Interval, c: Interval| {
        Interval::from_bounds(
            certified_lo(a).min(certified_lo(c)),
            certified_hi(a).max(certified_hi(c)),
        )
    };
    let (mut edges, mut ends) = (Vec::new(), Vec::new());
    while let Some((&from, _)) = next.iter().next() {
        let mut steps = vec![from];
        let mut to = next.remove(&from)?;
        while to != from {
            steps.push(to);
            to = next.remove(&to)?;
        }
        let k = steps.len();
        let turns = |i: usize| {
            let (a, c, d) = (steps[(i + k - 1) % k], steps[i], steps[(i + 1) % k]);
            (c.0 - a.0, c.1 - a.1) != (d.0 - c.0, d.1 - c.1)
        };
        let ring_at: Vec<(f64, f64)> = (0..k)
            .filter(|&i| turns(i))
            .map(|i| (at[0][steps[i].0 as usize], at[1][steps[i].1 as usize]))
            .collect();
        let k = ring_at.len();
        let holds_u = |i: usize| ring_at[i].0 == ring_at[(i + 1) % k].0;
        let lines: Vec<Interval> = (0..k)
            .map(|i| {
                let p = ring_at[i];
                about(if holds_u(i) { p.0 } else { p.1 }, 0.35)
            })
            .collect();
        let here: Vec<(Interval, Interval)> = (0..k)
            .map(|i| {
                let (before, after) = (lines[(i + k - 1) % k], lines[i]);
                let (u, v) = if holds_u(i) {
                    (after, before)
                } else {
                    (before, after)
                };
                if kind == 1 {
                    return (u, v);
                }
                let p = ring_at[i];
                (hull(u, about(p.0, 0.3)), hull(v, about(p.1, 0.3)))
            })
            .collect();
        edges.extend(ring(1 + ends.len() as u64, &ring_at, &lines, &here)?);
        ends.extend(here);
    }
    Some(Truth {
        at,
        on: face,
        boundary: bounded(edges, &ends),
    })
}

/// A random cell, its sides mostly at a place or a bound of `t`'s. `None` for
/// one with no width.
fn random_cell(t: &Truth, r: &mut fuzz::Rng) -> Option<ChartRect> {
    let eps = band().zero();
    let mut span = |axis: Axis| {
        let mut bounds = t.at[axis.index()].clone();
        for u in t.boundary.edges.iter().flat_map(|e| &e.uses) {
            let iso = u.iso.unwrap();
            if iso.held == axis {
                bounds.extend([certified_lo(iso.at), certified_hi(iso.at)]);
            }
            for p in u.image.unwrap() {
                let x = if axis == Axis::U { p.x } else { p.y };
                bounds.extend([certified_lo(x), certified_hi(x)]);
            }
        }
        let mut one = || {
            let x = bounds[r.below(bounds.len())];
            if r.unit() < 0.7 {
                x
            } else {
                x + (r.unit() - 0.5) * [2.0 * eps, 1e-6, 1e-3, 0.1][r.below(4)]
            }
        };
        let (a, c) = (one(), one());
        (a.min(c), a.max(c))
    };
    let (u, v) = (span(Axis::U), span(Axis::V));
    (u.1 - u.0 >= 1e-12 && v.1 - v.0 >= 1e-12).then_some((u, v))
}

/// The part of `t`'s face in `cell` and in neither `kept` nor a joint: the
/// widest one's two widths. A joint is a box that an edge's end is read in, no
/// larger than [`JointEnd`] concedes, and what it gives up lies in it along both
/// axes.
fn left_out(t: &Truth, cell: ChartRect, kept: Option<ChartRect>) -> Option<(f64, f64)> {
    let s = cylinder();
    let joints: Vec<ChartRect> = t
        .boundary
        .edges
        .iter()
        .flat_map(|e| e.ends.into_iter().zip(e.uses[0].image.unwrap()))
        .map(|(v, p)| (v, (span_of(p.x), span_of(p.y))))
        .filter(|&(v, end)| JointEnd::of(&s, v, end, band()).is_some())
        .map(|(_, end)| end)
        .collect();
    let cuts = |axis: Axis| {
        let (lo, hi) = axis.of(cell);
        let bounds = joints.iter().copied().chain(kept);
        let mut v: Vec<f64> = t.at[axis.index()]
            .iter()
            .copied()
            .chain(bounds.map(|k| axis.of(k)).flat_map(|(a, z)| [a, z]))
            .filter(|&x| lo < x && x < hi)
            .chain([lo, hi])
            .collect();
        v.sort_by(f64::total_cmp);
        v
    };
    let place = |axis: Axis, x: f64| {
        t.at[axis.index()]
            .windows(2)
            .position(|w| w[0] < x && x < w[1])
    };
    let (us, vs) = (cuts(Axis::U), cuts(Axis::V));
    us.windows(2)
        .flat_map(|w| vs.windows(2).map(move |h| (w, h)))
        // A rounding of the chart's own.
        .filter(|(w, h)| w[1] - w[0] > 1e-13 && h[1] - h[0] > 1e-13)
        .filter(|(w, h)| {
            let (x, y) = (0.5 * (w[0] + w[1]), 0.5 * (h[0] + h[1]));
            let face = place(Axis::U, x)
                .zip(place(Axis::V, y))
                .is_some_and(|(i, j)| t.on[i][j]);
            let held = |(p, q): ChartRect| p.0 < x && x < p.1 && q.0 < y && y < q.1;
            face && !kept.into_iter().chain(joints.iter().copied()).any(held)
        })
        .map(|(w, h)| (w[1] - w[0], h[1] - h[0]))
        .max_by(|a, b| a.0.max(a.1).total_cmp(&b.0.max(b.1)))
}

/// What twelve cells of each of `faces` random faces are read as: how many
/// empty, how many presented, and each that leaves some of the face out.
fn search(r: &mut fuzz::Rng, faces: usize) -> (usize, usize, Vec<String>) {
    let s = cylinder();
    let (mut empty, mut presented, mut wrong) = (0, 0, Vec::new());
    for face in 0..faces {
        let Some(t) = random_face(r) else { continue };
        for _ in 0..12 {
            let Some(cell) = random_cell(&t, r) else {
                continue;
            };
            let local = listed(&t.boundary, cell);
            // Some of them shared with the other face, and their vertices.
            let share = [0.0, 0.5][r.below(2)];
            let near: Vec<usize> = local.iter().copied().filter(|_| r.unit() < share).collect();
            let vertices: BTreeSet<VertexKey> = near
                .iter()
                .flat_map(|&e| t.boundary.edges[e].ends)
                .collect();
            let vertices: Vec<VertexKey> = vertices.into_iter().collect();
            let kept = match presented_near(&s, &t.boundary, &local, (&near, &vertices), cell, read)
            {
                Read::Vacuous => {
                    empty += 1;
                    None
                }
                Read::Of(x, y) => {
                    presented += 1;
                    Some((x, y))
                }
                _ => continue,
            };
            if let Some((dx, dy)) = left_out(&t, cell, kept) {
                wrong.push(format!(
                    "face {face}, cell {cell:?}, shared {near:?} of {local:?}: read as {kept:?}, \
                     {dx:.2e} by {dy:.2e} of the face left out"
                ));
            }
        }
    }
    (empty, presented, wrong)
}

/// **No point of a face is left out of what presents its cell**, but in a
/// joint. Red if a cell is read empty by an edge that may stop short of it, or
/// a joint far from a cell covers its side, or a clip cuts off what a line
/// facing it bounds.
#[test]
fn every_point_of_a_face_is_in_what_presents_its_cell() {
    let mut r = fuzz::pinned("presented_face", 0x5eed_0000_0000_0002);
    let (empty, presented, wrong) = search(&mut r, fuzz::scaled(400));
    assert!(wrong.is_empty(), "{} wrong: {wrong:#?}", wrong.len());
    assert!(empty > 200 && presented > 200, "{empty} and {presented}");
}

/// [`every_point_of_a_face_is_in_what_presents_its_cell`] over more faces.
#[test]
fn every_point_of_many_faces_is_in_what_presents_its_cell() {
    let mut r = fuzz::start("presented_faces");
    let (empty, presented, wrong) = search(&mut r, fuzz::scaled(60_000));
    println!("{empty} read empty, {presented} presented");
    let some = &wrong[..wrong.len().min(8)];
    assert!(wrong.is_empty(), "{} wrong: {some:#?}", wrong.len());
}
