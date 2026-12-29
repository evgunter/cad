//! **Two solids whose walls touch along a ruling certify over a box**: an edge
//! of one that crosses the ruling is read, at a box, at every place a member can
//! touch the other wall (`geom_brep::curve_pair::own_meeting`), which no member
//! reads. So a leaf holds only where that reading leaves no verdict on its
//! record.
//!
//! Two discs of radius 0.5, their axes 1 apart, the one 1 tall and the other half
//! as tall and lifted a quarter, so that its rims cross the ruling within the
//! first's wall. One of the two heights is the variable. Their union carries the touch to the census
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
    prism(r, vec![LoopProgram::circle(0.0, y, 0.5).unwrap()], height)
}

/// The region `loops` bound, extruded by `height`.
fn prism(r: &mut Recorder, loops: Vec<LoopProgram<Formula>>, height: Formula) -> RecipeNodeId {
    let profile = r.insert(Node::Profile(ProfileProgram {
        loops: loops.into_iter().map(Into::into).collect(),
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

/// Whose height is the variable.
#[derive(Clone, Copy, PartialEq)]
enum Tall {
    First,
    Second,
}

/// The two discs put together as `made` says, the height of `tall` a variable
/// within `half` of its own.
fn driven(half: f64, made: Made, tall: Tall) -> ProfileDoc {
    let mut r = Recorder::new();
    let height = declared(&mut r, if tall == Tall::First { 1.0 } else { 0.5 });
    let (one, other) = match tall {
        Tall::First => (height, len(0.5)),
        Tall::Second => (len(1.0), height),
    };
    let first = disc(&mut r, 0.0, one);
    let second = disc(&mut r, 1.0, other);
    put(r, (first, second, 0.25), made, half)
}

/// A free length `height`, at `at`.
fn declared(r: &mut Recorder, at: f64) -> Formula {
    let name = VarName::from_static("height");
    r.push(DocEdit::DeclareVar {
        name: name.clone(),
        def: VarDecl::Free(FreeVar::continuous(Dimension::Length, at)),
    });
    Formula::named(name, Dimension::Length)
}

/// `second`, lifted by `up`, put together with `first` as `made` says, the
/// document's one variable within `half` of its own value.
fn put(
    mut r: Recorder,
    (first, second, up): (RecipeNodeId, RecipeNodeId, f64),
    made: Made,
    half: f64,
) -> ProfileDoc {
    let second = r.against(first, second, &shift([0.0, 0.0, up]));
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

/// The two lanes record alike at the nominal.
fn alike(doc: &ProfileDoc) {
    let analyzed = analyzed_box(doc, &AnalysisPolicy::default());
    let lanes =
        lanes_at_the_nominal(doc, &analyzed, &DriveConfig::default(), Tol::witness()).unwrap();
    assert!(
        lanes.vectors[0] == lanes.vectors[1],
        "the two lanes part at the nominal: {:?}",
        lanes.first
    );
}

/// The lanes are [`alike`], and every leaf of the drive certifies.
fn certifies(half: f64, made: Made) {
    let (config, tol) = (DriveConfig::default(), Tol::witness());
    let doc = driven(half, made, Tall::First);
    alike(&doc);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let verdict = drive(&doc, &analyzed, &config, &Stop::default(), tol).unwrap();
    let refused = verdict.refused().first();
    assert!(refused.is_none(), "a leaf is refused: {refused:?}");
    assert!(!verdict.certified().is_empty(), "the drive has a leaf");
}

/// **Their union certifies**, within 1e-6 of the height, 1e-3 and 0.05. Red
/// where the census's reading of the touch leaves a box's own verdicts on the
/// record.
#[test]
fn a_union_of_discs_that_touch_certifies() {
    for half in [1e-6, 1e-3, 0.05] {
        certifies(half, Made::United);
    }
}

/// **The union reads alike on both lanes with the second's height the
/// variable**, whose rim is the edge that crosses the ruling.
#[test]
fn a_union_reads_alike_where_the_crossing_rim_moves() {
    alike(&driven(1e-6, Made::United, Tall::Second));
}

/// **The first less the second certifies.** Red where the boolean's reading of
/// the touch leaves a box's own verdicts on the record.
#[test]
fn a_disc_less_one_that_touches_it_certifies() {
    certifies(1e-3, Made::FirstLessSecond);
}

/// **A cylinder less a plate whose hole's wall it touches reads alike on both
/// lanes**, the cylinder's height the variable: the plate's hole is round and
/// beside the cylinder, which stands in the plate's material.
#[test]
fn a_cylinder_less_a_plate_whose_hole_it_touches_reads_alike() {
    let mut r = Recorder::new();
    let height = declared(&mut r, 2.0);
    let round = |y, radius| LoopProgram::circle(0.0, y, radius).unwrap();
    let square = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    let square = LoopProgram::polygon(square).unwrap();
    let cylinder = prism(&mut r, vec![round(0.0, 0.25)], height);
    let plate = prism(&mut r, vec![square, round(0.375, 0.125)], len(0.5));
    alike(&put(
        r,
        (cylinder, plate, 0.75),
        Made::FirstLessSecond,
        1e-6,
    ));
}
