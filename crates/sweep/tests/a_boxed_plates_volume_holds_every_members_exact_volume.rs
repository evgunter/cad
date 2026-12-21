//! **Over a box, check 7's own-sum bracket holds every member's exact
//! volume** (`topo::props`' `Round::certify` at an enclosing scalar,
//! `VolumeSignRead::OwnSum`). The two-parameter plate, a 2 × 2 square
//! with a circle hole of radius `r` about `(1, 1)`, extruded by `d`, is
//! built at the symbolic box scalar; its volume `(4 − π r²)·d` is known
//! in closed form, so the bracket the role walk reads over the box is
//! held to the exact range of every member, not to another reading.
//!
//! Boxes: the drive's own (`±h` about `r = 1/4`, `d = 1/2`), one the
//! re-derivation read loosely (`r ∈ [0.17, 0.25]`, `d ∈ [0.34, 0.42]`),
//! a hole near the plate's sides (`r ∈ [0.90, 0.98]`) and one nearly
//! closed (`r ∈ [0.0005, 0.02]`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Interval, ParamSymbol, Point2, Sym, SymBudget, SymRules, Tol};
use profile::{ConstructedLoop, ConstructedProfile, ProfileLoop, RawLoop, SketchPlane};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::LeafBody;
use topo::test_support::volume_role_reading;

type Boxed = Sym<Interval>;

fn param(name: &str, lo: f64, hi: f64) -> Boxed {
    Sym::param_over(
        ParamSymbol::new(test_utils::symbol_id(name)),
        Interval::from_bounds(lo, hi),
        lo,
        hi,
    )
}

/// The plate at `(r, d)`, its role and its volume bracket.
fn plate<
    T: profile::ArcCarrierScalar
        + topo::AtRestPolicy
        + topo::CertifiedPolicy
        + geom_core::CertifiedBounds,
>(
    r: T,
    d: T,
    tol: Tol,
) -> Result<(Option<topo::ShellRole>, (f64, f64)), String> {
    let k = T::from_f64;
    let square: ProfileLoop<T> = ProfileLoop::polygon([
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
    let body = extrude(
        &profile,
        Extrusion::Distance {
            depth: d,
            side: ExtrudeSide::Along,
        },
        tol,
    )
    .map_err(|e| format!("extrude: {e:?}"))?
    .body
    .into_body();
    volume_role_reading(&body, tol).map_err(|e| format!("volume: {e:?}"))
}

fn exact(r: f64, d: f64) -> f64 {
    (4.0 - core::f64::consts::PI * r * r) * d
}

#[test]
fn a_boxed_plates_volume_holds_every_members_exact_volume() {
    let tol = Tol::witness();
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let boxes: [((f64, f64), (f64, f64)); 5] = [
        ((0.25 - 0.16, 0.25 + 0.16), (0.5 - 0.16, 0.5 + 0.16)),
        ((0.25 - 0.24, 0.25 + 0.24), (0.5 - 0.24, 0.5 + 0.24)),
        ((0.17, 0.25), (0.34, 0.42)),
        ((0.90, 0.98), (0.5, 0.6)),
        ((0.0005, 0.02), (0.5, 0.6)),
    ];
    let mut certified = 0;
    for ((r_lo, r_hi), (d_lo, d_hi)) in boxes {
        // The exact range: decreasing in r, increasing in d (d > 0).
        let (v_lo, v_hi) = (exact(r_hi, d_lo), exact(r_lo, d_hi));
        let read = geom_core::sym::with_session_rules(budget, SymRules::shipped(), || {
            plate(
                param("plate_r", r_lo, r_hi),
                param("plate_d", d_lo, d_hi),
                tol,
            )
        })
        .0;
        println!("r [{r_lo}, {r_hi}] d [{d_lo}, {d_hi}]: exact [{v_lo}, {v_hi}], read {read:?}");
        let Ok((role, (lo, hi))) = read else { continue };
        // A rounding's slack on the closed form itself.
        let slack = 1e-12 * v_hi.abs();
        assert!(
            lo <= v_lo + slack && v_hi - slack <= hi,
            "r [{r_lo}, {r_hi}] d [{d_lo}, {d_hi}]: the box's bracket [{lo}, {hi}] misses the \
             exact range [{v_lo}, {v_hi}]"
        );
        // The role is the read door's sign of the walk's sum; the bracket
        // is that sum's value channel stepped outward, which over a box
        // may be far wider than the sign it carries (the reported range
        // is READREACH's). An Outer role must agree with the exact range.
        if role == Some(topo::ShellRole::Outer) {
            certified += 1;
            assert!(
                v_lo > 0.0,
                "an Outer role over an exact range that reaches zero"
            );
        }
        // And each f64 member at the box's corners and middle.
        for r in [r_lo, 0.5 * (r_lo + r_hi), r_hi] {
            for d in [d_lo, 0.5 * (d_lo + d_hi), d_hi] {
                let v = exact(r, d);
                assert!(
                    lo <= v + slack && v - slack <= hi,
                    "member ({r}, {d}): exact {v} outside the box's [{lo}, {hi}]"
                );
                if let Ok((_, (m_lo, m_hi))) = plate(r, d, tol) {
                    assert!(
                        m_lo <= v + slack && v - slack <= m_hi,
                        "member ({r}, {d}): its own bracket [{m_lo}, {m_hi}] misses {v}"
                    );
                }
            }
        }
    }
    assert!(certified >= 1, "no box certified an Outer role");
}
