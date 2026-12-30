//! **A brick whose edges meet the part of a loft's wall that a cut took
//! away** (`work/sectarms/an-edge-through-the-end-of-a-walls-chart-where-the-face-was-cut-away-refuses.md`).
//! The kept wall still has its whole surface, so an edge can meet that
//! surface where the face isn't: at the chart's end, grazing it, or lying in
//! it. Such an edge meets no face, and the operation builds. Every volume is
//! held to an integral of the sections, which no kernel code computes.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom_brep::roots::Unsettled;
use geom_core::ladder::Refusal;
use geom_core::{Band, Point2, Point3, Tol};
use sweep::test_support::{brick, finished, stacked_at};
use topo::{AtRestBody, BooleanError, BooleanResult, SolidContainment};

use crate::common::oracles::widest_met_pad;

type Range = (f64, f64);

/// The lofts' half-width, or radius, at `z`: `1`, `1.4` and `1` at `z = 0`,
/// `1` and `2`, by the parabola the degree-2 loft runs through them.
fn half_width(z: f64) -> f64 {
    1.4 - 0.4 * (z - 1.0).powi(2)
}

/// The loft of three squares, or of three circles each of two half arcs.
fn loft(round: bool, tol: Tol) -> AtRestBody<f64> {
    let sections: Vec<_> = [0.0, 1.0, 2.0]
        .map(half_width)
        .into_iter()
        .map(|w| {
            let turn = if round {
                vec![(Point2::new(-w, 0.0), 1.0), (Point2::new(w, 0.0), 1.0)]
            } else {
                [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
                    .map(|(x, y): (f64, f64)| (Point2::new(w * x, w * y), 0.0))
                    .to_vec()
            };
            vec![profile::test_support::bulge_loop(turn)]
        })
        .collect();
    let built = sweep::loft_body::<f64>(
        &sections,
        &stacked_at(&[0.0, 1.0, 2.0]),
        &sweep::LoftMatch::InOrder,
        2,
        tol,
    );
    finished("the loft", built.unwrap().body.into_body(), tol)
}

fn a_brick([x, y, z]: [Range; 3], tol: Tol) -> AtRestBody<f64> {
    finished("a brick", brick::<f64>(x, y, z, tol), tol)
}

/// What of a body a pose keeps: `x` up to the first, `z` up to the second.
#[derive(Clone, Copy, Debug)]
struct Kept {
    x: f64,
    z: f64,
}

const WHOLE: Kept = Kept { x: 9.0, z: 9.0 };

impl Kept {
    fn of(self, whole: &AtRestBody<f64>, tol: Tol) -> Option<AtRestBody<f64>> {
        let far = (-9.0, 9.0);
        let mut body = whole.clone();
        for (at, off) in [
            (self.x, [(self.x, 9.0), far, far]),
            (self.z, [far, far, (self.z, 9.0)]),
        ] {
            if at < 9.0 {
                match topo::subtract(&body, &a_brick(off, tol), tol) {
                    Ok(BooleanResult::Body(b)) => body = b.body,
                    Ok(other) => panic!("the cut leaves a body: {other:?}"),
                    // A cut within the band of the corner may refuse.
                    Err(_) => return None,
                }
            }
        }
        Some(body)
    }

    /// The square loft's kept volume inside `[x, y, z]`, the integral of its
    /// clipped sections. Between the heights where a wall passes a side of the
    /// clip, a section's area is a polynomial of degree four in `z`, which three
    /// Gauss points integrate exactly.
    fn square_within(self, [x, y, z]: [Range; 3]) -> f64 {
        let (lo, hi) = (z.0.max(0.0), z.1.min(2.0).min(self.z));
        let clip = |(a, b): Range, (c, d): Range| (b.min(d) - a.max(c)).max(0.0);
        let area = |z: f64| {
            let w = half_width(z);
            clip(x, (-w, w.min(self.x))) * clip(y, (-w, w))
        };
        // `half_width` is `at` a way `√((1.4 − at)/0.4)` either side of 1.
        let mut heights: Vec<f64> = [x.0, x.1, self.x, y.0, y.1]
            .into_iter()
            .map(|at| ((1.4 - at.abs()) / 0.4).sqrt())
            .filter(|way| way.is_finite())
            .flat_map(|way| [1.0 - way, 1.0 + way])
            .filter(|z| lo < *z && *z < hi)
            .chain([lo, hi.max(lo)])
            .collect();
        heights.sort_by(f64::total_cmp);
        heights
            .windows(2)
            .map(|ends| {
                let (mid, half) = ((ends[0] + ends[1]) / 2.0, (ends[1] - ends[0]) / 2.0);
                let off = half * 0.6_f64.sqrt();
                half * (5.0 * (area(mid - off) + area(mid + off)) + 8.0 * area(mid)) / 9.0
            })
            .sum()
    }

    /// The round loft's kept volume, for a cut in `x` alone: each section a
    /// disc less its segment past the cut.
    fn round(self) -> f64 {
        let n = 1 << 17;
        let step = 2.0 / f64::from(n);
        (0..n)
            .map(|i| {
                let w = half_width((f64::from(i) + 0.5) * step);
                let c = self.x.min(w);
                let segment = w * w * (c / w).acos() - c * (w * w - c * c).sqrt();
                core::f64::consts::PI * w * w - segment
            })
            .sum::<f64>()
            * step
    }
}

fn volume([x, y, z]: [Range; 3]) -> f64 {
    (x.1 - x.0) * (y.1 - y.0) * (z.1 - z.0)
}

const ALL: [Range; 3] = [(-9.0, 9.0); 3];

/// The shape a row's union must be: the loft kept at `kept`, and `brick`.
#[derive(Clone, Copy, Debug)]
struct Shape {
    round: bool,
    kept: Kept,
    brick: [Range; 3],
}

/// How far from the shape's planes and walls its points stand (m).
const BESIDE: f64 = 1e-3;

impl Shape {
    /// Its volume. The round loft's bricks stand clear of its kept part.
    fn volume(self) -> f64 {
        let Self { kept, brick, .. } = self;
        if self.round {
            kept.round() + volume(brick)
        } else {
            kept.square_within(ALL) + volume(brick) - kept.square_within(brick)
        }
    }

    /// What its volume may move by where the brick's face and the cut stand
    /// within `ε` of each other and join: the faces made one stand on either
    /// operand's plane, so at most the loft between the two planes and the
    /// brick between them. Nothing where the planes are one.
    fn joined_within(self, tol: Tol) -> f64 {
        let Self { kept, brick, .. } = self;
        let [x, y, z] = brick;
        let near = |face: f64, cut: f64| Some((face - cut).abs()).filter(|by| *by <= tol.eps());
        if self.round {
            near(x.0, kept.x).map_or(0.0, |by| {
                let loft = Kept { x: x.0, ..kept }.round() - kept.round();
                loft.abs() + volume([(0.0, by), y, z])
            })
        } else {
            near(z.0, kept.z).map_or(0.0, |by| {
                let loft = Kept { z: z.0, ..kept }.square_within(ALL) - kept.square_within(ALL);
                loft.abs() + volume([x, y, (0.0, by)])
            })
        }
    }

    /// How many solids it is: two where the brick stands clear of a cut, past
    /// the band, and one where they meet.
    fn solids(self, tol: Tol) -> usize {
        let Self { kept, brick, .. } = self;
        let gap = (brick[0].0 - kept.x).max(brick[2].0 - kept.z);
        1 + usize::from(gap > tol.eps())
    }

    fn holds(self, [x, y, z]: [f64; 3]) -> bool {
        let w = half_width(z);
        let across = if self.round {
            x.hypot(y) < w
        } else {
            x.abs() < w && y.abs() < w
        };
        let loft = 0.0 < z && z < self.kept.z.min(2.0) && x < self.kept.x && across;
        let within = |(lo, hi): Range, at: f64| lo < at && at < hi;
        let [bx, by, bz] = self.brick;
        loft || (within(bx, x) && within(by, y) && within(bz, z))
    }

    /// Points [`BESIDE`] either side of each plane of the brick and of the
    /// cuts, and of the loft's walls, in every combination.
    fn points(self) -> Vec<[f64; 3]> {
        let sides = |at: Vec<f64>| {
            let mut at: Vec<f64> = at
                .into_iter()
                .filter(|c| *c < 9.0)
                .flat_map(|c| [c - BESIDE, c + BESIDE])
                .collect();
            at.sort_by(f64::total_cmp);
            at.dedup_by(|a, b| (*a - *b).abs() < BESIDE / 4.0);
            at
        };
        let [bx, by, bz] = self.brick;
        let mut points = Vec::new();
        for z in sides(vec![bz.0, bz.1, 0.0, 2.0, self.kept.z]) {
            let w = half_width(z);
            for x in sides(vec![bx.0, bx.1, self.kept.x, -w, w]) {
                let wall = if self.round {
                    (w * w - x * x).max(0.0).sqrt()
                } else {
                    w
                };
                for y in sides(vec![by.0, by.1, -wall, wall]) {
                    points.push([x, y, z]);
                }
            }
        }
        points
    }
}

/// The width a volume is read at (mean boundary displacement, m), at every
/// `ε`: no finer one is defined where `ε` is a micron, and one asked for in
/// `ε` reads a volume there to `1e-2` m³.
const READ_AT: f64 = 1e-6;

/// The poses a row runs: `all`, or the one called `one` where `ε` is so
/// small that each takes minutes.
fn poses<const N: usize>(
    all: [(&'static str, [Range; 3]); N],
    one: &str,
    tol: Tol,
) -> Vec<(&'static str, [Range; 3])> {
    let few = tol.eps() < 1e-10;
    let mut run = all.to_vec();
    run.retain(|(name, _)| !few || *name == one);
    run
}

/// `united` is `shape`: the volume its integral has, within the reading's
/// own proven pad and what the band moves ([`Shape::joined_within`]), the pad
/// no wider than a reading met at [`READ_AT`] may have
/// ([`widest_met_pad`]); as many solids; and each of its points in or out.
/// The points find a region that is wrong; a
/// face a little off is the volume's to find.
///
/// # Errors
///
/// The refusal, where there is no body.
fn right(
    name: &str,
    united: Result<BooleanResult<f64>, BooleanError>,
    shape: Shape,
    tol: Tol,
) -> Result<(), BooleanError> {
    let body = match united? {
        BooleanResult::Body(b) => b.body,
        other => panic!("{name}: a union is a body: {other:?}"),
    };
    let read = topo::test_support::volume_at(name, &body, tol, READ_AT);
    let want = shape.volume();
    assert!(
        (read.volume - want).abs() <= read.volume_pad + shape.joined_within(tol),
        "{name}: {want} for {read:?}"
    );
    let widest = widest_met_pad(&read, READ_AT);
    assert!(
        read.volume_pad <= widest,
        "{name}: a pad past {widest}: {read:?}"
    );
    let band = Band::linear(tol).unwrap();
    let solids: Vec<_> = body
        .solids()
        .map(|(key, _)| topo::SolidFaces::of(&body, key).unwrap())
        .collect();
    assert_eq!(solids.len(), shape.solids(tol), "{name}: its solids");
    for p in shape.points() {
        let q = Point3::new(p[0], p[1], p[2]);
        let read: Vec<_> = solids
            .iter()
            .map(|faces| topo::point_in_solid_faces(faces, q, band, tol).unwrap())
            .collect();
        // In one of them, and out of every other.
        let inside = read.iter().filter(|r| **r == SolidContainment::In).count();
        let outside = read.iter().filter(|r| **r == SolidContainment::Out).count();
        let want = usize::from(shape.holds(p));
        assert_eq!(
            (inside, outside),
            (want, solids.len() - want),
            "{name}: {p:?}: {read:?}"
        );
    }
    Ok(())
}

/// The unions of `a` and `b` in either order.
fn orders(
    a: &AtRestBody<f64>,
    b: &AtRestBody<f64>,
    tol: Tol,
) -> [Result<BooleanResult<f64>, BooleanError>; 2] {
    [topo::union(a, b, tol), topo::union(b, a, tol)]
}

/// What a pose refuses with, or that it builds, by operand order.
type Outcome = [Option<&'static str>; 2];
const FLOOR: &str = "SplineCrossingUnsettled";
const PIERCE: &str = "CurvedPierceEscalated";
const BAND: &str = "Escalated";
/// A section edge on a line that ends more than the zero from the section.
const SHORT: &str = "EdgeUndescribed";

/// Where the union in either order is not `want`, a body being `shape`, or
/// is refused as a kernel fault, added to `wrong`, so a row goes through all its poses before it fails.
fn holds(
    wrong: &mut Vec<String>,
    name: &str,
    a: &AtRestBody<f64>,
    shape: Shape,
    want: Outcome,
    tol: Tol,
) {
    let brick = a_brick(shape.brick, tol);
    for (i, united) in orders(a, &brick, tol).into_iter().enumerate() {
        let got = match right(name, united, shape, tol) {
            Ok(()) => None,
            Err(e) => {
                if e.refusal().is_err() {
                    wrong.push(format!("{name}, order {i}: a kernel fault: {e:?}"));
                }
                Some(format!("{e:?}"))
            }
        };
        // The refusal's name, up to its first field.
        let short = got.as_deref().map(|e| e.split([' ', '(']).next().unwrap());
        let want = want[i];
        if short != want {
            wrong.push(format!("{name}, order {i}: {want:?} wanted, got {got:?}"));
        }
    }
}

/// The square loft kept at `kept`, united with `brick`, each order right.
fn unites(name: &str, whole: &AtRestBody<f64>, kept: Kept, brick: [Range; 3], tol: Tol) {
    let shape = Shape {
        round: false,
        kept,
        brick,
    };
    let body = kept.of(whole, tol).unwrap();
    for united in orders(&body, &a_brick(brick, tol), tol) {
        right(name, united, shape, tol).unwrap_or_else(|e| panic!("{name}: {e:?}"));
    }
}

/// The bricks that stand on the cut at `x = 0.3` and reach out to the width
/// the lofts had at their lower and upper edges, `1.3`.
const ON_THE_CUT: [(&str, [Range; 3]); 4] = [
    ("a", [(0.3, 1.3), (0.5, 2.0), (0.5, 1.5)]),
    ("b", [(0.3, 1.3), (-2.0, 2.0), (0.5, 1.5)]),
    ("c", [(0.3, 1.3), (0.5, 2.0), (-1.0, 1.5)]),
    ("d", [(0.3, 1.3), (-0.5, 0.5), (0.5, 1.5)]),
];

const CUT: Kept = Kept { x: 0.3, z: 9.0 };

/// **On the square loft an edge of brick a, b and c passes through a corner
/// edge the loft had**, at `(1.3, ±1.3)`, the end of the kept wall's chart.
/// *Red* where that meeting is read as the face's: `Floor`.
#[test]
fn an_edge_through_a_square_lofts_lost_corner_meets_no_face() {
    let tol = Tol::witness();
    let whole = loft(false, tol);
    for (name, at) in poses(ON_THE_CUT, "a", tol) {
        unites(name, &whole, CUT, at, tol);
    }
}

/// **On the round loft an edge of brick b and d grazes the wall at the seam
/// it had**, at `(1.3, 0)`, both kept walls' chart end.
/// *Red* also where the walk asks at the floor alone: `Spent`.
#[test]
fn an_edge_grazing_a_round_lofts_lost_seam_meets_no_face() {
    let tol = Tol::witness();
    let body = CUT.of(&loft(true, tol), tol).unwrap();
    for (name, at) in poses(ON_THE_CUT, "b", tol) {
        for united in orders(&body, &a_brick(at, tol), tol) {
            let shape = Shape {
                round: true,
                kept: CUT,
                brick: at,
            };
            right(name, united, shape, tol).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        }
    }
}

/// **An upright edge through the corner line at one point**, `(1.3, 1.3)` at
/// `z = 0.5` and `1.5`: on the whole loft the corner is there and the edge
/// enters the body at it, and on the cut one it is gone.
/// Pinned red at ε 1e-9 and 1e-6 since PR 11156, its ring island unread: `work/boxfinish/two-rows-a-join-of-pairs-that-move-nothing-turned-red.md`.
#[test]
fn an_upright_edge_through_the_corner_meets_it_where_it_is_still_there() {
    test_utils::pinned_red::row(
        Tol::witness().eps(),
        &[1e-9, 1e-6],
        "an_upright_edge_through_the_corner_meets_it_where_it_is_still_there",
        &["RingIslandUnread", "Kept { x: 9.0, z: 9.0 }"],
        an_upright_edge_through_the_corner_meets_it_where_it_is_still_there_row,
    );
}

fn an_upright_edge_through_the_corner_meets_it_where_it_is_still_there_row() {
    let tol = Tol::witness();
    let whole = loft(false, tol);
    let all = [
        ("e", [(0.3, 1.3), (0.5, 1.3), (0.2, 1.2)]),
        ("f", [(0.3, 1.3), (0.5, 1.3), (-1.0, 3.0)]),
        ("g", [(0.3, 1.3), (0.0, 1.3), (0.2, 1.2)]),
        ("h", [(0.3, 1.29), (0.5, 1.3), (0.2, 1.2)]),
    ];
    for (name, at) in poses(all, "e", tol) {
        for kept in [WHOLE, CUT] {
            unites(&format!("{name}, {kept:?}"), &whole, kept, at, tol);
        }
    }
}

/// **An edge that lies in a wall still there, or grazes it, refuses**: the
/// same bricks on the whole lofts. Its boxes are the face's own, so none is
/// left out. On the square loft it lies in the wall
/// (`work/sectarms/an-edge-lying-in-a-spline-wall-along-a-stretch-refuses.md`),
/// and on the round one it grazes the wall
/// (`work/sectarms/an-edge-that-touches-a-spline-face-or-a-spline-edge-that-touches-a-plane-refuses.md`).
/// Red where one builds: hold it to its volume then.
#[test]
fn an_edge_lying_in_a_wall_still_there_refuses() {
    let tol = Tol::witness();
    for (round, names) in [(false, "abcd"), (true, "bd")] {
        let whole = loft(round, tol);
        for (name, at) in ON_THE_CUT.iter().filter(|(n, _)| names.contains(n)) {
            for united in orders(&whole, &a_brick(*at, tol), tol) {
                assert!(
                    matches!(united, Err(BooleanError::SplineCrossingUnsettled { .. })),
                    "round {round}, {name}: {united:?}"
                );
            }
        }
    }
}

/// The bricks beside and over a cut at `x = 1.3 − d`: `along`, whose edge
/// lies in the wall `x = w(z)` past what is left of it, and `up`, whose
/// upright edge passes through the lost corner.
const BY_THE_CORNER: [(&str, [Range; 3]); 4] = [
    ("beside, along", [(1.3, 2.3), (0.5, 2.0), (0.5, 1.5)]),
    ("beside, up", [(1.3, 2.3), (0.5, 1.3), (0.2, 1.2)]),
    ("over, along", [(0.3, 1.3), (0.5, 2.0), (0.5, 1.5)]),
    ("over, up", [(0.3, 1.3), (0.5, 1.3), (0.2, 1.2)]),
];

/// **Clear of the trim, both kinds of edge meet no face**: cuts a
/// centimetre and a quarter of a metre short of the corner.
#[test]
fn an_edge_in_the_wall_past_a_cut_clear_of_it_meets_no_face() {
    let tol = Tol::witness();
    let whole = loft(false, tol);
    for d in [1e-2, 0.25] {
        for (name, at) in poses(BY_THE_CORNER, "over, along", tol) {
            let kept = Kept { x: 1.3 - d, z: 9.0 };
            unites(&format!("{name}, {d} m"), &whole, kept, at, tol);
        }
    }
}

/// **Close to the trim, each pose's outcome is named**: the cut 0, 0.5, 3,
/// 30 and 300 zeros short of the corner. Both kinds of edge build where the
/// cut is at the corner, and nothing else does: within the band a reading
/// is undecided, and past it a box at the walk's floor holds the trim
/// (`work/sectarms/a-spline-walk-along-a-trim-close-by-spends-its-budget.md`).
#[test]
fn an_edge_beside_the_trim_has_its_outcome() {
    let tol = Tol::witness();
    let mut wrong = Vec::new();
    let whole = loft(false, tol);
    for (zeros, along, up) in [
        (0.0, [None; 2], [None; 2]),
        (0.5, [Some(BAND), Some(PIERCE)], [Some(FLOOR), Some(BAND)]),
        (3.0, [Some(BAND), Some(PIERCE)], [Some(BAND), Some(PIERCE)]),
        (30.0, [Some(FLOOR); 2], [Some(FLOOR); 2]),
        (300.0, [Some(FLOOR); 2], [Some(FLOOR); 2]),
    ] {
        let kept = Kept {
            x: 1.3 - zeros * tol.eps(),
            z: 9.0,
        };
        let body = kept.of(&whole, tol).unwrap();
        for (name, brick) in BY_THE_CORNER {
            let shape = Shape {
                round: false,
                kept,
                brick,
            };
            let want = if name.ends_with("up") { up } else { along };
            let name = format!("{name}, {zeros} zeros");
            holds(&mut wrong, &name, &body, shape, want, tol);
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **An edge that ends on the trim's boundary, or runs along it, has its
/// outcome named**, at 0, 0.5, 3 and 30 zeros either side of it: each pose
/// refuses as it is named, or builds to its shape. At 30 zeros an edge beside
/// the trim's line builds where it stands off the wall, or past the cut; one
/// that lies in the wall that is kept refuses still, and so does one that ends
/// on the trim.
///
/// - `ends`: the cut is at `x = 0.3`, and the brick's edge at
///   `(y, z) = (1.3, 0.5)` lies in the wall `y = w(z)` from the cut out.
/// - `along`: the cut is at `z = 0.5`, whose rim in that wall is the line
///   `(y, z) = (1.3, 0.5)`, and the brick's edge is along it. On the rim
///   the two edges are one run and the bodies join. With the brick's face
///   half a zero inside the wall's rim (`out`, −0.5), that face meets the wall
///   1.25 zeros below the rim, the wall leaning by 0.4 there. The edge is kept
///   on a line at the rim's height, since the wall's image of it is stated over
///   that line (`topo`'s `pcurves::intersection_draft`), and its certificate
///   refuses it ([`SHORT`]).
#[test]
fn an_edge_ending_on_the_trim_or_along_it_has_its_outcome() {
    let tol = Tol::witness();
    let mut wrong = Vec::new();
    let whole = loft(false, tol);
    let top = Kept { x: 9.0, z: 0.5 };
    let (cut, low) = (CUT.of(&whole, tol).unwrap(), top.of(&whole, tol).unwrap());
    // The edge 30 zeros inside the wall that is kept: at the least ε it reads
    // clear of the wall, and the side its corner is on is in the band.
    let inside = if tol.eps() < 1e-10 { BAND } else { FLOOR };
    for (zeros, ends, up, out) in [
        (0.0, [Some(FLOOR); 2], [None; 2], [None; 2]),
        (0.5, [Some(FLOOR); 2], [None; 2], [Some(BAND); 2]),
        (-0.5, [Some(FLOOR); 2], [None; 2], [Some(SHORT); 2]),
        (
            3.0,
            [Some(BAND); 2],
            [Some(BAND), Some(PIERCE)],
            [Some(BAND); 2],
        ),
        (
            -3.0,
            [Some(BAND); 2],
            [Some(BAND), Some(PIERCE)],
            [Some(BAND); 2],
        ),
        (30.0, [Some(FLOOR); 2], [None; 2], [None; 2]),
        (-30.0, [Some(FLOOR); 2], [Some(inside); 2], [None; 2]),
    ] {
        let d = zeros * tol.eps();
        for (name, body, kept, brick, want) in [
            (
                "ends",
                &cut,
                CUT,
                [(0.3 + d, 1.3), (0.5, 1.3), (0.5, 1.5)],
                ends,
            ),
            (
                "along, up",
                &low,
                top,
                [(-0.5, 2.0), (-0.2, 1.3), (0.5 + d, 1.5)],
                up,
            ),
            (
                "along, out",
                &low,
                top,
                [(-0.5, 2.0), (-0.2, 1.3 + d), (0.5, 1.5)],
                out,
            ),
        ] {
            let shape = Shape {
                round: false,
                kept,
                brick,
            };
            let name = format!("{name}, {zeros} zeros");
            holds(&mut wrong, &name, body, shape, want, tol);
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **A brick within the band off the round loft's cut face joins it.** Its
/// upright edge stands in the wall's rim, off the rim's own line by less
/// than the band, and the wall's joint there is closed by the chart's stretch
/// where the step lies (`topo`'s `decision::JointStep`): at the whole net's,
/// a sixth more, it is open from 0.85 zeros.
///
/// At 0.99 the brick's edge is on the rim, and every order refuses. The curve
/// that the brick's face cuts in the wall passes 1.01354 zeros from the rim's
/// vertex, which stands 0.99 from the face. The loft first refuses by that
/// number. The brick first refuses later: 0.99 off the cut by the checks of the
/// finished result
/// (`work/sectarms/a-brick-just-inside-the-band-off-a-cut-loft-is-refused-by-its-results-checks-in-one-order.md`),
/// and 0.99 into it as the row below does at 0.97.
#[test]
fn a_brick_just_inside_the_band_off_a_round_lofts_cut_joins_it() {
    let tol = Tol::witness();
    let mut wrong = Vec::new();
    let body = CUT.of(&loft(true, tol), tol).unwrap();
    for (zeros, want) in [
        (0.9, [None; 2]),
        (-0.9, [None; 2]),
        (0.95, [None; 2]),
        (0.99, [Some("Join"), Some("ResultInvalid")]),
        (-0.99, [Some("Join"), Some("OneRecordUncertified")]),
    ] {
        let shape = Shape {
            round: true,
            kept: CUT,
            brick: [(0.3 + zeros * tol.eps(), 1.3), (0.5, 2.0), (0.5, 1.5)],
        };
        holds(
            &mut wrong,
            &format!("{zeros} zeros"),
            &body,
            shape,
            want,
            tol,
        );
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **An edge of the result that the gate cannot show to be one arc is the
/// kernel's limit, whoever reports it.** Uniting the round loft with a brick
/// that reaches 0.97 zeros into its cut face moves the brick's side onto the
/// cut's plane, and the proof that the side's edge along the wall is one arc
/// stops short of the edge's end there. The class reading held the edge on
/// that plane and does not read the wall with it, so the refusal is no
/// defect. It is the same at every ε: the brick's corner is within the band of
/// the rim, and is read there. *Red* where it is typed as a defect, and where the pose
/// builds: then hold it to its shape above.
#[test]
fn a_brick_moved_onto_a_cut_whose_edge_is_not_shown_one_arc_is_a_limit() {
    let tol = Tol::witness();
    let body = CUT.of(&loft(true, tol), tol).unwrap();
    let brick = [(0.3 - 0.97 * tol.eps(), 1.3), (0.5, 2.0), (0.5, 1.5)];
    let refused = topo::union(&a_brick(brick, tol), &body, tol).unwrap_err();
    assert!(
        matches!(refused, BooleanError::OneRecordUncertified { .. }),
        "{refused:?}"
    );
    assert_eq!(refused.refusal(), Ok(Refusal::Limit), "{refused}");
    let said = refused.to_string();
    assert!(said.ends_with(geom_core::NOT_YET_ENDING), "{said}");
}

/// **The limit of the walk's budget**
/// (`work/sectarms/a-spline-walk-along-a-trim-close-by-spends-its-budget.md`):
/// `3e-5` m from the trim an edge lying along the wall is off the face, and
/// the boxes small enough to say so are more than the budget, or smaller
/// than the floor where the zero is a micron. At the least ε it builds, and is
/// held to its shape.
#[test]
fn an_edge_along_a_trim_close_by_spends_the_budget() {
    let tol = Tol::witness();
    let kept = Kept {
        x: 1.3 - 3e-5,
        z: 9.0,
    };
    let body = kept.of(&loft(false, tol), tol).unwrap();
    let (name, at) = BY_THE_CORNER[2];
    if tol.eps() < 1e-10 {
        let shape = Shape {
            round: false,
            kept,
            brick: at,
        };
        let mut wrong = Vec::new();
        holds(&mut wrong, name, &body, shape, [None; 2], tol);
        assert!(wrong.is_empty(), "{wrong:#?}");
        return;
    }
    for united in orders(&body, &a_brick(at, tol), tol) {
        assert!(
            matches!(
                united,
                Err(BooleanError::SplineCrossingUnsettled {
                    why: Unsettled::Spent(_) | Unsettled::Floor,
                    ..
                })
            ),
            "{name}: {united:?}"
        );
    }
}
