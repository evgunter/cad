//! **The budget meter's kernel half, end to end** (issue #320): the
//! meter is inert unless armed, measures every NURBS face when it is,
//! and does not change the mesh it measures.
//!
//! What the numbers MEAN is `tools/tess-meter`'s, and so are its
//! tests. What is checked here is what only this crate can check: that
//! arming is opt-in, that the measurements are attributed to the right
//! faces, and that taking them perturbs nothing.
//!
//! The body is the `loft_prism_on_nets` corpus fixture (#212), constant for
//! constant with the trimmed-NURBS suite's — degree 1×2 walls, which
//! is exactly the anisotropic class the split-slack column is about.

// The meter is opt-in (`mesh`'s `budget` feature, gated at the module
// boundary — see `mesh::budget`), so this suite is too: without it
// there is no `arm`/`take` to drive. CI runs it in its own row.
#![cfg(feature = "budget")]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Surface;
use mesh::budget::{self, Mode};
use sweep::test_support::loft_prism_on_nets;
use topo::Body;

use crate::common;
use geom_core::Tol;

/// The tightness floor `the_deviation_pass_samples_and_stays_under_its_certificates`
/// asserts, and the argument for its value is there.
const RATIO_FLOOR: f64 = 0.1;

/// The body's described-NURBS faces, in arena order.
fn nurbs_faces(body: &Body<f64>) -> Vec<topo::FaceKey> {
    body.faces()
        .filter(|(fk, _)| {
            matches!(
                body.face_surface(*fk).expect("face surface"),
                Surface::Nurbs(_)
            )
        })
        .map(|(fk, _)| fk)
        .collect()
}

/// Disarmed is the normal state, and it records nothing — the meter
/// must not be a thing a caller can accidentally pay for.
#[test]
fn a_disarmed_meter_records_nothing() {
    let body = sweep::test_support::finished(
        "the loft prism",
        loft_prism_on_nets(Tol::witness()),
        Tol::witness(),
    );
    assert!(!budget::armed());
    assert!(budget::deviation_samples().is_none());
    mesh::tessellate(&body, 6e-3, Tol::witness()).expect("tessellates");
    assert!(budget::take().is_empty());
}

