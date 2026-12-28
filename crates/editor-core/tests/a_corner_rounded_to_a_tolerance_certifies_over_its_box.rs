//! **A round whose radius has an everyday tolerance certifies**: a corner of
//! 45° between a flat side and a sloped one, filleted at 500 mm ± 1 mm, and
//! extruded 1 m.
//!
//! The round's wall is tangent to each side's. At a point the bound of the
//! touch reads it; a millimetre either way it is wider than the band, and the
//! touch is proved by its form. The leaf has to record what its member does.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{Recorder, len, scl};

use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::{
    Dimension, Distribution, DocEdit, Formula, FreeVar, LoopProgram, Node, ProfileProgram,
    ProgramStep, ProgramTarget, Stop, UnitSym, VarDecl, VarName,
};
use geom_core::Tol;

const HALF: f64 = 1e-3;

#[test]
fn a_round_a_millimetre_either_way_certifies_whole() {
    let mut r = Recorder::new();
    let s = VarName::from_static("s");
    r.push(DocEdit::DeclareVar {
        name: s.clone(),
        def: VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: 0.0,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(Distribution::Uniform {
                lo: -HALF,
                hi: HALF,
            }),
        }),
    });
    let radius = Formula::add(len(0.5), Formula::named(s, Dimension::Length)).unwrap();
    let toward = |x: f64, y: f64| ProgramStep::Toward {
        dx: scl(x),
        dy: scl(y),
    };
    let sketch = LoopProgram::Chain(vec![
        ProgramStep::Start([len(0.0), len(0.0)]),
        toward(1.0, 0.0),
        ProgramStep::Fillet(radius),
        toward(-3.0, 3.0),
        ProgramStep::FarEndTo([len(1.0), len(3.0)]),
        ProgramStep::LineTo(ProgramTarget::Start),
    ]);
    let profile = r.insert(Node::Profile(ProfileProgram {
        loops: vec![sketch.into()],
        ids: Vec::new(),
        on: None,
    }));
    r.insert(Node::Extrude {
        profile: profile.into(),
        distance: len(1.0),
        slide: editor_core::straight(),
    });
    let verdict = drive(
        &r.doc,
        &analyzed_box(&r.doc, &AnalysisPolicy::default()),
        &DriveConfig {
            max_leaves: 1,
            ..DriveConfig::default()
        },
        &Stop::default(),
        Tol::witness(),
    )
    .expect("the drive runs");
    let refused: Vec<String> = (verdict.refused().iter())
        .map(|leaf| format!("{:?}", leaf.reason).chars().take(400).collect())
        .collect();
    assert!(refused.is_empty(), "{refused:?}");
}
