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

/// The loft of `v_degree` through `sections`, a unit apart, each read off
/// a variable within `half` of `value`, driven at `max_leaves`.
fn drive_over(
    (value, half): (f64, f64),
    sections: &[&dyn Fn(Formula) -> LoopProgram<Formula>],
    v_degree: i64,
    max_leaves: usize,
) -> editor_core::drive::ParamBoxVerdict {
    let mut r = Recorder::new();
    let t = VarName::from_static("t");
    r.push(DocEdit::DeclareVar {
        name: t.clone(),
        def: editor_core::VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(Distribution::Uniform {
                lo: -half,
                hi: half,
            }),
        }),
    });
    let profiles: Vec<_> = sections
        .iter()
        .map(|section| {
            let section = section(Formula::named(t.clone(), Dimension::Length));
            r.insert(Node::Profile(ProfileProgram {
                loops: vec![section.into()],
                ids: Vec::new(),
                on: None,
            }))
        })
        .collect();
    let up = |(i, &profile): (usize, &editor_core::RecipeNodeId)| editor_core::LoftSection {
        id: None,
        profile: profile.into(),
        station: vec![editor_core::StationMove::Slide {
            along: editor_core::Axis3::Z,
            by: len(if i == 1 { 1.0 } else { 2.0 }),
        }],
    };
    r.insert(Node::Loft {
        first: profiles[0].into(),
        then: profiles.iter().enumerate().skip(1).map(up).collect(),
        matching: editor_core::LoftMatch::InOrder,
        v_degree: Formula::count(v_degree),
        first_id: None,
    });
    let doc = r.doc;
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    drive(
        &doc,
        &analyzed,
        &DriveConfig {
            max_leaves,
            ..DriveConfig::default()
        },
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("the drive runs")
}

/// The square `[0, 1]²` with its far corner at `(c, c)`.
fn square_to(c: Formula) -> LoopProgram<Formula> {
    quad_to(len(1.0), c)
}

/// The square `[0, c]²`.
fn square_of(c: Formula) -> LoopProgram<Formula> {
    quad_to(c.clone(), c)
}

/// The quadrilateral from the origin along each axis to `side`, its far
/// corner at `(c, c)`.
fn quad_to(side: Formula, c: Formula) -> LoopProgram<Formula> {
    let to = |x: Formula, y: Formula| {
        editor_core::ProgramStep::LineTo(editor_core::ProgramTarget::Point([x, y]))
    };
    LoopProgram::Chain(vec![
        editor_core::ProgramStep::Start([len(0.0), len(0.0)]),
        to(side.clone(), len(0.0)),
        to(c.clone(), c),
        to(len(0.0), side),
        editor_core::ProgramStep::LineTo(editor_core::ProgramTarget::Start),
    ])
}

/// **No leaf certifies over lofts that are built otherwise.** The unit
/// square is lofted to itself with one corner at `(c, c)`: at `c = 1` two
/// more walls are flat, and stored as planes, than at any other. A box
/// about 1.0001 that holds 1 leaves open what those walls are, there and
/// nowhere else, so the leaf that holds 1 refuses, as it does with a third
/// section and smooth walls. A box of no such loft certifies whole, and so
/// does one whose every member is planes. *Red where* a wall whose flatness a narrower box
/// may decide takes the net: the first box then certifies in one leaf.
#[test]
fn no_leaf_certifies_over_walls_of_two_kinds() {
    let square = |_: Formula| square_to(len(1.0));
    let drive = |value, half| drive_over((value, half), &[&square, &square_to], 1, 16);
    let holds_one = |box_: &editor_core::analysis::ParamBox| {
        let axis = box_.axes().values().next().expect("the box has an axis");
        // Offsets from the nominal.
        let (lo, hi) = axis.span();
        1.0001 + lo <= 1.0 && 1.0 <= 1.0001 + hi
    };
    let smooth = drive_over((1.0001, 1e-3), &[&square, &square_to, &square], 2, 4);
    for (what, mixed) in [("ruled", drive(1.0001, 1e-3)), ("smooth", smooth)] {
        let certified = mixed.certified();
        assert!(
            !certified.iter().any(|leaf| holds_one(&leaf.box_)),
            "{what}"
        );
        assert!(
            mixed.refused().iter().any(|leaf| holds_one(&leaf.box_)),
            "{what}"
        );
    }
    let planes = drive_over((1.0001, 1e-3), &[&square, &square_of], 1, 16);
    for (what, one_kind) in [("bent", drive(1.25, 1e-3)), ("planes", planes)] {
        let reasons = one_kind
            .refused()
            .iter()
            .map(|l| l.reason.clone())
            .collect();
        assert_certified_in_one_leaf(what, (one_kind.receipt(), reasons));
    }
}

/// The v-degree 2 loft through three rectangles `[0, 2] × [0, h]` a unit
/// apart, of heights 1, the variable `t` within `half` of 1.25, and 1.5:
/// the wall over the moving side is a plane at the nominal and bends as
/// `t` leaves it, while the sections' sides stay parallel and in order.
fn drive_a_middle_section(half: f64) -> (Receipt, Vec<RefusalReason>) {
    let section = |height: Formula| {
        let to = |x: f64, y: Formula| {
            editor_core::ProgramStep::LineTo(editor_core::ProgramTarget::Point([len(x), y]))
        };
        LoopProgram::Chain(vec![
            editor_core::ProgramStep::Start([len(0.0), len(0.0)]),
            to(2.0, len(0.0)),
            to(2.0, height.clone()),
            to(0.0, height),
            editor_core::ProgramStep::LineTo(editor_core::ProgramTarget::Start),
        ])
    };
    let (low, high) = (
        |_: Formula| section(len(1.0)),
        |_: Formula| section(len(1.5)),
    );
    let verdict = drive_over((1.25, half), &[&low, &section, &high], 2, 4);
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
            editor_core::ProgramStep::Start([len(0.0), len(0.0)]),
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
