//! Review rows (r1) of the reached-cap unit, through the fit's public
//! door.

#![allow(clippy::unwrap_used, clippy::panic, clippy::print_stderr)]

use geom::NurbsSurface;
use geom_brep::offset_fit::{OFFSET_FIT_SAMPLE_CAP, OffsetFitError, fit_offset_at};
use geom_core::descent::Descent;
use geom_core::spline::KnotVector;
use geom_core::{Point3, WorkAllowance};

use crate::shared::fixture::{bumpy_patch, quarter_cylinder, sphere_band};
use crate::shared::tol::band;

fn times(factor: u32) -> WorkAllowance {
    WorkAllowance::times(core::num::NonZeroU32::new(factor).unwrap())
}

fn kind(e: &Result<(NurbsSurface<f64>, geom_brep::FitRecord), OffsetFitError>) -> String {
    match e {
        Ok((_, record)) => format!(
            "Ok(rounds {}, sup {:e})",
            record.rounds, record.certificate.hull_sup
        ),
        Err(OffsetFitError::WallReached {
            capped,
            best,
            rounds,
            grid,
            ..
        }) => format!(
            "WallReached({}, rounds {rounds}, grid {grid:?}, best {:e})",
            capped.ran_out().cap().name(),
            best.bound
        ),
        Err(OffsetFitError::IdleAtWall {
            out,
            best,
            rounds,
            grid,
            achieved,
            ..
        }) => format!(
            "IdleAtWall({}, rounds {rounds}, grid {grid:?}, achieved {achieved:e}, best {:e} on {:?})",
            out.cap().name(),
            best.bound,
            best.grid
        ),
        Err(OffsetFitError::RefinementStalled { best, rounds, .. }) => {
            format!("Stalled(rounds {rounds}, best {:e})", best.bound)
        }
        Err(OffsetFitError::BoundNotFinite {
            best, rounds, grid, ..
        }) => {
            format!("BoundNotFinite(rounds {rounds}, grid {grid:?}, best {best:?})")
        }
        Err(other) => format!("{other:?}"),
    }
}

#[test]
#[ignore = "a probe: prints"]
fn probe_the_never_finite_fit_at_small_factors() {
    let base = quarter_cylinder(1.0, 1.0);
    for d in [1e-8, 1e-9] {
        for factor in [1, 2, 4] {
            let got = fit_offset_at(&base, d, 1e-3, band(), times(factor));
            eprintln!("d {d:e} factor {factor}: {}", kind(&got));
        }
    }
}

#[test]
#[ignore = "a probe: prints"]
fn probe_scan_for_idle_at_wall() {
    let mut rows: Vec<(String, NurbsSurface<f64>, f64)> = Vec::new();
    for (r, h) in [
        (1.0, 1.0),
        (1.0, 4.0),
        (1.0, 0.25),
        (3.0, 1.0),
        (0.3, 1.0),
        (1.0, 12.0),
    ] {
        for d in [0.1, -0.1, 0.02, 1e-4] {
            rows.push((format!("qc({r},{h}) d={d}"), quarter_cylinder(r, h), d));
        }
    }
    for (r, a, b) in [
        (1.0, -0.4, 0.5),
        (2.0, 0.25, 1.25),
        (1.0, 0.0, 1.2),
        (1.0, -1.0, 1.0),
        (5.0, 0.1, 0.3),
    ] {
        for d in [0.1, -0.1, 1e-3] {
            rows.push((
                format!("sphere({r},{a},{b}) d={d}"),
                sphere_band(r, a, b),
                d,
            ));
        }
    }
    for d in [0.05, -0.05, 0.01, 1e-4, 1e-6] {
        rows.push((format!("bumpy d={d}"), bumpy_patch(), d));
    }
    for (name, base, d) in rows {
        let got = fit_offset_at(&base, d, 1e-15, band(), times(1));
        eprintln!("{name}: {}", kind(&got));
    }
}

/// A biquadratic patch over the unit square, its nine heights drawn from
/// `seed`.
fn drawn_patch(seed: u64, relief: f64) -> NurbsSurface<f64> {
    let kv = || KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let mut state = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    let mut draw = || {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((state >> 33) as f64 / (1u64 << 31) as f64) - 0.5
    };
    let mut control = Vec::new();
    for i in 0..3 {
        for j in 0..3 {
            control.push(Point3::new(
                f64::from(i) * 0.5,
                f64::from(j) * 0.5,
                relief * draw(),
            ));
        }
    }
    NurbsSurface::new(kv(), kv(), control, vec![1.0; 9]).unwrap()
}

#[test]
#[ignore = "a probe: prints"]
fn probe_scan_drawn_patches_for_idle_at_wall() {
    for seed in 0..40 {
        for relief in [0.2, 0.6] {
            let base = drawn_patch(seed, relief);
            let got = fit_offset_at(&base, 0.02, 1e-15, band(), times(1));
            let idle = matches!(got, Err(OffsetFitError::IdleAtWall { .. }));
            eprintln!("drawn({seed},{relief}): {}", kind(&got));
            if idle {
                for factor in [2, 4] {
                    let more = fit_offset_at(&base, 0.02, 1e-15, band(), times(factor));
                    eprintln!("    at {factor}: {}", kind(&more));
                }
            }
        }
    }
}

