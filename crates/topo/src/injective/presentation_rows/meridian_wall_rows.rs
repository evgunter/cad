//! **A ring torus's corner of a meridian and a wall's image, where the pair
//! shares one of the two** ([`reading_in`]): read by the meridian where that is
//! shared ([`present_line_corner`]) and by the wall, as a curve, where the wall
//! is ([`present_curved`]).
//!
//! A wall's azimuth turns at the torus's two equators, so a wall that starts on
//! one is tangent to its meridian there, and one that reaches one comes back
//! toward it. That is what a parallel's corner never meets: along `v` a wall
//! runs one way throughout.

use core::f64::consts::PI;

use super::wall_corner_alone_rows::{Corner, Cut, comes_back, horn, off_the_meridian};
use super::*;

/// A chart rectangle, `u` then `v`.
type Rect = ((f64, f64), (f64, f64));

/// Which of the corner's two edges the pair shares, by its place in
/// [`Corner::face`].
const MERIDIAN: usize = 0;
const WALL: usize = 1;

/// The rectangle `size` about `at`, off its middle.
fn about(at: (f64, f64), size: f64) -> Rect {
    (
        (at.0 - size, at.0 + 1.2 * size),
        (at.1 - size, at.1 + 1.1 * size),
    )
}

/// `b` read about its vertex 1, the edge `shared` and the vertex near.
fn read(b: &Boundary, shared: usize, cell: Rect) -> Result<Presentation<'_>, Unpresented> {
    let s = Box::leak(Box::new(ring(2.0)));
    let local = Box::leak(Box::new(at_the_corner()));
    on_wall(s, b, local, (&[shared], &[vertex(1)]), cell)
}

/// The meridian's corners at the oval's point at `t`, every way the two leave.
fn corners(cut: Cut, t: f64) -> impl Iterator<Item = Corner> {
    [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)]
        .map(move |(line, wall)| Corner {
            cut,
            t,
            kept: Kept::Meridian,
            line,
            wall,
            runs: (0.4, 0.4),
        })
        .into_iter()
}

/// The plane `off` from the axis whose oval passes the chart point `at`.
fn through(off: f64, at: (f64, f64)) -> Cut {
    let turn = at.0 - Cut { turn: 0.0, off }.azimuth(at.1);
    Cut { turn, off }
}

fn structural() -> Unpresented {
    Unpresented::Structural(Stuck::at(vertex(1)))
}

/// **A meridian beside a wall is read from either edge where convex, and by the
/// meridian nowhere where reflex** ([`reading_in`]): planes from near the axis to
/// near the inner equator, off the equators, so corners from 2.8 degrees to
/// 177.2, each way along the two and in both senses of the face. Shared, the
/// meridian is the zero, the face on its side; the wall is the zero alone, run on
/// along nothing. Reflex by less than a right turn of the wall round the
/// meridian's continuation, the wall is read as one run with the meridian; the
/// rest is `Structural`. Red if a wall is read beside parallels only, from either
/// edge, or if its azimuth's rate is taken with the wrong sign.
#[test]
fn a_meridian_beside_a_wall_is_read_from_either_edge_where_convex() {
    let (mut least, mut most) = (PI, 0.0_f64);
    for (turn, off) in [(0.0, 0.3), (-1.0, -0.7), (0.4, 1.49)] {
        for t in [-2.0, 2.9] {
            for c in corners(Cut { turn, off }, t) {
                let mut b = c.face();
                for along in [true, false] {
                    b.sense = geom_brep::FaceSense::of_same_sense(along);
                    let turns = if along { c.turns() } else { TURN - c.turns() };
                    let what = format!("{c:?}, {turns} rad round, along {along}");
                    let cell = about(c.at(), 1e-3);
                    let (line, wall) = (read(&b, MERIDIAN, cell), read(&b, WALL, cell));
                    if turns < PI {
                        (least, most) = (least.min(turns), most.max(turns));
                        let Ok(Presentation::Of(q)) = &line else {
                            panic!("by the meridian, {what}: {:?}", line.err());
                        };
                        let Zero::Side(side, zero) = &q.zero else {
                            panic!("by the meridian, {what}: {:?}", q.zero);
                        };
                        // Left of the meridian's own way, at lower azimuth.
                        let low = (c.line > 0.0) == along;
                        assert_eq!(*side, if low { Side::XHi } else { Side::XLo }, "{what}");
                        assert_eq!(zero.edges, vec![edge(1)], "{what}");
                        let Ok(Presentation::Of(q)) = &wall else {
                            panic!("by the wall, {what}: {:?}", wall.err());
                        };
                        let Zero::Curve(_, zero) = &q.zero else {
                            panic!("by the wall, {what}: {:?}", q.zero);
                        };
                        assert_eq!(zero.along.edges, vec![edge(2)], "{what}");
                        assert!(zero.run.is_none() && zero.past.is_none(), "{what}");
                        assert!(cornered(&line) && cornered(&wall), "{what}");
                    } else {
                        assert_eq!(line.err(), Some(structural()), "reflex, {what}");
                        if c.line == c.wall {
                            assert_eq!(wall.err(), Some(structural()), "reflex, {what}");
                        } else {
                            let run = curve_run(&wall).and_then(|(run, _)| run);
                            assert_eq!(run.map(|r| r.edge), Some(edge(1)), "reflex, {what}");
                        }
                    }
                }
            }
        }
    }
    assert!(least < 0.05 && most > PI - 0.05, "{least} to {most}");
}

