//! **A ring torus's corner of a coordinate line and a wall's image, at a
//! vertex the pair shares alone, read as its quadrant** ([`vertex_corner_in`]).
//!
//! A wall's image is a curve round the tube that a plane along the torus's axis
//! cuts, `u = turn + atan2(f(t), off)`, `v = t` ([`Cut`]). It never turns back
//! in `v`. In `u` it turns back at the two equators. Its rate is read only where
//! the plane passes inside the inner equator, `off < 1.5` here, and the corner
//! rests on that: past it the section is one oval, whose chart point is still
//! boxed, and at its tip it runs along the parallel the plane touches.

use core::f64::consts::PI;

use super::*;

/// A plane along the axis of [`ring`]`(2)`, `off` from it, its normal at
/// azimuth `turn`.
#[derive(Clone, Copy, Debug)]
pub(super) struct Cut {
    pub(super) turn: f64,
    pub(super) off: f64,
}

impl Cut {
    /// The distance of the image's point at `t` from the axis's own point of
    /// the plane, along the parallel's chord: `NaN` off the oval.
    pub(super) fn half_chord(self, t: f64) -> f64 {
        let rho = 2.0 + 0.5 * t.cos();
        (rho * rho - self.off * self.off).sqrt()
    }

    pub(super) fn azimuth(self, t: f64) -> f64 {
        self.turn + self.half_chord(t).atan2(self.off)
    }

    /// `du/dt` of the image.
    pub(super) fn slope(self, t: f64) -> f64 {
        let rho = 2.0 + 0.5 * t.cos();
        -self.off * 0.5 * t.sin() / (rho * self.half_chord(t))
    }

    /// The arc over `t`, from vertex `ends[0]`.
    fn rim(self, n: u64, ends: [u64; 2], t: (f64, f64), plus: bool) -> Rim {
        let (sin, cos) = self.turn.sin_cos();
        let mut rim = wall_rim(n, ends, t, plus);
        let across = Vec3::new(iv0(cos), iv0(sin), iv0(0.0));
        rim.recut(|carrier, _| {
            *carrier = Curve3::Spiric {
                frame: geom::Frame::new(origin(), ez(), across),
                ring: geom::RingTorus::fixture(iv0(2.0), iv0(0.5), geom_core::Tol::witness()),
                offset: iv0(self.off),
            };
        });
        let us = &mut rim.uses[0];
        us.image = Some([t.0, t.1].map(|t| p2((self.azimuth(t), t))));
        us.curve = Some(ChartCurve::wall_for_tests(Wall {
            u0: iv0(self.turn),
            offset: iv0(self.off),
            ..wall()
        }));
        rim
    }
}

/// A corner at the oval's point at `t`: the line kept, the way it leaves
/// (`±1`, up its own axis), and the way the wall leaves (`±1`, along `t`).
#[derive(Clone, Copy, Debug)]
pub(super) struct Corner {
    pub(super) cut: Cut,
    pub(super) t: f64,
    pub(super) kept: Kept,
    pub(super) line: f64,
    pub(super) wall: f64,
    /// How far each of the two runs, in the chart.
    pub(super) runs: (f64, f64),
}

impl Corner {
    pub(super) fn at(self) -> (f64, f64) {
        (self.cut.azimuth(self.t), self.t)
    }

    /// The angle round from the line to the wall on the surface, to the left,
    /// in `(0, 2π]`: what the face of [`Self::face`] spans at the vertex.
    pub(super) fn turns(self) -> f64 {
        let (su, sv) = (2.0 + 0.5 * self.t.cos(), 0.5);
        let line = match self.kept {
            Kept::Parallel => (self.line, 0.0),
            Kept::Meridian => (0.0, self.line),
        };
        let wall = (self.wall * self.cut.slope(self.t) * su, self.wall * sv);
        let (cross, dot) = (
            line.0 * wall.1 - line.1 * wall.0,
            line.0 * wall.0 + line.1 * wall.1,
        );
        let angle = cross.atan2(dot);
        if angle > 0.0 { angle } else { angle + TURN }
    }

