//! M2 PR 3 acceptance: the M1 cube upgraded to full geometry — Newell
//! planes on every face, certified line carriers on every edge —
//! passing tiers 1–3; the attachment gate's teeth; the
//! prefer-intrinsic upgrade path (`Intersection` via `set_edge_curve`);
//! determinism of certification records; and the Dual value-channel
//! contract. (The Interval lane lives in `interval_body.rs`.)

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Curve3;
use geom::Surface;
use geom_brep::{
    CertCheck, CertifyError, EdgeCurveSpec, EdgeDescription, EdgeDescriptionSpec, SurfacePair,
};
use geom_core::{Point3, Vec3};
use topo::construction::Construct;
use topo::construction::{FaceSurface, MefSite, MevSite};
use topo::{
    Body, ContactRecords, EdgeSubject, EulerOpError, validate, validate_closed, validate_geometric,
};

use crate::common;
use common::{
    CubeOps, assert_every_chord_named_by_the_fence, describe_as_intersections, geometric_cube,
};
use geom_core::Tol;

#[test]
fn geometric_cube_passes_all_three_tiers() {
    let t = geometric_cube::<f64>(Tol::witness());
    assert_eq!(validate(&t.body), Ok(()));
    assert_eq!(validate_closed(&t.body), Ok(()));
    // 8 vertices, 12 edges, 6 faces; 6 planes + no leftover Nurbs.
    assert_eq!(t.body.vertices().count(), 8);
    assert_eq!(t.body.edges().count(), 12);
    assert_eq!(t.body.faces().count(), 6);
    assert_eq!(t.body.surface_slots().count(), 6);
    assert!(
        t.body
            .described_surfaces()
            .all(|(_, s)| matches!(s, Surface::Plane { .. }))
    );
    // At rest the un-upgraded chords are named — all twelve, once each
    // by the transience fence, and nothing else: the Euler-op door
    // describes chords before any face surface exists.
    let errs = validate_geometric(&t.body, Tol::witness()).unwrap_err();
    assert_every_chord_named_by_the_fence(&t.body, &errs);
    // Stated conventionally instead, every chord reads a corner: the
    // dihedral classification the scaffolds hide.
    let (paired, want) = common::every_chord_stated_as_its_pair(&t.body, Tol::witness());
    assert_eq!(validate_geometric(&paired, Tol::witness()), Err(want));
    // Upgraded (the construction-discipline the rule enforces), the
    // cube passes all three tiers.
    let mut body = t.body;
    describe_as_intersections(&mut body, Tol::witness());
    assert_eq!(validate_geometric(&body, Tol::witness()), Ok(()));
}

