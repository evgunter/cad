//! **The unrolled wall's own rows** ([`super::wall`]): the islands that the
//! planar reader reads and refuses on it at each scale of ε, and its
//! promise there, that no movement in space by less than ε turns over an
//! island it reads, wherever its vertices and its closing plane stand.

use super::turn::{LoopTurnEdge, LoopTurnUnread, LoopTurnWhy, Region};
use super::turn_rows::{EPS, P, area, band, named, norm, still_turns, sub, thin_loop};
use super::wall::{NoClosedForm, WallClosing, WallEdge, Wave, unrolled};
use super::*;
use crate::joint::Deck;
use crate::pcurves::LiftedRow;
use crate::props::AtRestPolicy;
use core::f64::consts::{PI, TAU};
use geom_brep::{Channel, Pcurve};
use geom_core::test_support::RawEnds;
use geom_core::{Interval, Point3, UnitVec3, Vec3};
use test_utils::fuzz::{self, Rng};

/// An island on the wall of `radius` about `z`, in metres on the wall
/// unrolled from the chart point `at`: each corner, and how far the edge
/// that leaves it rises past its chord at its middle. The edges' curves meet
/// at the corners. The last edge is the one that closes the run.
#[derive(Clone, Debug)]
struct Island {
    radius: f64,
    at: P,
    corners: Vec<(P, f64)>,
    /// Where the vertex at each corner stands: how far from it round the
    /// wall and along it, and how far off the wall.
    stood: Vec<(P, f64)>,
    /// The section that closes the run, where it is not the last edge's own.
    closed_on: Option<Section>,
    /// Whether every other tilted edge is stated about the reversed axis.
    turned: bool,
}

/// The height `c + a·cos u + b·sin u` of a section over the azimuth.
#[derive(Clone, Copy, Debug)]
struct Section {
    c: f64,
    a: f64,
    b: f64,
}

/// An edge between two corners: along the axis, round it, or neither.
enum Edge {
    Ruling,
    Rim,
    Tilted(Section),
}

impl Island {
    fn new(radius: f64, corners: &[P]) -> Self {
        Self {
            radius,
            at: [0.3, 0.0],
            corners: corners.iter().map(|&p| (p, 0.0)).collect(),
            stood: vec![([0.0; 2], 0.0); corners.len()],
            closed_on: None,
            turned: false,
        }
    }

    /// The same with its edges rising past their chords.
    fn bent(mut self, rises: &[f64]) -> Self {
        for (corner, &rise) in self.corners.iter_mut().zip(rises) {
            corner.1 = rise;
        }
        self
    }

    fn at(mut self, at: P) -> Self {
        self.at = at;
        self
    }

    /// The island run the other way.
    fn back(&self) -> Self {
        let n = self.corners.len();
        let corners = (0..n)
            .map(|i| (self.corners[(n - i) % n].0, self.corners[n - 1 - i].1))
            .collect();
        Self {
            corners,
            stood: (0..n).map(|i| self.stood[(n - i) % n]).collect(),
            ..self.clone()
        }
    }

    /// The island closed by the edge that leaves corner `k` of it.
    fn closed_by(&self, k: usize) -> Self {
        let n = self.corners.len();
        let from = |i| (k + 1 + i) % n;
        Self {
            corners: (0..n).map(|i| self.corners[from(i)]).collect(),
            stood: (0..n).map(|i| self.stood[from(i)]).collect(),
            ..self.clone()
        }
    }

    /// Corner `i`'s chart point.
    fn chart(&self, i: usize) -> P {
        let [s, v] = self.corners[i % self.corners.len()].0;
        [self.at[0] + s / self.radius, self.at[1] + v]
    }

    /// The vertex at corner `i`, in metres on the wall unrolled.
    fn vertex(&self, i: usize) -> P {
        let i = i % self.corners.len();
        let ([x, y], [dx, dy]) = (self.corners[i].0, self.stood[i].0);
        [x + dx, y + dy]
    }

    /// The point of space at `at`, in metres on the wall unrolled, and `out`
    /// off the wall.
    fn space(&self, [x, y]: P, out: f64) -> Point3<f64> {
        let (u, far) = (self.at[0] + x / self.radius, self.radius + out);
        Point3::new(far * u.cos(), far * u.sin(), self.at[1] + y)
    }

    /// The vertex at corner `i` in space.
    fn point(&self, i: usize) -> Point3<f64> {
        self.space(self.vertex(i), self.stood[i % self.corners.len()].1)
    }

    /// The section that closes the run, `None` for a ruling.
    fn closing_section(&self) -> Option<Section> {
        let level = |c| Section { c, a: 0.0, b: 0.0 };
        let last = self.corners.len() - 1;
        self.closed_on.or(match self.edge(last) {
            Edge::Ruling => None,
            Edge::Rim => Some(level(self.chart(last)[1])),
            Edge::Tilted(section) => Some(section),
        })
    }

    /// The height of `section` at `x` metres round the wall, and its slope.
    fn height(&self, Section { c, a, b }: Section, x: f64) -> (f64, f64) {
        let (sin, cos) = (self.at[0] + x / self.radius).sin_cos();
        let slope = (b * cos - a * sin) / self.radius;
        (c + a * cos + b * sin - self.at[1], slope)
    }

