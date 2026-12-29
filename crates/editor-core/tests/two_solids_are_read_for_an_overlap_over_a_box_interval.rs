//! **Whether two solids of an operand overlap within the other's reach is asked
//! of a box as of its members** (`topo`'s `boolean::solid_pairs`): the boxes of
//! two solids share more over a parameter box than at any member, so the box
//! reads pairs that its nominal's boxes pass by. One that is apart, or touches
//! and no more, leaves nothing, and the box's record is every member's. A box
//! that holds a member that refuses never answers as one that builds.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use editor_core::resolve::{RunStatus, VerdictRow};
use editor_core::{MintId, RecipeNodeId};
use geom_core::k_stats::{Bracket, Recorded};
use geom_core::{Bounds, Decide, Interval, ParamSymbol, Point3, Sym, SymRetry, SymRules, Tol};
use topo::test_support::{FaceGeometry, describe_as_intersections, finished, prism_ops};
use topo::{AtRestPolicy, Body, BooleanError};

type Corners = &'static [(f64, f64)];

/// A prism along z: its corners, its ends, and which of its corners the box's
/// variable slides along x.
struct Prism {
    corners: Corners,
    z: (f64, f64),
    slides: fn(f64) -> bool,
}

const ALL: fn(f64) -> bool = |_| true;
const NONE: fn(f64) -> bool = |_| false;

/// Two solids of one operand, met with a third.
struct Pose {
    label: &'static str,
    two: [Prism; 2],
    other: Prism,
}

const SLAB: Prism = Prism {
    corners: &[(-1.0, -0.5), (5.0, -0.5), (5.0, 1.0), (-1.0, 1.0)],
    z: (0.0, 6.0),
    slides: NONE,
};

/// The second of two wedges that touch along the line `x = 2 + s, y = 1`.
const SECOND: Prism = Prism {
    corners: &[(2.0, 1.0), (2.5, 0.5), (2.5, 1.0)],
    z: (1.25, 1.75),
    slides: ALL,
};

/// Two bars that overlap over `x` from 2 to 3.
const LONG: Prism = Prism {
    corners: &[(0.0, 0.0), (3.0, 0.0), (3.0, 1.0), (0.0, 1.0)],
    z: (0.0, 1.0),
    slides: NONE,
};
const ACROSS: Prism = Prism {
    corners: &[(2.0, 0.25), (4.0, 0.25), (4.0, 0.75), (2.0, 0.75)],
    z: (0.25, 0.75),
    slides: NONE,
};

/// Each pose whose every member builds.
const BUILD: [Pose; 3] = [
    Pose {
        label: "two wedges in the slab",
        two: [
            Prism {
                corners: &[(1.25, 1.0), (1.5, 0.5), (2.0, 1.0)],
                z: (1.0, 2.0),
                slides: ALL,
            },
            SECOND,
        ],
        other: SLAB,
    },
    Pose {
        label: "a wedge through the slab's top and one in it",
        two: [
            Prism {
                corners: &[(1.5, 0.5), (2.0, 1.0), (1.5, 1.5)],
                z: (1.0, 2.0),
                slides: ALL,
            },
            SECOND,
        ],
        other: SLAB,
    },
    Pose {
        label: "two bars that overlap out of reach",
        two: [LONG, ACROSS],
        other: Prism {
            corners: &[(-1.0, -1.0), (1.5, -1.0), (1.5, 2.0), (-1.0, 2.0)],
            z: (-1.0, 2.0),
            slides: |x| x > 0.0,
        },
    },
];

/// The bars again, the other operand's end at `x = 2 + s`, where their overlap
/// begins: they overlap in its reach at the members past zero and at no other.
const REACHES: Pose = Pose {
    label: "two bars that overlap in reach past the nominal",
    two: [LONG, ACROSS],
    other: Prism {
        corners: &[(-1.0, -1.0), (2.0, -1.0), (2.0, 2.0), (-1.0, 2.0)],
        z: (-1.0, 2.0),
        slides: |x| x > 0.0,
    },
};