/// Armed: one measurement per NURBS face, attributed by key, with the
/// certified bounds and the built grid on it. Non-NURBS faces are the
/// consumer's to describe (`tools/tess-meter`) and the meter says
/// nothing about them.
#[test]
fn every_nurbs_face_is_measured_once_and_by_key() {
    let body = sweep::test_support::finished(
        "the loft prism",
        loft_prism_on_nets(Tol::witness()),
        Tol::witness(),
    );
    let walls = nurbs_faces(&body);
    assert!(!walls.is_empty(), "the loft's walls are NURBS faces");
    budget::arm(Mode::Sizing);
    mesh::tessellate(&body, 6e-3, Tol::witness()).expect("tessellates");
    let measures = budget::take();
    assert_eq!(
        measures.iter().map(|m| m.face).collect::<Vec<_>>(),
        walls,
        "one measurement per NURBS face, in face-arena order, keyed to its own face"
    );
    for m in &measures {
        assert!(m.grid_cells > 0, "the built grid is counted: {m:?}");
        assert!(
            !m.cells.is_empty(),
            "the analysis cells are reported: {m:?}"
        );
        assert!(
            m.muu.is_finite()
                && m.muv.is_finite()
                && m.mvv.is_finite()
                && m.mu1.is_finite()
                && m.mv1.is_finite(),
            "the whole-patch bound is certified and finite, first-derivative sups \
             included: {m:?}"
        );
        // **A PLANAR wall certifies exactly zero**, and that is the
        // producer's own admitted reading of a `0.0` here — "a
        // genuinely tight face" ([`budget::FaceMeasure::worst_cert`]).
        // The other reading that field names, a face that certified
        // nothing, is excluded by the discriminant the same doc names:
        // this fixture's own `tessellate` result, which the `expect`
        // above took. The C9 ring padded every operation one step
        // outward, so a flat wall's second-derivative bound came out
        // subnormal-positive and its certificate with it; the backend
        // pads only where the operation is inexact, so a plane's
        // certificate is the exact `0` the reals give.
        assert!(
            m.worst_cert.is_finite() && m.worst_cert >= 0.0,
            "the face's worst certificate is recorded: {m:?}"
        );
        // What a bug can still break, which the strict `> 0.0` above
        // was standing in for: a CURVED face certifying exactly zero
        // is a bound nothing computed, not a tight one.
        assert!(
            m.worst_cert > 0.0 || (m.muu == 0.0 && m.muv == 0.0 && m.mvv == 0.0),
            "a face whose second-derivative bound is nonzero certified EXACTLY zero, \
             so its certificate is one nothing computed rather than a tight face: {m:?}"
        );
        assert!(
            m.worst_dev.is_nan() && m.worst_ratio.is_nan() && m.dev_samples == 0,
            "Mode::Sizing does not resample: {m:?}"
        );
        assert!(
            m.u.1 > m.u.0 && m.v.1 > m.v.0,
            "the trim box is a box: {m:?}"
        );
    }

    // THE BOUND BELONGS TO THE FACE IT IS FILED UNDER.
    //
    // The whole-patch bound reaches this row through
    // `nurbs_cert::face_bound`'s per-tessellation memo, which is keyed
    // by `FaceKey` — and a memo that returns the wrong entry (or any
    // entry) is invisible to every assertion above, because each one
    // reads a single row in isolation. This fixture can see it: the
    // loft's walls carry genuinely different Hessians (the two
    // trapezoid-slanted walls, the two straight ones), so a lookup
    // that stopped keying would collapse them all onto one value.
    //
    // Distinctness rather than pinned numbers on purpose — the values
    // are a certified bound's business and may legitimately move; that
    // they DIFFER between differently-shaped walls may not.
    let bounds: Vec<(u64, u64, u64)> = measures
        .iter()
        .map(|m| (m.muu.to_bits(), m.muv.to_bits(), m.mvv.to_bits()))
        .collect();
    let distinct: std::collections::HashSet<_> = bounds.iter().collect();
    assert!(
        distinct.len() > 1,
        "every measured face got the same whole-patch bound, so the per-face \
         lookup is not keying on the face: {bounds:?}"
    );
}

