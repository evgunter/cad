//! Reviewer probes of PR 11297 (a second pair of picks makes the mate
//! finer), through the session's door as `finer_mate.rs` lands a draft.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]
#![allow(clippy::print_stdout)]

use crate::flag_and_pivot::Scene;

use pncad::document::{Coord, Dimension, Formula, FreeVar, Operand, VarKind, VarName};
use pncad::geom_core::linalg::Affine3;
use viewer::placement::{MatePick, PlacementEditor};
use viewer::session::SessionOp;
use viewer::test_support::{MATING_HEIGHT, len};

const LEFT: usize = 0;
const RIGHT: usize = 1;
const HALF: [f64; 2] = [0.025, 0.02];
const TOP: f64 = MATING_HEIGHT[LEFT];

type Dir = [f64; 3];
const X: Dir = [1.0, 0.0, 0.0];
const BACK_X: Dir = [-1.0, 0.0, 0.0];
const FRONT: Dir = [0.0, -1.0, 0.0];
const REAR: Dir = [0.0, 1.0, 0.0];
const UP: Dir = [0.0, 0.0, 1.0];
const DOWN: Dir = [0.0, 0.0, -1.0];
type Faces = (Dir, Dir);
const REST: Faces = (DOWN, UP);
const RIGHT_LEVEL: Faces = (X, X);
const FRONT_LEVEL: Faces = (FRONT, FRONT);

fn faces(scene: &Scene, (on, to): Faces) -> Vec<MatePick> {
    vec![scene.face(RIGHT, on), scene.face(LEFT, to)]
}

fn upright(scene: &Scene) -> Vec<MatePick> {
    [RIGHT, LEFT]
        .map(|body| {
            let half = HALF[body];
            scene.edge(body, scene.edge_named(body, [-half, -half, 0.0], UP))
        })
        .to_vec()
}

fn undo(scene: &mut Scene) {
    let undone = scene.session.perform(SessionOp::Undo);
    assert!(undone.refusal.is_none(), "{:?}", undone.refusal);
    scene.session.pump();
}

fn same_place(a: &Affine3<f64>, b: &Affine3<f64>) -> f64 {
    (a.translation - b.translation).norm()
        + (a.linear.c0 - b.linear.c0).norm()
        + (a.linear.c1 - b.linear.c1).norm()
        + (a.linear.c2 - b.linear.c2).norm()
}

fn goes(scene: &Scene, tool: &PlacementEditor) -> Vec<(String, String)> {
    let (doc, ev) = scene.session.landed_pair().expect("landed");
    let proposal = tool
        .proposal(doc, ev, scene.session.tol())
        .expect("a bundle");
    proposal
        .lets_go(doc)
        .into_iter()
        .map(|(name, by)| (name.to_owned(), viewer::placement::value_text(doc, by)))
        .collect()
}

fn values(scene: &Scene, tool: &PlacementEditor) -> Vec<(Coord<Operand>, String)> {
    let (doc, ev) = scene.session.landed_pair().expect("landed");
    let proposal = tool
        .proposal(doc, ev, scene.session.tol())
        .expect("a bundle");
    proposal
        .values
        .iter()
        .map(|row| (row.coord.clone(), viewer::placement::value_text(doc, &row.by)))
        .collect()
}

fn declare(scene: &mut Scene, name: &str, dim: Dimension, value: f64) {
    let declared = scene.session.perform(SessionOp::DeclareVar {
        name: VarName::new(name).expect("a name"),
        value: FreeVar::continuous(dim, value),
    });
    assert!(declared.refusal.is_none(), "{:?}", declared.refusal);
    scene.session.pump();
}

fn pair(scene: &mut Scene, tool: &mut PlacementEditor, picks: Vec<MatePick>) {
    scene.give(tool, picks);
    scene.lands(tool);
}

