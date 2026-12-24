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
    let pr = s.project(p).best.unwrap();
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
        let pr = s.project(p).best.unwrap();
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
    let good = s.project(p).best.unwrap();
    assert!((good.distance - 0.8).abs() < 1e-9, "near wall: {good:?}");
    // Seed on the FAR wall (u = 0.5 is the θ = π quarter-point).
    let bad = s.project_from_seed(p, 0.5, 0.5).best.unwrap();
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

/// **A seed a hair off its point's own parameters steps to them and
/// stays.** A point of the bump, projected from a seed `5e-14` along the
/// chart from its own parameters: the run stops on a zero step within a
/// few iterations, at the point's own parameters to rounding and at its
/// distance to rounding. The projection holds no coincidence threshold,
/// so the seed is never taken as the foot as it stands.
///
/// Red against: a seed within a threshold of its point taken as the
/// foot with no step (the foot `5e-14` off in the chart, the offset a
/// caller that follows feet by continuation inherits), and a run that
/// wanders off a point it starts beside.
#[test]
fn a_seed_a_hair_off_its_point_steps_to_its_own_parameters() {
    let s = bump_patch();
    let (u, v) = (0.37, 0.61);
    let p = s.eval(u, v);
    let run = s.project_from_seed(p, u + 5e-14, v);
    let foot = run.best.unwrap_or_else(|| panic!("a foot: {run:?}"));
    assert_eq!(run.stop, geom::ProjectionStop::Zero, "{run:?}");
    assert!(run.iterations <= 3, "a few steps: {run:?}");
    assert!(
        (foot.u - u).abs() <= 1e-15 && (foot.v - v).abs() <= 1e-15,
        "the foot is the point's own: off by ({:e}, {:e})",
        foot.u - u,
        foot.v - v
    );
    assert!(foot.distance <= 1e-15, "{run:?}");
}

#[test]
fn a_domain_edge_foot_clamps_to_the_edge_with_its_honest_distance() {
    let s = bump_patch();
    // Far off the u = 0 edge: the true nearest point is on the
    // boundary, where the gradient does not vanish.
    let p = Point3::new(-4.0, 0.5, 0.0);
    let pr = s.project(p).best.unwrap();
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
    assert!(bad.best.is_none(), "poison holds no best iterate: {bad:?}");
    // The stop carries the diagnosis without pretending to a foot.
    assert_eq!(bad.stop, geom::ProjectionStop::Degenerate, "{bad:?}");
}

#[test]
fn seeding_is_bit_deterministic() {
    let s = bump_patch();
    let p = Point3::new(0.31, 0.72, 1.4);
    let a = s.project_seed(p);
    let b = s.project_seed(p);
    assert_eq!(a.0.to_bits(), b.0.to_bits());
    assert_eq!(a.1.to_bits(), b.1.to_bits());
    let pa = s.project(p).best.unwrap();
    let pb = s.project(p).best.unwrap();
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
/// overflowed residual into a run that holds no iterate instead of a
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

    let run = s.project(p);
    assert!(
        run.best.is_none(),
        "an overflowed residual holds no best iterate: {run:?}"
    );
}

/// The foot is a function of the query point only through the selected
/// parameters, which a numerical search produced: at `Sym<f64>`, with
/// the query point's `z` a parameter, the foot and its distance carry
/// them as unknowns and so re-value to no claim at all, never to the
/// foot of the stale parameters. The crown query is an interior run and
/// the one off the `u = 0` edge a clamped one.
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
            let s = bump_patch().fixture_at(S::from_f64);
            let p = Point3::new(
                S::from_f64(x),
                S::from_f64(y),
                S::from_f64(z) + S::param(lift, 0.0),
            );
            let pr = s.project(p).best.unwrap();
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
/// jet, one pass a step, and the best iterate two more where it is read
/// at the end. A run pressed against a side reads the net's points on that
/// side and on the opposite one, two more each. It is run again from there
/// where the point is no nearer than the two sides are to each other, one
/// unit on the bump: from `4` past a side and not from `0.4`. The step is a length
/// decided at `f64` and mints none.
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
            .fixture_at(S::from_f64)
            .project_seed(point((0.5, 0.5, 2.0)))
    });
    let n = PROJECT_SEEDS_PER_SPAN as u64;
    assert_eq!(
        opaques(&take_profile()),
        n + n * n,
        "the bump is one window: one unknown per u row and one per sample"
    );
    for (label, q, sides_read, rerun_from) in [
        ("crown foot", (0.5, 0.5, 2.0), 0, None),
        ("past a side", (-0.4, 0.5, 0.0), 2, None),
        ("far past it", (-4.0, 0.5, 0.0), 2, Some((1.0, 0.5))),
    ] {
        start_profile();
        let (steps, _) = with_session(budget, || {
            let s = bump_patch().fixture_at(S::from_f64);
            let q = point(q);
            let seed = s.project_seed(q);
            s.project_across(q, seed, [true; 2]).0.iterations
        });
        let atoms = opaques(&take_profile());
        assert!(steps > 0, "{label}: the fixture takes a Newton step");
        let rerun = rerun_from.map_or(0, |(u, v)| {
            let q = Point3::new(q.0, q.1, q.2);
            bump_patch().project_from_seed(q, u, v).iterations as u64 + 1
        });
        assert_eq!(
            atoms,
            n + n * n + 2 * (steps as u64 + 1 + sides_read + rerun),
            "{label}: the sweep's samples and every pass's jet are unknowns"
        );
    }
}

