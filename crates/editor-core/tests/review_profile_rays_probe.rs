//! **NEVER-MERGE** review probe (PR 9850): `profile`'s own loop walk
//! (`profile::validate::point_in_loop`) is a ladder over rays outside
//! the reader door.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{insert, len, step};
use crate::m10_3_driver_interval::uniform;
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, ParamBoxVerdict, drive};
use editor_core::{
    Dimension, DocEdit, Formula, FreeVar, LoopProgram, Node, ProfileDoc, ProfileProgram, UnitSym,
    VarName,
};
use geom_core::Tol;

/// A plate with a triangular hole whose first corner slides by `at`; the
/// plate's corner stands `off` from the line of the first ray cast from
/// that corner of the hole.
fn plate(off: f64, half: f64) -> ParamBoxVerdict {
    let doc = ProfileDoc::empty_derived("review-profile-rays", Tol::witness());
    let (doc, _) = step(
        doc,
        DocEdit::DeclareVar {
            name: VarName::from_static("at"),
            def: editor_core::VarDecl::Free(FreeVar::Continuous {
                dim: Dimension::Length,
                value: 0.0,
                display_unit: UnitSym::canonical_for(Dimension::Length),
                distribution: Some(uniform(half)),
            }),
        },
    );
    let at = || Formula::named(VarName::from_static("at"), Dimension::Length);
    let (c, s) = (0.877_582_561_890_372_8, 0.479_425_538_604_203);
    let corner = (2.0 * c - off * s, 2.0 * s + off * c);
    let (doc, p) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::polygon_expr([
                    [len(-1.0), len(-1.0)],
                    [len(2.5), len(-1.0)],
                    [len(corner.0), len(corner.1)],
                    [len(-1.0), len(2.0)],
                ]),
                LoopProgram::polygon_expr([
                    [len(0.0), at()],
                    [len(0.3), len(0.0)],
                    [len(0.3), len(0.2)],
                ]),
            ],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, _) = insert(
        doc,
        Node::Extrude {
            profile: p.into(),
            distance: len(1.0),
        },
    );
    drive(
        &doc,
        &analyzed_box(&doc, &AnalysisPolicy::default()),
        &DriveConfig {
            max_leaves: 8,
            ..DriveConfig::default()
        },
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("the witness builds")
}

/// The same plate over the same box: whole where the first ray is clear
/// of the plate's corner, split where the box alone sets that ray aside.
#[test]
fn a_profile_ray_set_aside_over_a_box_costs_its_leaf() {
    let clear = plate(0.1, 1e-4);
    let aside = plate(3e-5, 1e-4);
    println!(
        "RV clear {:?}\nRV aside {:?}",
        clear.receipt(),
        aside.receipt()
    );
    println!("RV aside {}", aside.serialize());
    assert_eq!((clear.receipt().certified, clear.receipt().splits), (1, 0));
    assert!(
        aside.receipt().splits > 0,
        "certifies whole: the walk left nothing"
    );
}
