//! The demo-scene K-telemetry sweep (M4 PR 8b, D3): rebuilds a NAMED
//! SUBSET of the tour's scenes at the recording scalar [`Probe`] — the
//! SAME generic constructors the f64 tour runs, so there is no
//! duplicated scene data to drift — and dumps every recorded
//! `MarginSample` as CSV in
//! the M2 K-report file convention (`shape,predicate,margin,
//! band_zero,band_escalate,outcome`), shapes namespaced
//! `demo/<scene>` (the corpus harness `m4_pr8_k_probe.rs` namespaces
//! `corpus/<doc>`).
//!
//! Per body the sweep mirrors `crate::run_body`'s validation ladder
//! (tiers 1 + 2, then 3′ with declared contacts for boolean results
//! or plain tier 3 otherwise, the gate's certificate continued to the
//! volume through [`crate::gated`] — a number, or a bracket where the
//! schedule cannot reach the reporting target at this ε) — minus the
//! mesh/STL/STEP export lanes: they are not in the K sweep's corpus
//! (the mesh lanes do decide against the band, under their own funnel
//! names, which `crates/mesh/tests/route_rows.rs` pins).
//! Each body's volume reading goes to stderr as one tab-separated
//! record, `k_probe(demo)\tvolume\t<scene>\t<label>\t<number|bracket>\t<lo>\t<hi>`
//! (`lo`/`hi` the enclosure's ends), which
//! `tests/k_probe_brackets.rs` reads.
//! The lily's wall probes carry the refusal-path samples the M2 report
//! asked for (refusal-path predicates never sample on all-valid
//! corpora). The bowtie row that used to ride beside them left with the
//! finale scene (LIB-RETTAIL); its refusal is pinned in the profile
//! crate's own validation suite now, outside the K sweep.
//!
//! **The subset is the `use` list below and nothing else, said out
//! loud** (M9-5; this sentence used to claim "every tour scene", which
//! was already untrue of `klein`, `skinned`, `ring` and `tube`). A
//! scene joins the sweep when its own margin POPULATION is worth
//! measuring, not automatically: every addition changes the
//! distribution the `k-lint` gate compares, so it is a baseline
//! re-derivation under the K-REPORT runbook rather than a free import.
//! `twopeg` is deliberately out on exactly that ground — its ops are
//! already sampled through `bossplate` (transverse curved union) and
//! `crosslap` (a declared REST union).
//!
//! One process per ε (`Tolerance` is a OnceLock):
//!
//! ```sh
//! CAD_TOLERANCE_EPS=1e-6 cargo run -- k-probe /tmp/demos-eps-1e-6.csv
//! ```

use std::io::Write as _;

use pncad::geom_core::k_stats::{self, Probe, SampleOutcome};
use pncad::topo::{Body, ContactRecords, MassMeasurement, Stop};

use crate::{
    az, bodies, bool_bodies, bossplate, bracket, crosslap, curvedcut, cutaway, heatsink,
    letterforms, lily, projectbox, rocker,
};
use pncad::geom_core::Tol;

/// One probed body: label, body, declared contacts if it is a boolean
/// result (selects the 3′ gate, exactly as in `run_body`).
type ProbeBody = (String, Body<Probe>, Option<ContactRecords>);

fn plain(name: &str, b: Body<Probe>) -> ProbeBody {
    (name.to_string(), b, None)
}

fn seamed(name: &str, bb: pncad::topo::BooleanBody<Probe>) -> ProbeBody {
    let contacts = bb.contacts().clone();
    (name.to_string(), bb.body.into_body(), Some(contacts))
}

/// Tiers 1 and 2, then the gate a body that is not at rest passes,
/// continued to the number through [`gated`] at `Probe`. This is not
/// `run_body`'s path: the tour measures the certificate its finish
/// already holds (`AtRestBody::measure`), while the K sweep measures
/// through [`gated`] so that every sample the gate and the measurement
/// take lands in the sweep's counts.
fn validate_probe(
    label: &str,
    body: &Body<Probe>,
    contacts: Option<&ContactRecords>,
    tol: Tol,
) -> MassMeasurement<Probe> {
    pncad::topo::validate(body).unwrap_or_else(|e| panic!("{label}: tier 1 at Probe: {e:?}"));
    pncad::topo::validate_closed(body)
        .unwrap_or_else(|e| panic!("{label}: tier 2 at Probe: {e:?}"));
    gated(label, body, contacts, tol)
}

