//! **Two solids whose walls touch along a ruling certify over a box**: an edge
//! of one that crosses the ruling is read, at a box, at every place a member can
//! touch the other wall (`geom_brep::curve_pair::own_meeting`), which no member
//! reads. So a leaf holds only where that reading leaves no verdict on its
//! record.
//!
//! Two discs of radius 0.5, their axes 1 apart, the one as tall as the variable
//! and the other half as tall and lifted a quarter, so that its rims cross the
//! ruling within the first's wall. Their union carries the touch to the census
//! (`topo`'s `census::point::edge_on_tangent_line`), and the first less the
//! second reads it in the boolean (`boolean::reduce::first_landing`).
#![allow(clippy::unwrap_used)]

use editor_core::test_support::{lanes_at_the_nominal, shift};
use editor_core::{
    AnalysisPolicy, Bodies, Dimension, Distribution, DocEdit, DriveConfig, Formula, FreeVar,
    LoopProgram, Node, ProfileDoc, ProfileProgram, RecipeNodeId, Stop, VarDecl, VarName, VarRef,
    analyzed_box, apply, drive, straight,
};
use geom_core::Tol;

use crate::corpus::Recorder;
use crate::fixture::len;

/// A disc of radius 0.5 whose centre stands `y` along the second axis, extruded
/// by `height`.
fn disc(r: &mut Recorder, y: f64, height: Formula) -> RecipeNodeId {
    let profile = r.insert(Node::Profile(ProfileProgram {
        loops: vec![LoopProgram::circle(0.0, y, 0.5).unwrap().into()],
        ids: Vec::new(),
        on: None,
    }));
    r.insert(Node::Extrude {
        profile: profile.into(),
        distance: height,
        slide: straight(),
    })
}

/// How the two discs are put together.
#[derive(Clone, Copy)]
enum Made {
    United,
    FirstLessSecond,
}

/// The two discs put together as `made` says, the first's height a variable
/// within `half` of 1.
fn driven(half: f64, made: Made) -> ProfileDoc {
    let mut r = Recorder::new();
    let name = VarName::from_static("height");
    r.push(DocEdit::DeclareVar {
        name: name.clone(),
        def: VarDecl::Free(FreeVar::continuous(Dimension::Length, 1.0)),
    });
    let first = disc(&mut r, 0.0, Formula::named(name, Dimension::Length));
    let second = disc(&mut r, 1.0, len(0.5));
    let second = r.against(first, second, &shift([0.0, 0.0, 0.25]));
    r.insert(match made {
        Made::United => Node::Union {
            members: Bodies::spelled(vec![first.into(), second.into()]),
        },
        Made::FirstLessSecond => Node::Subtract {
            from: first.into(),
            tool: second.into(),
        },
    });
    let var = r.doc.free_vars().next().unwrap().0;
    let band = DocEdit::SetVarDistribution {
        var: VarRef::Id(var),
        distribution: Some(Distribution::Band {
            lo: -half,
            hi: half,
        }),
    };
    apply(&r.doc, &band, Tol::witness()).unwrap().doc
}

/// The two lanes record alike at the nominal, and every leaf of the drive
/// certifies.
fn certifies(made: Made) {
    let (config, tol) = (DriveConfig::default(), Tol::witness());
    let doc = driven(1e-3, made);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let lanes = lanes_at_the_nominal(&doc, &analyzed, &config, tol).unwrap();
    assert!(
        lanes.vectors[0] == lanes.vectors[1],
        "the two lanes part at the nominal: {:?}",
        lanes.first
    );
    let verdict = drive(&doc, &analyzed, &config, &Stop::default(), tol).unwrap();
    let refused = verdict.refused().first();
    assert!(refused.is_none(), "a leaf is refused: {refused:?}");
    assert!(!verdict.certified().is_empty(), "the drive has a leaf");
}

/// **Their union certifies.** Red where the census's reading of the touch
/// leaves a box's own verdicts on the record.
#[test]
fn a_union_of_discs_that_touch_certifies() {
    certifies(Made::United);
}

/// **The first less the second certifies.** Red where the boolean's reading of
/// the touch does.
#[test]
fn a_disc_less_one_that_touches_it_certifies() {
    certifies(Made::FirstLessSecond);
}
