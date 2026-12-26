//! **The run's ε, and where it came from** (S22, ruled 2026-08-19).
//!
//! ε is a *declared run parameter*: the model is a pure function of
//! (parameter vector, ε), one ε per process, committed once and never
//! loosened (D4 ¶1). The commitment is a `OnceLock` in
//! [`geom_core::tolerance`] — deliberately, because that lock is the
//! only thing structurally enforcing "one ε per process". Threading ε
//! to the predicate funnels was considered and **rejected**: it
//! deletes that enforcement in exchange for documentation, and the two
//! crates that already thread it (`profile`, `mesh`) measured 256 call
//! sites of which zero pass anything but the ambient value.
//!
//! What the lock owed the caller was an answer to *where the committed
//! value came from*. A stale `CAD_TOLERANCE_EPS` in a shell changes
//! what "coincident" means, and before this module nothing in a run's
//! output said so (issues #415, #497). So:
//!
//! ```
//! // At a point where the answer is interesting — after the document
//! // is loaded, or at the end of a build.
//! if let Some(report) = pncad::tolerance::committed_report() {
//!     println!("{report}");
//! }
//! ```
//!
//! which prints one line naming ε, its [`EpsilonSource`] and K.
//!
//! # A program's first line
//!
//! [`try_witness`] is the door a program's `main` takes the run's
//! tolerance at. It answers a [`ToleranceEnvError`] where the environment
//! holds a tolerance the kernel refuses, and commits nothing then: a run
//! is never quietly given another. `main` prints the error and exits
//! nonzero, as returning it does:
//!
//! ```
//! fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let tol = pncad::tolerance::try_witness()?;
//!     println!("deciding at {:e} m", tol.eps());
//!     Ok(())
//! }
//! ```
//!
//! # Report without deciding
//!
//! [`committed_report`] is the door to reach for. It does **not**
//! commit: asking is not deciding. [`report`] does commit (exactly as
//! [`try_witness`] does), so calling it at the top of a program that
//! later states a document's ε would commit the environment's first and
//! turn that into a conflict. Reach for [`report`] only where the
//! environment's value is already the answer.
//!
//! # This decides nothing
//!
//! Provenance is a channel, not a decision: no kernel predicate reads
//! [`EpsilonSource`] at all.

pub use geom_core::tolerance::{
    DEFAULT_EPS, DEFAULT_K, ENV_EPS, ENV_K, EPS_MIN, EpsFloor, EpsilonSource, SESSION_BOX_EXTENT,
    Tol, Tolerance, ToleranceEnvError, ToleranceEnvErrorKind, ToleranceError, ToleranceReport,
    eps_admissible,
};

/// The run's committed ε, its provenance, and K — or `None` if nothing
/// has committed an ε yet.
///
/// Never commits: safe to call anywhere, including before a document
/// load. See the [module docs](self).
pub fn committed_report() -> Option<ToleranceReport> {
    Tolerance::committed_report()
}

/// The same report, committing the environment's tolerance if nothing
/// has — exactly [`try_witness`]'s behaviour, and the same hazard: a
/// program that later states a document's ε should use
/// [`committed_report`] instead.
///
/// # Errors
///
/// [`try_witness`]'s.
pub fn report() -> Result<ToleranceReport, ToleranceEnvError> {
    Tolerance::report()
}

/// Which channel supplied the run's committed ε. Commits the
/// environment's tolerance if nothing has, as [`report`] does.
///
/// # Errors
///
/// [`try_witness`]'s.
pub fn eps_source() -> Result<EpsilonSource, ToleranceEnvError> {
    Tolerance::eps_source()
}

/// The run's tolerance witness — [`Tol::try_witness`] through the façade.
///
/// Taking the witness is an **entry-point act**: it commits the run's
/// ε, so it belongs in a `main`, or here, and library code takes
/// `tol: Tol` as a parameter from its caller
/// (`scripts/gates/witness-not-ambient.sh` is the enforcement, and
/// this crate is the door it names).
///
/// # Errors
///
/// A [`ToleranceEnvError`] naming the environment variable that holds a
/// tolerance the kernel refuses. Nothing is committed then.
pub fn try_witness() -> Result<Tol, ToleranceEnvError> {
    Tol::try_witness()
}

/// A test's door to the same witness: `Tol::witness` through the façade,
/// which stops the test where [`try_witness`] refuses.
///
/// # Panics
///
/// With the [`ToleranceEnvError`]'s text.
#[cfg(any(test, feature = "test-support"))]
#[track_caller]
pub fn witness() -> Tol {
    Tol::witness()
}
