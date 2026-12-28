//! **A loft of one arc twice does not say at `Interval` that its weights
//! are one**, where an arc's weight is an interval and two equal ones may
//! be two weights (`geom::NurbsSurface::weights_constant`;
//! `work/lathe/a-loft-of-one-arc-twice-does-not-know-its-weights-are-one.md`).
//! What reads it here is the move of a cap: it holds where the wall
//! translates along the cap's normal. The section is [`chain`], three lines
//! and an arc.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::chain;
use geom::Surface;
use geom_core::{CertifiedBounds, Interval, Tol, WorkAllowance};
use sweep::Lofted;
use sweep::test_support::{lift_places, lift_sections, loft_body_construction, stacked_at};
use topo::{AtRestPolicy, Body};

fn tol() -> Tol {
    Tol::witness()
}

fn lofted<T: AtRestPolicy>() -> Lofted<T, Body<T>> {
    let sections = lift_sections::<T>(&[chain(1.0), chain(1.0)]);
    let places = lift_places::<T>(&stacked_at(&[0.0, 1.0]), tol());
    let matching = sweep::LoftMatch::InOrder;
    loft_body_construction(&sections, &places, &matching, 1, tol())
        .unwrap_or_else(|e| panic!("the arc lofts: {e:?}"))
}

/// `(weights are numbers, constant along v)` of each wall of `of`.
fn says<T: AtRestPolicy + geom_core::spline::SpanLocate>(
    of: &Lofted<T, Body<T>>,
) -> Vec<(bool, bool)> {
    let body = &of.body;
    let surfaces = body.faces().map(|(face, _)| body.face_surface(face));
    surfaces
        .filter_map(|surface| match surface {
            Ok(Surface::Nurbs(wall)) => {
                Some((wall.point_weights().is_some(), wall.weights_constant().v))
            }
            _ => None,
        })
        .collect()
}

/// The top cap moved by `d`, tier 3 asked of what it leaves with its rows
/// completed.
fn moved<T: AtRestPolicy + topo::CertifiedPolicy + CertifiedBounds>(
    of: Lofted<T, Body<T>>,
    d: f64,
) -> Result<(), String> {
    let Lofted { mut body, top, .. } = of;
    let d = T::from_f64(d);
    topo::replace_face_offset(&mut body, top, d, tol(), WorkAllowance::ONE)
        .map_err(|e| format!("{e:?}"))?;
    let body = topo::test_support::completed(body, tol()).map_err(|e| format!("rows: {e:?}"))?;
    topo::validate_geometric(&body, tol()).map_err(|e| format!("tier 3: {e:?}"))
}

/// **A loft's sections are two profiles, though they hold equal brackets**,
/// so the wall between their arcs does not say that its weights are one
/// column, and the same cap refuses at `Interval`
/// (`work/lathe/a-loft-of-one-arc-twice-does-not-know-its-weights-are-one.md`).
/// When that row closes, this asks for the move, which at the least ε
/// meets
/// `work/pcert/a-moved-arc-caps-edge-residual-is-wider-than-the-least-eps-at-interval.md`.
#[test]
fn a_lofted_arc_prisms_cap_does_not_move_at_interval_yet() {
    assert_eq!(moved(lofted::<f64>(), -0.05), Ok(()));
    let walls = says(&lofted::<Interval>());
    assert!(walls.contains(&(false, false)), "{walls:?}");
    let got = moved(lofted::<Interval>(), -0.05);
    assert!(
        got.as_ref()
            .is_err_and(|e| e.contains("NurbsLaneUnsupported")),
        "{got:?}"
    );
}
