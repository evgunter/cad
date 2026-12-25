//! M5 S12 interval lane: curved `revert` and the newly-live curved
//! ∖/∩ at the CERTIFIED scalar.
//!
//! Everything S12 adds is exact structure — a `bool` negation, a
//! surface-KEY equality, an arena scan of surface kinds — so none of it
//! can widen and none of it can escalate. That is precisely what makes
//! this lane worth running: it pins that the flip and the inheritance
//! are STILL bitwise at a scalar that widens everything metric around
//! them, and that the ops they unblock decide DEFINITELY from honest
//! enclosures rather than landing on an escalation.
//!
//! Rows: the involution and determinism rows bitwise on a curved
//! `Body<Interval>`; the blind hole and its ∩ twin with certified
//! volume enclosures containing the closed forms; the mixed-sense split
//! with the inherited bit read back; and the S13-flipped sphere row
//! (the half-buried ball's ∖ deciding definitely through the extent
//! scan, re-cut and plane×sphere germ arm at the certified scalar).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod certified {
    use core::f64::consts::PI;
    use geom_core::Tol;

    use crate::common::operands::m5_boss;
    use crate::common::sphere_recut::{
        RECUT_DECIDES_FROM, RECUT_HI_PER_EPS, RECUT_MAPPED_ENCLOSURE_HI, RECUT_PIN_EPS, plate,
        recut_ball,
    };
    use geom::Surface;
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Interval, RigidMotion};
    use profile::{
        Profile, ProfileLoop, RawLoop, SketchPlane, ValidatedProfile, test_support::bulge_loop,
    };
    use sweep::test_support::finished;
    use sweep::{ExtrudeSide, Extrusion, extrude};
    use topo::{Body, mass_properties};

    use crate::common::interval::{iv, p2, p3};

    fn validated(loops: Vec<ProfileLoop<Interval>>) -> ValidatedProfile<Interval> {
        Profile::new(SketchPlane::xy(), loops)
            .validate(Tol::witness())
            .unwrap()
    }

    const R: f64 = 0.35;

    /// A 3 × 3 × 1 plate with a concave semicircular notch on its `x = 3`
    /// wall — S11's `sense: false` arc wall at the certified scalar.
    fn notched() -> Body<Interval> {
        // Only (3, 1) leaves on an arc: the semicircular notch bowing
        // into the plate.
        let lp = bulge_loop::<Interval>(vec![
            (p2(0.0, 0.0), iv(0.0)),
            (p2(3.0, 0.0), iv(0.0)),
            (p2(3.0, 1.0), iv(-1.0)),
            (p2(3.0, 2.0), iv(0.0)),
            (p2(3.0, 3.0), iv(0.0)),
            (p2(0.0, 3.0), iv(0.0)),
        ]);
        extrude(
            &validated(vec![lp]),
            Extrusion::Distance {
                depth: iv(1.0),
                side: ExtrudeSide::Along,
            },
            Tol::witness(),
        )
        .unwrap()
        .body
        .into_body()
    }

    fn encloses(vol: Interval, analytic: f64, what: &str) {
        assert!(
            vol.lo() <= analytic && analytic <= vol.hi(),
            "{what}: enclosure [{}, {}] must contain {analytic}",
            vol.lo(),
            vol.hi()
        );
        assert!(
            vol.hi() - vol.lo() <= 1e-9,
            "{what}: enclosure stays tight, got width {}",
            vol.hi() - vol.lo()
        );
    }

    /// The flip is bitwise at the certified scalar: nothing widens, the
    /// involution is exact, and the chart is not perturbed (a widened
    /// sphere or cylinder chart would show up immediately here).
    #[test]
    fn interval_curved_revert_is_bitwise() {
        for body in [m5_boss(3, 0.0, 1.0), notched()] {
            let original = format!("{body:?}");
            let rev = body.revert().unwrap();
            assert_eq!(
                format!("{:?}", rev.revert().unwrap()),
                original,
                "involution"
            );
            assert_eq!(
                format!("{:?}", body.revert().unwrap()),
                format!("{rev:?}"),
                "determinism"
            );
            for (k, f) in body.faces() {
                let curved = !matches!(body.face_surface(k), Ok(Surface::Plane { .. }));
                let now = rev.get_face(k).unwrap().sense;
                assert_eq!(now, if curved { !f.sense } else { f.sense });
                if curved {
                    assert_eq!(
                        format!("{:?}", rev.face_surface(k).unwrap()),
                        format!("{:?}", body.face_surface(k).unwrap()),
                        "a chart must not widen under revert"
                    );
                }
            }
        }
    }

    /// The blind hole and its ∩ twin decide DEFINITELY at the certified
    /// scalar, with volume enclosures containing the closed forms.
    #[test]
    fn interval_curved_subtract_and_intersect_decide_definitely() {
        let a = finished("the plate", plate(), Tol::witness());
        let b = finished(
            "the boss",
            m5_boss::<geom_core::Interval>(3, 0.3, 1.0),
            Tol::witness(),
        );
        let cut =
            topo::subtract(&a, &b, Tol::witness()).expect("curved subtract decides at Interval");
        let cut = &cut.body().expect("a body").body;
        assert_eq!(topo::validate_geometric(cut, Tol::witness()), Ok(()));
        encloses(
            mass_properties(
                cut,
                Tol::witness(),
                topo::test_support::pinned_resolution(Tol::witness()),
            )
            .unwrap()
            .met()
            .expect("the pinned resolution is met")
            .closed
            .volume,
            3.0 * 3.0 * 0.8 - PI * R * R * 0.5,
            "blind hole",
        );

        let met =
            topo::intersect(&a, &b, Tol::witness()).expect("curved intersect decides at Interval");
        let met = &met.body().expect("a body").body;
        assert_eq!(topo::validate_geometric(met, Tol::witness()), Ok(()));
        encloses(
            mass_properties(
                met,
                Tol::witness(),
                topo::test_support::pinned_resolution(Tol::witness()),
            )
            .unwrap()
            .met()
            .expect("the pinned resolution is met")
            .closed
            .volume,
            PI * R * R * 0.5,
            "the plug",
        );
    }

    /// The mixed-sense split at the certified scalar: the fragments of the
    /// reversed wall still come back `sense: false`, and the volume
    /// enclosure still contains the exact closed form.
    #[test]
    fn interval_split_of_a_reversed_wall_inherits_the_bit() {
        let a = finished("the notched plate", notched(), Tol::witness());
        let lp = <ProfileLoop<Interval> as RawLoop<Interval>>::polygon([
            p2(2.0, 0.5),
            p2(4.0, 0.5),
            p2(4.0, 2.5),
            p2(2.0, 2.5),
        ]);
        let plane = SketchPlane::from_frame(RigidMotion::axes_xy(p3(0.0, 0.0, 0.3)));
        let vp = Profile::new(plane, vec![lp])
            .validate(Tol::witness())
            .unwrap();
        let b = extrude(
            &vp,
            Extrusion::Distance {
                depth: iv(0.4),
                side: ExtrudeSide::Along,
            },
            Tol::witness(),
        )
        .unwrap()
        .body;
        let b = finished("the block", b, Tol::witness());

        let notch = PI * 0.25 / 2.0;
        let out = topo::intersect(&a, &b, Tol::witness()).expect("the split decides at Interval");
        let out = &out.body().expect("a body").body;
        assert_eq!(topo::validate_geometric(out, Tol::witness()), Ok(()));
        encloses(
            mass_properties(
                out,
                Tol::witness(),
                topo::test_support::pinned_resolution(Tol::witness()),
            )
            .unwrap()
            .met()
            .expect("the pinned resolution is met")
            .closed
            .volume,
            (2.0 - notch) * 0.4,
            "the meet across the reversed wall",
        );
        let reversed = out
            .faces()
            .filter(|(fk, _)| !matches!(out.face_surface(*fk), Ok(Surface::Plane { .. })))
            .filter(|(_, f)| !f.sense.same_sense())
            .count();
        assert!(
            reversed > 0,
            "the mef re-mint did not inherit the parent bit at Interval"
        );
    }

    /// **CONSTRUCTION row, flipped from the S12 door pin** (M5 S13):
    /// the sphere class now goes ALL the way through at the certified
    /// scalar. The half-buried ball is the finding's own
    /// poking-but-not-crossing shape, so this row certifies the whole
    /// §1 chain under Interval — the extent scan's trileans decide
    /// definitely from honest enclosures, the re-cut's rigid rotation
    /// re-certifies, and the re-entered pipeline's plane×sphere germs
    /// mint arcs whose volume enclosure contains the closed form.
    ///
    /// **Scoped to ε ≥ [`RECUT_DECIDES_FROM`]** (#921). Below it
    /// the chain escalates on `geom_brep::CertifyRead::MappedSource`, and that
    /// escalation is honest rather than a defect, so the row asserts it
    /// instead of asserting a decision the scalar cannot make. The
    /// enclosure it escalates on is `[0, hi]`: its low end is exactly
    /// zero, so nothing about the locus is being denied — the carrier
    /// and its mapped source may coincide exactly, and the interval
    /// lane simply cannot see that they do. What `hi ≤ ε` asks at
    /// `T = Interval` is whether the CONSTRUCTION's accumulated
    /// enclosure width fits inside the tolerance, which is a question
    /// about conditioning, not about geometry; the geometry claim is
    /// the f64 lane's, and it holds three decades clear (K-REPORT's
    /// largest `zero`-classified margin for this predicate). D4 ¶2's
    /// certification and D2's prefer-intrinsic exemptions both already
    /// ratify that ε-tightening may escalate; an Interval indeterminate
    /// is a designed outcome, not a red.
    #[test]
    fn interval_sphere_subtract_decides_definitely_after_the_recut() {
        let ball = finished("the recut ball", recut_ball(), Tol::witness());
        let plate = finished("the plate", plate(), Tol::witness());

        let cut = topo::subtract(&plate, &ball, Tol::witness());
        if Tol::witness().eps() < RECUT_DECIDES_FROM {
            let Err(topo::BooleanError::CrossingInsertion { source, .. }) = cut else {
                panic!(
                    "below the enclosure width the chain must escalate on the mapped-source \
                     check, got {cut:?}"
                );
            };
            let topo::EulerOpError::DescriptionUncertified {
                error: geom_brep::CertifyError::Escalated { check, cause, .. },
                ..
            } = source
            else {
                panic!("the refusal must be a certification escalation, got {source:?}");
            };
            assert_eq!(check, geom_brep::CertCheck::MappedSource);
            assert_eq!(
                cause.predicate,
                Some(geom_brep::CertifyRead::MappedSource.erased())
            );
            let geom_core::ErrorTextReading::Enclosure { lo, hi } =
                cause.margin.diagnostic_f64_for_error_text()
            else {
                panic!(
                    "the escalation must carry an enclosure, got {:?}",
                    cause.margin
                );
            };
            // The honest content of the refusal: the enclosure does not
            // exclude exact coincidence (lo = 0), and it escaped the
            // band only by being WIDE — construction conditioning, not a
            // residual saying the carrier left its source.
            assert_eq!(lo, 0.0, "the enclosure must not exclude coincidence");
            assert!(
                hi > cause.band.zero(),
                "the enclosure must exceed the coincidence threshold, else it would classify"
            );
            // Pinned bit-exactly, both directions, at the ε it was
            // measured at (D9: same build, same inputs, same bits); held
            // within its measured tracking of ε elsewhere in the arm. A
            // ceiling alone at the pin would admit a partial tightening
            // in silence.
            let eps = Tol::witness().eps();
            if eps == RECUT_PIN_EPS {
                assert!(
                    hi == RECUT_MAPPED_ENCLOSURE_HI,
                    "the mapped-source enclosure is {hi:e}, not its measured value \
                     {RECUT_MAPPED_ENCLOSURE_HI:e} — the arc chain moved; re-measure and re-state"
                );
            } else {
                assert!(
                    hi <= RECUT_HI_PER_EPS * eps,
                    "the mapped-source enclosure {hi:e} is over {RECUT_HI_PER_EPS}·ε at ε = \
                     {eps:e} — the arc chain widened"
                );
            }
            // The cylinder class is unaffected by the arc-chain width
            // and still decides at this scalar.
            let boss = finished(
                "the boss",
                m5_boss::<geom_core::Interval>(3, 0.3, 1.0),
                Tol::witness(),
            );
            assert!(topo::subtract(&plate, &boss, Tol::witness()).is_ok());
            return;
        }
        let cut = cut.expect("S13: the sphere class decides");
        let cut = &cut.body().expect("a body").body;
        assert_eq!(topo::validate_geometric(cut, Tol::witness()), Ok(()));
        // plate − (ball zone between z = 0 and z = 0.8):
        // zone = 4π/3 − cap(0.7) − cap(0.5), cap(h) = πh²(3−h)/3.
        let cap = |h: f64| PI * h * h * (3.0 - h) / 3.0;
        let zone = 4.0 * PI / 3.0 - cap(0.7) - cap(0.5);
        let vol = mass_properties(
            cut,
            Tol::witness(),
            topo::test_support::pinned_resolution(Tol::witness()),
        )
        .unwrap()
        .met()
        .expect("the pinned resolution is met")
        .closed
        .volume;
        assert!(
            vol.lo() <= 7.2 - zone && 7.2 - zone <= vol.hi(),
            "enclosure [{}, {}] must contain {}",
            vol.lo(),
            vol.hi(),
            7.2 - zone
        );
        assert!(
            vol.hi() - vol.lo() <= 1e-6,
            "enclosure stays usably tight, got width {}",
            vol.hi() - vol.lo()
        );
        // And the cylinder class still decides at this scalar (S13
        // opens a class, it does not trade one away).
        let boss = finished(
            "the boss",
            m5_boss::<geom_core::Interval>(3, 0.3, 1.0),
            Tol::witness(),
        );
        assert!(topo::subtract(&plate, &boss, Tol::witness()).is_ok());
    }
}
