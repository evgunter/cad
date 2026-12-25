//! **The census's searches as questions, a box against its members**: whether
//! another edge overlaps a line, two edges' wedges overlap, two boundaries
//! share a run, and two faces of one plane share interior or meet at a place.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::{BTreeMap, BTreeSet};

use geom_core::test_support::members::{self, Draw, Off, Tally, off, trial};
use geom_core::{Decide, Interval, Point3, Tol, Vec3};

use super::*;
use crate::euler::{FaceSurface, MefSite, MevSite};
use crate::props::AtRestPolicy;
use geom_brep::EdgeCurveSpec;

fn band() -> Band {
    members::band(Tol::witness())
}

/// `at`, moved to about an edge of the band, still or with the parameter: a
/// curve's certificate holds over a box a part of the band's zero wide, so
/// that is where a [`narrow`] one has a reading that turns.
fn moved(draw: &mut Draw, at: f64) -> Off {
    let eps = Tol::witness().eps();
    let by = [0.0, 0.0, 0.0, 0.3, 0.97, 1.03, 5.0, 9.95, 10.05, 30.0].map(|n| n * eps);
    let near = draw.pick(&by);
    let by = draw.pick(&[near, near, near, 1e-3]);
    let sign = draw.pick(&[-1.0, 1.0]);
    (at, sign * by, draw.pick(&[0.0, 0.0, 1.0, -1.0]))
}

/// `at`, moved to an edge of the band and through it with the parameter: how
/// deep two abutting faces reach into each other turns over the box.
fn turning(draw: &mut Draw, at: f64) -> Off {
    let by = draw.pick(&[-10.05, -9.95, -1.03, -0.97, 0.97, 1.03, 9.95, 10.05]);
    (at, by * Tol::witness().eps(), draw.pick(&[-1.0, 1.0]))
}

/// Half a box's width, over which a body is built.
fn narrow(draw: &mut Draw) -> f64 {
    draw.pick(&[0.05, 0.1, 0.2, 0.3]) * Tol::witness().eps()
}

/// The boxes of `pose`, each `half` wide, against their members: `boxes`
/// is over a box and `points` at a point.
fn run<P: core::fmt::Debug, O: PartialEq + Ord + Copy + core::fmt::Debug>(
    (site, seed, count): (&str, u64, usize),
    half: impl Fn(&mut Draw) -> f64,
    mut pose: impl FnMut(&mut Draw) -> P,
    boxes: impl Fn(Interval, &P) -> Option<O>,
    points: impl Fn(f64, &P) -> Option<O>,
) -> Tally {
    let tol = Tol::witness();
    let mut draw = Draw(seed);
    let mut tally = Tally::default();
    let mut said = BTreeMap::new();
    for _ in 0..count {
        let pose = pose(&mut draw);
        let half = half(&mut draw);
        trial(
            &mut tally,
            (half, tol),
            |p| {
                let got = boxes(p, &pose);
                *said.entry(got).or_insert(0) += 1;
                got
            },
            |p| points(p, &pose),
            || format!("{pose:?} ±{half:e}"),
        );
    }
    eprintln!("{site}: {said:?} {tally:?}");
    tally
}

fn flat<T: Decide>([x, y]: [T; 2]) -> Point3<T> {
    Point3::new(x, y, T::zero())
}

/// A body grown by `grow`, off the record: what the operators read of it is
/// no part of a question's. `None` where they refuse a box wider than a
/// curve's certificate allows.
fn grown<T: AtRestPolicy, K>(grow: impl FnOnce(&mut Body<T>) -> Option<K>) -> Option<(Body<T>, K)> {
    let mut body = Body::<T>::new();
    let (keys, _) = k_stats::detached(|| grow(&mut body));
    keys.map(|keys| (body, keys))
}

/// An edge alone in `body`, between two points or along an arc.
fn lone<T: AtRestPolicy>(body: &mut Body<T>, side: &Side<T>) -> Option<EdgeKey> {
    let born = body.mvfs(side.from, geom_brep::FaceSense::ALONG).ok()?;
    let site = MevSite::Lone {
        r#loop: born.r#loop,
    };
    let made = body.mev(site, side.to, side.spec()?, Tol::witness());
    made.ok().map(|made| made.edge)
}

