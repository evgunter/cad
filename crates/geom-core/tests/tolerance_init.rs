//! The successful explicit-[`Tolerance::init`] path.
//!
//! The global tolerance commits exactly ONCE PER PROCESS, and this suite
//! needs to be the first thing to touch it. `tests/all.rs` aggregates
//! every suite into one binary (one process under `cargo test`), and
//! other suites there touch `Tolerance` — so this cannot simply assert
//! against the ambient global: whichever suite ran first would have
//! committed it, and `init` would return `AlreadyInitialized`.
//!
//! So the assertions run in a FRESH PROCESS, via the same self-re-exec
//! pattern the multi-ε suites use (`ambiguity_k_env.rs`,
//! `review_m2_pr7_k.rs`, `review_m0_pr2.rs`): an `#[ignore]`d
//! probe holds the real assertions, and the driver test below re-execs
//! this binary filtered to exactly that probe, where it is the only test
//! running and therefore the first toucher of the lock.
//!
//! Note this passes even under a malformed `CAD_TOLERANCE_EPS`, by
//! design: an explicit `init` never consults the environment. Every
//! suite that takes its tolerance from the environment stops there.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::tolerance::{DEFAULT_EPS, ENV_K, ToleranceEnvErrorKind, eps_min};
use geom_core::{Tol, Tolerance, ToleranceError};

/// The real assertions. `#[ignore]`d because it is only valid as the sole
/// test in a process; the driver below supplies that.
#[test]
#[ignore]
fn explicit_init_probe() {
    let tolerance = Tolerance::with_eps(2.5e-9);
    assert_eq!(Tolerance::init(tolerance), Ok(()));

    // get() returns the explicitly installed value (env vars, if any, are
    // never consulted on this path).
    assert_eq!(Tol::witness().get(), tolerance);

    // A second init fails with a typed error carrying current + attempted.
    let attempted = Tolerance::with_eps(1e-6);
    assert_eq!(
        Tolerance::init(attempted),
        Err(ToleranceError::AlreadyInitialized {
            current: tolerance,
            attempted,
        })
    );

    // The committed value is unchanged.
    assert_eq!(Tol::witness().get(), tolerance);
    println!("TOLERANCE_INIT_PROBE_OK");
}

/// Runs the `#[ignore]`d `probe` as the only test of a fresh process,
/// with [`ENV_K`] set to `k` where one is given, and asserts that it ran
/// to its last line, which prints `done`.
fn in_a_fresh_process(probe: &str, done: &str, k: Option<&str>) {
    // Name the probe by MODULE PATH, not bare fn name: aggregated into
    // `tests/all.rs` libtest sees it as `<this_module>::<probe>`, while
    // standalone `module_path!()` has no `::` at all.
    let probe = match module_path!().split_once("::") {
        Some((_, m)) => format!("{m}::{probe}"),
        None => probe.to_string(),
    };
    let mut child = std::process::Command::new(std::env::current_exe().unwrap());
    child.args([probe.as_str(), "--ignored", "--exact", "--nocapture"]);
    if let Some(k) = k {
        child.env(ENV_K, k);
    }
    let out = child.output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success() && text.contains(done),
        "{probe} failed in its fresh process:\n{text}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn explicit_init_commits_once_and_ignores_env() {
    in_a_fresh_process("explicit_init_probe", "TOLERANCE_INIT_PROBE_OK", None);
}

/// **A document reloaded into a run committed at another K is asked at
/// that K** (PR 6380's delta review): a run committed at
/// `(1.5e-13, K = 100)` admits ε = 1.5e-13 (`eps_min(100)` ≈ 1.24e-13,
/// the rounding budget over 99), so a document recording it reloads as the
/// benign `AlreadyInitialized` with a bit-equal ε, not as `BelowFloor`
/// at the env or default K = 10 (`eps_min(10)` ≈ 1.37e-12), which the
/// persist layer's reconcile reads as unreachable.
#[test]
#[ignore]
fn document_reload_at_the_committed_k_probe() {
    let committed = Tolerance {
        eps: 1.5e-13,
        k: 100.0,
    };
    assert_eq!(Tolerance::init(committed), Ok(()));
    assert!(geom_core::tolerance::eps_admissible(
        1.5e-13,
        Tol::witness()
    ));
    assert!(!geom_core::tolerance::admissible(
        1.5e-13,
        geom_core::tolerance::DEFAULT_K
    ));
    match Tolerance::init_document_eps(1.5e-13) {
        Err(ToleranceError::AlreadyInitialized { current, .. }) => {
            assert_eq!(current, committed);
        }
        other => panic!("a reload at the committed K is benign: {other:?}"),
    }
    println!("DOCUMENT_RELOAD_PROBE_OK");
}

#[test]
fn a_document_reload_is_asked_at_the_committed_k() {
    in_a_fresh_process(
        "document_reload_at_the_committed_k_probe",
        "DOCUMENT_RELOAD_PROBE_OK",
        None,
    );
}

/// The [`ToleranceEnvErrorKind`] that a document's `eps` meets in the
/// environment's K, and its text. The refusal commits nothing: an `init`
/// after it is the run's first commitment.
fn document_meets_the_env_k(eps: f64) -> (ToleranceEnvErrorKind, String) {
    let error = Tolerance::init_document_eps(eps).expect_err("the K is refused");
    let said = error.to_string();
    let ToleranceError::Env(e) = error else {
        panic!("the environment's K is what is refused: {error:?}")
    };
    assert_eq!(e.var, ENV_K);
    assert!(said.contains(ENV_K) && said.contains(&e.raw), "{said}");
    assert!(Tolerance::committed_report().is_none(), "nothing committed");
    assert_eq!(Tolerance::init(Tolerance::with_eps(eps)), Ok(()));
    (e.kind, said)
}

#[test]
#[ignore]
fn document_meets_a_refused_k_probe() {
    let (kind, said) = document_meets_the_env_k(DEFAULT_EPS);
    assert_eq!(kind, ToleranceEnvErrorKind::Invalid { value: 1.5 });
    assert!(said.contains("above 2"), "{said}");
    println!("DOCUMENT_REFUSED_K_PROBE_OK");
}

/// **A document's ε does not run at the default K where the
/// environment's is refused**: the refusal is the K's.
#[test]
fn a_document_that_meets_a_refused_k_is_refused() {
    in_a_fresh_process(
        "document_meets_a_refused_k_probe",
        "DOCUMENT_REFUSED_K_PROBE_OK",
        Some("1.5"),
    );
}

#[test]
#[ignore]
fn document_meets_a_k_without_headroom_probe() {
    let eps = test_utils::least_eps();
    let (kind, said) = document_meets_the_env_k(eps);
    assert_eq!(kind, ToleranceEnvErrorKind::NoHeadroom { value: 2.5, eps });
    assert!(
        said.contains(&format!("{:.2e} m at K = 2.5", eps_min(2.5))),
        "{said}"
    );
    println!("DOCUMENT_NO_HEADROOM_PROBE_OK");
}

/// **An environment's K that leaves a document's ε no headroom is
/// refused**, naming the least ε it admits, where the default K admits
/// the ε.
#[test]
fn a_document_that_meets_a_k_without_headroom_is_refused() {
    in_a_fresh_process(
        "document_meets_a_k_without_headroom_probe",
        "DOCUMENT_NO_HEADROOM_PROBE_OK",
        Some("2.5"),
    );
}