/// **A wall tangent to its meridian has no corner with it that any cell reads**
/// ([`opens`]): at the outer equator, where the wall's azimuth turns, neither the
/// horn, the wall on the meridian's own ray, nor the horn's outside, from either
/// edge, in cells of any size: `Structural`, so the pair is not split to its floor.
/// A thousandth of a radian past the equator, and a billionth, the wall that runs
/// away from it stands off the meridian on one side throughout, and is read; the
/// one that runs back over it is not. The inner equator's `π` is no float: from
/// the last one short of it the wall that runs on over the turn is not read
/// either, the turn a rounding past its vertex. Red if a rate holding zero is
/// read as rising, or if the horn is left to a smaller cell.
#[test]
fn a_wall_tangent_to_its_meridian_is_not_read_as_leaving_it() {
    let horn = |t: f64, way: f64| Corner {
        cut: Cut {
            turn: 0.4,
            off: 1.2,
        },
        t,
        kept: Kept::Meridian,
        line: way,
        wall: way,
        runs: (0.4, 0.4),
    };
    for size in [1e-2, 1e-4, 1e-6] {
        for way in [1.0, -1.0] {
            let c = horn(0.0, way);
            let mut b = c.face();
            for along in [true, false] {
                b.sense = geom_brep::FaceSense::of_same_sense(along);
                for shared in [MERIDIAN, WALL] {
                    assert_eq!(
                        read(&b, shared, about(c.at(), size)).err(),
                        Some(structural()),
                        "way {way}, along {along}, shared {shared}, a cell {size}"
                    );
                }
            }
        }
    }
    for (t, away) in [(1e-3, 1.0), (1e-9, 1.0), (PI, -1.0), (PI - 1e-9, -1.0)] {
        for (way, reads) in [(away, true), (-away, false)] {
            let c = horn(t, way);
            let mut b = c.face();
            b.sense = geom_brep::FaceSense::of_same_sense(c.turns() < PI);
            let got = read(&b, MERIDIAN, about(c.at(), 1e-2));
            assert_eq!(cornered(&got), reads, "t {t}, way {way}: {:?}", got.err());
        }
    }
}

/// **A wall straight on from its meridian is read by the wall and not by the
/// meridian** ([`opens`]): at either equator the two leave the vertex in opposite
/// ways, tangent. The wall reads them as one graph over the tube, on either side.
/// Off the meridian only a second rate would tell the side, and a spiric states
/// none, so at the outer equator the meridian is `Structural` in a cell of any size.
/// The inner one's `π` is no float: a rounding short of it the wall leaves at an
/// angle, and the meridian may read it. Red if the meridian is asked a tangent.
#[test]
fn a_wall_straight_on_from_its_meridian_is_read_by_the_wall_alone() {
    for t in [0.0, PI] {
        for way in [1.0, -1.0] {
            let c = Corner {
                cut: Cut {
                    turn: 0.4,
                    off: 1.2,
                },
                t,
                kept: Kept::Meridian,
                line: way,
                wall: -way,
                runs: (0.4, 0.4),
            };
            let mut b = c.face();
            for along in [true, false] {
                b.sense = geom_brep::FaceSense::of_same_sense(along);
                for size in [1e-2, 1e-4, 1e-6] {
                    let cell = about(c.at(), size);
                    let what = format!("{t}, way {way}, along {along}, a cell {size}");
                    if t == 0.0 {
                        let off = read(&b, MERIDIAN, cell).err();
                        assert_eq!(off, Some(structural()), "off the meridian, {what}");
                    }
                    let wall = read(&b, WALL, cell);
                    assert!(cornered(&wall), "by the wall, {what}: {:?}", wall.err());
                }
            }
        }
    }
}

