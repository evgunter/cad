
mod review_probes {
    use super::*;

    /// P1: a Tilt-bound AllZero moves onto a reach that is no part of it.
    #[test]
    fn rp1_tilt_claim_moves_onto_a_reach_off_the_carrier() {
        let band = band();
        let a = 0.5_f64;
        let cone = Surface::Cone {
            frame: frame(Point3::origin(), Vec3::new(0.0, 0.0, 1.0)),
            half_angle: geom::HalfAngle::fixture(a),
        };
        let g = Vec3::new(a.sin(), 0.0, a.cos());
        let n = Vec3::new(a.cos(), 0.0, -a.sin());
        let o = Point3::origin();
        let (ruling, span) = line(o + g * 1.0, o + g * 3.0);
        let seg = Arc::new(Reach::of_span(&ruling, span).unwrap());
        let against = Against::Surface(cone.clone());
        eprintln!("range over the ruling's cover: {:?}", against.range_over(seg.region().unwrap().held()));
        // honest: every point of the ruling's cover stands 0 off the cone.
        let read = |_site: Point3<f64>| (0.0, 0.0);
        let tilt = Tilt { at: DatumAt::Middle, read: &read };
        let Ok(All::Zero(zero)) = all(&seg, &against, Some(tilt), NAMES, band) else {
            panic!("the ruling reads AllZero by the tilt")
        };
        eprintln!("bound = {:?}", zero.bound());
        let (stick, sspan) = line(o + g * 2.0, o + g * 2.0 + n * 0.9);
        let part = Arc::new(Reach::of_span(&stick, sspan).unwrap());
        let moved = zero.over(&part);
        let worst = part.known().iter().map(|k| true_stand_off(&cone, k.point()).abs()).fold(0.0, f64::max);
        eprintln!("over(part) = {}, part's worst true stand-off = {worst}", moved.is_some());
        assert!(moved.is_none(), "AllZero stands over a stick whose end is {worst} off the cone");
    }

    /// P2: a caller's tilt numbers make a false claim, against the door's own range.
    #[test]
    fn rp2_a_callers_tilt_numbers_make_a_false_claim() {
        let band = band();
        // (a) the slab hinged 50 eps: its far side stands 50 eps off; the caller's read says 0, 0.
        let (face, turned) = slab(50.0);
        let read = |_site: Point3<f64>| (0.0, 0.0);
        let tilt = Tilt { at: DatumAt::Middle, read: &read };
        let a = all(&face, &Against::Surface(turned.clone()), Some(tilt), NAMES, band);
        if let Ok(All::Zero(c)) = &a { eprintln!("(a) AllZero bound {:?}", c.bound()); } else { eprintln!("(a) {a:?}"); }
        // (b) the slab 1 above a plane; the read says 1000: the two intervals are disjoint.
        let lifted = plane(p(0.0, 0.0, -1.0), Vec3::new(0.0, 0.0, 1.0));
        let read = |_site: Point3<f64>| (1000.0, 0.0);
        let tilt = Tilt { at: DatumAt::Middle, read: &read };
        let b = all(&face, &Against::Surface(lifted), Some(tilt), NAMES, band);
        if let Ok(All::Nonzero(c)) = &b { eprintln!("(b) AllNonzero side {:?} floor {} bound {:?}", c.side(), c.floor(), c.bound()); } else { eprintln!("(b) {b:?}"); }
        assert!(!matches!(a, Ok(All::Zero(_))), "(a) a face 50 eps off is AllZero");
        assert!(!matches!(b, Ok(All::Nonzero(_))), "(b) disjoint bounds made a claim");
    }

