//! **A spline wall's pole is read where its bands meet**: the dome of
//! `fixtures/spline-pole/dome.step` (and `dome30.step`, the same dome
//! turned 30° about its axis), a full revolution of a cubic profile
//! that ends on the axis, stated as two rational B-spline half-bands
//! meeting at the pole with no edge there. Import splits each half-band
//! at its double knot, so the dome's wall is four spline quarters, each
//! chart collapsing its `v`-high side to the pole, which tier 3 places at
//! the pole vertex (check 6, a spline net's collapsed side).
//!
//! Each pair of quarters is asked the injectivity question on its own,
//! as two scopes, so a row reads what the pairs across faces read at the
//! pole whatever the walk meets first; and the whole body is asked too,
//! each quarter against itself at the pole included, which the blow-up
//! at a collapsed side reads (`topo::injective`'s `certify_self`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeSet;

use geom_core::{Band, RigidMotion, Tol, UnitVec3, Vec3};
use step_import::{ImportOptions, StepImport, import_step};
use topo::clearance::{
    BoundVerdict, Budgets, ClearanceBound, DEFAULT_MAX_CELL_DEPTH, Embedding, Side, Sweep, Which,
};
use topo::{Body, EdgeKey, FaceKey, Isometry, LoopBoundary};

fn fixture(path: &str) -> String {
    let p = format!("{}/tests/fixtures/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("reading {p}: {e}"))
}

/// The edges a face's loops run along.
fn edges_of(body: &Body<f64>, f: FaceKey) -> BTreeSet<EdgeKey> {
    body.face(f)
        .unwrap()
        .loops()
        .flat_map(|(l, _, _)| match body.get_loop(l).unwrap().boundary {
            LoopBoundary::Empty { .. } => Vec::new(),
            LoopBoundary::Cycle { first } => body
                .loop_cycle(first)
                .unwrap()
                .into_iter()
                .map(|he| body.get_half_edge(he).unwrap().edge)
                .collect(),
        })
        .collect()
}

/// **Every pair of quarters holds, each within a hundred splits.** A
/// cell holding the pole is near the pole on both quarters, and the pole
/// is a whole side of each chart (`v` at the knot domain's top), so no
/// split moves a cell off it. Read as a collapsed side of the chart
/// (`topo::injective`'s `singular_ends`, a spline net's collapsed side),
/// the pole is the presentation's zero and the pair parts by a plane
/// through it; read as a loose vertex, every polar strip of one quarter
/// splits against every one of the other until the pair budget runs out
/// (measured at 65,536 pairs: every pair `Budget`, 37 s on each
/// pole-only pair and 89-113 s on each edge-sharing one). Red if the
/// departure arm reads a collapsed side on the analytic charts alone.
///
/// Two quarters that share a meridian meet tangent along it, a stated
/// one or a knot line, and part by a plane chosen through its control
/// points (`topo::injective`'s `spline_plane`), which holds the meridian
/// only to the band: beside the pole each quarter is presented by its
/// corner of the meridian and the collapsed side, and the corner is read
/// by `ψ`'s value along the meridian's row, decided zero at the band.
/// Without the plane the pairs refuse `Uncertified` on the departure arm
/// at the meridian, at the depth floor beside the pole: the shared
/// edge's graph is the only separator through a spline edge, and it
/// reads no cell by value; without the corner read by value they refuse
/// the same way.
#[test]
fn a_spline_domes_quarters_part_at_their_pole() {
    quarters_part("spline-pole/dome.step", None);
}

/// **The dome turned 30° about its axis parts the same way.** Its
/// meridians' control points `(ρ·cos 30°, ρ·sin 30°, z)` are rounded to
/// `f64`, so no plane holds them exactly (four of them span a
/// determinant about `2e-17`, not zero); each pair reads by the value of
/// `ψ` along the meridian's row. Red if a spline edge gets a plane only
/// where its control points are one plane exactly.
#[test]
fn a_spline_dome_turned_off_its_quadrants_parts_at_its_pole() {
    quarters_part("spline-pole/dome30.step", None);
}

/// **The dome moved by a general rigid motion parts the same way**: a
/// turn of 0.7 about `(1, −2, 0.5)` and a shift, as
/// `crates/sweep/tests/a_moved_body_keeps_its_verdict.rs` moves its
/// bodies. Every control point is rounded off the plane its meridian lay
/// in.
#[test]
fn a_moved_spline_dome_parts_at_its_pole() {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("a band");
    let axis = UnitVec3::new(
        Vec3::new(1.0, -2.0, 0.5),
        geom_core::test_support::StandIn::Reading,
        band,
    )
    .unwrap();
    let motion = RigidMotion::rotation(axis, 0.7)
        .unwrap()
        .translated(Vec3::new(3.0, -1.25, 0.5))
        .unwrap();
    quarters_part("spline-pole/dome.step", Some(Isometry::Proper(motion)));
}

/// Every pair of the dome's four quarters, finished and then moved by
/// `motion`, holds within a hundred splits: the two that share the pole
/// alone and the four that share a meridian.
fn quarters_part(path: &str, motion: Option<Isometry<f64>>) {
    let tol = Tol::witness();
    let imported = import_step(fixture(path), &ImportOptions::default(), tol)
        .unwrap_or_else(|e| panic!("{path} imports: {e_at}", e_at = e.render()));
    let StepImport::Solid { body, .. } = imported else {
        panic!("{path} is a solid");
    };
    let b = &*body;
    topo::validate_geometric(b, tol).unwrap_or_else(|e| panic!("{path} tier 3: {e:?}"));
    let walls: Vec<FaceKey> = b
        .faces()
        .map(|(k, _)| k)
        .filter(|&f| matches!(b.face_surface(f), Ok(geom::Surface::Nurbs(_))))
        .collect();
    assert_eq!(
        walls.len(),
        4,
        "{path}: the wall imports as four spline quarters"
    );
    let at_rest = topo::finish(topo::Built::of(b.clone()), tol)
        .unwrap_or_else(|e| panic!("{path} finishes: {e:?}"));
    let at_rest = match &motion {
        Some(m) => at_rest
            .moved_by(m, tol)
            .unwrap_or_else(|e| panic!("{path} moves: {e:?}")),
        None => at_rest,
    };
    let geometric = at_rest.geometric();
    let window = |f, which| {
        Side::windows_of(
            &geometric,
            vec![f],
            which,
            geom_core::Band::linear(geom_core::Tol::witness()).unwrap(),
        )
        .expect("a window")
    };
    let sweep = Sweep {
        bound: ClearanceBound::StrictlyPositive,
        band: Band::linear(tol).expect("a band"),
        budgets: Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: 4_096,
        },
    };
    let (mut pole_only, mut edge_sharing) = (0, 0);
    for (i, &x) in walls.iter().enumerate() {
        for &y in &walls[i + 1..] {
            let r = sweep.run(
                &window(x, Which::First),
                &window(y, Which::Second),
                true,
                |_| Err::<(), _>("no witness confirmed".to_owned()),
            );
            let shares_edge = !edges_of(b, x).is_disjoint(&edges_of(b, y));
            if shares_edge {
                edge_sharing += 1;
            } else {
                pole_only += 1;
            }
            assert!(
                matches!(r.verdict, BoundVerdict::Holds) && r.receipt.splits <= 100,
                "{path} moved {}: {x:?} and {y:?} (sharing an edge: {shares_edge}) hold within \
                 a hundred splits: {:?} {:?}",
                motion.is_some(),
                r.verdict,
                r.receipt
            );
        }
    }
    assert_eq!(
        (pole_only, edge_sharing),
        (2, 4),
        "{path}: two opposite pairs, four sharing an edge"
    );
}