fn outcome_str(o: SampleOutcome) -> &'static str {
    // The ONE spelling of the sweep's outcome vocabulary lives
    // on the enum, because `tools/k-lint` has to read what this
    // writes and a hand-kept copy on each side of that boundary
    // silently disarmed the E6 driver gate once already.
    o.token()
}

/// Builds one scene group under a fresh recording, validates its
/// bodies, and appends every sample as a `demo/<scene>` CSV row.
fn sweep<F: FnOnce() -> Vec<ProbeBody>>(
    csv: &mut String,
    total: &mut usize,
    unnamed: &mut usize,
    scene: &str,
    build: F,
    tol: Tol,
) {
    k_stats::start_recording();
    let bodies = build();
    for (label, body, contacts) in &bodies {
        let reading = validate_probe(label, body, contacts.as_ref(), tol);
        let kind = if reading.stop == Stop::Met {
            "number"
        } else {
            "bracket"
        };
        let e = reading.enclosure.enclosure();
        eprintln!(
            "k_probe(demo)\tvolume\t{scene}\t{label}\t{kind}\t{:e}\t{:e}",
            e.volume_lo.0, e.volume_hi.0
        );
    }
    let samples = k_stats::take_samples();
    *total += samples.len();
    for s in &samples {
        if s.predicate == pncad::geom_core::UNNAMED_PREDICATE {
            *unnamed += 1;
        }
        csv.push_str(&format!(
            "demo/{scene},{},{:e},{:e},{:e},{}\n",
            s.predicate,
            s.margin,
            s.band_zero,
            s.band_escalate,
            outcome_str(s.outcome)
        ));
    }
    eprintln!("k_probe(demo): {scene}: {} samples", samples.len());
}

/// A scene pinned to stop at this ε, while the row that owns the fix
/// stays open: `build` must panic with a message carrying every piece
/// of `says`, so the pin goes red the day the scene builds or stops
/// some other way. Its samples are dropped, as a scene that stopped
/// has no population to report.
fn pinned_stop<F: FnOnce() -> Vec<ProbeBody> + std::panic::UnwindSafe>(
    scene: &str,
    eps: f64,
    says: &[&str],
    build: F,
) {
    k_stats::start_recording();
    let stopped = std::panic::catch_unwind(build);
    drop(k_stats::take_samples());
    let message = match stopped {
        Ok(_) => panic!(
            "k_probe(demo): {scene} is pinned to stop at ε = {eps:e} on {says:?}, and it built"
        ),
        Err(payload) => payload
            .downcast_ref::<String>()
            .cloned()
            .or_else(|| payload.downcast_ref::<&str>().map(|s| (*s).to_string()))
            .unwrap_or_default(),
    };
    assert!(
        says.iter().all(|piece| message.contains(piece)),
        "k_probe(demo): {scene} is pinned to stop at ε = {eps:e} on {says:?}, it stopped otherwise: {message}"
    );
    eprintln!("k_probe(demo): {scene}: pinned stop at ε = {eps:e}, as pinned");
}