    /// The foot on `section` of the point `p`, all in metres on the wall
    /// unrolled.
    fn foot(&self, section: Section, p: P) -> P {
        let mut x = p[0];
        for _ in 0..12 {
            let (y, slope) = self.height(section, x);
            x -= (x - p[0] + (y - p[1]) * slope) / (1.0 + slope * slope);
        }
        [x, self.height(section, x).0]
    }

    /// The feet of the run's end and of its start on the section that closes
    /// it.
    fn feet(&self) -> Option<[P; 2]> {
        let last = self.corners.len() - 1;
        self.closing_section()
            .map(|section| [last, 0].map(|i| self.foot(section, self.vertex(i))))
    }

    /// The edge that leaves corner `i`.
    fn edge(&self, i: usize) -> Edge {
        let ([u0, v0], [u1, v1]) = (self.chart(i), self.chart(i + 1));
        let rise = self.corners[i].1;
        if self.corners[i].0[0] == self.corners[(i + 1) % self.corners.len()].0[0] {
            return Edge::Ruling;
        }
        if v0 == v1 && rise == 0.0 {
            return Edge::Rim;
        }
        let (mid, half) = ((u0 + u1) * 0.5, (u1 - u0) * 0.5);
        let tilt = (v1 - v0) / (2.0 * half.sin());
        let bend = if rise == 0.0 {
            0.0
        } else {
            rise / (2.0 * (half * 0.5).sin().powi(2))
        };
        let (sin, cos) = mid.sin_cos();
        Edge::Tilted(Section {
            c: (v0 + v1) * 0.5 - bend * half.cos(),
            a: bend * cos - tilt * sin,
            b: bend * sin + tilt * cos,
        })
    }

    /// The image of the edge that leaves corner `i`, as an edge's chart
    /// image is stated.
    fn row<T: AtRestPolicy>(&self, i: usize, lift: impl Fn(f64) -> T) -> LiftedRow<T> {
        let ([u0, v0], [u1, v1]) = (self.chart(i), self.chart(i + 1));
        let height = |Section { c, a, b }, l: f64| Channel::Free {
            c: lift(c),
            a: lift(a),
            b: lift(b),
            l: lift(l),
        };
        let level = |c| Section { c, a: 0.0, b: 0.0 };
        let azimuth = |phase, winding| Channel::Angle {
            phase: lift(phase),
            winding,
        };
        let ((u, v), (from, to)) = match self.edge(i) {
            Edge::Ruling => ((azimuth(u0, 0), height(level(0.0), 1.0)), (v0, v1)),
            Edge::Rim => ((azimuth(0.0, 1), height(level(v0), 0.0)), (u0, u1)),
            Edge::Tilted(Section { c, a, b }) if self.turned && i.is_multiple_of(2) => {
                let height = height(Section { c, a, b: -b }, 0.0);
                ((azimuth(0.0, -1), height), (-u0, -u1))
            }
            Edge::Tilted(section) => ((azimuth(0.0, 1), height(section, 0.0)), (u0, u1)),
        };
        let span = (lift(from.min(to)), lift(from.max(to)));
        LiftedRow::stated_for_tests(Pcurve::Harmonic { u, v }, span, from <= to)
    }

    /// The curve that closes the run.
    fn closing<T: AtRestPolicy>(&self, lift: impl Fn(f64) -> T) -> WallClosing<T> {
        let (Some(Section { a, b, .. }), Some(feet)) = (self.closing_section(), self.feet()) else {
            return WallClosing::Ruling;
        };
        let normal = UnitVec3::new(
            Vec3::new(-a / self.radius, -b / self.radius, 1.0),
            geom_core::test_support::StandIn::Reading,
            band(1e-9),
        )
        .unwrap()
        .fixture_at(&lift);
        let feet = feet.map(|foot| self.space(foot, 0.0).map(&lift));
        WallClosing::Section { normal, feet }
    }

    /// Its region, each edge moved by the deck that `decks` gives it and
    /// named by the key `keys` does.
    fn region_of<T: AtRestPolicy>(
        &self,
        eps: f64,
        lift: impl Fn(f64) -> T + Copy,
        keys: impl Fn(usize) -> usize,
        decks: impl Fn(usize) -> Deck,
    ) -> Region<'static, T> {
        let n = self.corners.len() - 1;
        let rows: Vec<_> = (0..n)
            .map(|i| self.row(i, lift).moved_for_tests(decks(i)))
            .collect();
        let run: Vec<_> = rows
            .iter()
            .enumerate()
            .map(|(i, row)| WallEdge {
                edge: key(keys(i)),
                from: self.point(i).map(lift),
                to: self.point(i + 1).map(lift),
                row,
            })
            .collect();
        let wall = wall(lift);
        unrolled(
            &run,
            (
                &wall,
                geom::Radius::new(lift(self.radius), band(eps)).unwrap(),
            ),
            self.closing(lift),
            band(eps),
        )
        .unwrap()
    }

    fn region<T: AtRestPolicy>(
        &self,
        eps: f64,
        lift: impl Fn(f64) -> T + Copy,
    ) -> Region<'static, T> {
        self.region_of(eps, lift, |i| i, |_| Deck::IDENTITY)
    }

    /// The reader's answer, `f64`.
    fn read(&self, eps: f64) -> Result<NonzeroSign, LoopTurnUnread> {
        self.region(eps, |x| x).turn(band(eps))
    }

    /// The loop that is read, as a polygon on the wall unrolled at its own
    /// size: from vertex to vertex, along a straight edge as it stands and
    /// along a section, cut into `n` chords, from its own start to its own
    /// end.
    fn sampled(&self, n: u32) -> Vec<P> {
        let mut out = Vec::new();
        let last = self.corners.len() - 1;
        for i in 0..=last {
            out.push(self.vertex(i));
            let (section, [from, to]) = if i == last {
                let (Some(section), Some(feet)) = (self.closing_section(), self.feet()) else {
                    continue;
                };
                (section, feet)
            } else {
                let Edge::Tilted(section) = self.edge(i) else {
                    continue;
                };
                (section, [self.corners[i].0, self.corners[i + 1].0])
            };
            for k in 0..=n {
                let x = from[0] + (to[0] - from[0]) * f64::from(k) / f64::from(n);
                out.push([x, self.height(section, x).0]);
            }
        }
        out
    }
}

