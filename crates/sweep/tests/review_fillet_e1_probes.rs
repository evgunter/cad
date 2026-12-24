//! **The blend doors' size** — rows on the one mint both doors run
//! on the request's radius or setback (`Size::given`), and on the band
//! decision that follows it (`sweep::blend::BlendDecision::Size`), both refusing
//! `BlendError::Size`, written against the public doors and the public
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
//! 3. **The band** — a positive size the band decides zero refuses at
//!    both doors with the reading and the band it was judged by, and one
//!    in band escalates at the door; neither reaches a predicate that
//!    would blame the body.
//! 4. **The certified scalar** — at `Interval` an enclosure at or below
//!    zero at every point, and a poisoned one, refuse at the mint; one
//!    that straddles zero is a size the band cannot sign, and escalates
//!    at the door whatever geometry it was asked of — including requests
//!    whose answer never read the size's sign (a smooth seam edge, one
//!    arc of a rim, no edges), which read `Size` for it.
//! 5. **Nothing is metered first** — at the recording scalar, a size
//!    the mint refuses leaves the `k_stats` sink EMPTY, and a size the
//!    band refuses meters `sweep::blend::BlendDecision::Size` alone. Runs only under
//!    `--features probe`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, MarginDiag, Sign, SizeRefusal, Tol};
use sweep::blend::build::fillet_edges;
use sweep::blend::{
    BlendDecision, BlendError, BlendKind, BlendSite, BlendSizeRefusal, FILLET3_SIZE_RECOURSE,
};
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
        matches!(f.error, BlendError::Repeated { .. }),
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
            (
                BlendError::Size {
                    refusal: BlendSizeRefusal::Size(fr),
                },
                BlendError::Size {
                    refusal: BlendSizeRefusal::Size(cr),
                },
            ) => {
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

/// **A positive size the band decides zero refuses at the door, at both
/// doors, naming what it was judged by.** The mint admits it (it is
/// above zero), and `sweep::blend::BlendDecision::Size` decides it zero on the run's band:
/// the refusal carries that reading and that band, and ends on the
/// size's lever. It reaches no predicate that quotes the size, so the
/// fillet does not read predicate 1's headroom sentence (`r − r²/arm`
/// saturates at `r` on a plane) and the chamfer does not read the
/// levered corner determinant (`|det|·d`) as dependent normals.
///
/// Mutant: the door minting without the band decision reds both doors
/// (`RadiusHeadroom`, `UnbuiltEnd::DependentNormals`).
#[test]
fn a_positive_size_under_the_bands_zero_refuses_at_both_doors() {
    let t = Tol::witness();
    let band = Band::linear(t).expect("the run's band forms");
    let body = sweep::test_support::finished("body", cube::<f64>(1.0, t), t);
    let edges = all_edges(&body);
    let size = band.zero() / 1e3;

    let f = fillet_edges(&body, &edges, size, t).expect_err("no radius under the band's zero");
    let c = chamfer_edges(&body, &edges, size, t).expect_err("no setback under the band's zero");
    for (door, e) in [("fillet", &f.error), ("chamfer", &c.error)] {
        let BlendError::Size {
            refusal: BlendSizeRefusal::Band(margin),
        } = e
        else {
            panic!("{door}: the band refuses {size} at the door: {e:?}")
        };
        assert_eq!(
            margin.predicate,
            sweep::blend::BlendDecision::Size.erased(),
            "{door}: {margin:?}"
        );
        assert_eq!(margin.sign, Sign::Zero, "{door}: {margin:?}");
        assert_eq!(
            margin.reading,
            MarginDiag::value(size),
            "{door}: {margin:?}"
        );
        assert_eq!(
            margin.band, band,
            "{door}: judged on the run's band: {margin:?}"
        );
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
    assert!(
        ft.contains("the requested radius or setback is not larger than the run's zero")
            && ft.contains("sweep::BlendDecision::Size decided zero")
            && ft.contains(FILLET3_SIZE_RECOURSE),
        "the refusal names the size, what judged it, and its lever: {ft}"
    );
    assert!(
        !ft.contains("curvature headroom"),
        "and no fact about the body: {ft}"
    );
}

/// **A size in band escalates at the door**, at both doors, as
/// `sweep::blend::BlendDecision::Size` over the chain: the band cannot tell it from zero, nor
/// call it one.
#[test]
fn a_size_in_band_escalates_at_both_doors() {
    let t = Tol::witness();
    let band = Band::linear(t).expect("the run's band forms");
    let body = sweep::test_support::finished("body", cube::<f64>(1.0, t), t);
    let edges = all_edges(&body);
    let size = (band.zero() + band.escalate()) / 2.0;
    for (door, r) in [
        ("fillet", fillet_edges(&body, &edges, size, t).map(|_| ())),
        ("chamfer", chamfer_edges(&body, &edges, size, t).map(|_| ())),
    ] {
        let e = r.expect_err("no blend of a size in band");
        assert!(
            matches!(
                &e.error,
                BlendError::Escalated {
                    site: BlendSite::Chain,
                    decision: BlendDecision::Size,
                    source,
                } if source.predicate == Some(sweep::blend::BlendDecision::Size.erased())
                    && source.margin == MarginDiag::value(size)
            ),
            "{door}: the size escalates at the door: {:?}",
            e.error
        );
        let text = e.render(geom_brep::recourse::Reading::Build);
        assert!(
            text.contains(FILLET3_SIZE_RECOURSE),
            "{door}: the escalation leads with the size's lever: {text}"
        );
    }
}

/// The mint at the CERTIFIED scalar: enclosures, not points.
mod certified {
    use super::all_edges;
    use geom_core::{Band, Interval, MarginDiag, Sign, SizeRefusal, Tol};
    use sweep::blend::build::fillet_edges;
    use sweep::blend::{BlendDecision, BlendError, BlendSizeRefusal};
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
                let BlendError::Size {
                    refusal: BlendSizeRefusal::Size(refusal),
                } = e
                else {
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

    /// **A positive enclosure the band decides zero refuses at the
    /// door**, carrying the enclosure as read — never one end of it.
    #[test]
    fn a_positive_enclosure_under_the_bands_zero_refuses_at_both_doors() {
        let t = Tol::witness();
        let band = Band::linear(t).expect("the run's band forms");
        let body = sweep::test_support::finished("body", cube::<Interval>(1.0, t), t);
        let edges = all_edges(&body);
        let (lo, hi) = (band.zero() / 1e4, band.zero() / 1e3);
        let size = Interval::from_bounds(lo, hi);
        for (door, r) in [
            ("fillet", fillet_edges(&body, &edges, size, t).map(|_| ())),
            ("chamfer", chamfer_edges(&body, &edges, size, t).map(|_| ())),
        ] {
            let e = r.expect_err("no blend under the band's zero");
            let BlendError::Size {
                refusal: BlendSizeRefusal::Band(margin),
            } = e.error
            else {
                panic!("{door}: the band refuses the enclosure: {:?}", e.error)
            };
            assert_eq!(margin.sign, Sign::Zero, "{door}: {margin:?}");
            assert_eq!(
                margin.reading,
                MarginDiag::enclosure(lo, hi),
                "{door}: the enclosure as read: {margin:?}"
            );
        }
    }

    /// A unit rod of `n` arcs, extruded one unit up the z axis.
    fn rod(n: usize, t: Tol) -> <Interval as topo::AtRestPolicy>::Finished {
        use geom_core::{Arc2, Point2, Real};
        use profile::{Profile, RawLoop, Segment, SketchPlane};
        let c = Interval::from_f64;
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
    }

    fn z_of(body: &topo::Body<Interval>, v: topo::VertexKey) -> f64 {
        use geom_core::test_support::RawEnds as _;
        topo::readback::vertex_point(body, v)
            .expect("a live vertex")
            .z
            .lo()
    }

    /// The rod's top rim: every edge with both ends at z = 1.
    fn top_rim(body: &topo::Body<Interval>) -> Vec<topo::EdgeKey> {
        body.edges()
            .map(|(e, _)| e)
            .filter(|&e| {
                let (u, v) = body.edge_vertices(e).expect("live");
                z_of(body, u) == 1.0 && z_of(body, v) == 1.0
            })
            .collect()
    }

    /// One of the rod's seam rulings: an edge whose ends differ in z.
    fn seam(body: &topo::Body<Interval>) -> topo::EdgeKey {
        body.edges()
            .map(|(e, _)| e)
            .find(|&e| {
                let (u, v) = body.edge_vertices(e).expect("live");
                z_of(body, u) != z_of(body, v)
            })
            .expect("a seam ruling")
    }

    /// **A setback or radius whose enclosure straddles zero is decided at
    /// the door, whatever geometry it was asked of.** The mint admits
    /// it, since it is not at or below zero at every point (DESIGN
    /// `[sizes]`); `sweep::blend::BlendDecision::Size` then reads it on the band. A wide
    /// straddle the band cannot sign escalates as the size, and a
    /// straddle inside the band's zero is decided zero — so no predicate
    /// downstream reads an unsided size and blames the geometry for it:
    /// not the cube's corner (`|det|·d`), and not a rod's closed rim
    /// (the rim and its trim not separated).
    ///
    /// The door decides first for every request, so requests whose
    /// answer never read the size's sign read `Size` too; those are
    /// pinned in [`answers_that_never_read_the_sizes_sign_read_size`].
    ///
    /// Mutant: the door minting without the band decision reds every
    /// row (the fillet at predicate 1, the chamfer at the geometry that
    /// reads the setback first).
    #[test]
    fn a_straddling_size_is_decided_at_the_door_whatever_the_geometry() {
        let t = Tol::witness();
        let band = Band::linear(t).expect("the run's band forms");
        let wide = Interval::from_bounds(-1e-3, 1e-3);
        let tight = Interval::from_bounds(-band.zero() / 1e3, band.zero() / 1e3);

        let cube = sweep::test_support::finished("the cube", cube::<Interval>(1.0, t), t);
        let one = rod(1, t);
        let three = rod(3, t);
        let rim = top_rim(&three);
        let requests = [
            ("the cube", &cube, all_edges(&cube)),
            ("a one-arc closed rim", &one, top_rim(&one)),
            ("a three-arc closed rim", &three, rim),
        ];
        for (what, body, edges) in requests {
            let edges = &edges;
            for (door, wide_r, tight_r) in [
                (
                    "fillet",
                    fillet_edges(body, edges, wide, t).map(|_| ()),
                    fillet_edges(body, edges, tight, t).map(|_| ()),
                ),
                (
                    "chamfer",
                    chamfer_edges(body, edges, wide, t).map(|_| ()),
                    chamfer_edges(body, edges, tight, t).map(|_| ()),
                ),
            ] {
                let e = wide_r.expect_err("no blend of an unsided size");
                assert!(
                    matches!(
                        &e.error,
                        BlendError::Escalated {
                            decision: BlendDecision::Size,
                            source,
                            ..
                        } if source.predicate == Some(sweep::blend::BlendDecision::Size.erased())
                            && source.margin == MarginDiag::enclosure(-1e-3, 1e-3)
                    ),
                    "{door} on {what}, a wide straddle escalates as the size: {:?}",
                    e.error
                );
                let e = tight_r.expect_err("no blend of a size under the band's zero");
                assert!(
                    matches!(
                        &e.error,
                        BlendError::Size {
                            refusal: BlendSizeRefusal::Band(margin),
                        } if margin.sign == Sign::Zero
                    ),
                    "{door} on {what}, a straddle inside the band's zero is decided zero: {:?}",
                    e.error
                );
            }
        }
    }

    /// **The door decides the size before any answer that never read
    /// its sign.** A smooth seam edge returns the input at a size, one
    /// arc of a three-arc rim is refused at its seam end at any size,
    /// and an empty request returns the input; none of these reads the
    /// size's sign. The door decides the size first all the same, as the
    /// mint refuses a zero before the repeated-edge gate and any
    /// geometry, so each reads `Size`: escalated at a wide straddle,
    /// decided zero at a straddle inside the band's zero and at a
    /// positive size under it.
    ///
    /// Mutant: the door minting without the band decision reds every
    /// row (the seam edge and the empty request return the input, the
    /// one arc refuses its seam end).
    #[test]
    fn answers_that_never_read_the_sizes_sign_read_size() {
        let t = Tol::witness();
        let band = Band::linear(t).expect("the run's band forms");
        let wide = Interval::from_bounds(-1e-3, 1e-3);
        let tight = Interval::from_bounds(-band.zero() / 1e3, band.zero() / 1e3);
        let under = Interval::from_bounds(band.zero() / 1e4, band.zero() / 1e3);
        let three = rod(3, t);
        let requests = [
            ("a smooth seam edge", vec![seam(&three)]),
            ("one arc of a three-arc rim", top_rim(&three)[..1].to_vec()),
            ("no edges", Vec::new()),
        ];
        for (what, edges) in &requests {
            for (size_is, size, escalates) in [
                ("a wide straddle", wide, true),
                ("a straddle inside the band's zero", tight, false),
                ("a positive size under the band's zero", under, false),
            ] {
                for (door, r) in [
                    ("fillet", fillet_edges(&three, edges, size, t).map(|_| ())),
                    ("chamfer", chamfer_edges(&three, edges, size, t).map(|_| ())),
                ] {
                    let e = r.expect_err("the door decides the size first");
                    let reads_size = if escalates {
                        matches!(
                            &e.error,
                            BlendError::Escalated {
                                decision: BlendDecision::Size,
                                ..
                            }
                        )
                    } else {
                        matches!(
                            &e.error,
                            BlendError::Size {
                                refusal: BlendSizeRefusal::Band(margin),
                            } if margin.sign == Sign::Zero
                        )
                    };
                    assert!(
                        reads_size,
                        "{door} on {what} at {size_is} reads the size: {:?}",
                        e.error
                    );
                }
            }
        }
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
                    !matches!(
                        e.error,
                        BlendError::Size { .. }
                            | BlendError::Escalated {
                                decision: BlendDecision::Size,
                                ..
                            }
                    ),
                    "{door}: a positive enclosure clear of the band is a size: {e:?}"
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

    /// **A size the band refuses meters `sweep::blend::BlendDecision::Size` and nothing
    /// else**: the band decision is the first thing either door meters,
    /// and its refusal stops the request before any predicate that
    /// quotes the size.
    #[test]
    fn a_size_the_band_refuses_meters_the_size_alone() {
        let t = Tol::witness();
        let band = geom_core::Band::linear(t).expect("the run's band forms");
        let body = sweep::test_support::finished("body", cube::<Probe>(1.0, Tol::witness()), t);
        let edges = all_edges(&body);
        let size = band.zero() / 1e3;
        for door in ["fillet", "chamfer"] {
            k_stats::start_recording();
            let e = match door {
                "fillet" => fillet_edges(&body, &edges, Probe(size), t).map(|_| ()),
                _ => chamfer_edges(&body, &edges, Probe(size), t).map(|_| ()),
            }
            .expect_err("a size under the band's zero refuses");
            let samples = k_stats::take_samples();
            assert!(
                matches!(e.error, BlendError::Size { .. }),
                "{door} at {size}: {e:?}"
            );
            assert_eq!(
                samples.iter().map(|s| s.predicate).collect::<Vec<_>>(),
                [sweep::blend::BlendDecision::Size.erased()],
                "{door} at {size}: the size alone is metered"
            );
        }
    }
}