    /// P3: AllZero against a line for points 1..5 off the line.
    #[test]
    fn rp3_all_zero_against_a_line_for_points_off_it() {
        let band = band();
        let held = geom::Line { origin: Point3::origin(), dir: UnitVec3::squared(Vec3::new(1.0, 0.0, 0.0)) };
        let against = Against::Line { line: held, normal: UnitVec3::squared(Vec3::new(0.0, 0.0, 1.0)) };
        let (c, span) = line(p(3.0, 0.0, 1.0), p(3.0, 0.0, 5.0));
        let seg = Arc::new(Reach::of_span(&c, span).unwrap());
        let got = all(&seg, &against, None, NAMES, band);
        eprintln!("{got:?}");
        assert!(!matches!(got, Ok(All::Zero(_))), "points 1 to 5 from the line read AllZero against it");
    }

    /// P4: containment is not exact: outside by 1e-15 passes, inside by 2.5e-15 fails.
    #[test]
    fn rp4_containment_is_a_band_not_exact() {
        let band = band();
        let ground = plane(Point3::origin(), Vec3::new(0.0, 0.0, 1.0));
        let (c, span) = line(p(0.0, 0.0, 1.0), p(0.0, 0.0, 2.0));
        let seg = Arc::new(Reach::of_span(&c, span).unwrap());
        let Ok(All::Nonzero(apart)) = all(&seg, &Against::Surface(ground.clone()), None, NAMES, band) else { panic!() };
        let mk = |z0: f64, z1: f64| {
            Arc::new(Reach::of_cover(Cover::segment(p(0.0, 0.0, z0), p(0.0, 0.0, z1)).unwrap()))
        };
        let outside = mk(1.0 - 1e-15, 2.0);
        let inside = mk(1.0 + 2.5e-15, 1.5);
        let well_inside = mk(1.0 + 1e-14, 1.5);
        eprintln!("floor {}; outside by 1e-15: {}; inside by 2.5e-15: {}; inside by 1e-14: {}",
            apart.floor(), apart.over(&outside).is_some(), apart.over(&inside).is_some(), apart.over(&well_inside).is_some());
        assert!(apart.over(&outside).is_none(), "a part reaching below the floor passes");
        assert!(apart.over(&inside).is_some(), "a part strictly inside is refused");
    }

    /// P5: a caller places a point of its own and reads a SomeNonzero at it.
    #[test]
    fn rp5_a_caller_places_its_own_point() {
        let band = band();
        let ground = plane(Point3::origin(), Vec3::new(0.0, 0.0, 1.0));
        let q = p(7.0, 7.0, 7.0);
        let made = Reach::of_face_region(Cover::points(vec![q]).unwrap(), &[q], &[]);
        let k = made.known()[0];
        let (face, _) = slab(0.0);
        // the slab face with q hulled in as a "vertex"
        let forged = Reach::of_face_region(face.region().unwrap().held().clone(), &[q], &[]);
        let claim = some(&forged, k, &Against::Surface(ground), SOME, band);
        eprintln!("{claim:?}");
        assert!(claim.is_err(), "a point the caller computed is known on the slab's reach");
    }
}
mod review_probes2 {
    use super::*;
    #[test]
    fn rp6_margin_of_all_nonzero() {
        let band = band();
        let ground = plane(Point3::origin(), Vec3::new(0.0, 0.0, 1.0));
        let (c, span) = line(p(0.0, 0.0, 1.0), p(0.0, 0.0, 2.0));
        let seg = Arc::new(Reach::of_span(&c, span).unwrap());
        let Ok(All::Nonzero(apart)) = all(&seg, &Against::Surface(ground), None, NAMES, band) else { panic!() };
        eprintln!("floor {} margin {:?}", apart.floor(), apart.margin());
    }
    #[test]
    fn rp7_line_along_its_normal() {
        let band = band();
        let z = UnitVec3::squared(Vec3::new(0.0, 0.0, 1.0));
        let against = Against::Line { line: geom::Line { origin: Point3::origin(), dir: z }, normal: z };
        let (c, span) = line(p(3.0, 0.0, 1.0), p(3.0, 0.0, 5.0));
        let seg = Arc::new(Reach::of_span(&c, span).unwrap());
        eprintln!("all: {:?}", all(&seg, &against, None, NAMES, band).map(|_| "claim"));
        eprintln!("some: {:?}", some(&seg, seg.known()[0], &against, SOME, band));
    }
}
