//! **Every point of the face in a cell is in the rectangle that presents it,
//! and a cell read empty holds none.** Random rectilinear faces on a cylinder,
//! slots and holes among them, some all the way round it, their lines and their
//! corners enclosed at random about the values the face really has, or each corner
//! read by its two edges at two places a joint may part them by. Each cell's reading is held against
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
    /// The face goes round the turn: its last place on `u` is its first.
    winds: bool,
    /// Each edge has its own reading of a corner, within `2ε` of it.
    parted: bool,
    boundary: Boundary,
}

/// Where an edge's end is read in the chart.
type End = (Interval, Interval);

/// The ring of edges on `lines`, each with the axis it holds, from the key
/// `first` up, on `s`. `ends[i]` is what edge `i` reads its own two corners at,
/// the first one its first. `None` where an edge's ends do not certify which
/// way it runs.
fn ring(
    s: &Surface<Interval>,
    first: u64,
    lines: &[(Axis, Interval)],
    ends: &[[End; 2]],
) -> Option<Vec<Rim>> {
    let n = lines.len();
    (0..n)
        .map(|i| {
            let (held, line) = lines[i];
            let along = |p: End| if held == Axis::U { p.1 } else { p.0 };
            let forward = mid(along(ends[i][0])) < mid(along(ends[i][1]));
            let (a, z) = if forward { (0, 1) } else { (1, 0) };
            let (lo, hi) = (along(ends[i][a]), along(ends[i][z]));
            if certified_hi(lo) >= certified_lo(hi) {
                return None;
            }
            let key = |k: usize| first + ((i + k) % n) as u64;
            let own = first + i as u64;
            let mut e = rim(own, [key(a), key(z)], held, 0.0, (0.0, 0.0), (0.0, 0.0));
            let u = &mut e.uses[0];
            u.iso.as_mut().unwrap().at = line;
            u.image = Some([a, z].map(|k| Point2::new(ends[i][k].0, ends[i][k].1)));
            u.plus = forward;
            e.arc = Some(RunEdge::new(line_of(s, held, line), (lo, hi)));
            Some(e)
        })
        .collect()
}

/// The curve of the line `at` of `s`, held on `held`, its parameter the chart's.
fn line_of(s: &Surface<Interval>, held: Axis, at: Interval) -> Curve3<Interval> {
    let circle = |centre, axis, radius, from| {
        Curve3::circle(centre, axis, geom_core::Size::fixture(radius), from)
    };
    let (sin, cos) = (at.sin(), at.cos());
    match (s, held) {
        (Surface::Cylinder { .. }, Axis::U) => {
            Curve3::line(s.eval(at, iv0(0.0)), geom_core::UnitVec3::exact_z())
        }
        (Surface::Cylinder { .. }, Axis::V) => circle(origin() + ez() * at, ez(), iv0(1.0), ex()),
        (Surface::Torus { .. }, Axis::U) => {
            let out = Vec3::new(cos, sin, iv0(0.0));
            let across = Vec3::new(sin, -cos, iv0(0.0));
            circle(origin() + out * iv0(2.0), across, iv0(TUBE), out)
        }
        (Surface::Torus { .. }, Axis::V) => circle(
            origin() + ez() * (iv0(TUBE) * sin),
            ez(),
            iv0(2.0) + iv0(TUBE) * cos,
            ex(),
        ),
        _ => unreachable!("a cylinder or a torus"),
    }
}

/// The torus's tube's radius: `v` is a quarter as many metres.
const TUBE: f64 = 0.25;