/// The sweep entry point (`demo-tour k-probe [out.csv]`; stdout when
/// no path is given).
pub fn run(out: Option<String>, tol: Tol) {
    let eps = tol.eps();
    let mut csv = String::from("shape,predicate,margin,band_zero,band_escalate,outcome\n");
    let (mut total, mut unnamed) = (0usize, 0usize);
    let s = &mut csv;
    let t = &mut total;
    let u = &mut unnamed;

    sweep(
        s,
        t,
        u,
        "bracket",
        || vec![plain("bracket", bracket::probe_body(tol))],
        tol,
    );
    // The chamfer verb's own K row. What this scene actually meters is
    // `BlendDecision::{ChainArm, ConvexitySign, FaceClearance,
    // CornerIndependence}` — NOT `sweep::blend::BlendDecision::ChainG1`, which fires only
    // at a vertex where exactly two requested links meet, and a v1
    // chamfer request that can be granted has none (every corner is
    // trivalent and fully requested, so every chain is one link and
    // has no junctions). `chain_arm` is the lever gate inside the
    // dihedral fold and reaches the funnel on every link.
    sweep(
        s,
        t,
        u,
        "spacer",
        || vec![plain("spacer", bodies::spacer(tol).0)],
        tol,
    );
    sweep(
        s,
        t,
        u,
        "plate",
        || vec![plain("plate", bodies::plate(tol))],
        tol,
    );
    sweep(
        s,
        t,
        u,
        "vase",
        || vec![plain("vase", bodies::vase(tol))],
        tol,
    );
    sweep(
        s,
        t,
        u,
        "sheave",
        || vec![plain("sheave", bodies::sheave(tol).0)],
        tol,
    );
    sweep(
        s,
        t,
        u,
        "chute",
        || vec![plain("chute", bodies::chute(tol).0)],
        tol,
    );
    // The fillet gates are reified K-funnel predicates (S2's seven, and
    // the 3-D blend battery), so the rocker's profile corners and its
    // keyhole creases get their own sweep group.
    sweep(
        s,
        t,
        u,
        "rocker",
        || vec![plain("rocker", rocker::build(tol).1)],
        tol,
    );
    // The tilted cut's quadrature-lane predicates (props_quad_*)
    // record here too.
    sweep(
        s,
        t,
        u,
        "tiltedcut",
        || {
            let cut = curvedcut::build::<Probe>(tol);
            vec![
                plain("tiltedcut_above", cut.above),
                plain("tiltedcut_below", cut.below),
            ]
        },
        tol,
    );
    sweep(
        s,
        t,
        u,
        "bossplate",
        || {
            // Routed the way the stop routes it (`crate::declares_no_contacts`).
            let bb = bossplate::build::<Probe>(tol);
            vec![if crate::declares_no_contacts(bb.contacts()) {
                plain("bossplate", bb.body.into_body())
            } else {
                seamed("bossplate", bb)
            }]
        },
        tol,
    );
    sweep(
        s,
        t,
        u,
        "die",
        || vec![seamed("die", bool_bodies::die(tol).0)],
        tol,
    );
    sweep(
        s,
        t,
        u,
        "table",
        || vec![seamed("table", bool_bodies::table(tol).0)],
        tol,
    );
    sweep(
        s,
        t,
        u,
        "voidbox",
        || vec![seamed("voidbox", bool_bodies::voidbox(tol))],
        tol,
    );
    sweep(
        s,
        t,
        u,
        "letterforms",
        || {
            let (two, three, _) = letterforms::build(tol);
            vec![seamed("silhouette", two), seamed("silhouette3", three)]
        },
        tol,
    );
    sweep(s, t, u, "az", || vec![seamed("az", az::build(tol))], tol);
    sweep(
        s,
        t,
        u,
        "crosslap",
        || {
            let (a, b, glued, b_lifted) = crosslap::build(tol);
            vec![
                seamed("crosslap_a", a),
                seamed("crosslap_b", b),
                seamed("crosslap_glued", glued),
                plain("crosslap_exp_b", b_lifted),
            ]
        },
        tol,
    );
    sweep(
        s,
        t,
        u,
        "projectbox_cutaway",
        || {
            // The cutaway splits the SAME box the projectbox stop ships, so
            // the two scenes share one sweep group (rebuilding the 15-op
            // chain per group would double-count its samples).
            //
            // What this group meters is the section's SHAPE, not its
            // shipped PLACEMENT. Since the montage-v3 cell merge the stop
            // renders the halves through `cutaway::sectioned_beside`,
            // which puts them `SECTION_GAP` = 5 m along +x so the pair and
            // the whole box share one cell; the probe takes
            // `cutaway::build`'s output where it stands. Same ops, same
            // halves, coordinates 5 m apart — and telemetry about
            // predicate conditioning is better read at the origin than at
            // a presentation offset.
            let (acc, _vol) = projectbox::build::<Probe>(tol);
            let boxbody = acc.body.clone();
            let ((above, below), _numbers) = cutaway::build(&boxbody, tol);
            vec![
                seamed("projectbox", acc),
                plain("cutaway_above", above),
                plain("cutaway_below", below),
            ]
        },
        tol,
    );
    sweep(
        s,
        t,
        u,
        "heatsink",
        || {
            heatsink::probe_solids(tol)
                .into_iter()
                .enumerate()
                .map(|(i, body)| plain(&format!("heatsink_{}", [5, 7, 9][i]), body))
                .collect()
        },
        tol,
    );
    // The fairy lantern: the only WINDOWED TUBE built from world-
    // coordinate intent in the corpus (torus segments), plus
    // doubly-truncated sphere zones and crescent-section blades swept
    // along arching spines.
    let lily = || {
        lily::plant::<Probe>(tol)
            .into_iter()
            .map(|piece| (piece.name.to_string(), piece.body, piece.contacts))
            .collect()
    };
    sweep(s, t, u, "lily", lily, tol);
    // The curved-support fillet arms' own K row, and the ONLY scene that
    // reaches `sweep::blend::BlendDecision::SupportCoaxiality`: every other filleted or
    // chamfered body in this corpus has plane supports, and that
    // predicate is metered only on a CURVED pair. The `spacer`
    // precedent, one verb over.
    sweep(
        s,
        t,
        u,
        "budrim",
        || vec![plain("budrim", bodies::bud_rim(tol))],
        tol,
    );
    // Refusal-path samples again (the M2 K report's standing gap): the
    // lily's walls, run at the probe scalar, and their margins record
    // here — wall 7's carve builds, so that wall records the decisions
    // of a whole tilted sphere cut.
    let lily_walls = || {
        lily::wall_probes::<Probe>(tol);
        Vec::new()
    };
    // At `Probe` wall 2's lantern weld refuses at the interior-loop
    // guard at every row, where `f64` welds: the neck cone × arch torus
    // section is the march's, and the recording scalar has none
    // (`NoLane { scalar: "telemetry probe" }`,
    // `work/sect/the-recording-scalar-has-no-ssi-lane.md`).
    pinned_stop(
        "lily_walls",
        eps,
        &[
            "the lantern welds onto the arch",
            "CurvedPairUnsupported { op: Some(Union), site: InteriorLoopGuard",
            "kind: Cone",
            "other_kind: Torus",
        ],
        lily_walls,
    );

    // Pinned at main's count, checked after the dump is written: the
    // pair-section placement reads its listing signs unnamed
    // (`work/onecopy/the-pair-section-placement-records-unnamed-samples-at-probe.md`).
    // Zero once that row lands.
    const UNNAMED_PINNED: usize = 104;
    eprintln!("k_probe(demo): eps={eps:e}, {total} samples");
    match out {
        Some(path) => {
            let mut f = std::fs::File::create(&path).expect("create k-probe output file");
            f.write_all(csv.as_bytes()).expect("write csv");
            eprintln!("k_probe(demo): wrote {path}");
        }
        None => print!("{csv}"),
    }
    assert_eq!(
        unnamed, UNNAMED_PINNED,
        "<unnamed> must be unreachable from shipped decide paths, save the pinned count"
    );
}

