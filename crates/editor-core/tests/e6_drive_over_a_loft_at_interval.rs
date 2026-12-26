//! **The E6 drive over a loft at `Interval`, with the box elsewhere.**
//! A loft whose sections read no boxed parameter certifies in one leaf
//! when its sections are polygons, standing at its own frame (every
//! value a point) or placed on a rotated one (the copy's frame a few
//! ulps wide, which the placement moves at the lane scalar). An arc
//! section is a few ulps wide with no box at all, and an arc's weight
//! is no point at `Interval`: its sweep is certified (a full turn, four
//! sub-arcs) and the carrier's door refuses the weight
//! (`SplineError::CarrierWeightNotAPoint`, C6's interim until S4/S5) at
//! every leaf, which a smaller box cannot lift: the loft reads no
//! variable of the box, so the drive refuses the root for it
//! (`work/inlane/an-enclosure-carrier-holds-point-weights-and-knots.md`).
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
        editor_core::ProgramStep::At([len(0.0), len(0.0)]),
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
            loops: vec![section()],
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
        loops: vec![rect(Formula::named(
            VarName::from_static("w"),
            Dimension::Length,
        ))],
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

/// The root refuses for `node`, which reads no variable of the box.
fn assert_refused_at_the_root_for(
    label: &str,
    node: editor_core::RecipeNodeId,
    (receipt, reasons): (Receipt, Vec<RefusalReason>),
) {
    assert_eq!(
        receipt,
        Receipt {
            certified: 0,
            refused: 1,
            splits: 0
        },
        "{label}"
    );
    // The loft fails (`with_no_box_an_arc_section_refuses_and_a_rotated_copy_places`
    // names the failure); the refusal says so and does not call it
    // undecided.
    assert!(
        matches!(
            reasons.as_slice(),
            [RefusalReason::ReadsNoVariable(editor_core::Deciding {
                node: named,
                unsettled: editor_core::drive::Unsettled::Failed {
                    class: editor_core::NodeErrorClass::Skin,
                    ..
                },
            })] if *named == node
        ),
        "{label}: {reasons:?}"
    );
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
fn an_arc_loft_refuses_the_root_under_a_box_elsewhere() {
    let (_, loft) = loft_doc(circle, [1.0, 0.0, 0.0]);
    assert_refused_at_the_root_for("arc", loft, drive_loft(circle, [1.0, 0.0, 0.0]));
}

#[test]
fn a_loft_placed_on_a_rotated_frame_certifies_under_a_box_elsewhere() {
    assert_certified_in_one_leaf("rotated", drive_loft(|| rect(len(1.0)), [0.6, 0.8, 0.0]));
}

/// What each row's loft does, one evaluation at `Interval` with no
/// box: the profile is elaborated at the lane, so the arc section and
/// the rotated placement are a few ulps wide. The arc's weight is no
/// point and refuses by name; the rotated copy places in `T`.
#[test]
fn with_no_box_an_arc_section_refuses_and_a_rotated_copy_places() {
    use editor_core::NodeErrorKind;
    use geom_core::Interval;
    use sweep::SkinError;
    let run = |doc: &editor_core::ProfileDoc| {
        editor_core::test_support::evaluate::<Interval>(
            doc,
            None,
            &editor_core::CancelToken::new(),
            &editor_core::EvalOptions::default(),
            Tol::witness(),
        )
    };
    let (arc, arc_loft) = loft_doc(circle, [1.0, 0.0, 0.0]);
    let (rotated, rotated_loft) = loft_doc(|| rect(len(1.0)), [0.6, 0.8, 0.0]);
    match run(&arc).node_error(arc_loft).map(|e| &e.kind) {
        Some(NodeErrorKind::Skin { error, .. })
            if matches!(
                &**error,
                SkinError::Section {
                    section: 0,
                    source: sweep::ProfileRefusal::Segment(sweep::SegmentError::Structure(e)),
                } if matches!(
                    e.refusal(),
                    geom_core::spline::SplineError::CarrierWeightNotAPoint { .. }
                )
            ) => {}
        other => panic!("the arc's weight is no point at Interval, got {other:?}"),
    }
    let rotated_run = run(&rotated);
    assert!(
        rotated_run.node_error(rotated_loft).is_none(),
        "the rotated copy places in T: {:?}",
        rotated_run.node_error(rotated_loft)
    );
}

/// The v-degree 2 loft through three rectangles `[0, 2] × [0, h]` a unit
/// apart, of heights 1, the variable `t` within `half` of 1.25, and 1.5:
/// the wall over the moving side is a plane at the nominal and bends as
/// `t` leaves it, while the sections' sides stay parallel and in order.
fn drive_a_middle_section(half: f64) -> (Receipt, Vec<RefusalReason>) {
    let mut r = Recorder::new();
    let t = VarName::from_static("t");
    r.push(DocEdit::DeclareVar {
        name: t.clone(),
        def: editor_core::VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: 1.25,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(Distribution::Uniform {
                lo: -half,
                hi: half,
            }),
        }),
    });
    let section = |height: Formula| {
        let to = |x: f64, y: Formula| {
            editor_core::ProgramStep::LineTo(editor_core::ProgramTarget::Point([len(x), y]))
        };
        LoopProgram::Chain(vec![
            editor_core::ProgramStep::At([len(0.0), len(0.0)]),
            to(2.0, len(0.0)),
            to(2.0, height.clone()),
            to(0.0, height),
            editor_core::ProgramStep::LineTo(editor_core::ProgramTarget::Start),
        ])
    };
    let heights = [len(1.0), Formula::named(t, Dimension::Length), len(1.5)];
    let [first, middle, last] = heights.map(|height| {
        r.insert(Node::Profile(ProfileProgram {
            loops: vec![section(height)],
            ids: Vec::new(),
            on: None,
        }))
    });
    let up = |profile: editor_core::RecipeNodeId, by: f64| editor_core::LoftSection {
        id: None,
        profile: profile.into(),
        station: vec![editor_core::StationMove::Slide {
            along: editor_core::Axis3::Z,
            by: len(by),
        }],
    };
    r.insert(Node::Loft {
        first: first.into(),
        then: vec![up(middle, 1.0), up(last, 2.0)],
        matching: editor_core::LoftMatch::InOrder,
        v_degree: Formula::count(2),
        first_id: None,
    });
    let doc = r.doc;
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let verdict = drive(
        &doc,
        &analyzed,
        &DriveConfig {
            max_leaves: 4,
            ..DriveConfig::default()
        },
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("the drive runs");
    let reasons = verdict.refused().iter().map(|l| l.reason.clone()).collect();
    (verdict.receipt(), reasons)
}