/// **A point on a surface a kilometre out ends at its foot.** The bump
/// moved to `(1000, −1000, 500)`, projected from points of its own at
/// nine places. The residual is formed locally, so the run reads the
/// patch's own rounding and not the coordinates': every run ends on its
/// own progress well inside its budget, at an iterate within 1e-12 m of
/// its point whose along-surface residuals are as small. Red against
/// the residual formed in world coordinates, where these runs wander for
/// the whole budget.
#[test]
fn a_point_on_a_far_surface_ends_at_its_own_foot() {
    use geom::ProjectionStop;
    let near = bump_patch();
    let far = near.map_points(|p| Point3::new(p.x + 1000.0, p.y - 1000.0, p.z + 500.0));
    for (u, v) in
        (1..=3).flat_map(|i| (1..=3).map(move |j| (0.25 * f64::from(i), 0.25 * f64::from(j))))
    {
        let p = far.eval(u, v);
        let run = far.project(p);
        assert!(run.stop != ProjectionStop::Budget, "({u}, {v}): {run:?}");
        let best = run
            .best
            .expect("a run from a point of the patch holds an iterate");
        assert!(best.distance <= 1e-12, "({u}, {v}): {run:?}");
        for along in best.along {
            assert!(along.value().abs() <= 1e-12, "({u}, {v}): {run:?}");
        }
    }
}

/// **A point beside a closed net's seam has its own foot, on either side of
/// it**, whichever channel closes: on the unit cylinder at azimuth `a` and
/// radius `1.1`, the point of the wall at `a`, a tenth of a metre off.
///
/// *Breaks if* a run pressed against the seam stops there
/// (`PROJECT_MUTANT=stop-at-the-seam`): the seeding sweep's first least at the
/// seam is its low side, so every point just below it has its foot on it.
#[test]
fn a_point_beside_a_seam_has_its_foot_on_either_side_of_it() {
    let wall = cylinder_patch();
    let (lo, hi) = (0.0, 1.0);
    for (closed, net) in [("u", wall.clone()), ("v", wall.transposed())] {
        for a in [1e-6, 1e-3, 0.01, 0.05] {
            for a in [a, -a] {
                let (y, x) = f64::sin_cos(a);
                let p = Point3::new(1.1 * x, 1.1 * y, 0.5);
                let foot = net.project(p).best.unwrap();
                let at = if closed == "u" { foot.u } else { foot.v };
                assert!(
                    (foot.distance - 0.1).abs() < 1e-12,
                    "{closed}, {a}: {:e} off at {at}",
                    foot.distance
                );
                assert_eq!(at < 0.5, a > 0.0, "{closed}, {a}: at {at}");
                assert!(lo < at && at < hi, "{closed}, {a}: at {at}");
            }
        }
    }
}

/// The ring `points` extruded along `z`, unit weights where `weights` is
/// empty.
fn extruded(
    points: &[(f64, f64)],
    degree: usize,
    inner: &[f64],
    weights: &[f64],
) -> NurbsSurface<f64> {
    let ends = |k: f64| vec![k; degree + 1];
    let knots = [ends(0.0), inner.to_vec(), ends(1.0)].concat();
    let weight = |i: usize| weights.get(i).copied().unwrap_or(1.0);
    NurbsSurface::new(
        KnotVector::clamped(knots, degree).unwrap(),
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        points
            .iter()
            .flat_map(|&(x, y)| [0.0, 1.0].map(|z| Point3::new(x, y, z)))
            .collect(),
        (0..points.len()).flat_map(|i| [weight(i); 2]).collect(),
    )
    .unwrap()
}

