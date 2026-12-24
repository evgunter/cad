//! **Near-tangent pierce poses build their closed form or refuse typed**:
//! a prism's corner on the near face of a cube of side 4, the face's
//! plane `d` rad off one of the corner's edges ([`NtPrism::near_normal`],
//! JOIN's census poses bit for bit), every op in both orders against the
//! clipping oracle. The poses are where the near-tangent census
//! (`examples/near_tangent_census_probe.rs`), on its sixteenths and off
//! them, measured a classification site refusing
//! `ClassificationInvariant` on valid input, at ε = 1e-9, 1e-6 and
//! 1e-12: a static fixture, so each row's own poses are in the list
//! whichever row runs it.
//!
//! - **A crossing along an edge folded onto a flanker the search never
//!   paired** (`boolean/recl.rs` `resolve_edge_sector`): the wedge's face
//!   holds the cube's edge, and the cube face beside it lies `d` rad off
//!   that face. The fold rule puts the crossing on that nearly coplanar
//!   flanker, whose pair with the wedge's face `pair_search` reads off the
//!   two planes' common line, which swings off the edge by the edge's
//!   in-band offset over `d`. The record is that pair as its codes read it.
//! - **A crossing recorded on the reference's other twin**
//!   (`resolve_bisector_graze`, `resolve_edge_sector`): the ray lies
//!   along a bisector of each solid, and the record names the twin past
//!   the bisector from the start-holder.
//! - **A reference read after an earlier germ rewrote it**
//!   (`find_ref_sector`): one record carries both solids' edges On, on
//!   rays a definite angle apart, and the first event's germ rewrites
//!   both On codes. The reference is read off the codes as first read.
//! - **An unglued corner pair read one carrier at the corner and apart
//!   at the origin** (`boolean/recl.rs` `require_same`,
//!   `boolean/vtxfac.rs`' coplanar lump). The pair is read about the
//!   corner, over the region its coplanarity was read on, so it refuses
//!   as the near-coincidence it is.
//! - **A pierce germ re-read by sector membership** (`boolean/vtxfac.rs`
//!   `pierce_germ_dir`): the germ along a bound read On lies a definite
//!   angle outside the sector at its arm, so neither ray read within.
//!   The ray is the transition's own, and [`GERM_WITNESSES`] build.
//! - **A section edge read in band of a face it bounds**
//!   (`boolean/ops.rs` `describe_edges`): the cube's near face lies
//!   `d` rad off the prism's vertical edge, so at `|d| = ε` the edge's
//!   far vertex lies on the zero band's edge. Certification reads the
//!   section chord's carrier, its ends included: a run whose chord starts
//!   at that vertex reads it as the chord's own origin, in the zero band,
//!   and builds; a run whose chord ends there reads `carrier(t₁)`, one
//!   rounding off the vertex and just in band, and refuses typed as the
//!   input's ([`EDGE_ON_FACES`]), never a desync.
//!
//! [`NtPrism::near_normal`]: crate::common::differential::NtPrism::near_normal

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Tol;
use topo::{BooleanDecision, BooleanError, BooleanResult, ValidationError};

use crate::common::differential::{nt_cube, nt_prisms};

