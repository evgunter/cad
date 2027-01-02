//! **Two cones of one slope that face each other, united across their walls**:
//! a frustum that narrows upward and one that widens upward out of it, about one
//! axis. Each one's seam runs parallel to a generator of the other and crosses its
//! wall once. The upper one's cylinder ends at a height that moves.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::corpus::{Revolved, placed_in};
use crate::fixture::{self, Recorder, len};
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::{
    Bodies, BodyRead, Dimension, Distribution, DocEdit, Formula, FreeVar, LoopProgram, Node,
    ProfileDoc, ProfileProgram, UnitSym, VarDecl, VarName,
};
use geom_core::Tol;

/// The union, the upper body's top at `2.3 + v` for `v` within 0.01 of zero.
fn united() -> ProfileDoc {
    let mut r = Recorder::new();
    let name = VarName::from_static("v");
    r.push(DocEdit::DeclareVar {
        name: name.clone(),
        def: VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: 0.0,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(Distribution::Uniform {
                lo: -0.01,
                hi: 0.01,
            }),
        }),
    });
    let top = || Formula::add(len(2.3), Formula::named(name.clone(), Dimension::Length)).unwrap();
    let lower = [(0.0, 0.0), (1.2, 0.0), (0.4, 1.6), (0.0, 1.6)].map(|(x, y)| [len(x), len(y)]);
    let upper = [
        [len(0.0), len(0.4)],
        [len(0.3), len(0.4)],
        [len(1.1), len(2.0)],
        [len(1.1), top()],
        [len(0.0), top()],
    ];
    let [lower, upper] = [lower.to_vec(), upper.to_vec()].map(|points| {
        let profile = r.insert(Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::polygon_expr(points).into()],
            ids: Vec::new(),
            on: None,
        }));
        let revolve = r.insert(fixture::revolve_about(
            profile,
            (0.0, 0.0),
            fixture::along_y(),
            fixture::ang(core::f64::consts::TAU),
        ));
        Revolved { profile, revolve }
    });
    let stood = placed_in(&mut r, &lower.body(), upper.body(), editor_core::stand());
    let members = Bodies::spelled(vec![BodyRead::plain(lower.body()), stood.into()]);
    r.insert(Node::Union { members });
    r.doc
}

/// **It certifies over the whole box.** Red where a line parallel to a cone's
/// generator has no reading: the document does not build at its own values.
#[test]
fn the_union_certifies_whole() {
    let doc = united();
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let stop = editor_core::Stop::default();
    let config = DriveConfig {
        max_depth: 3,
        ..DriveConfig::default()
    };
    let verdict =
        drive(&doc, &analyzed, &config, &stop, Tol::witness()).expect("the witness builds");
    let share = verdict.accounting().certified.clone();
    let first = verdict.refused().first().map(|leaf| &leaf.reason);
    assert!(
        share.expect("the leaves' measure") > 1.0 - 1e-9,
        "{first:?}"
    );
}
