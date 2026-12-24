//! **A brick whose edges meet the part of a loft's wall that a cut took
//! away** (`work/sectarms/an-edge-through-the-end-of-a-walls-chart-where-the-face-was-cut-away-refuses.md`).
//! The kept wall still has its whole surface, so an edge can meet that
//! surface where the face isn't: at the chart's end, grazing it, or lying in
//! it. Such an edge meets no face, and the operation builds. Every volume is
//! held to an integral of the sections, which no kernel code computes.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom_brep::roots::Unsettled;
use geom_core::{Point2, Tol};
use sweep::test_support::{brick, finished, stacked_at};
use topo::{AtRestBody, BooleanError, BooleanResult};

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
    let built = sweep::loft_body::<f64>(&sections, &stacked_at(&[0.0, 1.0, 2.0]), 2, tol);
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
    /// clipped sections by the midpoint rule.
    fn square_within(self, [x, y, z]: [Range; 3]) -> f64 {
        let (lo, hi) = (z.0.max(0.0), z.1.min(2.0).min(self.z));
        let n = 1 << 17;
        let step = (hi - lo) / f64::from(n);
        if step <= 0.0 {
            return 0.0;
        }
        let clip = |(a, b): Range, (c, d): Range| (b.min(d) - a.max(c)).max(0.0);
        (0..n)
            .map(|i| {
                let w = half_width(lo + (f64::from(i) + 0.5) * step);
                clip(x, (-w, w.min(self.x))) * clip(y, (-w, w))
            })
            .sum::<f64>()
            * step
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

/// Whether `united` is a body of volume `want`, within the reading's own
/// pad and the integral's error; the refusal where it is none.
fn right(
    name: &str,
    united: Result<BooleanResult<f64>, BooleanError>,
    want: f64,
    tol: Tol,
) -> Result<(), BooleanError> {
    let body = match united? {
        BooleanResult::Body(b) => b.body,
        other => panic!("{name}: a union is a body: {other:?}"),
    };
    let resolution = topo::test_support::pinned_resolution(tol);
    let read = topo::mass_properties(&body, tol, resolution)
        .unwrap()
        .enclosure;
    assert!(
        (read.volume - want).abs() <= read.volume_pad + 1e-8,
        "{name}: {want} for {read:?}"
    );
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

/// Whether `pose`, `zeros` from the trim, may refuse as `e`: at any pose
/// where a reading is undecided. Along the trim within half a zero of it,
/// also where a spline edge would be split at a point, which the boolean
/// doesn't do. And 30 zeros inside it, where the strip left between the
/// brick and the rim has no description.
fn may_refuse(pose: &str, zeros: f64, e: &BooleanError) -> bool {
    match e {
        BooleanError::Escalated { .. }
        | BooleanError::CurvedPierceEscalated { .. }
        | BooleanError::SplineCrossingUnsettled { .. } => true,
        BooleanError::PointSplitCarrierUnsupported { .. } => {
            pose.contains("along") && zeros.abs() <= 0.5
        }
        BooleanError::CrossingInsertion { .. } => {
            pose == "along, out" && (zeros + 30.0).abs() < 0.5
        }
        _ => false,
    }
}

/// The square loft kept at `kept`, united with `brick`, each order right.
fn unites(name: &str, whole: &AtRestBody<f64>, kept: Kept, brick: [Range; 3], tol: Tol) {
    let want = kept.square_within(ALL) + volume(brick) - kept.square_within(brick);
    let body = kept.of(whole, tol).unwrap();
    for united in orders(&body, &a_brick(brick, tol), tol) {
        right(name, united, want, tol).unwrap_or_else(|e| panic!("{name}: {e:?}"));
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
    for (name, at) in ON_THE_CUT {
        unites(name, &whole, CUT, at, tol);
    }
}

/// **On the round loft an edge of brick b and d grazes the wall at the seam
/// it had**, at `(1.3, 0)`, both kept walls' chart end.
/// *Red* also where the walk asks at the floor alone: `Exhausted`.
#[test]
fn an_edge_grazing_a_round_lofts_lost_seam_meets_no_face() {
    let tol = Tol::witness();
    let body = CUT.of(&loft(true, tol), tol).unwrap();
    for (name, at) in ON_THE_CUT {
        for united in orders(&body, &a_brick(at, tol), tol) {
            let want = CUT.round() + volume(at);
            right(name, united, want, tol).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        }
    }
}

/// **An upright edge through the corner line at one point**, `(1.3, 1.3)` at
/// `z = 0.5` and `1.5`: on the whole loft the corner is there and the edge
/// enters the body at it, and on the cut one it is gone.
#[test]
fn an_upright_edge_through_the_corner_meets_it_where_it_is_still_there() {
    let tol = Tol::witness();
    let whole = loft(false, tol);
    for (name, at) in [
        ("e", [(0.3, 1.3), (0.5, 1.3), (0.2, 1.2)]),
        ("f", [(0.3, 1.3), (0.5, 1.3), (-1.0, 3.0)]),
        ("g", [(0.3, 1.3), (0.0, 1.3), (0.2, 1.2)]),
        ("h", [(0.3, 1.29), (0.5, 1.3), (0.2, 1.2)]),
    ] {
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
/// (`work/splice/an-edge-that-touches-a-spline-face-or-a-spline-edge-that-touches-a-plane-refuses.md`).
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
        for (name, at) in BY_THE_CORNER {
            let kept = Kept { x: 1.3 - d, z: 9.0 };
            unites(&format!("{name}, {d} m"), &whole, kept, at, tol);
        }
    }
}

/// **Within a floor box of the trim the arm refuses or is right**: the cut
/// 0, 0.5, 3, 30 and 300 zeros short of the corner.
#[test]
fn an_edge_beside_the_trim_refuses_or_is_right() {
    let tol = Tol::witness();
    let whole = loft(false, tol);
    for zeros in [0.0, 0.5, 3.0, 30.0, 300.0] {
        let kept = Kept {
            x: 1.3 - zeros * tol.eps(),
            z: 9.0,
        };
        let Some(body) = kept.of(&whole, tol) else {
            continue;
        };
        for (name, at) in BY_THE_CORNER {
            let (pose, name) = (name, format!("{name}, {zeros} zeros"));
            let want = kept.square_within(ALL) + volume(at) - kept.square_within(at);
            for united in orders(&body, &a_brick(at, tol), tol) {
                if let Err(e) = right(&name, united, want, tol) {
                    assert!(may_refuse(pose, zeros, &e), "{name}: {e:?}");
                }
            }
        }
    }
}

/// **An edge that ends on the trim's boundary, or runs along it, refuses or
/// is right**, at 0, 0.5, 3 and 30 zeros either side of it.
///
/// - `ends`: the cut is at `x = 0.3`, and the brick's edge at
///   `(y, z) = (1.3, 0.5)` lies in the wall `y = w(z)` from the cut out.
/// - `along`: the cut is at `z = 0.5`, whose rim in that wall is the line
///   `(y, z) = (1.3, 0.5)`, and the brick's edge is along it.
#[test]
fn an_edge_ending_on_the_trim_or_along_it_refuses_or_is_right() {
    let tol = Tol::witness();
    let whole = loft(false, tol);
    let top = Kept { x: 9.0, z: 0.5 };
    let (cut, low) = (CUT.of(&whole, tol).unwrap(), top.of(&whole, tol).unwrap());
    for zeros in [0.0, 0.5, -0.5, 3.0, -3.0, 30.0, -30.0] {
        let d = zeros * tol.eps();
        for (name, body, kept, at) in [
            ("ends", &cut, CUT, [(0.3 + d, 1.3), (0.5, 1.3), (0.5, 1.5)]),
            (
                "along, up",
                &low,
                top,
                [(-0.5, 2.0), (-0.2, 1.3), (0.5 + d, 1.5)],
            ),
            (
                "along, out",
                &low,
                top,
                [(-0.5, 2.0), (-0.2, 1.3 + d), (0.5, 1.5)],
            ),
        ] {
            let (pose, name) = (name, format!("{name}, {zeros} zeros"));
            let want = kept.square_within(ALL) + volume(at) - kept.square_within(at);
            for united in orders(body, &a_brick(at, tol), tol) {
                if let Err(e) = right(&name, united, want, tol) {
                    assert!(may_refuse(pose, zeros, &e), "{name}: {e:?}");
                }
            }
        }
    }
}

/// **The limit of the walk's budget**
/// (`work/sectarms/a-spline-walk-along-a-trim-close-by-spends-its-budget.md`):
/// `3e-5` m from the trim an edge lying along the wall is off the face, and
/// the boxes small enough to say so are more than the budget, or smaller
/// than the floor where the zero is a micron. Red where it builds: move the
/// pose to the rows above.
#[test]
fn an_edge_along_a_trim_close_by_spends_the_budget() {
    let tol = Tol::witness();
    let kept = Kept {
        x: 1.3 - 3e-5,
        z: 9.0,
    };
    let body = kept.of(&loft(false, tol), tol).unwrap();
    let (name, at) = BY_THE_CORNER[2];
    for united in orders(&body, &a_brick(at, tol), tol) {
        assert!(
            matches!(
                united,
                Err(BooleanError::SplineCrossingUnsettled {
                    why: Unsettled::Exhausted | Unsettled::Floor,
                    ..
                })
            ),
            "{name}: {united:?}"
        );
    }
}