/// `(prism, edge, sixteenths, tilt)`: the census's `"{prism} nt e{edge}
/// a{sixteenths} d{tilt}"`, each beside the site it refused at and the
/// ε row: `germ` the pierce germ, `coplanar` the coplanar lump, `recl`
/// the ON sector pair, `describe` the minted edges' description, `edge`
/// the edge-sector crossing, `twin` the reference's other twin,
/// `reference` the reference read after a germ, `shipped` contact
/// records the result's geometry no longer confirmed.
const POSES: [(&str, usize, f64, f64); 55] = [
    ("Lbot", 0, 12.0, -1e-9),    // germ, ε = 1e-9
    ("Lmirror", 0, 12.0, -1e-9), // germ, ε = 1e-9
    ("Ltop", 0, 12.0, -1e-9),    // germ, ε = 1e-9
    ("convex", 0, 3.0, 1e-5),    // coplanar, ε = 1e-9
    ("w345", 1, 4.0, 1e-5),      // coplanar, ε = 1e-9
    ("w60", 1, 4.0, 1e-5),       // coplanar, ε = 1e-9
    ("convex", 0, 11.0, -1e-6),  // recl, ε = 1e-9
    ("w345", 1, 11.0, -1e-5),    // recl, ε = 1e-9
    ("w60", 1, 11.0, -1e-5),     // recl, ε = 1e-9
    ("Lbot", 0, 12.0, -1e-6),    // germ, ε = 1e-6
    ("Lmirror", 1, 0.0, -1e-6),  // germ, ε = 1e-6
    ("Ltop", 0, 12.0, -1e-6),    // germ, ε = 1e-6
    ("convex", 0, 3.0, 1e-4),    // coplanar, ε = 1e-6
    ("w60", 1, 4.0, 1e-4),       // coplanar, ε = 1e-6
    ("convex", 0, 11.0, -1e-4),  // recl, ε = 1e-6
    ("w345", 1, 11.0, 1e-4),     // recl, ε = 1e-6
    ("w60", 1, 11.0, -1e-4),     // recl, ε = 1e-6
    ("asym", 2, 1.0, 1e-7),      // germ, ε = 1e-12
    ("convex", 0, 10.0, -1e-7),  // germ, ε = 1e-12
    ("notch307", 2, 1.0, 1e-7),  // germ, ε = 1e-12
    ("convex", 0, 3.0, 1e-7),    // coplanar, ε = 1e-12
    ("w345", 1, 4.0, 1e-7),      // coplanar, ε = 1e-12
    ("w60", 1, 4.0, 1e-7),       // coplanar, ε = 1e-12
    ("convex", 0, 11.0, -1e-7),  // recl, ε = 1e-12
    ("w345", 1, 11.0, 1e-7),     // recl, ε = 1e-12
    ("w60", 1, 11.0, -1e-7),     // recl, ε = 1e-12
    ("convex", 0, 4.0, 1e-5),    // recl, ε = 1e-9
    ("Ltop", 0, 12.0, 1e-9),     // germ, ε = 1e-9
    ("Ltop", 2, 13.0, -1e-9),    // describe, ε = 1e-9
    ("Lbot", 2, 9.0, 1e-9),      // describe, ε = 1e-9
    ("Lmirror", 2, 9.0, -1e-9),  // describe, ε = 1e-9
    ("asym", 2, 13.0, -1e-9),    // describe, ε = 1e-9
    ("w345", 1, 12.0, 1e-7),     // edge, ε = 1e-12
    ("w345", 1, 12.0, 1e-8),     // edge, ε = 1e-12
    ("w345", 1, 12.0, 1e-9),     // edge, ε = 1e-12
    ("w345", 1, 3.0, -1e-7),     // edge, ε = 1e-12
    ("w345", 1, 3.0, -1e-8),     // edge, ε = 1e-12
    ("w345", 1, 3.0, -1e-9),     // edge, ε = 1e-12
    ("w345", 1, 11.0, -1e-7),    // edge, ε = 1e-12
    ("w345", 1, 11.0, -1e-8),    // edge, ε = 1e-12
    ("w345", 1, 11.0, -1e-9),    // edge, ε = 1e-12
    ("w345", 1, 3.7, 1e-7),      // twin, ε = 1e-6
    ("w345", 1, 3.7, -1e-7),     // twin, ε = 1e-6
    ("w345", 1, 3.8, 1e-7),      // twin, ε = 1e-6
    ("w345", 1, 3.8, -1e-7),     // twin, ε = 1e-6
    ("w345", 1, 11.7, 1e-7),     // edge, ε = 1e-6
    ("w345", 1, 11.7, -1e-7),    // twin, ε = 1e-6
    ("w345", 1, 11.8, 1e-7),     // twin, ε = 1e-6
    ("w345", 1, 11.8, -1e-7),    // twin, ε = 1e-6
    ("vee300", 0, 11.75, -1e-7), // reference, ε = 1e-9 and 1e-12
    ("vee300", 0, 11.75, -2e-8), // reference, ε = 1e-12
    ("vee300", 0, 11.75, -2e-9), // reference, ε = 1e-12
    ("w345", 1, 13.0, 1e-8),     // shipped, ε = 1e-12
    ("w345", 1, 13.0, 1e-9),     // shipped, ε = 1e-12
    ("w345", 1, 14.0, 1e-8),     // shipped, ε = 1e-12
];

/// `(ε, prism, edge, sixteenths, tilt, run)`: the runs that build their
/// closed form at that ε row and ship a definite tier-3′ finding, each
/// pinned at what it ships ([`Pinned`], in order). They are
/// FUSE's class (`a-boolean-result-ships-contact-records-its-geometry-no-longer-confirms` (a closed FUSE row; `docs/doc-ledger/fuse-leaves-the-tracker.md`)),
/// which the door does not see until it runs the census over its result
/// (`work/reachhold/boolean-door-runs-the-census-over-its-result.md`):
/// either landing turns these red, to be re-pinned.
const SHIPS_A_FINDING: [Shipped; 1] = [
    // The far end of the prism's edge `e1`, 2 m out, lies within ε of the
    // cube's face, where the cube's edge crosses the prism's top edge.
    (
        1e-6,
        "w345",
        1,
        3.8,
        1e-7,
        "prism ∪ cube",
        &[(
            "EdgeEdgeCross { a: EdgeKey(16v1), b: EdgeKey(31v3), side: None }",
            [2.0, 1.0186570888e-5, 1.0],
        )],
    ),
];

/// The census's poses where only the pierce germ refused on main and
/// every run builds sound at all three ε rows: a germ signed against its
/// transition refuses them or ships them wrong.
const GERM_WITNESSES: [(&str, usize, f64, f64); 5] = [
    ("Lbot", 0, 12.0, -1e-9),
    ("Lmirror", 0, 12.0, -1e-9),
    ("Ltop", 0, 12.0, -1e-9),
    ("Ltop", 0, 12.0, 1e-9),
    ("Lbot", 0, 12.0, -1e-6),
];

/// `(ε, prism, edge, sixteenths, tilt, built)`: poses whose crossing is
/// recorded on a flanker or twin `pair_search` never paired, or on the
/// reference's other twin, with how many of the six runs build at that
/// ε row. A germ left off its record refuses them, and one recorded
/// with codes read off another pair ships them wrong.
const EDGE_WITNESSES: [(f64, &str, usize, f64, f64, usize); 4] = [
    (1e-12, "w345", 1, 12.0, 1e-7, 6),
    (1e-12, "w345", 1, 12.0, 1e-8, 6),
    // The rest refuse typed: `pc ∪` `RechartUnvouched` at both, and the
    // `cp` runs at `d = 1e-7` an escalated carrier pair.
    (1e-6, "w345", 1, 11.7, 1e-7, 2),
    (1e-6, "w345", 1, 11.7, -1e-7, 5),
];