/// **A wall whose plane does not pass inside the inner equator has no corner with
/// a meridian that any cell reads** ([`opens`]): on it, and past it, at places off
/// both equators, from either edge, `Structural` in a cell of any size. Red if the
/// corner is left to a smaller cell.
#[test]
fn a_plane_past_the_inner_equator_has_no_meridian_corner_read() {
    for off in [1.5, 1.6, -2.2] {
        for t in [0.3, -0.6] {
            for c in corners(Cut { turn: 0.4, off }, t) {
                let mut b = c.face();
                for along in [true, false] {
                    b.sense = geom_brep::FaceSense::of_same_sense(along);
                    for (shared, size) in [(MERIDIAN, 1e-3), (WALL, 1e-3), (WALL, 1e-6)] {
                        let got = read(&b, shared, about(c.at(), size)).err();
                        assert_eq!(got, Some(structural()), "{c:?}, shared {shared}");
                    }
                }
            }
        }
    }
}

/// **A wall back over its meridian within the band is read from neither edge**
/// ([`stands_clear`]): [`horn`], in either sense of the face, `Structural` in a cell of any
/// size where the wall is under the band off the meridian before it turns, `1e-7`
/// to `1e-5` rad short of the inner equator at ε `1e-9`; and read from both in a cell
/// short of the turn where it is past it, `1e-3` rad short. Red if the sign at the
/// vertex is enough, from either edge.
#[test]
fn a_wall_back_over_its_meridian_within_the_band_is_read_from_neither_edge() {
    let (mut under, mut past) = (0, 0);
    for k in 2..=7 {
        let short = 10_f64.powi(-k);
        let (c, gap) = (horn(short), off_the_meridian(short));
        let mut b = c.face();
        for shared in [MERIDIAN, WALL] {
            for size in [1e-2 * short, 1e-4 * short] {
                let what = format!("{gap:e} m off, shared {shared}, a cell {size:e}");
                if gap < band().zero() {
                    under += 1;
                    for along in [true, false] {
                        b.sense = geom_brep::FaceSense::of_same_sense(along);
                        let got = read(&b, shared, about(c.at(), size)).err();
                        assert_eq!(got, Some(structural()), "along {along}, {what}");
                    }
                } else if gap > 1.1 * band().escalate() {
                    past += 1;
                    b.sense = geom_brep::FaceSense::of_same_sense(c.turns() < PI);
                    let got = read(&b, shared, about(c.at(), size));
                    assert!(cornered(&got), "{what}: {:?}", got.err());
                }
            }
        }
    }
    assert!(
        under >= 8 && past >= 4,
        "{under} under the band, {past} past it"
    );
}

/// **A wall that turns back within a cell is read by neither edge there**
/// ([`leaves_line`], [`leaving`]): from `0.3` short of an equator, the outer and
/// the inner, it leaves its meridian, turns at the equator and is back `0.3` past
/// it, where its arc stops a hair short. Cells that stop short of the turn read
/// the corner; one that reaches over it is left to be split. And a wall that comes
/// back past the **continuation** of the meridian ([`comes_back`]), with no end of
/// either edge near. The meridian does not read cells that hold the return. The
/// wall does: it runs one way in `v` past its turn, so it is one graph over `v`
/// still, and the face lies on one side of it in every column. Red if the corner is
/// read from either edge by nothing, or if the meridian asks only the wall's piece
/// at the vertex.
#[test]
fn a_wall_that_turns_back_over_its_meridian_is_not_read_there() {
    let cut = Cut {
        turn: 0.0,
        off: 1.2,
    };
    for equator in [0.0, PI] {
        let c = Corner {
            cut,
            t: equator - 0.3,
            kept: Kept::Meridian,
            line: 1.0,
            wall: 1.0,
            runs: (0.4, 0.599),
        };
        assert!(
            cut.slope(c.t) * cut.slope(equator + 0.3) < 0.0,
            "a turn between"
        );
        let mut b = c.face();
        b.sense = geom_brep::FaceSense::of_same_sense(c.turns() < PI);
        for shared in [MERIDIAN, WALL] {
            for (size, reads) in [(1e-4, true), (1e-3, true), (0.28, false), (0.5, false)] {
                let got = read(&b, shared, about(c.at(), size));
                let what = format!("equator {equator}, shared {shared}, a cell {size}");
                assert_eq!(cornered(&got), reads, "{what}: {:?}", got.as_ref().err());
                if !reads {
                    assert_eq!(got.err(), Some(Unpresented::Local(None)), "{what}");
                }
            }
        }
    }
    let c = comes_back();
    let b = c.face_convex();
    for shared in [MERIDIAN, WALL] {
        for (size, holds_return) in [(1e-5, false), (1e-4, false), (0.041, true), (0.08, true)] {
            let reads = !holds_return || shared == WALL;
            let got = read(&b, shared, about(c.at(), size));
            if let (true, Ok(Presentation::Of(q))) = (holds_return, &got) {
                let over_v = matches!(q.zero, Zero::Curve(Side::XLo | Side::XHi, _));
                assert!(over_v, "a graph over v: {:?}", q.zero);
            }
            let what = format!("coming back, shared {shared}, a cell {size}");
            assert_eq!(cornered(&got), reads, "{what}: {:?}", got.as_ref().err());
            if !reads {
                assert_eq!(got.err(), Some(Unpresented::Local(None)), "{what}");
            }
        }
    }
}