    /// The face left of the line, from it round to the wall: the loop comes to
    /// vertex 1 down the wall (edge 2, vertex 3) and leaves along the line
    /// (edge 1, vertex 2).
    pub(super) fn face(self) -> Boundary {
        let (at, (along, over)) = (self.at(), self.runs);
        let far = self.line * along;
        let (mut line, tip) = match self.kept {
            Kept::Parallel => {
                let u = (at.0.min(at.0 + far), at.0.max(at.0 + far));
                (
                    parallel(1, [1, 2], at.1, u, true),
                    on_ring(at.0 + far, at.1),
                )
            }
            Kept::Meridian => (
                meridian(1, [1, 2], at.0, (at.1, at.1 + far)),
                on_ring(at.0, at.1 + far),
            ),
        };
        if self.line < 0.0 {
            line.ends.reverse();
            line.uses[0].plus = false;
        }
        let end = self.t + self.wall * over;
        let wall = if self.wall > 0.0 {
            self.cut.rim(2, [1, 3], (self.t, end), false)
        } else {
            self.cut.rim(2, [3, 1], (end, self.t), true)
        };
        let mut b = walled(
            vec![line, wall],
            &[
                (1, on_ring(at.0, at.1)),
                (2, tip),
                (3, on_ring(self.cut.azimuth(end), end)),
            ],
            geom_brep::FaceSense::ALONG,
        );
        let wide = along.max(over) + 0.5;
        b.extent = Some([(at.0 - wide, at.0 + wide), (at.1 - wide, at.1 + wide)]);
        b
    }

    /// [`Self::face`], its sense the one that puts it on the convex side.
    pub(super) fn face_convex(self) -> Boundary {
        let mut b = self.face();
        b.sense = geom_brep::FaceSense::of_same_sense(self.turns() < PI);
        b
    }

    /// Whether the wall comes back over the line itself, which bounds no face.
    pub(super) fn crosses_itself(self) -> bool {
        let at = self.at();
        let away = |k: i32| {
            let t = self.t + self.wall * self.runs.1 * f64::from(k) / 64.0;
            let off = (self.cut.azimuth(t) - at.0) * self.wall;
            ((t - self.t).abs() < self.runs.0).then_some(off > 0.0)
        };
        matches!(self.kept, Kept::Meridian)
            && self.line == self.wall
            && (2..=64).any(|k| away(k).is_some_and(|side| Some(side) != away(1)))
    }

    /// Whether the chart point is on [`Self::face`], within the two edges'
    /// reach of the vertex, as seen from two points of it: rounding decides a
    /// segment that grazes the vertex, and no far point grazes it from both.
    pub(super) fn holds(self, p: (f64, f64)) -> bool {
        self.sees(1.0 / 3.0, p) && self.sees(2.0 / 3.0, p)
    }

