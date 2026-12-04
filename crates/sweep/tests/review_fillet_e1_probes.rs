//! **The blend doors' size** — rows on the one mint both doors run
//! on the request's radius or setback (`Size::given`, refusing
//! `BlendError::Size`), written against the public doors and the public
//! refusal type only.
//!
//! 1. **The preamble order** — the size is minted BEFORE the
//!    repeated-edge gate on both doors, so a request that is malformed
//!    in both ways reads `Size`. Nothing else asserts the order; a swap
//!    compiles and passes every other row.
//! 2. **Door parity** — one value that is no size yields one refusal at
//!    both doors: the mint's, its kind named (zero, negative, NaN,
//!    unbounded) and its value told as given, and texts that differ
//!    only in the verb prefix `V1` attaches.
//! 3. **The certified scalar** — at `Interval` an enclosure at or below
//!    zero at every point, and a poisoned one, refuse at the mint; one
//!    that straddles zero is a size, passes the door, and meets the
//!    battery's predicates on the band.
//! 4. **Nothing is metered first** — at the recording scalar, a size
//!    the mint refuses leaves the `k_stats` sink EMPTY: the refusal is a
//!    fact about the request and no predicate fires before it. Runs only
//!    under `--features probe`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{SizeRefusal, Tol};
use sweep::blend::build::fillet_edges;
use sweep::blend::{BlendError, BlendKind};
use sweep::chamfer::chamfer_edges;
use sweep::test_support::cube;
use topo::{Body, EdgeKey};

/// The four shapes the mint refuses: zero, negative, poisoned, unbounded.
const NO_SIZE: [f64; 4] = [0.0, -0.1, f64::NAN, f64::INFINITY];

/// **The refusal `size` draws**, kind by kind, its value told as given
/// where it has one.
fn refuses_as_given(size: f64, refusal: &SizeRefusal) -> bool {
    match refusal {
        SizeRefusal::Zero { size: told } => size == 0.0 && told.as_given() == Some(0.0),
        SizeRefusal::Negative { size: told } => size < 0.0 && told.as_given() == Some(size),
        SizeRefusal::NaN => size.is_nan(),
        SizeRefusal::Unbounded { size: told } => {
            size == f64::INFINITY && told.as_given() == Some(size)
        }
    }
}

fn all_edges<T: geom_core::Decide>(body: &Body<T>) -> Vec<EdgeKey> {
    body.edges().map(|(k, _)| k).collect()
}

/// **The size is minted before the repeated-edge gate, on both doors.**
/// A request that is no size and repeats an edge is malformed twice
/// over; which refusal the caller reads is a fact about the preamble's
/// order, and this row is the only thing that pins it.
#[test]
fn the_size_is_minted_before_the_repeated_edge_gate_on_both_doors() {
    let t = Tol::witness();
    let body = sweep::test_support::finished("body", cube::<f64>(1.0, t), t);
    let mut edges = all_edges(&body);
    edges.push(edges[0]);
    for size in NO_SIZE {
        let f = fillet_edges(&body, &edges, size, t).expect_err("no size AND repeated");
        assert!(
            matches!(f.error, BlendError::Size { .. }),
            "fillet: the size answers before the repeated-edge gate at {size}: {f:?}"
        );
        let c = chamfer_edges(&body, &edges, size, t).expect_err("no size AND repeated");
        assert!(
            matches!(c.error, BlendError::Size { .. }),
            "chamfer: the size answers before the repeated-edge gate at {size}: {c:?}"
        );
    }
    // The control: the same repeated request at a size reads the
    // repeated edge, so the row above is about ORDER and not about the
    // repeated-edge gate having gone quiet.
    let f = fillet_edges(&body, &edges, 0.1, t).expect_err("a repeated edge is malformed");
    assert!(
        matches!(f.error, BlendError::RepeatedEdge { .. }),
        "the repeated-edge gate still answers once the size is one: {f:?}"
    );
}

