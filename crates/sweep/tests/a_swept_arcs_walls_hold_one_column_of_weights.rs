//! **A path sweep puts one profile on every station, so its walls hold one
//! row of weights throughout**, and say so at `Interval`, where an arc's
//! weight is an interval and two equal ones may be two weights
//! (`geom::NurbsSurface::weights_constant`). What reads it here is the move
//! of a cap: it holds where the wall translates along the cap's normal. The
//! section is [`chain`], three lines and an arc.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::{chain, normal_start_place};
use geom::{NurbsCurve3, Surface};
use geom_core::spline::KnotVector;
use geom_core::{CertifiedBounds, Interval, Point3, Tol, WorkAllowance};
use profile::SketchPlane;
use sweep::Lofted;
use sweep::test_support::{
    elbow_path, lift_places, lift_sections, loft_body_construction, stacked_at,
    sweep_body_construction,
};
use topo::{AtRestPolicy, Body};

fn tol() -> Tol {
    Tol::witness()
}

/// A unit straight up.
fn straight() -> NurbsCurve3<f64> {
    let knots = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let ends = [0.0, 1.0].map(|z| Point3::new(0.0, 0.0, z)).to_vec();
    NurbsCurve3::new(knots, ends, vec![1.0; 2]).unwrap()
}

fn swept<T: AtRestPolicy>(
    path: &NurbsCurve3<f64>,
    stations: usize,
    v_degree: usize,
) -> Lofted<T, Body<T>> {
    let place: SketchPlane<T> = lift_places(&[normal_start_place(path)], tol())[0];
    let section = &lift_sections::<T>(&[chain(1.0)])[0];
    sweep_body_construction(section, place, path, stations, v_degree, tol())
        .unwrap_or_else(|e| panic!("the arc sweeps: {e:?}"))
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

/// **Every wall of a swept arc says that its weights do not change along the
/// path**, whether it is written slab by slab or solved through every
/// station. *Breaks if* the sweep does not state its one row, or either way
/// of writing a wall drops it.
#[test]
fn a_swept_arcs_walls_say_that_their_weights_are_one_column() {
    let (up, elbow) = (straight(), elbow_path());
    for (path, stations, v_degree) in [(&up, 2, 1), (&up, 3, 1), (&elbow, 5, 2)] {
        let walls = says(&swept::<Interval>(path, stations, v_degree));
        assert!(
            walls.iter().any(|(numbers, _)| !numbers),
            "an arc's weight is an interval: {walls:?}"
        );
        assert!(
            walls.iter().all(|&(_, one)| one),
            "{stations} stations at v-degree {v_degree}: {walls:?}"
        );
    }
}

/// The top cap moved by `d`, tier 3 asked of what it leaves with its rows
/// completed.
fn moved<T: AtRestPolicy + topo::CertifiedPolicy + CertifiedBounds>(
    of: Lofted<T, Body<T>>,
    d: f64,
) -> Result<(), String> {
    let Lofted { mut body, top, .. } = of;
    let d = T::from_f64(d);
    topo::replace_face_offset(&mut body, top.cap().unwrap(), d, tol(), WorkAllowance::ONE)
        .map_err(|e| format!("{e:?}"))?;
    let body = topo::test_support::completed(body, tol()).map_err(|e| format!("rows: {e:?}"))?;
    topo::validate_geometric(&body, tol()).map_err(|e| format!("tier 3: {e:?}"))
}

/// **The cap of a swept arc prism moves in at `Interval` as it does at
/// `f64`.** *Breaks if* the wall does not say that its weights are one
/// column.
#[test]
fn a_swept_arc_prisms_cap_moves_in_at_interval() {
    assert_eq!(moved(swept::<f64>(&straight(), 2, 1), -0.05), Ok(()));
    // Pinned at the least ε, where the moved cap's edge against the arc's
    // wall is measured in an enclosure of a few 1e-12, past the band's zero
    // (`work/pcert/a-moved-arc-caps-edge-residual-is-wider-than-the-least-eps-at-interval.md`).
    test_utils::pinned_red::row(
        tol().eps(),
        &[test_utils::least_eps()],
        "the moved cap's rows at Interval",
        &[
            "rows: [Pcurve { finding: Certify {",
            "Escalated { check: GeneralLane",
            "Enclosure { lo: 0.0, hi: ",
            "geom_brep::EnvelopeRead::MapResidual",
        ],
        || assert_eq!(moved(swept::<Interval>(&straight(), 2, 1), -0.05), Ok(())),
    );
}

/// **A loft's sections are two profiles, though they hold equal brackets**,
/// so the wall between their arcs does not say that its weights are one
/// column, and the same cap refuses at `Interval`
/// (`work/lathe/a-loft-of-one-arc-twice-does-not-know-its-weights-are-one.md`).
/// When that row closes, this asks for the move.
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
