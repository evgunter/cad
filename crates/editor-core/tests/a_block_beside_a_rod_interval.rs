//! **A block slid along a rod with cone ends, one edge of it in the band's
//! gap outside the rod's wall** (ERROR-DESIGN E6). Where the edge stops short of
//! the wall the two are clear. Where it runs beside the wall, how far off it
//! stands is in the gap at every member, and no smaller box says more.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::corpus::{placed_in, revolved};
use crate::fixture::{self, Recorder, len, len2};
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::{
    Bodies, BodyRead, Dimension, Distribution, DocEdit, Formula, FreeVar, LoopProgram, Node,
    Operand, ProfileDoc, ProfileProgram, ProgramStep, ProgramTarget, UnitSym, VarDecl, VarName,
};
use geom_core::{Band, Tol};

/// The union of the rod, its wall from `y = 0.5` to `2.5`, and the block, whose
/// edge beside the wall ends at `y = 0.45 + v`, for `v` within 0.08 of zero.
fn joined() -> ProfileDoc {
    let mut r = Recorder::new();
    let name = VarName::from_static("v");
    r.push(DocEdit::DeclareVar {
        name: name.clone(),
        def: VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: 0.0,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(Distribution::Uniform {
                lo: -0.08,
                hi: 0.08,
            }),
        }),
    });
    let line = |to| ProgramStep::LineTo(ProgramTarget::Point(len2(to).into()));
    let rod = revolved(
        &mut r,
        vec![
            ProgramStep::Start(len2([0.0, 0.0]).into()),
            line([1.0, 0.5]),
            line([1.0, 2.5]),
            line([0.0, 3.0]),
            ProgramStep::LineTo(ProgramTarget::Start),
        ],
    );
    let band = Band::linear(Tol::witness()).unwrap();
    let off = 1.0 + 0.5 * (band.zero() + band.escalate());
    let near = off * core::f64::consts::FRAC_1_SQRT_2;
    let slid =
        |y: f64| Formula::add(len(y), Formula::named(name.clone(), Dimension::Length)).unwrap();
    let profile = r.insert(Node::Profile(ProfileProgram {
        loops: vec![
            LoopProgram::polygon_expr([
                [len(near), slid(-0.7)],
                [len(near + 1.0), slid(-0.7)],
                [len(near + 1.0), slid(0.45)],
                [len(near), slid(0.45)],
            ])
            .into(),
        ],
        ids: Vec::new(),
        on: None,
    }));
    let block = r.insert(Node::Extrude {
        profile: profile.into(),
        distance: len(1.0),
        slide: editor_core::straight(),
    });
    let at = editor_core::Placed {
        mates: Vec::new(),
        values: fixture::turned_to([0.0, 0.0, near], &[]),
    };
    let block = placed_in(&mut r, &rod.body(), Operand::output(block, 0), at);
    let members = Bodies::spelled(vec![block.into(), BodyRead::plain(rod.body())]);
    r.insert(Node::Union { members });
    r.doc
}

/// **The drive cuts the box where the edge comes to the wall, and certifies the
/// part that is clear.** Red where the pair's own reading, in the gap over the
/// whole box, stands ahead of the separating test in front of it, which a
/// smaller box decides: the drive refuses the box whole.
#[test]
fn the_part_that_is_clear_certifies() {
    let doc = joined();
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let config = DriveConfig {
        max_depth: 6,
        ..DriveConfig::default()
    };
    let stop = editor_core::Stop::default();
    let verdict =
        drive(&doc, &analyzed, &config, &stop, Tol::witness()).expect("the witness builds");
    let share = verdict.accounting().certified.clone();
    let share = share.expect("the leaves' measure");
    let first = verdict.refused().first().map(|leaf| &leaf.reason);
    // The edge comes to the wall at `v = 0.05`: 0.8125 of the box is clear, and
    // six cuts reach it to a sixty-fourth.
    assert!(share > 0.78, "{share}: {first:?}");
}
