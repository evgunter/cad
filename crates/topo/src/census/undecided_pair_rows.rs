//! Rows of a pair read under the signs its undecided heights can take
//! ([`super::pair_under_signs`]): what it answers, and what it leaves on
//! the record.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::*;
use crate::test_support_fixtures::{
    FaceGeometry, describe_as_intersections, identity_map, prism_ops, prism_z,
};
use geom_core::k_stats::Recorded;
use geom_core::{Interval, ParamSymbol, Sym, SymBudget};

const EPS: f64 = 1e-9;
const SQUARE: [(f64, f64); 4] = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];

fn band() -> Band {
    Band::new(EPS, 10.0 * EPS).unwrap()
}

fn session<R>(read: impl FnOnce() -> R) -> R {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    geom_core::sym::with_session(budget, read).0
}

/// Whether each escalation on `log` is one that no smaller box decides.
fn finals(log: &Recorded) -> Vec<bool> {
    let source = |e: &geom_core::k_stats::Escalation| e.source.terminal_sliver;
    log.escalations.iter().map(source).collect()
}

/// A pair's answer, its findings and its record.
type Read = (CandidateRead, Vec<ValidationError>, Recorded);

/// The edge from `x.0` to `x.1` along `y = 0.5` against the unit cube's
/// top, its ends standing over the top by `heights`, in ε, each from the
/// first number to the second. `backed` records its start on the top.
fn over_the_top(x: (f64, f64), heights: [(f64, f64); 2], backed: bool) -> Read {
    let boxed = heights.map(|(lo, hi)| Interval::from_bounds(lo * EPS, hi * EPS));
    standing(x, boxed, backed)
}

/// [`over_the_top`] at the scalar `T`, its ends' heights in metres.
fn standing<T: crate::props::AtRestPolicy>(x: (f64, f64), heights: [T; 2], backed: bool) -> Read {
    let prism = prism_z::<T>(&SQUARE, 0.0, 1.0, Tol::witness());
    let geo = snapshot(&prism.body);
    let top = geo.faces.iter().find(|f| f.key == prism.top_face).unwrap();
    let end = |x: f64, up: T| {
        let at = T::from_f64;
        Point3::new(at(x), at(0.5), at(1.0) + up)
    };
    let e = segment((end(x.0, heights[0]), end(x.1, heights[1])));
    let mut declared = Declared::index(&geo, &Default::default());
    if backed {
        declared.vf.insert((e.v0, top.key));
    }
    let mut errors = Vec::new();
    let (read, log) = k_stats::detached(|| {
        pair_edge_face(&prism.body, &geo, &declared, band(), &e, top, &mut errors)
    });
    (read, errors, log.recorded().clone())
}

/// **A pair that every sign reads clear is clear, and leaves nothing
/// undecided**: an edge in the gap at one end and past the band at the
/// other, over the top; and one in the gap beside it. Red where the heights
/// stay on the record.
#[test]
fn a_pair_that_every_sign_reads_clear_is_clear() {
    let gap = (5.0, 5.0);
    let clear = [
        ("over the top", (0.2, 0.8), [gap, (31.0, 60.0)]),
        ("the other end first", (0.2, 0.8), [(31.0, 60.0), gap]),
        ("beside the top", (2.0, 3.0), [gap, gap]),
    ];
    for (what, x, heights) in clear {
        let (read, errors, log) = over_the_top(x, heights, false);
        assert_eq!(read, CandidateRead::Clear, "{what}: {errors:?}");
        assert!(errors.is_empty(), "{what}: {errors:?}");
        assert!(log.escalations.is_empty(), "{what}: {log:?}");
    }
}

/// **Two opposite signs whose lever is within ε place no crossing**, and
/// read clear: an edge beside the top that rises and sinks level through
/// its plane over the box, so that each end can read either side and the
/// two never differ. Red where a crossing that is not placed reads as
/// undecided, or where a side that is not proved stays on the record.
#[test]
fn a_level_edge_through_the_plane_beside_the_top_is_clear() {
    let (read, errors, log) = session(|| {
        let range = Interval::from_bounds(-3.0 * EPS, 3.0 * EPS);
        let h = Sym::<Interval>::param_over(ParamSymbol::new(1), range, -3.0 * EPS, 3.0 * EPS);
        standing((2.0, 3.0), [h, h], false)
    });
    assert_eq!(read, CandidateRead::Clear, "{errors:?}");
    assert!(log.escalations.is_empty(), "{log:?}");
}