/// **How far a point of `c`'s face stands past the region `q` presents it in**: out
/// of its rectangle, or across its zero, the meridian or the wall, from the side
/// the zero names; none where it is in it. In whatever frame `q` is read.
fn past_the_region(c: Corner, q: &Presented<'_>, cell: Rect, (u, v): (f64, f64)) -> f64 {
    let at = c.at();
    let near = |x: f64, (lo, hi): (f64, f64)| x - TURN * ((x - 0.5 * (lo + hi)) / TURN).round();
    let (out, axes) = match q.map {
        // The cell may stand whole turns off the corner's own sheet.
        Map::Chart => {
            let (x, y) = (near(u, q.x), near(v, q.y));
            let out = [q.x.0 - x, x - q.x.1, q.y.0 - y, y - q.y.1];
            (
                out.into_iter().fold(0.0, f64::max),
                [[1.0, 0.0], [0.0, 1.0]],
            )
        }
        Map::Affine { a, b, .. } => {
            let mid = |x: Interval| 0.5 * (certified_lo(x) + certified_hi(x));
            (q.past_affine((u, v), true), [a.map(mid), b.map(mid)])
        }
    };
    let (Zero::Side(side, _) | Zero::Curve(side, _)) = &q.zero else {
        panic!("a side or a curve: {:?}", q.zero);
    };
    // The chart's way off the zero onto the face.
    let onto = match side {
        Side::XLo => axes[0],
        Side::XHi => axes[0].map(|x| -x),
        Side::YLo => axes[1],
        Side::YHi => axes[1].map(|x| -x),
    };
    // The zero's azimuth at the point's height on the tube, and its slope there.
    let (zero, slope) = match &q.zero {
        // Past the vertex a run goes on along the meridian.
        Zero::Curve(_, w) if !(w.run.is_some() && (v - at.1) * c.wall < 0.0) => {
            // Read across the tube the curve is the wall between two equators, the
            // two about its arc's middle in the cell: past one the closed form has
            // turned back, and is not the zero.
            let end = c.t + c.wall * c.runs.1;
            let (low, high) = (at.1.min(end), at.1.max(end));
            let mid = 0.5 * (cell.1.0.clamp(low, high) + cell.1.1.clamp(low, high));
            let below = PI * (mid / PI).floor();
            if onto[1] == 0.0 {
                (c.cut.azimuth(v), 0.0)
            } else {
                (c.cut.azimuth(v.clamp(below, below + PI)), c.cut.slope(mid))
            }
        }
        _ => (at.0, 0.0),
    };
    let side = (onto[0] - slope * onto[1]).signum();
    out.max((zero - u) * side)
}

/// **A shared wall's unread end waits where its other end is a meridian's corner**
/// ([`far_read`]): the wall leaves the outer equator tangent to its meridian, a
/// corner no cell reads ([`opens`]), and ends at `0.4` rad beside a second edge. Where
/// that is a meridian, a cell that holds both ends may be read from the far one, so
/// the near one is `Local`; where it is a parallel none may, and it is `Structural`.
#[test]
fn a_shared_walls_unread_end_waits_for_a_meridian_at_its_other() {
    let c = Corner {
        cut: Cut {
            turn: 0.4,
            off: 1.2,
        },
        t: 0.0,
        kept: Kept::Meridian,
        line: 1.0,
        wall: 1.0,
        runs: (0.3, 0.4),
    };
    let far = (c.cut.azimuth(0.4), 0.4);
    let mut waits = [0, 0];
    for (k, next) in [
        meridian(3, [3, 4], far.0, (far.1, far.1 + 0.3)),
        parallel(3, [3, 4], far.1, (far.0 - 0.3, far.0), true),
    ]
    .into_iter()
    .enumerate()
    {
        let mut b = c.face();
        b.edges.push(next);
        let tip = [(far.0, far.1 + 0.3), (far.0 - 0.3, far.1)][k];
        b.vertices.insert(vertex(4), on_ring(tip.0, tip.1));
        for along in [true, false] {
            b.sense = geom_brep::FaceSense::of_same_sense(along);
            let got = read(&b, WALL, about(c.at(), 1e-3)).err();
            waits[k] += u32::from(got == Some(Unpresented::Local(None)));
        }
    }
    assert_eq!(waits, [2, 0], "waiting, beside a meridian and a parallel");
}