/// Claim 3: a pair removed leaves the copy where it stands, with offsets on
/// every pair, a slide typed, and a spin typed.
#[test]
fn r2_a_removal_keeps_the_copy_with_offsets_slides_and_spins() {
    let mut worst: f64 = 0.0;
    let mut report = Vec::new();
    // (pairs, offsets, which goes)
    let shapes: Vec<(&str, Vec<Faces>, bool)> = vec![
        ("flag", vec![REST, RIGHT_LEVEL], false),
        ("frame", vec![REST, RIGHT_LEVEL, FRONT_LEVEL], false),
        ("pivot", vec![REST], true),
    ];
    for (what, pairs, pin) in shapes {
        let rows = pairs.len() + usize::from(pin);
        for goes_row in 0..rows {
            let mut scene = Scene::blocks();
            let mut tool = scene.editor();
            for &p in &pairs {
                let picks = faces(&scene, p);
                pair(&mut scene, &mut tool, picks);
            }
            if pin {
                let picks = upright(&scene);
                pair(&mut scene, &mut tool, picks);
            }
            // offsets on each row that takes one
            for row in 0..tool.rows().len() {
                if tool.rows()[row].kind() == VarKind::Plane {
                    tool.set_offset(row, Some(len(0.002 + 0.001 * row as f64)));
                    scene.lands(&mut tool);
                }
            }
            // a value typed on each freedom left
            let left = values(&scene, &tool);
            for (coord, _) in &left {
                let by = match coord.dimension() {
                    Dimension::Length => len(0.0035),
                    _ => viewer::test_support::ang(0.3),
                };
                tool.type_value(coord.clone(), by);
                scene.lands(&mut tool);
            }
            let stood = scene.stands();
            let said = goes(&scene, &{
                let mut t = tool.clone();
                t.strike(goes_row, true);
                t
            });
            tool.strike(goes_row, true);
            let landed = scene.offered(&mut tool);
            let off = same_place(&scene.stands(), &stood);
            worst = worst.max(off);
            report.push(format!(
                "{what}: row {goes_row} removed, landed {landed}, moved {off:.3e}, said {said:?}, left {:?}",
                values(&scene, &tool)
            ));
        }
    }
    for line in &report {
        println!("{line}");
    }
    assert!(worst < 1e-9, "a removal moved the copy by {worst}");
}

/// Claim 3: picked again on the same place, and turned round twice.
#[test]
fn r2_picked_again_and_turned_twice_keep_the_copy() {
    let mut scene = Scene::blocks();
    let mut tool = scene.editor();
    for p in [REST, RIGHT_LEVEL] {
        let picks = faces(&scene, p);
        pair(&mut scene, &mut tool, picks);
    }
    tool.set_offset(1, Some(len(0.003)));
    scene.lands(&mut tool);
    let left = values(&scene, &tool);
    println!("left: {left:?}");
    tool.type_value(left[0].0.clone(), len(0.004));
    scene.lands(&mut tool);
    let (stood, bundle, states) = (
        scene.stands(),
        scene.bundle(),
        scene.session.history().len(),
    );
    // Picked again on the same place: each row, each pick.
    for row in 0..2 {
        tool.focus(row);
        let picks = faces(&scene, [REST, RIGHT_LEVEL][row]);
        scene.give(&mut tool, picks);
        let landed = scene.offered(&mut tool);
        let off = same_place(&scene.stands(), &stood);
        println!(
            "row {row} picked again: landed {landed}, moved {off:.3e}, same bundle {}, states +{}",
            scene.bundle() == bundle,
            scene.session.history().len() - states
        );
        assert!(off < 1e-9, "picked again moved it {off}");
    }
    // Turned twice.
    for row in 0..2 {
        if !tool.chooses_sense(row) {
            println!("row {row} has no sense");
            continue;
        }
        let was = tool.rows()[row].flip();
        tool.set_sense(row, !was);
        let a = scene.offered(&mut tool);
        let mid = same_place(&scene.stands(), &stood);
        tool.set_sense(row, was);
        let b = scene.offered(&mut tool);
        let off = same_place(&scene.stands(), &stood);
        println!(
            "row {row} turned twice: landed {a} {b}, mid moved {mid:.3e}, end moved {off:.3e}, values {:?}",
            values(&scene, &tool)
        );
        assert!(off < 1e-9, "turned twice moved it {off}");
    }
}