/// **One value that is no size, one refusal at both doors.** The mint
/// is shared, so the fillet and the chamfer must agree on the refusal —
/// its kind, and the value told as the caller handed it in — and on
/// every word of the sentence after the verb prefix, which ends on the
/// size's lever: a positive size for a zero, a negative and NaN, a
/// finite one for an unbounded one.
///
/// Mutant: the door minting at the computed role (`Size::new`) reds
/// the told value.
#[test]
fn both_doors_mint_one_refusal_for_one_value_that_is_no_size() {
    let t = Tol::witness();
    let body = sweep::test_support::finished("body", cube::<f64>(1.0, t), t);
    let edges = all_edges(&body);
    for size in NO_SIZE {
        let f = fillet_edges(&body, &edges, size, t).expect_err("no radius at this size");
        let c = chamfer_edges(&body, &edges, size, t).expect_err("no setback at this size");
        assert!(matches!(f.verb, BlendKind::Fillet), "{f:?}");
        assert!(matches!(c.verb, BlendKind::Chamfer), "{c:?}");
        match (&f.error, &c.error) {
            (BlendError::Size { refusal: fr }, BlendError::Size { refusal: cr }) => {
                assert_eq!(fr, cr, "one refusal at both doors at {size}");
                assert!(
                    refuses_as_given(size, fr),
                    "the mint names the kind and tells {size} as given: {fr:?}"
                );
            }
            other => panic!("both doors must refuse Size at {size}: {other:?}"),
        }
        let (ft, ct) = (
            f.render(geom_brep::recourse::Reading::Build),
            c.render(geom_brep::recourse::Reading::Build),
        );
        assert_eq!(
            ft.strip_prefix("fillet: "),
            ct.strip_prefix("chamfer: "),
            "after the verb prefix the two doors read the same sentence"
        );
        let lever = if size == f64::INFINITY {
            "supply a finite radius or setback"
        } else {
            "supply a positive radius or setback"
        };
        assert!(
            ft.ends_with(lever),
            "{size}: the sentence ends on its lever: {ft}"
        );
    }
}

/// **CHARACTERIZATION — a positive size under the band's zero reaches
/// a false-fact refusal at both doors.** The mint's rule is `> 0`, not
/// `> ε`, so a size the band cannot tell from zero passes it and the
/// battery meters it: predicate 1's margin is `r − r²/arm`, which
/// saturates at `r` on a plane, so at `r = 1e-12` (three decades under
/// the band's zero) the fillet classifies `Zero` and the caller reads
/// "radius 1e-12 m exceeds the curvature headroom of [a plane] —
/// reduce the fillet radius", false in both halves; the chamfer reads
/// `DependentNormals` about an orthonormal cube corner, the levered
/// `|det|·d` the `Size` doc names.
///
/// This row pins that behaviour AS IT IS so the class is measured
/// rather than remembered. It is the witness that flips when
/// `work/verdict/blend-size-gate-unmetered-under-epsilon.md` is taken:
/// whichever way that unit decides (meter the size against the band,
/// or keep `> 0` and narrow the promise), this row goes red and is
/// rewritten to the decided behaviour.
#[test]
fn a_positive_size_under_epsilon_reads_a_false_fact_at_both_doors_today() {
    let t = Tol::witness();
    let body = sweep::test_support::finished("body", cube::<f64>(1.0, t), t);
    let edges = all_edges(&body);
    let size = 1e-12;

    let f = fillet_edges(&body, &edges, size, t).expect_err("today a sub-band radius refuses");
    assert!(
        matches!(f.error, BlendError::RadiusHeadroom { radius, .. } if radius == size),
        "today the fillet meters predicate 1 at {size} m: {f:?}"
    );
    let ft = f.render(geom_brep::recourse::Reading::Build);
    assert!(
        ft.contains("curvature headroom") && ft.contains("reduce the fillet radius"),
        "and reads the headroom sentence a plane cannot owe: {ft}"
    );

    let c = chamfer_edges(&body, &edges, size, t).expect_err("today a sub-band setback refuses");
    assert!(
        matches!(
            c.error,
            BlendError::UnbuiltEnd(sweep::blend::UnbuiltEnd::DependentNormals { .. })
        ),
        "today the chamfer reads the levered corner determinant at {size} m: {c:?}"
    );
}