fn key(i: usize) -> crate::entity::EdgeKey {
    let LoopTurnEdge::Edge(key) = named(i) else {
        unreachable!("an edge of the run is named by its key")
    };
    key
}

#[expect(
    clippy::disallowed_methods,
    reason = "a fixture's frame, stated square and unit"
)]
fn wall<T: AtRestPolicy>(lift: impl Fn(f64) -> T) -> geom::Frame<T> {
    geom::Frame::new(
        Point3::new(0.0, 0.0, 0.0).map(lift),
        Vec3::unit_z(),
        Vec3::unit_x(),
    )
}

/// A strip `w` wide and `long`, along the axis or round it: its long sides
/// leave the corners 0 and 2.
fn strip(radius: f64, w: f64, long: f64, round: bool) -> Island {
    let corners = if round {
        [[0.0, 0.0], [long, 0.0], [long, w], [0.0, w]]
    } else {
        [[0.0, long], [0.0, 0.0], [w, 0.0], [w, long]]
    };
    Island::new(radius, &corners)
}

/// The radii that a wall has here, and how long a strip round it is.
fn walls(e: f64) -> [(f64, f64); 3] {
    [(1.0, 0.8), (1000.0 * e, 900.0 * e), (12.0 * e, 48.0 * e)]
}

/// The islands whose turn is read, counter-clockwise on the wall seen from
/// outside.
fn read_islands(e: f64) -> Vec<(String, Island)> {
    let mut out = Vec::new();
    for (radius, long) in walls(e) {
        for by in [2.5, 5.0, 9.0] {
            for round in [false, true] {
                let long = if round { long } else { 1.0 };
                let name = format!("{by} ε, round {round}, on a wall of {radius:e}");
                out.push((name, strip(radius, by * e, long, round)));
            }
            // Between two sections that part by `by`, tilted and bent.
            let (w, tilt) = (by * e, 0.3 * long);
            let bow = Island::new(
                radius,
                &[[0.0, 0.0], [long, tilt], [long, tilt + w], [0.0, w]],
            )
            .bent(&[0.2 * long, 0.0, 0.2 * long, 0.0]);
            out.push((format!("{by} ε between two sections, on {radius:e}"), bow));
        }
        // A wide end with a thin tail, its tail along the axis and round it.
        let (wide, thin) = (20.0 * e, 0.3 * e);
        let tail = |long: f64| {
            [
                [-wide, 0.0],
                [long, 0.0],
                [long, thin],
                [0.0, thin],
                [0.0, wide],
                [-wide, wide],
            ]
        };
        out.push((
            format!("a thin tail round a wall of {radius:e}"),
            Island::new(radius, &tail(long * 0.5)),
        ));
        out.push((
            format!("a thin tail along a wall of {radius:e}"),
            Island::new(radius, &tail(1.0).map(|[x, y]| [-y, x])),
        ));
    }
    out
}

/// An island read four ways, run either way at `f64` and at `Interval`,
/// each answer beside the turn it owes. `turn` picks where on the chart it
/// stands (before the seam, across the principal cut, across the seam),
/// which edge closes it, and which way round its sections are stated, so a
/// row that counts its islands meets them all.
fn answers(
    island: &Island,
    eps: f64,
    turn: usize,
) -> Vec<(Island, Result<NonzeroSign, LoopTurnUnread>, NonzeroSign)> {
    let mut placed = island
        .clone()
        .at([[0.3, 0.0], [PI, 2.0], [TAU, -1.0]][turn % 3]);
    placed.turned = turn % 2 == 1;
    let mut out = Vec::new();
    for (run, want) in [
        (placed.clone(), NonzeroSign::Positive),
        (placed.back(), NonzeroSign::Negative),
    ] {
        let run = run.closed_by(turn / 3 % run.corners.len());
        let boxed = run
            .region(eps, Interval::from_certified::<f64>)
            .turn(band(eps));
        out.push((run.clone(), run.read(eps), want));
        out.push((run, boxed, want));
    }
    out
}

/// **Every island that no movement reverses is read**: 2.5 ε wide and up,
/// along the axis and round it, between two tilted sections, and with a
/// thin tail, on a wall of 12 ε, of 1000 ε and of 1 m, either way round.
#[test]
fn the_islands_no_movement_reverses_are_read() {
    for (i, e) in EPS.into_iter().enumerate() {
        for (k, (name, island)) in read_islands(e).into_iter().enumerate() {
            for (run, got, want) in answers(&island, e, 5 * k + i) {
                assert_eq!(got, Ok(want), "ε {e:e}: {name}: {run:?}");
            }
        }
    }
}