/// Claim 4: a variable on a slide, and an expression, when a pair goes or
/// one comes.
#[test]
fn r2_a_variable_that_stops_acting_is_named() {
    let mut scene = Scene::blocks();
    declare(&mut scene, "px", Dimension::Length, 0.011);
    declare(&mut scene, "pa", Dimension::Angle, 0.2);
    let mut tool = scene.editor();
    for p in [REST, RIGHT_LEVEL] {
        let picks = faces(&scene, p);
        pair(&mut scene, &mut tool, picks);
    }
    let left = values(&scene, &tool);
    let [(slide, _)] = &left[..] else {
        panic!("one slide: {left:?}")
    };
    let by = viewer::placement::typed_value(scene.session.committed_doc(), slide.clone(), "px*2")
        .unwrap_or_else(|refused| panic!("{refused}"));
    tool.type_value(slide.clone(), by);
    scene.lands(&mut tool);
    println!("with px: {:?}", values(&scene, &tool));
    for row in 0..2 {
        let mut fewer = tool.clone();
        fewer.strike(row, true);
        let said = goes(&scene, &fewer);
        let after = values(&scene, &fewer);
        println!("strike {row}: said {said:?}; values {after:?}");
        let kept = after.iter().any(|(_, by)| by.contains("px"));
        let named = said.iter().any(|(_, by)| by.contains("px"));
        assert!(kept || named, "px went in silence when row {row} was struck");
    }
    // A third pair ends the slide.
    let mut more = tool.clone();
    let picks = faces(&scene, FRONT_LEVEL);
    scene.give(&mut more, picks);
    let said = goes(&scene, &more);
    println!("third pair: said {said:?}");
    assert!(said.iter().any(|(_, by)| by.contains("px")));

    // An offset that is an expression, on the pair whose sense the mate does
    // not read, when the pair before it goes.
    let mut scene = Scene::blocks();
    declare(&mut scene, "gap", Dimension::Length, 0.003);
    let mut tool = scene.editor();
    for p in [REST, RIGHT_LEVEL, FRONT_LEVEL] {
        let picks = faces(&scene, p);
        pair(&mut scene, &mut tool, picks);
    }
    let doc = scene.session.committed_doc();
    let gap = viewer::placement::typed_value(doc, Coord::Slide(None), "gap")
        .unwrap_or_else(|refused| panic!("{refused}"));
    for row in 0..3 {
        tool.set_offset(row, Some(gap.clone()));
        scene.lands(&mut tool);
    }
    let stood = scene.stands();
    for row in 0..3 {
        let mut fewer = tool.clone();
        fewer.strike(row, true);
        let said = goes(&scene, &fewer);
        println!("frame with gap offsets, strike {row}: said {said:?}");
    }
    for row in [0, 0] {
        tool.strike(row, true);
        scene.lands(&mut tool);
        let off = same_place(&scene.stands(), &stood);
        let offs: Vec<_> = tool
            .rows()
            .iter()
            .map(|r| {
                r.offset()
                    .map(|by| viewer::placement::value_text(scene.session.committed_doc(), by))
            })
            .collect();
        println!("struck first: moved {off:.3e}; offsets left {offs:?}");
        assert!(off < 1e-9, "moved {off}");
        assert!(
            offs.iter().all(|o| o.as_deref().is_some_and(|o| o.contains("gap"))),
            "an offset written `gap` is a number now: {offs:?}"
        );
    }
}