/// The census's poses whose section edge across the prism's bottom or
/// top face meets the far vertex of its vertical edge, `|d|` m off the
/// cube's near face: on the zero band's edge at ε = 1e-9. Which runs
/// refuse depends on the chord's orientation, because certification
/// bounds the chord's carrier and not its vertices: where it runs from
/// the pierce to the vertex, the end sample `carrier(t₁)` lands one
/// rounding off the vertex, ~5e-17 m past the band's edge, and refuses
/// in band; where it runs from the vertex, the vertex is its origin,
/// read in the zero band, and the run builds. The far vertex itself lies
/// `|d|` off the face in the reals, within about 1e-28, so its own reading
/// rests on the face's plane's last digits. It reads within the band on
/// the centroid form, `geom_brep::newell_plane`'s first reading at `f64`;
/// where it rounds past the band (Ltop and asym, 1.000000001477572e-9 on
/// that function's fan), every run refuses at the vertex
/// (`Coincidence(VertexOnFace)`), and the section edge is read at the other
/// poses.
/// `(prism, edge, sixteenths, tilt, runs refusing in band at ε = 1e-9)`.
const EDGE_ON_FACES: [(&str, usize, f64, f64, [&str; 3]); 4] = [
    (
        "Ltop",
        2,
        13.0,
        -1e-9,
        ["prism ∪ cube", "prism ∖ cube", "cube ∩ prism"],
    ),
    (
        "Lbot",
        2,
        9.0,
        1e-9,
        ["prism ∩ cube", "cube ∪ prism", "cube ∖ prism"],
    ),
    (
        "Lmirror",
        2,
        9.0,
        -1e-9,
        ["prism ∪ cube", "prism ∖ cube", "cube ∩ prism"],
    ),
    (
        "asym",
        2,
        13.0,
        -1e-9,
        ["prism ∪ cube", "prism ∖ cube", "cube ∩ prism"],
    ),
];

/// The [`EDGE_ON_FACES`] poses whose far vertex reads past the band at
/// ε = 1e-9, so that every run refuses at the vertex: the only poses, and
/// the only ε, at which that refusal stands for the section edge's.
const VERTEX_ON_THE_EDGE: [&str; 2] = ["Ltop", "asym"];

/// A pose, one of its runs, and the findings that run ships.
type Shipped = (
    f64,
    &'static str,
    usize,
    f64,
    f64,
    &'static str,
    &'static [Pinned],
);

