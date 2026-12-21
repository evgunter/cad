//! **A thin plane face's middle is read as the strip between its two long
//! sides.** The body pin: the designers' tool on a block's corner
//! (`test_support::tool_on_a_block_corner`), tilted `1e-7` at its 1 mm arm,
//! through every op in both orders just under the corner's offer. The
//! union and the subtractions hold the tool's thin side faces along the
//! block's edges, a millimetre by the tilt; a cell across one holds its two
//! long sides and no end. Without the strip's reading the embedding
//! question halves such a face along its length until the pair budget
//! runs out.

#![allow(clippy::expect_used, clippy::panic)]

use geom_core::{Band, Tol};
use test_utils::offer::{Outcome, report, run};
use topo::AtRestBody;
use topo::clearance::{
    Budgets, CellBudget, DEFAULT_MAX_CELL_DEPTH, Embedding, EngineRefusal, embedded,
};
use topo::test_support::{finished, tool_on_a_block_corner};

/// The corner's arm: 1 mm.
const ARM: f64 = 1e-3;

/// The pair budget the embedding question is asked at: the cavity door's
/// and the document door's (`editor_core::clearance::DEFAULT_MAX_CELL_PAIRS`),
/// neither of which this crate's tests can name.
const MAX_CELL_PAIRS: usize = 65_536;

/// Each ask's verdict, as measured: the op, the solid's face count, and
/// the verdict with the faces a refusal names.
const ASKED: &[&str] = &[
    "A ∩ B: 8 faces: Embedded",
    "B ∩ A: 8 faces: Embedded",
    "A ∖ B: 11 faces: Embedded",
    "B ∖ A: 9 faces: Embedded",
    "A ∪ B: 12 faces: Depth FaceKey(1v1)/FaceKey(7v7)",
    "B ∪ A: 12 faces: Depth FaceKey(2v1)/FaceKey(9v5)",
];

/// The embedding question over every solid the six runs of the generic
/// pose build at the design tilt `1e-7`, at the tolerance this process
/// runs at, each ask reported. A body holding a contact record is not
/// asked.
#[test]
#[ignore = "a child row: the_corners_bodies_read_their_thin_faces_middles_just_under_its_offer runs it"]
fn generic_corner_bodies_asked() {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("the witness band");
    let budgets = Budgets {
        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: MAX_CELL_PAIRS,
        max_decisions: topo::clearance::DEFAULT_MAX_DECISIONS,
        max_vertex_alone_depth: topo::clearance::DEFAULT_MAX_VERTEX_ALONE_DEPTH,
    };
    let (block, tool) = tool_on_a_block_corner(1e-7, 0.0, tol);
    let [a, b]: [AtRestBody<f64>; 2] = [finished("block", block, tol), finished("tool", tool, tol)];
    let runs = [
        ("A ∩ B", topo::intersect(&a, &b, tol)),
        ("B ∩ A", topo::intersect(&b, &a, tol)),
        ("A ∖ B", topo::subtract(&a, &b, tol)),
        ("B ∖ A", topo::subtract(&b, &a, tol)),
        ("A ∪ B", topo::union(&a, &b, tol)),
        ("B ∪ A", topo::union(&b, &a, tol)),
    ];
    let mut asked = Vec::new();
    for (op, out) in runs {
        let out = out.unwrap_or_else(|e| panic!("{op}: builds just under the offer: {e:?}"));
        let Some(built) = out.body().filter(|b| b.contacts().is_empty()) else {
            asked.push(format!("{op}: not asked"));
            continue;
        };
        let body = &built.body;
        for (solid, _) in body.solids() {
            let faces = body.faces_of_solid(solid).expect("a solid's faces");
            let n = faces.len();
            let verdict = match embedded(&body.geometric(), faces, band, budgets).verdict {
                Embedding::Embedded => "Embedded".to_owned(),
                Embedding::Refused(EngineRefusal::Budget { stop, a, b }) => {
                    let stop = match stop {
                        CellBudget::Depth { .. } => "Depth",
                        CellBudget::Pairs { .. } => "Pairs",
                        _ => "Budget",
                    };
                    format!("{stop} {a:?}/{b:?}")
                }
                other => format!("{other:?}"),
            };
            asked.push(format!("{op}: {n} faces: {verdict}"));
        }
    }
    report(
        "generic_corner_bodies_asked",
        &Outcome::Refused {
            key: asked.join("; "),
            defect: false,
            text: String::new(),
        },
    );
}

/// **Just under the corner's offer, the generic pose's bodies read their
/// thin faces' middles**: the subtraction's 9-face solid is embedded, and
/// no ask runs out of cell pairs. The unions' two 12-face solids reach the
/// depth floor on the block's top against the tool's, converging on the
/// corner at the tilt
/// (`work/embedwalk/two-plane-faces-converging-on-the-lying-pyramids-corner-reach-the-depth-floor.md`).
/// Red where a strip's middle is read by no presentation (three asks then
/// run out of pairs: `5v1/11v3`, `7v7/12v1`, `2v1/5v1`), and where any
/// ask's verdict moves: a wrong `Embedded`, a crossing, or another
/// refusal.
#[test]
fn the_corners_bodies_read_their_thin_faces_middles_just_under_its_offer() {
    let module = module_path!()
        .split_once("::")
        .map_or(module_path!(), |(_, m)| m);
    let design = 1e-9;
    let band =
        Band::new(design, geom_core::tolerance::DEFAULT_K * design).expect("the design band");
    let margin = 1e-7 / (1.0 + 1e-14_f64).sqrt() * ARM;
    let offer = band.offer_deciding(margin).expect("the corner's offer");
    let below = test_utils::offer::BELOW * offer;
    let got = run(&format!("{module}::generic_corner_bodies_asked"), below);
    let Outcome::Refused { key, .. } = &got else {
        panic!("at {below:e}: the child reports its asks: {got:?}");
    };
    let asked: Vec<&str> = key.split("; ").collect();
    assert_eq!(
        asked, ASKED,
        "at {below:e}, just under the offer: each ask's verdict"
    );
}