/// **An island that a movement can turn over refuses, naming the two edges
/// that it brings together**, the closing one among them.
#[test]
fn an_island_a_movement_turns_over_refuses_naming_its_two_edges() {
    for e in EPS {
        for (radius, long) in walls(e) {
            for round in [false, true] {
                let long = if round { long } else { 1.0 };
                let island = strip(radius, 1.5 * e, long, round);
                let all = (0..12)
                    .step_by(5)
                    .flat_map(|turn| answers(&island, e, turn));
                for (run, got, _) in all {
                    let unread = got.expect_err("a strip of 1.5 ε");
                    let LoopTurnWhy::Together(pair) = unread.why else {
                        panic!("ε {e:e}: {run:?}: {unread:?}");
                    };
                    // The run's own long sides, by which edge closes it.
                    let is_long = |i: usize| {
                        let (a, b) = (run.corners[i].0, run.corners[(i + 1) % 4].0);
                        norm(sub(b, a)) > 2.0 * e
                    };
                    let mut want: Vec<_> = (0..4)
                        .filter(|&i| is_long(i))
                        .map(|i| {
                            if i == 3 {
                                LoopTurnEdge::Closing
                            } else {
                                named(i)
                            }
                        })
                        .collect();
                    if pair[0] != want[0] {
                        want.reverse();
                    }
                    assert_eq!(pair.to_vec(), want, "ε {e:e}: {run:?}: {unread:?}");
                }
            }
        }
    }
}

/// Where a point of the wall `at` metres on it unrolled goes, moved from
/// `out` past the wall by `(round, along)`: the image of where it lands. The
/// movement across the axis is the one that turns the point farthest.
fn turned(radius: f64, at: P, out: f64, [round, along]: P) -> P {
    [
        at[0] + radius * (round / (radius + out)).asin(),
        at[1] + along,
    ]
}

/// **On a wall no wider than a few ε a movement carries a point farther
/// round than it goes**: a strip 2.2 ε wide along a wall of 12 ε is turned
/// over by less than ε, and refuses, where on a wall of 1000 ε it is read,
/// and so is one 2.2 ε high round either. Red where the wall is laid out at
/// its own size.
#[test]
fn a_narrow_walls_strip_is_held_to_how_far_a_movement_turns_it() {
    for e in EPS {
        let (small, wide) = (12.0 * e, 1000.0 * e);
        let strip_of = |radius, round| strip(radius, 2.2 * e, 40.0 * e, round);
        let reach = 0.999 * e;
        let onto: Vec<P> = strip_of(small, false)
            .corners
            .iter()
            .map(|&(p, _)| {
                let inward = if p[0] == 0.0 { reach } else { -reach };
                turned(small, p, -2.0 * reach, [inward, 0.0])
            })
            .collect();
        assert!(area(&onto) < 0.0, "ε {e:e}: {onto:?}");
        assert!(strip_of(small, false).read(e).is_err(), "ε {e:e}");
        for island in [
            strip_of(wide, false),
            strip_of(small, true),
            strip_of(wide, true),
        ] {
            assert_eq!(
                island.read(e),
                Ok(NonzeroSign::Positive),
                "ε {e:e}: {island:?}"
            );
        }
    }
}

/// Where the point `at` on a wall of `radius` unrolled, `out` off the wall,
/// goes by a step in space of `reach` along or across the axis at random,
/// and how far off the wall it is then.
fn stepped(rng: &mut Rng, radius: f64, (at, out): (P, f64), reach: f64) -> (P, f64) {
    // From (radius + out, 0, at's height).
    let (t, z) = (rng.range(0.0, TAU), rng.range(-1.0, 1.0));
    let flat = reach * (1.0 - z * z).sqrt();
    let (x, y) = (radius + out + flat * t.cos(), flat * t.sin());
    // atan2: turn — how far round the wall the step carries the point
    let round = radius * y.atan2(x);
    ([at[0] + round, at[1] + reach * z], x.hypot(y) - radius)
}

/// `poly` on a wall of `radius`, each point standing up to 2 ε off the wall
/// and moved in space by just under `e`: at random, or down its area's own
/// slope, turned as far as the movement can turn it, which is the worst way
/// found.
fn moved(rng: &mut Rng, radius: f64, poly: &[P], e: f64, worst: bool) -> Vec<P> {
    let reach = 0.999 * e;
    let n = poly.len();
    if !worst {
        return poly
            .iter()
            .map(|&at| {
                let out = rng.range(-2.0, 2.0) * reach;
                stepped(rng, radius, (at, out), reach).0
            })
            .collect();
    }
    let mut now = poly.to_vec();
    for _ in 0..4 {
        now = (0..n)
            .map(|i| {
                let d = sub(now[(i + 1) % n], now[(i + n - 1) % n]);
                let len = norm(d);
                let s = if len > 0.0 { reach / len } else { 0.0 };
                turned(radius, poly[i], -2.0 * reach, [-d[1] * s, d[0] * s])
            })
            .collect();
    }
    now
}

/// An island between two steep sections over one stretch of azimuth, whose
/// crests stand a few ε apart along the axis for each unit of their slope:
/// as far as a plane that holds both ends to ε can put its crest off
/// another's. `None` as [`thin_island`].
fn crests(rng: &mut Rng, e: f64) -> Option<Island> {
    let radius = [1.0, rng.log_uniform(11.0 * e, 1000.0 * e)][rng.below(2)];
    let half = radius * rng.range(0.01, 0.3);
    let slope = rng.log_uniform(3.0, 100.0);
    let rise = [-0.5, 0.5][rng.below(2)] * slope * half;
    let apart = rng.range(-2.0, 2.0) * slope * e;
    let island = Island::new(radius, &[[-half, 0.0], [half, 0.0]])
        .bent(&[rise, rise + apart])
        .at([rng.range(0.0, TAU), rng.range(-2.0, 2.0)]);
    carried(&island, e).then(|| stand_off(rng, island, e))?
}