/// The mint at the CERTIFIED scalar: enclosures, not points.
mod certified {
    use super::all_edges;
    use geom_core::{Interval, SizeRefusal, Tol};
    use sweep::blend::build::fillet_edges;
    use sweep::blend::{BlendDecision, BlendError};
    use sweep::chamfer::chamfer_edges;
    use sweep::test_support::cube;

    use crate::common::interval::iv;

    /// **An enclosure at or below zero at every point, and a poisoned
    /// one, refuse at both doors, each by its kind.**
    #[test]
    fn an_enclosure_that_is_no_size_refuses_at_both_doors() {
        let t = Tol::witness();
        let body = sweep::test_support::finished(
            "body",
            cube::<geom_core::Interval>(1.0, Tol::witness()),
            t,
        );
        let edges = all_edges(&body);
        let rows = [
            ("zero", iv(0.0)),
            ("negative", iv(-0.1)),
            ("NaN", iv(f64::NAN)),
            ("below zero throughout", Interval::from_bounds(-2.0, -1.0)),
            ("reaching zero from below", Interval::from_bounds(-1.0, 0.0)),
        ];
        for (what, size) in rows {
            let f = fillet_edges(&body, &edges, size, t).expect_err("no size");
            let c = chamfer_edges(&body, &edges, size, t).expect_err("no size");
            for (door, e) in [("fillet", &f.error), ("chamfer", &c.error)] {
                let BlendError::Size { refusal } = e else {
                    panic!("{door} at {what}: the mint refuses it: {e:?}")
                };
                let kind_is = match what {
                    "zero" | "reaching zero from below" => {
                        matches!(refusal, SizeRefusal::Zero { .. })
                    }
                    "NaN" => matches!(refusal, SizeRefusal::NaN),
                    _ => matches!(refusal, SizeRefusal::Negative { .. }),
                };
                assert!(kind_is, "{door} at {what}: {refusal:?}");
            }
        }
    }

    /// **A size whose enclosure straddles zero passes the door and meets
    /// the battery on the band.** The doors' bracket read (`lo() > 0`)
    /// refused it as not definitely positive; the mint admits it, since
    /// it is not at or below zero at every point (DESIGN `[sizes]`). It
    /// then meets the first predicate that reads it on the band, whose
    /// margin is in band, and escalates there: the fillet at predicate 1
    /// (`fillet3_radius_headroom`, which saturates at `r` on a cube's
    /// planes), the chamfer at its corner (`fillet3_corner_independence`,
    /// `|det|·d`).
    ///
    /// Mutant: the door reading its bracket's low end (`lo() > 0`) beside
    /// the mint reds both doors (`Size`).
    #[test]
    fn a_straddling_size_passes_the_door_and_escalates_at_the_battery() {
        let t = Tol::witness();
        let body = sweep::test_support::finished(
            "body",
            cube::<geom_core::Interval>(1.0, Tol::witness()),
            t,
        );
        let edges = all_edges(&body);
        let size = Interval::from_bounds(-1e-3, 1e-3);
        let f = fillet_edges(&body, &edges, size, t).expect_err("no fillet of an unsided radius");
        let c =
            chamfer_edges(&body, &edges, size, t).expect_err("no chamfer of an unsided setback");
        assert!(
            matches!(
                &f.error,
                BlendError::Escalated {
                    decision: BlendDecision::RadiusHeadroom,
                    source,
                    ..
                } if source.predicate == Some("fillet3_radius_headroom")
            ),
            "fillet: predicate 1 reads the straddling radius in band: {:?}",
            f.error
        );
        assert!(
            matches!(
                &c.error,
                BlendError::Escalated {
                    decision: BlendDecision::CornerIndependence,
                    source,
                    ..
                } if source.predicate == Some("fillet3_corner_independence")
            ),
            "chamfer: the corner's `|det|·d` reads the straddling setback in band: {:?}",
            c.error
        );
    }

