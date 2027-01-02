//! **A circle that stands in for an ellipse says what it rests on**: that
//! the two semi-axes are one. A document that has them agree by value alone
//! is told so where two walls coincide through it, and a derivative along
//! what parts them is unknown, where the circle's own would be a number
//! about no ellipse.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::{corpus, fixture};

use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::stackup::{Rss, SensitivityOutcome, Unavailable, sensitivities, stackup};
use editor_core::*;
use fixture::{insert, len, scl, turned_to};
use geom_core::Tol;

fn var(name: &'static str) -> Formula {
    Formula::named(VarName::from_static(name), Dimension::Length)
}

/// A document with each of `vars` a length of 1, `spread` either way.
fn with_vars(vars: &[&'static str], spread: Option<f64>) -> ProfileDoc {
    let doc = ProfileDoc::empty_derived("a_round_ellipses_circle", Tol::witness());
    vars.iter().fold(doc, |doc, name| {
        let def = VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: 1.0,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: spread.map(|by| Distribution::Uniform { lo: -by, hi: by }),
        });
        let name = VarName::from_static(name);
        fixture::step(doc, DocEdit::DeclareVar { name, def }).0
    })
}

fn oval(a: Formula, b: Formula) -> LoopProgram<Formula> {
    LoopProgram::Ellipse {
        centre: [
            Formula::zero(Dimension::Length),
            Formula::zero(Dimension::Length),
        ]
        .into(),
        along: [scl(1.0), scl(0.0)],
        a,
        b,
    }
}

fn disc(radius: Formula) -> LoopProgram<Formula> {
    LoopProgram::Circle {
        centre: [
            Formula::zero(Dimension::Length),
            Formula::zero(Dimension::Length),
        ]
        .into(),
        radius,
    }
}

/// `lp` pulled up by the variable `h`.
fn pulled(doc: ProfileDoc, lp: LoopProgram<Formula>) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![lp.into()],
            ids: Vec::new(),
            on: None,
        }),
    );
    insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: var("h"),
            slide: straight(),
        },
    )
}

/// **Two walls that are one cylinder only while two sizes agree are told
/// apart from two that are one by construction**: `ellipse(ra, rb)`
/// standing on `ellipse(rb, ra)` is loud on its walls, and
/// `ellipse(ra, ra)` on itself is quiet.
///
/// Red where the form is chosen and its Zero dropped.
#[test]
fn an_ellipse_on_its_quarter_turn_is_loud_where_its_axes_only_agree() {
    let loud = |lps: [LoopProgram<Formula>; 2]| {
        let mut doc = with_vars(&["h", "ra", "rb"], None);
        let mut stood = Vec::new();
        for (k, lp) in lps.into_iter().enumerate() {
            let (grown, solid) = pulled(doc, lp);
            let mut at = turned_to([0.0, 0.0, 0.0], &[]);
            if k == 1 {
                at[2] = (Coord::slide(TargetAxis::Z), var("h"));
            }
            let (grown, placed) = fixture::in_world_by(grown, solid, at);
            doc = grown;
            stood.push(placed);
        }
        let (doc, union) = fixture::union_over(doc, &stood);
        let ev = corpus::eval::<f64>(&doc);
        assert!(ev.usable(union).is_ok(), "the two are one body");
        let (config, stop) = (ChecksConfig::default(), Stop::default());
        let report = run_checks(&doc, &ev, &config, &stop, Tol::witness()).unwrap();
        (report.findings.iter())
            .filter_map(|f| match &f.evidence {
                CheckEvidence::UnprovenCoincidence { row, .. } => Some(format!("{:?}", row.site)),
                _ => None,
            })
            .any(|site| site.contains("CarrierLadder"))
    };
    let (ra, rb) = (|| var("ra"), || var("rb"));
    assert!(loud([oval(ra(), rb()), oval(rb(), ra())]));
    assert!(!loud([oval(ra(), ra()), oval(ra(), ra())]));
}

