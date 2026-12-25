//! **A plate with a hole that slides certifies once it is cut across.**
//!
//! The cut asks which side of the plate the slab's cut face lies on, and
//! reads it at a point inside that face, whose vertices and edges all lie
//! on the plate. Both holes slide under a centroid of three of the plate's
//! corners, `(1,1)`, `(2,1)`, `(2,2)` or `(1,2)`: a point looked for among
//! those is another one at another member, and the record that names it
//! refuses the leaf as a flip, though no body differs.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{Recorder, len};

use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::{
    Dimension, Distribution, DocEdit, Formula, FreeVar, LoopProgram, Node, ProfileDoc,
    ProfileProgram, RecipeNodeId, UnitSym, VarDecl, VarName,
};
use geom_core::Tol;

const HALF: f64 = 1e-3;

/// `base + s`.
fn slid(base: f64) -> Formula {
    let s = Formula::named(VarName::from_static("s"), Dimension::Length);
    Formula::add(len(base), s).unwrap()
}

fn square(lo: f64, hi: f64) -> LoopProgram<Formula> {
    LoopProgram::polygon_expr([
        [len(lo), len(lo)],
        [len(hi), len(lo)],
        [len(hi), len(hi)],
        [len(lo), len(hi)],
    ])
}

fn extruded(r: &mut Recorder, loops: Vec<LoopProgram<Formula>>, depth: f64) -> RecipeNodeId {
    let profile = r.insert(Node::Profile(ProfileProgram {
        loops,
        ids: Vec::new(),
        on: None,
    }));
    r.insert(Node::Extrude {
        profile: profile.into(),
        distance: len(depth),
        slide: editor_core::straight(),
    })
}

/// The 3 × 3 × 1 plate with `hole`, its lower half cut off, over
/// `s = 0 ± HALF`.
fn cut_plate(hole: LoopProgram<Formula>) -> ProfileDoc {
    let mut r = Recorder::new();
    r.push(DocEdit::DeclareVar {
        name: VarName::from_static("s"),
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
    let plate = extruded(&mut r, vec![square(0.0, 3.0), hole], 1.0);
    let slab = extruded(&mut r, vec![square(-10.0, 10.0)], 0.5);
    let slab = r.against(
        plate,
        slab,
        &editor_core::Frame::translation([0.0, 0.0, 0.0]),
    );
    r.insert(Node::Subtract {
        from: plate.into(),
        tool: slab.into(),
    });
    r.doc
}

#[test]
fn a_hole_that_slides_under_a_corners_centroid_certifies_whole() {
    let square_hole = LoopProgram::polygon_expr([
        [slid(1.0), len(1.0)],
        [slid(2.0), len(1.0)],
        [slid(2.0), len(2.0)],
        [slid(1.0), len(2.0)],
    ]);
    // Its rim passes `(1, 2)` at `s = 0`, with a slope across the slide.
    let round_hole = LoopProgram::Circle {
        centre: [slid(1.3), len(1.6)],
        radius: len(0.5),
    };
    for (what, hole) in [("square", square_hole), ("round", round_hole)] {
        let doc = cut_plate(hole);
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
        let reasons: Vec<String> = verdict
            .refused()
            .iter()
            .map(|leaf| format!("{:?}", leaf.reason).chars().take(300).collect())
            .collect();
        assert!(
            reasons.is_empty() && verdict.receipt().certified == 1,
            "the {what} hole: {:?}, refused {reasons:?}",
            verdict.receipt()
        );
    }
}