    /// **CHARACTERIZATION — a chamfer's straddling setback meets the
    /// battery where its geometry does, and is named by it.** The
    /// fillet's straddling radius escalates at predicate 1 (above); a
    /// chamfer has no predicate 1, so its straddle reaches whatever
    /// reads the setback first, and that reading blames the geometry for
    /// an undecided size:
    ///
    /// - the cube's corner at `[−1e-3, 1e-3]` escalates
    ///   `CornerIndependence` (`|det|·d` in band);
    /// - the same corner at `[−1e-12, 1e-12]` reads `|det|·d` decided
    ///   zero: `UnbuiltEnd::DependentNormals`, about orthonormal normals;
    /// - a rod's closed rim, of one arc or three, refuses
    ///   `UnsupportedGeometry` (the rim and its trim not separated);
    /// - one arc of a three-arc rim refuses `UnbuiltEnd::Seam`;
    /// - a smooth seam edge returns the input, as at any size.
    ///
    /// Deciding the setback against the band at the chamfer's door would
    /// answer `work/verdict/blend-size-gate-unmetered-under-epsilon.md`'s
    /// open question for the chamfer, so these standings are pinned as
    /// they are and filed there; the row is rewritten with that answer.
    #[test]
    fn a_straddling_setbacks_standings_today() {
        use geom_core::{Arc2, Bounds, Point2, Real};
        use profile::{Profile, RawLoop, Segment, SketchPlane};
        let t = Tol::witness();
        let c = Interval::from_f64;
        let rod = |n: usize| {
            let arcs = (0..n)
                .map(|k| {
                    let a = core::f64::consts::TAU * k as f64 / n as f64;
                    (
                        Point2::new(c(a.cos()), c(a.sin())),
                        Segment::Arc(Arc2 {
                            centre: Point2::new(c(0.0), c(0.0)),
                            radius: c(1.0),
                            sweep: c(core::f64::consts::TAU / n as f64),
                        }),
                    )
                })
                .collect::<Vec<_>>();
            let profile = Profile::new(SketchPlane::xy(), vec![RawLoop::new(arcs)])
                .validate(t)
                .expect("a disc");
            let body = sweep::extrude(
                &profile,
                sweep::Extrusion::Distance {
                    depth: c(1.0),
                    side: sweep::ExtrudeSide::Along,
                },
                t,
            )
            .expect("the rod extrudes")
            .body
            .into_body();
            sweep::test_support::finished("the rod", body, t)
        };
        let z_of = |body: &topo::Body<Interval>, v| {
            topo::readback::vertex_point(body, v)
                .expect("a live vertex")
                .z
                .lo()
        };
        let top_rim = |body: &topo::Body<Interval>| -> Vec<topo::EdgeKey> {
            body.edges()
                .map(|(e, _)| e)
                .filter(|&e| {
                    let (u, v) = body.edge_vertices(e).expect("live");
                    z_of(body, u) == 1.0 && z_of(body, v) == 1.0
                })
                .collect()
        };
        let seam = |body: &topo::Body<Interval>| -> topo::EdgeKey {
            body.edges()
                .map(|(e, _)| e)
                .find(|&e| {
                    let (u, v) = body.edge_vertices(e).expect("live");
                    z_of(body, u) != z_of(body, v)
                })
                .expect("a seam ruling")
        };
        let wide = Interval::from_bounds(-1e-3, 1e-3);
        let tight = Interval::from_bounds(-1e-12, 1e-12);

        let cube = sweep::test_support::finished("the cube", cube::<Interval>(1.0, t), t);
        let edges = all_edges(&cube);
        let e = chamfer_edges(&cube, &edges, wide, t).expect_err("no chamfer");
        assert!(
            matches!(
                e.error,
                BlendError::Escalated {
                    decision: BlendDecision::CornerIndependence,
                    ..
                }
            ),
            "the cube at a wide straddle: {:?}",
            e.error
        );
        let e = chamfer_edges(&cube, &edges, tight, t).expect_err("no chamfer");
        assert!(
            matches!(
                e.error,
                BlendError::UnbuiltEnd(sweep::blend::UnbuiltEnd::DependentNormals { .. })
            ),
            "the cube at a tight straddle: {:?}",
            e.error
        );

        let one = rod(1);
        let e = chamfer_edges(&one, &top_rim(&one), wide, t).expect_err("no chamfer");
        assert!(
            matches!(e.error, BlendError::UnsupportedGeometry { .. }),
            "a one-arc closed rim: {:?}",
            e.error
        );
        let three = rod(3);
        let rim = top_rim(&three);
        let e = chamfer_edges(&three, &rim, wide, t).expect_err("no chamfer");
        assert!(
            matches!(e.error, BlendError::UnsupportedGeometry { .. }),
            "a three-arc closed rim: {:?}",
            e.error
        );
        let e = chamfer_edges(&three, &rim[..1], wide, t).expect_err("no chamfer");
        assert!(
            matches!(
                e.error,
                BlendError::UnbuiltEnd(sweep::blend::UnbuiltEnd::Seam { .. })
            ),
            "one arc of a three-arc rim: {:?}",
            e.error
        );
        let faces = three.faces().count();
        let built = chamfer_edges(&three, &[seam(&three)], wide, t)
            .expect("a smooth seam edge is no request for a band");
        assert_eq!(
            built.body.faces().count(),
            faces,
            "a smooth seam edge returns the input"
        );
        assert!(built.blend_faces.is_empty(), "and carves no band");
    }

