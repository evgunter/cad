//! **A measure off the vertex where a loft's seam turns has a
//! sensitivity**: a dual cuts the seam where its value does, and the vertex
//! moves with the loft.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture;

use editor_core::stackup::{SensitivityOutcome, sensitivities};
use editor_core::test_support::evaluate;
use editor_core::{
    Axis3, CancelToken, Dimension, DocEdit, EvalOptions, Formula, FreeVar, LoftMatch, LoftSection,
    LoopProgram, MeasurePrimitive, Node, ProfileProgram, RoleSeg, SitedRef, StationMove, UnitSym,
    VarName,
};
use fixture::Recorder;
use geom_core::Tol;

/// **The turn slides up its strut as the loft grows taller.** A 40 × 30
/// rectangle under a circle of four arcs and radius 8, `height` apart and
/// started at -30 degrees. Each strut turns the same part `w` of the way
/// up it whatever the height, so the vertex is `w·√(r² + height²)` from the
/// strut's foot, `r` how far across the strut runs, and moves by
/// `w·height / √(r² + height²)` to a unit of height.
#[test]
fn a_turns_vertex_moves_with_the_lofts_height() {
    let height = 10.0;
    let name = VarName::from_static("height");
    let mut r = Recorder::new();
    r.push(DocEdit::DeclareVar {
        name: name.clone(),
        def: editor_core::VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: height,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(editor_core::Distribution::Normal { sigma: 1e-4 }),
        }),
    });
    let start = -30.0_f64.to_radians();
    let [base, neck] = [
        LoopProgram::rectangle(0.0, 0.0, 40.0, 30.0).unwrap(),
        LoopProgram::circle_split(0.0, 0.0, 8.0, 4, start).unwrap(),
    ]
    .map(|loop_| {
        r.insert(Node::Profile(ProfileProgram {
            loops: vec![loop_.into()],
            ids: Vec::new(),
            on: None,
        }))
    });
    let loft = r.insert(Node::Loft {
        first: base.into(),
        first_id: None,
        then: vec![LoftSection {
            id: None,
            profile: neck.into(),
            station: vec![StationMove::Slide {
                along: Axis3::Z,
                by: Formula::named(name, Dimension::Length),
            }],
        }],
        points: Default::default(),
        matching: LoftMatch::InOrder,
        v_degree: Formula::count(1),
    });
    let opts = EvalOptions::default();
    let ev = evaluate::<f64>(&r.doc, None, &CancelToken::new(), &opts, Tol::witness());
    let foot = [-20.0, -15.0];
    let vertices = editor_core::all_vertices(&ev, loft);
    let at = |v: &_| editor_core::vertex_position(&ev, loft, v).expect("a vertex");
    // The corner at the rectangle's start, and the turn of its strut.
    let across = [8.0 * start.cos() - foot[0], 8.0 * start.sin() - foot[1]];
    let far = across[0].hypot(across[1]);
    let strut = far.hypot(height);
    let part = |v: &_| (at(v).z / height, at(v));
    let on_strut = |v: &&editor_core::StableName| {
        let (w, p) = part(v);
        (p.x - foot[0] - w * across[0]).hypot(p.y - foot[1] - w * across[1]) < 1e-9
    };
    let mut on = vertices.iter().filter(on_strut);
    let corner = on.clone().find(|v| at(v).z == 0.0).expect("its foot");
    let turn = on
        .find(|v| matches!(v.path.last(), Some(RoleSeg::Turn(_))))
        .expect("its turn");
    let w = part(turn).0;
    assert!(0.0 < w && w < 1.0, "{w}");

    let refs = [corner, turn].map(|v| SitedRef::new(loft, v.clone()));
    let read = r.measure(&[MeasurePrimitive::Distance { a: 0, b: 1 }], &refs);
    let got = sensitivities(
        &r.doc,
        fixture::output(&r.doc, read.measures[0]),
        None,
        None,
        false,
        None,
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("the measure differentiates");
    let [height_s] = got.as_slice() else {
        panic!("one variable: {got:?}")
    };
    let SensitivityOutcome::Derivative { value, .. } = &height_s.outcome else {
        panic!("{height_s:?}")
    };
    let want = w * height / strut;
    assert!((value - want).abs() < 1e-9, "{value} against {want}");
}
