//! **A ball sunk in a block's top certifies over a box on its height**, one
//! leaf of ±1 µm, subtracted, intersected and united.
//!
//! The section is a circle, and the ball's seam and the block's planes cut it
//! at `φ ± 2·asin √ρ`, `φ` the angle of a direction. The point there is on its
//! plane, and the chord between two readings of it is zero, only through the
//! sine and cosine of an arcsine and of a direction's angle in closed form
//! (`geom_core::sym`'s rule D). With the rule off the leaf is refused.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, SymbolicDials, drive};
use editor_core::{
    Bodies, BodyRead, Coord, Dimension, Distribution, DocEdit, Formula, FreeVar, LoopEntry,
    LoopProgram, Node, Operand, Placed, ProfileDoc, ProfileProgram, ProgramArcData, ProgramStep,
    ProgramTarget, Stop, TargetAxis, UnitSym, VarDecl, VarName,
};
use geom_core::{SymRules, Tol};

use crate::corpus::{PlacePart, placed_in, revolved};
use crate::fixture::{Recorder, len, len2, scl};

/// What is done with the block and the ball.
#[derive(Clone, Copy, Debug)]
enum Op {
    Subtract,
    Intersect,
    Union,
}

/// The block `[0, 2]² × [0, 1]` and a ball of radius 0.5 about `(1, 0.9, p)`,
/// its poles along `z`, `p` 1.2 and within `within` of it.
fn sunk(op: Op, within: f64) -> ProfileDoc {
    let mut r = Recorder::new();
    let height = VarName::from_static("p");
    r.push(DocEdit::DeclareVar {
        name: height.clone(),
        def: VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: 1.2,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(Distribution::Uniform {
                lo: -within,
                hi: within,
            }),
        }),
    });
    let profile = r.insert(Node::Profile(ProfileProgram {
        loops: vec![LoopEntry::Drawn(
            LoopProgram::polygon([(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)]).unwrap(),
        )],
        ids: Vec::new(),
        on: None,
    }));
    let block: Operand = r
        .insert(Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        })
        .into();
    let ball = revolved(
        &mut r,
        vec![
            ProgramStep::Start(len2([0.0, -0.5]).into()),
            ProgramStep::ArcTo(ProgramArcData::Bulge {
                target: ProgramTarget::Point(len2([0.0, 0.5]).into()),
                b: scl(1.0),
            }),
            ProgramStep::LineTo(ProgramTarget::Start),
        ],
    )
    .body();
    let at = Placed {
        mates: Vec::new(),
        values: [
            (Coord::slide(TargetAxis::X), len(1.0)),
            (Coord::slide(TargetAxis::Y), len(0.9)),
            (
                Coord::slide(TargetAxis::Z),
                Formula::named(height, Dimension::Length),
            ),
            (
                Coord::Spin(Some(TargetAxis::X)),
                Formula::turn_over(4).unwrap(),
            ),
            (
                Coord::Spin(Some(TargetAxis::Y)),
                Formula::zero(Dimension::Angle),
            ),
            (
                Coord::Spin(Some(TargetAxis::Z)),
                Formula::zero(Dimension::Angle),
            ),
        ]
        .into_iter()
        .collect(),
    };
    let ball = placed_in(&mut r, &block, ball, at);
    let both = || Bodies::spelled(vec![BodyRead::plain(block.clone()), ball.into()]);
    let whole = match op {
        Op::Subtract => r.insert(Node::Subtract {
            from: BodyRead::plain(block.clone()),
            tool: ball.into(),
        }),
        Op::Intersect => r.insert(Node::Intersect { members: both() }),
        Op::Union => r.insert(Node::Union { members: both() }),
    };
    r.place_part(whole);
    r.doc
}

/// How many leaves certify, of a drive allowed one.
fn certified(op: Op, rules: SymRules) -> usize {
    let doc = sunk(op, 1e-6);
    let config = DriveConfig {
        max_leaves: 1,
        max_depth: 0,
        symbolic: SymbolicDials {
            rules,
            ..SymbolicDials::default()
        },
        ..DriveConfig::default()
    };
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let driven = drive(&doc, &analyzed, &config, &Stop::default(), Tol::witness());
    driven.expect("the document drives").receipt().certified
}

// The rows below are pinned red where they fail since BOXFINISH PR 11896 added
// them (`work/boxfinish/a-ball-sunk-in-a-block-certifies-at-neither-end-of-the-eps-rows-as-its-rows-say.md`): at the least ε no leaf certifies, and at 1e-6 the leaf
// certifies with the rule off too.

#[test]
fn a_block_less_a_ball_sunk_in_its_top_certifies_over_the_balls_height() {
    test_utils::pinned_red::row(
        Tol::witness().eps(),
        &[test_utils::least_eps()],
        "the sunk ball's cut",
        &["left: 0\n right: 1"],
        || {
            let shipped = SymbolicDials::default().rules;
            assert_eq!(certified(Op::Subtract, shipped), 1);
        },
    );
}

#[test]
fn a_block_and_a_ball_sunk_in_its_top_meet_and_unite_over_the_balls_height() {
    test_utils::pinned_red::row(
        Tol::witness().eps(),
        &[test_utils::least_eps()],
        "the sunk ball's meet",
        &["their common part", "left: 0\n right: 1"],
        || {
            let shipped = SymbolicDials::default().rules;
            assert_eq!(certified(Op::Intersect, shipped), 1, "their common part");
            assert_eq!(certified(Op::Union, shipped), 1, "the two together");
        },
    );
}

/// Without rule D's folds of an arcsine and of a direction the leaf is refused, so what certifies it
/// above is the rule.
#[test]
fn a_block_less_a_sunk_ball_is_refused_with_the_closed_forms_off() {
    test_utils::pinned_red::row(
        Tol::witness().eps(),
        &[1e-6],
        "the sunk ball's cut with the rule off",
        &["left: 1\n right: 0"],
        || {
            let without = SymRules {
                root_angles: false,
                ..SymbolicDials::default().rules
            };
            assert_eq!(certified(Op::Subtract, without), 0);
        },
    );
}