/// Whether no edge of `island` is a section steep or bent past what its
/// coefficients hold to a thousandth of ε, which is no curve that a body
/// carries.
fn carried(island: &Island, e: f64) -> bool {
    (0..island.corners.len()).all(|i| match island.edge(i) {
        Edge::Tilted(Section { c, a, b }) => (c.abs() + a.abs() + b.abs()) * 1e-16 < 1e-3 * e,
        Edge::Ruling | Edge::Rim => true,
    })
}

/// An island with parts between a tenth of ε and thirty ε across, on a wall
/// of eleven ε to a metre, along the axis or round it, two in three with
/// vertices and a closing plane that stand off its curves ([`stand_off`]):
/// `None` where it would go round the wall or cross itself, or an edge of it
/// is no section to be stated.
fn thin_island(rng: &mut Rng, e: f64) -> Option<Island> {
    let radius = [1.0, rng.log_uniform(11.0 * e, 1000.0 * e)][rng.below(2)];
    let mut corners: Vec<P> = thin_loop(rng, e).0.iter().map(|c| c.0).collect();
    if corners.len() < 3 {
        return None;
    }
    if rng.below(2) == 0 {
        for p in &mut corners {
            *p = [-p[1], p[0]];
        }
    }
    let far = corners.iter().map(|p| p[0].abs()).fold(0.0, f64::max);
    let at = [rng.range(0.0, TAU), rng.range(-2.0, 2.0)];
    if far >= 2.5 * radius {
        return None;
    }
    let mut island = {
        let bend = |rng: &mut Rng| {
            if rng.below(3) == 0 {
                rng.range(-2.0, 2.0) * e
            } else {
                0.0
            }
        };
        let rises: Vec<f64> = corners.iter().map(|_| bend(rng)).collect();
        Island::new(radius, &corners).bent(&rises).at(at)
    };
    let held = carried(&island, e);
    island.turned = rng.below(2) == 0;
    if held && rng.below(3) > 0 {
        island = stand_off(rng, island, e)?;
    }
    (held && is_simple(&island.sampled(24))).then_some(island)
}

/// `island` with its vertices and its closing plane off its curves, as far
/// as a body's certificates let them: a curve's end stands up to ε off the
/// wall and its vertex up to ε off that, and the closing's feet, on the wall
/// itself, up to ε off theirs. `None` where the tries find no such plane.
fn stand_off(rng: &mut Rng, mut island: Island, e: f64) -> Option<Island> {
    let (radius, last) = (island.radius, island.corners.len() - 1);
    for i in 0..=last {
        // The closing's certificate holds its two vertices to the wall.
        let out = if i == 0 || i == last { 0.0 } else { 0.99 };
        let end = ([0.0; 2], rng.range(-out, out) * e);
        let reach = [0.3, 0.99][rng.below(2)] * e;
        island.stood[i] = stepped(rng, radius, end, reach);
    }
    let Some(own) = island.closing_section() else {
        return Some(island);
    };
    for _ in 0..20 {
        // Off by up to ε along the plane's normal.
        let steep = (own.a.hypot(own.b) / radius).hypot(1.0);
        island.closed_on = Some(Section {
            c: own.c + rng.range(-1.0, 1.0) * e * steep,
            ..own
        });
        let feet = island.feet()?;
        let held = [last, 0].into_iter().zip(feet).all(|(i, foot)| {
            let [dx, dy] = sub(foot, island.vertex(i));
            dx.hypot(dy).hypot(island.stood[i].1) < 0.999 * e
        });
        if held {
            return Some(island);
        }
    }
    None
}

/// Whether no two edges of `poly` cross: a loop that does bounds no region,
/// and has no one turn.
fn is_simple(poly: &[P]) -> bool {
    let n = poly.len();
    let side = |[a, b]: [P; 2], p: P| area(&[a, b, p]) > 0.0;
    let edge = |i: usize| [poly[i], poly[(i + 1) % n]];
    (0..n).all(|i| {
        (i + 2..n).filter(|&k| (k + 1) % n != i).all(|k| {
            let (e, f) = (edge(i), edge(k));
            side(e, f[0]) == side(e, f[1]) || side(f, e[0]) == side(f, e[1])
        })
    })
}