/// **M5 S10 acceptance row: tier 3 is the sense gate (check 6).**
///
/// A face's outward normal is its surface's chart normal with
/// `Face::sense` folded in, and by the interior-left rule its outer loop winds
/// CCW about that outward normal. So `sense` and the stored winding
/// are two encodings of ONE fact, and check 6 — the loop's Newell
/// functional against the outward normal — is precisely the gate that
/// they agree. `flipped_face_sense_for_tests` inverts one bit and
/// nothing else, producing a body that is inside-out at that face;
/// tier 3 must refuse it, by name.
///
/// The row also pins why check 6 carries this alone: the +V invariant
/// (check 7) is computed from the same loop windings, which a lone
/// sense flip does not touch, so both bodies meter the identical
/// volume. Nothing else in the at-rest battery can see the defect.
///
/// Bit-identity: the unflipped cube still validates clean — each face
/// states `sense: true` on its outward Newell plane, so the threading
/// multiplies by exactly `+1`.
#[test]
fn tier_three_refuses_a_hand_flipped_face_sense() {
    let t = geometric_cube::<f64>(Tol::witness());
    let mut body = t.body;
    describe_as_intersections(&mut body, Tol::witness());
    assert_eq!(
        validate_geometric(&body, Tol::witness()),
        Ok(()),
        "the fixture is clean"
    );

    let (face, outer) = body.faces().map(|(k, f)| (k, f.outer)).next().unwrap();
    let flipped = body
        .flipped_face_sense_for_tests(face, geom_core::Tol::witness())
        .unwrap();
    let errs = validate_geometric(&flipped, Tol::witness()).unwrap_err();
    assert!(
        errs.contains(&topo::ValidationError::LoopRoleInverted {
            face,
            r#loop: outer,
        }),
        "check 6 must name the inverted face's outer loop; got {errs:?}"
    );

    // Winding-derived, hence blind to a lone sense flip: same volume.
    let cube = topo::test_support::pinned_volume(
        "the measured body",
        &topo::test_support::finished("the cube", Body::clone(&body), Tol::witness()),
        Tol::witness(),
    )
    .volume;
    // Raw door: the sense-flipped copy, which tier 3 refuses (LoopRoleInverted), as check 6 above asserts.
    let copy = topo::test_support::measure_unvalidated(
        &flipped,
        Tol::witness(),
        topo::test_support::pinned_resolution(Tol::witness()),
    )
    .unwrap()
    .met()
    .expect("the pinned resolution is met")
    .volume;
    assert_eq!(
        cube.to_bits(),
        copy.to_bits(),
        "the +V invariant cannot see a sense flip — check 6 stands alone"
    );
}

