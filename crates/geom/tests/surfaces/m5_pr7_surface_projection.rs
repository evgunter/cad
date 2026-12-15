//! M5 PR 7, substrate row: **surface** point inversion (NURBS Book
//! §6.1's surface half) — the certified foot points C2.1 requires for
//! the limb-1 residual of a rung-3 cache whose operand is a NURBS
//! surface (no implicit form, so "distance to the surface" has to be
//! *exhibited*, as the distance from a point of the surface).
//!
//! Rows: convergence + residual honesty on an interior foot; a planted
//! **wrong-sheet** seed that converges to a genuine stationary point
//! whose distance is large (the laundering attempt that must be
//! visible); a **domain-edge** foot clamped to the edge with its honest
//! distance; poison totality.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::num::NonZeroUsize;
use geom::NurbsSurface;
use geom_core::Point3;
use geom_core::spline::KnotVector;

/// A gently curved bicubic patch over `[0,1]²` in `(x, y)`, bulging in
/// `+z`: one sheet, no self-intersections, interior feet well posed.
fn bump_patch() -> NurbsSurface<f64> {
    let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
    let mut control = Vec::with_capacity(16);
    for iu in 0..4 {
        for iv in 0..4 {
            let x = iu as f64 / 3.0;
            let y = iv as f64 / 3.0;
            // A single interior bump: zero at the boundary ring.
            let z = 0.9 * (x * (1.0 - x)) * (y * (1.0 - y)) * 4.0;
            control.push(Point3::new(x, y, z));
        }
    }
    NurbsSurface::new(ku, kv, control, vec![1.0; 16]).unwrap()
}

/// A unit-radius **cylinder** patch (the exact §7.3 nine-point
/// rational-quadratic circle × a degree-1 height): every point off the
/// axis has exactly **two** stationary distance sheets — the near wall
/// and the far wall — both with vanishing orthogonality residuals and
/// distances differing by the diameter. The cleanest possible planted
/// wrong-sheet fixture.
fn cylinder_patch() -> NurbsSurface<f64> {
    let sqrt2_2 = core::f64::consts::FRAC_1_SQRT_2;
    let ku = KnotVector::clamped(
        vec![
            0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0,
        ],
        2,
    )
    .unwrap();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let ring = [
        (1.0, 0.0),
        (1.0, 1.0),
        (0.0, 1.0),
        (-1.0, 1.0),
        (-1.0, 0.0),
        (-1.0, -1.0),
        (0.0, -1.0),
        (1.0, -1.0),
        (1.0, 0.0),
    ];
    let ws = [1.0, sqrt2_2, 1.0, sqrt2_2, 1.0, sqrt2_2, 1.0, sqrt2_2, 1.0];
    let mut control = Vec::with_capacity(18);
    let mut weights = Vec::with_capacity(18);
    for (i, (cx, cy)) in ring.iter().enumerate() {
        control.push(Point3::new(*cx, *cy, 0.0));
        control.push(Point3::new(*cx, *cy, 1.0));
        weights.push(ws[i]);
        weights.push(ws[i]);
    }
    NurbsSurface::new(ku, kv, control, weights).unwrap()
}

#[test]
fn interior_foot_converges_with_honest_residuals() {
    let s = bump_patch();
    // A point straight above the crown of the bump.
    let p = Point3::new(0.5, 0.5, 3.0);
    let pr = s.project(p).unwrap();
    // The nearest point is the crown itself.
    assert!((pr.u - 0.5).abs() < 1e-6, "u = {}", pr.u);
    assert!((pr.v - 0.5).abs() < 1e-6, "v = {}", pr.v);
    // Both orthogonality conditions converged to (near) zero …
    let j = s.ders(pr.u, pr.v);
    let r = j.point - p;
    assert!(j.du.dot(r).abs() < 1e-9, "{pr:?}");
    assert!(j.dv.dot(r).abs() < 1e-9, "{pr:?}");
    // … and the distance is the honest one, not zero.
    let expect = (p - pr.foot).norm();
    assert!((pr.distance - expect).abs() < 1e-12, "{pr:?}");
    assert!(pr.distance > 2.0, "{pr:?}");
}

