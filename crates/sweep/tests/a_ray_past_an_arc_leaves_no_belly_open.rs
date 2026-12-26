//! **A rod and a quarter ball on its cap leave nothing open over a box.**
//!
//! The ball's flat side stands in the plane of the rod's axis, and the union
//! places the middle of an edge of the rod against it by a test ray along the
//! cap. On a rod two long that point is one radius below the rim, so the ray's
//! line grazes the circle that the side's quarter arc is part of. The arc
//! itself is a radius away, so the answer rests on none of that
//! (`geom_brep::EdgeFacePose::Clearance`).

#![allow(clippy::unwrap_used, clippy::panic)]

use core::f64::consts::PI;

use geom_core::sym::with_session;
use geom_core::{Interval, ParamSymbol, Point2, Real, Sym, SymBudget, Tol};
use sweep::{Revolution, test_support::revolved_about_y_at};
use topo::test_support::finished;

type Boxed = Sym<Interval>;

/// The rod about `y` from the cap at `0` down to `deep`, united with a quarter
/// of the unit ball on the cap: the questions left open.
fn left_open(deep: Boxed) -> Vec<geom_core::Predicate> {
    let tol = Tol::witness();
    let k = Boxed::from_f64;
    let turned = |what: &str, outline: Vec<(Boxed, Boxed, f64)>, turn| {
        let outline = outline
            .into_iter()
            .map(|(x, y, bulge)| (Point2::new(x, y), k(bulge)))
            .collect();
        finished(what, revolved_about_y_at(outline, turn, tol), tol)
    };
    let (zero, one) = (k(0.0), k(1.0));
    let rod = turned(
        "the rod",
        vec![
            (zero, deep, 0.0),
            (one, deep, 0.0),
            (one, zero, 0.0),
            (zero, zero, 0.0),
        ],
        Revolution::Full,
    );
    let ball = turned(
        "the quarter ball",
        vec![
            (zero, zero, 0.0),
            (one, zero, (PI / 8.0).tan()),
            (zero, one, 0.0),
        ],
        Revolution::Partial(k(PI / 2.0)),
    );
    let bracket = geom_core::k_stats::Bracket::open();
    topo::union(&rod, &ball, tol).unwrap_or_else(|e| panic!("the union builds: {e:?}"));
    let open = bracket.finish().escalations;
    open.iter().map(|e| e.source.predicate).collect()
}

/// Two long within a tenth of a millimetre, where the ray grazes at a member of
/// the box and at no other. Red where the whole circle's belly is asked ahead of
/// the arc's own heights: that one is left open.
#[test]
fn a_rod_two_long_and_a_quarter_ball_leave_nothing_open() {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let half = 1e-4;
    let (lo, hi) = (-2.0 - half, -2.0 + half);
    let (open, _) = with_session(budget, || {
        let deep = ParamSymbol::new(test_utils::symbol_id("deep"));
        let over = Interval::from_bounds(lo, hi);
        left_open(Sym::param_over(deep, over, lo, hi))
    });
    assert!(open.is_empty(), "a rod two long, within {half}: {open:?}");
}

#[test]
fn probe_stepped() {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let half: f64 = std::env::var("HALF").map_or(1e-6, |h| h.parse().unwrap());
    let (lo, hi) = (-2.0 - half, -2.0 + half);
    let (open, _) = with_session(budget, || {
        let sym = ParamSymbol::new(test_utils::symbol_id("deep"));
        let deep = Sym::param_over(sym, Interval::from_bounds(lo, hi), lo, hi);
        let tol = Tol::witness();
        let k = Boxed::from_f64;
        let turned = |what: &str, outline: Vec<(Boxed, Boxed, f64)>, turn| {
            let outline = outline
                .into_iter()
                .map(|(x, y, b)| (Point2::new(x, y), k(b)))
                .collect();
            finished(what, revolved_about_y_at(outline, turn, tol), tol)
        };
        let top = 4.2e-5;
        let bracket = geom_core::k_stats::Bracket::open();
        let mut rod = turned(
            "rod",
            vec![
                (k(0.0), deep, 0.0),
                (k(1.0), deep, 0.0),
                (k(1.0), k(top), 0.0),
                (k(0.0), k(top), 0.0),
            ],
            Revolution::Full,
        );
        for (y, turn) in [(0.0, 2.0 * PI - 1.9), (-0.2, 0.35), (-0.2, -0.5)] {
            let cut = turned(
                "cut",
                vec![
                    (k(0.0), k(y), 0.0),
                    (k(3.0), k(y), 0.0),
                    (k(3.0), k(2.0), 0.0),
                    (k(0.0), k(2.0), 0.0),
                ],
                Revolution::Partial(k(turn)),
            );
            rod = match topo::subtract(&rod, &cut, tol) {
                Ok(topo::BooleanResult::Body(b)) => {
                    topo::test_support::finished("the cut rod", b.body, tol)
                }
                o => panic!("cut {:?}", o.map(|_| ())),
            };
        }
        let mut seen = std::collections::BTreeMap::<String, usize>::new();
        for e in bracket.finish().escalations {
            *seen
                .entry(format!("CUTS {:?}", e.source.predicate))
                .or_default() += 1;
        }
        let (sin, cos) = (PI / 3.0).sin_cos();
        let bell = turned(
            "bell",
            vec![
                (k(0.0), k(0.0), 0.0),
                (k(1.0), k(0.0), -(PI / 12.0).tan()),
                (k(1.5 - 0.5 * cos), k(0.5 * sin), 0.0),
                (k(0.0), k(0.5 * sin), 0.0),
            ],
            Revolution::Partial(k(0.7)),
        );
        let bracket = geom_core::k_stats::Bracket::open();
        let ok = topo::union(&rod, &bell, tol)
            .map(|_| ())
            .map_err(|e| format!("{e:?}").chars().take(300).collect::<String>());
        eprintln!("STEPPED union {ok:?}");
        for e in bracket.finish().escalations {
            let n = seen
                .entry(format!("UNION {:?}", e.source.predicate))
                .or_default();
            *n += 1;
            if *n == 1 {
                eprintln!("  first {:.400}", format!("{:?}", e.source));
            }
        }
        seen
    });
    eprintln!("STEPPED {half:e} {open:#?}");
}
