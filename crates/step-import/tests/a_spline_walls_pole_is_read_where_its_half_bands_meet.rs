//! **A spline wall's pole is read where its bands meet**: the dome of
//! `fixtures/spline-pole/dome.step`, a full revolution of a cubic profile
//! that ends on the axis, stated as two rational B-spline half-bands
//! meeting at the pole with no edge there. Import splits each half-band
//! at its double knot, so the dome's wall is four spline quarters, each
//! chart collapsing its `v`-high side to the pole, which tier 3 places at
//! the pole vertex (check 6, a spline net's collapsed side).
//!
//! Each pair of quarters is asked the injectivity question on its own,
//! as two scopes: the body's question ends at a quarter against itself
//! at the pole first (`CollapsedChart`,
//! `work/embed/a-spline-walls-self-pair-at-its-collapsed-side-has-no-certificate.md`),
//! which hides what the pairs across faces read there.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeSet;

use geom_core::{Band, Tol};
use step_import::{ImportOptions, StepImport, import_step};
use topo::clearance::{
    BoundVerdict, Budgets, ClearanceBound, DEFAULT_MAX_CELL_DEPTH, Side, Sweep, Which,
};
use topo::{Body, EdgeKey, FaceKey, LoopBoundary};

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
/// one or a knot line, and part by the plane it lies in: its control
/// points are on one plane exactly (`topo::injective`'s `spline_plane`).
/// Beside the pole each quarter is presented by its corner of the
/// meridian and the collapsed side, the meridian read on its edge.
/// Without the plane the pairs refuse `Uncertified` on the departure arm
/// at the meridian, at the depth floor beside the pole: the shared
/// edge's graph is the only separator through a spline edge, and it
/// reads no cell by value; without the meridian read on its edge at the
/// corner they refuse the same way, as no plane signs a corner whose
/// regular side is a spline's row.
#[test]
fn a_spline_domes_quarters_part_at_their_pole() {
    let tol = Tol::witness();
    let imported = import_step(
        &fixture("spline-pole/dome.step"),
        &ImportOptions::default(),
        tol,
    )
    .unwrap_or_else(|e| panic!("the dome imports: {e_at}", e_at = e.render()));
    let StepImport::Solid { body, .. } = imported else {
        panic!("the dome is a solid");
    };
    let b = &*body;
    topo::validate_geometric(b, tol).unwrap_or_else(|e| panic!("tier 3: {e:?}"));
    let walls: Vec<FaceKey> = b
        .faces()
        .map(|(k, _)| k)
        .filter(|&f| matches!(b.face_surface(f), Ok(geom::Surface::Nurbs(_))))
        .collect();
    assert_eq!(walls.len(), 4, "the wall imports as four spline quarters");
    let at_rest = topo::finish(topo::Built::of(b.clone()), tol)
        .unwrap_or_else(|e| panic!("the dome finishes: {e:?}"));
    let geometric = at_rest.geometric();
    let window = |f, which| Side::windows_of(&geometric, vec![f], which).expect("a window");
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
            assert!(
                r.receipt.splits <= 100,
                "{x:?} and {y:?} are read within a hundred splits: {:?} {:?}",
                r.verdict,
                r.receipt
            );
            if edges_of(b, x).is_disjoint(&edges_of(b, y)) {
                pole_only += 1;
                assert!(
                    matches!(r.verdict, BoundVerdict::Holds),
                    "{x:?} and {y:?} share the pole alone and hold: {:?} {:?}",
                    r.verdict,
                    r.receipt
                );
            } else {
                edge_sharing += 1;
                assert!(
                    matches!(r.verdict, BoundVerdict::Holds),
                    "{x:?} and {y:?} share a meridian and part by its plane: {:?} {:?}",
                    r.verdict,
                    r.receipt
                );
            }
        }
    }
    assert_eq!(
        (pole_only, edge_sharing),
        (2, 4),
        "two opposite pairs, four sharing an edge"
    );
}