/// **What is presented holds the face's part of the cell, on the side it names**
/// (a counterexample search: the seed varies and is logged, the count rides
/// `CAD_FUZZ_EFFORT`): random corners of a meridian and a wall, convex and reflex,
/// half of them close to an equator, where the wall turns, on planes up to a hair
/// inside the inner equator, their walls long enough to come back past the
/// meridian's continuation; and random cells about the vertex up to the edges' own
/// length, read from either edge. A corner whose wall comes back over the meridian
/// itself bounds no face, and is the one kind left out. Every sampled point of a presented cell that is on the face
/// ([`Corner::holds`]) lies in the presented rectangle and on the zero's face
/// side. A share of the convex ones is presented from each edge, so that a corner
/// read by nothing does not pass.
#[test]
fn a_meridian_corners_reading_holds_the_faces_part_of_its_cell() {
    let mut rng = test_utils::fuzz::start("meridian_wall_corner");
    let (mut convex, mut held) = (0_u32, [0_u32; 2]);
    let mut presented = [0_u32; 2];
    for case in 0..test_utils::fuzz::scaled(80) {
        let way = |x: f64| if x < 0.5 { 1.0 } else { -1.0 };
        let close = case % 2 == 1;
        let equator = if rng.unit() < 0.5 { 0.0 } else { PI };
        let c = Corner {
            cut: Cut {
                turn: rng.range(-6.0, 6.0),
                off: way(rng.unit())
                    * if close {
                        1.5 - 10f64.powf(rng.range(-4.0, -1.0))
                    } else {
                        rng.range(0.01, 1.49)
                    },
            },
            t: if close {
                equator + way(rng.unit()) * 10f64.powf(rng.range(-3.0, -0.5))
            } else {
                rng.range(-3.0, 3.0)
            },
            kept: Kept::Meridian,
            line: way(rng.unit()),
            wall: way(rng.unit()),
            runs: (
                rng.range(0.05, 1.0),
                rng.range(0.05, if close { 2.0 } else { 0.5 }),
            ),
        };
        if c.crosses_itself() {
            continue;
        }
        let at = c.at();
        convex += u32::from(c.turns() < PI);
        let size = 10f64.powf(rng.range(-4.0, 0.0)) * c.runs.0.min(c.runs.1);
        let mut span = |c: f64| {
            let (lo, hi) = (rng.range(-1.0, 0.3), rng.range(-0.3, 1.0));
            (c + size * lo.min(hi - 0.1), c + size * hi)
        };
        let cell = (span(at.0), span(at.1));
        let b = c.face();
        let on =
            |(lo, hi): (f64, f64), k: i32, n: i32| lo + (hi - lo) * f64::from(k) / f64::from(n);
        // A grid, and points just inside the wall and just inside the meridian.
        let points: Vec<(f64, f64)> = (0..=8)
            .flat_map(|i| (0..=8).map(move |j| (i, j)))
            .map(|(i, j)| (on(cell.0, i, 8), on(cell.1, j, 8)))
            .chain((0..=24).flat_map(|j| {
                let v = on(cell.1, j, 24);
                [
                    (c.cut.azimuth(v) + 1e-9 * c.wall, v),
                    (c.cut.azimuth(v) - 1e-9 * c.wall, v),
                    (at.0 - 1e-9 * c.line, v),
                ]
            }))
            .filter(|&(u, v)| cell.0.0 <= u && u <= cell.0.1 && c.holds((u, v)))
            .collect();
        for shared in [MERIDIAN, WALL] {
            let Ok(Presentation::Of(q)) = read(&b, shared, cell) else {
                continue;
            };
            presented[shared] += u32::from(c.turns() < PI);
            for &p in &points {
                held[shared] += 1;
                let past = past_the_region(c, &q, cell, p);
                assert!(
                    past <= 1e-9,
                    "case {case} {c:?}, shared {shared}: the face's {p:?} is {past} past {:?} x {:?} off {:?} on {:?} ({})",
                    q.x,
                    q.y,
                    q.zero,
                    q.map,
                    test_utils::fuzz::replay()
                );
            }
        }
    }
    println!("convex {convex}, presented {presented:?}, points held {held:?}");
    assert!(
        presented.iter().all(|&n| n >= convex / 4) && held.iter().all(|&n| n >= 5 * convex),
        "of {convex} convex corners {presented:?} presented, {held:?} points held ({})",
        test_utils::fuzz::replay()
    );
}

