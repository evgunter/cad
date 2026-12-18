
mod delta_probes {
    use super::*;

    /// dp1 (was rp4): containment is exact at f64. Green on 7a06d9b81.
    #[test]
    fn dp1_containment_is_exact() {
        let band = band();
        let ground = plane(Point3::origin(), Vec3::new(0.0, 0.0, 1.0));
        let seg = span(p(0.0, 0.0, 1.0), p(0.0, 0.0, 2.0));
        let Ok(All::Nonzero(apart)) = all(&seg, &ground, band) else { panic!() };
        let mk = |z0: f64, z1: f64| Arc::new(Reach::of_cover(Cover::segment(p(0.0, 0.0, z0), p(0.0, 0.0, z1)).unwrap()));
        assert!(apart.over(&mk(1.0 - 1e-15, 2.0)).is_none());
        assert!(apart.over(&mk(1.0 + 2.5e-15, 1.5)).is_some());
        assert!(apart.over(&mk(1.0, 2.0 + 4e-16)).is_none(), "one ulp past the high end");
    }

    /// dp2: `over` re-labels the claim with the part, so `at` then answers for the part's points
    /// and not the old reach's. (Mutant dN2 — `over` keeping the old reach — survives the rows.)
    #[test]
    fn dp2_over_relabels_the_reach() {
        let band = band();
        let lifted = plane(p(0.0, 0.0, -1.0), Vec3::new(0.0, 0.0, 1.0));
        let (face, _) = slab(0.0);
        let Ok(All::Nonzero(above)) = all(&face, &lifted, band) else { panic!() };
        let half = polygon(&[p(0.0, 0.0, 0.0), p(50.0, 0.0, 0.0), p(50.0, 1.0, 0.0), p(0.0, 1.0, 0.0)]);
        let moved = above.over(&half).expect("the half");
        assert!(Arc::ptr_eq(moved.reach(), &half), "the claim over the part holds the part");
        let far = known(&face, p(100.0, 1.0, 0.0));
        assert!(moved.at(far).is_none(), "a point of the whole slab is not listed on the half");
        assert!(moved.at(known(&half, p(50.0, 1.0, 0.0))).is_some());
        assert_eq!(moved.band(), band);
        assert!(moved.against().shares_content_by(&lifted, |a, b| a == b));
    }

    /// dp3: a known point that is not a finite number. The constructor lists it, the cover does not
    /// hold it, and `AllNonzero::at` makes a `SomeNonzero` at it.
    #[test]
    fn dp3_a_nan_point_is_known_and_claimed() {
        let band = band();
        let ground = plane(Point3::origin(), Vec3::new(0.0, 0.0, 1.0));
        let nan = p(f64::NAN, 0.0, 0.0);
        let lost = Arc::new(Reach::of_face_region(Cover::points(vec![p(0.0, 0.0, 1.0)]).unwrap(), &[nan], &[]));
        let Ok(All::Nonzero(apart)) = all(&lost, &ground, band) else { panic!("the cover stands 1 up") };
        let at = apart.at(lost.known()[0]);
        eprintln!("at(NaN point) = {at:?}");
        assert!(at.is_none(), "a SomeNonzero at a point that is no number");
    }

    /// dp4: the exact comparison at the last subnormals.
    #[test]
    fn dp4_exact_to_the_last_subnormal() {
        let band = band();
        let ground = plane(Point3::origin(), Vec3::new(0.0, 0.0, 1.0));
        let tiny = f64::from_bits(1);
        let mk = |z0: f64, z1: f64| Arc::new(Reach::of_cover(Cover::segment(p(0.0, 0.0, z0), p(0.0, 0.0, z1)).unwrap()));
        let Ok(All::Zero(zero)) = all(&mk(2.0 * tiny, 1e-10), &ground, band) else { panic!() };
        eprintln!("below by one subnormal: {}; inside by one: {}; inside by two: {}",
            zero.over(&mk(tiny, 1e-10)).is_some(), zero.over(&mk(3.0 * tiny, 1e-10)).is_some(), zero.over(&mk(4.0 * tiny, 1e-10)).is_some());
    }

    /// dp5 (was rp5): a test (or any site with a reason) hands a point of its own.
    #[test]
    fn dp5_a_caller_places_its_own_point() {
        let band = band();
        let ground = plane(Point3::origin(), Vec3::new(0.0, 0.0, 1.0));
        let q = p(7.0, 7.0, 7.0);
        let (face, _) = slab(0.0);
        let forged = Reach::of_face_region(face.region().unwrap().held().clone(), &[q], &[]);
        let claim = some(&forged, forged.known()[0], &ground, band);
        eprintln!("{:?}", claim.as_ref().map(|c| (c.point(), c.floor())));
    }

    /// dp6: one row at the interval scalar: the All door, `over` and `at`.
    #[test]
    fn dp6_the_doors_at_the_interval_scalar() {
        use geom_core::Interval as I;
        let band = band();
        let q = |x: f64, y: f64, z: f64| Point3::new(<I as geom_core::Real>::from_f64(x), <I as geom_core::Real>::from_f64(y), <I as geom_core::Real>::from_f64(z));
        let n = Vec3::new(<I as geom_core::Real>::from_f64(0.0), <I as geom_core::Real>::from_f64(0.0), <I as geom_core::Real>::from_f64(1.0));
        let ground: Surface<I> = Surface::Plane { frame: Frame::new(Point3::origin(), n, Vec3::new(<I as geom_core::Real>::from_f64(1.0), <I as geom_core::Real>::from_f64(0.0), <I as geom_core::Real>::from_f64(0.0))) };
        let mk = |z0: f64, z1: f64| Arc::new(Reach::of_cover(Cover::segment(q(0.0, 0.0, z0), q(0.0, 0.0, z1)).unwrap()));
        let got = all_as(&mk(1.0, 2.0), &ground, ["claim_rows_far", "claim_rows_floor"], band);
        let Ok(All::Nonzero(apart)) = got else { panic!("{got:?}") };
        eprintln!("interval floor {:?}", apart.floor());
        assert!(apart.over(&mk(1.25, 1.75)).is_some(), "a part well inside");
        assert!(apart.over(&mk(0.5, 1.75)).is_none(), "a part below");
        eprintln!("the ends themselves at an enclosure: {}", apart.over(&mk(1.0, 2.0)).is_some());
    }
}
