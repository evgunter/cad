//! **The E6 drive over a loft at `Interval`, with the box elsewhere.**
//! A loft whose sections read no boxed parameter certifies in one leaf
//! when its sections are polygons, standing at its own frame (every
//! value a point) or placed on a rotated one (the copy's frame a few
//! ulps wide, which the placement moves at the lane scalar), and when they
//! are arcs, whose weights are a few ulps wide with no box at all.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture;
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, Receipt, RefusalReason, drive};
use editor_core::{
    Dimension, Distribution, DocEdit, Formula, FreeVar, LoopProgram, Node, ProfileProgram, UnitSym,
    VarName,
};
use fixture::{Recorder, len};
use geom_core::Tol;

fn circle() -> LoopProgram<Formula> {
    LoopProgram::Circle {
        centre: [len(0.0), len(0.0)],
        radius: len(1.0),
    }
}

/// The rectangle `[0, width] × [0, 1]`.
fn rect(width: Formula) -> LoopProgram<Formula> {
    let at = |x: Formula, y: f64| {
        editor_core::ProgramStep::LineTo(editor_core::ProgramTarget::Point([x, len(y)]))
    };
    LoopProgram::Chain(vec![
        editor_core::ProgramStep::Start([len(0.0), len(0.0)]),
        at(width.clone(), 0.0),
        at(width, 1.0),
        at(len(0.0), 1.0),
        editor_core::ProgramStep::LineTo(editor_core::ProgramTarget::Start),
    ])
}

/// A toleranced `w` read only by a profile of its own, and a loft of
/// `section` over two sections one unit apart up its own z — placed in
/// the world on the frame whose in-plane axis is `u` where `u` is not
/// the world's x. The drive's box is `w`'s, and it reaches no loft
/// section. Returns the document and the loft, or its placement.
fn loft_doc(
    section: impl Fn() -> LoopProgram<Formula>,
    u: [f64; 3],
) -> (editor_core::ProfileDoc, editor_core::RecipeNodeId) {
    let half = Tol::witness().eps() / 16.0;
    let mut r = Recorder::new();
    r.push(DocEdit::DeclareVar {
        name: VarName::from_static("w"),
        def: editor_core::VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: 2.0,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(Distribution::Uniform {
                lo: -half,
                hi: half,
            }),
        }),
    });
    let v = [-u[1], u[0], 0.0];
    let mut sections = Vec::new();
    for _ in 0..2 {
        sections.push(r.insert(Node::Profile(ProfileProgram {
            loops: vec![section().into()],
            ids: Vec::new(),
            on: None,
        })));
    }
    let loft = r.insert(Node::Loft {
        first: sections[0].into(),
        then: vec![editor_core::LoftSection {
            id: None,
            profile: sections[1].into(),
            station: vec![editor_core::StationMove::Slide {
                along: editor_core::Axis3::Z,
                by: len(1.0),
            }],
        }],
        matching: editor_core::LoftMatch::InOrder,
        v_degree: Formula::count(1),
        first_id: None,
    });
    let loft = if u == [1.0, 0.0, 0.0] {
        loft
    } else {
        r.in_world(loft, &fixture::axes_at([0.0; 3], u, v))
    };
    r.insert(Node::Profile(ProfileProgram {
        loops: vec![rect(Formula::named(VarName::from_static("w"), Dimension::Length)).into()],
        ids: Vec::new(),
        on: None,
    }));
    (r.doc, loft)
}