/// A face's surface and boundary, and the cell of it read.
type Faced<'a> = (&'a Surface<Interval>, &'a Boundary, Rect);

/// Whether two faces' cells are certified sharing the edge at `edges` in each and
/// vertex 1: the same whichever is first.
fn parted((s, b, cell): Faced<'_>, (t, d, other): Faced<'_>, (i, j): (usize, usize)) -> bool {
    let local = at_the_corner();
    let piece = |surface, boundary, (u, v): Rect, n| Piece {
        toward: None,
        face: face(n),
        surface,
        whole: false,
        boundary,
        u,
        v,
        local: &local,
        ball: Ball::holding(origin(), origin()),
    };
    let (x, y) = (piece(s, b, cell, 1), piece(t, d, other, 2));
    let near = |i, j| Near {
        edges: vec![(i, j)],
        vertices: vec![vertex(1)],
    };
    let certified = |x: &Piece<'_>, y: &Piece<'_>, near: &Near| {
        matches!(certify_pair(x, y, near, band()), Outcome::Certified { .. })
    };
    let first = certified(&x, &y, &near(i, j));
    assert_eq!(first, certified(&y, &x, &near(j, i)), "either face first");
    first
}

/// **Two faces of one torus across a meridian are parted only where each keeps to
/// its own side** ([`present_line_corner`]): a corner left of the meridian against
/// one right of it, their walls of two planes, certifies. Against a face on its
/// own side it does not: a copy of itself, one whose wall another plane cuts, and
/// one right of the meridian whose wall leaves on the wrong side of it, so that
/// its face comes round the vertex into the first's. Either face first. Red if a
/// corner is read on the wrong side of the meridian, or if a wall that leaves off
/// the line's face side is taken as leaving onto it.
#[test]
fn two_faces_across_a_meridian_certify_only_where_neither_comes_round_it() {
    let s = ring(2.0);
    for (off, t, wall) in [(1.49, -2.0, -1.0), (-0.7, 1.0, -1.0)] {
        let cut = Cut { turn: 0.4, off };
        let one = Corner {
            cut,
            t,
            kept: Kept::Meridian,
            line: 1.0,
            wall,
            runs: (0.4, 0.4),
        };
        let at = one.at();
        let ready = |c: Corner, left: bool| {
            let mut b = c.face();
            b.sense = geom_brep::FaceSense::of_same_sense(left);
            b
        };
        // Which way a corner's wall leaves: left of the meridian, or right.
        let left = |c: Corner| c.turns() < PI;
        assert!(left(one) || off > 1.0, "{one:?}: {}", one.turns());
        let mut met = [0; 2];
        let mine = left(one);
        for other_off in [1.3, -0.5] {
            for other_wall in [1.0, -1.0] {
                let c = Corner {
                    cut: through(other_off, at),
                    wall: other_wall,
                    ..one
                };
                // On the first's side, on the other, and on the other with its
                // wall leaving on the first's.
                for side in [mine, !mine] {
                    let apart = side != mine && left(c) == side;
                    let got = parted(
                        (&s, &ready(one, mine), about(at, 1e-3)),
                        (&s, &ready(c, side), about(at, 1e-3)),
                        (MERIDIAN, MERIDIAN),
                    );
                    assert_eq!(got, apart, "{one:?} against {c:?}, left {side}");
                    met[usize::from(apart)] += 1;
                }
            }
        }
        assert!(met.iter().all(|&n| n > 0), "both kinds met: {met:?}");
        assert!(
            !parted(
                (&s, &ready(one, mine), about(at, 1e-3)),
                (&s, &ready(one, mine), about(at, 1e-3)),
                (MERIDIAN, MERIDIAN),
            ),
            "{one:?} on itself"
        );
    }
}

