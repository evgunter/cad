//! **The census's searches as questions, a box against its members**: whether
//! another edge overlaps a line, two edges' wedges overlap, two boundaries
//! share a run, two faces of one plane share interior, meet or rest at a place,
//! and a probe's vertices lie inside or outside. The two attempts at whether
//! faces share interior are drawn against each other here on a plane, and on a
//! curved carrier in `curved_attempt_rows`.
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
    draw.pick(&[0.04, 0.09, 0.2, 0.3]) * Tol::witness().eps()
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
        read,
        read,
    );
    // Whether a point is on a span reads one end undecided and the other
    // past it, at a member a rounding from the band's edge.
    tally.holds_beside("shared_edge_run", 600);
}

#[test]
fn two_edges_wedges_record_what_every_member_records() {
    /// Where a wedge starts and ends about the edge, in quarter turns.
    type Turns = [(f64, Off); 2];
    fn wedge_of<T: Decide>(
        p: T,
        turns: &Turns,
        (edge, run, [f_plus, f_minus]): (EdgeKey, geom_brep::LeverBounds<T>, [FaceKey; 2]),
    ) -> Wedge<T> {
        let sheet = |dir, face, outward_ccw| Sheet {
            ray: WedgeRay { dir, run },
            face,
            outward_ccw,
        };
        let ray = |(at, aside): (f64, Off)| {
            let (sin, cos) = (at * core::f64::consts::FRAC_PI_2).sin_cos();
            let (sin, cos, aside) = (T::from_f64(sin), T::from_f64(cos), off(p, aside));
            Vec3::new(cos - sin * aside, sin + cos * aside, T::zero()).normalize()
        };
        let [next, own] = turns.map(ray);
        let middle = 0.5 * (turns[0].0 + turns[1].0);
        Wedge {
            edge,
            axis: Vec3::unit_z(),
            at: Point3::origin(),
            own: sheet(own, f_plus, true),
            next: sheet(next, f_minus, false),
            inside: ray((middle, (0.0, 0.0, 0.0))),
            tied: None,
        }
    }
    fn read<T: AtRestPolicy>(p: T, pairs: &[[Turns; 2]]) -> Option<bool> {
        let up = Point3::new(T::zero(), T::zero(), T::one());
        let (body, edge) = grown(|body| lone(body, &Side::straight(Point3::origin(), up)))?;
        let length =
            crate::cover::departure_reach(&body, body.edge(edge).unwrap(), Point3::origin())
                .unwrap();
        let record = body.edge(edge).unwrap().record();
        let walls = [record.he_plus, record.he_minus].map(|he| body.face_of_half_edge(he).unwrap());
        wedges_overlap(
            pairs,
            |pair, side| {
                let edge = (edge, length.outside_the_arm(), walls);
                Ok(wedge_of(p, &pair[side], edge))
            },
            Wedge::probes,
            |w, v| strictly_inside(&body, w, v, band()),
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
    let tally = run(("planar", 0x1125_3004, 1_500), narrow, blocks, read, read);
    tally.holds("planar_interiors_meet", 180);
}

/// **A corner with no point refuses two flat faces**, whatever another probe
/// finds. The two blocks share interior, and every other corner says so.
#[test]
fn a_corner_with_no_point_refuses_two_flat_faces() {
    let still = |x: f64| (x, 0.0, 0.0);
    let block = |at: f64| Shape::Block([still(at); 2], [still(at + 1.0); 2]);
    let (body, [a, b]) = faces(0.0, &[block(0.0), block(0.5)], Facing::Same).unwrap();
    let mut geo = snapshot(&body);
    let read = |geo: &Geo<f64>| {
        let [x, y] = [a, b].map(|f| planar_face(geo, f).unwrap());
        planar_interiors_meet(&body, geo, x, y, Facing::Same, band())
    };
    assert_eq!(read(&geo), Ok(true));
    let corner = planar_face(&geo, a).unwrap().boundary.first().copied();
    geo.vmap.remove(&corner.unwrap());
    assert_eq!(read(&geo), Err(InteriorsUnread::Unbuilt));
}

/// **A fault that the search for a place meets is the pair's refusal**, and any
/// other refusal of it passes on to the pieces.
#[test]
fn a_fault_met_by_the_search_for_a_place_is_not_passed_on() {
    let asked = std::cell::Cell::new(0);
    let read = |place: NoPlace| {
        asked.set(0);
        faces_shared(
            || Err(place),
            || {
                asked.set(asked.get() + 1);
                Ok(false)
            },
        )
    };
    let [undecided, unbuilt] =
        [InteriorsUnread::Undecided, InteriorsUnread::Unbuilt].map(NoPlace::Unread);
    for passed in [NoPlace::NoneFound, undecided, unbuilt] {
        assert_eq!((read(passed), asked.get()), (Ok(false), 1), "{passed:?}");
    }
    let fault = InteriorsUnread::NormalFault;
    assert_eq!((read(NoPlace::Unread(fault)), asked.get()), (Err(fault), 0));
}

/// [`halves`], and discs' arcs that touch a unit arc or cross it shallowly.
fn arcs(draw: &mut Draw) -> Pair {
    if draw.pick(&[true, false]) {
        return halves(draw);
    }
    // A half disc over the unit one's, beside its arc or about its top.
    let one = Shape::Half([(0.0, 0.0, 0.0); 2], true);
    let at = draw.pick(&[[2.0, 0.0], [0.0, 2.0], [1.0, 0.0], [0.0, 0.0]]);
    let at = [turning(draw, at[0]), moved(draw, at[1])];
    let other = Shape::Half(at, draw.pick(&[true, false]));
    ([one, other], draw.pick(&[Facing::Same, Facing::Opposite]))
}

#[test]
fn two_faces_pieces_record_what_every_member_records() {
    fn read<T: AtRestPolicy>(p: T, (shapes, facing): &Pair) -> Option<bool> {
        let (body, [a, b]) = faces(p, shapes, *facing)?;
        arc_interiors_meet(&body, &snapshot(&body), a, b, *facing, band()).ok()
    }
    let tally = run(
        ("pieces shared", 0x1125_3007, 800),
        narrow,
        arcs,
        read,
        read,
    );
    tally.holds_beside("arc_interiors_meet", 100);
}

/// **A cut left unread refuses with the pieces that find nothing, and a piece
/// inside both answers past it**, whether or not the cut had a margin. Two half
/// discs, clear of each other or over each other, with the meeting of one pair
/// of their edges refused as a pose no arm reads.
#[test]
fn an_unread_cut_leaves_no_no_and_a_yes_stands_past_it() {
    fn read<T: AtRestPolicy>(
        p: T,
        at: [f64; 2],
        skip: Option<usize>,
    ) -> (
        Result<bool, InteriorsUnread>,
        Vec<(geom_core::Predicate, Sign)>,
    ) {
        let one = Shape::Half([(0.0, 0.0, 0.0); 2], true);
        let other = Shape::Half([(at[0], 0.0, 1.0), (at[1], 0.0, 0.0)], true);
        let (body, [a, b]) = faces(p, &[one, other], Facing::Same).expect("the two build");
        let geo = snapshot(&body);
        let met = std::cell::Cell::new(0);
        let bracket = k_stats::Bracket::open();
        let read = k_stats::ask(
            CensusRead::PiecesShared,
            || {
                pieces_shared(&body, &geo, (a, b), Facing::Same, band(), |x, y| {
                    let pair = met.replace(met.get() + 1);
                    if skip == Some(pair) {
                        return Err(MeetFault::Unsupported { pose: "a stand-in" }.into());
                    }
                    curved::meet_unlogged(x, y, MeetingAsked::Whether, band())
                })
                .map(Answered::<bool, ()>::bare)
            },
            crate::ray_walk::AttemptRefusal::ending,
        );
        let log = bracket.finish();
        assert!(
            log.escalations.is_empty(),
            "no margin: {:?}",
            log.escalations
        );
        let said = log.verdicts.iter().map(|v| (v.predicate, v.sign));
        (read.map(|answered| answered.answer), said.collect())
    }
    let asked = CensusRead::PiecesShared.erased();
    let unanswered = (k_stats::DoorRead::Unanswered.erased(), Sign::Zero);
    let half = 0.02 * Tol::witness().eps();
    for (at, shares) in [([5.0, 0.0], false), ([0.5, 0.25], true)] {
        for skip in [None, Some(0), Some(1), Some(2), Some(3)] {
            let (point, over) = (
                read(0.0, at, skip),
                read(Interval::from_bounds(-half, half), at, skip),
            );
            let want = match (shares, skip) {
                (true, _) => (Ok(true), vec![(asked, Sign::Positive)]),
                (false, None) => (Ok(false), vec![(asked, Sign::Negative)]),
                (false, Some(_)) => (Err(InteriorsUnread::Unbuilt), vec![unanswered]),
            };
            assert_eq!(point, want, "{at:?}, pair {skip:?} unread");
            assert_eq!(over, want, "{at:?}, pair {skip:?} unread, over a box");
        }
    }
}

/// **A piece inside both answers past one in band**: a block standing on half
/// a disc's chord, five zeros off it. The disc's arc lies out of the block and
/// its chord is in band of the block's side, and the block's other sides, read
/// after them, are inside the disc.
#[test]
fn a_piece_inside_answers_past_one_in_band() {
    let still = |x: f64| (x, 0.0, 0.0);
    let half = Shape::Half([still(0.0); 2], true);
    let read = |low: f64| {
        let block = Shape::Block([still(-0.25), still(low)], [still(0.25), still(0.5)]);
        let (body, [a, b]) = faces(0.0, &[half, block], Facing::Same).unwrap();
        let bracket = k_stats::Bracket::open();
        let chord = *body.proven_face(a).edge_set().last().unwrap();
        let mid = body.proven_edge(chord).certified().unwrap().mid_point();
        let at = (a, FaceContainment::OnEdge(chord));
        let mut found = PairFindings::stand_in();
        let geo = snapshot(&body);
        let facing = (b, Facing::Same);
        let first = meets_at(&body, &geo, at, facing, mid, band(), &mut found);
        drop(bracket.finish());
        let whole = arc_interiors_meet(&body, &geo, a, b, Facing::Same, band());
        (first.map(|met| met.is_some()), whole)
    };
    let gap = f64::midpoint(band().zero(), band().escalate());
    assert_eq!(read(gap), (Err(InteriorsUnread::Undecided), Ok(true)));
    assert_eq!(read(0.1), (Ok(false), Ok(true)), "clear of the chord");
}

#[test]
fn two_faces_on_one_plane_record_what_every_member_records() {
    fn read<T: AtRestPolicy>(p: T, (shapes, facing): &Pair) -> Option<bool> {
        let (body, [a, b]) = faces(p, shapes, *facing)?;
        face_interiors_meet(&body, &snapshot(&body), a, b, *facing, band()).ok()
    }
    let tally = run(("faces shared", 0x1125_3009, 800), narrow, arcs, read, read);
    tally.holds_beside("face_interiors_meet", 100);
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
        read,
        read,
    );
    // A corner with a side outside one bound, whatever the other reads.
    tally.holds_beside("meeting_witness", 100);
}

#[test]
fn a_place_two_faces_rest_at_records_what_every_member_records() {
    macro_rules! read {
        ($p:expr, $pair:expr) => {{
            let (shapes, facing) = $pair;
            let lane = Some(crate::RegionLane::certified());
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

/// **The two roads to one fact agree wherever both decide**, at a point: the
/// search for a place two faces meet at finds one, and the reading of their
/// pieces finds none, nowhere. Where no place is found, the answer is the
/// pieces' alone, unread with them. That is what lets [`face_interiors_meet`] ask
/// both under one question. Two pieces of a plane, a circle's or an ellipse's
/// against its chord, whose curves touch, cross in a lens or stand clear by a
/// depth about the band, each cut off at the touch, by it or far from it; and
/// the shapes of the rows here, moved.
#[test]
fn a_place_found_is_never_a_meeting_the_pieces_deny() {
    attempts_agree(4_000, 1_500);
}

/// [`a_place_found_is_never_a_meeting_the_pieces_deny`]'s first few pairs, for
/// the fast set.
#[test]
fn a_place_found_is_not_denied_by_the_pieces_of_a_few_pairs() {
    attempts_agree(40, 10);
}

/// `count` pairs, `floor` readings at least with a place found and the pieces
/// saying so too.
fn attempts_agree(count: usize, floor: usize) {
    use super::arc_interiors::{add_piece_on, frame};
    use core::f64::consts::PI;

    /// Its semi-axes along the touch and across it, whether it lies below the
    /// touch, how far the touch is moved (along, across), and how far round its
    /// curve runs either way from there.
    type Piece = ([f64; 2], bool, [f64; 2], [f64; 2]);

    fn add(body: &mut Body<f64>, ([a, b], below, [along, across], [back, on]): Piece) -> FaceKey {
        let (c, n, u, v) = frame();
        let size = geom_core::Size::fixture;
        let up = if below { 1.0 } else { -1.0 };
        let centre = c + v * (1.0 + across - up * b) + u * along;
        let (curve, touch) = if a > b {
            let conic = geom::Curve3::ellipse(centre, n, size(a), size(b), u).unwrap();
            (conic, up * 0.5 * PI)
        } else if a < b {
            let conic = geom::Curve3::ellipse(centre, n, size(b), size(a), v).unwrap();
            (conic, if below { 0.0 } else { PI })
        } else {
            (geom::Curve3::circle(centre, n, size(a), u), up * 0.5 * PI)
        };
        add_piece_on(body, curve, None, (touch - back, touch + on))
    }

    let eps = Tol::witness().eps();
    let mut draw = Draw(0x1125_3008);
    let mut said: BTreeMap<_, usize> = BTreeMap::new();
    let mut apart = Vec::new();
    for k in 0..count {
        let mut read =
            |body: &Body<f64>, [a, b]: [FaceKey; 2], facing, what: &dyn Fn() -> String| {
                let geo = snapshot(body);
                for (x, y) in [(a, b), (b, a)] {
                    let place = shared_interior_witness(body, &geo, x, y, facing, band()).is_ok();
                    let pieces = arc_interiors_meet(body, &geo, x, y, facing, band()).ok();
                    *said.entry((place, pieces)).or_default() += 1;
                    // Two polygons are [`planar_interiors_meet`]'s.
                    let polygon = |f| planar_face(&geo, f).is_some_and(|f| f.polygon);
                    if polygon(x) && polygon(y) {
                        continue;
                    }
                    let whole = face_interiors_meet(body, &geo, x, y, facing, band()).ok();
                    let asked = if place { Some(true) } else { pieces };
                    assert_eq!(whole, asked, "no place found is no answer: {}", what());
                    if place && pieces == Some(false) {
                        apart.push(what());
                    }
                }
            };
        if k % 4 == 0 {
            let pair = arcs(&mut draw);
            if let Some((body, keys)) = faces(0.0, &pair.0, pair.1) {
                read(&body, keys, pair.1, &|| format!("{pair:?}"));
            }
            continue;
        }
        let sign = draw.pick(&[-1.0, 1.0]);
        let mut piece = |moved: bool| -> Piece {
            let a = draw.pick(&[0.05, 0.4, 1.0, 1.0, 3.0]);
            let b = a * draw.pick(&[1.0, 1.0, 1.0, 0.3, 2.0]);
            let near = [0.0, 0.05, 0.3, 0.9, 1.1, 5.0, 9.0, 11.0, 50.0, 1e4].map(|n| n * eps);
            let off = [
                draw.pick(&[0.0, 0.0, 1.1 * eps, 11.0 * eps, 1e-4]),
                draw.pick(&near),
            ];
            // Either end far round, about the touch's arc, or at the touch.
            let arc = (2.0 * eps / a).sqrt();
            let end = [1.2, 1.2, 0.3, 30.0 * arc, 2.0 * arc, 0.5 * arc, 0.0].map(|t: f64| t);
            let (back, on) = (draw.pick(&end), draw.pick(&[1.2, 0.5]));
            let ends = draw.pick(&[[back, on], [on, back]]);
            let off = if moved {
                [off[0], sign * off[1]]
            } else {
                [0.0; 2]
            };
            ([a, b], draw.pick(&[true, false]), off, ends)
        };
        let pair = [piece(false), piece(true)];
        let mut body = Body::<f64>::new();
        let keys = pair.map(|piece| add(&mut body, piece));
        read(&body, keys, Facing::Same, &|| format!("{pair:?}"));
    }
    eprintln!("roads (a place found, the pieces' answer): {said:?}");
    assert_eq!(apart, Vec::<String>::new());
    let both = said[&(true, Some(true))];
    assert!(both > floor, "both find one: {both}");
}

/// The probe of a unit block by points of `at`, the first `passed` of them
/// passed where they are not placed: `Some` of whether one is inside, one
/// outside, and all outside, `None` where it refuses or a passed one is left unread.
#[test]
fn a_probes_vertices_record_what_every_member_records() {
    type Pose = (Vec<[Off; 3]>, usize);
    fn read<T: AtRestPolicy>(body: &Body<T>, p: T, (at, passed): &Pose) -> Option<[bool; 3]> {
        let solid = body.solids().next().unwrap().0;
        let faces = crate::solid_contain::SolidFaces::of(body, solid).unwrap();
        let mut keys = slotmap::SlotMap::<VertexKey, ()>::with_key();
        let at = at.iter().map(|q| {
            let [x, y, z] = q.map(|o| off(p, o));
            (keys.insert(()), Point3::new(x, y, z))
        });
        let at: Vec<_> = at.collect();
        let passed: Vec<_> = at[..*passed].iter().map(|&(v, _)| v).collect();
        let tol = Tol::witness();
        let place = |q| crate::solid_contain::point_in_solid_faces(&faces, q, band(), tol);
        let (probe, log) =
            k_stats::detached(|| probe_vertices(&at, place, |v| passed.contains(&v)));
        let unread = (log.recorded().marks.iter()).any(|mark| {
            matches!(
                mark.item,
                k_stats::MarkItem::Named(CandidateRead::Unread, _)
            )
        });
        k_stats::splice(log);
        match probe {
            _ if unread => None,
            Probe::In(_) => Some([true, false, false]),
            Probe::AllOut => Some([false, true, true]),
            Probe::NoneIn => Some([false, true, false]),
            Probe::AllOn => Some([false; 3]),
            Probe::Refused(_) | Probe::NoVertex => None,
        }
    }
    let tol = Tol::witness();
    let block = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    let over = crate::test_support_fixtures::prism_z::<Interval>(&block, 0.0, 1.0, tol).body;
    let point = crate::test_support_fixtures::prism_z::<f64>(&block, 0.0, 1.0, tol).body;
    let tally = run(
        ("probe", 0x1125_300a, 3_000),
        |draw| draw.half(tol),
        |draw| -> Pose {
            let count = draw.pick(&[1usize, 2, 3]);
            let at = (0..count).map(|_| {
                let still = |x: f64| (x, 0.0, 0.0);
                let near = draw.pick(&[0.0, 1.0]);
                let (turning, moved) = (turning(draw, near), draw.moved(near, tol));
                let near = draw.pick(&[turning, moved]);
                let mut at = [near, still(draw.pick(&[0.4, 0.4, 1.7])), still(0.3)];
                at.rotate_right(draw.pick(&[0usize, 1, 2]));
                at
            });
            (at.collect(), draw.pick(&[0, 0, 0, 1]))
        },
        |p, pose| read(&over, p, pose),
        |p, pose| read(&point, p, pose),
    );
    tally.holds_beside("probe_vertices", 600);
}

/// **A vertex passed on another finding's word stays on the record as unread**:
/// by its escalation, or by its name where it left none.
#[test]
fn a_vertex_passed_over_is_left_on_the_record() {
    use crate::solid_contain::PointInSolidError;
    let mut keys = slotmap::SlotMap::<VertexKey, ()>::with_key();
    let at: Vec<_> = (0..3).map(|k| (keys.insert(()), k)).collect();
    let passed = at[1].0;
    let read = |refused: fn() -> PointInSolidError| {
        let bracket = k_stats::Bracket::open();
        let place = |k| match k {
            1 => Err(refused()),
            _ => Ok(crate::solid_contain::SolidContainment::Out),
        };
        assert_eq!(probe_vertices(&at, place, |v| v == passed), Probe::NoneIn);
        let log = bracket.finish();
        let named = (log.marks.iter()).filter(|mark| {
            matches!(
                mark.item,
                k_stats::MarkItem::Named(CandidateRead::Unread, _)
            )
        });
        (named.count(), log.escalations.len())
    };
    assert_eq!(
        read(|| PointInSolidError::RayExhausted),
        (1, 0),
        "on no margin"
    );
    let on_a_margin = || {
        let gap = geom_core::test_support::StandIn::Reading;
        let mid = f64::midpoint(band().zero(), band().escalate());
        let diag = decide(gap, Margin::of(mid), band()).unwrap_err().erased();
        PointInSolidError::Escalated {
            face: FaceKey::default(),
            diag,
        }
    };
    assert_eq!(read(on_a_margin), (0, 1), "on a margin");
}
