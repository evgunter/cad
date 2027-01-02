//! **A shell certifies over a box.** The box scalar asks the shell's cavity
//! whether it is embedded, and `f64` does not (`topo::shell`, `CavityGate`).
//! A cavity that passes leaves nothing on the record, so a leaf's record is
//! its witness's.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{self, Recorder, len};
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::{
    CapEnd, Dimension, Distribution, DocEdit, Formula, FreeVar, LoopProgram, Node, Operand,
    ProfileProgram, ProgramStep, ProgramTarget, RecipeNodeId, StableName, UnitSym, VarDecl,
    VarName,
};
use geom_core::Tol;

/// `at` with the box's variable added, uniform over ±`half`, declared here.
fn moved(r: &mut Recorder, at: f64, half: f64) -> Formula {
    let name = VarName::from_static("s");
    r.push(DocEdit::DeclareVar {
        name: name.clone(),
        def: VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: at,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(Distribution::Uniform {
                lo: -half,
                hi: half,
            }),
        }),
    });
    Formula::named(name, Dimension::Length)
}

/// The closed outline through `corners`.
fn outline(corners: Vec<[Formula; 2]>) -> LoopProgram<Formula> {
    let mut corners = corners.into_iter();
    let mut steps = vec![ProgramStep::Start(corners.next().expect("a corner"))];
    steps.extend(corners.map(|c| ProgramStep::LineTo(ProgramTarget::Point(c))));
    steps.push(ProgramStep::LineTo(ProgramTarget::Start));
    LoopProgram::Chain(steps)
}

fn profile(r: &mut Recorder, loops: Vec<LoopProgram<Formula>>) -> RecipeNodeId {
    r.insert(Node::Profile(ProfileProgram {
        loops: loops.into_iter().map(Into::into).collect(),
        ids: Vec::new(),
        on: None,
    }))
}

fn shelled(r: &mut Recorder, body: RecipeNodeId, wall: Formula, open: Vec<StableName>) {
    r.insert(Node::shell(
        Operand::output(body, 0),
        wall,
        crate::fixture::flat(open),
    ));
}

/// One leaf holds `r`'s whole box.
fn whole(what: &str, r: &Recorder) {
    let analyzed = analyzed_box(&r.doc, &AnalysisPolicy::default());
    let config = DriveConfig {
        max_leaves: 1,
        ..DriveConfig::default()
    };
    let stop = editor_core::Stop::default();
    let verdict =
        drive(&r.doc, &analyzed, &config, &stop, Tol::witness()).expect("the witness builds");
    let (receipt, refused) = (verdict.receipt(), verdict.refused().first());
    assert_eq!(
        (receipt.certified, receipt.refused),
        (1, 0),
        "{what}: {receipt:?} {:?}",
        refused.map(|leaf| &leaf.reason)
    );
}

/// A block a metre each way, whose width or whose wall's thickness is uniform
/// over ±1e-3, sealed and open at the top: one leaf holds the whole box. Red
/// where the gate's readings stay on the record: every leaf parts from its
/// witness.
#[test]
fn a_shelled_block_certifies_whole() {
    for open in [false, true] {
        for wall_moves in [false, true] {
            let mut r = Recorder::new();
            let s = moved(&mut r, if wall_moves { 0.05 } else { 1.0 }, 1e-3);
            let (width, wall) = if wall_moves {
                (len(1.0), s)
            } else {
                (s, len(0.05))
            };
            let corners = vec![
                [len(0.0), len(0.0)],
                [width.clone(), len(0.0)],
                [width, len(1.0)],
                [len(0.0), len(1.0)],
            ];
            let drawn = profile(&mut r, vec![outline(corners)]);
            let block = r.insert(Node::Extrude {
                profile: drawn.into(),
                distance: len(1.0),
                slide: editor_core::straight(),
            });
            let top = fixture::fname(
                block,
                editor_core::test_support::cap_role(
                    &r.doc,
                    block,
                    CapEnd::End,
                    geom_core::Tol::witness(),
                ),
            );
            shelled(&mut r, block, wall, if open { vec![top] } else { vec![] });
            whole(&format!("open {open}, wall moves {wall_moves}"), &r);
        }
    }
}

/// A round bar a metre high whose radius or whose wall moves, by ±1e-6 at the
/// default ε and as its root: the offset reads where a rim ends to the second
/// order of the box. Its cavity's faces meet along circles, and the gate reads
/// them by the certificate and not by distance. The wall moves the cavity's
/// ends, so there the rims' places are as wide as the box. Red where a rim's
/// place is measured: the gate reads 65,536 pairs, in gigabytes.
#[test]
fn a_shelled_rod_certifies_whole() {
    let half = (Tol::witness().eps() * 1e-3).sqrt();
    for wall_moves in [false, true] {
        let mut r = Recorder::new();
        let s = moved(&mut r, if wall_moves { 0.05 } else { 0.5 }, half);
        let (radius, wall) = if wall_moves {
            (len(0.5), s)
        } else {
            (s, len(0.05))
        };
        let zero = Formula::zero(Dimension::Length);
        let circle = LoopProgram::Circle {
            centre: [zero.clone(), zero],
            radius,
        };
        let drawn = profile(&mut r, vec![circle]);
        let rod = r.insert(Node::Extrude {
            profile: drawn.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        });
        shelled(&mut r, rod, wall, vec![]);
        whole(&format!("the rod, wall moves {wall_moves}"), &r);
    }
}
