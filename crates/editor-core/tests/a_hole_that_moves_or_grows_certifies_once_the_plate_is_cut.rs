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
//!
//! A pocket in the shape of the corner that a round leaves, two square sides
//! and an arc, asks it of the plate's face over the pocket, which lies on the
//! tool: no point of it reads a side, so the search for one has to be shown
//! ended. No centroid of three corners and no chord's middle is inside such a
//! face, so it comes to the lines in from the sides, and each side's runs
//! along the other's at every member.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{Recorder, len};

use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::{
    Dimension, Distribution, DocEdit, Formula, FreeVar, LoopEntry, LoopProgram, Node, ProfileDoc,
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

fn extruded(r: &mut Recorder, loops: Vec<LoopEntry<Formula>>, depth: f64) -> RecipeNodeId {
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

/// A document whose one parameter is `s = 0 ± HALF`.
fn over_s() -> Recorder {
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
    r
}

/// The 3 × 3 × 1 plate with `hole`, its lower half cut off.
fn cut_plate(hole: LoopProgram<Formula>) -> ProfileDoc {
    let mut r = over_s();
    let plate = extruded(&mut r, vec![square(0.0, 3.0).into(), hole.into()], 1.0);
    let slab = extruded(&mut r, vec![square(-10.0, 10.0).into()], 0.5);
    let slab = r.against(
        plate,
        slab,
        &editor_core::test_support::shift([0.0, 0.0, 0.0]),
    );
    r.insert(Node::Subtract {
        from: plate.into(),
        tool: slab.into(),
    });
    r.doc
}

/// The plate with a pocket in its bottom: the square `[1, 2]²`, moved by `s`,
/// less a disc about its corner `(1, 1)` so near the far
/// corner that the centroid of the three corners left is inside the disc.
fn pocketed_plate() -> ProfileDoc {
    let mut r = over_s();
    let plate = extruded(&mut r, vec![square(0.0, 3.0).into()], 1.0);
    let corner = LoopProgram::polygon_expr([
        [slid(1.0), len(1.0)],
        [slid(2.0), len(1.0)],
        [slid(2.0), len(2.0)],
        [slid(1.0), len(2.0)],
    ]);
    let corner = extruded(&mut r, vec![corner.into()], 0.5);
    let disc = LoopProgram::Circle {
        centre: [slid(1.0), len(1.0)],
        radius: len(1.005),
    };
    let disc = extruded(&mut r, vec![disc.into()], 2.0);
    let below = editor_core::test_support::shift([0.0, 0.0, -0.5]);
    let disc = r.against(corner, disc, &below);
    let tool = r.insert(Node::Subtract {
        from: corner.into(),
        tool: disc.into(),
    });
    let flush = editor_core::test_support::shift([0.0, 0.0, 0.0]);
    let tool = r.against(plate, tool, &flush);
    r.insert(Node::Subtract {
        from: plate.into(),
        tool: tool.into(),
    });
    r.doc
}

/// Drives `doc` and asserts that its box certifies whole.
fn certifies_whole(what: &str, doc: &ProfileDoc) {
    let analyzed = analyzed_box(doc, &AnalysisPolicy::default());
    let verdict = drive(
        doc,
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

/// Red where a line that runs along another side is read by the quotient
/// alone: the leaf splits without end.
#[test]
fn a_moved_pocket_in_the_corner_a_round_leaves_certifies_whole() {
    certifies_whole("the corner a round leaves", &pocketed_plate());
}

/// Pinned red at ε 1e-6 since PR 11713, where the round hole that moves
/// and grows certifies in four leaves:
/// `work/oneround/a-plate-whose-round-hole-moves-and-grows-splits-into-four-leaves-at-1e-6.md`.
#[test]
fn a_plate_whose_hole_moves_or_grows_certifies_whole_once_cut() {
    test_utils::pinned_red::row(
        Tol::witness().eps(),
        &[1e-6],
        "a_plate_whose_hole_moves_or_grows_certifies_whole_once_cut",
        &[
            "a round hole that moves and grows",
            "certified: 4, refused: 0, splits: 3",
        ],
        a_plate_whose_hole_moves_or_grows_certifies_whole_once_cut_row,
    );
}

fn a_plate_whose_hole_moves_or_grows_certifies_whole_once_cut_row() {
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
        certifies_whole(what, &cut_plate(hole));
    }
}

/// Two bores whose radii are one at the nominal and two across the box, one
/// centre over 1 from the other. The second cut's glue asks whether the first
/// bore's rim is the second's, and their centres answer at every member.
///
/// Red where the record keeps the radii's reading
/// (`geom_core::ladder::ask_identity`): the witness reads them equal, a leaf
/// leaves them undecided, and it is refused as parted.
#[test]
fn a_plate_whose_two_bores_share_a_nominal_radius_certifies_whole() {
    let mut r = over_s();
    let mut part = extruded(&mut r, vec![square(0.0, 3.0).into()], 1.0);
    for (x, radius) in [(0.75, len(0.4)), (2.0, slid(0.4))] {
        let circle = LoopProgram::Circle {
            centre: [len(x), len(1.5)],
            radius,
        };
        let bore = extruded(&mut r, vec![circle.into()], 1.0);
        let flush = editor_core::test_support::shift([0.0, 0.0, 0.0]);
        let bore = r.against(part, bore, &flush);
        part = r.insert(Node::Subtract {
            from: part.into(),
            tool: bore.into(),
        });
    }
    certifies_whole("two bores of one nominal radius", &r.doc);
}