/// How the meet of `pose` ends, `s` its variable, and what it records.
fn met<T: AtRestPolicy + Decide + Bounds>(pose: &Pose, s: T) -> (Recorded, Option<BooleanError>) {
    let tol = Tol::witness();
    let body = |prisms: &[Prism]| {
        let mut body = Body::<T>::new();
        for prism in prisms {
            let at = |x: f64, y: f64, z: f64| {
                let slid = if (prism.slides)(x) { s } else { T::zero() };
                Point3::new(T::from_f64(x) + slid, T::from_f64(y), T::from_f64(z))
            };
            prism_ops(
                &mut body,
                prism.corners,
                prism.z,
                at,
                FaceGeometry::Certified,
                tol,
            );
        }
        describe_as_intersections(&mut body, tol);
        finished(pose.label, body, tol)
    };
    let (two, other) = (body(&pose.two), body(core::slice::from_ref(&pose.other)));
    let bracket = Bracket::open();
    let ended = topo::intersect(&two, &other, tol);
    (bracket.finish(), ended.err())
}

/// [`met`] over the box `[lo, hi]`.
fn over(pose: &Pose, lo: f64, hi: f64) -> (Recorded, Option<BooleanError>) {
    let budget = geom_core::SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let (rules, retry) = (SymRules::shipped(), SymRetry::kept_atom());
    let read = || {
        let symbol = ParamSymbol::new(test_utils::symbol_id("s"));
        met(
            pose,
            Sym::param_over(symbol, Interval::from_bounds(lo, hi), lo, hi),
        )
    };
    geom_core::sym::with_session_retry(budget, rules, retry, read).0
}

/// The driver's row of a record.
fn row(record: &Recorded) -> VerdictRow {
    let named = record.marks.iter().filter(|m| m.candidate().is_some());
    VerdictRow {
        node: RecipeNodeId(MintId::new(1, 1)),
        outcome: RunStatus::Ok,
        verdicts: record.verdicts.clone(),
        named: named.copied().collect(),
    }
}

const HALVES: [f64; 3] = [1e-6, 1e-5, 1e-3];

/// The two wedges are red where a pair that touches leaves what it decided.
#[test]
fn a_box_leaves_each_members_record_where_no_member_overlaps_in_reach() {
    for pose in &BUILD {
        for half in HALVES {
            let (leaf, refused) = over(pose, -half, half);
            assert!(refused.is_none(), "{} by {half:e}: {refused:?}", pose.label);
            let open = leaf.escalations.first();
            assert!(open.is_none(), "{} by {half:e}: {open:?}", pose.label);
            for s in [0.0, -half, half, 0.4 * half] {
                let (member, refused) = met(pose, s);
                assert!(refused.is_none(), "{} at {s:e}: {refused:?}", pose.label);
                assert!(
                    row(&member) == row(&leaf),
                    "{} at {s:e} in ±{half:e}: {} decisions against {}",
                    pose.label,
                    member.verdicts.len(),
                    leaf.verdicts.len()
                );
            }
        }
    }
}

/// Red where an overlap leaves nothing, or a box that holds one builds.
#[test]
fn a_box_that_holds_an_overlap_in_reach_does_not_build() {
    let overlaps = |e: &Option<BooleanError>| {
        matches!(e, Some(BooleanError::SolidsOverlap { unread: None, .. }))
    };
    for half in HALVES {
        let (_, below) = met(&REACHES, -half);
        assert!(
            below.is_none(),
            "short of the overlap by {half:e}: {below:?}"
        );
        let (_, past) = met(&REACHES, half);
        assert!(overlaps(&past), "past it by {half:e}: {past:?}");
        let (_, boxed) = over(&REACHES, -half, half);
        assert!(overlaps(&boxed), "over ±{half:e}: {boxed:?}");
    }
}