/// **The promise on a wall: no movement in space by less than ε turns over
/// an island that the reader reads.** Its vertices stand off its curves, and
/// the chord that closes it off them, as far as certificates allow. Its
/// points stand up to 2 ε off the wall and are moved by just under ε at
/// random and by the worst movement found; where the reader read the island,
/// the moved one still turns that way. Both readings and refusals are met,
/// on narrow walls and between two steep crests ([`crests`]) too.
///
/// It reddens where the closing is laid through the run's end and not on its
/// plane. What the wall's size takes is held by
/// [`a_narrow_walls_strip_is_held_to_how_far_a_movement_turns_it`].
#[test]
fn no_movement_within_eps_turns_over_an_island_that_is_read() {
    let mut rng = fuzz::start("wall_turn_promise");
    let (mut read, mut narrow, mut crested, mut refused) = (0, 0, 0, 0);
    for i in 0..fuzz::scaled(1600) {
        let e = EPS[i % 3];
        let steep = i % 4 == 3;
        let island = if steep {
            crests(&mut rng, e).filter(|island| is_simple(&island.sampled(24)))
        } else {
            thin_island(&mut rng, e)
        };
        let Some(island) = island else {
            continue;
        };
        // The bends can carry an edge past the corner across from it, and
        // the island is then clockwise: its points are followed the other
        // way round, so that a movement is always held to one sense.
        let mut stood = island.sampled(24);
        let ccw = area(&stood) > 0.0;
        if !ccw {
            stood.reverse();
        }
        let Ok(turn) = island.read(e) else {
            refused += 1;
            continue;
        };
        assert_eq!(
            turn == NonzeroSign::Positive,
            ccw,
            "{island:?}: {}",
            fuzz::replay()
        );
        read += 1;
        narrow += usize::from(island.radius < 20.0 * e);
        crested += usize::from(steep);
        for k in 0..6 {
            let to = moved(&mut rng, island.radius, &stood, e, k == 0);
            assert!(
                still_turns(&to),
                "ε {e:e}: {island:?} turned over by {to:?}: {}",
                fuzz::replay()
            );
        }
    }
    assert!(
        read > 0 && narrow > 0 && crested > 0 && refused > 0,
        "{read} read, {narrow} on a narrow wall, {crested} between two crests, {refused} refused"
    );
}

/// **An edge that the run goes along both ways is left out only where its
/// two images are one**: a spur into the island adds nothing to its length,
/// and the two sides of a seam both stay, since the region lies between
/// them. Red where an edge is told by its key alone.
#[test]
fn an_edge_run_both_ways_is_left_out_on_one_sheet_alone() {
    let (e, r) = (1e-9, 2.0);
    let measure = |wall: Region<'static, f64>| wall.measure().unwrap();
    let near = |got: (f64, f64), want: (f64, f64)| {
        assert!(
            (got.0 - want.0).abs() < 1e-6 && (got.1 - want.1).abs() < 1e-6,
            "{got:?}, not {want:?}"
        );
    };
    let spur = Island::new(
        r,
        &[
            [0.0, 0.0],
            [1.0, 0.0],
            [0.5, 0.0],
            [1.0, 0.0],
            [1.0, 1.0],
            [0.0, 1.0],
        ],
    );
    let spurred = spur.region_of(e, |x| x, |i| if i == 2 { 1 } else { i }, |_| Deck::IDENTITY);
    near(measure(spurred), (2.0, 4.0));
    let once = Deck {
        u: 1,
        ..Deck::IDENTITY
    };
    let round = TAU * r;
    let band = Island::new(r, &[[0.0, 1.0], [0.0, 0.0], [round, 0.0], [round, 1.0]]);
    let seamed = band.region_of(
        e,
        |x| x,
        |i| if i == 2 { 0 } else { i },
        |i| if i == 2 { once } else { Deck::IDENTITY },
    );
    near(measure(seamed), (2.0 * round, 2.0 * round + 2.0));
}

/// **A tilted section's area is its own, and its length bound covers it and
/// is no looser than a thousandth**: against sums over short chords, at
/// `f64` and at `Interval`, whichever edge closes the run. **So are the gaps
/// at its ends**, where its vertices and its closing plane stand off, and
/// whichever way about the axis it is stated. Red where a side runs between
/// its image's ends, where a gap is left out, and where a section that runs
/// back round the axis is laid as if it ran on.
#[test]
fn a_sections_area_and_length_are_its_own() {
    let e = 1e-12;
    for rise in [0.0, 0.4, -0.9] {
        for long in [0.7, 3.0, 5.5] {
            let mut island = Island::new(1.0, &[[0.0, 0.0], [long, 0.5], [long, 3.0], [0.0, 2.0]])
                .bent(&[rise, 0.0, -rise, 0.0]);
            for (k, stands) in (0..8).map(|k| (k, k >= 4)) {
                if stands {
                    island.stood = [[0.05, -0.02], [0.03, 0.04], [-0.04, 0.06], [-0.05, -0.03]]
                        .map(|off| (off, 0.01))
                        .to_vec();
                }
                let mut run = island.closed_by(k % 4);
                run.turned = k % 2 == 1;
                run.closed_on = run
                    .closing_section()
                    .filter(|_| stands)
                    .map(|s| Section { c: s.c + 0.02, ..s });
                let poly = run.sampled(1 << 12);
                let n = poly.len();
                let length: f64 = (0..n).map(|i| norm(sub(poly[(i + 1) % n], poly[i]))).sum();
                let twice = area(&poly);
                let (a, l) = run.region(e, |x| x).measure().unwrap();
                let (ba, bl) = run
                    .region(e, Interval::from_certified::<f64>)
                    .measure()
                    .unwrap();
                for (a, lo, hi) in [(a, l, l), ((ba.lo() + ba.hi()) * 0.5, bl.lo(), bl.hi())] {
                    assert!((a - twice).abs() < 1e-5, "{rise} {long}: {a}, not {twice}");
                    assert!(
                        hi > length - 1e-5 && lo < length * 1.001,
                        "{rise} {long}: [{lo}, {hi}] for {length}"
                    );
                }
            }
        }
    }
}

