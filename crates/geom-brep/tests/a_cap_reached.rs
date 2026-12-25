//! A cap reached, read through the fit's public door.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::NurbsSurface;
use geom_brep::offset_fit::{OFFSET_FIT_SAMPLE_CAP, OffsetFitError, fit_offset_at};
use geom_core::descent::{Capped, Descent, Ended};
use geom_core::spline::KnotVector;
use geom_core::test_support::work_factor as times;
use geom_core::{Point3, WorkAllowance};

use crate::shared::fixture::{kv1, quarter_cylinder};
use crate::shared::tol::band;

/// **A script that retries on the reached cap alone gets a fit that had
/// no finite bound.** The last round a factor of 1 admits is the first on
/// which any cell has one (`offset_fit`'s `traced_rounds` counts them), so
/// refining was narrowing the question when the cap stopped it: the
/// refusal is the cap, with the cells that have no bound yet, and at 2 the
/// same rounds and two more certify 3.5e-8 m.
#[test]
fn a_retry_on_the_reached_cap_alone_gets_the_never_finite_fit() {
    let base = quarter_cylinder(1.0, 1.0);
    let ask = |factor| fit_offset_at(&base, 1e-8, 1e-3, band(), times(factor));
    let at_1 = ask(1).unwrap_err();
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
    let out = capped.ran_out();
    assert_eq!(out.cap(), OFFSET_FIT_SAMPLE_CAP);
    assert_eq!((out.spent(), capped.factor().get()), (49 * 29, 1));
    let said = at_1.render(geom_brep::recourse::Reading::Build);
    assert!(
        said.contains("728 of its 1196 parts still without an error bound")
            && said.contains("Recourse: allow more work, with a work factor above 1, or"),
        "{said}"
    );
    let (_, record) = ask(2).unwrap();
    assert_eq!((record.rounds, record.need.factor().get()), (7, 2));
    assert!(record.certificate.hull_sup < 4e-8);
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
    let at_1 = fit_offset_at(&base, 0.05, 1e-2, band(), times(1));
    assert!(
        matches!(
            at_1,
            Err(OffsetFitError::SeedOverCap { grid: (49, 49), .. })
        ),
        "{:?}",
        at_1.err()
    );
    let at_2 = fit_offset_at(&base, 0.05, 1e-2, band(), times(2));
    let (_, record) = at_2.unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(record.need.factor().get(), 2);
}

/// **A refusal that claims no reached cap can still be answered by more
/// work.** A ruled patch that twists by 0.2 over its unit height, at `x`
/// near 1e6, where one round's rounding lifts the bound: its last
/// admitted round at a factor of 1 is idle, so it refuses as the kernel's
/// limit, and the round that a factor of 2 admits goes below every
/// earlier one. A script's retry does not read it.
#[test]
fn a_fit_idle_at_its_cap_can_answer_at_a_larger_factor() {
    let control = [
        (1.0, -1.0, 0.0),
        (1.2, -1.0, 1.0),
        (1.0, 1.0, 0.0),
        (0.8, 1.0, 1.0),
    ]
    .map(|(x, y, z)| Point3::new(1e6 + x, y, z));
    let base = NurbsSurface::new(kv1(), kv1(), control.to_vec(), vec![1.0; 4]).unwrap();
    let ask = |factor| fit_offset_at(&base, -0.05, 1.07e-9, band(), times(factor));
    match ask(1) {
        Err(ref e @ OffsetFitError::IdleAtWall { rounds: 8, .. }) => assert_eq!(e.capped(), None),
        other => panic!("an idle round at the cap: {:?}", other.map(|_| ())),
    }
    ask(2).unwrap();
}

/// **A real fit's need is the least factor that gives it**: over walls,
/// distances and targets, whatever a factor of 6 fits, a run at the need
/// fits to the same bits, and one below it refuses.
#[test]
fn a_real_fits_need_is_the_least_factor_that_gives_it() {
    let saddle = |twist: f64| {
        let control = [
            (1.0, -1.0, 0.0),
            (1.0 + twist, -1.0, 1.0),
            (1.0, 1.0, 0.0),
            (1.0 - twist, 1.0, 1.0),
        ]
        .map(|(x, y, z)| Point3::new(x, y, z));
        NurbsSurface::new(kv1(), kv1(), control.to_vec(), vec![1.0; 4]).unwrap()
    };
    let walls = [
        ("cylinder", quarter_cylinder(1.0, 1.0)),
        ("long cylinder", quarter_cylinder(1.0, 7.0)),
        ("bumpy", crate::shared::fixture::bumpy_patch()),
        ("sphere", crate::shared::fixture::sphere_band(1.0, -0.4, 0.5)),
        ("saddle", saddle(0.2)),
        ("steep saddle", saddle(0.7)),
    ];
    let mut met = std::collections::BTreeMap::<u32, usize>::new();
    let mut refused = 0;
    for (name, base) in &walls {
        for d in [0.05, -0.05, 0.2, 1e-4] {
            for tolerance in [1e-6, 1e-8, 3e-9, 1e-9, 4e-10] {
                let ask = |factor| fit_offset_at(base, d, tolerance, band(), times(factor));
                let Ok((net, record)) = ask(6) else {
                    refused += 1;
                    continue;
                };
                let need = record.need.factor().get();
                *met.entry(need).or_default() += 1;
                let said = |of: &(NurbsSurface<f64>, _)| format!("{of:?}");
                assert_eq!(said(&ask(need).unwrap()), said(&(net, record)), "{name} {d} {tolerance:e}");
                if need > 1 {
                    assert!(ask(need - 1).is_err(), "{name} {d} {tolerance:e} at {}", need - 1);
                }
            }
        }
    }
    eprintln!("needs met {met:?}, refused at 6: {refused}");
    assert!(met.keys().any(|&need| need > 2), "{met:?}");
}