/// A side of a sheet: straight from one point to another, or along a unit
/// circle round `Some` centre, from one angle to another.
struct Side<T: geom_core::Real> {
    from: Point3<T>,
    to: Point3<T>,
    round: Option<(Point3<T>, [f64; 2])>,
}

impl<T: AtRestPolicy> Side<T> {
    fn straight(from: Point3<T>, to: Point3<T>) -> Self {
        Self {
            from,
            to,
            round: None,
        }
    }

    fn circle(centre: Point3<T>) -> geom::Curve3<T> {
        let one = geom_core::Size::fixture(T::one());
        geom::Curve3::circle(centre, Vec3::unit_z(), one, Vec3::unit_x())
    }

    fn round(centre: Point3<T>, angles: [f64; 2]) -> Self {
        let [from, to] = angles.map(|t| Self::circle(centre).eval(T::from_f64(t)));
        Self {
            from,
            to,
            round: Some((centre, angles)),
        }
    }

    fn spec(&self) -> Option<EdgeCurveSpec<T>> {
        match self.round {
            None => Some(EdgeCurveSpec::line_between(self.from, self.to)),
            Some((centre, [t0, t1])) => {
                let circle = geom_brep::StatedCurve::new(Self::circle(centre));
                EdgeCurveSpec::arc_of_circle(circle, T::from_f64(t0), T::from_f64(t1))
            }
        }
    }
}

/// A sheet of `z = 0` within `sides`, counterclockwise: its face up and its
/// face down.
fn sheet<T: AtRestPolicy>(body: &mut Body<T>, sides: &[Side<T>]) -> Option<[FaceKey; 2]> {
    let tol = Tol::witness();
    let plane = |up: Vec3<T>| FaceSurface::New {
        surface: geom::Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), up, Vec3::unit_x()),
        },
        sense: geom_brep::FaceSense::ALONG,
    };
    let seed = body.mvfs(sides[0].from, geom_brep::FaceSense::ALONG).ok()?;
    let mut chain = Vec::new();
    for side in &sides[..sides.len() - 1] {
        let site = match chain.last() {
            None => MevSite::Lone {
                r#loop: seed.r#loop,
            },
            Some(&he) => MevSite::Fan { he1: he, he2: he },
        };
        let made = body.mev(site, side.to, side.spec()?, tol).ok()?;
        chain.push(made.he_minus);
    }
    let last = sides.last().unwrap();
    let first = body.half_edges[chain[0]].edge;
    let first = body.edges[first].he_plus;
    let closed = body
        .mef(
            MefSite::Chords {
                he1: *chain.last().unwrap(),
                he2: first,
            },
            last.spec()?,
            plane(-Vec3::unit_z()),
            tol,
        )
        .ok()?;
    body.set_face_surface(seed.face, plane(Vec3::unit_z()))
        .ok()?;
    Some([seed.face, closed.face])
}

/// A line edge from one place to another, `[x, y]` each.
type Segment = [[Off; 2]; 2];

fn segment<T: AtRestPolicy>(p: T, ends: &Segment) -> Side<T> {
    let [from, to] = ends.map(|at| flat(at.map(|o| off(p, o))));
    Side::straight(from, to)
}

/// A segment about the unit one, end to end with it, apart from it, or over
/// some of it.
fn beside(draw: &mut Draw) -> Segment {
    let from = draw.pick(&[-1.5, -0.5, 0.0, 0.5, 1.0]);
    let to = from + draw.pick(&[0.5, 1.0]);
    // Level with the unit one more often than leaning.
    let level = moved(draw, 0.0);
    let other = moved(draw, 0.0);
    let ends = draw.pick(&[[level; 2], [level; 2], [level, other]]);
    [[moved(draw, from), ends[0]], [moved(draw, to), ends[1]]]
}