/// A teardrop closed at a crease of `angle` degrees inside, an aerofoil's
/// trailing edge.
fn teardrop(angle: f64) -> [(f64, f64); 9] {
    let (y, x) = (angle.to_radians() / 2.0).sin_cos();
    [
        (0.0, 0.0),
        (x, y),
        (2.0, 0.8),
        (3.0, 0.8),
        (3.6, 0.0),
        (3.0, -0.8),
        (2.0, -0.8),
        (x, -y),
        (0.0, 0.0),
    ]
}

/// The points at `lift` off `wall`'s places in `u`, at the middle of its
/// height, whose foot is farther than the nearest of 500 places and than
/// the lift itself, by more than `slack` of it, or on another parameter for
/// a point of the wall.
fn missed(wall: &NurbsSurface<f64>, at: &[f64], lifts: &[f64], slack: f64) -> Vec<String> {
    let places: Vec<_> = (0..=500)
        .map(|k| wall.eval(f64::from(k) / 500.0, 0.5))
        .collect();
    let mut out = Vec::new();
    for (closed, net) in [("u", wall.clone()), ("v", wall.transposed())] {
        for (&at, &lift) in at.iter().flat_map(|at| lifts.iter().map(move |l| (at, l))) {
            let j = wall.ders(at, 0.5);
            let n = Point3::new(j.du.y, -j.du.x, 0.0) - Point3::origin();
            let p = j.point + n * (lift / n.norm());
            let foot = net.project(p).best.unwrap();
            let u = if closed == "u" { foot.u } else { foot.v };
            let least = places
                .iter()
                .map(|q| q.distance(p))
                .fold(lift.abs(), f64::min);
            let off = foot.distance > least * (1.0 + slack) + 1e-14;
            if off || (lift == 0.0 && (u - at).abs() > 1e-9) {
                out.push(format!(
                    "{closed} at {at} off {lift}: {u}, {:e} not {least:e}",
                    foot.distance
                ));
            }
        }
    }
    out
}

/// The places read beside a seam, on both sides of it.
fn beside_a_seam() -> Vec<f64> {
    [1e-3, 0.01, 0.05, 0.1]
        .into_iter()
        .flat_map(|off| [off, 1.0 - off])
        .collect()
}

/// **At a seam that is a crease the foot is on the nearer branch**, on the
/// wall and off it, whichever way a run goes from the seam.
/// *Breaks if* a run that starts on a side and leaves it isn't run from the
/// opposite one.
#[test]
fn a_point_beside_a_creased_seam_has_its_foot_on_the_nearer_branch() {
    let inner: Vec<f64> = (1..7).map(|k| f64::from(k) / 7.0).collect();
    for angle in [5.0, 20.0, 80.0] {
        let wall = extruded(&teardrop(angle), 2, &inner, &[]);
        let wrong = missed(&wall, &beside_a_seam(), &[0.0, 0.02, -0.02, 0.1, -0.1], 0.0);
        assert!(wrong.is_empty(), "{angle} degrees:\n{}", wrong.join("\n"));
    }
}

/// **A point of a wall has its foot at itself, whatever the wall's
/// parametrisation**, and one within some band of it a foot as near: at
/// half, nine tenths and eleven tenths of the run's ε off, and a hundredth
/// of the wall's size off. Farther, the foot is the nearest to a
/// hundredth. A cubic wall whose weights and knots change its speed many
/// times over beside the seam, where Newton steps the wrong way, the same
/// wall left open, and a unit
/// sphere beside the side collapsed at its pole.
/// *Breaks if* the surface isn't asked for a nearer foot than the first.
#[test]
fn a_point_of_a_wall_has_its_foot_at_itself() {
    let weights = [1.0, 3.0, 0.4, 2.0, 0.7, 5.0, 0.3, 1.0, 1.0];
    let beside = [0.003, 0.01, 0.05, 0.95, 0.98, 0.99, 0.995];
    let eps = geom_core::Tol::witness().eps();
    let near = [0.0, 0.5, -0.9, 1.1].map(|share| share * eps);
    let inner: Vec<f64> = (1..7).map(|k| f64::from(k) / 7.0).collect();
    let creased = extruded(&teardrop(20.0), 2, &inner, &[]);
    let wrong = missed(&creased, &beside, &near, 0.0);
    assert!(wrong.is_empty(), "the creased wall:\n{}", wrong.join("\n"));
    for angle in [20.0, 180.0] {
        let wall = extruded(&teardrop(angle), 3, &[0.07, 0.2, 0.55, 0.57, 0.6], &weights);
        let mut wrong = missed(&wall, &beside, &near, 0.0);
        wrong.extend(missed(&wall, &beside, &[0.02], 0.0));
        wrong.extend(missed(&wall, &beside, &[0.1, -0.3], 1.0 / 99.0));
        assert!(wrong.is_empty(), "{angle} degrees:\n{}", wrong.join("\n"));
    }
    let ring = teardrop(180.0);
    let open = extruded(&ring[..8], 3, &[0.2, 0.55, 0.57, 0.6], &weights[..8]);
    let wrong = missed(&open, &beside, &near, 0.0);
    assert!(wrong.is_empty(), "the open wall:\n{}", wrong.join("\n"));
    let sphere = unit_sphere();
    for v in [0.013, 0.987] {
        for u in [0.0, 0.3] {
            let foot = sphere.project(sphere.eval(u, v)).best.unwrap();
            assert!(foot.distance < 1e-12, "({u}, {v}): {:e} off", foot.distance);
        }
    }
}