    /// **An enclosure clear of zero passes the door** — whatever the
    /// battery says next, it is not the mint speaking.
    #[test]
    fn a_positive_enclosure_passes_the_door() {
        let t = Tol::witness();
        let body = sweep::test_support::finished(
            "body",
            cube::<geom_core::Interval>(1.0, Tol::witness()),
            t,
        );
        let edges = all_edges(&body);
        let size = Interval::from_bounds(0.1 - 1e-9, 0.1 + 1e-9);
        for (door, r) in [
            ("fillet", fillet_edges(&body, &edges, size, t).map(|_| ())),
            ("chamfer", chamfer_edges(&body, &edges, size, t).map(|_| ())),
        ] {
            if let Err(e) = r {
                assert!(
                    !matches!(e.error, BlendError::Size { .. }),
                    "{door}: a positive enclosure is a size: {e:?}"
                );
            }
        }
    }
}

/// The mint at the RECORDING scalar: what is metered before it answers.
#[cfg(feature = "probe")]
mod recorded {
    use super::all_edges;
    use geom_core::Tol;
    use geom_core::k_stats::{self, Probe};
    use sweep::blend::BlendError;
    use sweep::blend::build::fillet_edges;
    use sweep::chamfer::chamfer_edges;
    use sweep::test_support::cube;

    /// **A value that is no size is refused before any predicate
    /// fires.** The sink is empty after the refusal at both doors; the
    /// positive control at the end shows the sink was live (a size meters
    /// the battery).
    #[test]
    fn a_value_that_is_no_size_meters_nothing_before_it_refuses() {
        let t = Tol::witness();
        let body = sweep::test_support::finished("body", cube::<Probe>(1.0, Tol::witness()), t);
        let edges = all_edges(&body);
        for size in [0.0, -0.1, f64::NAN, f64::INFINITY] {
            for door in ["fillet", "chamfer"] {
                k_stats::start_recording();
                let e = match door {
                    "fillet" => fillet_edges(&body, &edges, Probe(size), t).map(|_| ()),
                    _ => chamfer_edges(&body, &edges, Probe(size), t).map(|_| ()),
                }
                .expect_err("no size refuses");
                let samples = k_stats::take_samples();
                assert!(
                    matches!(e.error, BlendError::Size { .. }),
                    "{door} at {size}: {e:?}"
                );
                assert!(
                    samples.is_empty(),
                    "{door} at {size}: {} predicate(s) metered before the door refused: {:?}",
                    samples.len(),
                    samples.iter().map(|s| s.predicate).collect::<Vec<_>>()
                );
            }
        }
        // The control: the recorder is live, and a positive size does
        // meter the battery.
        k_stats::start_recording();
        fillet_edges(&body, &edges, Probe(0.1), t).expect("the cube fillets");
        assert!(
            !k_stats::take_samples().is_empty(),
            "the positive control must meter something, or the rows above prove nothing"
        );
    }
}