#[test]
fn an_edge_that_overlaps_a_line_records_what_every_member_records() {
    fn read<T: AtRestPolicy>(p: T, others: &[Segment]) -> Option<bool> {
        let unit = [[0.0, 0.0], [1.0, 0.0]].map(|at| at.map(|x| (x, 0.0, 0.0)));
        let (body, one) = grown(|body| {
            let one = lone(body, &segment(p, &unit))?;
            for other in others {
                lone(body, &segment(p, other))?;
            }
            Some(one)
        })?;
        line_holds_another_edge(&body, [one, one], band()).ok()
    }
    let tally = run(
        ("line held", 0x1125_3001, 4_000),
        narrow,
        |draw| -> Vec<Segment> {
            (0..draw.pick(&[1usize, 2, 3]))
                .map(|_| beside(draw))
                .collect()
        },
        |p, others| read(p, others),
        |p, others| read(p, others),
    );
    tally.holds("line_holds_another_edge", 800);
}

#[test]
fn two_boundaries_that_share_a_run_record_what_every_member_records() {
    /// A side of a boundary: a segment, or a unit arc round a centre.
    #[derive(Clone, Copy, Debug)]
    enum Bound {
        Straight(Segment),
        Round([Off; 2], [f64; 2]),
    }
    fn read<T: AtRestPolicy>(p: T, sides: &[Vec<Bound>; 2]) -> Option<bool> {
        let (body, [ea, eb]) = grown(|body| {
            let mut grow = |sides: &[Bound]| -> Option<BTreeSet<EdgeKey>> {
                let sides = sides.iter().map(|side| match *side {
                    Bound::Straight(ends) => segment(p, &ends),
                    Bound::Round(at, angles) => Side::round(flat(at.map(|o| off(p, o))), angles),
                });
                sides.map(|side| lone(body, &side)).collect()
            };
            Some([grow(&sides[0])?, grow(&sides[1])?])
        })?;
        shared_edge_run(&body, &ea, &eb, band()).ok()
    }
    let tally = run(
        ("run shared", 0x1125_3002, 3_000),
        narrow,
        |draw| {
            [(); 2].map(|()| {
                (0..draw.pick(&[1usize, 2]))
                    .map(|_| {
                        if draw.pick(&[true, true, false]) {
                            return Bound::Straight(beside(draw));
                        }
                        let at = [moved(draw, 0.0), moved(draw, 0.0)];
                        let from = draw.pick(&[0.0, 1.0, 2.0]);
                        Bound::Round(at, [from, from + draw.pick(&[1.0, 2.0])])
                    })
                    .collect()
            })
        },
        |p, sides| read(p, sides),
        |p, sides| read(p, sides),
    );
    // Whether a point is on a span reads one end undecided and the other
    // past it, at a member a rounding from the band's edge.
    tally.holds_beside("shared_edge_run", 600);
}

#[test]
fn two_edges_wedges_record_what_every_member_records() {
    /// Where a wedge starts and ends about the edge, in quarter turns.
    type Turns = [(f64, Off); 2];
    fn wedge_of<T: Decide>(p: T, turns: &Turns, length: geom_brep::EdgeReach<T>) -> Wedge<T> {
        let ray = |(at, aside): (f64, Off)| {
            let (sin, cos) = (at * core::f64::consts::FRAC_PI_2).sin_cos();
            let (sin, cos, aside) = (T::from_f64(sin), T::from_f64(cos), off(p, aside));
            Vec3::new(cos - sin * aside, sin + cos * aside, T::zero()).normalize()
        };
        let [next, own] = turns.map(ray);
        let middle = 0.5 * (turns[0].0 + turns[1].0);
        Wedge {
            axis: Vec3::unit_z(),
            own,
            next,
            inside: ray((middle, (0.0, 0.0, 0.0))),
            length,
            arm: T::one(),
        }
    }
    fn read<T: AtRestPolicy>(p: T, pairs: &[[Turns; 2]]) -> Option<bool> {
        let up = Point3::new(T::zero(), T::zero(), T::one());
        let (body, edge) = grown(|body| lone(body, &Side::straight(Point3::origin(), up)))?;
        let length =
            crate::cover::departure_reach(&body, body.edge(edge).unwrap(), Point3::origin())
                .unwrap();
        wedges_overlap(
            pairs,
            |pair, side| Ok(wedge_of(p, &pair[side], length)),
            |w| [w.own, w.next, w.inside],
            |w, v| strictly_inside(w, v, band()),
        )
        .ok()
        .map(|which| which.is_some())
    }
    let tol = Tol::witness();
    let tally = run(
        ("wedges", 0x1125_3003, 4_000),
        |draw| draw.half(tol),
        |draw| -> Vec<[Turns; 2]> {
            (0..draw.pick(&[1usize, 2]))
                .map(|_| {
                    // Two wedges side by side, or one a quarter over the other.
                    let mut from = 0.0;
                    [(); 2].map(|()| {
                        let to = from + draw.pick(&[1.0, 1.5]);
                        let turns = [from, to].map(|at| (at, draw.moved(0.0, tol)));
                        from = to + draw.pick(&[0.0, 0.0, 0.25, -0.25]);
                        turns
                    })
                })
                .collect()
        },
        |p, pairs| read(p, pairs),
        |p, pairs| read(p, pairs),
    );
    // A direction outside one bound is outside the wedge, whatever the other
    // reads, and that one's escalation stands beside it at a member.
    tally.holds_beside("wedges_overlap", 700);
}