#[test]
fn without_the_top_cap_tier3_rejects_the_nurbs_seed() {
    // The seed face carrying the honest "no description yet" Nurbs
    // state at rest: tier 1/2 fine, tier 3 rejects it by name (put the
    // state back through the public setter), by the session box, which
    // cannot bound a face whose net bounds no region, before check 1.
    let t = geometric_cube::<f64>(Tol::witness());
    let mut body = t.body;
    let seed_face = t.seed.face;
    body.set_face_surface(
        seed_face,
        FaceSurface::Pending {
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .unwrap();
    assert_eq!(validate_closed(&body), Ok(()));
    let errs = validate_geometric(&body, Tol::witness()).unwrap_err();
    assert!(
        matches!(
            &errs[..],
            [topo::ValidationError::SessionBoxUncovered { face, .. }] if *face == seed_face
        ),
        "{errs:?}"
    );
}

#[test]
fn wrong_cache_is_rejected_at_attachment() {
    // A carrier displaced by 100·ε (definitely beyond the escalation
    // band at every CI ε row) must be refused by the op itself, body
    // untouched.
    let eps = Tol::witness().get().eps;
    let mut body = Body::<f64>::new();
    let seed = body
        .mvfs(Point3::new(0.0, 0.0, 0.0), geom_brep::FaceSense::ALONG)
        .unwrap();
    let edges_before = body.edges().count();
    let mut spec =
        EdgeCurveSpec::line_between(Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0));
    spec.carrier = Curve3::line(
        Point3::new(0.0, 100.0 * eps, 0.0),
        geom_core::UnitVec3::exact_x(),
    );
    let err = body
        .mev(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            Point3::new(1.0, 0.0, 0.0),
            spec,
            Tol::witness(),
        )
        .unwrap_err();
    assert!(
        matches!(
            err,
            EulerOpError::DescriptionUncertified {
                edge: EdgeSubject::Minted,
                error: CertifyError::ResidualExceeded {
                    check: CertCheck::EndpointStart,
                    ..
                },
            }
        ),
        "{err:?}"
    );
    assert_eq!(body.edges().count(), edges_before, "atomic: no mutation");
    assert_eq!(validate(&body), Ok(()));
}

#[test]
fn cube_edges_upgrade_to_intersections_and_pass_tier3() {
    // The prefer-intrinsic form: re-describe every cube edge as the
    // Intersection of its two adjacent faces' planes (witness at the
    // edge midpoint), via the certified upgrade path. Tier 3 then
    // re-certifies all twelve against BOTH planes.
    let t = geometric_cube::<f64>(Tol::witness());
    let mut body = t.body;
    describe_as_intersections(&mut body, Tol::witness());
    assert_eq!(validate_geometric(&body, Tol::witness()), Ok(()));
    assert!(body.curves().all(|(_, c)| matches!(
        c.certified().map(topo::EdgeCurve::description),
        Some(EdgeDescription::Intersection { .. })
    )));

    // Teeth: an Intersection naming a NON-adjacent pair is refused by
    // the upgrade path (adjacency coherence).
    let edge_key = body.edges().next().map(|(k, _)| k).unwrap();
    let (start, end) = body.edge_vertices(edge_key).unwrap();
    let p0 = *body
        .get_point(body.get_vertex(start).unwrap().point)
        .unwrap();
    let p1 = *body.get_point(body.get_vertex(end).unwrap().point).unwrap();
    // Two brand-new coplanar surfaces that DO contain the edge but are
    // not the adjacent faces' arena entries.
    let foreign1 = body
        .set_face_surface(t.seed.face, FaceSurface::Inherit)
        .unwrap(); // the top face's key — not this bottom edge's face
    let mut spec = EdgeCurveSpec::line_between(p0, p1);
    spec.description = EdgeDescriptionSpec::Intersection {
        pair: SurfacePair::new(foreign1, foreign1),
        selector: geom_brep::CurveSelector::Witness(p0.lerp(p1, 0.5)),
    };
    let err = body
        .set_edge_curve(edge_key, spec, Tol::witness())
        .unwrap_err();
    assert!(
        matches!(err, EulerOpError::DescriptionNotAdjacent { .. }),
        "{err:?}"
    );
}

#[test]
fn certification_records_are_byte_identical_across_runs() {
    // D9: two replays of the same construction produce byte-identical
    // certification records (and parameter caches).
    let a = geometric_cube::<f64>(Tol::witness());
    let b = geometric_cube::<f64>(Tol::witness());
    let dump = |t: &CubeOps<f64>| {
        t.body
            .curves()
            .map(|(k, c)| {
                let c = c.certified().unwrap();
                format!("{k:?} {:?} {:?}\n", c.params(), c.certificate())
            })
            .collect::<String>()
    };
    assert_eq!(dump(&a), dump(&b));
}

#[test]
fn dual_lane_decisions_match_f64_bit_for_bit() {
    // The value channel of a Dual build takes the identical certified
    // path: same construction succeeds, and every certificate's value
    // channel equals the f64 certificate bitwise (tangent data never
    // influences a decision). Both lanes get the prefer-intrinsic
    // upgrade first (M2 PR 4 fix pass: the transverse cube chords must
    // carry Intersection at rest), so the compared certificates are the
    // upgraded Intersection re-certifications.
    //
    // The dual goes through the `_structural` door, which is where every
    // certificate compared below is produced — all eleven checks run, checks
    // 7 and 10 through the closed form (the cube is planar, so it computes
    // at a dual with a zero pad; the cube's one shell skips check 10); check
    // 7's sign is read at the dual's base, on the body copied out, every
    // edge of which is certified there at f64. The
    // f64 lane's own composed-door rows are elsewhere in this file.
    use geom_core::Dual64;
    let mut f = geometric_cube::<f64>(Tol::witness());
    let mut d = geometric_cube::<Dual64>(Tol::witness());
    describe_as_intersections(&mut f.body, Tol::witness());
    describe_as_intersections(&mut d.body, Tol::witness());
    assert_eq!(
        topo::validate_geometric_structural(&d.body, Tol::witness()),
        Ok(())
    );
    // And the same body at f64 passes the COMPOSED door, so the
    // structural pass above is not a weaker subject standing in for one
    // that would have failed.
    assert_eq!(validate_geometric(&f.body, Tol::witness()), Ok(()));
    // The dual's edges carry no certificate (DL3), and their intervals are
    // the vertices' own; what each edge computes at its scalar — its
    // carrier, the carrier at its interval's middle, and check 2's turn —
    // is the f64 build's, value channel for value channel.
    let fc = topo::test_support::computed_edge_channels(&f.body, |x| x);
    let dc = topo::test_support::computed_edge_channels(&d.body, |x| x.value);
    assert!(!fc.is_empty(), "the row compares edges");
    assert_eq!(fc, dc);
}

/// Two planes `theta` apart through one line, and what the upgrade path
/// answers an `Intersection` of them along it.
fn planes_line(theta: f64) -> Result<(), CertifyError> {
    let mut body = Body::<f64>::new();
    let seed = body
        .mvfs(Point3::new(0.0, 0.0, 0.0), geom_brep::FaceSense::ALONG)
        .unwrap();
    let seg = body
        .mev_line(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            Point3::new(1.0, 0.0, 0.0),
            Tol::witness(),
        )
        .unwrap();
    let split = body
        .mef(
            MefSite::Chords {
                he1: seg.he_plus,
                he2: seg.he_minus,
            },
            EdgeCurveSpec::line_between(Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0)),
            FaceSurface::New {
                surface: Surface::Plane {
                    frame: geom::Frame::new(
                        Point3::new(0.0, 0.0, 0.0),
                        Vec3::unit_z(),
                        Vec3::unit_x(),
                    ),
                },
                sense: geom_brep::FaceSense::ALONG,
            },
            Tol::witness(),
        )
        .unwrap();
    // The old face gets the near-tangent plane through the same line.
    let tilted = body
        .set_face_surface(
            seed.face,
            FaceSurface::New {
                surface: Surface::Plane {
                    frame: geom::Frame::new(
                        Point3::new(0.0, 0.0, 0.0),
                        Vec3::new(0.0, theta.sin(), theta.cos()),
                        Vec3::unit_x(),
                    ),
                },
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
    let flat = body.get_face(split.face).unwrap().surface;
    let mut spec =
        EdgeCurveSpec::line_between(Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0));
    spec.description = EdgeDescriptionSpec::Intersection {
        pair: SurfacePair::new(flat, tilted),
        selector: geom_brep::CurveSelector::Witness(Point3::new(0.5, 0.0, 0.0)),
    };
    match body.set_edge_curve(split.edge, spec, Tol::witness()) {
        Ok(_) => Ok(()),
        Err(EulerOpError::DescriptionUncertified {
            edge: EdgeSubject::Keyed(edge),
            error,
        }) if edge == split.edge => Err(error),
        Err(other) => panic!("{other:?}"),
    }
}

/// **Two planes that meet have one line**, so an edge on it is certified
/// by lying in both, at an angle the band leaves undecided (3ε over the
/// unit edge) as at a clear one. Two planes decided one hold every line of
/// each other, and the pair names none of them.
#[test]
fn a_line_of_two_planes_is_certified_at_any_angle_but_none() {
    let eps = Tol::witness().get().eps;
    for theta in [3.0 * eps, 0.1] {
        planes_line(theta).unwrap_or_else(|e| panic!("{theta:e}: {e:?}"));
    }
    for theta in [0.0, 0.1 * eps] {
        let got = planes_line(theta);
        assert!(
            matches!(got, Err(CertifyError::NotTransverse { .. })),
            "{theta:e}: {got:?}"
        );
    }
}

/// **A minted chord's refusal names the minted edge**, not a key: `mef`
/// handed a chord whose carrier stands 100·ε off its two vertices
/// refuses before the mutation phase, about the edge it would mint.
#[test]
fn a_minted_chords_refusal_names_the_minted_edge() {
    let eps = Tol::witness().get().eps;
    let mut body = Body::<f64>::new();
    let seed = body
        .mvfs(Point3::new(0.0, 0.0, 0.0), geom_brep::FaceSense::ALONG)
        .unwrap();
    let seg = body
        .mev_line(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            Point3::new(1.0, 0.0, 0.0),
            Tol::witness(),
        )
        .unwrap();
    let mut chord =
        EdgeCurveSpec::line_between(Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0));
    chord.carrier = Curve3::line(
        Point3::new(0.0, 100.0 * eps, 0.0),
        geom_core::UnitVec3::exact_x(),
    );
    let err = body
        .mef(
            MefSite::Chords {
                he1: seg.he_plus,
                he2: seg.he_minus,
            },
            chord,
            FaceSurface::New {
                surface: Surface::Plane {
                    frame: geom::Frame::new(
                        Point3::new(0.0, 0.0, 0.0),
                        Vec3::unit_z(),
                        Vec3::unit_x(),
                    ),
                },
                sense: geom_brep::FaceSense::ALONG,
            },
            Tol::witness(),
        )
        .unwrap_err();
    assert!(
        matches!(
            err,
            EulerOpError::DescriptionUncertified {
                edge: EdgeSubject::Minted,
                error: CertifyError::ResidualExceeded { .. },
            }
        ),
        "{err:?}"
    );
}