    /// Whether the segment to the chart point from a point of the face close to
    /// the vertex, `part` of the corner's angle round from the line, crosses the
    /// two edges an even number of times. So a wall that comes back past the
    /// line's continuation is read as it lies. Close is against the runs and the
    /// nearest equator, over which a wall bends; where that leaves the point on
    /// either edge to rounding, nothing is seen from it.
    fn sees(self, part: f64, (u, v): (f64, f64)) -> bool {
        let at = self.at();
        let (su, sv) = (2.0 + 0.5 * self.t.cos(), 0.5);
        let turns = self.turns();
        let from = {
            let line = match self.kept {
                Kept::Parallel => (self.line, 0.0),
                Kept::Meridian => (0.0, self.line),
            };
            let (sin, cos) = (part * turns).sin_cos();
            let equator = self.t - PI * (self.t / PI).round();
            let by = 1e-2 * self.runs.0.min(self.runs.1).min(equator.abs()) * sv;
            (
                at.0 + by * (line.0 * cos - line.1 * sin) / su,
                at.1 + by * (line.1 * cos + line.0 * sin) / sv,
            )
        };
        let off_line = match self.kept {
            Kept::Parallel => from.1 - at.1,
            Kept::Meridian => from.0 - at.0,
        };
        let off_wall = from.0 - self.cut.azimuth(from.1);
        if off_line.abs().min(off_wall.abs()) < 1e-13 {
            return false;
        }
        let (du, dv) = (u - from.0, v - from.1);
        let across_line = match self.kept {
            Kept::Parallel => {
                (v > at.1) != (from.1 > at.1) && {
                    let along = (from.0 + du * (at.1 - from.1) / dv - at.0) * self.line;
                    0.0 < along && along < self.runs.0
                }
            }
            Kept::Meridian => {
                (u > at.0) != (from.0 > at.0) && {
                    let along = (from.1 + dv * (at.0 - from.0) / du - at.1) * self.line;
                    0.0 < along && along < self.runs.0
                }
            }
        };
        // Over the wall's own `v` the segment crosses it an odd number of times
        // where its two ends there stand on two sides of it.
        let end = self.t + self.wall * self.runs.1;
        let (low, high) = (self.t.min(end), self.t.max(end));
        let across_wall = if dv == 0.0 {
            low < v && v < high && (u > self.cut.azimuth(v)) != (from.0 > self.cut.azimuth(v))
        } else {
            let (a, b) = ((low - from.1) / dv, (high - from.1) / dv);
            let (a, b) = (a.min(b).max(0.0), a.max(b).min(1.0));
            let right = |s: f64| {
                let t = (from.1 + s * dv).clamp(low, high);
                from.0 + s * du > self.cut.azimuth(t)
            };
            a < b && right(a) != right(b)
        };
        across_line == across_wall
    }
}

/// `b` read at vertex 1, shared alone, in the cell `size` about `at`, off its
/// middle.
fn alone(b: &Boundary, at: (f64, f64), size: f64) -> Result<Presentation<'_>, Unpresented> {
    let s = Box::leak(Box::new(ring(2.0)));
    let local = Box::leak(Box::new(at_the_corner()));
    let cell = (
        (at.0 - size, at.0 + 1.2 * size),
        (at.1 - size, at.1 + 1.1 * size),
    );
    on_wall(s, b, local, (&[], &[vertex(1)]), cell)
}

fn is_quadrant(got: &Result<Presentation<'_>, Unpresented>) -> bool {
    matches!(got, Ok(Presentation::Of(q))
        if matches!(q.zero, Zero::Point(Side::XLo, Side::YLo, v) if v == vertex(1)))
}

/// Every way a line and a wall leave one corner of `cut` at `t`.
fn corners(cut: Cut, t: f64) -> impl Iterator<Item = Corner> {
    let ways = [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)];
    [Kept::Parallel, Kept::Meridian]
        .into_iter()
        .flat_map(move |kept| {
            ways.map(|(line, wall)| Corner {
                cut,
                t,
                kept,
                line,
                wall,
                runs: (0.4, 0.4),
            })
        })
}

/// **The corner is its quadrant where convex, and read by nothing where
/// reflex or straight** ([`vertex_corner_in`]): a parallel and a meridian, each
/// way along them and along the wall, on ovals either side of the axis, at the
/// equators, where a wall is square to its parallel and along its meridian, and
/// off them; in both senses of the face. Red if a torus's line is read beside no wall's
/// image, or if a reflex corner is left to a smaller cell.
#[test]
fn a_line_and_a_wall_at_a_vertex_alone_are_a_quadrant_where_convex() {
    let structural = Some(Unpresented::Structural(Stuck::at(vertex(1))));
    let (mut convex, mut straight) = (0, 0);
    for (turn, off) in [(0.0, 0.3), (2.5, 1.2), (-1.0, -0.7)] {
        for t in [0.0, 1.0, -2.0, PI] {
            for c in corners(Cut { turn, off }, t) {
                let (at, mut b) = (c.at(), c.face());
                for along in [true, false] {
                    b.sense = geom_brep::FaceSense::of_same_sense(along);
                    let got = alone(&b, at, 1e-3);
                    let what = format!("{c:?}, {} rad round, along {along}", c.turns());
                    if c.turns().sin().abs() < 1e-9 {
                        straight += 1;
                        assert_eq!(got.err(), structural, "straight, {what}");
                    } else if (c.turns() < PI) == along {
                        convex += 1;
                        assert!(is_quadrant(&got), "convex, {what}: {:?}", got.err());
                    } else {
                        assert_eq!(got.err(), structural, "reflex, {what}");
                    }
                }
            }
        }
    }
    assert_eq!((convex, straight), (72, 48), "corners of each kind");
}