/// The boundary of `edges`, their corners' places in `ends`, keys from 1 up,
/// and the extent the edges reach.
fn bounded(s: &Surface<Interval>, edges: Vec<Rim>, ends: &[End]) -> Boundary {
    let mut b = staircase(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);
    let wide = |x: fn(&Point2<Interval>) -> Interval| {
        edges
            .iter()
            .flat_map(|e| e.uses[0].image.unwrap())
            .map(|p| x(&p))
            .fold((f64::MAX, f64::MIN), |(a, z), x| {
                (a.min(certified_lo(x)), z.max(certified_hi(x)))
            })
    };
    let (u, v) = (wide(|p| p.x), wide(|p| p.y));
    // Round the turn, the canonical one from its first place.
    let u = if u.1 - u.0 < TURN - 1e-3 {
        u
    } else {
        (u.0, u.0 + 6.3)
    };
    b.extent = Some([u, v]);
    b.edges = edges;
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

/// The face inside the ring of `corners`, its lines exact and its corner
/// `wide.0` read in the box `wide.1` by both its edges.
fn by_hand(corners: &[(f64, f64)], wide: (usize, End)) -> Truth {
    let n = corners.len();
    let mut ends: Vec<End> = corners.iter().map(|p| (iv0(p.0), iv0(p.1))).collect();
    ends[wide.0] = wide.1;
    let lines: Vec<(Axis, Interval)> = (0..n)
        .map(|i| {
            let (p, q) = (corners[i], corners[(i + 1) % n]);
            if p.0 == q.0 {
                (Axis::U, iv0(p.0))
            } else {
                (Axis::V, iv0(p.1))
            }
        })
        .collect();
    let own: Vec<[End; 2]> = (0..n).map(|i| [ends[i], ends[(i + 1) % n]]).collect();
    let places = |x: fn(&(f64, f64)) -> f64| {
        let mut v: Vec<f64> = corners.iter().map(x).collect();
        v.sort_by(f64::total_cmp);
        v.dedup();
        v
    };
    let at = [places(|p| p.0), places(|p| p.1)];
    let mut on = [[false; GRID]; GRID];
    for (i, w) in at[0].windows(2).enumerate() {
        for (j, h) in at[1].windows(2).enumerate() {
            let (x, y) = (0.5 * (w[0] + w[1]), 0.5 * (h[0] + h[1]));
            let above = (0..n).filter(|&k| {
                let (p, q) = (corners[k], corners[(k + 1) % n]);
                p.1 == q.1 && p.1 > y && (p.0 < x) != (q.0 < x)
            });
            on[i][j] = above.count() % 2 == 1;
        }
    }
    let s = cylinder();
    let edges = ring(&s, 1, &lines, &own).expect("each edge's way is certain");
    Truth {
        at,
        on,
        winds: false,
        parted: false,
        boundary: bounded(&s, edges, &ends),
    }
}

/// What `cell` of `t`'s face is read as, the edges `near` shared, and what of
/// the face that leaves out.
fn read_in(t: &Truth, cell: ChartRect, near: &[usize]) -> (Read, Option<(f64, f64)>) {
    let b = &t.boundary;
    read_on(t, b, &listed(b, cell), cell, near, 0.0)
}

/// [`read_in`] by the boundary `b` of `t`'s face and the edges `local` of it,
/// on the cell's copy `turns` on.
fn read_on(
    t: &Truth,
    b: &Boundary,
    local: &[usize],
    cell: ChartRect,
    near: &[usize],
    turns: f64,
) -> (Read, Option<(f64, f64)>) {
    let on = |(lo, hi): (f64, f64), n: f64| (lo + n * TURN, hi + n * TURN);
    let there = (on(cell.0, turns), cell.1);
    let ends: BTreeSet<VertexKey> = near.iter().flat_map(|&e| b.edges[e].ends).collect();
    let ends: Vec<VertexKey> = ends.into_iter().collect();
    let got = presented_near(&cylinder(), b, local, (near, &ends), there, read);
    let lost = match got {
        Read::Vacuous => left_out(t, cell, None),
        Read::Of(x, y) => left_out(t, cell, Some((on(x, -turns), y))),
        _ => None,
    };
    (got, lost)
}

/// `cell` holds some of `t`'s face, and is read neither empty nor as less than
/// the face there.
fn assert_full(t: &Truth, cell: ChartRect, what: &str) {
    assert!(
        left_out(t, cell, None).is_some(),
        "{what}: some of the face"
    );
    let (got, lost) = read_in(t, cell, &[]);
    assert!(got != Read::Vacuous && lost.is_none(), "{what}: {got:?}");
}

/// The widths a corner is enclosed by in the rows below: a joint's, and more.
fn widths() -> [f64; 5] {
    let eps = band().zero();
    [eps, 3.0 * eps, 5.0 * eps, 1e-3, 0.1]
}

/// **A cell beside an edge's wide end is not empty by it.** Left of the ruling
/// `u = ½` the face is whole; right of it a slot, a fifth of `w` high, is cut out
/// over `v = 0.4`. The slot's upper edge starts on the ruling, at a corner read
/// `w` wide to the left, over a cell below the slot that is full of the face.
/// Red if an edge covers its end's whole enclosure, or runs on past the corner
/// the way it leaves it.
#[test]
fn a_cell_beside_an_edges_wide_end_is_not_empty_by_it() {
    for w in widths() {
        let (low, high) = (0.4, 0.4 + 0.2 * w);
        let corners = [
            (0.0, 0.0),
            (1.2, 0.0),
            (1.2, low),
            (0.5, low),
            (0.5, high),
            (1.0, high),
            (1.0, 1.0),
            (0.0, 1.0),
        ];
        let t = by_hand(
            &corners,
            (4, (Interval::from_bounds(0.5 - w, 0.5), iv0(high))),
        );
        for part in [1.0, 0.9, 0.5] {
            let cell = ((0.5 - part * w, 0.5), (low - 0.5 * w, low));
            assert_full(&t, cell, &format!("{w:e}, {part}"));
        }
    }
}

/// **A cell inside a convex corner's wide enclosure is not empty by the corner's
/// edge run on.** Two slots meet: one up from `v = 0.4` between `u = 0.45` and
/// the ruling `u = ½`, one along from there under `v = 0.41`. The corner they
/// go round is read a tenth wide to the left, over the part of the face left of
/// both. Red if the edge along the second slot covers what is left of its
/// corner, off the first slot's face side.
#[test]
fn a_cell_inside_a_convex_corners_wide_enclosure_is_not_empty_by_its_edge() {
    let corners = [
        (0.0, 0.0),
        (1.0, 0.0),
        (1.0, 0.4),
        (0.45, 0.4),
        (0.45, 0.8),
        (0.5, 0.8),
        (0.5, 0.41),
        (1.0, 0.41),
        (1.0, 1.0),
        (0.0, 1.0),
    ];
    let t = by_hand(&corners, (6, (Interval::from_bounds(0.4, 0.5), iv0(0.41))));
    let cell = ((0.41, 0.44), (0.1, 0.4));
    assert_full(&t, cell, "in the enclosure");
}

/// **What a joint gives up lies in it both ways**: the face is the rectangle
/// less its lower left quarter, the reflex corner read `h` high, above its value
/// or below it. A cell no higher than that and two or four tenths wide is full
/// of the face, or half full. Shared, the edge down from the corner is not a side
/// of the first; and it may run through the second, which is not empty. Red if
/// a cell's height alone is held to the joint's, at either.
#[test]
fn a_joint_gives_up_no_strip_longer_than_itself() {
    let eps = band().zero();
    let corners = [
        (0.0, 0.5),
        (0.5, 0.5),
        (0.5, 0.0),
        (1.0, 0.0),
        (1.0, 1.0),
        (0.0, 1.0),
    ];
    for h in [0.5 * eps, 2.0 * eps, 3.5 * eps] {
        let high = by_hand(
            &corners,
            (1, (iv0(0.5), Interval::from_bounds(0.5, 0.5 + h))),
        );
        let cell = ((0.1, 0.5), (0.5 + 0.6 * h, 0.5 + h));
        assert_eq!(read_in(&high, cell, &[1]).1, None, "{h:e}, above");
        let low = by_hand(
            &corners,
            (1, (iv0(0.5), Interval::from_bounds(0.5 - h, 0.5))),
        );
        let cell = ((0.3, 0.7), (0.5 - 0.8 * h, 0.5 - 0.2 * h));
        assert_full(&low, cell, &format!("{h:e}, below"));
    }
}

/// **A cell full of the face is not empty by the gap between two readings of a
/// vertex.** A wall goes all the way round, with a notch in its top from `u = 1`
/// to `u = 1 + g`, its bottom at `v = ½`. The top's loop closes at the notch's
/// corner `(1 + g, ½)`, which the edge up from there reads below `½`, by a
/// rounding or by as much as two readings may part. The cell is left of the notch
/// and under the line of its bottom, and is full of the face. For that gap alone it
/// is past the edge; and the edge that faces it, up from `(1, ½)`, reaches none of
/// it. That one may be read above `½` as far, and the cell be as much higher. On a
/// torus the gap is four times as long in the chart as in metres. Red if
/// a stretch of an edge of any length reads a cell as empty, or one longer than one
/// joint, or longer in the chart alone.
#[test]
fn a_cell_beside_a_closing_joints_gap_is_not_empty() {
    let eps = band().zero();
    let torus = Surface::Torus {
        frame: geom::Frame::new(origin(), ez(), ex()),
        ring: geom::RingTorus::fixture(iv0(2.0), iv0(TUBE), geom_core::Tol::witness()),
    };
    let gaps = [
        (0.0, 0.0),
        (1.2e-16, 0.0),
        (1e-12, 0.0),
        (3.999 * eps, 0.0),
        (2.05 * eps, 2.05 * eps),
        (3.999 * eps, 3.999 * eps),
    ];
    for (s, metres) in [(cylinder(), 1.0), (torus, TUBE)] {
        for (g, (down, up)) in [0.05, 1e-3].iter().flat_map(|g| gaps.map(|by| (g, by))) {
            let (a, b) = (1.0, 1.0 + g);
            let (low, high) = (0.5 - down / metres, 0.5 + up / metres);
            let p = |u: f64, v: f64| (iv0(u), iv0(v));
            let line = |held, at| (held, iv0(at));
            let top = [
                line(Axis::V, 1.0),
                line(Axis::U, b),
                line(Axis::V, 0.5),
                line(Axis::U, a),
            ];
            let round = a + TURN;
            let ends = [
                [p(round, 1.0), p(b, 1.0)],
                [p(b, 1.0), p(b, low)],
                [p(b, 0.5), p(a, 0.5)],
                [p(a, high), p(a, 1.0)],
            ];
            let mut edges = ring(&s, 1, &top, &ends).expect("the top's loop");
            let under = [line(Axis::V, 0.0), line(Axis::V, 0.0)];
            let ends = [[p(0.0, 0.0), p(3.0, 0.0)], [p(3.0, 0.0), p(TURN, 0.0)]];
            edges.extend(ring(&s, 5, &under, &ends).expect("the bottom's"));
            let corners = [
                (round, 1.0),
                (b, 1.0),
                (b, 0.5),
                (a, 0.5),
                (0.0, 0.0),
                (3.0, 0.0),
            ];
            let bound = bounded(&s, edges, &corners.map(|(u, v)| p(u, v)));
            for (w, h) in [(0.5, 0.01), (0.1, 0.1), (0.05, 0.002), (0.02, 0.01)] {
                let cell = ((a - w, a), (0.5 - h, high));
                let ball = chart_ball(&s, cell.0, cell.1);
                let mut local = Local::of(&bound, ball, band()).edges;
                // The notch's far edge, whether or not the ball reaches it.
                if !local.contains(&1) {
                    local.push(1);
                }
                let got = presented_near(&s, &bound, &local, (&[], &[]), cell, read);
                assert_ne!(
                    got,
                    Read::Vacuous,
                    "{g:e}, {down:e} and {up:e}, {w} by {h}, {metres}"
                );
            }
        }
    }
}

/// How a hand-built face is laid in the chart: as it is stated, or with one axis
/// turned about, or the two axes changed over. The last two turn it over.
#[derive(Clone, Copy, Debug)]
enum Laid {
    AsStated,
    Mirrored,
    Changed,
}

impl Laid {
    fn at(self, (u, v): (f64, f64)) -> (f64, f64) {
        match self {
            Self::AsStated => (u, v),
            Self::Mirrored => (2.0 - u, v),
            Self::Changed => (v, u),
        }
    }

    /// The face inside `corners`, the line `u = x` for each `(x, by)` of `wide`, and
    /// the ends on it, enclosed `by` either way.
    fn face(self, corners: &[(f64, f64)], wide: &[(f64, f64)]) -> Boundary {
        let mut at: Vec<_> = corners.iter().map(|&p| self.at(p)).collect();
        if !matches!(self, Self::AsStated) {
            at.reverse();
        }
        let held = if matches!(self, Self::Changed) {
            Axis::V
        } else {
            Axis::U
        };
        let lines: Vec<(f64, f64)> = wide
            .iter()
            .map(|&(x, by)| (held.of(self.at((x, 0.0))), by))
            .collect();
        let read = |x: Interval| {
            let x = mid(x);
            lines
                .iter()
                .find(|l| l.0 == x)
                .map_or(iv0(x), |&(_, by)| Interval::from_bounds(x - by, x + by))
        };
        let mut b = staircase(&at);
        for u in b.edges.iter_mut().flat_map(|e| &mut e.uses) {
            let iso = u.iso.as_mut().unwrap();
            if iso.held == held {
                iso.at = read(iso.at);
            }
            for p in u.image.as_mut().unwrap() {
                match held {
                    Axis::U => p.x = read(p.x),
                    Axis::V => p.y = read(p.y),
                }
            }
        }
        let reach = |axis: Axis| {
            let x = at.iter().map(|&p| axis.of(p));
            (
                x.clone().fold(f64::MAX, f64::min),
                x.fold(f64::MIN, f64::max),
            )
        };
        b.extent = Some([reach(Axis::U), reach(Axis::V)]);
        b
    }

    fn cell(self, (u, v): ChartRect) -> ChartRect {
        let (p, q) = (self.at((u.0, v.0)), self.at((u.1, v.1)));
        let order = |a: f64, z: f64| (a.min(z), a.max(z));
        (order(p.0, q.0), order(p.1, q.1))
    }
}

const LAID: [Laid; 3] = [Laid::AsStated, Laid::Mirrored, Laid::Changed];

/// What `cell` of the face `b` is read as, every edge listed and `near` shared.
fn read_whole(b: &Boundary, near: &[usize], cell: ChartRect) -> Read {
    let every: Vec<usize> = (0..b.edges.len()).collect();
    presented_near(&cylinder(), b, &every, (near, &[]), cell, read)
}

/// The face of two arms: one ends at `u = 1` over `v` from a half, and `gap` past it
/// another comes all the way down beside it, `tongue` wide.
fn two_arms(gap: f64, tongue: f64) -> [(f64, f64); 10] {
    let (near, far) = (1.0 + gap, 1.0 + gap + tongue);
    [
        (0.0, 0.0),
        (far, 0.0),
        (far, 1.0),
        (near, 1.0),
        (near, 0.1),
        (0.3, 0.1),
        (0.3, 0.5),
        (1.0, 0.5),
        (1.0, 1.0),
        (0.0, 1.0),
    ]
}

/// **A part of the face past a line facing a clip, and inside the clip's own
/// enclosure, is in what presents the cell, and on no one side of the clip**
/// ([`Behind`]): of [`two_arms`], the arm's end `u = 1` enclosed `by` either way and
/// the other arm's near line twice as widely, so that a cell lies across both. One
/// across the arm's foot, `v = ½`, would lose the other arm below it. One above the
/// foot, with the arm's end shared, would say that all of the face there is on the
/// arm's side of that end. Neither is presented. The second arm is from `ε` wide to
/// many times the cell. Red if a line that reaches across the cell is taken to have
/// none of the face behind it.
#[test]
fn an_arm_inside_a_lines_enclosure_is_on_neither_side_of_it() {
    let eps = band().zero();
    let mut wrong = Vec::new();
    for by in [1e3 * eps, 1e-3, 0.02] {
        for tongue in [eps, 30.0 * eps, 0.3 * by, 0.3] {
            let gap = 0.2 * tongue.min(0.3 * by);
            for laid in LAID {
                let what = format!("{laid:?}, {by:e} enclosed, {tongue:e} wide");
                let wide = [(1.0, by), (1.0 + gap, 2.0 * by)];
                let b = laid.face(&two_arms(gap, tongue), &wide);
                let end = b.edges.iter().position(|e| {
                    let at = |x: f64, y: f64| laid.at((x, y));
                    let [p, q] = e.uses[0].image.unwrap().map(|p| (mid(p.x), mid(p.y)));
                    [(p, q), (q, p)].contains(&(at(1.0, 0.5), at(1.0, 1.0)))
                });
                let end = [end.expect("the arm's end")];
                for (cell, near) in [
                    (((1.0 - 1.4 * by, 1.0 + 0.9 * by), (0.45, 0.6)), &[][..]),
                    (((1.0 - 0.5 * by, 1.0 + 0.9 * by), (0.6, 0.7)), &end[..]),
                ] {
                    let got = read_whole(&b, near, laid.cell(cell));
                    if got != Read::Local {
                        wrong.push(format!("{what}, shared {near:?}: {got:?}"));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} presented: {wrong:#?}", wrong.len());
}

/// **A side still runs on past a corner to a line with none of the face behind
/// it**: a rectangle's corner, its line on `u` enclosed as widely, and the cell
/// inside that enclosure. Its far side is not behind the line, so the cell is
/// presented up to the line's far bound, and cut at the other. Red if a line whose
/// enclosure holds the cell is refused whatever faces it.
#[test]
fn a_side_runs_on_to_a_wide_line_with_nothing_behind_it() {
    let corners = [(0.0, 0.5), (1.0, 0.5), (1.0, 1.0), (0.0, 1.0)];
    for by in [1e3 * band().zero(), 1e-3, 0.1] {
        for laid in LAID {
            let b = laid.face(&corners, &[(1.0, by)]);
            let u = (1.0 - 1.4 * by, 1.0 + 0.9 * by);
            let want = laid.cell(((u.0, 1.0 + by), (0.5, 0.6)));
            let got = read_whole(&b, &[], laid.cell((u, (0.45, 0.6))));
            let Read::Of(x, y) = got else {
                panic!("{laid:?}, {by:e}: {got:?}");
            };
            for (got, want) in [(x, want.0), (y, want.1)] {
                let off = (got.0 - want.0).abs().max((got.1 - want.1).abs());
                assert!(off < 1e-12, "{laid:?}, {by:e}: {got:?} for {want:?}");
            }
        }
    }
}

/// What the two arms are laid on ([`through_an_arm`]): a surface that a plane meets
/// in two of its lines, the first arm's end `x = 0` and `x = on`, both along `y`.
#[derive(Clone, Copy, Debug)]
enum Round {
    /// The unit cylinder through both.
    Cylinder,
    /// The parabola `z = x·(x − on)/2` swept along `y`, a spline chart whose
    /// parameters are `x` and `y`, laid as said.
    Spline(Laid),
}

impl Round {
    fn laid(self) -> Laid {
        match self {
            Self::Cylinder => Laid::AsStated,
            Self::Spline(laid) => laid,
        }
    }

    fn surface(self, on: f64) -> Surface<Interval> {
        let laid = match self {
            Self::Cylinder => {
                // About `+y`, angles run from `+z` to `+x`: the arm's end is at
                // `−half`, and is the ruling `u = 1`.
                let half = 0.5 * on;
                let centre = Point3::new(iv0(half.sin()), iv0(0.0), iv0(-half.cos()));
                let from = -half - 1.0;
                let start = Vec3::new(iv0(from.sin()), iv0(0.0), iv0(from.cos()));
                let along = Vec3::new(iv0(0.0), iv0(1.0), iv0(0.0));
                return Surface::Cylinder {
                    frame: geom::Frame::new(centre, along, start),
                    radius: geom::Radius::fixture(iv0(1.0), geom_core::Tol::witness()),
                };
            }
            Self::Spline(laid) => laid,
        };
        let knots = |degree: usize| {
            let ends = |x: f64| core::iter::repeat_n(x, degree + 1);
            let all = ends(-1.0).chain(ends(3.0)).collect();
            geom_core::spline::Knots::from(
                geom_core::spline::KnotVector::clamped(all, degree).unwrap(),
            )
            .fixture_at(Interval::from_f64)
        };
        // A control point is the parabola's polar form at two of the domain's ends.
        let point = |(a, b): (f64, f64), y: f64| {
            let (a, b) = match laid {
                Laid::Mirrored => (1.0 - a, 1.0 - b),
                _ => (a - 1.0, b - 1.0),
            };
            let z = 0.5 * (a * b - on * 0.5 * (a + b));
            Point3::new(iv0(0.5 * (a + b)), iv0(y), iv0(z))
        };
        let across = [(-1.0, -1.0), (-1.0, 3.0), (3.0, 3.0)];
        let (points, degrees): (Vec<_>, _) = match laid {
            Laid::Changed => (
                [-1.0, 3.0]
                    .iter()
                    .flat_map(|&y| across.map(|ab| point(ab, y)))
                    .collect(),
                (1, 2),
            ),
            _ => (
                across
                    .iter()
                    .flat_map(|&ab| [-1.0, 3.0].map(|y| point(ab, y)))
                    .collect(),
                (2, 1),
            ),
        };
        let weights = vec![iv0(1.0); points.len()];
        let net = geom::NurbsSurface::new(knots(degrees.0), knots(degrees.1), points, weights);
        Surface::Nurbs(std::sync::Arc::new(net.unwrap()))
    }
}

/// What the pair is read as in one cell each: the face of [`two_arms`] on `round`,
/// its lines enclosed `by` and twice that, and a flat face on the floor that shares
/// the first arm's end and leaves it along `+x`, through the second arm at `x = on`.
/// The cells are over `x`, and over the same stretch along the lines.
fn through_an_arm(round: Round, (gap, on): (f64, f64), by: f64, x: (f64, f64)) -> Outcome {
    let laid = round.laid();
    let flipped = !matches!(laid, Laid::AsStated);
    let crease = crate::EdgeClass::Crease(geom_brep::Convexity::Convex);
    let s = round.surface(on);
    let mut arms = laid.face(&two_arms(gap, 0.3), &[(1.0, by), (1.0 + gap, 2.0 * by)]);
    let along = |p: Point2<Interval>| match laid {
        Laid::Changed => mid(p.x),
        _ => mid(p.y),
    };
    let mut end = None;
    for (i, e) in arms.edges.iter_mut().enumerate() {
        let u = &e.uses[0];
        let iso = u.iso.unwrap();
        let [p, q] = u.image.unwrap();
        if along(p) == along(q) {
            continue;
        }
        let at = mid(iso.at);
        let foot = match iso.held {
            Axis::U => s.eval(iv0(at), iv0(0.0)),
            Axis::V => s.eval(iv0(0.0), iv0(at)),
        };
        let span = (along(p).min(along(q)), along(p).max(along(q)));
        let line = Curve3::line(foot, geom_core::UnitVec3::exact_y());
        e.arc = Some(RunEdge::new(line, (iv0(span.0), iv0(span.1))));
        if at == 1.0 {
            end = Some((i, e.key, e.ends));
        }
    }
    let (i, key, ends) = end.expect("the arm's end");
    let arms = (s, arms.with_tier_3_read().with_class(key, crease));
    // The flat face runs the arm's end the other way, and is seen from the side
    // the arms are.
    let mut flat = [(0.0, 1.0), (0.0, 0.5), (0.1, 0.5), (0.1, 1.0)];
    if flipped {
        flat = [(0.0, 0.5), (0.0, 1.0), (0.1, 1.0), (0.1, 0.5)];
    }
    let mut edges: Vec<Rim> = (0..4)
        .map(|k| segment(20 + k as u64, [30, 31], flat[k], flat[(k + 1) % 4]))
        .collect();
    let corners = [ends[1], ends[0], vertex(32), vertex(33)];
    for (k, e) in edges.iter_mut().enumerate() {
        e.ends = [corners[k], corners[(k + 1) % 4]];
    }
    edges[0].key = key;
    let sense = if flipped {
        geom_brep::FaceSense::AGAINST
    } else {
        geom_brep::FaceSense::ALONG
    };
    let flat = Boundary {
        edges,
        sense,
        loops: [None; 2],
        extent: None,
        facts: None,
        ..arms.1.clone()
    };
    let flat = (floor(), flat.with_tier_3_read().with_class(key, crease));
    let local = |edges: Vec<usize>| Local {
        edges,
        vertices: Vec::new(),
    };
    let (every, first) = (local((0..10).collect()), local(vec![0]));
    let (u, v) = laid.cell(((1.0 + x.0, 1.0 + x.1), (0.6, 0.7)));
    let near = Near {
        edges: vec![(i, 0)],
        vertices: Vec::new(),
    };
    let none = FacePoses::default();
    first_order(
        &cell_keyed(1, &arms, &every, u, v),
        &cell_keyed(2, &flat, &first, x, (0.6, 0.7)),
        &near,
        band(),
        true,
        (&none, &none),
        None,
    )
}

/// **A face that shares an arm's end and cuts through the other arm is not parted
/// from it** ([`through_an_arm`]), in a cell across both that lies in the
/// enclosure of the first arm's end: the two cross at the values the lines have,
/// all along the cell. On a cylinder, and on a spline chart laid each way. Over the
/// first arm alone the same two are parted. Red if the arm's end is taken to have
/// the other arm on the first one's side of it.
#[test]
fn a_face_through_an_arm_inside_a_lines_enclosure_is_not_parted_from_it() {
    let by = 1e-3;
    let at = (0.06 * by, 0.36 * by);
    let every = [Round::Cylinder].into_iter().chain(LAID.map(Round::Spline));
    for round in every {
        let through = through_an_arm(round, at, by, (-0.5 * by, 0.9 * by));
        assert!(
            matches!(through, Outcome::Split { .. }),
            "{round:?}: {through:?}"
        );
        let alone = through_an_arm(round, at, 1e-12, (-0.5 * by, 0.0));
        assert!(
            matches!(alone, Outcome::Certified { .. }),
            "{round:?}, the first arm alone: {alone:?}"
        );
    }
}

/// **A valid pair beside a slot narrower than its lines' enclosures, as it is read
/// today** ([`through_an_arm`]): the flat face leaves between the two arms, in a slot
/// half as wide as the first arm's end is enclosed. In a cell about that end the
/// second arm may lie behind it at some values, so the cell is split. On the cylinder
/// a smaller cell is certified. On the spline chart none is, however small: what a
/// reading of such a cell would take is
/// `work/embedgate/a-valid-pair-beside-a-slot-narrower-than-its-lines-enclosures-splits-at-every-depth.md`.
/// A move to certified on the spline is that row's cure.
#[test]
fn a_valid_pair_beside_a_slot_inside_its_lines_enclosures_is_split_on_a_spline() {
    let by = 1e-3;
    let at = (0.5 * by, 0.25 * by);
    let read = |round, k: i32| {
        let half = by * 0.5_f64.powi(k);
        through_an_arm(round, at, by, (-half, half))
    };
    let small = read(Round::Cylinder, 9);
    assert!(matches!(small, Outcome::Certified { .. }), "{small:?}");
    for (laid, k) in LAID
        .into_iter()
        .flat_map(|l| [0, 3, 6, 9, 12].map(|k| (l, k)))
    {
        let got = read(Round::Spline(laid), k);
        assert!(
            matches!(got, Outcome::Split { .. }),
            "{laid:?}, halved {k} times: {got:?}"
        );
    }
}

/// A random face: a connected part of a grid of up to five places a side, with
/// no corner of two parts meeting at a point. A third of them wind the turn.
fn random_face(r: &mut fuzz::Rng) -> Option<Truth> {
    let g = 2 + r.below(GRID - 1);
    let fill = r.range(0.5, 0.95);
    let winds = r.below(3) == 0;
    let mut drawn = [[false; GRID]; GRID];
    for row in drawn.iter_mut().take(g) {
        for c in row.iter_mut().take(g) {
            *c = r.unit() < fill;
        }
    }
    let on = |m: &[[bool; GRID]; GRID], i: isize, j: isize| {
        let at = |k: isize| usize::try_from(k).ok().filter(|&k| k < g);
        let i = if winds { i.rem_euclid(g as isize) } else { i };
        at(i).zip(at(j)).is_some_and(|(i, j)| m[i][j])
    };
    let first = (0..g * g).find(|&k| drawn[k / g][k % g])?;
    let mut face = [[false; GRID]; GRID];
    let mut todo = vec![((first / g) as isize, (first % g) as isize)];
    while let Some((i, j)) = todo.pop() {
        if on(&drawn, i, j) && !on(&face, i, j) {
            let i = if winds { i.rem_euclid(g as isize) } else { i };
            face[i as usize][j as usize] = true;
            todo.extend([(i, j + 1), (i + 1, j), (i, j - 1), (i - 1, j)]);
        }
    }
    let n = g as isize;
    // Round the turn, or it is one of the others, its loops on one sheet.
    if winds && !(0..n).any(|j| (0..n).all(|i| on(&face, i, j))) {
        return None;
    }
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
    let mut at = [places(start), places(0.0)];
    if winds {
        // What is left of the turn, at one of the steps.
        let k = 1 + r.below(g);
        let left = TURN - (at[0][g] - start);
        at[0][k..].iter_mut().for_each(|x| *x += left);
        at[0][g] = start + TURN;
        at[0].truncate(g + 1);
    }
    // Unit steps with the face on the left, then the rings they make.
    let mut next: BTreeMap<(isize, isize), (isize, isize)> = BTreeMap::new();
    let node = |(i, j): (isize, isize)| (if winds { i.rem_euclid(n) } else { i }, j);
    for (i, j) in (0..n).flat_map(|i| (0..n).map(move |j| (i, j))) {
        if on(&face, i, j) {
            for (beside, from, to) in [
                ((i, j - 1), (i, j), (i + 1, j)),
                ((i + 1, j), (i + 1, j), (i + 1, j + 1)),
                ((i, j + 1), (i + 1, j + 1), (i, j + 1)),
                ((i - 1, j), (i, j + 1), (i, j)),
            ] {
                if !on(&face, beside.0, beside.1) {
                    next.insert(node(from), (to.0 - from.0, to.1 - from.1));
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
    // And a quarter have each corner at two places instead.
    let parted = r.below(4) == 0;
    let kind = r.below(3);
    let widths = if kind == 0 { &widths[..5] } else { &widths[..] };
    let about = |r: &mut fuzz::Rng, x: f64, p: f64| {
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
    let s = cylinder();
    let (mut edges, mut ends) = (Vec::new(), Vec::new());
    while let Some((&from, _)) = next.iter().next() {
        // The steps' ends, on past the turn where the loop goes on.
        let mut steps = vec![from];
        let wound = loop {
            let last = steps[steps.len() - 1];
            let by = next.remove(&node(last))?;
            let to = (last.0 + by.0, last.1 + by.1);
            if node(to) == from {
                break to.0 - from.0;
            }
            steps.push(to);
        };
        let k = steps.len();
        let round = |i: usize| steps[i % k].0 + if i < k { 0 } else { wound };
        let turns = |i: usize| {
            let (a, c, d) = (steps[(i + k - 1) % k], steps[i], steps[(i + 1) % k]);
            (a.1 == c.1) != (c.1 == d.1)
        };
        let mut corners: Vec<usize> = (0..k).filter(|&i| turns(i)).collect();
        if corners.is_empty() {
            // A whole parallel, in two edges.
            corners = vec![0, k / 2];
        }
        let m = corners.len();
        let place = |i: isize| {
            let (turn, i) = if winds {
                (i.div_euclid(n), i.rem_euclid(n))
            } else {
                (0, i)
            };
            at[0][i as usize] + turn as f64 * TURN
        };
        // Corner `c`, or the first one again, where the loop has gone on to.
        let corner = |c: usize| {
            let i = corners[c % m] + if c < m { 0 } else { k };
            (round(i), steps[i % k].1)
        };
        let lines: Vec<(Axis, Interval)> = (0..m)
            .map(|c| {
                let (p, q) = (corner(c), corner(c + 1));
                let mut line = |x: f64| if parted { iv0(x) } else { about(r, x, 0.35) };
                if p.0 == q.0 {
                    (Axis::U, line(place(p.0)))
                } else {
                    (Axis::V, line(at[1][p.1 as usize]))
                }
            })
            .collect();
        let boxes: Vec<End> = (0..m)
            .map(|c| {
                let (before, after) = (lines[(c + m - 1) % m], lines[c]);
                let (i, j) = corner(c);
                let p = (place(i), at[1][j as usize]);
                // The line's copy the corner is on.
                let on = |(held, line): (Axis, Interval), axis: Axis, x: f64| {
                    (held == axis).then(|| if axis == Axis::U { wrap(line, x) } else { line })
                };
                let of = |axis: Axis, x: f64| on(before, axis, x).or(on(after, axis, x));
                let (u, v) = (
                    of(Axis::U, p.0).unwrap_or(iv0(p.0)),
                    of(Axis::V, p.1).unwrap_or(iv0(p.1)),
                );
                if parted || kind == 1 {
                    return (u, v);
                }
                (hull(u, about(r, p.0, 0.3)), hull(v, about(r, p.1, 0.3)))
            })
            .collect();
        let own: Vec<[End; 2]> = (0..m)
            .map(|c| {
                let far = c + 1 == m;
                let mut two = [boxes[c], boxes[(c + 1) % m]];
                if far {
                    let on = place(corner(m).0) - place(corner(0).0);
                    if on != 0.0 {
                        two[1].0 = wrap_by(two[1].0, (on / TURN).round());
                    }
                }
                if parted {
                    // An exact end, moved along its edge.
                    for end in &mut two {
                        let by = 2.0 * eps * r.range(-1.0, 1.0);
                        let x = if lines[c].0 == Axis::U {
                            &mut end.1
                        } else {
                            &mut end.0
                        };
                        *x = iv0(mid(*x) + by);
                    }
                }
                two
            })
            .collect();
        edges.extend(ring(&s, 1 + ends.len() as u64, &lines, &own)?);
        ends.extend(boxes);
    }
    Some(Truth {
        at,
        on: face,
        winds,
        parted,
        boundary: bounded(&s, edges, &ends),
    })
}

/// A random cell, its sides mostly at a place or a bound of `t`'s. `None` for
/// one with no width, or wider than a turn.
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
    (u.1 - u.0 >= 1e-12 && u.1 - u.0 <= TURN && v.1 - v.0 >= 1e-12).then_some((u, v))
}

/// The part of `t`'s face in `cell` and in neither `kept` nor a joint: the
/// widest one's two widths. A joint is a box that an edge's end is read in, no
/// larger than [`JointEnd`] concedes, and what it gives up lies in it along both
/// axes. Where two edges read their corner at two places, nor is a strip no wider
/// than those may lie apart, `4ε`.
fn left_out(t: &Truth, cell: ChartRect, kept: Option<ChartRect>) -> Option<(f64, f64)> {
    let s = cylinder();
    // The copies to look on: one, or a turn either way too.
    let round = if t.winds {
        [-TURN, 0.0, TURN]
    } else {
        [0.0; 3]
    };
    let read: Vec<ChartRect> = t
        .boundary
        .edges
        .iter()
        .flat_map(|e| e.ends.into_iter().zip(e.uses[0].image.unwrap()))
        .map(|(v, p)| (v, (span_of(p.x), span_of(p.y))))
        .filter(|&(v, end)| JointEnd::of(&s, v, end, band()).is_some())
        .map(|(_, end)| end)
        // A point is read where a copy of it is.
        .chain(kept)
        .flat_map(|end| round.map(|n| ((end.0.0 + n, end.0.1 + n), end.1)))
        .collect();
    let cuts = |axis: Axis| {
        let (lo, hi) = axis.of(cell);
        let bounds = read.iter().copied();
        let turns = if axis == Axis::U { round } else { [0.0; 3] };
        let mut v: Vec<f64> = t.at[axis.index()]
            .iter()
            .flat_map(|x| turns.map(|n| x + n))
            .chain(bounds.map(|k| axis.of(k)).flat_map(|(a, z)| [a, z]))
            .filter(|&x| lo < x && x < hi)
            .chain([lo, hi])
            .collect();
        v.sort_by(f64::total_cmp);
        v
    };
    let place = |axis: Axis, x: f64| {
        let turns = if axis == Axis::U { round } else { [0.0; 3] };
        turns.iter().find_map(|n| {
            t.at[axis.index()]
                .windows(2)
                .position(|w| w[0] + n < x && x < w[1] + n)
        })
    };
    let (us, vs) = (cuts(Axis::U), cuts(Axis::V));
    let least = if t.parted {
        4.001 * band().zero()
    } else {
        1e-13
    };
    us.windows(2)
        .flat_map(|w| vs.windows(2).map(move |h| (w, h)))
        // A rounding of the chart's own.
        .filter(|(w, h)| w[1] - w[0] > least && h[1] - h[0] > least)
        .filter(|(w, h)| {
            let (x, y) = (0.5 * (w[0] + w[1]), 0.5 * (h[0] + h[1]));
            let face = place(Axis::U, x)
                .zip(place(Axis::V, y))
                .is_some_and(|(i, j)| t.on[i][j]);
            let held = |(p, q): ChartRect| p.0 < x && x < p.1 && q.0 < y && y < q.1;
            face && !read.iter().copied().any(held)
        })
        .map(|(w, h)| (w[1] - w[0], h[1] - h[0]))
        .max_by(|a, b| a.0.max(a.1).total_cmp(&b.0.max(b.1)))
}

/// What twelve cells of each of `faces` random faces are read as: how many
/// empty, how many presented, and each that leaves some of the face out.
fn search(r: &mut fuzz::Rng, faces: usize) -> (usize, usize, Vec<String>) {
    let (mut empty, mut presented, mut wrong) = (0, 0, Vec::new());
    for face in 0..faces {
        let Some(t) = random_face(r) else { continue };
        for _ in 0..12 {
            let Some(cell) = random_cell(&t, r) else {
                continue;
            };
            // Some of the edges there shared with the other face.
            let share = [0.0, 0.5][r.below(2)];
            let reached = listed(&t.boundary, cell);
            // Some of the others no line of the chart, as a slanted edge is.
            let bent = [0.0, 0.0, 0.3, 1.0][r.below(4)];
            // And some listed, as a cell's list may hold more than reach it.
            let more = r.unit();
            let mut b = t.boundary.clone();
            let mut local = Vec::new();
            for (i, e) in b.edges.iter_mut().enumerate() {
                if reached.contains(&i) || r.unit() < more {
                    local.push(i);
                } else if r.unit() < bent {
                    e.uses[0].iso = None;
                }
            }
            let near: Vec<usize> = local.iter().copied().filter(|_| r.unit() < share).collect();
            let turns = [0.0, 0.0, 1.0, -1.0][r.below(4)];
            let (got, lost) = read_on(&t, &b, &local, cell, &near, turns);
            match got {
                Read::Vacuous => empty += 1,
                Read::Of(..) => presented += 1,
                _ => {}
            }
            if let Some((dx, dy)) = lost {
                wrong.push(format!(
                    "face {face}, cell {cell:?}, {turns} turns on, listed {local:?}, \
                     shared {near:?}: read as {got:?}, \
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
    let (empty, presented, wrong) = search(&mut r, fuzz::scaled(100));
    assert!(wrong.is_empty(), "{} wrong: {wrong:#?}", wrong.len());
    assert!(empty > 20 && presented > 40, "{empty} and {presented}");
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