/// **A sphere through the corner's meridian is parted from it only where the two
/// do not cross again in the face** ([`present_line_corner`]): the sphere holds
/// the meridian's circle and a second point `p` of the torus, its face on the
/// torus face's side of the circle. With `p` in the torus face, close to the
/// corner in the wedge between the meridian and the wall, both faces hold `p` and
/// no cell that holds it certifies; with `p` across the meridian the two leave the
/// circle for good, and certify. From near the axis to near the inner equator, so
/// at wedges of a few degrees and of nearly a half turn. Red if the corner drops
/// the face's part beside the wall.
#[test]
fn a_sphere_crossing_the_torus_inside_the_corner_is_never_certified() {
    let s = ring(2.0);
    for (off, t, wall) in [
        (0.3, 1.0, 1.0),
        (1.49, 1.0, 1.0),
        (-0.7, 1.0, -1.0),
        (-1.49, 1.0, -1.0),
    ] {
        let c = Corner {
            cut: Cut { turn: 0.4, off },
            t,
            kept: Kept::Meridian,
            line: 1.0,
            wall,
            runs: (0.4, 0.4),
        };
        assert!(c.turns() < PI, "{c:?}: {}", c.turns());
        let (at, b) = (c.at(), c.face());
        for (dv, inside) in [(0.05, true), (0.02, true), (0.05, false)] {
            // Halfway from the meridian to the wall, or to a wall square to it.
            let v = t + dv;
            let u = if !inside {
                at.0 + 0.3
            } else if wall > 0.0 {
                0.5 * (at.0 + c.cut.azimuth(v))
            } else {
                at.0 - 0.5 * dv
            };
            assert_eq!(c.holds((u, v)), inside, "{c:?}: ({u}, {v})");
            // Toward lower azimuth, the torus face's side of the circle.
            let out = [at.0.cos(), at.0.sin(), 0.0];
            let side = [at.0.sin(), -at.0.cos(), 0.0];
            let rho = 2.0 + 0.5 * v.cos();
            let p = [rho * u.cos(), rho * u.sin(), 0.5 * v.sin()];
            let from = [p[0] - 2.0 * out[0], p[1] - 2.0 * out[1], p[2]];
            let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
            let h = (dot(from, from) - 0.25) / (2.0 * dot(from, side));
            let radius = h.hypot(0.5);
            let centre = [2.0 * out[0] + h * side[0], 2.0 * out[1] + h * side[1], 0.0];
            let sphere = Surface::Sphere {
                frame: geom::Frame::new(
                    Point3::new(iv0(centre[0]), iv0(centre[1]), iv0(centre[2])),
                    v3a(side),
                    v3a(out),
                ),
                radius: geom::Radius::fixture(iv0(radius), Tol::witness()),
            };
            // The circle's latitude, and `p`'s place.
            let low = -(h / radius).asin();
            let q = [p[0] - centre[0], p[1] - centre[1], p[2] - centre[2]];
            assert!((dot(q, q).sqrt() - radius).abs() < 1e-12, "p is on both");
            let place = (q[2].atan2(dot(q, out)), (dot(q, side) / radius).asin());
            let point = |phi: f64, beta: f64| {
                let (r, up) = (radius * beta.cos(), radius * beta.sin());
                Point3::new(
                    iv0(centre[0] + r * phi.cos() * out[0] + up * side[0]),
                    iv0(centre[1] + r * phi.cos() * out[1] + up * side[1]),
                    iv0(r * phi.sin()),
                )
            };
            let held = |axis, x: f64| {
                Some(Iso {
                    held: axis,
                    at: iv0(x),
                    full: false,
                })
            };
            let mut line = meridian(1, [1, 2], at.0, (t, t + 0.4));
            line.uses[0].image = Some([p2((t, low)), p2((t + 0.4, low))]);
            line.uses[0].iso = held(Axis::V, low);
            // The sphere's own meridian up from vertex 1, run down into it.
            let across = |phi: f64| [phi.cos() * out[0], phi.cos() * out[1], phi.sin()];
            let e = across(t);
            let turned = [
                e[1] * side[2] - e[2] * side[1],
                e[2] * side[0] - e[0] * side[2],
                e[0] * side[1] - e[1] * side[0],
            ];
            let up = Rim {
                stated: None,
                key: edge(5),
                arc: Some(RunEdge::new(
                    Curve3::circle(
                        Point3::new(iv0(centre[0]), iv0(centre[1]), iv0(centre[2])),
                        v3a(turned),
                        geom_core::Size::fixture(iv0(radius)),
                        v3a(e),
                    ),
                    (iv0(low), iv0(low + 0.6)),
                )),
                ends: [vertex(1), vertex(4)],
                uses: vec![Use {
                    plus: false,
                    image: Some([p2((t, low)), p2((t, low + 0.6))]),
                    iso: held(Axis::U, t),
                    curve: None,
                }],
                ..Rim::bare()
            };
            let mut d = walled(
                vec![line, up],
                &[
                    (1, point(t, low)),
                    (2, point(t + 0.4, low)),
                    (4, point(t, low + 0.6)),
                ],
                geom_brep::FaceSense::ALONG,
            );
            d.extent = Some([(t, t + 0.4), (low, low + 0.6)]);
            let cell = ((at.0 - 0.1, at.0 + 0.1), (t - 0.06, t + 0.07));
            let other = ((t - 0.1, t + 0.1), (low - 0.1, low + 0.4));
            let within = |x: f64, (lo, hi): (f64, f64)| lo <= x && x <= hi;
            if inside {
                assert!(
                    within(u, cell.0)
                        && within(v, cell.1)
                        && within(place.0, (t, other.0.1))
                        && within(place.1, (low, other.1.1)),
                    "{c:?}: p at {place:?} is in both faces' cells"
                );
            }
            assert_eq!(
                parted((&s, &b, cell), (&sphere, &d, other), (MERIDIAN, MERIDIAN)),
                !inside,
                "{c:?}, p at ({u}, {v})"
            );
        }
    }
}

