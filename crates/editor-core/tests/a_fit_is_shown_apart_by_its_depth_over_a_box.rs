//! **A round part in a round hole is shown apart by its depth, over a box as
//! at each member**, whatever the directions tried ahead of the depth make
//! of it. The fit's two parts are assembled, and a union takes the assembly
//! with a block that stands clear of them. The assembly's census reads each
//! of the one part's walls against each of the other's
//! (`topo`'s `census::face_pair`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;
use std::sync::Arc;

use editor_core::analysis::{AnalysisPolicy, BoxAxis, ParamBox, analyzed_box};
use editor_core::drive::{DriveConfig, SymbolicDials, drive};
use editor_core::{
    Bodies, CancelToken, Dimension, DocEdit, EvalOptions, Evaluation, Formula, FreeVar,
    LoopProgram, Node, ProfileDoc, ProfileProgram, RecipeNodeId, UnitSym, VarName, evaluate,
};
use geom_core::k_stats::Role;
use geom_core::{Interval, Predicate, Sign, Sym, Tol};

use crate::corpus::{PlacePart as _, pin_in_bore};
use crate::fixture::{Recorder, len, square};

fn extruded(r: &mut Recorder, loops: Vec<LoopProgram<Formula>>) -> RecipeNodeId {
    let profile = r.insert(Node::Profile(ProfileProgram {
        loops: loops.into_iter().map(Into::into).collect(),
        ids: Vec::new(),
        on: None,
    }));
    r.insert(Node::Extrude {
        profile: profile.into(),
        distance: len(0.01),
        slide: editor_core::straight(),
    })
}

/// A record: each decision's name, sign and role in order.
type Said = Vec<(Predicate, Sign, Role)>;

/// What the whole document records with `var` over `lo` to `hi`, and the
/// names of what it leaves open.
fn recorded(doc: &ProfileDoc, var: &str, (lo, hi): (f64, f64)) -> (Said, Vec<String>) {
    let var = doc.var_named(var).expect("declared");
    let axes = BTreeMap::from([(var, BoxAxis::Varying { lo, hi })]);
    let opts = EvalOptions {
        param_box: Some(Arc::new(ParamBox::from_axes(axes))),
        ..EvalOptions::default()
    };
    let dials = SymbolicDials::default();
    let read = || {
        let cancel = CancelToken::new();
        let ev: Evaluation<Sym<Interval>> =
            evaluate(doc, None, &cancel, &opts, Tol::witness()).expect("evaluates");
        let (mut said, mut open) = (Vec::new(), Vec::new());
        for id in doc.ids() {
            let stand = ev.stand(id).expect("every node stands");
            said.extend((stand.verdicts().iter()).map(|v| (v.predicate, v.sign, v.role)));
            let left = stand.escalations().iter();
            open.extend(left.map(|e| e.source.predicate.to_string()));
        }
        (said, open)
    };
    geom_core::sym::with_session_retry(dials.budget(), dials.rules, dials.retry, read).0
}

/// **A pin that slides across a wider bore leaves no pair of walls open**, a
/// tenth of a millimetre either way, its radius half a millimetre under the
/// bore's. The two axes are one at the nominal, so they propose a direction to
/// read along at every other member and none there, and two half walls that
/// face away from each other part along the slide on one side of it. The gap
/// in depth clears every pair at every member, and their records are one.
/// Red where a direction that an earlier test left undecided stays on the record of
/// a pair that the depth clears.
#[test]
fn a_pin_that_slides_across_a_bore_leaves_no_pair_of_walls_open() {
    let mut r = Recorder::new();
    let aside = VarName::from_static("aside");
    r.push(DocEdit::DeclareVar {
        name: aside.clone(),
        def: editor_core::VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: 0.0,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: None,
        }),
    });
    let round = |y: Formula, radius: f64| LoopProgram::Circle {
        centre: [len(0.0), y],
        radius: len(radius),
    };
    let ring = extruded(&mut r, vec![round(len(0.0), 0.75), round(len(0.0), 0.25)]);
    let aside = Formula::named(aside, Dimension::Length);
    let pin = extruded(&mut r, vec![round(aside, 0.2495)]);
    let pin = r.against(
        ring,
        pin,
        &editor_core::test_support::shift([0.0, 0.0, 0.002]),
    );
    let both = r.insert(Node::Assemble {
        members: Bodies::spelled(vec![ring.into(), pin.into()]),
    });
    let corners = LoopProgram::polygon(square(0.0, 0.0, 0.005)).expect("finite corners");
    let block = extruded(&mut r, vec![corners]);
    let block = r.in_world(block, &editor_core::test_support::shift([2.0, 0.0, 0.0]));
    let both = r.place_part(both);
    r.insert(Node::Union {
        members: Bodies::spelled(vec![both.into(), block.into()]),
    });

    let nominal = recorded(&r.doc, "aside", (0.0, 0.0));
    for at in [-1e-4, 1e-4] {
        assert_eq!(recorded(&r.doc, "aside", (at, at)), nominal, "{at:e} aside");
    }
    let (_, open) = recorded(&r.doc, "aside", (-1e-4, 1e-4));
    let of_pairs = ["topo::SeparatingRead", "topo::DepthGapRead"];
    let left: Vec<_> = (open.iter())
        .filter(|name| of_pairs.iter().any(|of| name.starts_with(of)))
        .collect();
    assert!(left.is_empty(), "{left:?}");
}

/// **A revolved pin half a millimetre under its bore certifies in one leaf
/// where the bore moves by a thousandth of itself**, the pin with it. It came
/// with the merges of late December 2026 (PRs 11247, 11734, 11746 and 11768 among
/// them); before, it took two. Red if a pair of its walls is left open again.
#[test]
fn a_revolved_clearance_fit_certifies_in_one_leaf() {
    let doc = pin_in_bore::taken(5e-4);
    let bore = doc.var_named(pin_in_bore::BORE).expect("the bore");
    let half = 1e-3 * pin_in_bore::BORE_R;
    let edit = DocEdit::SetVarDistribution {
        var: bore.into(),
        distribution: Some(editor_core::Distribution::Uniform {
            lo: -half,
            hi: half,
        }),
    };
    let doc = editor_core::apply(&doc, &edit, Tol::witness())
        .expect("a band applies")
        .doc;
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let config = DriveConfig {
        max_leaves: 4,
        ..DriveConfig::default()
    };
    let stop = editor_core::Stop::default();
    let verdict = drive(&doc, &analyzed, &config, &stop, Tol::witness()).expect("builds");
    let receipt = verdict.receipt();
    let refused = verdict.refused().first().map(|l| &l.reason);
    assert_eq!(
        (receipt.certified, receipt.refused),
        (1, 0),
        "{receipt:?} {refused:?}"
    );
}
