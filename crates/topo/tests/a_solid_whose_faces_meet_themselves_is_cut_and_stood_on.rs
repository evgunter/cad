//! **Solids whose faces hold a point in two cells, by the public doors**: a
//! slab with spikes that end on its own walls, and prisms notched to theirs.
//! What a face holds at such a point is read from both cells
//! (`contain::face_cells_at`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/topo/src/boolean/",
    "crates/topo/src/census.rs",
    "crates/topo/src/contain.rs",
];

use geom_core::Tol;
use topo::test_support::prism_z;
use topo::{
    Assembled, AtRestBody, BooleanOp, BooleanResult, Built, SweepStrategy, ValidationError,
};

fn tol() -> Tol {
    Tol::witness()
}

fn prism(ring: &[(f64, f64)], (z0, z1): (f64, f64)) -> AtRestBody<f64> {
    let body = prism_z::<f64>(ring, z0, z1, tol()).body;
    topo::finish(Built::of(body), tol()).expect("a prism finishes")
}

fn rect(x: (f64, f64), y: (f64, f64)) -> [(f64, f64); 4] {
    [(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)]
}

fn op(op: BooleanOp, a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> AtRestBody<f64> {
    match topo::boolean_op_with(op, a, b, SweepStrategy::Realized, tol()) {
        Ok(BooleanResult::Body(out)) => out.body,
        Ok(BooleanResult::Empty) => panic!("{op:?}: empty"),
        Err(why) => panic!("{op:?}: {why}"),
    }
}

/// **A cut by a slab and the triangle that stands on its touches builds.** The
/// slab is 1 m high and holds 0 ≤ y about the origin, with a spike below whose
/// tip ends on that wall. The triangle has a corner on the tip. The box about
/// it loses the slab's upper half and the triangle's lower one:
/// `1.4·1.2 − ½·(1.4·0.6 + 0.09) − ½·0.4725`. Red where the slab's top is read
/// at the tip from one cell: the triangle's touch of the tip is then recorded
/// by itself, and the tool's seat does not read (`ToolSeatUnread`).
#[test]
fn a_cut_by_what_stands_on_a_slabs_own_touch_builds() {
    let slab = prism(&rect((-2.0, 2.0), (0.0, 3.0)), (0.0, 1.0));
    let spike = prism(&[(0.0, 0.0), (-0.5, -2.0), (0.5, -2.0)], (0.0, 1.0));
    let foot = prism(&rect((-2.0, 3.0), (-3.0, -2.0)), (0.0, 1.0));
    let side = prism(&rect((2.0, 3.0), (-3.0, 3.0)), (0.0, 1.0));
    let mut whole = slab;
    for piece in [&side, &foot, &spike] {
        whole = op(BooleanOp::Union, &whole, piece);
    }
    let mut tool = Assembled::<f64>::new();
    tool.graft_finished(&whole, None, tol()).unwrap();
    let triangle = prism(&[(0.0, 0.0), (2.0, 1.5), (-2.0, 1.5)], (1.0, 2.0));
    tool.graft_finished(&triangle, None, tol()).unwrap();
    let stood = topo::finish_assembled(tool, tol()).unwrap();
    assert!(stood.findings.is_empty(), "{:?}", stood.findings);

    let block = prism(&rect((-0.7, 0.7), (-0.6, 0.6)), (0.5, 1.5));
    let cut = op(BooleanOp::Subtract, &block, &stood.body);
    let resolution = topo::test_support::pinned_resolution(tol());
    let volume = topo::mass_properties(&cut, tol(), resolution)
        .unwrap()
        .enclosure
        .volume;
    let want = 1.4 * 1.2 - 0.5 * (1.4 * 0.6 + 0.09) - 0.5 * 0.4725;
    assert!((volume - want).abs() < 1e-9, "{volume} for {want}");
}

/// **Two prisms notched up to the place where their walls cross share no
/// face area.** Neither pair shares anything: two slivers of each about the
/// origin, and two wider pieces cut at 10 to 100 and at -10 to 20 degrees. Red
/// where two sides that cross are taken for a shared quadrant: the tops are
/// then `SameSideInterference`.
///
/// **Not yet**
/// (`work/censusread/a-solids-material-about-an-edge-is-read-without-its-other-wall-there.md`):
/// the pair is still said to interfere, where the two upright edges of the
/// notches run together, and this pins that.
#[test]
fn prisms_notched_to_where_their_walls_cross_share_no_face_area() {
    let o = (0.0, 0.0);
    let bow = [(-3.0, 0.0), (3.0, 0.0), (3.0, 1.0), o, (-3.0, 1.0)];
    let turned = bow.map(|(x, y)| (y, -x));
    let t = |degrees: f64| degrees.to_radians().tan();
    let wide = [
        (-3.0, 0.0),
        (3.0, 0.0),
        (3.0, 3.0 * t(10.0)),
        o,
        (3.0 / t(100.0), 3.0),
        (-3.0, 3.0),
    ];
    let across = [
        (0.0, 3.0),
        (0.0, -3.0),
        (3.0, -3.0),
        (3.0, -3.0 * t(10.0)),
        o,
        (3.0, 3.0 * t(20.0)),
        (3.0, 3.0),
    ];
    for (what, a, b) in [
        ("slivers", &bow[..], &turned[..]),
        ("pieces", &wide, &across),
    ] {
        let mut both = prism_z::<f64>(a, 0.0, 1.0, tol()).body;
        topo::graft_disjoint_all_keyed(&mut both, &prism_z::<f64>(b, 0.0, 1.0, tol()).body)
            .unwrap();
        // Each solid meets itself where no record says so, and its finish
        // refuses it for that.
        let asked = topo::finish_assembled(Assembled::of_solids(both.clone()), tol());
        let refused = asked.map(|_| ()).unwrap_err();
        assert!(
            matches!(
                refused.as_slice(),
                [ValidationError::BoundaryMeetsItself { .. }, ..]
            ),
            "{what}: {refused:?}"
        );
        let stood = topo::test_support::answered_unasked(|| {
            topo::finish_assembled(Assembled::of_solids(both), tol())
        })
        .unwrap();
        let wrong: Vec<_> = (stood.findings.iter())
            .filter(|found| !matches!(found, ValidationError::UnrecordedContact { .. }))
            .collect();
        assert!(
            matches!(wrong[..], [ValidationError::TouchInterference { .. }]),
            "{what}: {wrong:?}"
        );
    }
}