/// [`loft_doc`] driven at 256 leaves.
fn drive_loft(
    section: impl Fn() -> LoopProgram<Formula>,
    u: [f64; 3],
) -> (Receipt, Vec<RefusalReason>) {
    let (doc, _) = loft_doc(section, u);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let verdict = drive(
        &doc,
        &analyzed,
        &DriveConfig {
            max_leaves: 256,
            ..DriveConfig::default()
        },
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("the drive runs");
    let reasons = verdict.refused().iter().map(|l| l.reason.clone()).collect();
    (verdict.receipt(), reasons)
}

/// One leaf certifies, nothing splits.
fn assert_certified_in_one_leaf(label: &str, (receipt, reasons): (Receipt, Vec<RefusalReason>)) {
    assert_eq!(
        receipt,
        Receipt {
            certified: 1,
            refused: 0,
            splits: 0
        },
        "{label}: {:?}",
        reasons.first()
    );
}

#[test]
fn a_point_polygon_loft_certifies_under_a_box_elsewhere() {
    assert_certified_in_one_leaf("point", drive_loft(|| rect(len(1.0)), [1.0, 0.0, 0.0]));
}

#[test]
fn an_arc_loft_certifies_under_a_box_elsewhere() {
    assert_certified_in_one_leaf("arc", drive_loft(circle, [1.0, 0.0, 0.0]));
}

/// **A loft whose arc is the box's certifies over it**: each section is a
/// segment on a chord of 8, its arc through the point `w` over the
/// chord's middle, so the arc's sweep, and the wall's weights with it, are
/// intervals of the box's width and not of rounding's.
#[test]
fn a_loft_of_arcs_over_their_own_box_certifies() {
    let segment = || {
        let w = Formula::named(VarName::from_static("w"), Dimension::Length);
        LoopProgram::Chain(vec![
            editor_core::ProgramStep::Start([len(0.0), len(0.0)]),
            editor_core::ProgramStep::LineTo(editor_core::ProgramTarget::Point([
                len(8.0),
                len(0.0),
            ])),
            editor_core::ProgramStep::ArcTo(editor_core::ProgramArcData::Via {
                q: [len(4.0), w],
                target: editor_core::ProgramTarget::Start,
            }),
        ])
    };
    assert_certified_in_one_leaf("own box", drive_loft(segment, [1.0, 0.0, 0.0]));
}

#[test]
fn a_loft_placed_on_a_rotated_frame_certifies_under_a_box_elsewhere() {
    assert_certified_in_one_leaf("rotated", drive_loft(|| rect(len(1.0)), [0.6, 0.8, 0.0]));
}

/// What each row's loft does, one evaluation at `Interval` with no
/// box: the profile is elaborated at the lane, so the arc section's
/// weights and the rotated placement are a few ulps wide, and both build.
#[test]
fn with_no_box_an_arc_section_and_a_rotated_copy_build() {
    use geom_core::Interval;
    for (label, (doc, loft)) in [
        ("arc", loft_doc(circle, [1.0, 0.0, 0.0])),
        ("rotated", loft_doc(|| rect(len(1.0)), [0.6, 0.8, 0.0])),
    ] {
        let run = editor_core::test_support::evaluate::<Interval>(
            &doc,
            None,
            &editor_core::CancelToken::new(),
            &editor_core::EvalOptions::default(),
            Tol::witness(),
        );
        assert!(
            run.node_error(loft).is_none(),
            "{label}: {:?}",
            run.node_error(loft)
        );
    }
}

/// **A loft whose corner edges turn beside a block certifies over its own
/// box**: a square, corner-on, through three sections, the middle one's half
/// diagonal the box's, united with a block 5 cm clear of the corner the edge
/// turns at. The edge is read against the block's near face, and where it turns
/// is no question the answer rests on.
#[test]
fn a_loft_that_turns_clear_of_a_block_certifies_over_its_own_box() {
    let half = Tol::witness().eps() / 16.0;
    let mut r = Recorder::new();
    r.push(DocEdit::DeclareVar {
        name: VarName::from_static("w"),
        def: editor_core::VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: 1.4,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(Distribution::Uniform {
                lo: -half,
                hi: half,
            }),
        }),
    });
    let w = Formula::named(VarName::from_static("w"), Dimension::Length);
    let square = |d: Formula| {
        let at = |x: Formula, y: Formula| {
            editor_core::ProgramStep::LineTo(editor_core::ProgramTarget::Point([x, y]))
        };
        LoopProgram::Chain(vec![
            editor_core::ProgramStep::Start([d.clone(), len(0.0)]),
            at(len(0.0), d.clone()),
            at(Formula::neg(d.clone()).unwrap(), len(0.0)),
            at(len(0.0), Formula::neg(d).unwrap()),
            editor_core::ProgramStep::LineTo(editor_core::ProgramTarget::Start),
        ])
    };
    let mut section = |d: Formula| {
        r.insert(Node::Profile(ProfileProgram {
            loops: vec![square(d).into()],
            ids: Vec::new(),
            on: None,
        }))
    };
    let sections = [section(len(1.0)), section(w), section(len(1.0))];
    let up = |profile: editor_core::RecipeNodeId| editor_core::LoftSection {
        id: None,
        profile: profile.into(),
        station: vec![editor_core::StationMove::Slide {
            along: editor_core::Axis3::Z,
            by: len(1.0),
        }],
    };
    let loft = r.insert(Node::Loft {
        first: sections[0].into(),
        then: vec![up(sections[1]), up(sections[2])],
        matching: editor_core::LoftMatch::InOrder,
        v_degree: Formula::count(2),
        first_id: None,
    });
    // The corner edge turns at x = 1.2.
    let near = r.profile(
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![fixture::square(1.75, 0.0, 0.5)],
    );
    let block = r.insert(Node::Extrude {
        profile: near.into(),
        distance: len(2.0),
        slide: editor_core::straight(),
    });
    let block = r.against(
        loft,
        block,
        &fixture::axes_at([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
    );
    r.insert(Node::Union {
        members: editor_core::Bodies::spelled(vec![loft.into(), block.into()]),
    });
    let verdict = drive(
        &r.doc,
        &analyzed_box(&r.doc, &AnalysisPolicy::default()),
        &DriveConfig {
            max_leaves: 256,
            ..DriveConfig::default()
        },
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("the drive runs");
    let reasons = verdict.refused().iter().map(|l| l.reason.clone()).collect();
    assert_certified_in_one_leaf("beside a block", (verdict.receipt(), reasons));
}