#[test]
fn projection_residual_matches_a_recomputation_from_the_reported_foot() {
    // The foot and the distance must agree with the reported `(u, v)`:
    // a consumer bands the carried distance, so a struct whose fields
    // disagreed with its own `(u, v)` would be a laundering channel all
    // by itself.
    let s = bump_patch();
    for &(px, py, pz) in &[(0.2, 0.7, 1.0), (0.9, 0.1, -0.5), (0.45, 0.55, 0.2)] {
        let p = Point3::new(px, py, pz);
        let pr = s.project(p).unwrap();
        let j = s.ders(pr.u, pr.v);
        let r = j.point - p;
        assert!((pr.foot - j.point).norm() < 1e-15, "{pr:?}");
        assert!((pr.distance - r.norm()).abs() < 1e-15, "{pr:?}");
    }
}

#[test]
fn a_wrong_sheet_seed_is_visible_in_the_distance_not_the_orthogonality() {
    // C2 limb 1: the distance is the residual, and any surface point
    // bounds it from above, so a far-sheet foot reads too far, never too near.
    let s = cylinder_patch();
    // Off-axis inside the cylinder: near wall at 0.8, far wall at 1.2.
    let p = Point3::new(0.2, 0.0, 0.5);
    let good = s.project(p).unwrap();
    assert!((good.distance - 0.8).abs() < 1e-9, "near wall: {good:?}");
    // Seed on the FAR wall (u = 0.5 is the θ = π quarter-point).
    let bad = s.project_from_seed(p, 0.5, 0.5).unwrap();
    assert!(
        (bad.distance - 1.2).abs() < 1e-9,
        "the planted seed did not stay on the far wall: {bad:?}"
    );
    // The far foot is a genuine stationary point: both orthogonality
    // conditions hold there, so orthogonality ALONE would accept it as
    // a certified foot — and a cache lying 0.4 m off the surface would
    // then certify. Only the distance exposes it.
    let j = s.ders(bad.u, bad.v);
    let r = j.point - p;
    assert!(
        j.du.dot(r).abs() < 1e-9 && j.dv.dot(r).abs() < 1e-9,
        "expected a converged far stationary point, got {bad:?}"
    );
    assert!(bad.distance > good.distance + 0.39, "{bad:?} vs {good:?}");
}

#[test]
fn a_domain_edge_foot_clamps_to_the_edge_with_its_honest_distance() {
    let s = bump_patch();
    // Far off the u = 0 edge: the true nearest point is on the
    // boundary, where the gradient does not vanish.
    let p = Point3::new(-4.0, 0.5, 0.0);
    let pr = s.project(p).unwrap();
    assert!(pr.u <= 0.0, "clamped to u = 0: {pr:?}");
    // The bump vanishes on the boundary ring, so the u = 0 edge is the
    // segment x = z = 0 with y = v, and the exact foot is (0, 0.5, 0).
    assert!((pr.distance - 4.0).abs() < 1e-9, "{pr:?}");
    assert!((pr.v - 0.5).abs() < 1e-6, "{pr:?}");
}

#[test]
fn poison_input_refuses_typed_and_never_panics() {
    let s = bump_patch();
    let bad = s.project(Point3::new(f64::NAN, 0.0, 0.0));
    let e = bad.expect_err("NaN converges nowhere");
    assert!(
        e.nearest_distance.is_nan(),
        "poison holds no nearest iterate: {e:?}"
    );
    // The Display carries the diagnosis without pretending to a foot.
    let msg = format!("{e}");
    assert!(msg.contains("surface projection stopped short"), "{msg}");
}

#[test]
fn seeding_is_bit_deterministic() {
    let s = bump_patch();
    let p = Point3::new(0.31, 0.72, 1.4);
    let a = s.project_seed(p);
    let b = s.project_seed(p);
    assert_eq!(a.0.to_bits(), b.0.to_bits());
    assert_eq!(a.1.to_bits(), b.1.to_bits());
    let pa = s.project(p).unwrap();
    let pb = s.project(p).unwrap();
    assert_eq!(pa.u.to_bits(), pb.u.to_bits());
    assert_eq!(pa.distance.to_bits(), pb.distance.to_bits());
}