/// **A wall's corner on a meridian is parted from its cutting plane, and from no
/// plane turned off it** ([`present_curved`], [`Reading::Curve`]): the plane face
/// inside the oval, its edge the wall's arc and a chord in from the vertex. In the
/// cut itself the two certify, whichever way the two edges leave. Turned by
/// `±5e-3` about the upright line through the vertex, the plane crosses the torus
/// past the vertex and nothing certifies. Red if the wall's corner is not read, or
/// if it is parted by a plane that does not hold the wall.
#[test]
fn a_walls_corner_on_a_meridian_is_parted_from_its_own_plane_alone() {
    let s = ring(2.0);
    for (off, t) in [(1.2, -2.0), (-0.7, 1.0)] {
        for c in corners(Cut { turn: 0.4, off }, t) {
            let mut b = c.face();
            b.sense = geom_brep::FaceSense::of_same_sense(c.turns() < PI);
            let at = c.at();
            for turned in [0.0, 5e-3, -5e-3] {
                let (sin, cos) = (c.cut.turn + turned).sin_cos();
                let rho = 2.0 + 0.5 * t.cos();
                let q = [rho * at.0.cos(), rho * at.0.sin(), 0.5 * t.sin()];
                let frame = geom::Frame::new(
                    Point3::new(iv0(q[0]), iv0(q[1]), iv0(q[2])),
                    v3a([cos, sin, 0.0]),
                    v3a([-sin, cos, 0.0]),
                );
                let plane = Surface::Plane { frame };
                let mut arc = b.edges[WALL].clone();
                arc.uses = vec![Use {
                    plus: !arc.uses[0].plus,
                    image: None,
                    iso: None,
                    curve: None,
                }];
                // In toward the middle of the tube.
                let into = {
                    let f = (4.0 - off * off).sqrt() - c.cut.half_chord(t);
                    let up = -0.5 * t.sin();
                    let n = f.hypot(up);
                    [f / n, up / n]
                };
                let tip = [
                    q[0] - sin * into[0] * 0.2,
                    q[1] + cos * into[0] * 0.2,
                    q[2] + into[1] * 0.2,
                ];
                let chord = Rim {
                    stated: None,
                    key: edge(5),
                    arc: Some(RunEdge::new(
                        Curve3::line(
                            frame.origin(),
                            geom_core::UnitVec3::along(v3a([
                                -sin * into[0],
                                cos * into[0],
                                into[1],
                            ])),
                        ),
                        (iv0(0.0), iv0(0.2)),
                    )),
                    ends: [vertex(1), vertex(4)],
                    uses: vec![Use {
                        plus: arc.uses[0].plus != (arc.ends[0] == vertex(1)),
                        image: None,
                        iso: None,
                        curve: None,
                    }],
                    ..Rim::bare()
                };
                let far = if arc.ends[0] == vertex(1) {
                    arc.ends[1]
                } else {
                    arc.ends[0]
                };
                assert_eq!(far, vertex(3));
                let far = b.vertices[&vertex(3)];
                let d = walled(
                    vec![arc, chord],
                    &[
                        (1, frame.origin()),
                        (3, far),
                        (4, Point3::new(iv0(tip[0]), iv0(tip[1]), iv0(tip[2]))),
                    ],
                    geom_brep::FaceSense::ALONG,
                );
                let got = parted(
                    (&s, &b, about(at, 1e-2)),
                    (&plane, &d, about((0.0, 0.0), 1e-2)),
                    (WALL, 0),
                );
                assert_eq!(got, turned == 0.0, "{c:?}, turned {turned:e}");
            }
        }
    }
}
