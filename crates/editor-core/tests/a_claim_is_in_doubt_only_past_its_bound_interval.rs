//! **A claim on a length or a clearance is in doubt only past its bound**
//! (DESIGN `[verdicts.bound]`), read where a document reads it: an
//! assertion's verdict at the nominal and over a parameter box, and a
//! clearance between two blocks over the same boxes.
//!
//! The rule is `geom_core::test_support::claim_on_a_bound`, read here
//! over the two ends of how far the value stands above its bound, in ε:
//! `≤` holds where the far end is no more than ε past it, fails where the
//! near end is K·ε past, and has no verdict between; `≥` is the mirror and
//! `=` is both. The engines' own rows are `geom_core::k_stats`' (every
//! enclosure of a margin) and `topo::clearance`'s `claim_rows` (every arm
//! of the sweep).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use crate::fixture::{Recorder, len};
use crate::m10_6_clearance_assertion_interval as clr;
use editor_core::analysis::ParamBox;
use editor_core::clearance::{
    Budgets, ClearanceBound, ClearanceConfig, ClearanceQuery, ClearanceReport, clearance_at_dials,
};
use editor_core::{AssertionRelation, Node, RecipeNodeId, ValuePayload};
use geom_core::k_stats::Kept;
use geom_core::test_support::claim_on_a_bound;
use geom_core::{Band, Interval, Real, Sym, Tol};

/// Half the box `gap` ranges over, in metres: the blocks stand
/// `0.4 ± 0.05` apart, and the length is `1.4 ± 0.05`.
const SPREAD: f64 = 0.05;

/// The rule for `≤`, `None` for no verdict: `(lo, hi)` is how far past
/// the bound the value stands, in ε.
fn at_most((lo, hi): (f64, f64)) -> Option<bool> {
    let band = Band::linear(Tol::witness()).unwrap();
    let eps = band.zero();
    claim_on_a_bound((-hi * eps, -lo * eps), band).map(|kept| kept == Kept::Holds)
}

/// The rule for each relation over how far the value stands above its
/// bound.
fn rule(relation: AssertionRelation, (lo, hi): (f64, f64)) -> Option<bool> {
    let (above, below) = (at_most((lo, hi)), at_most((-hi, -lo)));
    match relation {
        AssertionRelation::AtMost => above,
        AssertionRelation::AtLeast => below,
        AssertionRelation::Equal => match (above, below) {
            (Some(false), _) | (_, Some(false)) => Some(false),
            (Some(true), Some(true)) => Some(true),
            _ => None,
        },
    }
}

/// The boxes `gap` is read over: narrower than the band, to either side
/// of the nominal, and across it.
fn boxes() -> [(f64, f64); 4] {
    let eps = Tol::witness().eps();
    [
        (-0.2 * eps, 0.2 * eps),
        (-SPREAD, 0.0),
        (0.0, SPREAD),
        (-SPREAD, SPREAD),
    ]
}

/// Bounds a claim is held against over the box `(lo, hi)`, as how far
/// the value's nominal stands above each, in ε: `k` past each end of the
/// value's range, well inside, 3ε inside, on it, half an ε past, 3ε past
/// and 20ε past as a claim on that end reads it.
fn offsets((lo, hi): (f64, f64)) -> Vec<f64> {
    let eps = Tol::witness().eps();
    [-20.0, -3.0, -0.5, 0.0, 0.5, 3.0, 20.0]
        .into_iter()
        .flat_map(|k| [k - hi / eps, k - lo / eps])
        .collect()
}

const RELATIONS: [AssertionRelation; 3] = [
    AssertionRelation::AtMost,
    AssertionRelation::AtLeast,
    AssertionRelation::Equal,
];

/// **A length short of its bound holds, however near**, at `f64`, at a
/// point `Interval` and over a box. Red where the band is read on both
/// sides of the bound, where the sides are swapped, where a length at
/// its bound does not hold, or where `=` is read one-sided.
#[test]
fn a_length_is_in_doubt_only_past_its_bound() {
    let eps = Tol::witness().eps();
    // The nominal's own claims, then each box's.
    let point = (0.0, 0.0);
    let mut r = Recorder::new();
    clr::declare_gap(&mut r);
    let mut claims = Vec::new();
    for at in [point].into_iter().chain(boxes()) {
        for k in offsets(at) {
            for relation in RELATIONS {
                let id = r.insert(Node::Assertion(editor_core::Claim::Value {
                    value: clr::gap_translation(),
                    relation,
                    bound: len(1.4 - k * eps),
                }));
                claims.push((at, k, relation, id));
            }
        }
    }
    let gap = r.doc.var_named("gap").unwrap();
    let (at_f64, at_interval) = (
        clr::eval_over::<f64>(&r.doc, None),
        clr::eval_over::<Interval>(&r.doc, None),
    );
    let over = |at: (f64, f64), check: &dyn Fn(&editor_core::Evaluation<Sym<Interval>>)| {
        let budget = geom_core::SymBudget {
            max_terms: editor_core::drive::DEFAULT_SYM_MAX_TERMS,
            max_degree: editor_core::drive::DEFAULT_SYM_MAX_DEGREE,
        };
        geom_core::sym::with_session(budget, || {
            check(&clr::eval_over(&r.doc, Some(clr::axis_box(gap, at))));
        });
    };
    for at in [point].into_iter().chain(boxes()) {
        let says = |lane: &str, holds: &dyn Fn(RecipeNodeId) -> Option<bool>| {
            for &(of, k, relation, id) in claims.iter().filter(|c| c.0 == at) {
                assert_eq!(
                    holds(id),
                    rule(relation, (k + of.0 / eps, k + of.1 / eps)),
                    "at {lane}, {relation:?}, {k} ε above its bound over {of:?}"
                );
            }
        };
        if at == point {
            says("f64", &|id| holds(&at_f64, id));
            says("Interval", &|id| holds(&at_interval, id));
        } else {
            over(at, &|ev| says("Sym<Interval>", &|id| holds(ev, id)));
        }
    }
}