/// A gate's certificate, measured on at the printed precision.
///
/// Both gates run a certified quadrature (tier 3's check 7 and 3′'s
/// are the same check), so every body here is measured by the gate it
/// was already going to pass through and by nothing else. A body whose
/// faces stop short of the precision is VALID, and what the tour reports
/// for it is the bracket its measurement reached; a refusal is a body
/// with no volume at all, and stays fail-loud.
fn continued<T: Gated>(
    label: &str,
    certificate: pncad::topo::SignCertificate<'_, T>,
) -> MassMeasurement<T> {
    certificate
        .measure(crate::printed())
        .unwrap_or_else(|refusal| panic!("{label}: mass properties failed: {refusal}"))
}

/// The scalars a body is gated and measured at: the K sweep's
/// recording `Probe`.
trait Gated: pncad::geom_core::CertifiedBounds + pncad::topo::CertifiedPolicy {}

impl<T> Gated for T where T: pncad::geom_core::CertifiedBounds + pncad::topo::CertifiedPolicy {}

/// The tier-3 or tier-3′ gate a body that is not at rest passes — 3′
/// with the op's contact records for a boolean result, plain tier 3
/// otherwise (on contact-free bodies the two agree) — continued to the
/// number where the quadrature can reach it: the same gates the tour's
/// finish runs, at the K sweep's scalar.
fn gated<T: Gated>(
    label: &str,
    body: &Body<T>,
    contacts: Option<&ContactRecords>,
    tol: Tol,
) -> MassMeasurement<T> {
    match contacts {
        Some(contacts) => continued(
            label,
            pncad::topo::validate_pseudomanifold_certificate(body, contacts, tol).unwrap_or_else(
                |e| panic!("{label}: tier-3' (contact-record) validation failed: {e:?}"),
            ),
        ),
        None => continued(
            label,
            pncad::topo::validate_geometric_certificate(body, tol)
                .unwrap_or_else(|e| panic!("{label}: tier-3 geometric validation failed: {e:?}")),
        ),
    }
}