/// `lp` pulled up, beside a block whose near edge stands at `x = 1.5`: the
/// gap from the wall to that edge, and the pull's own height.
fn beside_a_block(lp: LoopProgram<Formula>, spread: f64) -> (ProfileDoc, [VarId; 2]) {
    let still = || turned_to([0.0, 0.0, 0.0], &[]);
    let (doc, solid) = pulled(with_vars(&["a", "h"], Some(spread)), lp);
    let (doc, pin) = fixture::in_world_by(doc, solid, still());
    let run = corpus::eval::<f64>(&doc);
    let round = SurfaceKindSet::just(geom::SurfaceKind::Cylinder);
    let mut walls = select_where(
        &run,
        pin,
        &Selector::of(NamePat::of_kind(EntityKind::Face)),
        &[GeomPred::SurfaceKind(round)],
        &doc.var_env::<f64>(),
        Tol::witness(),
    )
    .expect("a round wall");
    let wall = SitedRef::new(pin, walls.remove(0));
    let square = [(1.5, 0.0), (2.5, 0.0), (2.5, 1.0), (1.5, 1.0)];
    let (doc, block) = pulled(doc, LoopProgram::polygon(square).unwrap());
    let (doc, stood) = fixture::in_world_by(doc, block, still());
    let edge = RoleSeg::LateralEdge(fixture::vpiece(&doc, block, 0, 0));
    let edge = SitedRef::new(stood, fixture::ename(block, edge));
    let gap = MeasurePrimitive::Gap { outer: 0, inner: 1 };
    let (doc, gap) = fixture::measure_node(&doc, gap, vec![wall, edge]);
    let cap = |end| SitedRef::new(solid, fixture::fname(solid, RoleSeg::Cap(end)));
    let caps = vec![cap(CapEnd::Start), cap(CapEnd::End)];
    let tall = MeasurePrimitive::Distance { a: 0, b: 1 };
    let (doc, tall) = fixture::measure_node(&doc, tall, caps);
    let read = [gap, tall].map(|m| doc.output(m, 0).expect("a value"));
    (doc, read)
}

/// The slopes of `value` along `a` and along `h`, `None` one that is
/// unknown.
fn slopes(doc: &ProfileDoc, value: VarId) -> [Option<f64>; 2] {
    let (stop, tol) = (Stop::default(), Tol::witness());
    let entries = sensitivities(doc, value, None, None, false, None, &stop, tol).unwrap();
    let read: Vec<_> = (entries.iter())
        .map(|entry| match &entry.outcome {
            SensitivityOutcome::Derivative { value, .. } => Some(*value),
            SensitivityOutcome::TangentDegraded { .. } => None,
            other => panic!("a slope: {other:?}"),
        })
        .collect();
    read.try_into().expect("a and h, as they were declared")
}

/// **A sensitivity to one semi-axis alone is unknown where the ellipse is a
/// circle**, and to both at once, or to a size that is no semi-axis, it is
/// the circle's. The gap is `1.5 − a`, whose slope the mean radius would
/// give as −½.
///
/// Red where the arc takes the mean's slope, and where an unknown slope is
/// spread to a parameter that moves neither semi-axis.
#[test]
fn a_sensitivity_to_one_semi_axis_is_unknown_at_the_circle() {
    let a = || var("a");
    for (what, lp, by_a) in [
        ("a disc", disc(a()), Some(-1.0)),
        ("ellipse(a, a)", oval(a(), a()), Some(-1.0)),
        ("ellipse(a, 1)", oval(a(), len(1.0)), None),
    ] {
        let (doc, [gap, tall]) = beside_a_block(lp, 1e-4);
        assert_eq!(slopes(&doc, gap), [by_a, Some(0.0)], "{what}: the gap");
        assert_eq!(slopes(&doc, tall), [Some(0.0), Some(1.0)], "{what}");
    }
}

/// **A stack-up says that it has no spread for it**, and still bounds the
/// value, which reads no slope: the bounds are the circle's, within ε of the
/// ellipse's own.
#[test]
fn a_stackup_over_one_semi_axis_names_what_it_cannot_spread() {
    let (tol, stop) = (Tol::witness(), Stop::default());
    let by = tol.eps() / 8.0;
    let (doc, [gap, _]) = beside_a_block(oval(var("a"), len(1.0)), by);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let dials = DriveConfig {
        max_leaves: 16,
        ..DriveConfig::default()
    };
    let verdict = drive(&doc, &analyzed, &dials, &stop, tol).expect("builds");
    let report = stackup(
        &doc, gap, &analyzed, &verdict, None, false, None, &stop, tol,
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let [by_a, by_h] = &report.per_param[..] else {
        panic!("two parameters: {:?}", report.per_param)
    };
    assert!(
        matches!(by_a.contribution, Err(Unavailable::TangentDegraded { .. })),
        "{by_a:?}"
    );
    assert_eq!(by_h.contribution, Ok(0.0));
    assert!(matches!(&report.rss, Rss::UnavailableBecause { blockers } if blockers.len() == 1));
    let hull = &report.worst_case;
    assert!(hull.lo <= report.nominal && report.nominal <= hull.hi);
    let off = |bound: f64, own: f64| (bound - own).abs();
    assert!(off(hull.lo, 0.5 - by).max(off(hull.hi, 0.5 + by)) <= tol.eps());
}