/// **A loft with a wall that is no plane, under a box it does not read**:
/// its far section's corner stands aside, so two walls are nets.
#[test]
fn a_twisted_polygon_loft_certifies_under_a_box_elsewhere() {
    let section = std::cell::Cell::new(0);
    let twisted = || {
        section.set(section.get() + 1);
        if section.get() == 1 {
            return rect(len(1.0));
        }
        let to = |x: f64, y: f64| {
            editor_core::ProgramStep::LineTo(editor_core::ProgramTarget::Point([len(x), len(y)]))
        };
        LoopProgram::Chain(vec![
            editor_core::ProgramStep::At([len(0.0), len(0.0)]),
            to(1.0, 0.0),
            to(1.25, 1.125),
            to(0.0, 1.0),
            editor_core::ProgramStep::LineTo(editor_core::ProgramTarget::Start),
        ])
    };
    assert_certified_in_one_leaf("twisted", drive_loft(twisted, [1.0, 0.0, 0.0]));
}

/// **The form a wall takes is on the record.** Over a box that keeps the
/// wall flat the loft certifies in one leaf. Over one that bends it, a
/// leaf past the band builds the net where the nominal built the plane:
/// that is a turned decision, named ([`sweep::LoftRead::WallKind`]), and
/// never a leaf that certifies.
#[test]
fn a_variable_that_bends_a_flat_wall_turns_its_kind() {
    let eps = Tol::witness().eps();
    assert_certified_in_one_leaf("flat", drive_a_middle_section(eps / 16.0));
    let (receipt, reasons) = drive_a_middle_section(0.1);
    assert_eq!(receipt.certified, 0, "{receipt:?}");
    assert!(
        reasons.iter().any(|reason| matches!(
            reason,
            RefusalReason::FlipCrossing { flipped }
                if format!("{flipped:?}").contains("WallKind")
        )),
        "{reasons:?}"
    );
}
