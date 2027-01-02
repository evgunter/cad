//! **A pin in the middle of a ring certifies over a box.** The two are
//! assembled, and a union takes the assembly with a block that turns beside
//! them.
//!
//! The assembly's gate reads the pin's wall against the bore's. The two seams
//! of each stand opposite each other and are equally far from the other's
//! axis, so the direction aimed across the pair is picked over a tie
//! (`topo`'s `census::depth_gap::toward`). Where a box makes no pick there,
//! it reads the pair along fewer directions than its witness did, and its
//! record parts from the witness's however narrow the box is.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{self, Recorder, len, square};
use editor_core::analysis::{AnalysisPolicy, BoxAxis, ParamBox, analyzed_box};
use editor_core::drive::{DriveConfig, SymbolicDials, drive};
use editor_core::{
    Bodies, CancelToken, Dimension, DocEdit, EvalOptions, Evaluation, Formula, FreeVar, LoopEntry,
    LoopProgram, Node, ProfileDoc, ProfileProgram, RecipeNodeId, TargetAxis, UnitSym, VarName,
    evaluate,
};
use geom_core::{Interval, Sym, Tol};

fn extruded(r: &mut Recorder, loops: Vec<LoopEntry<Formula>>) -> RecipeNodeId {
    let profile = r.insert(Node::Profile(ProfileProgram {
        loops,
        ids: Vec::new(),
        on: None,
    }));
    r.insert(Node::Extrude {
        profile: profile.into(),
        distance: len(0.01),
        slide: editor_core::straight(),
    })
}

fn circle_at(centre: [Formula; 2], radius: Formula) -> LoopProgram<Formula> {
    LoopProgram::Circle {
        centre: centre.into(),
        radius,
    }
}

/// The axis of the bore.
fn middle() -> [Formula; 2] {
    [len(0.0), len(0.0)]
}

fn circle(radius: Formula) -> LoopProgram<Formula> {
    circle_at(middle(), radius)
}

/// Declares `name`, uniform over `± half` about `value`.
fn boxed(r: &mut Recorder, name: &VarName, dim: Dimension, value: f64, half: f64) {
    r.push(DocEdit::DeclareVar {
        name: name.clone(),
        def: editor_core::VarDecl::Free(FreeVar::Continuous {
            dim,
            value,
            display_unit: UnitSym::canonical_for(dim),
            distribution: Some(editor_core::Distribution::Uniform {
                lo: -half,
                hi: half,
            }),
        }),
    });
}

/// A pin of radius `pin` in a ring's bore of radius `bore`, its axis through
/// `centre` and standing 2 mm out of the bore, the two assembled, under a
/// union with a block beside them turned by `turn`.
fn pin_in_a_ring(
    r: &mut Recorder,
    ([rim, bore, pin], centre): ([Formula; 3], [Formula; 2]),
    beside: f64,
    turn: &[(TargetAxis, Formula)],
) {
    let ring = extruded(r, vec![circle(rim).into(), circle(bore).into()]);
    let pin = extruded(r, vec![circle_at(centre, pin).into()]);
    let up = editor_core::test_support::shift([0.0, 0.0, 0.002]);
    let pin = r.against(ring, pin, &up);
    let both = r.insert(Node::Assemble {
        members: Bodies::spelled(vec![ring.into(), pin.into()]),
    });
    let corners = LoopProgram::polygon(square(0.0, 0.0, 0.005)).expect("finite corners");
    let block = extruded(r, vec![corners.into()]);
    let block = r.in_world_by(block, fixture::turned_to([beside, 0.0, 0.0], turn));
    let both = r.in_world_by(both, fixture::turned_to([0.0, 0.0, 0.0], &[]));
    r.insert(Node::Union {
        members: Bodies::spelled(vec![both.into(), block.into()]),
    });
}

/// One leaf holds the whole of `doc`'s box.
#[track_caller]
fn certifies_in_one_leaf(doc: &ProfileDoc) {
    let analyzed = analyzed_box(doc, &AnalysisPolicy::default());
    let config = DriveConfig {
        max_leaves: 4,
        ..DriveConfig::default()
    };
    let stop = editor_core::Stop::default();
    let verdict =
        drive(doc, &analyzed, &config, &stop, Tol::witness()).expect("the witness builds");
    let receipt = verdict.receipt();
    let refused = verdict.refused().first().map(|l| &l.reason);
    assert_eq!(
        (receipt.certified, receipt.refused),
        (1, 0),
        "{receipt:?} {refused:?}"
    );
}