#[test]
fn totality_no_panics_on_poison_inputs() {
    // NaN coordinates, poison specs, Nurbs carriers: every failure is a
    // typed error — never a panic (D9).
    let mut body = Body::<f64>::new();
    let seed = body
        .mvfs(Point3::new(0.0, 0.0, 0.0), geom_brep::FaceSense::ALONG)
        .unwrap();
    let nan = f64::NAN;
    assert!(matches!(
        body.mev_line(
            MevSite::Lone {
                r#loop: seed.r#loop
            },
            Point3::new(nan, 0.0, 0.0),
            Tol::witness(),
        ),
        Err(EulerOpError::DescriptionUncertified {
            edge: EdgeSubject::Minted,
            ..
        })
    ));
    let mut spec =
        EdgeCurveSpec::line_between(Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0));
    spec.carrier = geom::test_support::poisoned_nurbs_segment();
    // The poisoned net bounds no region: the edge has no cover, and the
    // session box refuses it first, by that cause.
    assert!(matches!(
        body.mev(
            MevSite::Lone {
                r#loop: seed.r#loop
            },
            Point3::new(1.0, 0.0, 0.0),
            spec,
            Tol::witness(),
        ),
        Err(EulerOpError::DescriptionUncertified {
            error: CertifyError::SessionBoxUncovered { .. },
            ..
        })
    ));
    assert_eq!(validate(&body), Ok(()));
}

