//! The tolerance-coupled band constructors ([`Band::linear`],
//! [`Band::linear_at`] and [`Band::angular_at`]) against the run's
//! global [`Tolerance`], and the reachable arm of their `# Errors`.
//!
//! The funnel-test discipline (see `src/tolerance.rs`'s test module):
//! the global tolerance commits exactly once per process, the lib test
//! binary's single global-touching test owns that binary's commitment,
//! and `tests/tolerance_init.rs` owns the explicit-`init` path. Exactly
//! ONE test here reads the committed global in-process
//! — `bands_track_the_global_tolerance` — because a second would race
//! it for first touch.
//!
//! **The probes commit an EXTREME tolerance, so each takes its own
//! process.** They are `#[ignore]`d probes re-exec'd by
//! `the_band_doors_hold_at_the_extremes_a_run_admits`, the
//! `ambiguity_k_env.rs` pattern: the spawner touches no global itself,
//! and a probe is inert in an ordinary run. Each probe commits its pair
//! through the REAL [`Tolerance::init`] — which runs the same private
//! `validate` the env path runs — so the premise *"the run's own
//! validator admits this"* is the door's answer and not a restatement of
//! its conditions.
//!
//! Deliberately NO explicit `init` here: the global self-initializes from
//! the environment on the first `Band::linear(Tol::witness())` call, so the multi-ε CI
//! matrix (`CAD_TOLERANCE_EPS`) genuinely exercises *different bands*
//! through this test — every assertion is written relative to the run's
//! ε **and its K**, never to a fixed value of either. Both halves of the
//! band are configurable (`CAD_AMBIGUITY_K` sets any K above
//! [`K_FLOOR`]), so a multiplier written as a literal would pin this file
//! to the default K = 10 while still reading as ε-relative.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Tol;
use geom_core::tolerance::{DEFAULT_K, EPS_MIN, K_FLOOR, Tolerance, eps_min};
use geom_core::{Band, BandError, BandField, Decide, MarginDiag, Sign};

#[test]
fn bands_track_the_global_tolerance() {
    let band =
        Band::linear(Tol::witness()).expect("the run's eps is sane, so K*eps cannot overflow");
    let tolerance = Tol::witness().get();

    // linear() is exactly (eps, K*eps) of the committed tolerance...
    assert_eq!(band.zero(), tolerance.eps);
    assert_eq!(band.escalate(), tolerance.k * tolerance.eps);

    // ...and angular_at derives its threshold per lever arm as eps/r —
    // there is no global angular tolerance (D4 ¶1, revised 2026-07-16).
    // At the unit lever arm (r = 1) the derived angle is exactly eps, so
    // the angular band coincides with the linear one.
    let unit = Band::angular_at(Tol::witness(), 1.0)
        .expect("the run's eps is sane, so eps/1 forms a band");
    assert_eq!(unit.zero(), tolerance.eps);
    assert_eq!(unit.escalate(), tolerance.k * tolerance.eps);
    assert_eq!(unit, band);

    // A curvature-style lever arm r = 1/kappa_rel scales the threshold:
    // zero = eps/r, escalate = K*(eps/r).
    let kappa_rel = 4.0;
    let arm = 1.0 / kappa_rel;
    let curved = Band::angular_at(Tol::witness(), arm).expect("eps/arm is a sane finite threshold");
    assert_eq!(curved.zero(), tolerance.eps / arm);
    assert_eq!(curved.escalate(), tolerance.k * (tolerance.eps / arm));

    // Overflow residue: a lever arm tiny enough that eps/arm is finite but
    // K*(eps/arm) overflows surfaces as the existing InvalidValue-on-
    // escalate error (routed through Band::new), not a silently bad band.
    // Reaching it needs a zero threshold in (MAX/K, MAX], which depends on
    // the run's K: the target below is MAX*(1+K)/(2K), a fraction in
    // (1/2, 1) that is under MAX for every K > 1 and over MAX/K for every
    // K > 1, so the residue stays reachable at whatever K the session
    // committed instead of only at a large one. (The factor is formed
    // before scaling MAX: MAX*(1+K) would itself overflow.) The arm is
    // necessarily subnormal: eps/arm has to land near MAX.
    let overflow_zero = f64::MAX * ((1.0 + tolerance.k) / (2.0 * tolerance.k));
    let tiny_arm = tolerance.eps / overflow_zero;
    assert_eq!(
        Band::angular_at(Tol::witness(), tiny_arm),
        Err(BandError::InvalidValue {
            field: BandField::Escalate,
            value: f64::INFINITY,
        })
    );

    // Classification tracks the run's band: margins placed relative to
    // eps AND K land in the same region at every matrix value. Every
    // multiplier is derived from the run's own K rather than assuming
    // one, so this row holds at each K a session can commit and
    // not only at the default 10; both margins are safely interior to
    // their regions under fp rounding.
    let eps = tolerance.eps;
    assert_eq!(
        (0.5 * eps).sign_within(band).map(|d| d.sign),
        Ok(Sign::Zero)
    );
    assert_eq!(
        (-0.5 * eps).sign_within(band).map(|d| d.sign),
        Ok(Sign::Zero)
    );
    let definite = 2.0 * tolerance.k * eps;
    assert_eq!(
        definite.sign_within(band).map(|d| d.sign),
        Ok(Sign::Positive)
    );
    assert_eq!(
        (-definite).sign_within(band).map(|d| d.sign),
        Ok(Sign::Negative)
    );
    let mid = (1.0 + tolerance.k) / 2.0 * eps; // strictly inside (eps, K*eps)
    let sliver = mid
        .sign_within(band)
        .expect_err("the band midpoint lies inside the ambiguity band");
    assert_eq!(sliver.margin, MarginDiag::value(mid));
    assert_eq!(sliver.band, band);
}