/// **The whole dome is embedded**, as imported and turned 30° about its
/// axis: every face against itself and every pair, each quarter against
/// itself at the pole among them (the blow-up at a collapsed side), at
/// the document door's pair budget. Red if a quarter against itself at
/// its pole is refused as the chart's collapse.
#[test]
fn a_spline_dome_is_embedded_whole() {
    let tol = Tol::witness();
    for path in ["spline-pole/dome.step", "spline-pole/dome30.step"] {
        let imported = import_step(fixture(path), &ImportOptions::default(), tol)
            .unwrap_or_else(|e| panic!("{path} imports: {}", e.render()));
        let StepImport::Solid { body, .. } = imported else {
            panic!("{path} is a solid");
        };
        let of = topo::geometric(&body, tol).unwrap_or_else(|e| panic!("{path} tier 3: {e:?}"));
        let got = topo::clearance::embedded(
            &of,
            body.faces().map(|(k, _)| k).collect(),
            Band::linear(tol).expect("a band"),
            Budgets {
                max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                max_cell_pairs: 65_536,
            },
        )
        .verdict;
        assert!(
            matches!(got, Embedding::Embedded),
            "{path}: the dome is embedded whole: {got:?}"
        );
    }
}

/// **A dome less its top is held**, though check 6 does not place the pole
/// its quarters lost: their level rims are rational splines, and a spline
/// wall's collapsed side off such a boundary is on the not-yet-checked list
/// (`topo::validate_geometric`). Red if it is refused as undecided there.
#[test]
fn a_dome_less_its_top_is_held() {
    let tol = Tol::witness();
    let read = import_step(
        fixture("spline-pole/dome.step"),
        &ImportOptions::default(),
        tol,
    );
    let Ok(StepImport::Solid { body, .. }) = read else {
        panic!("the dome is a solid");
    };
    let far = (-9.0, 9.0);
    let top = sweep::test_support::brick(far, far, (0.5, 9.0), tol);
    let top = crate::common::at_rest(&top);
    let topo::BooleanResult::Body(cut) = topo::subtract(&body, &top, tol).unwrap() else {
        panic!("a body");
    };
    let rims = cut
        .body
        .edges()
        .filter(|(_, e)| {
            let curve = cut.body.get_curve_geom(e.curve).unwrap();
            matches!(curve.certified().unwrap().carrier(), geom::Curve3::Nurbs(n)
                if geom_brep::props::is_rational(n.as_ref()))
        })
        .count();
    assert_eq!(rims, 4, "the quarters' level rims are rational splines");
    crate::common::at_rest(&cut.body);
}