/// **Every `_structural` door judges orientation, at ANY scalar.**
///
/// Check 7 has two derivations: the certified quadrature, which no dual
/// can reach, and the CLOSED FORM, which computes at every scalar with
/// `pad = 0`. A `_structural` door holds no quadrature lane and measures
/// check 7 through the closed form, so on a planar body it hands a
/// `Dual64` caller a genuine `+V` SIGN — the composed door's verdict,
/// reached without its bound. This row is every at-rest door's verdict
/// on one inverted cube side by side, at `f64` and at a dual: one
/// refusal, `NegativeVolume`, from all of them.
#[test]
fn every_structural_door_judges_orientation_at_any_scalar() {
    use geom_core::Dual64;
    let tol = Tol::witness();

    // f64: the composed door and its `_structural` twin, one verdict.
    let mut f = geometric_cube::<f64>(Tol::witness());
    describe_as_intersections(&mut f.body, Tol::witness());
    let f_inverted = f.body.revert().unwrap();
    let f_negative = Err(vec![topo::ValidationError::NegativeVolume {
        solid: f_inverted.solids().next().expect("one solid").0,
    }]);
    assert_eq!(
        validate_geometric(&f_inverted, tol),
        f_negative,
        "the composed door judges orientation at a certifying scalar"
    );
    assert_eq!(
        topo::validate_geometric_structural(&f_inverted, tol),
        f_negative,
        "its `_structural` twin reaches the same sign through the closed form"
    );

    // Dual64, where the composed door cannot be written: every
    // `_structural` door still refuses the inverted body, and for the one
    // reason — the same body is otherwise sound, so the refusal is the
    // sign and nothing arriving from somewhere else.
    let mut d = geometric_cube::<Dual64>(Tol::witness());
    describe_as_intersections(&mut d.body, Tol::witness());
    let d_inverted = d.body.revert().unwrap();
    let d_negative = Err(vec![topo::ValidationError::NegativeVolume {
        solid: d_inverted.solids().next().expect("one solid").0,
    }]);
    assert_eq!(
        topo::validate_geometric_structural(&d_inverted, tol),
        d_negative,
        "the tier-3 `_structural` door judges orientation at a dual"
    );
    assert_eq!(
        topo::validate_geometric_certificate_structural(&d_inverted, tol).map(|_| ()),
        d_negative,
        "and so does its certificate form"
    );
    assert_eq!(
        topo::validate_pseudomanifold_structural(&d_inverted, &ContactRecords::default(), tol),
        d_negative,
        "the census pass judges orientation at a dual"
    );
    assert_eq!(
        topo::contact_marks_structural(&d_inverted, tol).map(|_| ()),
        d_negative,
        "the marks pass refuses the same body for the same reason"
    );
    assert!(
        // Raw door: the measured body is an inside-out cube at a dual, read beside tier 3's refusal of it (NegativeVolume).
        topo::test_support::measure_unvalidated_structural(&d_inverted, tol)
            .expect("the closed form computes a volume at a dual")
            .volume
            .value
            < 0.0,
        "and the closed-form volume a dual CAN compute is the negative one"
    );
}