/// **A pair's refusal is final only where no smaller box may decide it**,
/// whichever end is first: an end in the gap at every member speaks where
/// the other is too, or is nowhere past the band, and not where the other
/// may be past it and clear the pair. The record holds the one that speaks.
/// Red where the first end speaks, or the first final one.
#[test]
fn a_pair_refuses_for_good_only_where_no_end_may_clear_it() {
    let gap = (5.0, 5.0);
    for (other, last) in [
        ((3.0, 8.0), true),
        ((0.5, 9.0), true),
        ((2.0, 60.0), false),
        ((-60.0, 5.0), false),
    ] {
        for heights in [[gap, other], [other, gap]] {
            let (read, errors, log) = over_the_top((0.2, 0.8), heights, false);
            assert_eq!(read, CandidateRead::Unread, "{heights:?}: {errors:?}");
            assert!(!errors.is_empty(), "{heights:?}: a refusal is found");
            assert_eq!(finals(&log), [last], "{heights:?}: {log:?}");
        }
    }
    // Neither end is in the gap at every member: a smaller box may lay both
    // on the plane.
    let (_, _, log) = over_the_top((0.2, 0.8), [(0.5, 9.0); 2], false);
    assert_eq!(finals(&log), [false], "{log:?}");
}

/// A height undecided from `lo` to `hi`, in ε.
fn height(lo: f64, hi: f64) -> Indeterminate {
    let read = Interval::from_bounds(lo * EPS, hi * EPS);
    k_stats::decide(CensusRead::EdgeFace, Margin::of(read), band())
        .map_err(Escalation::erased)
        .unwrap_err()
}

/// **What a sign leaves undecided keeps the refusal open** where both
/// heights are in the gap for good: whether the edge's crossing of the
/// top's side lies on the edge is asked at a place that a box moves.
#[test]
fn a_sign_left_undecided_keeps_the_refusal_open() {
    let (gap, open) = (height(5.0, 5.0), height(2.0, 60.0));
    assert_eq!(speaks(&[gap, gap], &[gap, open]), open);
    assert_eq!(speaks(&[gap, gap], &[gap]), gap);
}

/// **A height that may be past the band speaks on either side of the
/// plane**, with nothing left by the signs to speak for it. Red where one
/// side of the band is not asked.
#[test]
fn a_height_past_the_band_on_either_side_keeps_the_refusal_open() {
    let gap = height(5.0, 5.0);
    for (lo, hi) in [(2.0, 60.0), (-60.0, -2.0)] {
        let open = height(lo, hi);
        assert_eq!(speaks(&[gap, open], &[gap]), open);
        assert_eq!(speaks(&[open, gap], &[gap]), open);
    }
}

/// **A sign that reads clear and leaves a reading undecided is not clear**:
/// the pair is undecided, and the record holds its one escalation. Red
/// where the sign's answer hides what it left.
#[test]
fn a_clear_sign_that_leaves_a_reading_undecided_is_not_clear() {
    let heights = [height(5.0, 5.0)];
    let mut errors = Vec::new();
    for (leaves, answer) in [(false, CandidateRead::Clear), (true, CandidateRead::Unread)] {
        let (read, log) = k_stats::detached(|| {
            let under = |(), _: &mut Vec<ValidationError>| {
                if leaves {
                    let _ = height(2.0, 60.0);
                }
                Came::Clear
            };
            pair_under_signs(CensusRead::EdgeFace, &heights, [()], under, &mut errors)
        });
        assert_eq!(read, answer);
        assert_eq!(log.recorded().escalations.len(), usize::from(leaves));
    }
    assert!(errors.is_empty(), "{errors:?}");
}

/// **A run along the top's rim in the gap is not clear of the top**: the
/// edge stands off the rim by its height at least, so where the height is
/// undecided, whether the edge lies along the rim is too. Red where a pair
/// whose attempt refused reads clear.
#[test]
fn a_run_along_the_rim_in_the_gap_is_undecided() {
    let prism = prism_z::<f64>(&SQUARE, 0.0, 1.0, Tol::witness());
    let geo = snapshot(&prism.body);
    let top = geo.faces.iter().find(|f| f.key == prism.top_face).unwrap();
    let end = |x: f64| Point3::new(x, 0.0, 1.0 + 5.0 * EPS);
    let e = segment((end(0.2), end(0.8)));
    let declared = Declared::index(&geo, &Default::default());
    let mut errors = Vec::new();
    let read = pair_edge_face(&prism.body, &geo, &declared, band(), &e, top, &mut errors);
    assert_eq!(read, CandidateRead::Unread);
    assert!(!errors.is_empty(), "a refusal is found");
}

