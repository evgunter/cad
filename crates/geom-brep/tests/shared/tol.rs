//! The run's committed tolerance, as the suites of this crate ask for
//! it: the linear band and ε itself.
//!
//! Both are one call to a `geom-core` door with no argument to vary, so
//! there is no derivation here to merge — what was being duplicated was
//! the three-line wrapper, once per suite, forty-eight times.
//!
//! **What this module does NOT absorb.** These suites in this crate build
//! a band that is deliberately NOT the run's: `decoration_plane_mint.rs`
//! (a fixed 1e-9 .. 1e-8), `pcurve_p1a_meter.rs` (twice — `ROW_EPS`
//! and a fixed 1e-9 .. 1e-8), `r2_probes.rs` (`4·DRIFT .. 40·DRIFT`),
//! `pcurve_p1b_r2_probes.rs` (a fixed 1e-6 zero carrying the run's K),
//! `coplanar_ellipses_one_locus.rs` (three named ε with the run's K,
//! through `Band::linear_at`) and `section_bounds.rs` (a fixed 1e-6 ..
//! 1e-5, so a cone section beside its apex is still minted),
//! `axis_rows_read_as_one_sum.rs` (`narrow`, `z .. 1.2·z`),
//! `m5_pr7_ssi.rs` (a named ε with the run's
//! K), `pcurve_conic.rs` (twice — a fixed 1e-9 .. 1e-8) and
//! `pcurve_spiric.rs` (`wide_band`, `100·ε` through `Band::linear_at`)
//! and `a_cylinder_face_reads_no_datum_at_a_lever.rs` (the default
//! `1e-9` through `Band::linear_at`, so a strip 200 km out still parses)
//! and one row of `no_tangent_curve_is_an_answer_only_where_a_pose_is_decided.rs`
//! (the same, for a pair 11 nm off a tangency).
//! Each says at its own site why
//! it is pinned to the row's scale rather than to ε, and a shared home
//! must not make them follow ε by accident. `pcurve_p1b_r2_probes.rs`
//! spells its half through `Band::linear_at`, the door for a named ε
//! with the run's K; that is the same band it built by hand and still
//! not this module's.
//!
//! That list is a census, so it goes stale the way a sweep does: a new
//! suite minting its own band belongs in it, and an entry that starts
//! following ε belongs out of it.

use geom_core::{Band, Tol};

/// The run's **linear** band, (ε, K·ε) from the committed tolerance.
///
/// This is [`Band::linear`] and nothing else. Three suites
/// (`m5_pr12_circle_certificate.rs`, `pcurve_p1b_r2_probes.rs`,
/// `review_pr12_meridian_probe.rs`) used to spell its body out as
/// `Band::new(tol.eps, tol.k * tol.eps)`; that is the same value and
/// the same bits — `Band::linear(tol)` is `Band::linear_at(tol,
/// tol.eps())`, which is `Band::new(zero, k * zero)` with `zero =
/// tol.eps()` and `k = tol.k()` (`geom-core/src/predicate.rs`) — so
/// pointing them here changed a spelling, not a threshold.
///
/// # Panics
///
/// Only if the run's ε is within a factor K of `f64::MAX`, which no
/// tolerance a session can commit reaches. A test wants to hear about
/// that loudly rather than to carry a `Result` through every row.
#[allow(clippy::expect_used)]
pub(crate) fn band() -> Band {
    Band::linear(Tol::witness()).expect("the run's linear band")
}

/// The run's committed linear tolerance ε, in meters.
pub(crate) fn eps() -> f64 {
    Tol::witness().get().eps
}

/// **The admitted ε of the far rows**: the least ε a run admits
/// ([`geom_core::tolerance::EPS_MIN`]) and `2e-12`, an ε above it, each
/// with the run's K. The suites here that read a far pair about its own
/// point at a fixed ε take it from here.
pub(crate) const ADMITTED_EPS: [f64; 2] = [geom_core::tolerance::EPS_MIN, 2.0e-12];

/// **The far rows**: an ε of [`ADMITTED_EPS`] and the distance `d` a far
/// pair is moved by along `y` and `z`: the least ε at 300, 520, 700 and
/// 900 m, and `2e-12` at 520, 700 and 900 m. The suites here that read a
/// far pair about its own point share them (`m5_pr7_ssi.rs`,
/// `nurbs_nurbs_section.rs`); topo's offset door, in another crate, holds
/// its own copy.
pub(crate) const FAR_ROWS: [(f64, f64); 7] = [
    (ADMITTED_EPS[0], 300.0),
    (ADMITTED_EPS[0], 520.0),
    (ADMITTED_EPS[0], 700.0),
    (ADMITTED_EPS[0], 900.0),
    (ADMITTED_EPS[1], 520.0),
    (ADMITTED_EPS[1], 700.0),
    (ADMITTED_EPS[1], 900.0),
];
