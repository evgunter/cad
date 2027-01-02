//! **A flat side across a curved wall is no caution, whichever verb and
//! whichever body comes first** (review A of PR 10277): the half disc and
//! a filleted outline, each cut, joined and met by a box across the curve.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::blocks::{block, block_on, failure, run};
use crate::fixture::{against, band, insert, len, len2, scl};
use editor_core::{
    Advisory, ChecksConfig, Formula, Frame, LoopProgram, Node, Operand, ProfileDoc, ProfileProgram,
    ProgramArcData, ProgramStep, ProgramTarget, RecipeNodeId, Severity,
};
use geom_core::Tol;

fn arc_to(p: [f64; 2], b: f64) -> ProgramStep<Formula> {
    ProgramStep::ArcTo(ProgramArcData::Bulge {
        target: ProgramTarget::Point(len2(p).into()),
        b: scl(b),
    })
}

/// The half disc of radius 5 on `x ≥ 0`.
fn half_disc() -> Vec<ProgramStep<Formula>> {
    vec![
        ProgramStep::Start(len2([0.0, -5.0]).into()),
        arc_to([0.0, 5.0], 1.0),
        ProgramStep::LineTo(ProgramTarget::Start),
    ]
}

/// The 10 × 10 square about the origin, its corner at `(5, −5)`
/// filleted by 3.
fn filleted() -> Vec<ProgramStep<Formula>> {
    let toward = |dx, dy| ProgramStep::Toward {
        dx: scl(dx),
        dy: scl(dy),
    };
    vec![
        ProgramStep::Start(len2([-5.0, -5.0]).into()),
        toward(1.0, 0.0),
        ProgramStep::Fillet(len(3.0)),
        toward(0.0, 1.0),
        ProgramStep::FarEndTo(len2([5.0, 5.0]).into()),
        ProgramStep::LineTo(ProgramTarget::Point(len2([-5.0, 5.0]).into())),
        ProgramStep::LineTo(ProgramTarget::Start),
    ]
}

fn part(outline: Vec<ProgramStep<Formula>>) -> (ProfileDoc, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("crossing_review_a", Tol::witness());
    let (doc, p) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::Chain(outline).into()],
            ids: Vec::new(),
            on: None,
        }),
    );
    insert(
        doc,
        Node::Extrude {
            profile: p.into(),
            distance: len(4.0),
            slide: editor_core::straight(),
        },
    )
}

/// The tools: a side upright across the round, past both caps or flush
/// with neither; a slot into the wall; a tilted slab through a cap; a box
/// turned so that a corner edge stands inside.
fn tool(doc: ProfileDoc, on: RecipeNodeId, which: usize) -> (ProfileDoc, RecipeNodeId) {
    let turned = |doc, size: [(f64, f64); 2], h, axis, angle: f64, to| {
        let (doc, b) = block(doc, size[0], size[1], h);
        let at = Frame::rotate_then_translate(axis, angle, to, band()).unwrap();
        against(doc, on, Operand::output(b, 0), &at)
    };
    match which {
        0 => block_on(doc, on, (3.5, 10.0), (-10.0, 10.0), -1.0, 6.0),
        1 => block_on(doc, on, (1.0, 10.0), (-3.0, 3.5), 1.0, 2.0),
        2 => block_on(doc, on, (2.5, 10.0), (3.0, 10.0), 1.0, 6.0),
        3 => turned(
            doc,
            [(-20.0, 20.0), (-20.0, 20.0)],
            20.0,
            [0.0, 1.0, 0.0],
            0.3,
            [3.2, 0.0, 4.0],
        ),
        _ => turned(
            doc,
            [(0.0, 9.0), (0.0, 9.0)],
            6.0,
            [0.0, 0.0, 1.0],
            -0.6,
            [3.1, 0.7, -1.0],
        ),
    }
}

fn verb(
    doc: ProfileDoc,
    which: usize,
    a: RecipeNodeId,
    b: RecipeNodeId,
) -> (ProfileDoc, RecipeNodeId) {
    let members = || editor_core::Bodies::spelled(vec![a.into(), b.into()]);
    insert(
        doc,
        match which {
            0 => Node::Subtract {
                from: a.into(),
                tool: b.into(),
            },
            1 => Node::Subtract {
                from: b.into(),
                tool: a.into(),
            },
            2 => Node::Union { members: members() },
            _ => Node::Intersect { members: members() },
        },
    )
}

/// Every scene's rows and what the checks say of them, which is nothing.
/// The two tools at the filleted outline's other corners (2 and 4) miss
/// its round, and hold on `main` too. Red where a crossing's vertex is
/// decided against the face that minted it: 32 of the 40 scenes.
#[test]
fn a_flat_side_across_a_curved_wall_is_no_caution_under_any_verb() {
    let cfg = ChecksConfig {
        connectedness: Advisory::Off,
        at_rest: Severity::Off,
        unproven_coincidence: Advisory::Warn,
        unused: Advisory::Off,
    };
    let mut bad = Vec::new();
    for (name, outline) in [
        ("half disc", half_disc as fn() -> _),
        ("filleted", filleted),
    ] {
        for t in 0..5 {
            for v in 0..4 {
                let (doc, a) = part(outline());
                let (doc, b) = tool(doc, a, t);
                let (doc, node) = verb(doc, v, a, b);
                let ev = run(&doc);
                let at = format!("{name}, tool {t}, verb {v}");
                assert!(
                    failure(&ev, node).is_none(),
                    "{at}: {:?}",
                    failure(&ev, node)
                );
                let rows = ev.value(node).expect("built").coincidences.len();
                let stop = editor_core::Stop::default();
                let said = editor_core::run_checks(&doc, &ev, &cfg, &stop, Tol::witness())
                    .expect("the checks run")
                    .findings
                    .len();
                if rows != 0 || said != 0 {
                    bad.push(format!("{at}: {rows} rows, {said} cautions"));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{}:\n{}", bad.len(), bad.join("\n"));
}
