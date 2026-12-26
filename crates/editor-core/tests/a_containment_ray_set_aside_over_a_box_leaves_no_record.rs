//! **A containment ray that a box sets aside leaves nothing on the
//! record** (ERROR-DESIGN E6, the reader door): `profile`'s point-in-loop
//! tries its rays in turn, and the leaf holds the side alone, as its
//! witness does. A plate with a triangular hole whose first corner, the
//! one the rays are cast from, slides over the box.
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

/// The plate driven over the hole's corner sliding `± half`, a corner of
/// the plate standing `off` from the line of the first ray.
fn plate(off: f64, half: f64) -> ParamBoxVerdict {
    let doc = ProfileDoc::empty_derived("a-containment-ray-set-aside", Tol::witness());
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
    // The first ray's direction (`profile::validate`'s schedule).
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
                ])
                .into(),
                LoopProgram::polygon_expr([
                    [len(0.0), at()],
                    [len(0.3), len(0.0)],
                    [len(0.3), len(0.2)],
                ])
                .into(),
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
            slide: editor_core::straight(),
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

/// The box certifies whole wherever the plate's corner stands: 0.1 clear
/// of the first ray's line, or so near it that the box cannot side it and
/// the witness can. Red with a set-aside ray's steps on the node (4
/// leaves for the second).
#[test]
fn a_box_that_sets_a_ray_aside_certifies_whole() {
    let half = 1e-4;
    for off in [0.1, 3e-5] {
        let receipt = plate(off, half).receipt();
        assert_eq!((receipt.certified, receipt.splits), (1, 0), "{off:e} off");
    }
}
