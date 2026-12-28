//! **A pivot mated to a body that is worked out again**: what its row was
//! given is read as it was, and no corner of the body is offered for it.
//!
//! Module kind: **driver** — tests of the app driver.

use super::*;
use crate::placement::PlacementEditor;
use crate::tools::ToolKind;
use pncad::document::{LoopProgram, VarKind};

/// The top of the block, and of the plate that the cut leaves.
const BLOCK_TOP: [f64; 3] = [0.07, 0.01, 0.02];
const PLATE_TOP: [f64; 3] = [0.005, 0.03, 0.01];

fn editor(bench: &mut Bench) -> &mut PlacementEditor {
    (bench.driver.app.tools.placement_mut()).expect("the placement editor is open")
}

/// The placement of the body whose top is at `top` open with a new pivot row,
/// given what is at `on` and at `to`.
fn pivoting(mut bench: Bench, top: [f64; 3], [on, to]: [[f64; 3]; 2]) -> Bench {
    bench.driver.app.tools.open(ToolKind::Place);
    bench.driver.settle().expect("settles");
    // The first click says whose placement.
    bench.click_at(top);
    bench.driver.settle().expect("settles");
    editor(&mut bench).add_mate(VarKind::Pivot);
    bench.driver.settle().expect("settles");
    for at in [on, to] {
        bench.click_at(at);
        bench.driver.settle().expect("settles");
    }
    let rows = editor(&mut bench).rows();
    assert_eq!(rows.len(), 1, "the premise");
    assert_eq!(rows[0].kind(), VarKind::Pivot, "the premise");
    bench
}

/// The nodes of the corners that the picture asks for.
fn asked(bench: &Bench) -> Vec<RecipeNodeId> {
    let app = &bench.driver.app;
    let index = app.drawn.index().map(|index| &**index);
    let display = app.session.display_view();
    crate::pane::viewport::asked_corners(index, &display, &app.session, &app.tools)
        .iter()
        .map(|corner| corner.node)
        .collect()
}

/// `placed`, a body on `extrude`, is worked out again, and the run stands
/// there. Every face and edge of it stays one.
fn owed(bench: &mut Bench, placed: RecipeNodeId, extrude: RecipeNodeId) {
    bench.paced.hold(Some(placed));
    bench.ops(vec![SessionOp::SetSlot {
        node: extrude,
        slot: SlotId::Distance,
        value: crate::props::SlotValue::Continuous(8.0e-3),
    }]);
    bench.until_held();
    let waits = bench.driver.session().waits_for(placed);
    assert!(waits.is_some(), "the premise: it is owed");
}

/// Whether the pivot's row says its copy is turned round.
fn turned(bench: &mut Bench) -> bool {
    editor(bench).rows()[0].flip()
}

fn settled(bench: &mut Bench) {
    bench.paced.hold(None);
    bench.driver.settle().expect("settles");
}

/// **While the face a pivot meets is worked out, the row reads it as it was,
/// and no other body offers a corner for it.** So it is after a pick on the
/// near side too, which is read off the run as far as it has got.
///
/// *Red if* a face with no corners to read is taken for no face, which leaves
/// every other body's to be asked for; or if a pick forgets that the face is
/// flat while it is owed, and with it that the two are to meet.
#[test]
fn a_pivots_face_that_is_owed_stays_as_read_and_offers_no_corner() {
    let third = rectangle([0.09, 0.0], 0.02, 0.02);
    let mut bench = pivoting(
        Bench::beside(vec![third]),
        BLOCK_TOP,
        [BLOCK_TOP, PLATE_TOP],
    );
    let (block, cut, plate) = (bench.block, bench.cut, bench.plate);
    assert!(turned(&mut bench), "the premise: the faces meet");
    let before = asked(&bench);
    assert_eq!(
        before,
        [vec![block; 4], vec![cut; 4]].concat(),
        "the premise"
    );

    owed(&mut bench, cut, plate);
    assert_eq!(asked(&bench), vec![block; 4]);
    assert!(turned(&mut bench));
    bench.click_at([0.06, 0.0, 0.02]);
    bench.frames(2);
    assert_eq!(asked(&bench), vec![], "the block's corner is given");
    assert!(turned(&mut bench), "after the pick");

    settled(&mut bench);
    assert_eq!(asked(&bench), vec![cut; 4]);
    assert!(turned(&mut bench));
}

/// **A pick made while the rim a pivot meets is worked out leaves the two
/// faces meeting.**
///
/// *Red if* which way the rim's face looks is forgotten while it is owed: the
/// copy then stands as where nothing is known of the faces, not turned round.
#[test]
fn a_pivots_rim_that_is_owed_keeps_the_way_its_face_looks() {
    let disc = Node::Profile(ProfileProgram {
        loops: vec![
            LoopProgram::circle(0.06, 0.08, 0.01)
                .expect("a circle")
                .into(),
        ],
        ids: Vec::new(),
        on: None,
    });
    // On the upper rim, off the ends of its arcs, which are points, and on the
    // side that the camera sees.
    let off = 0.01 * std::f64::consts::FRAC_1_SQRT_2;
    let rim = [0.06 - off, 0.08 - off, 0.02];
    let mut bench = pivoting(Bench::beside(vec![disc]), BLOCK_TOP, [BLOCK_TOP, rim]);
    assert!(turned(&mut bench), "the premise: the faces meet");
    let doc = bench.driver.session().doc();
    let [.., extrude, placed] = doc.ids()[..] else {
        panic!("the disc's nodes");
    };

    owed(&mut bench, placed, extrude);
    assert!(turned(&mut bench));
    bench.click_at([0.06, 0.0, 0.02]);
    bench.frames(2);
    assert_eq!(asked(&bench), vec![], "the block's corner is given");
    assert!(turned(&mut bench), "after the pick");

    settled(&mut bench);
    assert!(turned(&mut bench));
}