/// **A contact that is on record is not a clear pair**: it pushes no
/// finding, and whether the edge lies on the top is still undecided, so the
/// pair is too. Red where a pair with no finding reads clear.
#[test]
fn a_recorded_contact_in_the_gap_is_still_undecided() {
    let (read, errors, log) = over_the_top((0.2, 0.8), [(5.0, 5.0); 2], true);
    assert!(errors.is_empty(), "the premise, on record: {errors:?}");
    assert_eq!(read, CandidateRead::Unread);
    assert_eq!(finals(&log), [true], "{log:?}");
}

/// A body's census with no contact on record, and what it leaves.
macro_rules! census_of {
    ($body:expr) => {{
        let body = $body;
        let (errors, log) = k_stats::detached(|| {
            census_and_certify(&body, &Default::default(), band(), Tol::witness(), None)
        });
        (errors, log.recorded().clone())
    }};
}

/// The unit cube and a block over the middle of its top, the block's
/// underside `5ε` over the top's plane a metre before the top and `h`, in
/// ε, a metre past it. No vertex of the block is over the cube.
fn under_a_block<T: crate::props::AtRestPolicy>(h: T, block_first: bool) -> Body<T> {
    let (tol, f) = (Tol::witness(), T::from_f64);
    let mut body = Body::<T>::new();
    let leaning = |x: f64, y: f64, z: f64| {
        let up = f(EPS) * (f(5.0) + (h - f(5.0)) * f((x + 1.0) / 3.0));
        let z = if z == 0.0 { f(1.0) + up } else { f(2.0) };
        Point3::new(f(x), f(y), z)
    };
    for block in [block_first, !block_first] {
        let faces = FaceGeometry::Certified;
        if block {
            let base = [(-1.0, 0.4), (2.0, 0.4), (2.0, 0.6), (-1.0, 0.6)];
            let _ = prism_ops(&mut body, &base, (0.0, 1.0), leaning, faces, tol);
        } else {
            let _ = prism_ops(&mut body, &SQUARE, (0.0, 1.0), identity_map, faces, tol);
        }
    }
    describe_as_intersections(&mut body, tol);
    body
}

/// **A body with no contact leaves nothing undecided, over a box as at a
/// point**: the block of [`under_a_block`] is clear of the cube at
/// every member, though one of its ends is in the gap over the plane of the
/// cube's top. Red where a clear pair's heights stay on the record.
#[test]
fn a_block_clear_of_a_cube_leaves_nothing_undecided() {
    for block_first in [true, false] {
        let over = |(lo, hi): (f64, f64)| {
            session(|| {
                let range = Interval::from_bounds(lo, hi);
                let h = Sym::<Interval>::param_over(ParamSymbol::new(1), range, lo, hi);
                census_of!(under_a_block(h, block_first))
            })
        };
        for (errors, log) in [
            census_of!(under_a_block(45.0_f64, block_first)),
            over((31.0, 60.0)),
        ] {
            assert!(errors.is_empty(), "{errors:?}");
            assert!(log.escalations.is_empty(), "{log:?}");
        }
        let (errors, log) = over((2.0, 60.0));
        assert!(!errors.is_empty(), "the premise, some members undecided");
        assert!(!finals(&log)[0], "{log:?}");
    }
}

/// **A touch that a clear pair leaves to another pass is that pass's to
/// refuse**: a wedge standing on a corner in the gap over the inside of the
/// cube's top. Each of its edges is clear of the top, whichever way the
/// corner's height reads, and the vertex-face pass refuses the corner. Red
/// where that pass takes the edges' word.
#[test]
fn a_corner_that_the_edges_leave_to_the_vertex_pass_is_refused_there() {
    let tol = Tol::witness();
    let corner = |x: f64, y: f64, z: f64| {
        let up = 1.0 + 5.0 * EPS + y + 0.5 * z;
        Point3::new(0.5 + x + 0.3 * z, 0.5 + z, up)
    };
    let mut body = prism_z::<f64>(&SQUARE, 0.0, 1.0, tol).body;
    let wedge = [(0.0, 0.0), (0.3, 1.0), (-0.3, 1.0)];
    let faces = FaceGeometry::Certified;
    let _ = prism_ops(&mut body, &wedge, (0.0, 1.0), corner, faces, tol);
    describe_as_intersections(&mut body, tol);
    let (errors, log) = census_of!(body);
    let read = escalated(&errors);
    assert!(read.contains(&CensusRead::VertexFace.erased()), "{read:?}");
    assert!(!read.contains(&CensusRead::EdgeFace.erased()), "{read:?}");
    let left = |of: CensusRead| {
        let named = |e: &&geom_core::k_stats::Escalation| e.source.predicate == Some(of.erased());
        log.escalations.iter().filter(named).count()
    };
    assert_eq!(
        [left(CensusRead::VertexFace), left(CensusRead::EdgeFace)],
        [1, 0]
    );
}