/// An **overflowing residual refuses**, and the inputs that produce
/// one are all finite — the surface half of
/// `tests/curves/projection.rs`'s overflow row.
///
/// The two rows are not two facts. They pin **one** property of a
/// shared helper: `crate::projection_policy::mid` is `x + ½(x − x)`, the
/// identity on every finite `x` and **NaN at ±∞**, and that
/// non-totality is *load-bearing at every caller* — it is what turns an
/// overflowed residual into the typed refusal instead of a converged
/// foot at infinite distance. `mid` has exactly two callers, this half
/// and the curve half, and each now has a row. Making `mid` total at
/// ±∞ turns **both** red; before this row it turned one red and changed
/// the other's certified path in silence.
///
/// `NurbsSurface::new` validates counts and weight positivity, never
/// coordinate magnitude, so a control net at 1e200 is a legal surface
/// reachable through the public door, and its squared distance to a
/// point at the origin overflows.
#[test]
fn an_overflowing_residual_refuses_rather_than_reporting_an_infinite_foot() {
    let huge = 1.0e200;
    let ku = KnotVector::unit_segment(NonZeroUsize::MIN);
    let kv = KnotVector::unit_segment(NonZeroUsize::MIN);
    // A bilinear patch, every corner at ~1e200.
    let control = vec![
        Point3::new(huge, huge, huge),
        Point3::new(huge, 2.0 * huge, huge),
        Point3::new(2.0 * huge, huge, huge),
        Point3::new(2.0 * huge, 2.0 * huge, huge),
    ];
    let s = NurbsSurface::new(ku, kv, control, vec![1.0; 4])
        .expect("a bilinear patch with unit weights is a valid surface");

    // Finite inputs throughout: the net's own coordinates and the query
    // point are all representable.
    assert!(
        s.control()
            .iter()
            .all(|p| p.x.is_finite() && p.y.is_finite() && p.z.is_finite())
    );
    let p = Point3::new(0.0, 0.0, 0.0);
    assert!(p.x.is_finite() && p.y.is_finite() && p.z.is_finite());

    // The residual itself is what overflows. Asserted BEFORE the
    // refusal: a fixture that stopped reaching its own precondition
    // would otherwise pass for the wrong reason.
    let d = s.eval(0.0, 0.0) - p;
    assert!(d.dot(d).is_infinite(), "the fixture must overflow");

    match s.project(p) {
        Err(e) => {
            assert!(
                e.nearest_distance.is_nan() && s.stopped_at(p, &e).is_none(),
                "an overflowed residual holds no nearest iterate: {e:?}"
            );
        }
        Ok(pr) => panic!("an overflowed residual was reported as a foot point: {pr:?}"),
    }
}

/// The foot is a function of the query point only through the selected
/// parameters, which a numerical search produced: at `Sym<f64>`, with
/// the query point's `z` a parameter, the foot and its distance carry
/// them as unknowns and so re-value to no claim at all, never to the
/// foot of the stale parameters. The crown query takes the cosine exit
/// and the one off the `u = 0` edge the stagnation exit.
///
/// The carrier is built inside the session: `revalue` answers `None`
/// for a node the session never interned, so a carrier built outside it
/// would pass this row on any code. The control (a point of the same
/// carrier at constant parameters re-values to a number) holds that.
#[test]
fn selected_parameters_enter_the_foot_as_unknowns() {
    use geom_core::sym::revalue::revalue;
    use geom_core::sym::with_session;
    use geom_core::{ParamSymbol, Real, Sym, SymBudget};
    type S = Sym<f64>;
    let lift = ParamSymbol::new(1);
    let budget = SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    for (label, (x, y, z)) in [
        ("crown foot", (0.5, 0.5, 2.0)),
        ("clamped edge", (-4.0, 0.5, 0.0)),
    ] {
        let ((control, revalued), _) = with_session(budget, || {
            let s = bump_patch().map_scalar(S::from_f64);
            let p = Point3::new(
                S::from_f64(x),
                S::from_f64(y),
                S::from_f64(z) + S::param(lift, 0.0),
            );
            let pr = s.project(p).unwrap();
            let at = |_: ParamSymbol| Some(0.25);
            (
                revalue(s.eval(S::from_f64(0.5), S::from_f64(0.5)).z.node(), &at),
                (
                    revalue(pr.foot.z.node(), &at),
                    revalue(pr.distance.node(), &at),
                ),
            )
        });
        assert!(
            control.is_some(),
            "{label}: the carrier's own nodes re-value, so a None below is the parameters'"
        );
        assert_eq!(
            revalued,
            (None, None),
            "{label}: the foot and its distance re-value through unknowns, not constant parameters"
        );
    }
}

