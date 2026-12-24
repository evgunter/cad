//! A cap reached, read through the fit's public door.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::NurbsSurface;
use geom_brep::offset_fit::{OFFSET_FIT_SAMPLE_CAP, OffsetFitError, fit_offset_at};
use geom_core::descent::{Capped, Descent, Ended};
use geom_core::spline::KnotVector;
use geom_core::test_support::work_factor as times;
use geom_core::{Point3, WorkAllowance};

use crate::shared::fixture::quarter_cylinder;
use crate::shared::tol::band;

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

/// **The never-finite quarter cylinder answers at twice the caps**.
/// At 1 the refusal is the cap, with the count of cells that have no bound
/// yet; at 2 the same rounds and two more certify 3.5e-8 m.
#[test]
fn the_never_finite_quarter_cylinder_answers_at_twice_the_caps() {
    let base = quarter_cylinder(1.0, 1.0);
    let at_1 = fit_offset_at(&base, 1e-8, 1e-3, band(), times(1)).unwrap_err();
    assert!(
        matches!(
            at_1,
            OffsetFitError::OpenAtWall {
                rounds: 5,
                grid: (49, 29),
                open: (728, 1196),
                ..
            }
        ),
        "{at_1:?}"
    );
    let capped = at_1.capped().unwrap();
    assert_eq!(capped.ran_out().cap(), OFFSET_FIT_SAMPLE_CAP);
    assert_eq!(
        (capped.ran_out().spent(), capped.factor().get()),
        (49 * 29, 1)
    );
    let said = at_1.render(geom_brep::recourse::Reading::Build);
    assert!(
        said.contains("728 of its 1196 parts still without an error bound")
            && said.contains("Recourse: allow more work, with a work factor above 1, or"),
        "{said}"
    );
    let (_, record) = fit_offset_at(&base, 1e-8, 1e-3, band(), times(2)).unwrap();
    assert_eq!(record.rounds, 7);
    assert!(record.certificate.hull_sup < 4e-8);
}

/// **A script that retries on the reached cap alone gets a fit that had
/// no finite bound**: the last round a factor of 1 admits is the first on
/// which any cell has one (`offset_fit`'s `traced_rounds` counts them), so
/// refining was narrowing the question when the cap stopped it.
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
    let Some(Ended::Capped(claimed)) = Descent::after(None, 1.0, ()).ended(false, Some(token))
    else {
        panic!("a round that bounds everything narrows");
    };
    assert!(claimed.ran_out().spent() > claimed.ran_out().allowed());
    let unbegun = WorkAllowance::ONE.of(OFFSET_FIT_SAMPLE_CAP).ran_out(0);
    assert!(Capped::not_begun(unbegun).is_some());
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
    assert!(
        !matches!(at_2, Err(OffsetFitError::SeedOverCap { .. })),
        "{}",
        kind(&at_2)
    );
}