/// **The never-finite quarter cylinder answers at twice the caps**
/// (`offset_fit`'s `a_bound_that_never_became_finite_refuses_with_no_number`
/// has it at a factor of 1; the docs at the frozen head say eight). At 1
/// the refusal claims no cap, carries no token of the cap that stopped it,
/// and says that no refinement could bound the error; at 2 the same rounds
/// and two more certify 3.5e-8 m.
#[test]
fn the_never_finite_quarter_cylinder_answers_at_twice_the_caps() {
    let base = quarter_cylinder(1.0, 1.0);
    let at_1 = fit_offset_at(&base, 1e-8, 1e-3, band(), times(1)).unwrap_err();
    assert!(
        matches!(
            at_1,
            OffsetFitError::BoundNotFinite {
                rounds: 5,
                grid: (49, 29),
                best: None,
                ..
            }
        ),
        "{at_1:?}"
    );
    assert_eq!(at_1.capped(), None);
    let said = at_1.render(geom_brep::recourse::Reading::Build);
    assert!(
        said.contains("no refinement of the offset surface's fit could bound its error")
            && said.contains("Recourse: use an offset distance of larger magnitude")
            && !said.contains("work"),
        "{said}"
    );
    let (_, record) = fit_offset_at(&base, 1e-8, 1e-3, band(), times(2)).unwrap();
    assert_eq!(record.rounds, 7);
    assert!(record.certificate.hull_sup < 4e-8);
}

/// **RED at c4c5e6ae6.** A script that retries on the reached cap alone
/// (the documented loop) gets this fit: the last round a factor of 1
/// admits is the first on which any cell has a finite bound (468 of 1196;
/// `offset_fit::reached_cap_r1_probes` counts them), so refining was
/// narrowing the question when the cap stopped it.
#[test]
fn a_retry_on_the_reached_cap_alone_gets_the_never_finite_fit() {
    let base = quarter_cylinder(1.0, 1.0);
    let mut factor = 1;
    let fit = loop {
        match fit_offset_at(&base, 1e-8, 1e-3, band(), times(factor)) {
            Err(e) if e.capped().is_some() && factor < 8 => factor *= 2,
            other => break other,
        }
    };
    assert!(fit.is_ok(), "at a factor of {factor}: {}", kind(&fit));
}

/// **What the types let through**: a `Capped` out of a `Descent` of one
/// round made on the spot and a token nobody spent, its `spent` past what
/// it allowed; and one out of no `Descent` at all.
#[test]
fn a_capped_is_made_of_a_token_no_loop_spent() {
    let token = WorkAllowance::ONE
        .of(OFFSET_FIT_SAMPLE_CAP)
        .ran_out(usize::MAX);
    let claimed = Descent::after(None, 1.0, ()).capped(token).unwrap();
    assert!(claimed.ran_out().spent() > claimed.ran_out().allowed());
    let unbegun = WorkAllowance::ONE.of(OFFSET_FIT_SAMPLE_CAP).ran_out(0);
    assert!(Descent::<()>::not_begun(unbegun).is_some());
}

/// **The lever at the largest factor names one no call can state.**
#[test]
fn the_lever_at_the_largest_factor_asks_for_one_past_it() {
    let most = WorkAllowance::times(core::num::NonZeroU32::MAX);
    let capped = Descent::<()>::not_begun(most.of(OFFSET_FIT_SAMPLE_CAP).ran_out(0)).unwrap();
    assert_eq!(
        capped.lever().to_string(),
        "allow more work, with a work factor above 4294967295"
    );
}

/// **A real seed over the cap starts at the first doubling**
/// (`offset_fit`'s sixteen-span bicubic, 49 x 49 against 2304): the
/// refusal carries the seed's grid, and a factor of 2 runs the fit.
#[test]
fn a_real_seed_over_the_cap_starts_at_twice_it() {
    let spans = 16usize;
    let mut knots = vec![0.0; 4];
    #[allow(clippy::cast_precision_loss)]
    knots.extend((1..spans).map(|i| i as f64 / spans as f64));
    knots.extend([1.0; 4]);
    let n = spans + 3;
    let kv = KnotVector::clamped(knots, 3).unwrap();
    let mut control = Vec::with_capacity(n * n);
    for i in 0..n {
        for j in 0..n {
            #[allow(clippy::cast_precision_loss)]
            let (x, y) = (i as f64 / (n - 1) as f64, j as f64 / (n - 1) as f64);
            control.push(Point3::new(x, y, 0.05 * (3.0 * x).sin() * (2.0 * y).cos()));
        }
    }
    let base = NurbsSurface::new(kv.clone(), kv, control, vec![1.0; n * n]).unwrap();
    let at_1 = fit_offset_at(&base, 0.05, 1e-6, band(), times(1));
    assert!(
        matches!(
            at_1,
            Err(OffsetFitError::SeedOverCap { grid: (49, 49), .. })
        ),
        "{}",
        kind(&at_1)
    );
    let at_2 = fit_offset_at(&base, 0.05, 1e-6, band(), times(2));
    eprintln!("at 2: {}", kind(&at_2));
    assert!(
        !matches!(at_2, Err(OffsetFitError::SeedOverCap { .. })),
        "{}",
        kind(&at_2)
    );
}
