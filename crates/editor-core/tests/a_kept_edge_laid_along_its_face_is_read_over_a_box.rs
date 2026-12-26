//! **Two wedges that touch along a line in a slab's top, met with the slab,
//! certify whole over a box in which one slides along the line.** The slab's
//! copy of the shared face is divided along both wedges' edges there, and
//! whether one's end lies on the other's edge, and short of its ends, reads
//! over the box as it does at the nominal (`topo`'s `boolean::fate::part`).
//!
//! *Not yet* where the line itself moves
//! (`work/boxfinish/two-solids-reach-for-each-other-is-parted-where-the-line-they-touch-on-moves.md`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{Recorder, len};
use crate::m10_3_driver_interval::uniform;
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::{
    Bodies, Dimension, DocEdit, Formula, FreeVar, LoopProgram, Node, ProfileProgram, RecipeNodeId,
    UnitSym, VarDecl, VarName,
};
use geom_core::{RigidMotion, Tol, Vec3};

/// `corners` extruded by `distance`.
fn prism(r: &mut Recorder, corners: &[(f64, f64)], distance: Formula) -> RecipeNodeId {
    let corners = corners.iter().map(|&(x, y)| [len(x), len(y)]);
    let profile = r.insert(Node::Profile(ProfileProgram {
        loops: vec![LoopProgram::polygon_expr(corners.collect::<Vec<_>>()).into()],
        ids: Vec::new(),
        on: None,
    }));
    r.insert(Node::Extrude {
        profile: profile.into(),
        distance,
        slide: editor_core::straight(),
    })
}

/// The second wedge runs along the line from a quarter of the first to `0.75 +
/// s`: both of its ends lie inside the first one's edge at every `s`.
#[test]
fn a_wedge_sliding_along_another_on_a_slabs_top_certifies_whole() {
    let mut r = Recorder::new();
    let s = VarName::from_static("s");
    r.push(DocEdit::DeclareVar {
        name: s.clone(),
        def: VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: 0.0,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(uniform(1e-3)),
        }),
    });
    let sliding = Formula::add(len(0.5), Formula::named(s, Dimension::Length)).unwrap();
    let top = [(-1.0, -0.5), (5.0, -0.5), (5.0, 1.0), (-1.0, 1.0)];
    let slab = prism(&mut r, &top, len(6.0));
    let mut wedge = |outline: [(f64, f64); 3], from, distance| {
        let wedge = prism(&mut r, &outline, distance);
        let at = RigidMotion::translation(Vec3::new(0.0, 0.0, from)).unwrap();
        r.against(slab, wedge, &at)
    };
    let long = wedge([(2.0, 1.0), (1.25, 1.0), (1.5, 0.5)], 1.0, len(1.0));
    let short = wedge([(2.0, 1.0), (2.5, 0.5), (2.5, 1.0)], 1.25, sliding);
    let lump = r.insert(Node::Union {
        members: Bodies::spelled(vec![long.into(), short.into()]),
    });
    r.insert(Node::Intersect {
        members: Bodies::spelled(vec![lump.into(), slab.into()]),
    });
    let verdict = drive(
        &r.doc,
        &analyzed_box(&r.doc, &AnalysisPolicy::default()),
        &DriveConfig {
            max_leaves: 1,
            ..DriveConfig::default()
        },
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("the drive runs");
    let refused: Vec<_> = verdict.refused().iter().map(|l| &l.reason).collect();
    assert_eq!(
        (verdict.certified().len(), refused.len()),
        (1, 0),
        "{refused:?}"
    );
}