/// The deviation pass samples, and every sample is dominated by its
/// own triangle's certificate — `worst_ratio` is that check for the
/// whole face, one number, carried out of the kernel instead of
/// asserted inside it.
///
/// # The ceiling is monotone in the safe direction, so there is a floor
///
/// `worst_ratio = d / (cert + ε) ≤ 1` gets EASIER as the certificate
/// grows: a bound loose enough to be worth #320's attention passes it
/// by a wider margin than a tight one, and the row would report green
/// hardest exactly where the budget question is sharpest. The floor
/// below is the other side of that bracket.
///
/// **It applies where the CERTIFICATE is the denominator, and ε is
/// what decides where that is.** This loft's fourth wall is planar: it
/// certifies at ~5e-17 while its sampled deviation is ~5e-16, so ε
/// dominates its ratio outright — measured 5e-7, 5e-10 and 5e-4 at the
/// default, 1e-6 and 1e-12 legs, three orders apart on one face with no
/// mesh change at all. `worst_cert > eps` separates that face from the
/// three curved walls with orders of margin at every leg (7e-4 against
/// 1e-6 on one side, 5e-17 against 1e-12 on the other), and it is the
/// condition under which a floor is about the certificate at all.
///
/// **The floor is BRACKETED from both sides, and the bracket is
/// narrow.** Measured on this fixture through this row's own arming,
/// over δ ∈ [1e-4, 1e3] — seven orders of magnitude — at four ε legs
/// (default, 1e-6, 1e-9, 1e-12): the gated ratio runs **0.1667 to
/// 0.4966**, rising monotonically as δ shrinks toward an asymptote
/// near 0.5 and **bottoming out at 1/6** once the sizing reaches its
/// coarsest grid, where it stays for every δ above ~10. So the
/// legitimate population has a floor it REACHES rather than
/// approaches, and [`RATIO_FLOOR`] sits **1.67×** under it.
///
/// The other side of the bracket is what the row must still catch: a
/// **5×** loosening of `grid.cert` drops the worst ratio to **0.0971**
/// (measured). The admissible interval is therefore
/// `[0.0971, 0.1667]` and 0.1 sits near its bottom. A safer-looking
/// 0.05 would triple the headroom and **stop catching the only
/// loosening anyone has demonstrated**, which is the trade this
/// constant is: sensitivity to a 10× loose certificate, bought with
/// 1.67× of margin against the coarsest mesh the sizing will build.
///
/// An earlier version of this doc claimed 4.5× from a δ ∈ [3e-4, 2e-2]
/// band; that figure was an artefact of the band, and the reviewer who
/// widened it was right.
///
/// # What this row is NOT about
///
/// Only the NURBS lane resamples (`trimmed`'s `dev_samples_per_edge`
/// is `None` for `Lane::Cylinder`), so `cert::cert_cylinder` — which
/// certifies every cylinder triangle in both tessellation lanes — is
/// falsified by nothing here, and by nothing in any build. The
/// assertion messages say NURBS for that reason. The gap is real and
/// is not this row's to close: giving the meter a cylinder row means a
/// `FaceMeasure` whose NURBS-only columns have no meaning, which is a
/// change to the consumer contract in `tools/`. **Known and unfixed** —
/// do not read this row's silence about cylinders as coverage.
#[test]
fn the_deviation_pass_samples_and_stays_under_its_certificates() {
    let body = sweep::test_support::finished(
        "the loft prism",
        loft_prism_on_nets(Tol::witness()),
        Tol::witness(),
    );
    budget::arm(Mode::Deviation {
        samples_per_edge: 6,
    });
    assert_eq!(budget::deviation_samples(), Some(6));
    mesh::tessellate(&body, 6e-3, Tol::witness()).expect("tessellates");
    let measures = budget::take();
    assert!(!measures.is_empty());
    // The run's own ε, read the way the kernel reads it rather than
    // transcribed: the floor's applicability test is a comparison
    // against it, and CI drives this suite at one leg while the ε
    // battery drives the crate at three.
    //
    // A BARE f64 where production code would name an operation on
    // `sizing::Eps`: the reason is `common::eps`'s doc, and it is that
    // `tests/` cannot see a `pub(crate)` type. The comparison below
    // (`worst_cert > eps`) is an `Eps::separates` in every sense but
    // the spelling.
    let eps = common::eps();
    for m in &measures {
        assert!(m.dev_samples > 0, "resampling ran: {m:?}");
        // The falsification, in the one form that carries it:
        // `worst_ratio` is the largest `d / (cert + eps)` over every
        // sample on every triangle, so `<= 1` says each sample was
        // dominated by ITS OWN triangle's certificate.
        //
        // `worst_dev <= worst_dev_cert + eps` is deliberately NOT
        // asserted beside it: `worst_dev_cert` is the certificate of
        // the triangle `worst_dev` came from, so that inequality is
        // one term of the maximum above and cannot fail unless this
        // one does.
        assert!(
            m.worst_ratio <= 1.0,
            "a NURBS triangle's samples exceeded its own certificate: {m:?}"
        );
        // The floor, on the faces whose ratio the certificate decides.
        if m.worst_cert > eps {
            assert!(
                m.worst_ratio >= RATIO_FLOOR,
                "a NURBS face's certificate is more than {:.0}x the deviation it \
                 bounds (worst d/(cert+eps) = {}, floor {RATIO_FLOOR}, measured \
                 minimum over seven orders of delta 0.1667) — the ceiling above \
                 cannot see this direction, which is the one #320 is about: {m:?}",
                1.0 / RATIO_FLOOR,
                m.worst_ratio
            );
        }
    }
}