/// **A short piece of a section keeps the digits of its bulge**, down to
/// the span that ε takes on a wide wall: against the series of
/// `sin h − h·cos h`. Red where that difference is taken as it is written.
#[test]
fn a_short_sections_bulge_keeps_its_digits() {
    let wave = Wave::stated_for_tests([1.0, 0.0]);
    for half in [0.1_f64, 1e-2, 1e-4, 1e-6, 1e-9, 1e-12] {
        let h2 = half * half;
        let lens = half * h2 / 3.0 * (1.0 - h2 / 10.0 * (1.0 - h2 / 28.0 * (1.0 - h2 / 54.0)));
        let want = -4.0 * lens;
        let got = wave.term((-half, half), true).bulge.z;
        assert!((got / want - 1.0).abs() < 1e-9, "{half}: {got}, not {want}");
        let lift = Interval::from_certified::<f64>;
        let boxed = Wave::stated_for_tests([1.0, 0.0].map(lift));
        let got = boxed.term((lift(-half), lift(half)), true).bulge.z;
        for end in [got.lo(), got.hi()] {
            assert!(
                (end / want - 1.0).abs() < 1e-9,
                "{half}: {got:?}, not {want}"
            );
        }
    }
}

/// **An image whose azimuth is no angle is no curve that the wall's edges
/// have**, and is refused.
#[test]
fn a_free_azimuth_has_no_closed_form() {
    let free = |a: f64| Channel::Free {
        c: 0.1,
        a,
        b: 0.2,
        l: 0.0,
    };
    let row = LiftedRow::stated_for_tests(
        Pcurve::Harmonic {
            u: free(0.3),
            v: free(0.5),
        },
        (0.0, 1.0),
        true,
    );
    let point = Point3::new(1.0, 0.0, 0.0);
    let run = [WallEdge {
        edge: key(0),
        from: point,
        to: point,
        row: &row,
    }];
    let radius = geom::Radius::new(1.0, band(1e-9)).unwrap();
    let read = unrolled(
        &run,
        (&wall(|x| x), radius),
        WallClosing::Ruling,
        band(1e-9),
    );
    assert!(matches!(read, Err(NoClosedForm)));
}

/// **A run that ends where it starts is read as it stands**: its closing has
/// no length, and takes nothing from the square that the run goes round.
#[test]
fn a_closing_of_no_length_leaves_the_run_read() {
    let mut corners = vec![[0.0, 0.0], [0.5, 0.0], [0.5, 0.5], [0.0, 0.5]];
    corners.push(corners[0]);
    let read = Island::new(1.0, &corners).read(1e-9);
    assert_eq!(read, Ok(NonzeroSign::Positive));
}

/// **A closing section is charged its whole length, and is laid no farther
/// round than its feet.** A strip along the axis, 1.2 to 1.45 ε wide,
/// closed by a steep plane that holds both its end corners to half of ε and
/// whose section climbs the strip's whole length over one ε of the wall. So
/// the loop is nowhere 2 ε wide, and a movement by less than ε turns it over
/// whichever way the section leans. Red where the section is laid from
/// azimuth to azimuth of the two corners, which are one, and nothing joins
/// it to them, so that the closing has no length.
#[test]
fn a_steep_closing_is_charged_its_whole_length() {
    for e in EPS {
        let (long, climb) = (0.05, 20.0 * e);
        for by in [1.2, 1.3, 1.45] {
            // The closing leaves the last corner, along the ruling at 0.
            let mut island = strip(1.0, by * e, long, false).closed_by(0).at([0.0; 2]);
            for sense in [1.0, -1.0] {
                island.closed_on = Some(Section {
                    c: 0.5 * long,
                    a: 0.0,
                    b: sense / climb,
                });
                for (foot, i) in island.feet().unwrap().into_iter().zip([3, 0]) {
                    let off = norm(sub(foot, island.vertex(i)));
                    assert!(off < 0.51 * e, "ε {e:e}: corner {i} is {off:e} off");
                }
                // Each long side, as it is laid, brought in by less than ε.
                let onto: Vec<P> = island
                    .sampled(64)
                    .into_iter()
                    .map(|[x, y]| [x + 0.999 * e * (0.5 * by * e - x).signum(), y])
                    .collect();
                assert!(area(&onto) < 0.0, "{onto:?}");
                let (_, length) = island.region(e, |x| x).measure().unwrap();
                assert!(length > 2.0 * long, "ε {e:e}: {by} ε: {length}");
                let read = island.read(e);
                assert!(read.is_err(), "ε {e:e}: a strip of {by} ε: {read:?}");
            }
        }
    }
}