/// **A wall that turns back within a cell is not read there** ([`leaves_line`]):
/// from `t = −0.3`, under the outer equator, it leaves its meridian by a sixth
/// of a radian, turns at the equator and is back at the meridian at `0.3`,
/// where its arc stops a hair short. The cells that stop short of the turn read
/// the corner; one that reaches over it does not, and is left to be split.
///
/// And a wall that comes back past the line's **continuation**, inside the cell
/// and with no end of either edge in reach: a plane a hair inside the inner
/// equator, `off = 1.49985`, the wall leaving up from `0.02` short of the inner
/// equator and the meridian down. Cells of `0.041` to `0.08` hold the return and
/// are not read; cells well short of the turn are. Red if the face is put on the line's
/// other side, or, by the second, if the wall's rate is read at the vertex alone.
#[test]
fn a_wall_that_turns_back_in_the_cell_is_not_read_there() {
    let cut = Cut {
        turn: 0.0,
        off: 1.2,
    };
    let c = Corner {
        cut,
        t: -0.3,
        kept: Kept::Meridian,
        line: 1.0,
        wall: 1.0,
        runs: (0.4, 0.599),
    };
    assert!(cut.slope(-0.3) > 0.0 && cut.slope(0.3) < 0.0);
    // The wall leaves to the meridian's right: the face is left of the wall.
    let mut b = c.face();
    b.sense = geom_brep::FaceSense::AGAINST;
    assert!(c.turns() > PI, "{}", c.turns());
    for (size, read) in [(1e-4, true), (1e-3, true), (0.35, false), (0.5, false)] {
        let got = alone(&b, c.at(), size);
        assert_eq!(is_quadrant(&got), read, "a cell {size}: {:?}", got.err());
        if !read {
            assert_eq!(got.err(), Some(Unpresented::Local(None)), "a cell {size}");
        }
    }
    let c = comes_back();
    let (back, up) = (c.cut.azimuth(PI + 0.021), c.cut.azimuth(PI - 0.01));
    assert!((back - c.at().0) * (up - c.at().0) < 0.0, "it comes back");
    let b = c.face_convex();
    for (size, read) in [
        (1e-5, true),
        (1e-4, true),
        (0.041, false),
        (0.06, false),
        (0.08, false),
    ] {
        let got = alone(&b, c.at(), size);
        assert_eq!(is_quadrant(&got), read, "a cell {size}: {:?}", got.err());
        if !read {
            assert_eq!(got.err(), Some(Unpresented::Local(None)), "a cell {size}");
        }
    }
}

/// A corner whose wall leaves up its tube from just short of the inner equator,
/// turns there and comes back past the continuation of the meridian, which leaves
/// down: no end of either edge is near.
pub(super) fn comes_back() -> Corner {
    Corner {
        cut: Cut {
            turn: 0.4,
            off: 1.49985,
        },
        t: PI - 0.02,
        kept: Kept::Meridian,
        line: -1.0,
        wall: 1.0,
        runs: (1.0, 2.0),
    }
}

