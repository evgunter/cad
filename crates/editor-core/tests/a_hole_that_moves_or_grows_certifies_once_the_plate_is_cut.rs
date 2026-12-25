//! **A plate with a hole that moves or grows certifies once it is cut
//! across.**
//!
//! The cut asks which side of the plate the slab's cut face lies on
//! (`topo`'s `shell_witness::complex_side`). It reads the face's vertices
//! and edges, which lie on the plate, and then a point inside it. Which of
//! them was read, and which left undecided, is the route to the side and
//! differs from member to member, though no body does:
//! - a square hole slides under the centroid of three of the plate's
//!   corners, `(1,1)`, `(2,1)`, `(2,2)` or `(1,2)`, the points tried first;
//! - a round hole grows, and the vertices of its rim are read as on its
//!   wall at a member and left undecided over the box.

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
fn a_plate_whose_hole_moves_or_grows_certifies_whole_once_cut() {
    let square_hole = LoopProgram::polygon_expr([
        [slid(1.0), len(1.0)],
        [slid(2.0), len(1.0)],
        [slid(2.0), len(2.0)],
        [slid(1.0), len(2.0)],
    ]);
    let round = |x, r| LoopProgram::Circle {
        centre: [x, len(1.5)],
        radius: r,
    };
    for (what, hole) in [
        ("a square hole that slides", square_hole),
        ("a round hole that grows", round(len(1.0), slid(0.4))),
        (
            "a round hole that moves and grows",
            LoopProgram::Circle {
                centre: [slid(1.0), slid(1.5)],
                radius: slid(0.4),
            },
        ),
    ] {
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
            "{what}: {:?}, refused {reasons:?}",
            verdict.receipt()
        );
    }
}
