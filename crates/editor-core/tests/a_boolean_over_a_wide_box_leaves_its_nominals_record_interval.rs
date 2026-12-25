//! **A Boolean built over a parameter box leaves the record that its
//! nominal leaves**, where every member of the box builds the one result:
//! a wider box has wider bounding boxes, so its searches are handed pairs
//! that the nominal's pass by, and each is decided clear
//! ([`geom_core::k_stats::read_candidate`]).
//!
//! Three pairs of prisms turned about z, each parted from its nominal by
//! what one search decided of a clear pair: the sweep's edge-face search, the glue
//! door's face pairs, and the box test ahead of an edge's distance from a
//! ball. A record is compared by the driver's own row
//! ([`editor_core::resolve::VerdictRow`]).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use editor_core::resolve::{Path, RunStatus, VerdictRow, compare};
use editor_core::{MintId, RecipeNodeId};
use geom_core::k_stats::{Bracket, Recorded};
use geom_core::{Decide, Interval, ParamSymbol, Point3, Sym, SymRetry, SymRules, Tol};
use topo::test_support::{FaceGeometry, describe_as_intersections, finished, prism_ops};
use topo::{AtRestPolicy, Body};

/// Two prisms, both turned about z by `turn` and the box's variable: a
/// four-sided one from `z = 0` to `h`, and a second that is joined to it
/// or cut from it.
struct Pair {
    label: &'static str,
    sides: [(f64, f64); 4],
    h: f64,
    /// The second's `[x0, x1, y0, y1, z0, z1]`.
    other: [f64; 6],
    turn: f64,
    /// The box's half-width.
    half: f64,
    union: bool,
}

const PAIRS: [Pair; 3] = [
    Pair {
        label: "the sweep's edge-face search",
        sides: [
            (0.174, 0.126),
            (1.154, 0.172),
            (1.175, 0.855),
            (0.118, 1.023),
        ],
        h: 1.265,
        other: [0.273, 1.226, 0.389, 0.65, 0.608_465, 1.539_505],
        turn: 0.545,
        half: 3.185_479_956_732_754e-4,
        union: true,
    },
    Pair {
        label: "the glue door's face pairs",
        sides: [(0.0, 0.0), (47.284, 0.0), (47.284, 51.499), (0.0, 51.499)],
        h: 42.95,
        other: [19.55, 42.5, 18.5, 30.2, 23.7943, 56.0927],
        turn: 0.123,
        half: 2.453_482_299_743_835e-3,
        union: false,
    },
    Pair {
        label: "the box test ahead of an edge's distance from a ball",
        sides: [
            (0.0, 0.0),
            (1.199_829_663_050_617, 0.0),
            (1.199_829_663_050_617, 0.899_103_045_475_377_9),
            (0.0, 0.899_103_045_475_377_9),
        ],
        h: 1.094_857_446_950_895_6,
        other: [
            0.223_276_269_857_047_3,
            1.214_757_779_407_496_6,
            0.308_297_026_784_002_6,
            0.661_050_511_133_781,
            0.358_226_185_633_686,
            1.274_190_645_361_904_3,
        ],
        turn: -0.532_978_677_874_094_1,
        half: 1.385_996_502_190_112_8e-4,
        union: false,
    },
];

/// What the Boolean of `pair` records, both prisms turned by `by` past
/// their nominal.
fn recorded<T: AtRestPolicy + Decide + geom_core::Bounds>(pair: &Pair, by: T) -> Recorded {
    let tol = Tol::witness();
    let k = T::from_f64;
    let prism = |sides: &[(f64, f64)], z, by: T| {
        let (sin, cos) = (k(pair.turn) + by).sin_cos();
        let mut body = Body::<T>::new();
        let at = |x: f64, y: f64, z: f64| {
            let (x, y) = (k(x), k(y));
            Point3::new(x * cos - y * sin, x * sin + y * cos, k(z))
        };
        prism_ops(&mut body, sides, z, at, FaceGeometry::Certified, tol);
        describe_as_intersections(&mut body, tol);
        finished("a prism", body, tol)
    };
    let [x0, x1, y0, y1, z0, z1] = pair.other;
    let first = prism(&pair.sides, (0.0, pair.h), by);
    let corners = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
    let second = prism(&corners, (z0, z1), by);
    let bracket = Bracket::open();
    let built = if pair.union {
        topo::union(&first, &second, tol)
    } else {
        topo::subtract(&first, &second, tol)
    };
    let recorded = bracket.finish();
    assert!(
        built.is_ok(),
        "{}: {:?}",
        pair.label,
        built.err().map(|e| e.to_string())
    );
    recorded
}

/// The driver's row of a record.
fn row(record: &Recorded) -> VerdictRow {
    VerdictRow {
        node: RecipeNodeId(MintId::new(1, 1)),
        outcome: RunStatus::Ok,
        verdicts: record.verdicts.clone(),
        named: record
            .marks
            .iter()
            .filter(|m| m.candidate().is_some())
            .copied()
            .collect(),
    }
}

/// A record as the driver's comparison walks it.
fn path(record: &Recorded) -> Path<'_> {
    Path {
        verdicts: &record.verdicts,
        marks: &record.marks,
    }
}

/// Red where one of the three searches keeps what it decided of a clear
/// candidate.
#[test]
fn a_boolean_over_a_wide_box_leaves_its_nominals_record() {
    let budget = geom_core::SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    for pair in &PAIRS {
        let nominal = recorded(pair, 0.0);
        let (lo, hi) = (-pair.half, pair.half);
        let (leaf, _) = geom_core::sym::with_session_retry(
            budget,
            SymRules::shipped(),
            SymRetry::kept_atom(),
            || {
                let symbol = ParamSymbol::new(test_utils::symbol_id("turn"));
                let by = Sym::param_over(symbol, Interval::from_bounds(lo, hi), lo, hi);
                recorded(pair, by)
            },
        );
        assert!(
            leaf.escalations.is_empty(),
            "{}: every question is answered over the box: {:?}",
            pair.label,
            leaf.escalations.first()
        );
        assert!(
            row(&nominal) == row(&leaf),
            "{}: {} decisions over the box and {} at its nominal, first apart at {:?}",
            pair.label,
            leaf.verdicts.len(),
            nominal.verdicts.len(),
            compare(path(&nominal), path(&leaf)).first
        );
    }
}