/// **A plane past the inner equator gives no wall that is read** ([`Cut`]):
/// at `x = 1.9` the section is one oval, which at `cos t = −1/5` is tangent to
/// the parallel, `du/dt` with no bound. A corner there, one a millionth of a
/// radian under it, and one far off it are read in no cell; the same corner of
/// the plane at `1.49`, just inside, is. Red if such an oval's rate is read as a
/// wall's.
#[test]
fn a_plane_past_the_inner_equator_has_no_corner_read() {
    let of = |off: f64, t: f64, line: f64| Corner {
        cut: Cut { turn: 0.4, off },
        t,
        kept: Kept::Parallel,
        line,
        wall: -1.0,
        runs: (0.4, 0.4),
    };
    let tip = (-0.2f64).acos();
    // The last float whose point is on the oval.
    let mut touch = tip + 1e-12;
    while of(1.9, touch, 1.0).cut.half_chord(touch).is_nan() {
        touch = touch.next_down();
    }
    let near = of(1.9, tip - 1e-6, 1.0).turns().sin().abs();
    assert!((5e-4..5e-3).contains(&near), "{near} off the parallel");
    for (off, t) in [(1.9, touch), (1.9, tip - 1e-6), (1.9, 0.5), (1.49, 0.5)] {
        for line in [1.0, -1.0] {
            let c = of(off, t, line);
            let mut b = c.face();
            b.sense = geom_brep::FaceSense::of_same_sense(c.turns() < PI);
            for size in [1e-3, 1e-6, 1e-9] {
                let got = alone(&b, c.at(), size);
                assert_eq!(
                    is_quadrant(&got),
                    off < 1.5,
                    "{off}, t {t}, {line}, a cell {size}"
                );
            }
        }
    }
}

/// **The quadrant holds the face's part of the cell** (a counterexample
/// search: the seed varies and is logged, the count rides `CAD_FUZZ_EFFORT`):
/// random convex corners, the plane from near the axis to a hair inside the inner
/// equator, half of the corners close to an equator, where the wall turns, their
/// walls up to 2 rad long and so coming back past the line's continuation; and a
/// random cell about the vertex up to the edges' own length. Every sampled point
/// of a presented cell that is on the face ([`Corner::holds`]) lies in the
/// presented rectangle. A corner whose wall comes back over the line itself bounds
/// no face, and is the one kind left out. A share of the cells is presented and
/// holds points, so that a corner read by nothing does not pass.
#[test]
fn a_wall_corners_quadrant_holds_the_faces_part_of_its_cell() {
    let mut rng = test_utils::fuzz::start("wall_corner_quadrant");
    let s = ring(2.0);
    let local = at_the_corner();
    let (mut convex, mut read, mut held, mut back) = (0_u32, 0_u32, 0_u32, 0_u32);
    for case in 0..test_utils::fuzz::scaled(500) {
        let way = |x: f64| if x < 0.5 { 1.0 } else { -1.0 };
        let close = case % 4 >= 2;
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
            kept: if case % 2 == 0 {
                Kept::Parallel
            } else {
                Kept::Meridian
            },
            line: way(rng.unit()),
            wall: way(rng.unit()),
            runs: (
                rng.range(0.05, 1.0),
                rng.range(0.05, if close { 2.0 } else { 0.5 }),
            ),
        };
        if c.turns() >= PI || c.crosses_itself() {
            continue;
        }
        convex += 1;
        let at = c.at();
        let arc = |k: i32| c.cut.azimuth(c.t + c.wall * c.runs.1 * f64::from(k) / 64.0);
        back += u32::from((2..=64).any(|k| (arc(k) - at.0) * (arc(1) - at.0) < 0.0));
        let size = 10f64.powf(rng.range(-4.0, 0.0)) * c.runs.0.min(c.runs.1);
        let mut span = |c: f64| {
            let (lo, hi) = (rng.range(-1.0, 0.3), rng.range(-0.3, 1.0));
            (c + size * lo.min(hi - 0.1), c + size * hi)
        };
        let cell = (span(at.0), span(at.1));
        let b = c.face();
        let got = on_wall(&s, &b, &local, (&[], &[vertex(1)]), cell);
        let Ok(Presentation::Of(q)) = got else {
            continue;
        };
        read += 1;
        let on =
            |(lo, hi): (f64, f64), k: i32, n: i32| lo + (hi - lo) * f64::from(k) / f64::from(n);
        let grid =
            (0..=12).flat_map(|i| (0..=12).map(move |j| (on(cell.0, i, 12), on(cell.1, j, 12))));
        // Either side of the wall, where a face bulges past the leaned side.
        let beside = (0..=48).flat_map(|j| {
            let v = on(cell.1, j, 48);
            [-1e-9, 1e-9].map(|off| (c.cut.azimuth(v) + off, v))
        });
        for (u, v) in grid.chain(beside) {
            if !(cell.0.0 <= u && u <= cell.0.1 && c.holds((u, v))) {
                continue;
            }
            held += 1;
            // The cell may stand whole turns off the corner's own sheet.
            let past = q.past_affine((u, v), true);
            assert!(
                past <= 1e-9 * (1.0 + q.x.1.abs().max(q.y.1.abs())),
                "case {case} {c:?}: the face's ({u}, {v}) stands {past} off {:?} x {:?} ({})",
                q.x,
                q.y,
                test_utils::fuzz::replay()
            );
        }
    }
    println!("convex {convex}, coming back {back}, presented {read}, points held {held}");
    assert!(
        read >= convex / 4 && held >= 10 * read && back >= convex / 40,
        "of {convex} convex corners {back} come back, {read} presented, {held} points held ({})",
        test_utils::fuzz::replay()
    );
}

