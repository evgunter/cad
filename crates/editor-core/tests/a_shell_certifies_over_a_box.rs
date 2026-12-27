//! **A shell certifies over a box, and one whose cavity crosses for some
//! members does not.** The box scalar asks the shell's cavity whether it is
//! embedded, and `f64` does not (`topo::shell`, `CavityGate`). A cavity that
//! passes leaves nothing on the record, so a leaf's record is its witness's;
//! a cavity that crosses refuses, and the leaf with it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{self, Recorder, len};
use editor_core::analysis::{AnalysisPolicy, BoxAxis, analyzed_box};
use editor_core::drive::{DriveConfig, ParamBoxVerdict, drive};
use editor_core::{
    CapEnd, Dimension, Distribution, DocEdit, Formula, FreeVar, LoopProgram, Node, Operand,
    ProfileProgram, ProgramStep, ProgramTarget, RecipeNodeId, RoleSeg, StableName, UnitSym,
    VarDecl, VarName,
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
    r.insert(Node::shell(Operand::output(body, 0), wall, open));
}

/// The drive over `r`'s box, in at most `max_leaves`.
fn driven(r: &Recorder, max_leaves: usize) -> ParamBoxVerdict {
    let analyzed = analyzed_box(&r.doc, &AnalysisPolicy::default());
    let config = DriveConfig {
        max_leaves,
        ..DriveConfig::default()
    };
    let stop = editor_core::Stop::default();
    drive(&r.doc, &analyzed, &config, &stop, Tol::witness()).expect("the witness builds")
}

fn whole(what: &str, r: &Recorder) {
    let verdict = driven(r, 1);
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
            let top = fixture::fname(block, RoleSeg::Cap(CapEnd::End));
            shelled(&mut r, block, wall, if open { vec![top] } else { vec![] });
            whole(&format!("open {open}, wall moves {wall_moves}"), &r);
        }
    }
}

/// A round bar a metre high whose radius moves by ±1e-7: its cavity's faces
/// meet along circles, and the gate reads them by the certificate and not by
/// distance.
#[test]
fn a_shelled_rod_certifies_whole() {
    let mut r = Recorder::new();
    let radius = moved(&mut r, 0.5, 1e-7);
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
    shelled(&mut r, rod, len(0.05), vec![]);
    whole("the rod", &r);
}

/// A drum of radius 1 holding a ring void out to `x`, shelled to 0.1: the
/// void's cavity reaches `x + 0.1`, and the drum's wall is moved in to 0.9.
fn ringed(at: f64, half: f64) -> Recorder {
    let mut r = Recorder::new();
    let x = moved(&mut r, at, half);
    let p = |x: f64, y: f64| [len(x), len(y)];
    let drum = outline(vec![p(0.0, 0.0), p(1.0, 0.0), p(1.0, 2.0), p(0.0, 2.0)]);
    let void = outline(vec![
        p(0.3, 0.5),
        [x.clone(), len(0.5)],
        [x, len(1.5)],
        p(0.3, 1.5),
    ]);
    let drawn = profile(&mut r, vec![drum, void]);
    let turned = r.insert(fixture::revolve_about(
        drawn,
        (0.0, 0.0),
        fixture::along_y(),
        fixture::ang(core::f64::consts::TAU),
    ));
    shelled(&mut r, turned, len(0.1), vec![]);
    r
}

/// The two cavities cross from `x = 0.8` on. Over a box that stands clear of
/// it the drive certifies one leaf. Over one of ±1e-6 about `0.8 − 5e-7`,
/// whose nominal member is clear, no certified leaf holds a member that
/// crosses. Red where the gate's refusal is dropped with its record.
#[test]
fn a_shell_whose_cavity_crosses_for_some_members_never_certifies_them() {
    whole("clear of the wall", &ringed(0.6, 1e-6));
    let verdict = driven(&ringed(0.8 - 5e-7, 1e-6), 4);
    assert!(!verdict.refused().is_empty(), "{:?}", verdict.receipt());
    for leaf in verdict.certified() {
        for axis in leaf.box_.axes().values() {
            let BoxAxis::Varying { hi, .. } = *axis else {
                panic!("the one variable moves: {axis:?}")
            };
            assert!(hi < 5e-7, "a leaf up to {hi:e} holds members that cross");
        }
    }
}