/// The measurement does not perturb what it measures: the mesh is
/// byte-identical armed and disarmed (D9 determinism, which the meter
/// must not be an exception to).
#[test]
fn arming_the_meter_does_not_change_the_mesh() {
    let body = sweep::test_support::finished(
        "the loft prism",
        loft_prism_on_nets(Tol::witness()),
        Tol::witness(),
    );
    let plain = mesh::tessellate(&body, 6e-3, Tol::witness()).expect("tessellates");
    budget::arm(Mode::Deviation {
        samples_per_edge: 6,
    });
    let metered = mesh::tessellate(&body, 6e-3, Tol::witness()).expect("tessellates");
    let measures = budget::take();
    // Non-emptiness FIRST: `all()` on an empty slice is `true`, so a
    // meter that recorded nothing would sail through the next line.
    assert!(!measures.is_empty(), "the loft's NURBS walls were measured");
    assert!(measures.iter().all(|m| m.dev_samples > 0), "resampling ran");
    assert_eq!(plain.positions.len(), metered.positions.len());
    for (a, b) in plain.positions.iter().zip(&metered.positions) {
        assert_eq!(
            (a.x.to_bits(), a.y.to_bits(), a.z.to_bits()),
            (b.x.to_bits(), b.y.to_bits(), b.z.to_bits()),
            "a metered tessellation must be bit-identical to an unmetered one"
        );
    }
    // `zip` stops at the shorter side, so a metered run that dropped a
    // patch would compare only the survivors and pass.
    assert_eq!(plain.patches.len(), metered.patches.len());
    for (a, b) in plain.patches.iter().zip(&metered.patches) {
        assert_eq!(a.face, b.face);
        assert_eq!(a.triangles, b.triangles);
    }
}

/// **The lanes run on rayon workers, and never on the caller** — the
/// row that holds `tessellate`'s per-face dispatch to being D9 idiom 1.
///
/// The goldens row next door proves the mesh is the same bytes at one
/// and four threads. That claim is also true of a tessellator with no
/// parallelism in it at all, so on its own it cannot tell "the map is
/// schedule-invariant" from "the map went away". This one can: an
/// indexed `par_iter` collected by a caller that is not itself a pool
/// worker injects its job and parks on a latch, so no lane can run on
/// the calling thread. A serial arm added under some face-count
/// threshold — the remedy
/// `work/perf/parallel-map-costs-a-fixed-price-on-a-cheap-body.md`
/// argues against — would run every lane here and turn this red.
///
/// It is a fact about rayon rather than about scheduling luck, which is
/// why the assertion is on WHERE a lane ran and not on how many
/// threads shared the work: how many workers a 4-thread pool actually
/// wakes for a small body is a race, and a row asserting two would be
/// flaky on a loaded runner.
#[test]
fn no_face_lane_runs_on_the_thread_that_called_tessellate() {
    let body = sweep::test_support::swept_elbow_lofted(Tol::witness()).body;
    budget::arm(Mode::Sizing);
    mesh::tessellate(&body, 1e-2, Tol::witness()).expect("tessellates");
    let threads = budget::lane_threads();
    let here = budget::lane_ran_on_caller();
    let _ = budget::take();
    assert!(
        threads > 0,
        "the meter saw no lane at all — it was armed and a body was tessellated"
    );
    assert!(
        !here,
        "a face's lane ran on the thread that called `tessellate`: the per-face \
         dispatch is not the parallel map any more (it saw {threads} thread(s))"
    );
}