/// **Two faces of one torus at a vertex they share alone are parted only where
/// their corners are apart** ([`certify_pair`]): the face between a parallel
/// and a wall against the one diagonally opposite certifies. Against the one
/// that shares the parallel's direction, the one that shares the wall's, and a
/// copy of itself, it does not; nor against a face whose own wall, of another
/// plane through the vertex, runs just inside this one's, by a hundredth of a
/// radian or by a tenth, so that the two cross just past the corner. At an equator
/// every wall leaves straight up the tube, whatever its plane, so none can be
/// turned round there: two of other planes are asked, which touch the first's at
/// the vertex and part from it, or cross into it, at second order, and none is
/// certified. In either order. Red if a quadrant is read on the wrong side of an
/// edge.
#[test]
fn two_wall_corners_at_a_vertex_alone_certify_only_where_apart() {
    let (s, local) = (ring(2.0), at_the_corner());
    let near = Near {
        edges: Vec::new(),
        vertices: vec![vertex(1)],
    };
    let ready = |c: Corner| {
        let mut b = c.face();
        b.sense = geom_brep::FaceSense::of_same_sense(c.turns() < PI);
        b
    };
    for (off, t) in [(0.3, 1.0), (1.2, 0.0), (-0.7, -2.0)] {
        let cut = Cut { turn: 0.4, off };
        let of = |cut: Cut, line: f64, wall: f64| Corner {
            cut,
            t,
            kept: Kept::Parallel,
            line,
            wall,
            runs: (0.4, 0.4),
        };
        let one = of(cut, 1.0, 1.0);
        let at = one.at();
        let cell = ((at.0 - 1e-3, at.0 + 1.2e-3), (at.1 - 1e-3, at.1 + 1.1e-3));
        // The face from the parallel's other way, its wall another plane's
        // through the vertex, turned `by` round toward the first's parallel.
        let over = |by: f64| {
            let rho = 2.0 + 0.5 * t.cos();
            // How far round from the meridian the wall of a plane `off` leaves.
            let heading = |off: f64| {
                let c = Cut { turn: 0.0, off };
                (rho * c.slope(t)).atan2(0.5)
            };
            let (mut lo, mut hi) = (-1.49, 1.49);
            let want = heading(off) + by;
            let rising = heading(hi) > heading(lo);
            for _ in 0..200 {
                let m = 0.5 * (lo + hi);
                if (heading(m) < want) == rising {
                    lo = m;
                } else {
                    hi = m;
                }
            }
            let off = 0.5 * (lo + hi);
            let turned = Cut { turn: 0.0, off };
            let gap = (heading(off) - want).abs();
            (
                Cut {
                    turn: at.0 - turned.azimuth(t),
                    off,
                },
                gap,
            )
        };
        let mut others = vec![
            (of(cut, -1.0, -1.0), true, "diagonally opposite"),
            (of(cut, 1.0, -1.0), false, "along the parallel"),
            (of(cut, -1.0, 1.0), false, "along the wall"),
            (one, false, "on itself"),
        ];
        if t != 0.0 {
            for by in [0.01, 0.1] {
                let (cut, gap) = over(by);
                assert!(gap < 1e-9, "a plane {by} round, off {off}: {gap}");
                others.push((of(cut, -1.0, 1.0), false, "crossing just past the corner"));
            }
        } else {
            for off in [0.3, -0.7, 1.4] {
                let turned = Cut { turn: 0.0, off };
                let cut = Cut {
                    turn: at.0 - turned.azimuth(t),
                    off,
                };
                others.push((of(cut, -1.0, 1.0), false, "touching at the equator"));
            }
        }
        for (other, parted, what) in others {
            let (bx, by) = (ready(one), ready(other));
            let piece = |b, n: u64| Piece {
                toward: None,
                face: slotmap::KeyData::from_ffi((1u64 << 32) | n).into(),
                surface: &s,
                whole: false,
                boundary: b,
                u: cell.0,
                v: cell.1,
                local: &local,
                ball: Ball::holding(origin(), origin()),
            };
            let (x, y) = (piece(&bx, 1), piece(&by, 2));
            for (x, y) in [(&x, &y), (&y, &x)] {
                let got = certify_pair(x, y, &near, band());
                assert_eq!(
                    matches!(got, Outcome::Certified { .. }),
                    parted,
                    "{what}, off {off}, t {t}, {other:?}: {got:?}"
                );
            }
        }
    }
}