/// Claim 5: the order of the first two pairs, and a copy that starts turned.
#[test]
fn r2_which_way_a_pair_opens() {
    for (what, order) in [
        ("rest then side", vec![REST, RIGHT_LEVEL]),
        ("side then rest", vec![RIGHT_LEVEL, REST]),
        ("front then rest", vec![FRONT_LEVEL, REST]),
        ("side against side then rest", vec![(BACK_X, X), REST]),
        ("rest then rear to front", vec![REST, (REAR, FRONT)]),
    ] {
        let mut scene = Scene::blocks();
        let mut tool = scene.editor();
        let mut landed = Vec::new();
        for &p in &order {
            let picks = faces(&scene, p);
            scene.give(&mut tool, picks);
            landed.push(scene.offered(&mut tool));
        }
        let at = scene.stands();
        // The block's own centre, and its up.
        let centre = at.transform_point(pncad::geom_core::linalg::Point3::new(
            viewer::test_support::MATING_AT[RIGHT],
            0.0,
            MATING_HEIGHT[RIGHT] / 2.0,
        ));
        let up = at.linear.c2;
        println!(
            "{what}: landed {landed:?}; centre ({:.4}, {:.4}, {:.4}); its up ({:.2}, {:.2}, {:.2}); pending {:?}",
            centre.x, centre.y, centre.z, up.x, up.y, up.z,
            tool.pending().map(|p| p.to_string())
        );
        // Buried: the block's centre inside the plate.
        let inside = centre.x.abs() < HALF[LEFT] && centre.y.abs() < HALF[LEFT] && centre.z < TOP;
        assert!(!inside, "{what}: the block is buried in the plate");
    }
}

/// Claim 7: undo between two picks, and a pick on another copy.
#[test]
fn r2_half_a_pair_and_undo() {
    let mut scene = Scene::blocks();
    let mut tool = scene.editor();
    let picks = faces(&scene, REST);
    pair(&mut scene, &mut tool, picks);
    let picks = faces(&scene, RIGHT_LEVEL);
    pair(&mut scene, &mut tool, picks);
    let two = scene.bundle();
    // Half a pair, then undo, then the editor follows the document.
    let half = faces(&scene, FRONT_LEVEL);
    scene.give(&mut tool, vec![half[0].clone()]);
    println!("half: offered {}", scene.offered(&mut tool));
    assert_eq!(scene.bundle(), two);
    undo(&mut scene);
    let said = tool.reconcile(
        scene.session.committed_doc(),
        scene.session.landed_pair().expect("landed"),
    );
    println!("after undo, reconcile said {said:?}; rows {}", tool.rows().len());
    println!(
        "reloaded rows: {:?}; active {:?}",
        (0..tool.rows().len())
            .map(|r| tool.numbered(r).to_string())
            .collect::<Vec<_>>(),
        tool.active()
    );
    scene.give(&mut tool, vec![half[1].clone()]);
    let landed = scene.offered(&mut tool);
    println!(
        "second half after undo: landed {landed}; rows {:?}; pending {:?}",
        (0..tool.rows().len())
            .map(|r| tool.numbered(r).to_string())
            .collect::<Vec<_>>(),
        tool.pending().map(|p| p.to_string())
    );
}

// ---- Claim 1 and 3: cuts written by hand, of many shapes ----

use crate::flag_and_pivot::{flipped, posed};
use pncad::document::pose::{PoseDef, PoseRole, RoleRead};
use pncad::document::{Mate, MateSense, Sensed};

fn entity(scene: &Scene, body: usize, name: pncad::prelude::StableName) -> Operand {
    let node = [scene.copies[LEFT], scene.bodies[RIGHT]][body];
    Operand::select(
        pncad::document::BodyRead::plain(Operand::output(node, 0)),
        vec![name],
    )
}

fn plane(scene: &Scene, body: usize, dir: Dir) -> RoleRead<Operand> {
    posed(PoseDef::Plane {
        face: entity(scene, body, scene.face_named(body, dir)),
    })
}

fn stood_off(pose: RoleRead<Operand>, by: f64) -> RoleRead<Operand> {
    posed(PoseDef::Slide {
        along: RoleRead::through(pose.read.clone(), PoseRole::Normal),
        pose,
        by: len(by),
    })
}

fn cut(pose: RoleRead<Operand>, by: RoleRead<Operand>) -> RoleRead<Operand> {
    posed(PoseDef::Cut { pose, by })
}

/// Bit `k` of `bits`.
fn bit(bits: u32, k: u32) -> bool {
    bits >> k & 1 == 1
}

