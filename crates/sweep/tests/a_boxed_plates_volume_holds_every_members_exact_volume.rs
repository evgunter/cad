//! **Over a box, the enclosure check 7 reads the plate's sign off holds
//! every member's exact volume** (`topo::props`' `Round::own_sum`, which
//! `Round::certify` reads at an enclosing scalar). The two-parameter
//! plate, a 2 × 2 square with a circle hole of radius `r` about
//! `(1, 1)`, extruded by `d`, is built at the symbolic box scalar. Its
//! volume `(4 − π r²)·d` is known in closed form, so the read door's
//! enclosure of the role walk's sum (`volume_role_door_reading`) is held
//! to the exact range of every member, not to another reading. The sum's
//! value channel, which a refusal reports, is not what this row holds:
//! over the wide boxes it is far wider, or invalid with no ends at all
//! (the wall's flux divides by its anchor's distance from the axis, whose
//! interval there holds zero), and the door then reads the expression.
//!
//! Boxes: two about the drive's `r = 1/4`, `d = 1/2`, one the
//! re-derivation read loosely (`r ∈ [0.17, 0.25]`, `d ∈ [0.34, 0.42]`),
//! a hole near the plate's sides (`r ∈ [0.90, 0.98]`), one nearly closed
//! (`r ∈ [0.0005, 0.02]`), and one a millionth wide each way, where the
//! enclosure clears the exact range by about `1e-11`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Interval, ParamSymbol, Point2, Real, Sym, SymBudget, SymRules, Tol};
use profile::{ConstructedLoop, ConstructedProfile, ProfileLoop, RawLoop, SketchPlane};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::test_support::volume_role_door_reading;

type Boxed = Sym<Interval>;

fn param(name: &str, lo: f64, hi: f64) -> Boxed {
    Sym::param_over(
        ParamSymbol::new(test_utils::symbol_id(name)),
        Interval::from_bounds(lo, hi),
        lo,
        hi,
    )
}

/// A role, and the bracket of the sum it is read off; or a refusal.
type Reading = Result<(Option<topo::ShellRole>, Option<(f64, f64)>), String>;

/// The plate at `(r, d)`: its role, and the read door's bracket of the
/// sum the role is read off; or the refusal, led by the step that made it.
fn plate(r: Boxed, d: Boxed, tol: Tol) -> Reading {
    let k = Boxed::from_f64;
    let square: ProfileLoop<Boxed> = ProfileLoop::polygon([
        Point2::new(k(0.0), k(0.0)),
        Point2::new(k(2.0), k(0.0)),
        Point2::new(k(2.0), k(2.0)),
        Point2::new(k(0.0), k(2.0)),
    ]);
    // The hole as the document authors it: one circle step, its centre
    // and its radius stored.
    let hole = profile::replay(
        &[profile::Step::Circle {
            centre: Point2::new(k(1.0), k(1.0)),
            radius: r,
        }],
        tol,
    )
    .map_err(|e| format!("replay: {e:?}"))?;
    let loops = vec![ConstructedLoop::fixture(square, Vec::new()), hole];
    let profile = ConstructedProfile::new(SketchPlane::xy(), loops)
        .validate(tol)
        .map_err(|e| format!("validate: {e:?}"))?;
    let body = extrude(&profile, Extrusion::straight(d, ExtrudeSide::Along), tol)
        .map_err(|e| format!("extrude: {e:?}"))?
        .body
        .into_body();
    volume_role_door_reading(&body, tol).map_err(|e| format!("volume: {e:?}"))
}

fn exact(r: f64, d: f64) -> f64 {
    (4.0 - core::f64::consts::PI * r * r) * d
}

/// A box's outcome: the role read, or the step and the kind it refuses at.
const OUTER: &str = "Outer";
const RIM: &str = "extrude: SliverRim";
/// The extrude's finish refuses the body: over this box, at the least ε, a
/// face's volume is not read.
const UNFINISHED: &str = "extrude: NotFinished";

/// Each box, `(r, d)`, with its outcome at ε = 1e-9, 1e-6 and 1e-12.
type Row = ((f64, f64), (f64, f64), [&'static str; 3]);
const BOXES: [Row; 6] = [
    ((0.09, 0.41), (0.34, 0.66), [OUTER, OUTER, OUTER]),
    ((0.01, 0.49), (0.26, 0.74), [OUTER, RIM, UNFINISHED]),
    ((0.17, 0.25), (0.34, 0.42), [OUTER, OUTER, OUTER]),
    ((0.90, 0.98), (0.5, 0.6), [OUTER, OUTER, OUTER]),
    ((0.0005, 0.02), (0.5, 0.6), [OUTER, RIM, OUTER]),
    (
        (0.25 - 1e-6, 0.25 + 1e-6),
        (0.5 - 1e-6, 0.5 + 1e-6),
        [OUTER, OUTER, OUTER],
    ),
];

/// Every box is held to its own outcome, and every one that certifies to
/// the exact range. A box that refuses (a hole whose radius nears zero:
/// its rim's sign at the extrude, or a reading of the extrude's finish)
/// reads no volume to hold. Its refusal is the box's width and no member's:
/// the members at each box's corners and middle all build, and read
/// [`topo::ShellRole::Outer`].
///
/// Red where the enclosure is narrowed to half its width, or moved by
/// `1e-9` (the millionth-wide box), and where the door reads no bracket
/// of an invalid value (the first three boxes). At ε = 1e-9 the nearly closed
/// hole refuses at its rim without the door's early form.
#[test]
fn a_boxed_plates_volume_holds_every_members_exact_volume() {
    let tol = Tol::witness();
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let eps = [1e-9, 1e-6, test_utils::least_eps()]
        .iter()
        .position(|e: &f64| e.to_bits() == tol.eps().to_bits())
        .expect("a matrix ε");
    let mut wrong = Vec::new();
    for (r, d, outcomes) in BOXES {
        // The exact range: decreasing in r, increasing in d (d > 0).
        let (v_lo, v_hi) = (exact(r.1, d.0), exact(r.0, d.1));
        let read = geom_core::sym::with_session_rules(budget, SymRules::shipped(), || {
            plate(param("plate_r", r.0, r.1), param("plate_d", d.0, d.1), tol)
        })
        .0;
        // The closed form's own rounding.
        let slack = 1e-12 * v_hi;
        let expected = outcomes[eps];
        let holds = match &read {
            Ok((Some(topo::ShellRole::Outer), Some((lo, hi)))) => {
                expected == OUTER && *lo <= v_lo + slack && v_hi - slack <= *hi
            }
            Ok(_) => false,
            Err(refusal) => expected != OUTER && refusal.starts_with(expected),
        };
        // A box answers for its members, so each of them builds the same.
        let at = |(lo, hi): (f64, f64)| [lo, lo + 0.5 * (hi - lo), hi];
        for (r, d) in at(r).into_iter().flat_map(|r| at(d).map(|d| (r, d))) {
            let member = geom_core::sym::with_session_rules(budget, SymRules::shipped(), || {
                plate(param("plate_r", r, r), param("plate_d", d, d), tol)
            })
            .0;
            if !matches!(member, Ok((Some(topo::ShellRole::Outer), _))) {
                wrong.push(format!("the member r {r} d {d}: {member:?}"));
            }
        }
        if !holds {
            wrong.push(format!(
                "r {r:?} d {d:?}, exact [{v_lo}, {v_hi}], owed {expected}: {read:?}"
            ));
        }
    }
    assert!(
        wrong.is_empty(),
        "boxes whose certified enclosure misses a member, or whose outcome moved:\n{}",
        wrong.join("\n")
    );
}