/// A net of `3 × 4` points one apart, `heights` over them, quadratic both
/// ways.
fn hills(heights: [f64; 12]) -> NurbsSurface<f64> {
    let knots = |inner: &[f64]| {
        let all = [&[0.0; 3][..], inner, &[1.0; 3][..]].concat();
        KnotVector::clamped(all, 2).unwrap()
    };
    let at = |i: u32| Point3::new(f64::from(i / 4), f64::from(i % 4), heights[i as usize]);
    NurbsSurface::new(
        knots(&[]),
        knots(&[0.5]),
        (0..12).map(at).collect(),
        vec![1.0; 12],
    )
    .unwrap()
}

/// **What a run carried past a side is kept for**, and what it counts.
///
/// - One that comes back to the side it left isn't kept, though it's nearer
///   there: counted, its foot would stand a domain length off the surface.
/// - A ring that closes only to a step is carried across it to the side
///   that is nearer, though the point is nearer than the step is high.
/// - The second run starts beside the first one's end, not beside the seed.
/// - Of two feet as near, the first is kept, and nothing is carried.
#[test]
fn a_run_past_a_side_is_kept_where_it_is_nearer_and_counted() {
    let across = |net: &NurbsSurface<f64>, p, seed| {
        let (run, carried) = net.project_across(p, seed, [true; 2]);
        (run.best.unwrap(), carried)
    };
    let net = hills([
        -2.0, 1.0, 3.0, -1.0, -2.0, 1.0, 2.0, 4.0, 4.0, -2.0, 3.0, -4.0,
    ]);
    let p = Point3::new(-7.0, 0.5, -3.0);
    let first = net.project_from_seed(p, 0.0, 0.5).best.unwrap();
    let round = net.project_from_seed(p, 1.0, first.v).best.unwrap();
    assert!(first.u == 0.0 && round.u == 0.0 && round.distance < first.distance - 1.0);
    let (foot, carried) = across(&net, p, (0.0, 0.5));
    assert_eq!((foot.v, carried), (first.v, [0; 2]), "round the net");

    let step = 0.1;
    let mut ring = teardrop(180.0);
    for (at, share) in [(6, 0.0), (7, 1.0), (8, 1.0)] {
        ring[at].0 -= share * step;
    }
    let stepped = extruded(&ring, 2, &[0.15, 0.3, 0.45, 0.55, 0.7, 0.85], &[]);
    let p = Point3::new(-0.8 * step, -0.02, 0.5);
    let (foot, carried) = across(&stepped, p, (0.0, 0.5));
    let gap = stepped.eval(0.0, 0.5).distance(stepped.eval(1.0, 0.5));
    let near_side = stepped.eval(0.0, 0.5).distance(p);
    assert!(near_side < gap, "the step is higher than the point is off");
    assert_eq!(carried, [-1, 0], "over the step");
    assert!(foot.u > 0.9 && foot.distance < 0.5 * near_side);

    let net = hills([
        -1.0, 0.0, -4.0, 4.0, -3.0, -2.0, -3.0, 4.0, 1.0, 4.0, 1.0, 0.0,
    ]);
    let p = Point3::new(0.0, 1.5, 2.0);
    let first = net.project_from_seed(p, 0.0, 0.5).best.unwrap();
    let beside_the_seed = net.project_from_seed(p, 1.0, 0.5).best.unwrap();
    let (foot, _) = across(&net, p, (0.0, 0.5));
    assert!(first.u == 0.0 && foot.distance < beside_the_seed.distance - 1.0);

    // Two flat branches from the seam, each foot at a whole eighth.
    let wedge = [(0.0, 0.0), (4.0, 3.0), (4.0, -3.0), (0.0, 0.0)];
    let wedge = extruded(&wedge, 1, &[0.25, 0.75], &[]);
    let p = Point3::new(3.125, 0.0, 0.5);
    let (foot, carried) = across(&wedge, p, (0.0, 0.5));
    let other = wedge.project_from_seed(p, 1.0, 0.5);
    assert_eq!(foot.distance, other.best.unwrap().distance, "as near");
    assert!(
        foot.u > 0.0 && foot.u < 0.5 && carried == [0; 2],
        "the first of the two: {foot:?}, {carried:?}"
    );
}