/// The horn `short` rad before the inner equator: the wall leaves up beside its
/// meridian, turns on the equator and is back over the meridian as far past it.
pub(super) fn horn(short: f64) -> Corner {
    Corner {
        cut: Cut {
            turn: 0.4,
            off: 1.2,
        },
        t: PI - short,
        kept: Kept::Meridian,
        line: 1.0,
        wall: 1.0,
        runs: (0.4, 0.4),
    }
}

/// How far [`horn`]'s wall gets off its meridian before it comes back, in metres.
pub(super) fn off_the_meridian(short: f64) -> f64 {
    let cut = horn(short).cut;
    (cut.azimuth(PI) - cut.azimuth(PI - short)).abs() * 1.5
}

/// `c`'s wall read off its meridian ([`leaves_line`]) over the cell `size` about
/// the corner.
fn off_its_meridian(c: Corner, size: f64) -> Result<(), Unpresented> {
    let (s, b, at) = (ring(2.0), c.face(), c.at());
    let h = b.edges[1].uses[0].curve.clone().expect("a wall");
    let (_, (t0, t1)) = b.edges[1].over().expect("an arc");
    let side = if c.wall * c.cut.slope(c.t) > 0.0 {
        1.0
    } else {
        -1.0
    };
    let reach = Presented::corner_rect(
        &s,
        Map::Chart,
        ((at.0 - size, at.0 + size), (at.1 - size, at.1 + size)),
    );
    let way = if c.line > 0.0 {
        Sign::Positive
    } else {
        Sign::Negative
    };
    leaves_line(
        vertex(1),
        &reach,
        false,
        &h,
        (certified_lo(*t0), certified_hi(*t1)),
        End::of(&b.edges[1], vertex(1)).expect("an end"),
        (Axis::U, side),
        Some(way),
        [iv0(at.0), iv0(at.1)],
        band(),
    )
}