/// A sheet's shape, its places moved: a block between two corners, or half a
/// unit disc over or under its centre.
#[derive(Clone, Copy, Debug)]
enum Shape {
    Block([Off; 2], [Off; 2]),
    Half([Off; 2], bool),
}

impl Shape {
    fn grow<T: AtRestPolicy>(self, p: T, body: &mut Body<T>) -> Option<[FaceKey; 2]> {
        match self {
            Self::Block(low, high) => {
                let ([x0, y0], [x1, y1]) = (low.map(|o| off(p, o)), high.map(|o| off(p, o)));
                let ring = [[x0, y0], [x1, y0], [x1, y1], [x0, y1]].map(flat);
                let sides = [0, 1, 2, 3].map(|k| Side::straight(ring[k], ring[(k + 1) % 4]));
                sheet(body, &sides)
            }
            Self::Half(at, over) => {
                use core::f64::consts::PI;
                let angles = if over { [0.0, PI] } else { [PI, 2.0 * PI] };
                let arc = Side::round(flat(at.map(|o| off(p, o))), angles);
                let chord = Side::straight(arc.to, arc.from);
                sheet(body, &[arc, chord])
            }
        }
    }
}

/// A block near the unit one: beside it, at its corner, over a part of it, or
/// across it.
fn block(draw: &mut Draw) -> Shape {
    if draw.pick(&[true, false]) {
        // Along the unit one's side `x = 1`, over a part of it or past it.
        let still = |at: f64| (at, 0.0, 0.0);
        let (low, high) = draw.pick(&[(0.25, 0.75), (-0.5, 0.5), (-1.0, 2.0), (0.0, 1.0)]);
        return Shape::Block([turning(draw, 1.0), still(low)], [still(2.0), still(high)]);
    }
    let run = |draw: &mut Draw| {
        let from = draw.pick(&[-1.0, -0.5, 0.0, 0.25, 1.0]);
        [from, from + draw.pick(&[0.5, 1.0, 2.0])].map(|x| moved(draw, x))
    };
    let ([x0, x1], [y0, y1]) = (run(draw), run(draw));
    Shape::Block([x0, y0], [x1, y1])
}

const UNIT: Shape = Shape::Block([(0.0, 0.0, 0.0); 2], [(1.0, 0.0, 0.0); 2]);

/// The two sheets' faces, up and up, or up and down.
fn faces<T: AtRestPolicy>(
    p: T,
    shapes: &[Shape; 2],
    facing: Facing,
) -> Option<(Body<T>, [FaceKey; 2])> {
    let (body, [a, b]) = grown(|body| Some([shapes[0].grow(p, body)?, shapes[1].grow(p, body)?]))?;
    let b = match facing {
        Facing::Same => b[0],
        Facing::Opposite => b[1],
    };
    Some((body, [a[0], b]))
}

