//! **A cut whose merged face a groove parts is read over a box as at each
//! point of it.** A bar with a step at height 1 and a groove from below,
//! trimmed by a slab to height 1, where the groove's apex is. The trim's face
//! and the step's top merge, and the apex parts the merged face. `s = 0 ±
//! half` moves the apex along the bar, so neither half has one width over the
//! box: which stands beside the step is settled by what each half meets, and
//! where a ring of the join stands by the segments that it waits for.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{Recorder, len};
use crate::m10_3_driver_interval::uniform;
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::{
    Dimension, DocEdit, Formula, FreeVar, LoopEntry, LoopProgram, Node, ProfileDoc, ProfileProgram,
    UnitSym, VarDecl, VarName,
};
use geom_core::Tol;

/// The bar, its groove's apex at `x = 2 + s`, less the slab from height 1 up.
fn trimmed(half: f64) -> ProfileDoc {
    let mut r = Recorder::new();
    r.push(DocEdit::DeclareVar {
        name: VarName::from_static("s"),
        def: VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: 0.0,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(uniform(half)),
        }),
    });
    let slab_of = |r: &mut Recorder, outline: LoopProgram<Formula>, by| {
        let profile = r.insert(Node::Profile(ProfileProgram {
            loops: vec![LoopEntry::Drawn(outline)],
            ids: Vec::new(),
            on: None,
        }));
        r.insert(Node::Extrude {
            profile: profile.into(),
            distance: len(by),
            slide: editor_core::straight(),
        })
    };
    let s = Formula::named(VarName::from_static("s"), Dimension::Length);
    let apex = [Formula::add(len(2.0), s).unwrap(), len(1.0)];
    let at = |x, y| [len(x), len(y)];
    let bar = LoopProgram::polygon_expr([
        at(0.0, 0.0),
        at(1.5, 0.0),
        apex,
        at(2.5, 0.0),
        at(5.0, 0.0),
        at(5.0, 1.0),
        at(4.0, 1.0),
        at(4.0, 1.5),
        at(0.0, 1.5),
    ]);
    let slab =
        LoopProgram::polygon_expr([at(-1.0, 1.0), at(6.0, 1.0), at(6.0, 3.0), at(-1.0, 3.0)]);
    let bar = slab_of(&mut r, bar, 2.0);
    let slab = slab_of(&mut r, slab, 4.0);
    let down = geom_core::RigidMotion::translation(geom_core::Vec3::new(0.0, 0.0, -1.0)).unwrap();
    let slab = r.against(bar, slab, &down);
    r.insert(Node::Subtract {
        from: bar.into(),
        tool: slab.into(),
    });
    r.doc
}

/// **It certifies in one leaf.**
#[test]
fn a_moving_grooves_parted_merge_certifies_whole() {
    let doc = trimmed(1e-3);
    let v = drive(
        &doc,
        &analyzed_box(&doc, &AnalysisPolicy::default()),
        &DriveConfig {
            max_leaves: 2,
            ..DriveConfig::default()
        },
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .unwrap_or_else(|e| panic!("the drive runs: {e:?}"));
    let refused: Vec<String> = v
        .refused()
        .iter()
        .map(|l| format!("{:?}", l.reason).chars().take(300).collect())
        .collect();
    assert_eq!(
        (v.certified().len(), refused.len()),
        (1, 0),
        "not whole in one leaf: {:?} {refused:#?}",
        v.receipt()
    );
}
