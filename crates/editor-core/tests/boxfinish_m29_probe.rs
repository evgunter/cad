//! Probe (M29, reach-census lane; never merges): M19's tilted cut, a body
//! cut by a slanted wall through the kernel's own verbs, driven over a
//! box on the wall's pivot, so the lift census sees a curved-free but
//! width-carrying Boolean. Prints only; the counts go to `M29_OUT`.
//!
//! `M29=1 M29_OUT=... cargo test -p editor-core --test all m29_tilted_cut -- --ignored --nocapture`
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{desc, insert, slid, step};
use crate::m10_3_driver_interval::uniform;

use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::{
    Bodies, BodyRead, Dimension, DocEdit, Formula, FreeVar, LoopProgram, Node, Operand, ProfileDoc,
    ProfileProgram, UnitSym, VarName,
};
use geom_core::Tol;

fn len(x: f64) -> Formula {
    Formula::literal(x, Dimension::Length).unwrap()
}

fn tilted_cut(lift: f64, half: f64) -> ProfileDoc {
    let doc = ProfileDoc::empty_derived("boxfinish-m19-tilted-cut", Tol::witness());
    let (doc, _) = step(
        doc,
        DocEdit::DeclareVar {
            name: VarName::from_static("lift"),
            def: editor_core::VarDecl::Free(FreeVar::Continuous {
                dim: Dimension::Length,
                value: lift,
                display_unit: UnitSym::canonical_for(Dimension::Length),
                distribution: Some(uniform(half)),
            }),
        },
    );
    let lift = || Formula::named(VarName::from_static("lift"), Dimension::Length);
    let (doc, p) = insert(
        doc,
        Node::Profile(desc(vec![vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]])),
    );
    let (doc, stock) = insert(
        doc,
        Node::Extrude {
            profile: p.into(),
            distance: len(1.0),
        },
    );
    let (doc, q) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::polygon_expr([
                [len(-1.0), lift()],
                [len(2.0), len(0.9)],
                [len(2.0), len(3.0)],
                [len(-1.0), len(3.0)],
            ])],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, tool) = insert(
        doc,
        Node::Extrude {
            profile: q.into(),
            distance: len(3.0),
        },
    );
    let (doc, placed) = slid(doc, stock, tool, [0.0, 0.0, -1.0]);
    let (doc, _) = insert(
        doc,
        Node::Subtract {
            from: BodyRead::plain(Operand::Node(stock)),
            tool: Bodies::spelled(vec![BodyRead::plain(Operand::Node(placed))]),
        },
    );
    doc
}

/// Probe: prints only.
#[test]
#[ignore = "probe: M29's lift census on the tilted cut"]
fn m29_tilted_cut() {
    for half in [0.05, 0.1, 0.2, 0.4] {
        let doc = tilted_cut(0.5, half);
        let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
        let t = std::time::Instant::now();
        match drive(
            &doc,
            &analyzed,
            &DriveConfig {
                max_leaves: 64,
                ..DriveConfig::default()
            },
            &editor_core::Stop::default(),
            Tol::witness(),
        ) {
            Ok(v) => println!(
                "M29 half {half}: certified {} refused {} in {:.1} s",
                v.certified().len(),
                v.refused().len(),
                t.elapsed().as_secs_f64()
            ),
            Err(e) => println!("M29 half {half}: the drive refuses: {e:?}"),
        }
    }
}