/// **An edge that the run goes along both ways is charged a disc on a wall
/// too**: the union of two discs of 1.88 ε with a pinhole at each centre,
/// joined to the border by an edge run in and out. No point of it stands ε
/// off its edges, and its area is past what one cycle is charged. Red where
/// the edges left out are not counted.
#[test]
fn an_edge_left_out_on_a_wall_is_charged_a_disc() {
    for e in EPS {
        let (scale, half) = (0.94 * e, 0.6);
        let open = PI - f64::acos(half / 2.0);
        let (mut corners, mut keys) = (Vec::<P>::new(), Vec::new());
        for (side, turn) in [(1.0, 0.0), (-1.0, PI)] {
            for k in 0..96 {
                let t = turn - open + 2.0 * open * f64::from(k) / 96.0;
                let on = [scale * (side * half + 2.0 * t.cos()), scale * 2.0 * t.sin()];
                corners.push(on);
                keys.push(keys.len());
                if k == 48 {
                    // In to the pinhole, round it clockwise, and out.
                    let (x, t) = (side * half * scale, 1e-3 * e);
                    let bridge = keys.len() - 1;
                    corners.extend([[x, 0.0], [x, t], [x + t, 0.0], [x, 0.0], on]);
                    keys.extend((0..3).map(|i| bridge + 1 + i));
                    keys.extend([bridge, bridge + 5]);
                }
            }
        }
        let island = Island::new(1.0, &corners);
        let region = island.region_of(e, |x| x, |i| keys[i], |_| Deck::IDENTITY);
        let (twice, length) = region.measure().unwrap();
        assert!(twice > 2.0 * e * length, "ε {e:e}: {twice:e}, {length:e}");
        let read = region.turn(band(e));
        assert!(read.is_err(), "ε {e:e}: {read:?}");
    }
}

#[test]
fn zz_probe() {
    let mut rng = fuzz::start("wall_turn_promise");
    for i in 0..fuzz::scaled(1600) {
        let e = EPS[i % 3];
        let steep = i % 4 == 3;
        let island = if steep {
            crests(&mut rng, e).filter(|island| is_simple(&island.sampled(24)))
        } else {
            thin_island(&mut rng, e)
        };
        let Some(island) = island else { continue };
        let mut stood = island.sampled(24);
        let ccw = area(&stood) > 0.0;
        if !ccw { stood.reverse(); }
        if island.read(e).is_err() { continue }
        for k in 0..6 {
            let to = moved(&mut rng, island.radius, &stood, e, k == 0);
            if still_turns(&to) { continue }
            println!("i {i} k {k} eps {e:e} steep {steep} ccw {ccw} {island:#?}");
            println!("chart edges: {:?}", (0..island.corners.len()).map(|c| match island.edge(c) { Edge::Tilted(s) => format!("{s:?}"), Edge::Rim => "rim".into(), Edge::Ruling => "ruling".into()}).collect::<Vec<_>>());
            let region = island.region(e, |x| x);
            let (twice, length) = region.measure().unwrap();
            println!("area reader: twice {:.4} e2, 2eP {:.4} e2 (P {:.4} e)", twice/e/e, 2.0*length/e, length/e);
            let c = (1.0 - 4.0 * e / island.radius).sqrt();
            let laid = |p: &[P]| -> Vec<P> { p.iter().map(|q| [q[0] * c / e, q[1] / e]).collect() };
            let dist = |p: &[P], q: P| (0..p.len()).map(|a| {
                let (s, t) = (p[a], p[(a + 1) % p.len()]);
                let (d, r) = (sub(t, s), sub(q, s));
                let l = d[0]*d[0]+d[1]*d[1];
                let f = if l > 0.0 { ((r[0]*d[0]+r[1]*d[1])/l).clamp(0.0,1.0) } else { 0.0 };
                norm(sub(r, [d[0]*f, d[1]*f]))
            }).fold(f64::MAX, f64::min);
            let wn = |p: &[P], q: P| ((0..p.len()).map(|a| { let (s,t)=(sub(p[a],q),sub(p[(a+1)%p.len()],q)); (s[0]*t[1]-s[1]*t[0]).atan2(s[0]*t[0]+s[1]*t[1]) }).sum::<f64>()/TAU).round();
            for n in [24u32, 48, 96, 384, 3072] {
                let s = laid(&island.sampled(n));
                // deepest point by grid and climb
                let (mut best, mut at) = (0.0, [0.0; 2]);
                let (lo, hi) = s.iter().fold(([f64::MAX;2],[f64::MIN;2]), |(l,h),p| ([l[0].min(p[0]),l[1].min(p[1])],[h[0].max(p[0]),h[1].max(p[1])]));
                for a in 0..200 { for b in 0..200 {
                    let q = [lo[0]+(hi[0]-lo[0])*(f64::from(a)+0.5)/200.0, lo[1]+(hi[1]-lo[1])*(f64::from(b)+0.5)/200.0];
                    let d = dist(&s, q);
                    if d > best && wn(&s, q) != 0.0 { best = d; at = q; }
                } }
                let mut step = 0.5;
                while step > 1e-6 { let mut m = false; for w in [[1.0,0.0],[-1.0,0.0],[0.0,1.0],[0.0,-1.0]] { let q=[at[0]+w[0]*step,at[1]+w[1]*step]; let d=dist(&s,q); if d>best && wn(&s,q)!=0.0 {best=d;at=q;m=true;} } if !m {step*=0.5;} }
                println!("n {n}: area2 {:.4} e2, deepest {best:.6} e at {at:?}; on the 3072-sample it stands {:.6} e, on the 24-sample {:.6} e", area(&s), dist(&laid(&island.sampled(3072)), at), dist(&laid(&island.sampled(24)), at));
                let mut own = island.sampled(n); if !ccw { own.reverse(); }
                println!("   worst movement of that sample still turns: {}", still_turns(&moved(&mut fuzz::start("zz"), island.radius, &own, e, true)));
            }
            // How far each moved point went, laid out.
            let (a, b) = (laid(&stood), laid(&to));
            println!("moved by at most {:.6} e laid out", a.iter().zip(&b).map(|(p,q)| norm(sub(*p,*q))).fold(0.0,f64::max));
            return;
        }
    }
    println!("none red");
}