/// A shipped `UnrecordedContact`: its contact's `Debug`, and the point
/// its witness names to within ε. Its margin is the Zero reading that
/// found the contact, so at most ε; the numbers past that are the
/// census's rounding charge, and pinned they would only report it.
type Pinned = (&'static str, [f64; 3]);

/// Why `finding` is not the pinned one, if it is not.
fn pinned_mismatch(finding: &ValidationError, (contact, at): Pinned, eps: f64) -> Option<String> {
    let ValidationError::UnrecordedContact {
        contact: got,
        witness,
        margin,
    } = finding
    else {
        return Some("not an UnrecordedContact".into());
    };
    if format!("{got:?}") != contact {
        return Some(format!("contact {got:?}, pinned {contact}"));
    }
    let point: Vec<f64> = witness
        .trim_start_matches('(')
        .trim_end_matches(')')
        .split(", ")
        .map(|c| c.parse().unwrap_or(f64::NAN))
        .collect();
    let off = (point.len() == 3).then(|| {
        (0..3)
            .map(|i| (point[i] - at[i]).powi(2))
            .sum::<f64>()
            .sqrt()
    });
    if !off.is_some_and(|d| d <= eps) {
        return Some(format!("witness {witness}, pinned {at:?} within ε"));
    }
    match margin.map(geom_core::MarginDiag::diagnostic_f64_for_error_text) {
        Some(geom_core::ErrorTextReading::Value(m)) if (0.0..=eps).contains(&m) => None,
        other => Some(format!("margin {other:?}, not a Zero reading in [0, ε]")),
    }
}

/// One run of a pose: its name, its result, and the closed-form volume.
type Run = (&'static str, Result<BooleanResult<f64>, BooleanError>, f64);

/// A pose's six runs, every op in both orders, against the clipping
/// oracle's closed forms: what is wrong with them, and how many built.
/// A refusal is wrong where it is a kernel defect, as the executed-offer
/// harness reads one (`topo::test_support::offer_key`). A built body is
/// wrong off its closed form by more than ε over its area, or failing
/// tier 3′ on more than an in-band census escalation, unless it ships
/// what [`SHIPS_A_FINDING`] pins at its ε row. An empty result is wrong
/// where the closed form is more than a sliver ε thick over the
/// operands' faces.
fn check_pose((name, edge, a, d): (&str, usize, f64, f64), tol: Tol) -> (Vec<String>, usize) {
    let (wrong, built, _) = check_pose_refusals((name, edge, a, d), tol);
    (wrong, built)
}

/// [`check_pose`], with each run that refused: its op and the refusal's
/// `Debug`.
fn check_pose_refusals(
    (name, edge, a, d): (&str, usize, f64, f64),
    tol: Tol,
) -> (Vec<String>, usize, Vec<(&'static str, String)>) {
    let prisms = nt_prisms();
    let pr = prisms
        .iter()
        .find(|p| p.name == name)
        .unwrap_or_else(|| panic!("no near-tangent prism {name}"));
    let body = pr.body(tol);
    let m = pr.near_normal(edge, a, d);
    let cube = nt_cube(pr.v, m, tol);
    let props =
        topo::mass_properties(&body, tol, topo::test_support::pinned_resolution(tol)).unwrap();
    let (va, vb, common) = (props.enclosure.volume, 64.0, pr.overlap(m));
    // The cube's six faces of side 4.
    let faces = props.enclosure.surface_area + 96.0;
    let runs: [Run; 6] = [
        (
            "prism ∪ cube",
            topo::union(&body, &cube, tol),
            va + vb - common,
        ),
        (
            "cube ∪ prism",
            topo::union(&cube, &body, tol),
            va + vb - common,
        ),
        ("prism ∩ cube", topo::intersect(&body, &cube, tol), common),
        ("cube ∩ prism", topo::intersect(&cube, &body, tol), common),
        (
            "prism ∖ cube",
            topo::subtract(&body, &cube, tol),
            va - common,
        ),
        (
            "cube ∖ prism",
            topo::subtract(&cube, &body, tol),
            vb - common,
        ),
    ];
    let (mut wrong, mut built, mut refused) = (Vec::new(), 0, Vec::new());
    for (op, r, want) in runs {
        let tag = format!("{name} nt e{edge} a{a} d{d:e}, {op}");
        let pinned = SHIPS_A_FINDING
            .iter()
            .find(|&&(eps, n, e, aa, dd, o, _)| {
                (n, e, aa, dd, o) == (name, edge, a, d, op) && (tol.eps() - eps).abs() <= eps * 1e-9
            })
            .map(|&(.., findings)| findings);
        let bb = match &r {
            Err(e) => {
                if topo::test_support::offer_key(e).1 {
                    wrong.push(format!("{tag}: a kernel defect: {e:?}"));
                }
                let text = format!("{e:?}");
                if side_in_band(&text) {
                    wrong.push(format!("{UNREAD}{tag}"));
                }
                refused.push((op, text));
                continue;
            }
            Ok(res) => res.body(),
        };
        let Some(bb) = bb else {
            if want > tol.eps() * faces {
                wrong.push(format!("{tag}: empty, the closed form {want:e}"));
            }
            continue;
        };
        built += 1;
        let props =
            topo::mass_properties(&bb.body, tol, topo::test_support::pinned_resolution(tol))
                .unwrap();
        let slack = tol.eps() * props.enclosure.surface_area;
        if (props.enclosure.volume - want).abs() > slack {
            wrong.push(format!(
                "{tag}: volume {} against the closed form {want}, past ε·area {slack:e}",
                props.enclosure.volume
            ));
        }
        let errors = topo::validate_pseudomanifold(&bb.body, bb.contacts(), tol)
            .err()
            .unwrap_or_default();
        let unread = |e: &ValidationError| {
            matches!(
                e,
                ValidationError::FaceThroughEdgeWedgeUndecided {
                    why: topo::TouchUnread::InBand | topo::TouchUnread::PieceInBand,
                    ..
                } | ValidationError::BoundaryCrossesItselfUndecided {
                    why: topo::TouchUnread::InBand | topo::TouchUnread::PieceInBand,
                    ..
                }
            )
        };
        let escalated = |e: &ValidationError| matches!(e, ValidationError::CensusEscalated { .. });
        // A self-touch's side in band with no escalation beside it
        // ([`UNREAD`]).
        if errors.iter().any(unread) && !errors.iter().any(escalated) {
            wrong.push(format!("{UNREAD}{tag}"));
        }
        // In band: an escalation, or a self-touch whose side is
        // undecided.
        let findings: Vec<ValidationError> = errors
            .into_iter()
            .filter(|e| !escalated(e) && !unread(e))
            .collect();
        match pinned {
            Some(want) => {
                let moved: Vec<String> = if findings.len() == want.len() {
                    findings
                        .iter()
                        .zip(want)
                        .filter_map(|(f, &w)| pinned_mismatch(f, w, tol.eps()))
                        .collect()
                } else {
                    vec![format!(
                        "{} findings, pinned {}",
                        findings.len(),
                        want.len()
                    )]
                };
                if !moved.is_empty() {
                    wrong.push(format!(
                        "{tag}: the pinned findings moved ({}): {findings:#?}",
                        moved.join("; ")
                    ));
                }
            }
            None if !findings.is_empty() => {
                wrong.push(format!("{tag}: fails tier 3′ definitely: {findings:#?}"));
            }
            _ => {}
        }
    }
    (wrong, built, refused)
}

#[test]
fn near_tangent_pierce_poses_build_their_closed_form_or_refuse_typed() {
    // Pinned red at 1e-6: both of one pose's unions build a body whose
    // census reports an aligned face pair `ThinInBand`, standing for an
    // edge-edge escalation it absorbed, where the row accepts only a bare
    // escalation
    // (`work/splitdoor/main-red-near-tangent-pierce-poses-w60-a4-census-undecidable-at-1e-6.md`).
    test_utils::pinned_red::row(
        Tol::witness().eps(),
        &[1e-6],
        "the near-tangent pierce poses",
        &[
            "2 of the poses' runs are wrong",
            "w60 nt e1 a4 d1e-7, prism ∪ cube: fails tier 3′ definitely",
            "w60 nt e1 a4 d1e-7, cube ∪ prism: fails tier 3′ definitely",
            "CensusUndecidable",
            "reason: ThinInBand",
        ],
        near_tangent_pierce_poses_build_their_closed_form_or_refuse_typed_row,
    );
}

/// The row [`near_tangent_pierce_poses_build_their_closed_form_or_refuse_typed`] runs, under its pin.
fn near_tangent_pierce_poses_build_their_closed_form_or_refuse_typed_row() {
    let tol = Tol::witness();
    let mut poses = POSES.to_vec();
    for &(_, n, e, a, d, ..) in &SHIPS_A_FINDING {
        if !poses.contains(&(n, e, a, d)) {
            poses.push((n, e, a, d));
        }
    }
    let lines: Vec<String> = poses
        .into_iter()
        .flat_map(|pose| check_pose(pose, tol).0)
        .collect();
    let wrong: Vec<&str> = lines
        .iter()
        .map(String::as_str)
        .filter(|l| !l.starts_with(UNREAD))
        .collect();
    assert!(
        wrong.is_empty(),
        "{} of the poses' runs are wrong:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
    let got: Vec<&str> = lines
        .iter()
        .map(String::as_str)
        .filter(|l| l.starts_with(UNREAD))
        .collect();
    let want = UNREADS
        .iter()
        .find(|(eps, _)| (tol.eps() - eps).abs() <= eps * 1e-9)
        .map_or(0, |&(_, n)| n);
    assert_eq!(
        got.len(),
        want,
        "the unescalated side-in-band runs at ε = {:e}:\n{}",
        tol.eps(),
        got.join("\n")
    );
}

/// A run line [`check_pose`] reports for a body whose tier 3′ refusal,
/// at rest or at the op's own gate ([`side_in_band`]), holds `FaceThroughEdgeWedgeUndecided` or
/// `BoundaryCrossesItselfUndecided` in band with no `CensusEscalated`
/// beside it: the side of a solid's touch with itself, along an edge
/// lying in its face or at a point, is the one reading in band. It is no pass: the poses'
/// test counts them ([`UNREADS`]), and the witness tests accept them.
const UNREAD: &str = "UNREAD ";

/// Whether an op's refusal is the gate's reading of a self-touch whose
/// side is in band, on a body the op built.
fn side_in_band(refusal: &str) -> bool {
    refusal.contains("BoundaryCrossesItselfUndecided") && refusal.contains("InBand }")
}

/// How many runs of the poses' test read [`UNREAD`], by ε; none at any
/// ε not listed. At ε = 1e-9 the one pose whose unions pinch in band,
/// `Lbot nt e0 a12 d-1e-9`, has `|d| = ε` exactly and builds nothing
/// ([`AT_THE_BANDS_EDGE`]).
const UNREADS: &[(f64, usize)] = &[(1e-6, 2), (1e-12, 3)];

/// A pose: `(prism, edge, sixteenths, tilt)`.
type Pose = (&'static str, usize, f64, f64);

/// The poses' runs pinned to refuse on limb 2's measured in-band
/// escalation, by ε: on the zero band's edge (`|d| = ε`), the
/// [`EDGE_ON_FACES`] class — the section edge from the pierce to the far
/// vertex measures its end one rounding past the band (about `ε + 2e-16`
/// m at ε = 1e-9), in certification arithmetic, so limb 2 escalates on
/// that measured value (`Escalated` on `HullValue`, which the boolean
/// refuses as `Escalated` on `EdgeOnFaces`), the input ambiguous
/// at this ε. No other run of these poses refuses on it.
const BAND_EDGE_RUNS: &[(f64, Pose, &[&str])] = &[
    (
        1e-9,
        ("Lmirror", 0, 12.0, -1e-9),
        &["prism ∪ cube", "cube ∩ prism", "prism ∖ cube"],
    ),
    (
        1e-9,
        ("Ltop", 0, 12.0, -1e-9),
        &["prism ∪ cube", "cube ∩ prism", "prism ∖ cube"],
    ),
    (
        1e-9,
        ("Ltop", 0, 12.0, 1e-9),
        &["prism ∪ cube", "cube ∩ prism", "prism ∖ cube"],
    ),
    (
        1e-6,
        ("Lmirror", 1, 0.0, -1e-6),
        &[
            "prism ∪ cube",
            "prism ∩ cube",
            "cube ∩ prism",
            "prism ∖ cube",
            "cube ∖ prism",
        ],
    ),
    (
        1e-6,
        ("Ltop", 0, 12.0, -1e-6),
        &[
            "prism ∪ cube",
            "cube ∪ prism",
            "cube ∩ prism",
            "prism ∖ cube",
        ],
    ),
];

/// **The germ witness whose tilt is ε exactly, and what its runs refuse
/// on there**, by ε: `|d| = ε`, so the prism edge's far vertex, a metre
/// out, lies `ε` off the cube's face in the reals, on the zero band's
/// edge.
/// - At 1e-9 the vertex reads `1.0000000005662486e-9`, past the band, and
///   every run refuses at it. The digits are the face's plane's:
///   `geom_brep::newell_plane`'s fan passes within `2e-25` m of the face's
///   own vertices, and the centroid form, `2e-18` m off them, read
///   `9.999999994736442e-10`.
/// - At 1e-6 the vertex reads within ε and the unions build, pinched at the
///   corner with that edge along the face: on it over the edge's metre, and
///   off it over the face's two. The side is in band.
///
/// `(ε, pose, runs, a word of their refusal)`.
const AT_THE_BANDS_EDGE: &[(f64, Pose, &[&str], &str)] = &[
    (
        1e-9,
        ("Lbot", 0, 12.0, -1e-9),
        &[
            "prism ∪ cube",
            "cube ∪ prism",
            "prism ∩ cube",
            "cube ∩ prism",
            "prism ∖ cube",
            "cube ∖ prism",
        ],
        "Coincidence(VertexOnFace",
    ),
    (
        1e-6,
        ("Lbot", 0, 12.0, -1e-6),
        &["prism ∪ cube", "cube ∪ prism"],
        "BoundaryCrossesItselfUndecided",
    ),
];

/// Whether a run's refusal is limb 2's measured in-band escalation as
/// the boolean reads it: `Escalated` on [`BooleanDecision::EdgeOnFaces`],
/// decided by limb 2's value predicate (`geom_brep::SectionLimbRead::HullValue`) — the section
/// edge's end measured in the ambiguity band or straddling its edge.
fn measured_in_band(refusal: &str) -> bool {
    refusal.contains("Escalated { decision: EdgeOnFaces")
        && refusal.contains("predicate: Some(\"geom_brep::SectionLimbRead::HullValue\")")
}

/// **The band-edge runs escalate on the measured value**
/// ([`BAND_EDGE_RUNS`]): at their ε each pinned pose's runs that refuse
/// on limb 2's measured value ([`measured_in_band`]) are exactly the pinned ones,
/// and none of them reads as the kernel's limit.
#[test]
fn the_band_edge_runs_escalate_on_the_measured_value() {
    let tol = Tol::witness();
    for (eps, pose, ops) in BAND_EDGE_RUNS {
        if (tol.eps() - eps).abs() > eps * 1e-9 {
            continue;
        }
        let (_, _, refused) = check_pose_refusals(*pose, tol);
        let in_band: Vec<&str> = refused
            .iter()
            .filter(|(_, e)| measured_in_band(e))
            .map(|(op, _)| *op)
            .collect();
        assert_eq!(&in_band, ops, "{pose:?} at ε = {eps:e}: {refused:#?}");
        for (op, e) in &refused {
            assert!(
                !test_utils::kernel_limit::is_kernel_limit(e),
                "{pose:?}, {op}: a band-edge run read as the kernel's limit: {e}"
            );
        }
    }
}

/// **The germ witnesses build every run**, but for the band-edge runs
/// [`BAND_EDGE_RUNS`] pins, which refuse as the input's measured in-band
/// escalation, and those [`AT_THE_BANDS_EDGE`] pins, whose tilt is ε
/// exactly; each refuses as pinned and as nothing else.
#[test]
fn the_pierce_germs_witnesses_build_every_run() {
    let tol = Tol::witness();
    for pose in GERM_WITNESSES {
        let (wrong, built, refused) = check_pose_refusals(pose, tol);
        let wrong: Vec<_> = wrong
            .into_iter()
            .filter(|l| !l.starts_with(UNREAD))
            .collect();
        let here = |eps: f64, p: Pose| p == pose && (tol.eps() - eps).abs() <= eps * 1e-9;
        let at_edge = AT_THE_BANDS_EDGE.iter().find(|w| here(w.0, w.1));
        let pinned: &[&str] = at_edge.map_or_else(
            || {
                let run = BAND_EDGE_RUNS.iter().find(|w| here(w.0, w.1));
                run.map_or(&[] as &[&str], |w| w.2)
            },
            |w| w.2,
        );
        let ops: Vec<&str> = refused.iter().map(|(op, _)| *op).collect();
        assert!(
            wrong.is_empty() && built == 6 - pinned.len() && ops == pinned,
            "{pose:?}: {built} of 6 built, refused {ops:?}, pinned {pinned:?}:\n{}",
            wrong.join("\n")
        );
        for (op, e) in &refused {
            assert!(
                at_edge.map_or_else(|| measured_in_band(e), |w| e.contains(w.3)),
                "{pose:?}, {op}: refuses otherwise than pinned: {e}"
            );
        }
    }
}

#[test]
fn the_edge_and_twin_witnesses_build() {
    // Pinned red at 1e-6: since PR 10097 (a stretch's probe step taken to
    // 29/128 of the escalation) the `d = -1e-7` witness builds three of
    // its six runs, where its parent built all six. The three prism-first
    // runs refuse: at PR 10097 a curved pierce as unsupported, on main an
    // escalated vertex crossing read 9.6e-6 m off, in band. The PR names
    // no such move (`work/scalar/the-345-wedges-edge-witness-refuses-three-runs-since-pr-10097.md`).
    test_utils::pinned_red::row(
        Tol::witness().eps(),
        &[1e-6],
        "the edge and twin witnesses",
        &[
            "w345 nt e1 a11.7 d-1e-7: 3 of 6 built, 5 wanted",
            "prism ∪ cube: Escalated { decision: Crossing(OnEdge)",
            "prism ∩ cube: Escalated { decision: Crossing(OnEdge)",
            "prism ∖ cube: Escalated { decision: Crossing(OnEdge)",
            "predicate: Some(\"topo::ContainRead::Vertex\")",
        ],
        the_edge_and_twin_witnesses_build_row,
    );
}

/// The row [`the_edge_and_twin_witnesses_build`] runs, under its pin.
fn the_edge_and_twin_witnesses_build_row() {
    let tol = Tol::witness();
    let row: Vec<_> = EDGE_WITNESSES
        .iter()
        .filter(|w| (tol.eps() - w.0).abs() <= w.0 * 1e-9)
        .collect();
    if row.is_empty() {
        println!("SKIPPED at this ε: the edge and twin witnesses are poses of ε = 1e-6 and 1e-12");
        return;
    }
    for &&(_, name, edge, a, d, want) in &row {
        let (wrong, built, refused) = check_pose_refusals((name, edge, a, d), tol);
        let wrong: Vec<_> = wrong
            .into_iter()
            .filter(|l| !l.starts_with(UNREAD))
            .collect();
        let refused: Vec<String> = refused.iter().map(|(op, e)| format!("{op}: {e}")).collect();
        assert!(
            wrong.is_empty() && built >= want,
            "{name} nt e{edge} a{a} d{d:e}: {built} of 6 built, {want} wanted:\n{}\nrefused:\n{}",
            wrong.join("\n"),
            refused.join("\n")
        );
    }
}

/// **A section edge read in band of its face refuses as the input's**:
/// at ε = 1e-9 each [`EDGE_ON_FACES`] pose's named runs refuse
/// `Escalated` on [`BooleanDecision::EdgeOnFaces`] with the lever, and
/// its other runs do not refuse it; at ε = 1e-6 and 1e-12, where the
/// census measured none, the vertex reads clearly on or off the face
/// and no run refuses it.
#[test]
fn a_section_edge_read_in_band_of_its_face_refuses_typed() {
    let tol = Tol::witness();
    let at_1e9 = (tol.eps() - 1e-9).abs() < 1e-18;
    let prisms = nt_prisms();
    let mut wrong = Vec::new();
    let mut edge_read = 0;
    for (name, edge, a, d, want) in EDGE_ON_FACES {
        let pr = prisms.iter().find(|p| p.name == name).unwrap();
        let body = pr.body(tol);
        let cube = nt_cube(pr.v, pr.near_normal(edge, a, d), tol);
        let runs = [
            ("prism ∪ cube", topo::union(&body, &cube, tol)),
            ("cube ∪ prism", topo::union(&cube, &body, tol)),
            ("prism ∩ cube", topo::intersect(&body, &cube, tol)),
            ("cube ∩ prism", topo::intersect(&cube, &body, tol)),
            ("prism ∖ cube", topo::subtract(&body, &cube, tol)),
            ("cube ∖ prism", topo::subtract(&cube, &body, tol)),
        ];
        for (op, r) in runs {
            let mut vertex_read = false;
            let in_band = match &r {
                Err(
                    e @ BooleanError::Escalated {
                        decision: BooleanDecision::EdgeOnFaces,
                        ..
                    },
                ) => {
                    let text = e.render(geom_brep::recourse::Reading::Build);
                    if !text.ends_with(
                        "Recourse: move the geometry so each edge and vertex that meets a face lies \
                         clearly on it or clearly off it, and an edge that ends on it leaves it at \
                         a clear angle",
                    ) {
                        wrong.push(format!("{name} {op}: ends otherwise: {text}"));
                    }
                    edge_read += 1;
                    true
                }
                // The far vertex itself read in band, where its distance off
                // the face, `|d|` in the reals within about 1e-28, rounds
                // past the band's zero. Ltop and asym at d = −1e-9 read
                // 9.999999994736444e-10 on `newell_plane`'s centroid form,
                // and 1.000000001477572e-9 on its fan (measured).
                Err(BooleanError::Escalated {
                    decision: BooleanDecision::Coincidence(topo::Coincide::VertexOnFace, _),
                    diag,
                    ..
                }) if at_1e9
                    && VERTEX_ON_THE_EDGE.contains(&name)
                    && diag.predicate == Some(topo::ReduceRead::VertexFaceSide.key()) =>
                {
                    vertex_read = true;
                    true
                }
                _ => false,
            };
            // A pose whose far vertex rounds past the band refuses at the
            // vertex on every run, its section edge not reached: either
            // reading of the band's edge is the input's, by name.
            if vertex_read {
                continue;
            }
            if in_band != (at_1e9 && want.contains(&op)) {
                wrong.push(format!(
                    "{name} nt e{edge} a{a} d{d:e}, {op}: in band {in_band}: {:?}",
                    r.err()
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    // The row's subject, the section edge read in band, is reached at
    // ε = 1e-9 whichever way the band-edge vertices round.
    assert!(
        !at_1e9 || edge_read > 0,
        "the section edge is read in band at some pose"
    );
}

/// **The verdict door certifies the near-tangent bodies whose shared
/// vertex lies within ε off a face, and refuses the same poses past ε.**
/// In each of the first three bodies the Boolean merged the cube face's
/// contact with the prism's edge at ε (the cube placed `d = ±(1 − 1e-6)·1e-9`
/// off it, a millionth of ε inside, so the vertex's reading does not rest
/// on the planes' last digits), so the shared vertex lies just inside ε
/// off the cube face's plane, and the two faces meet about 1–2e-9 off the
/// shared edge, along a segment about 1.9e-9 long (at `d = ±1e-9`:
/// 1.0–2.1e-9 and 1.87e-9, checked outside the kernel at 50 digits): the
/// ε-merge's own residue. A plane through the vertex reads the cube face's corner
/// there by `ψ`'s value at the corner, decided within ε, which DESIGN's
/// "A side, and the order it is read at" concedes ("Order zero is among
/// the lower orders"), so these certify `Embedded`. The same three poses
/// at `d = ±1.5e-9` and `±3e-9`, past ε, do not build: the Boolean reads
/// the vertex between the band's zero and its escalation, on neither side
/// of the face, and refuses typed (`Coincidence(VertexOnFace, _)`), so
/// no body whose vertex lies past ε off a face reaches the door. The
/// apart bodies, `prism ∩ cube` of an [`EDGE_ON_FACES`] pose (Lmirror's,
/// a run that builds there) and of a [`BAND_EDGE_RUNS`] pose, are
/// `Embedded`. The corner reading is pinned in topo's
/// `injective::presentation_rows`
/// (`a_corner_at_a_shared_vertex_is_read_on_the_plane_through_it_within_the_band`).
#[test]
fn the_door_certifies_the_bodies_whose_vertex_lies_within_eps_off_a_face() {
    let tol = Tol::witness();
    if (tol.eps() - 1e-9).abs() > 1e-18 {
        println!("SKIPPED at this ε: the bodies are poses of ε = 1e-9");
        return;
    }
    let prisms = nt_prisms();
    // The op, and the door's verdict on what it built.
    let door = |name: &str, edge: usize, a: f64, d: f64, op: &str| {
        let pr = prisms.iter().find(|p| p.name == name).unwrap();
        let body = pr.body(tol);
        let cube = nt_cube(pr.v, pr.near_normal(edge, a, d), tol);
        let r = match op {
            "prism ∪ cube" => topo::union(&body, &cube, tol),
            "prism ∩ cube" => topo::intersect(&body, &cube, tol),
            "cube ∖ prism" => topo::subtract(&cube, &body, tol),
            other => panic!("no such op {other}"),
        };
        r.map(|built| {
            let bb = built.body().expect("a body");
            let geometric = topo::geometric(&bb.body, tol).expect("tier 3");
            topo::clearance::embedded(
                &geometric,
                bb.body.faces().map(|(k, _)| k).collect(),
                geom_core::Band::linear(tol).expect("a linear band"),
                topo::clearance::Budgets {
                    max_cell_depth: topo::clearance::DEFAULT_MAX_CELL_DEPTH,
                    max_cell_pairs: 1 << 16,
                    max_decisions: topo::clearance::DEFAULT_MAX_DECISIONS,
                },
            )
            .verdict
        })
    };
    let within = [
        ("Ltop", 2, 13.0, -1e-9, "cube ∖ prism"),
        ("Lbot", 2, 9.0, 1e-9, "prism ∪ cube"),
        ("Lmirror", 2, 9.0, -1e-9, "cube ∖ prism"),
    ];
    // At `d = ±1e-9` exactly the vertex lies on the band's edge in the reals,
    // and reads within ε or past it by a rounding: within it the body is
    // embedded, and past it the Boolean refuses the vertex, read at ε to
    // 1e-17 m. Lbot's and Lmirror's read within it, and Ltop's either way.
    let ltop_apart = ("Ltop", 2, 13.0, -1e-9, "prism ∩ cube");
    for (name, edge, a, d, op) in within.into_iter().chain([ltop_apart]) {
        let v = door(name, edge, a, d, op);
        let on_the_edge = match &v {
            Err(BooleanError::Escalated {
                decision: BooleanDecision::Coincidence(topo::Coincide::VertexOnFace, _),
                diag,
                ..
            }) => matches!(
                diag.margin.diagnostic_f64_for_error_text(),
                geom_core::ErrorTextReading::Value(m) if (m - 1e-9).abs() < 1e-17
            ),
            _ => false,
        };
        assert!(
            matches!(v, Ok(topo::clearance::Embedding::Embedded))
                || (on_the_edge && name == "Ltop"),
            "{name} e{edge} a{a} d{d:e} {op}: a vertex on the band's edge read {v:?}"
        );
    }
    // Posed inside ε by a millionth of it, far past the planes' rounding
    // (about 1e-18 m), so the vertex reads within ε whatever the last
    // digits: at `d = ±1e-9` exactly it lies on the band's edge in the
    // reals, and reads inside or past it by a rounding.
    let inside = 1.0 - 1e-6;
    for (name, edge, a, d, op) in within.into_iter().chain([ltop_apart]) {
        let d = d * inside;
        let v = door(name, edge, a, d, op);
        assert!(
            matches!(v, Ok(topo::clearance::Embedding::Embedded)),
            "{name} e{edge} a{a} d{d:e} {op}: a vertex within ε off a face read {v:?}"
        );
    }
    // Past ε the Boolean reads the vertex in the band between the zero
    // and the escalation, on neither side of the face, and refuses typed:
    // no body reaches the door.
    for (name, edge, a, d, op) in within {
        for k in [1.5, 3.0] {
            let d = d * k;
            let v = door(name, edge, a, d, op);
            assert!(
                matches!(
                    v,
                    Err(BooleanError::Escalated {
                        decision: BooleanDecision::Coincidence(topo::Coincide::VertexOnFace, _),
                        ..
                    })
                ),
                "{name} e{edge} a{a} d{d:e} {op}: a pose past ε read {v:?}"
            );
        }
    }
    for (name, edge, a, d, op) in [
        ("Lmirror", 2, 9.0, -1e-9, "prism ∩ cube"),
        ("Ltop", 0, 12.0, 1e-9, "prism ∩ cube"),
    ] {
        let v = door(name, edge, a, d, op);
        assert!(
            matches!(v, Ok(topo::clearance::Embedding::Embedded)),
            "{name} e{edge} a{a} d{d:e} {op}: an apart body read {v:?}"
        );
    }
}