/// **A projection says whether its foot was read for the nearest**: one
/// near the wall and one on a sphere's centre are; a run from one seed
/// isn't, and neither is a point too far off for its distance to be a
/// number. *Breaks if* a reading that refused passes for an answer.
#[test]
fn a_projection_says_whether_its_foot_is_the_nearest() {
    let sphere = unit_sphere();
    for p in [Point3::new(0.0, 0.3, 0.7), Point3::origin()] {
        let run = sphere.project(p);
        let to = (p - Point3::origin()).norm();
        assert!(run.nearest, "{p:?}");
        assert!(
            (run.best.unwrap().distance - (1.0 - to)).abs() < 1e-12,
            "{p:?}"
        );
        assert!(!sphere.project_from_seed(p, 0.1, 0.5).nearest);
    }
    assert!(!sphere.project(Point3::new(1e200, 0.0, 0.0)).nearest);
}

/// The unit sphere: nine points round, five from pole to pole, both rims
/// collapsed.
fn unit_sphere() -> NurbsSurface<f64> {
    let h = 0.5f64.sqrt();
    let round = [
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
    let up = [(0.0, -1.0), (1.0, -1.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    let weight = |i: usize| if i % 2 == 1 { h } else { 1.0 };
    let quarters = |n: usize| {
        let inner = (1..n).flat_map(|k| [k as f64 / n as f64; 2]);
        let knots = [0.0; 3].into_iter().chain(inner).chain([1.0; 3]).collect();
        KnotVector::clamped(knots, 2).unwrap()
    };
    NurbsSurface::new(
        quarters(4),
        quarters(2),
        round
            .into_iter()
            .flat_map(|(x, y)| up.map(|(r, z)| Point3::new(r * x, r * y, z)))
            .collect(),
        (0..9)
            .flat_map(|i| (0..5).map(move |j| weight(i) * weight(j)))
            .collect(),
    )
    .unwrap()
}

/// **A point past an open side has its foot on it.** A point farther from
/// the net than the two sides stand from each other is run on from the
/// opposite side too, and keeps the first run's foot, which is nearer.
/// *Breaks if* the later of two runs is kept unread.
#[test]
fn a_point_past_an_open_side_keeps_its_foot_on_it() {
    let net = bump_patch();
    for (p, side) in [
        (Point3::new(-4.0, 0.5, 0.0), (0.0, 0.5)),
        (Point3::new(5.0, 0.5, 0.0), (1.0, 0.5)),
        (Point3::new(0.5, -4.0, 0.0), (0.5, 0.0)),
    ] {
        let (u, v) = net.project_seed(p);
        let (run, carried) = net.project_across(p, (u, v), [true; 2]);
        let foot = run.best.unwrap();
        assert_eq!(carried, [0; 2], "{p:?}");
        assert!(
            (foot.u - side.0).abs() < 1e-9 && (foot.v - side.1).abs() < 1e-9,
            "{p:?}: ({}, {})",
            foot.u,
            foot.v
        );
    }
    // A wave risen at its far side, from well below its near one: the far
    // side leads into the wave's valley, farther off than the near side.
    let wave = [
        (0.0, 0.0),
        (1.0, 4.0),
        (2.0, 4.0),
        (3.0, 0.0),
        (4.0, 4.0),
        (5.0, 8.0),
    ];
    let wave = NurbsSurface::new(
        KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.25, 0.5, 0.75, 1.0, 1.0, 1.0], 2).unwrap(),
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        wave.into_iter()
            .flat_map(|(x, z)| [0.0, 1.0].map(|y| Point3::new(x, y, z)))
            .collect(),
        vec![1.0; 12],
    )
    .unwrap();
    let below = Point3::new(-4.0, 0.5, -20.0);
    let valley = wave.project_from_seed(below, 1.0, 0.5).best.unwrap();
    assert!(valley.u > 0.4 && valley.u < 0.9, "the valley: {}", valley.u);
    let foot = wave.project(below).best.unwrap();
    assert!(foot.u == 0.0 && foot.distance < valley.distance);
}