/// The `Opaque` unknowns the profiled sessions minted.
fn opaques(profile: &geom_core::sym::profile::SymProfile) -> u64 {
    profile.opaque_ids.iter().map(|s| s.len() as u64).sum()
}

/// The seeding sweep's samples feed only `mid` comparisons, so no
/// payload carries them; each still enters `T` as its own unknown, which
/// the session profile counts at the session's end. The sweep mints one
/// per `u` row and one per sample; each Newton pass mints two for its
/// jet, and the foot is a pass's jet: the crown settles on the cosine at
/// the pass after its last step, the clamped edge on the zero step of
/// its last pass. The step is a length decided at `f64` and mints none.
#[test]
fn the_sweep_and_the_newton_jets_mint_their_unknowns() {
    use geom::PROJECT_SEEDS_PER_SPAN;
    use geom_core::sym::profile::{start_profile, take_profile};
    use geom_core::sym::with_session;
    use geom_core::{Real, Sym, SymBudget};
    type S = Sym<f64>;
    let budget = SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    let point =
        |(x, y, z): (f64, f64, f64)| Point3::new(S::from_f64(x), S::from_f64(y), S::from_f64(z));
    start_profile();
    let _ = with_session(budget, || {
        bump_patch()
            .map_scalar(S::from_f64)
            .project_seed(point((0.5, 0.5, 2.0)))
    });
    let n = PROJECT_SEEDS_PER_SPAN as u64;
    assert_eq!(
        opaques(&take_profile()),
        n + n * n,
        "the bump is one window: one unknown per u row and one per sample"
    );
    for (label, q, passes_past_steps) in [
        ("crown foot", (0.5, 0.5, 2.0), 1),
        ("clamped edge", (-4.0, 0.5, 0.0), 0),
    ] {
        start_profile();
        let (iterations, _) = with_session(budget, || {
            let s = bump_patch().map_scalar(S::from_f64);
            s.project(point(q)).unwrap().iterations
        });
        let atoms = opaques(&take_profile());
        assert!(iterations > 0, "{label}: the fixture takes a Newton step");
        assert_eq!(
            atoms,
            n + n * n + 2 * (iterations as u64 + passes_past_steps),
            "{label}: the sweep's samples and every pass's jet are unknowns"
        );
    }
}

/// **A point on a surface a kilometre out stops on its own iterates.**
/// The bump moved to `(1000, −1000, 500)`, projected from points of its
/// own at nine places: one float spacing there is past 1e-13 m, so the
/// cosine reads rounding and the run settles on an exact zero step or
/// stops short at a cycle or the budget. Every run hands back a foot
/// within 1e-11 m of its point — settled, or the nearest iterate of a run
/// that stopped short — and the row asserts that some run did stop
/// short, so the stopped path is read. Red against a run refused with no
/// iterate handed back, and against a nearest iterate that is not the
/// nearest.
#[test]
fn a_point_on_a_far_surface_stops_with_its_nearest_iterate_on_it() {
    use geom::ProjectionStop;
    let near = bump_patch();
    let far = near.map_points(|p| Point3::new(p.x + 1000.0, p.y - 1000.0, p.z + 500.0));
    let mut stopped = 0usize;
    for (u, v) in
        (1..=3).flat_map(|i| (1..=3).map(move |j| (0.25 * f64::from(i), 0.25 * f64::from(j))))
    {
        let p = far.eval(u, v);
        let foot = match far.project(p) {
            Ok(foot) => foot,
            Err(short) => {
                stopped += 1;
                assert!(
                    matches!(short.stop, ProjectionStop::Cycle | ProjectionStop::Budget),
                    "({u}, {v}): a far run stops on its iterates: {short:?}"
                );
                let foot = far
                    .stopped_at(p, &short)
                    .expect("a stopped run holds an iterate");
                assert!(
                    foot.distance.to_bits() == short.nearest_distance.to_bits(),
                    "({u}, {v}): the foot handed back is the nearest iterate: {foot:?} {short:?}"
                );
                foot
            }
        };
        assert!(foot.distance <= 1e-11, "({u}, {v}): {foot:?}");
    }
    assert!(stopped > 0, "some far run stops short of its cosine");
}
