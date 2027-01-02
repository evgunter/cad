//! **Whether a sketch with an arc certifies does not turn on the digits
//! typed.** A square with one corner an arc, given by its bulge, slides along
//! x and is extruded. The arc's circle is written in its ends and its bulge, so
//! its forms carry the products of their mantissas: at an end like 2 or 1.75
//! they fit the symbolic tier's 256-bit ring, and at 1.9 they do not.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{insert, len, scl, step};
use crate::m10_3_driver_interval::uniform;
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::{
    Dimension, DocEdit, Formula, FreeVar, LoopEntry, LoopProgram, Node, ProfileDoc, ProfileProgram,
    ProgramArcData, ProgramStep, ProgramTarget, UnitSym, VarDecl, VarName,
};
use geom_core::Tol;

/// The point `(x + s, y)`.
fn slid(x: f64, y: f64) -> [Formula; 2] {
    let s = Formula::named(VarName::from_static("s"), Dimension::Length);
    [Formula::add(len(x), s).unwrap(), len(y)]
}

/// The 3 by 3 square whose corner at (3, 3) is an arc of bulge `bulge` from
/// `(3, end)` to `(end, 3)`, extruded by 1: `s = 0 ± half` slides it.
fn document(end: f64, bulge: f64, half: f64) -> ProfileDoc {
    let doc = ProfileDoc::empty_derived("a-sketch-with-an-arc", Tol::witness());
    let def = VarDecl::Free(FreeVar::Continuous {
        dim: Dimension::Length,
        value: 0.0,
        display_unit: UnitSym::canonical_for(Dimension::Length),
        distribution: Some(uniform(half)),
    });
    let name = VarName::from_static("s");
    let (doc, _) = step(doc, DocEdit::DeclareVar { name, def });
    let line = |x, y| ProgramStep::LineTo(ProgramTarget::Point(slid(x, y).into()));
    let arc = ProgramStep::ArcTo(ProgramArcData::Bulge {
        target: ProgramTarget::Point(slid(end, 3.0).into()),
        b: scl(bulge),
    });
    let outline = LoopProgram::Chain(vec![
        ProgramStep::Start(slid(0.0, 0.0).into()),
        line(3.0, 0.0),
        line(3.0, end),
        arc,
        line(0.0, 3.0),
        ProgramStep::LineTo(ProgramTarget::Start),
    ]);
    let profile = ProfileProgram {
        loops: vec![LoopEntry::Drawn(outline)],
        ids: Vec::new(),
        on: None,
    };
    let (doc, profile) = insert(doc, Node::Profile(profile));
    let extrude = Node::Extrude {
        profile: profile.into(),
        distance: len(1.0),
        slide: editor_core::straight(),
    };
    insert(doc, extrude).0
}

/// **Each certifies in one leaf.** Red, but for the arc that ends at 2, with no
/// ring attempt in the drive's ladder: the arc's edge does not certify on the
/// cylinder that it is the rim of.
#[test]
fn a_sketch_with_an_arc_certifies_whatever_digits_it_ends_on() {
    // A quarter turn, into the corner; and a shallower one, out of it.
    let (hollow, round) = (-0.414_213_562_373_095_03, 0.3);
    for (end, bulge) in [
        (2.0, hollow),
        (1.9, hollow),
        (1.995, hollow),
        (1.995, round),
    ] {
        let doc = document(end, bulge, 1e-3);
        let config = DriveConfig {
            max_leaves: 1,
            ..DriveConfig::default()
        };
        let verdict = drive(
            &doc,
            &analyzed_box(&doc, &AnalysisPolicy::default()),
            &config,
            &editor_core::Stop::default(),
            Tol::witness(),
        )
        .expect("the nominal builds");
        assert_eq!(
            verdict.receipt().certified,
            1,
            "the arc of bulge {bulge} that ends at {end}: {:?}",
            verdict.refused().first().map(|leaf| &leaf.reason)
        );
    }
}