/// **A wall that comes back over its meridian before it is past the band off it
/// is read on no side of it** ([`stands_clear`]): [`horn`], from `1e-7` to `1e-2`
/// rad short of the inner equator, the wall at most `3e-15` to `3e-5` m off the
/// meridian before it turns. Under the band the corner is `Structural`, in a cell
/// of any size, by the line's walk and by the quadrant at the vertex alone; past it
/// the line's walk reads a cell short of the turn, and the quadrant is not refused at
/// once. So at ε `1e-9` the first three are refused and `1e-3` is read. Read, such a corner is the sliver between the two, where the face is all
/// the rest: the loop as stored crosses itself. Red if the sign at the vertex
/// is enough.
#[test]
fn a_wall_back_over_its_meridian_within_the_band_is_read_on_no_side() {
    let (zero, escalate) = (band().zero(), band().escalate());
    let refused = Unpresented::Structural(Stuck::at(vertex(1)));
    let (mut under, mut past) = (0, 0);
    for k in 2..=7 {
        let short = 10_f64.powi(-k);
        let (c, gap) = (horn(short), off_the_meridian(short));
        let mut b = c.face();
        b.sense = geom_brep::FaceSense::of_same_sense(c.turns() < PI);
        for size in [1e-2 * short, 1e-4 * short] {
            let (line, quadrant) = (off_its_meridian(c, size), alone(&b, c.at(), size));
            let what = format!("{short:e} short, {gap:e} m off, a cell {size:e}");
            if gap < zero {
                under += 1;
                assert_eq!(line, Err(refused.clone()), "{what}");
                assert_eq!(quadrant.err(), Some(refused.clone()), "alone, {what}");
            } else if gap > 1.1 * escalate {
                past += 1;
                assert_eq!(line, Ok(()), "{what}");
                assert_ne!(quadrant.err(), Some(refused.clone()), "alone, {what}");
            }
        }
    }
    assert!(
        under >= 4 && past >= 2,
        "{under} under the band, {past} past it"
    );
}

/// **Such a corner stops its pair at once** ([`horn`]): read along its next edge
/// from the shared wall it is declined in every cell ([`along_the_next_edge`]), and
/// two faces with it at one shared vertex and meridian are refused without a cell
/// cut. Opening wide, `0.3` rad short, the wall is read along its meridian. Red if a
/// corner in the band is left to a smaller cell.
#[test]
fn a_corner_within_the_band_is_refused_with_no_cell_cut() {
    let s = ring(2.0);
    let local = at_the_corner();
    let mut under = 0;
    for short in [0.3, 1e-5, 1e-6, 1e-7] {
        let (c, gap) = (horn(short), off_the_meridian(short));
        let mut b = c.face();
        b.sense = geom_brep::FaceSense::of_same_sense(c.turns() < PI);
        b.facts = Some(notch_facts());
        let (at, size) = (c.at(), 1e-2 * short);
        let piece = |n| Piece {
            toward: None,
            face: face(n),
            surface: &s,
            whole: false,
            boundary: &b,
            u: (at.0 - size, at.0 + size),
            v: (at.1 - size, at.1 + size),
            local: &local,
            ball: Ball::holding(origin(), origin()),
        };
        let (x, y) = (piece(1), piece(2));
        let what = format!("{short:e} short, {gap:e} m off");
        let along = along_the_next_edge(&x, 1, 0, vertex(1), band()).map(|_| ());
        if gap > band().escalate() {
            assert!(short < 0.1 || along.is_ok(), "{what}: {along:?}");
            continue;
        }
        under += 1;
        assert_eq!(along, Err(Declined::Always), "{what}");
        let near = Near {
            edges: vec![(0, 0)],
            vertices: vec![vertex(1)],
        };
        let got = certify_pair(&x, &y, &near, band());
        assert!(matches!(got, Outcome::Refuse(_)), "{what}: {got:?}");
    }
    assert!(under >= 2, "{under} within the band");
}

/// **A wall square to its parallel is read however near its turn is**
/// ([`stands_clear`]): at an equator, on it and up to a rounding either side, the
/// wall turns in `u`, along the parallel, beside the vertex. Its distance off the
/// parallel grows on, so the corner, square, is the quadrant. Red if a turn along
/// the line ends the stretch.
#[test]
fn a_wall_square_to_its_parallel_is_read_with_its_turn_beside_the_vertex() {
    for equator in [0.0, PI] {
        for by in [0.0, 1e-15, 1e-12, 1e-9, 1e-6] {
            for t in [equator - by, equator + by] {
                let cut = Cut {
                    turn: 0.4,
                    off: 1.2,
                };
                for c in corners(cut, t).filter(|c| matches!(c.kept, Kept::Parallel)) {
                    let mut b = c.face();
                    b.sense = geom_brep::FaceSense::of_same_sense(c.turns() < PI);
                    let got = alone(&b, c.at(), 1e-3);
                    assert!(is_quadrant(&got), "{c:?}: {:?}", got.err());
                }
            }
        }
    }
}