/// What the assertion `id` answered in `ev`.
fn holds<T: editor_core::eval::EvalScalar>(
    ev: &editor_core::Evaluation<T>,
    id: RecipeNodeId,
) -> Option<bool> {
    let ValuePayload::Assertion(v) = &ev.usable(id).unwrap().payload else {
        panic!("an assertion's verdict");
    };
    v.holds()
}

/// The blocks' clearance over `leaf`, on a budget that an undecided pair
/// spends at once.
fn clearance(f: &clr::Dumbbell, leaf: &ParamBox, bound: ClearanceBound) -> ClearanceReport {
    let query = ClearanceQuery {
        config: ClearanceConfig {
            budgets: Budgets {
                max_cell_depth: 4,
                max_cell_pairs: 64,
                max_decisions: topo::clearance::DEFAULT_MAX_DECISIONS,
            },
            ..ClearanceConfig::default()
        },
        ..ClearanceQuery::at_dials(bound, crate::fixture::no_stop(), Tol::witness())
    };
    clearance_at_dials(&f.doc, leaf, &f.walls[0], &f.walls[1], &query)
}

/// **A clearance short of its bound holds over a box, however near**, by
/// the same rule. The blocks stand `0.35` to `0.45` apart: `≤` is held
/// against the box's true maximum and `≥` against its true minimum, 3ε
/// inside, on it and 3ε past, none of which a split of the box can bring
/// off its bound; and `=` over a box narrower than the band. The other
/// poses, and the faces no direction parts, are `claim_rows`'. Red as the
/// length's row is.
#[test]
fn a_clearance_is_in_doubt_only_past_its_bound_over_a_box() {
    let eps = Tol::witness().eps();
    let f = clr::facing(&[]);
    let gap = f.doc.var_named("gap").unwrap();
    let wide = (-SPREAD, SPREAD);
    let (far, near) = (wide.1 / eps, wide.0 / eps);
    use AssertionRelation::{AtLeast, AtMost, Equal};
    for (relation, k, at) in [
        (AtMost, -3.0 - far, wide),
        (AtMost, -far, wide),
        (AtMost, 3.0 - far, wide),
        (AtLeast, 3.0 - near, wide),
        (AtLeast, -near, wide),
        (AtLeast, -3.0 - near, wide),
        (Equal, 0.0, boxes()[0]),
        (Equal, 3.0, boxes()[0]),
    ] {
        let c = Interval::from_f64(0.4 - k * eps);
        let bound = match relation {
            AtMost => ClearanceBound::AtMost(c),
            AtLeast => ClearanceBound::AtLeast(c),
            Equal => ClearanceBound::Within { lo: c, hi: c },
        };
        let report = clearance(&f, &clr::axis_box(gap, at), bound);
        assert_eq!(
            report.verdict().holds(),
            rule(relation, (k + at.0 / eps, k + at.1 / eps)),
            "{relation:?}, {k} ε above its bound over {at:?}: {}",
            report.render()
        );
    }
}

/// **A bound that varies over the box with the gap claims no
/// violation.** `≤ 0.4 + gap` is met at every point, but the two
/// enclosures overlap and the box decides nothing; the refusal says what
/// the enclosure shows, that the pair may be past its bound, and not that
/// it is. Red where it says that the pair is past it.
#[test]
fn a_bound_that_varies_with_the_gap_claims_no_violation() {
    let f = clr::facing(&[]);
    let leaf = clr::axis_box(f.doc.var_named("gap").unwrap(), (-SPREAD, SPREAD));
    let varying = ClearanceBound::AtMost(Interval::from_bounds(0.35, 0.45));
    let report = clearance(&f, &leaf, varying);
    assert_eq!(report.verdict().holds(), None, "{}", report.render());
    let said = report.render().to_string();
    assert!(
        said.contains("may be within the upper bound at some of its points and past it at others"),
        "{said}"
    );
}