/// A flag or a frame of planes, with flips and offsets wherever `bits` say.
fn shaped(scene: &Scene, bits: u32, three: bool) -> Mate<Formula> {
    let dress = |body: usize, dir: Dir, flip: bool, off: bool, flip_out: bool| {
        let mut side = plane(scene, body, dir);
        if flip {
            side = flipped(side);
        }
        if off {
            side = stood_off(side, 0.003);
        }
        if flip_out {
            side = flipped(side);
        }
        side
    };
    // held: copy DOWN on plate UP; by: X on X; third: FRONT on FRONT.
    let mut on = cut(
        dress(RIGHT, DOWN, bit(bits, 0), false, false),
        dress(RIGHT, X, bit(bits, 1), false, false),
    );
    let mut to = cut(
        dress(LEFT, UP, bit(bits, 2), bit(bits, 3), bit(bits, 4)),
        dress(LEFT, X, bit(bits, 5), bit(bits, 6), bit(bits, 7)),
    );
    if three {
        on = cut(on, dress(RIGHT, FRONT, false, false, false));
        to = cut(to, dress(LEFT, FRONT, bit(bits, 8), bit(bits, 9), false));
    }
    if bit(bits, 10) {
        to = flipped(to);
    }
    if bit(bits, 11) {
        on = flipped(on);
    }
    Mate {
        on,
        to,
        sensed: None,
    }
}

/// Claim 1: every cut of planes that the door takes opens, lists its pairs
/// or one row, and a fresh editor writes the bundle that the document holds.
/// Claim 3: each row removed leaves the copy where it stands.
#[test]
fn r2_cuts_of_many_shapes_open_and_are_kept() {
    let mut rng = test_utils::fuzz::start("r2-cut-shapes");
    let (mut taken, mut refused, mut rows_seen) = (0, 0, std::collections::BTreeMap::new());
    let mut faults = Vec::new();
    for round in 0..60 {
        let three = round % 2 == 1;
        let bits = rng.below(4096) as u32;
        let mut scene = Scene::blocks();
        let mate = shaped(&scene, bits, three);
        let doc = scene.session.committed_doc();
        let tool = scene.editor();
        let op = SessionOp::SetBundle {
            placement: scene.copies[RIGHT],
            base: tool.door().expect("open").base.clone(),
            target: tool.target().expect("open").clone(),
            constraints: pncad::document::Placed::of(doc, vec![mate], Vec::new())
                .bundle()
                .to_vec(),
        };
        let outcome = scene.session.perform(op);
        if outcome.refusal.is_some() {
            refused += 1;
            continue;
        }
        scene.session.pump();
        if scene.session.landed_pair().is_none() {
            refused += 1;
            continue;
        }
        taken += 1;
        let what = format!("bits {bits:#014b} three {three}");
        let before = scene.bundle();
        let tool = scene.editor();
        *rows_seen.entry(tool.rows().len()).or_insert(0) += 1;
        let (doc, ev) = scene.session.landed_pair().expect("landed");
        match tool.proposal(doc, ev, scene.session.tol()) {
            Ok(proposal) => {
                if proposal.bundle != before {
                    faults.push(format!("{what}: a fresh editor writes another bundle"));
                }
            }
            Err(why) => faults.push(format!("{what}: no proposal: {why}")),
        }
        let stood = scene.stands();
        for row in 0..tool.rows().len() {
            // Removed.
            let mut fewer = scene.editor();
            fewer.strike(row, true);
            if !scene.offered(&mut fewer) {
                faults.push(format!(
                    "{what}: row {row} of {} not removed: {:?}",
                    tool.rows().len(),
                    fewer.pending().map(|p| format!("{p:?}"))
                ));
                continue;
            }
            let off = same_place(&scene.stands(), &stood);
            if off > 1e-9 {
                faults.push(format!(
                    "{what}: row {row} of {} removed moved the copy {off:.3e}",
                    tool.rows().len()
                ));
            }
            undo(&mut scene);
            assert_eq!(scene.bundle(), before, "{what}: undone");
        }
    }
    println!("taken {taken}, refused {refused}, rows {rows_seen:?}");
    for fault in &faults {
        println!("FAULT {fault}");
    }
    assert!(faults.is_empty(), "{} faults", faults.len());
}