// ---------------------------------------------------------------------
// The constructors at the extremes, through the real doors, at
// tolerances the real validator admits.
// ---------------------------------------------------------------------

/// The least K [`Tolerance`] admits.
fn least_k() -> f64 {
    K_FLOOR.next_up()
}

/// Commits `tolerance` through the door that validates it, and hands
/// back the witness. Panics if the validator refuses, which is the
/// premise these probes rest on.
fn commit(eps: f64, k: f64) -> Tol {
    Tolerance::init(Tolerance { eps, k })
        .expect("the run's own validator admits this pair — that is the premise");
    let tol = Tol::witness();
    assert_eq!((tol.eps(), tol.k()), (eps, k), "the committed pair is ours");
    tol
}

/// PROBE (own process). The OVERFLOW arm on the same door, at the
/// largest ε the validator admits and the ratified default K.
#[test]
#[ignore]
fn probe_overflow_arm_on_linear() {
    let tol = commit(f64::MAX, DEFAULT_K);
    assert_eq!(
        Band::linear(tol),
        Err(BandError::InvalidValue {
            field: BandField::Escalate,
            value: f64::INFINITY,
        }),
        "K·ε overflows at ε = f64::MAX, so escalate is not a threshold"
    );
    println!("PROBE overflow-on-linear OK");
}

/// PROBE (own process). **No scale collapses at an admitted K**: at the
/// least K and the least ε it admits, `Band::linear_at` forms a band at
/// the smallest subnormal and at both ends of every normal binade (short
/// of the overflow), and `Band::angular_at` over the largest arm.
#[test]
#[ignore]
fn probe_no_scale_collapses_at_the_least_k() {
    let tol = commit(eps_min(least_k()), least_k());
    assert!(Band::linear(tol).is_ok(), "the RUN's own ε forms a band");
    let subnormal = f64::from_bits(1);
    let binades = (-1022..=1021).flat_map(|e| {
        let bottom = 2.0f64.powi(e);
        [bottom, bottom * 1.999_999_999_999_999_8]
    });
    for eps in core::iter::once(subnormal).chain(binades) {
        let band = Band::linear_at(tol, eps);
        assert!(
            band.is_ok(),
            "no band at the least admitted K: {eps:e}, {band:?}"
        );
    }
    assert_eq!(
        Band::linear_at(tol, f64::MAX),
        Err(BandError::InvalidValue {
            field: BandField::Escalate,
            value: f64::INFINITY,
        })
    );
    assert!(Band::angular_at(tol, f64::MAX).is_ok());
    println!("PROBE no-scale-collapses OK");
}

/// PROBE (own process). `angular_at`'s derived angle never underflows
/// to zero at a run's ε: θ ties to 0 at `lever_arm` ≥ ε·2¹⁰⁷⁵, past
/// `f64::MAX` at the floor, so even the largest finite arm leaves a
/// nonzero subnormal angle and the band forms.
#[test]
#[ignore]
fn probe_angular_never_underflows_at_a_runs_eps() {
    let tol = commit(EPS_MIN, DEFAULT_K);
    assert_eq!(
        tol.eps() / f64::from_bits(1) * 2.0,
        f64::INFINITY,
        "the boundary arm ε·2¹⁰⁷⁵ is past f64::MAX at ε_min"
    );
    let theta = tol.eps() / f64::MAX;
    assert!(
        theta > 0.0,
        "the angle at the largest arm survives: {theta:e}"
    );
    assert!(
        Band::angular_at(tol, f64::MAX).is_ok(),
        "and its band forms"
    );
    println!("PROBE angular-no-underflow OK: theta {theta:e}");
}

/// **The band constructors at the extremes the run's own validator
/// admits**: overflow is reached through `Band::linear`, and no scale
/// collapses at the least admitted K — the claims `Band::linear`'s
/// `# Errors` makes.
///
/// Each row is a re-exec'd child because each commits a different
/// global. `editor-core`'s `band_refusals_name_which_band_failure_they_caught`
/// (`tests/wire_band_cause.rs`) carries the other half — that the
/// refusals which forward a `BandError` render the cause verbatim.
#[test]
fn the_band_doors_hold_at_the_extremes_a_run_admits() {
    for probe in [
        "probe_overflow_arm_on_linear",
        "probe_no_scale_collapses_at_the_least_k",
        "probe_angular_never_underflows_at_a_runs_eps",
    ] {
        spawn_probe(probe);
    }
}

/// Re-execs this binary at one `#[ignore]`d probe, in its own process so
/// the probe can commit its own global. Names the probe by MODULE PATH:
/// `tests/all.rs` aggregates every suite into one binary, so libtest
/// sees it as `<this_module>::<probe>`.
fn spawn_probe(probe: &str) {
    let exe = std::env::current_exe().expect("test exe path");
    let filter = match module_path!().split_once("::") {
        Some((_, m)) => format!("{m}::{probe}"),
        None => probe.to_string(),
    };
    let out = std::process::Command::new(&exe)
        .args([filter.as_str(), "--ignored", "--exact", "--nocapture"])
        .env_remove("CAD_TOLERANCE_EPS")
        .env_remove("CAD_AMBIGUITY_K")
        .output()
        .expect("the probe process spawns");
    assert!(
        out.status.success(),
        "{probe} failed:\n{}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        String::from_utf8_lossy(&out.stdout).contains("1 passed"),
        "{probe} did not RUN (a filter that matches nothing also exits 0):\n{}",
        String::from_utf8_lossy(&out.stdout)
    );
}