/// **The `_structural` certificate continues to the closed form's own
/// measurement, pads `0`** — at `f64` and at a dual, the claim
/// `validate_geometric_certificate_structural`'s doc makes. It holds no
/// lane, so what it continues to is `mass_properties_structural` on the
/// same body, compared through `Debug` (every `f64` round-trips there).
#[test]
fn the_structural_certificate_continues_to_the_closed_form() {
    use geom_core::Dual64;
    let tol = Tol::witness();
    let mut f = geometric_cube::<f64>(Tol::witness());
    describe_as_intersections(&mut f.body, Tol::witness());
    let continued = topo::validate_geometric_certificate_structural(&f.body, tol)
        .expect("the cube passes the `_structural` door")
        .measure(topo::test_support::pinned_resolution(tol))
        .expect("a closed-form certificate's continuation cannot refuse")
        .met()
        .expect("the pinned resolution is met");
    assert_eq!(
        (continued.volume_pad.to_bits(), continued.area_pad.to_bits()),
        (0, 0),
        "a closed-form certificate carries pads of 0"
    );
    let measured = topo::mass_properties_structural(
        &topo::test_support::finished("the cube", f.body.clone(), tol),
        tol,
    )
    .expect("the closed form measures");
    assert_eq!(format!("{continued:?}"), format!("{measured:?}"));

    let mut d = geometric_cube::<Dual64>(Tol::witness());
    describe_as_intersections(&mut d.body, Tol::witness());
    let continued = topo::validate_geometric_certificate_structural(&d.body, tol)
        .expect("the cube passes the `_structural` door at a dual")
        .measure(topo::test_support::pinned_resolution(tol))
        .expect("a closed-form certificate's continuation cannot refuse at a dual")
        .met()
        .expect("the pinned resolution is met");
    let measured = topo::mass_properties_structural(
        &topo::test_support::finished("the cube", d.body.clone(), tol),
        tol,
    )
    .expect("the closed form measures at a dual");
    assert_eq!(
        (continued.volume_pad.to_bits(), continued.area_pad.to_bits()),
        (0, 0),
        "and so it does at a dual"
    );
    assert_eq!(format!("{continued:?}"), format!("{measured:?}"));
}