/// A pin of radius 5 mm on the axis of a ring's bore of radius 6 mm, the
/// block turned by an angle uniform over ±0.01 rad. Red where the aim over
/// the tie is the hull of the two offsets: no leaf certifies.
#[test]
fn a_pin_in_a_ring_under_a_union_certifies_over_a_box() {
    let mut r = Recorder::new();
    let theta = VarName::from_static("theta");
    boxed(&mut r, &theta, Dimension::Angle, 0.0, 0.01);
    let turn = (TargetAxis::Z, Formula::named(theta, Dimension::Angle));
    let radii = [0.008, 0.006, 0.005].map(len);
    pin_in_a_ring(&mut r, (radii, middle()), 0.05, &[turn]);
    certifies_in_one_leaf(&r.doc);
}

/// **A press fit in an extruded bore certifies over the radius that its two
/// parts share**, a thousandth of 0.25 m either way. A ray from the pin's own
/// seam runs along the bore's, on its line and past its end. Red where the
/// distance from that line is left open though the end is clear, and where a
/// point on the pin's wall is not its own foot there.
#[test]
fn a_press_fit_in_an_extruded_bore_certifies_over_the_radius_its_parts_share() {
    let mut r = Recorder::new();
    let radius = VarName::from_static("radius");
    boxed(&mut r, &radius, Dimension::Length, 0.25, 2.5e-4);
    let radius = Formula::named(radius, Dimension::Length);
    let radii = [len(0.75), radius.clone(), radius];
    pin_in_a_ring(&mut r, (radii, middle()), 2.0, &[]);
    certifies_in_one_leaf(&r.doc);
}

/// **A pin that slides across a wider bore certifies in one leaf**, a tenth of
/// a millimetre either way, its radius half a millimetre under the bore's, and
/// every member has one record. The nominal is the odd one of them:
///
/// - The two axes are one there, so they propose no direction to read the two
///   walls along, and at every other member they do. Two half walls that face
///   away from each other part along the slide on one side of it alone. The gap
///   in depth clears every pair throughout. Red where a direction left
///   undecided stays beside the depth that clears.
/// - A ray from the pin's own seam runs on the line of the bore's there, past
///   its end, and at every other member beside that line. All read clear of it,
///   some by the line and some by the end. Red where the distance from the line
///   is left open.
#[test]
fn a_pin_that_slides_across_a_wider_bore_certifies_in_one_leaf() {
    let mut r = Recorder::new();
    let aside = VarName::from_static("aside");
    boxed(&mut r, &aside, Dimension::Length, 0.0, 1e-4);
    let var = r.doc.var_named("aside").expect("declared");
    let centre = [len(0.0), Formula::named(aside, Dimension::Length)];
    let radii = [0.75, 0.25, 0.2495].map(len);
    pin_in_a_ring(&mut r, (radii, centre), 2.0, &[]);

    let over = |lo: f64, hi: f64| {
        let axes = std::collections::BTreeMap::from([(var, BoxAxis::Varying { lo, hi })]);
        let opts = EvalOptions {
            param_box: Some(std::sync::Arc::new(ParamBox::from_axes(axes))),
            ..EvalOptions::default()
        };
        let dials = SymbolicDials::default();
        let read = || {
            let cancel = CancelToken::new();
            let ev: Evaluation<Sym<Interval>> =
                evaluate(&r.doc, None, &cancel, &opts, Tol::witness()).expect("evaluates");
            let (mut said, mut open) = (Vec::new(), Vec::new());
            for id in r.doc.ids() {
                assert!(ev.value(id).is_some(), "{id:?} over {lo:e} to {hi:e}");
                let stand = ev.stand(id).expect("every node stands");
                let of = |v: &geom_core::k_stats::Verdict| (v.predicate, v.sign, v.role);
                said.extend(stand.verdicts().iter().map(of));
                let left = stand.escalations().iter();
                open.extend(left.map(|e| e.source.predicate));
            }
            (said, open)
        };
        geom_core::sym::with_session_retry(dials.budget(), dials.rules, dials.retry, read).0
    };
    let nominal = over(0.0, 0.0);
    // The rays are cast to say on which side of the ring the pin stands.
    let side = topo::ShellWitnessRead::Side.erased();
    let read = nominal.0.iter().any(|(read, ..)| *read == side);
    assert!(read, "no side read");
    for (lo, hi) in [(-1e-4, -1e-4), (1e-4, 1e-4), (5e-5, 1e-4)] {
        assert_eq!(over(lo, hi), nominal, "aside by {lo:e} to {hi:e}");
    }
    assert_eq!(nominal.1, [], "the nominal");
    assert_eq!(over(-1e-4, 1e-4), nominal, "over the slide");
    certifies_in_one_leaf(&r.doc);
}