/// A pair of faces and how they face.
type Pair = ([Shape; 2], Facing);

fn blocks(draw: &mut Draw) -> Pair {
    let facing = draw.pick(&[Facing::Same, Facing::Opposite]);
    ([UNIT, block(draw)], facing)
}

/// A half disc against a block or another, or two blocks.
fn halves(draw: &mut Draw) -> Pair {
    let half = |draw: &mut Draw| {
        if draw.pick(&[true, false]) {
            // Its chord along the unit block's side `y = 1`.
            let along = draw.pick(&[-0.5, 0.5, 1.5]);
            return Shape::Half([(along, 0.0, 0.0), turning(draw, 1.0)], true);
        }
        let at = [
            draw.pick(&[-1.0, 0.0, 0.5, 2.0]),
            draw.pick(&[-1.0, 0.0, 1.0]),
        ];
        Shape::Half(at.map(|x| moved(draw, x)), draw.pick(&[true, false]))
    };
    let one = draw.pick(&[UNIT, Shape::Half([(0.0, 0.0, 0.0); 2], true)]);
    let other = if draw.pick(&[true, true, false]) {
        half(draw)
    } else {
        block(draw)
    };
    ([one, other], draw.pick(&[Facing::Same, Facing::Opposite]))
}

#[test]
fn two_flat_faces_interiors_record_what_every_member_records() {
    fn read<T: AtRestPolicy>(p: T, (shapes, facing): &Pair) -> Option<bool> {
        let (body, [a, b]) = faces(p, shapes, *facing)?;
        let geo = snapshot(&body);
        let [x, y] = [a, b].map(|f| planar_face(&geo, f).expect("a planar face"));
        planar_interiors_meet(&body, &geo, x, y, *facing, band()).ok()
    }
    let tally = run(
        ("planar", 0x1125_3004, 1_500),
        narrow,
        blocks,
        |p, pair| read(p, pair),
        |p, pair| read(p, pair),
    );
    tally.holds("planar_interiors_meet", 180);
}

#[test]
fn a_place_two_faces_meet_at_records_what_every_member_records() {
    fn read<T: AtRestPolicy>(p: T, (shapes, facing): &Pair) -> Option<bool> {
        let (body, [a, b]) = faces(p, shapes, *facing)?;
        let asked = (CensusRead::PlaceMeets, |_: &MeetingAt<T>| true);
        meeting_witness(&body, &snapshot(&body), (a, b), *facing, band(), asked).ok()
    }
    let tally = run(
        ("place meets", 0x1125_3005, 800),
        narrow,
        halves,
        |p, pair| read(p, pair),
        |p, pair| read(p, pair),
    );
    // A corner with a side outside one bound, whatever the other reads.
    tally.holds_beside("meeting_witness", 100);
}

#[test]
fn a_place_two_faces_rest_at_records_what_every_member_records() {
    macro_rules! read {
        ($p:expr, $pair:expr) => {{
            let (shapes, facing) = $pair;
            let lane = crate::RegionLane::certified();
            faces($p, shapes, *facing).and_then(|(body, [a, b])| {
                rest_place(&body, &snapshot(&body), lane, (a, b), *facing, band()).ok()
            })
        }};
    }
    let tally = run(
        ("place rests", 0x1125_3006, 1_600),
        narrow,
        // A strip along a side holds no point certified in both, so half the
        // poses are a copy of the unit block, every side of it at an edge of
        // the band about its own.
        |draw| {
            if draw.pick(&[true, false]) {
                return halves(draw);
            }
            let low = [turning(draw, 0.0), turning(draw, 0.0)];
            let high = [turning(draw, 1.0), turning(draw, 1.0)];
            let facing = draw.pick(&[Facing::Same, Facing::Opposite]);
            ([UNIT, Shape::Block(low, high)], facing)
        },
        |p: Interval, pair: &Pair| read!(p, pair),
        |p: f64, pair: &Pair| read!(p, pair),
    );
    tally.holds_beside("rest_place", 100);
}
