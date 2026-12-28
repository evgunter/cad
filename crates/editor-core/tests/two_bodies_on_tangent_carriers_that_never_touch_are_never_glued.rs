//! **Two bodies whose faces lie on carriers that touch, and never touch
//! themselves**: a rod, and a wedge beside it with a flat on a plane that the
//! rod's wall is tangent to, off the end of the flat. A box holds the slide at
//! which their bounding boxes come to meet.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::corpus::placed_in;
use crate::fixture::{Recorder, len};
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::{
    Bodies, BodyRead, Dimension, Distribution, DocEdit, Formula, FreeVar, LoopProgram, Node,
    Operand, ProfileDoc, ProfileProgram, UnitSym, VarDecl, VarName,
};
use geom_core::Tol;

/// The rod of radius 0.25 about `(1.25, 1.75)`, of four quarter walls, united
/// with the wedge over `(1, 0.5), (2, 0.5), (1, 1.5 + v)`: 0.1 apart at every
/// `v` of the box, and their boxes meet from `v = 0` on.
fn rod_and_wedge(nominal: f64, (lo, hi): (f64, f64)) -> ProfileDoc {
    let mut r = Recorder::new();
    let v = VarName::from_static("v");
    let def = VarDecl::Free(FreeVar::Continuous {
        dim: Dimension::Length,
        value: nominal,
        display_unit: UnitSym::canonical_for(Dimension::Length),
        distribution: Some(Distribution::Uniform { lo, hi }),
    });
    r.push(DocEdit::DeclareVar {
        name: v.clone(),
        def,
    });
    let tip = Formula::add(len(1.5), Formula::named(v, Dimension::Length)).unwrap();
    let wedge =
        LoopProgram::polygon_expr([[len(1.0), len(0.5)], [len(2.0), len(0.5)], [len(1.0), tip]]);
    let rod = LoopProgram::circle_split(1.25, 1.75, 0.25, 4, 0.0).unwrap();
    let [wedge, rod] = [(wedge, 1.5), (rod, 2.0)].map(|(profile, tall)| {
        let profile = r.insert(Node::Profile(ProfileProgram {
            loops: vec![profile.into()],
            ids: Vec::new(),
            on: None,
        }));
        let body = r.insert(Node::Extrude {
            profile: profile.into(),
            distance: len(tall),
            slide: editor_core::straight(),
        });
        Operand::output(body, 0)
    });
    let rod = placed_in(&mut r, &wedge, rod, editor_core::stand());
    let members = Bodies::spelled(vec![BodyRead::plain(wedge), rod.into()]);
    r.insert(Node::Union { members });
    r.doc
}

/// **The box certifies whole**, from a nominal whose boxes miss and from one
/// whose boxes meet. Red where the glue door glues the flat and the quarter
/// wall for their carriers' touch: from the first nominal the whole box is
/// refused as a turn, and nothing turned.
#[test]
fn two_bodies_whose_carriers_alone_touch_are_never_glued() {
    for (nominal, off) in [(-5e-4, (-4e-4, 6e-4)), (5e-4, (-6e-4, 4e-4))] {
        let doc = rod_and_wedge(nominal, off);
        let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
        let config = DriveConfig {
            max_leaves: 1,
            ..DriveConfig::default()
        };
        let stop = editor_core::Stop::default();
        let verdict =
            drive(&doc, &analyzed, &config, &stop, Tol::witness()).expect("the witness builds");
        assert_eq!(
            verdict.receipt().certified,
            1,
            "from {nominal:e}: {}",
            verdict.serialize()
        );
    }
}
