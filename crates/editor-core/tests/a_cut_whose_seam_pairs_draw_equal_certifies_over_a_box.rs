//! **A body cut through walls that draw equal is read over a box as its
//! members are**: the cut's seam is joined from pairs of ends, and which of
//! two pairs is the shorter turns inside the box while the body does not.
//! Each sketch is extruded 1 m, and its lower half is cut off by a slab. `s =
//! 0 ± half` moves the coordinates written with [`s`].
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{Recorder, len, scl};
use crate::m10_3_driver_interval::uniform;
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::{
    Dimension, DocEdit, Formula, FreeVar, LoopProgram, Node, ProfileDoc, ProfileProgram,
    ProgramStep, ProgramTarget, UnitSym, VarDecl, VarName,
};
use geom_core::Tol;

/// A coordinate: a base, and whether `s` is added to it.
type C = (f64, bool);

fn at((base, moves): C) -> Formula {
    let s = Formula::named(VarName::from_static("s"), Dimension::Length);
    if moves {
        Formula::add(len(base), s).unwrap()
    } else {
        len(base)
    }
}

const fn k(x: f64) -> C {
    (x, false)
}

const fn s(x: f64) -> C {
    (x, true)
}

/// `sketch` extruded 1 m, less a slab over its lower half.
fn cut(sketch: LoopProgram<Formula>, half: f64) -> ProfileDoc {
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
    let slab_of = |r: &mut Recorder, sketch, height| {
        let profile = r.insert(Node::Profile(ProfileProgram {
            loops: vec![sketch],
            ids: Vec::new(),
            on: None,
        }));
        r.insert(Node::Extrude {
            profile: profile.into(),
            distance: len(height),
            slide: editor_core::straight(),
        })
    };
    let body = slab_of(&mut r, sketch, 1.0);
    let wide = [(-10.0, -10.0), (10.0, -10.0), (10.0, 10.0), (-10.0, 10.0)];
    let slab = LoopProgram::polygon_expr(wide.map(|(x, y)| [len(x), len(y)]));
    let slab = slab_of(&mut r, slab, 0.5);
    let origin = editor_core::Frame::translation([0.0, 0.0, 0.0]);
    let slab = r.against(body, slab, &origin);
    r.insert(Node::Subtract {
        from: body.into(),
        tool: slab.into(),
    });
    r.doc
}

/// The L whose inner corner is filleted, its wall at `x = 1 + s`: the two
/// straight runs that meet the fillet draw equal at `s = 0`.
fn filleted() -> LoopProgram<Formula> {
    let to = |x: C, y: C| ProgramStep::LineTo(ProgramTarget::Point([at(x), at(y)]));
    let toward = |dx, dy| ProgramStep::Toward {
        dx: scl(dx),
        dy: scl(dy),
    };
    LoopProgram::Chain(vec![
        ProgramStep::At([at(k(0.0)), at(k(0.0))]),
        to(k(2.0), k(0.0)),
        to(k(2.0), k(1.0)),
        toward(-1.0, 0.0),
        ProgramStep::Fillet(len(0.2)),
        toward(0.0, 1.0),
        ProgramStep::FarEndTo([at(s(1.0)), at(k(2.0))]),
        to(k(0.0), k(2.0)),
        ProgramStep::LineTo(ProgramTarget::Start),
    ])
}

/// **Each certifies in one leaf.** Red with the order of a mutual round's
/// pairs on the record: every leaf is refused as a flip of
/// `topo::GermJoinRead::Nearest`.
#[test]
fn a_cut_whose_seam_pairs_draw_equal_certifies_whole() {
    for (name, sketch, half) in [("an L with its inner corner round", filleted(), 1e-5)] {
        let doc = cut(sketch, half);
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
        .unwrap_or_else(|e| panic!("{name}: the drive runs: {e:?}"));
        let refused: Vec<String> = v
            .refused()
            .iter()
            .map(|l| format!("{:?}", l.reason).chars().take(300).collect())
            .collect();
        assert_eq!(
            (v.certified().len(), refused),
            (1, Vec::new()),
            "{name}, ±{half:e}: the leaves that certify, and why the others do not"
        );
    }
}
