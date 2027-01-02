//! **The section value** (`geom_brep::pair_section`): the cylinder ×
//! sphere pose decided once, the components every reader takes, and the
//! carrying that marches the general rung.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{Curve3, Surface};
use geom_brep::{
    CarryError, CarryRefusal, ClassCarrier, Coincident, ComponentShape, PairSection, SectionError,
    SectionRead, SsiLane, ZeroKind,
};
use geom_core::{Band, Point3, Tol, Vec3};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// A cylinder of radius `r` about `z` through the origin.
fn cylinder(r: f64) -> Surface<f64> {
    Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, -3.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
    }
}

/// A sphere of radius `big` about `(d, 0, 0.2)`.
fn sphere(d: f64, big: f64) -> Surface<f64> {
    Surface::Sphere {
        frame: geom::Frame::new(
            Point3::new(d, 0.0, 0.2),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: geom::Radius::fixture(big, geom_core::Tol::witness()),
    }
}

fn built(a: &Surface<f64>, b: &Surface<f64>) -> PairSection<f64> {
    match geom_brep::pair_section(a, b, None, None::<geom_core::NoLane>, band()) {
        Ok(SectionRead::Built(section)) => section,
        other => panic!("expected the section, got {other:?}"),
    }
}

fn on_both(p: Point3<f64>, a: &Surface<f64>, b: &Surface<f64>, what: &str) {
    for s in [a, b] {
        let r = geom_brep::implicit_residual(s, p);
        assert!(r.abs() < 1e-12, "{what}: {p:?} is {r:e} off {s:?}");
    }
}

/// **The coaxial pose**: two circles of the cylinder's radius, each on
/// both surfaces, winding about the cylinder and not the sphere, told
/// apart by their side of the centre's plane; the coincidence that
/// chose the arm is the record the Boolean keeps. Carried without a
/// march door: both carriers are closed forms.
#[test]
fn the_coaxial_pose_is_two_circles_and_records_its_coincidence() {
    let (cyl, sph) = (cylinder(1.0), sphere(0.0, 2.0));
    let section = built(&cyl, &sph);
    let (decided, _) = section.coincidence().expect("the coaxiality is recorded");
    assert_eq!(
        (decided.name(), decided),
        (
            geom_brep::CsDecision::Coaxial.erased(),
            Coincident::CylinderSphere
        )
    );
    assert!(section.tangency().is_none(), "no tangency");
    assert_eq!(
        section.counted().expect("a counted section").len(),
        2,
        "two circles"
    );
    for (k, c) in section
        .counted()
        .expect("a counted section")
        .iter()
        .enumerate()
    {
        assert_eq!(
            c.winds,
            [true, false],
            "circle {k} winds about the cylinder"
        );
        let ClassCarrier::Closed(curve @ Curve3::Circle(..)) = &c.carrier else {
            panic!("circle {k}: a closed-form circle, got {:?}", c.carrier);
        };
        for i in 0..6 {
            on_both(curve.eval(f64::from(i)), &cyl, &sph, "a coaxial circle");
        }
    }
    let swapped = built(&sph, &cyl);
    assert_eq!(
        swapped.counted().expect("a counted section")[0].winds,
        [false, true],
        "the order asked of"
    );
    let carried = section
        .carry(None::<geom_core::NoLane>, band())
        .expect("closed forms carry");
    let p = match &section.counted().expect("a counted section")[1].carrier {
        ClassCarrier::Closed(curve) => curve.eval(0.4),
        _ => unreachable!(),
    };
    let foot = on_arc(carried.site(p, band()).unwrap());
    assert_eq!(foot.component, 1, "the foot's component");
}

/// **A tangency is classification data**, decided once: the coaxial
/// tangent circle (`geom_brep::CsDecision::WallReach`), an off-axis sphere touching the wall
/// from outside or inside (`geom_brep::CsDecision::NearReach`, one point on the nearest
/// ruling), and the figure-eight's node (`geom_brep::CsDecision::FarReach`). None carries.
#[test]
fn a_tangency_is_classification_data_and_does_not_carry() {
    for (label, d, r, big, decision, shape, at) in [
        (
            "tangent circle",
            0.0,
            1.0,
            1.0,
            geom_brep::CsDecision::WallReach.erased(),
            ComponentShape::Loop,
            None,
        ),
        (
            "touch outside",
            1.5,
            0.5,
            1.0,
            geom_brep::CsDecision::NearReach.erased(),
            ComponentShape::Point,
            Some(Point3::new(0.5, 0.0, 0.2)),
        ),
        (
            "touch inside",
            0.3,
            1.0,
            0.7,
            geom_brep::CsDecision::NearReach.erased(),
            ComponentShape::Point,
            Some(Point3::new(1.0, 0.0, 0.2)),
        ),
        (
            "node",
            0.5,
            0.5,
            1.0,
            geom_brep::CsDecision::FarReach.erased(),
            ComponentShape::Loop,
            None,
        ),
    ] {
        let (cyl, sph) = (cylinder(r), sphere(d, big));
        let section = built(&cyl, &sph);
        let zero = section.tangency().expect("a tangency");
        assert_eq!(
            (zero.decision.name(), zero.decision.kind()),
            (decision, ZeroKind::Tangency),
            "{label}"
        );
        let [c] = section.counted().expect("a counted section") else {
            panic!("{label}: one component");
        };
        assert_eq!(c.shape, shape, "{label}");
        // The coaxial circle carries its curve; a point touch and the
        // node's loop carry none.
        assert_eq!(
            matches!(c.carrier, ClassCarrier::Tangent(_)),
            label == "tangent circle",
            "{label}: {:?}",
            c.carrier
        );
        assert_eq!(
            c.carrier.unminted(),
            Some(geom_brep::NoCarrier::Tangent),
            "{label}"
        );
        if let Some(at) = at {
            assert!(
                (c.witness.unwrap() - at).norm() < 1e-12,
                "{label}: {:?}",
                c.witness
            );
        }
        assert!(
            matches!(
                section.carry(None::<geom_core::NoLane>, band()),
                Err(CarryError::Refused(CarryRefusal::Unminted(_)))
            ),
            "{label}: a tangency does not carry"
        );
    }
}

/// **Off the axis the reach counts the loops**: none short of the wall,
/// one past its nearest ruling, two past its farthest, each loop on the
/// general rung and two winding about the cylinder; each loop's witness,
/// the ruling sweep's, lies on both surfaces, the two loops' on opposite
/// sides of the centre's height.
#[test]
fn off_the_axis_the_reach_counts_the_loops() {
    let none = built(&cylinder(0.5), &sphere(2.0, 0.5));
    assert!(
        none.counted().expect("a counted section").is_empty(),
        "the sphere misses the wall"
    );
    let (cyl, sph) = (cylinder(0.5), sphere(0.5, 0.3));
    let one = built(&cyl, &sph);
    let [c] = one.counted().expect("a counted section") else {
        panic!("one loop");
    };
    assert_eq!(c.winds, [false, false], "null on both carriers");
    assert!(matches!(c.carrier, ClassCarrier::General));
    on_both(c.witness.unwrap(), &cyl, &sph, "the lone loop's witness");
    let two = built(&cylinder(0.5), &sphere(0.1, 0.7));
    assert_eq!(
        two.counted().expect("a counted section").len(),
        2,
        "two loops"
    );
    let (cyl, sph) = (cylinder(0.5), sphere(0.1, 0.7));
    let mut heights = Vec::new();
    for c in two.counted().expect("a counted section") {
        assert_eq!(c.winds, [true, false], "each winds about the cylinder");
        assert!(matches!(c.carrier, ClassCarrier::General));
        let w = c.witness.expect("each loop witnessed");
        on_both(w, &cyl, &sph, "a ring's witness");
        heights.push(w.z - 0.2);
    }
    assert!(
        heights[0] * heights[1] < 0.0,
        "one witness on each ring: {heights:?} about the centre's height"
    );
}

/// **An axis offset in the band escalates** (`geom_brep::CsDecision::Coaxial`), and a reach
/// in the band too: the pose never folds a conditioning verdict into an
/// arm's absence.
#[test]
fn a_pose_in_the_band_escalates() {
    let b = band();
    let mid = (b.zero() + b.escalate()) / 2.0;
    for (label, d, big, want) in [
        ("offset", mid, 0.75, geom_brep::CsDecision::Coaxial.erased()),
        (
            "far reach",
            0.25,
            0.75 + mid,
            geom_brep::CsDecision::FarReach.erased(),
        ),
        (
            "wall reach",
            0.0,
            0.5 + mid,
            geom_brep::CsDecision::WallReach.erased(),
        ),
    ] {
        match geom_brep::pair_section(
            &cylinder(0.5),
            &sphere(d, big),
            None,
            None::<geom_core::NoLane>,
            b,
        ) {
            Err(SectionError::Escalated(diag)) => {
                assert_eq!(diag.predicate, want, "{label}");
            }
            other => panic!("{label}: expected an escalation, got {other:?}"),
        }
    }
}

/// **A radius not definitely positive is no operand**, either radius,
/// zero, negative or in the band: a cylinder's and a sphere's radius is
/// its witness's, whose mint refuses each under its own row, so no
/// reading of the pair meets one. The in-band radius is the fuzzer's
/// pose 1562 at ε = 1e-6, a sphere `2.865·zero` in radius.
#[test]
fn a_radius_not_definitely_positive_is_refused_where_it_is_minted() {
    use crate::shared::surf::unminted;
    use geom_core::Sign;
    for radius in [-0.5, -0.7, -0.3] {
        assert_eq!(unminted(radius), Ok(Sign::Negative), "radius {radius}");
    }
    assert_eq!(unminted(0.0), Ok(Sign::Zero), "a zero radius");
    let small = 2.865_155_564_080_179_6 * band().zero();
    assert_eq!(
        unminted(small)
            .expect_err("a radius in the band is undecided")
            .predicate,
        geom::RadiusMint::Convention.erased(),
    );
}

/// **The general rung carries through its door**: a marched loop is a
/// periodic spline with its certificate, the witness's foot on it;
/// without the door the carrying refuses by the scalar's name. Seated
/// at a parameter it is the same carrier over the span from there to a
/// turn on, as a circle is, its certificate the loop's own; at its base
/// knot the span is kept. A loop no site seats reads its base opening.
#[test]
fn the_general_rung_carries_through_its_door() {
    let (cyl, sph) = (cylinder(0.5), sphere(0.5, 0.3));
    let section = built(&cyl, &sph);
    assert!(
        matches!(
            section.carry(None::<geom_core::NoLane>, band()),
            Err(CarryError::Refused(CarryRefusal::NoLane { scalar: "f64" }))
        ),
        "no door, no march"
    );
    let carried = section
        .carry(Some(SsiLane::marched()), band())
        .expect("the lone loop marches");
    let [c] = carried.components() else {
        panic!("one carried component");
    };
    assert!(
        c.closed() && c.certificate().is_some(),
        "a closed certified loop"
    );
    assert!(
        matches!(**c.carrier(), Curve3::Periodic(_)) && c.carrier().period().is_some(),
        "a closed fitted loop is a periodic spline: {:?}",
        c.carrier().kind()
    );
    let witness = section.counted().expect("a counted section")[0]
        .witness
        .unwrap();
    assert_eq!(on_arc(carried.site(witness, band()).unwrap()).component, 0);
    // Unseated, the loop reads its base opening: one net over the whole
    // period, closed on one control point, every interior knot simple.
    let whole = c.carrier().clamped_net(c.span()).unwrap().unwrap();
    assert_eq!(whole.domain(), c.span());
    assert!(
        interior_knots(&whole).iter().all(|k| k.1 == 1),
        "the unseated loop's knots are simple"
    );
    let ends = [
        whole.control()[0],
        whole.control()[whole.control().len() - 1],
    ];
    assert!(
        ends[0].equals_exactly(ends[1]),
        "the unseated loop closes on one control point"
    );
    let (lo, hi) = c.span();
    let at = lo + 0.37 * (hi - lo);
    let seated = section.seat(c, at).expect("the loop seats");
    assert_eq!(seated.span(), (at, at + (hi - lo)), "seated by its span");
    assert!(
        seated.carrier().same_content(c.carrier()),
        "the seated loop's carrier is the loop's, untouched"
    );
    let (held, own) = (seated.certificate().unwrap(), c.certificate().unwrap());
    assert_eq!(
        (
            held.limbs().unwrap().hull_sup,
            held.limbs().unwrap().on_locus_max,
            held.limbs().unwrap().tube_boxes
        ),
        (
            own.limbs().unwrap().hull_sup,
            own.limbs().unwrap().on_locus_max,
            own.limbs().unwrap().tube_boxes
        ),
        "and its certificate the loop's own, taken once"
    );
    let kept = section.seat(c, lo).expect("a seat at the base knot");
    assert_eq!(
        kept.span(),
        c.span(),
        "a loop seated at its base knot is kept"
    );
    // A seat read a turn off is the same seat, in the base turn.
    let off = section.seat(c, at - (hi - lo)).expect("a seat a turn back");
    assert_eq!(off.span().0, at, "a seat is read in the loop's base turn");
}

/// The interior knots of `net`, each with its multiplicity.
fn interior_knots(net: &geom::NurbsCurve3<f64>) -> Vec<(f64, usize)> {
    let runs: Vec<(f64, usize)> = net.knot_values().runs().collect();
    runs[1..runs.len() - 1].to_vec()
}

/// **A seated loop has no start**: over five poses, one loop and two,
/// every component seated at nineteen interior parameters, at six
/// within rounding of its base knot, at the base knot itself, and on a
/// knot and an ulp to each side of it reads, over its seated span, a
/// clamped view whose interior knots are all simple, and whose every
/// point is the loop's point there, a whole period back where the span
/// runs past the base turn, to 1e-12. No seat is a special case: none
/// refuses, none is decided near anything, and the view's ends are one
/// point. The seats on a knot certify; one an ulp under a knot reads a
/// first span that narrow, which the certificate may refuse
/// (`work/sectarms/a-clamped-view-ending-within-three-ulps-of-a-knot-holds-a-span-no-hull-reads.md`).
#[test]
fn a_seated_loop_has_no_start() {
    for (d, big) in [
        (0.5, 0.3),
        (0.35, 0.3),
        (0.2, 0.699),
        (0.1, 0.7),
        (0.62, 0.15),
    ] {
        let (cyl, sph) = (cylinder(0.5), sphere(d, big));
        let section = built(&cyl, &sph);
        let carried = section
            .carry(Some(SsiLane::marched()), band())
            .unwrap_or_else(|e| panic!("d {d}, R {big}: the section carries, got {e:?}"));
        for c in carried.components() {
            let (lo, hi) = c.span();
            let period = hi - lo;
            let whole = c.carrier().clamped_net(c.span()).unwrap().unwrap();
            let mut ats: Vec<f64> = (1..20)
                .map(|k| lo + period * f64::from(k) / 20.0 + 1e-3)
                .collect();
            ats.extend([
                lo,
                lo + 1e-15,
                lo + 1e-12,
                lo + 1e-9,
                hi - 1e-9,
                hi - 1e-12,
                hi - 1e-15,
            ]);
            // A seat exactly on a knot of the loop, and an ulp to each
            // side of one.
            let knots = interior_knots(&whole);
            let knot = knots[knots.len() / 3].0;
            ats.extend([knot, knot.next_down(), knot.next_up()]);
            for at in ats {
                let seated = section
                    .seat(c, at)
                    .unwrap_or_else(|e| panic!("d {d}, R {big}: seat {at}: {e:?}"));
                assert!(
                    seated.closed() && seated.certificate().is_some(),
                    "d {d}, R {big}: seat {at} is closed and certified"
                );
                let (s0, s1) = seated.span();
                let view = seated
                    .carrier()
                    .clamped_net(seated.span())
                    .unwrap()
                    .unwrap_or_else(|e| panic!("d {d}, R {big}: seat {at}: {e}"));
                assert_eq!(view.domain(), (s0, s1), "d {d}, R {big}: seat {at}");
                let worst = interior_knots(&view).iter().map(|k| k.1).max();
                assert_eq!(
                    worst,
                    Some(1),
                    "d {d}, R {big}: seat {at}: every interior knot of the view is simple"
                );
                assert!(
                    (view.eval(s0) - view.eval(s1)).norm() < 1e-12,
                    "d {d}, R {big}: seat {at}: the seated span closes"
                );
                for k in 0..=4000 {
                    let u = s0 + (s1 - s0) * f64::from(k) / 4000.0;
                    let v = if u <= hi { u } else { u - period };
                    let gap = (view.eval(u) - whole.eval(v)).norm();
                    assert!(gap < 1e-12, "d {d}, R {big}: seat {at}: {gap:e}");
                }
                // The seats on and beside a knot certify at the edge
                // door's limbs as the whole loop does: on the base knot
                // and on a knot, an ulp over a knot (the knot then lies
                // outside the view), and within 1e-15 and 1e-12 of the
                // base knot on either side (a span of four ulps or
                // more). The one seat left out is the ulp under a knot,
                // whose first span is one ulp wide and which the tube
                // limb refuses on some loops: the open fork
                // `work/sectarms/a-clamped-view-ending-within-three-ulps-of-a-knot-holds-a-span-no-hull-reads.md`.
                let certified = [
                    knot,
                    knot.next_up(),
                    lo,
                    lo + 1e-15,
                    lo + 1e-12,
                    hi - 1e-12,
                    hi - 1e-15,
                ];
                if certified.contains(&at) {
                    geom_brep::certify_rung3(
                        &view,
                        None,
                        &geom_brep::SsiOperand::Analytic(&cyl),
                        &geom_brep::SsiOperand::Analytic(&sph),
                        big * 2.0,
                        band(),
                    )
                    .unwrap_or_else(|e| {
                        panic!("d {d}, R {big}: seat {at}: the view certifies, got {e:?}")
                    });
                }
            }
        }
    }
}

/// **Every pair the value does not build names its door**, by variant,
/// with the side each operand stands on in both orders: two planes
/// (`PlanePlane`), a sphere on a cone's axis
/// (`ConeSphereCoaxial`), a torus on it (`ConeTorusCoaxial`) and two
/// cones through one apex (`Unclassified`). `serves` answers the kind
/// level. A value that names another door, or a side that does not follow
/// the order: red.
#[test]
fn every_other_pair_is_read_elsewhere() {
    use geom_brep::ClosedDoor;
    use geom_brep::PairSide::{First, Second};
    let frame = |at: Point3<f64>, axis: Vec3<f64>| {
        let axis = axis.normalize();
        geom::Frame::new(at, axis, axis.orthonormal_basis().0)
    };
    let z = Vec3::new(0.0, 0.0, 1.0);
    let plane = Surface::Plane {
        frame: frame(Point3::new(0.0, 0.0, 0.0), z),
    };
    let cone = |apex: Point3<f64>, axis: Vec3<f64>, half: f64| {
        Surface::Cone(geom::Cone::at_apex(
            frame(apex, axis),
            geom::ConeSlope::fixture_half_angle(half),
        ))
    };
    let k = cone(Point3::new(0.0, 0.0, -3.0), z, 0.5);
    let through = cone(Point3::new(0.0, 0.0, -3.0), Vec3::new(1.0, 0.0, 0.0), 0.4);
    let ball = Surface::Sphere {
        frame: frame(Point3::new(0.0, 0.0, 1.0), z),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let ring = Surface::Torus {
        frame: frame(Point3::new(0.0, 0.0, -1.0), z),
        ring: geom::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()),
    };
    let region = Some(geom_brep::ExtentBall::fixture(
        Point3::new(0.0, 0.0, 0.0),
        8.0,
    ));
    type Named = fn(&ClosedDoor) -> bool;
    let rows: [(&str, &Surface<f64>, &Surface<f64>, Named); 7] = [
        ("two planes", &plane, &plane, |d| {
            matches!(d, ClosedDoor::PlanePlane)
        }),
        ("cone, sphere", &k, &ball, |d| {
            matches!(d, ClosedDoor::ConeSphereCoaxial { cone: First })
        }),
        ("sphere, cone", &ball, &k, |d| {
            matches!(d, ClosedDoor::ConeSphereCoaxial { cone: Second })
        }),
        ("cone, torus", &k, &ring, |d| {
            matches!(d, ClosedDoor::ConeTorusCoaxial { cone: First })
        }),
        ("torus, cone", &ring, &k, |d| {
            matches!(d, ClosedDoor::ConeTorusCoaxial { cone: Second })
        }),
        ("two cones through one apex", &k, &through, |d| {
            matches!(
                d,
                ClosedDoor::Unclassified {
                    which: "cone×cone",
                    ..
                }
            )
        }),
        ("the other way round", &through, &k, |d| {
            matches!(
                d,
                ClosedDoor::Unclassified {
                    which: "cone×cone",
                    ..
                }
            )
        }),
    ];
    for (what, a, b, named) in rows {
        let served = !matches!(
            (a.kind(), b.kind()),
            (geom::SurfaceKind::Plane, geom::SurfaceKind::Plane)
        );
        assert_eq!(
            geom_brep::pair_section::serves(a.kind(), b.kind()),
            served,
            "{what}: served by kind"
        );
        match geom_brep::pair_section(a, b, region, None::<geom_core::NoLane>, band()) {
            Ok(SectionRead::Elsewhere(door)) => assert!(named(&door), "{what}: got {door:?}"),
            other => panic!("{what}: read elsewhere, got {other:?}"),
        }
    }
}

/// **Two declared-equal walls whose axes meet at a sliver of an angle
/// are the bisector ellipses' two loops.** Unit walls about `y` and
/// about `y` turned by `φ` about `z` through the origin, `φ` four
/// band-widths clear of parallel at their radius: the table reads the
/// axes as meeting and constructs the bisector ellipses, the one across
/// both axes with semi-axes `1/cos(φ/2)` and `1`, an `O(φ²)` difference
/// far inside the band. Both loops turn about the axes' meeting point,
/// each about its own bisector plane's normal. At a `φ` in the band the
/// pose's own row escalates (`geom_brep::CcDecision::Parallel`). Read on the section
/// value's pose across a region of the walls' radius
/// (`geom_brep::CylinderCylinderPose::node_planes`).
#[test]
fn declared_equal_walls_meeting_at_a_sliver_are_the_bisector_loops() {
    let b = band();
    let wall = |phi: f64| geom::Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(-phi.sin(), phi.cos(), 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        ),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let phi = (4.0 * b.escalate()).asin();
    let (a, c) = (wall(0.0), wall(phi));
    // `â₁ ± â₂` in closed form: `a₁ − a₂` would read its `y` off
    // `1 − cos φ`, to `u/φ²`.
    let (sh, ch) = (phi / 2.0).sin_cos();
    let (across, along) = (Vec3::new(-sh, ch, 0.0), Vec3::new(ch, sh, 0.0));
    // The operation's region for two such walls two long about the
    // origin: the ball about their boxes' overlap, `[−1, 1]³`, radius
    // `√3`, which levers the tilt by `√3` (four band-widths at the radius
    // read about seven across it, still definite; the in-band tilt below
    // reads `0.95·escalate`, still in band).
    let region = geom_brep::Reach::Ball(geom_brep::ExtentBall::of_box(
        Point3::new(-1.0, -1.0, -1.0),
        Point3::new(1.0, 1.0, 1.0),
    ));
    let pose = |x: &geom::Surface<f64>, y: &geom::Surface<f64>| {
        geom_brep::CylinderCylinderPose::decide(x, y, &region, b).expect("two cylinders")
    };
    for (label, x, y) in [("a, b", &a, &c), ("b, a", &c, &a)] {
        let planes = pose(x, y)
            .unwrap_or_else(|e| panic!("{label}: a decided pose, got {e:?}"))
            .node_planes()
            .unwrap_or_else(|| panic!("{label}: the bisector pose"))
            .planes;
        let (center, normals) = (planes[0].origin, planes.map(|p| p.normal));
        assert!(
            (center - Point3::origin()).norm() < 1e-15,
            "{label}: centre {center:?}"
        );
        assert!(
            normals.iter().any(|m| m.cross(across).norm() < 1e-12)
                && normals.iter().any(|m| m.cross(along).norm() < 1e-12),
            "{label}: the bisector planes' normals, got {normals:?}"
        );
    }
    let c = wall(((b.zero() + b.escalate()) / 2.0).asin());
    for (label, x, y) in [("a, b", &a, &c), ("b, a", &c, &a)] {
        let got = pose(x, y);
        assert!(
            matches!(&got, Err(geom_brep::SectionError::Escalated(d)) if d.predicate == geom_brep::CcDecision::Parallel.erased()),
            "{label} in band: got {:?}",
            got.map(|p| p.stance())
        );
    }
}

// ---------------------------------------------------------------------
// The pose against the formulas it retired, and the sites near the node
// (the dual review of SECT step 1a; R1's and R2's rows, deduplicated).
// ---------------------------------------------------------------------

/// A unit vector square to `a`.
fn square_to(a: Vec3<f64>) -> Vec3<f64> {
    let t = if a.x.abs() < 0.9 {
        Vec3::new(1.0, 0.0, 0.0)
    } else {
        Vec3::new(0.0, 1.0, 0.0)
    };
    let u = t - a * t.dot(a);
    u * (1.0 / u.norm())
}

/// A cylinder of radius `r` about `axis` through `origin`.
fn cylinder_about(origin: Point3<f64>, axis: Vec3<f64>, r: f64) -> Surface<f64> {
    Surface::Cylinder {
        frame: geom::Frame::new(origin, axis, square_to(axis)),
        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
    }
}

/// A sphere of radius `big` about `center`.
fn sphere_at(center: Point3<f64>, big: f64) -> Surface<f64> {
    Surface::Sphere {
        frame: geom::Frame::new(center, Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0)),
        radius: geom::Radius::fixture(big, geom_core::Tol::witness()),
    }
}

fn sign(m: f64) -> Option<geom_core::Sign> {
    geom_core::k_stats::decide(
        geom_core::test_support::StandIn::Reading,
        geom_core::Margin::of(m),
        band(),
    )
    .ok()
}

/// What the interior-loop guard reads off a pair.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Class {
    Empty,
    Lone,
    Pair,
    Touch,
    Tangent,
}

/// **The retired guard arm** (`section_cert::sphere_cylinder` as it
/// stood before step 1a), transcribed: the reach `R − |e − r|` read
/// first, then the girdle `e + r − R`, at the centre's offset `e` from
/// the axis. A `Zero` reach beside a `Positive` girdle is the touch;
/// any other `Zero` or undecided row is the tangency.
fn retired_guard(e: f64, r: f64, big: f64) -> Class {
    use geom_core::Sign;
    match (sign(big - (e - r).abs()), sign(e + r - big)) {
        (None, _) => Class::Tangent,
        (Some(Sign::Zero), Some(Sign::Positive)) => Class::Touch,
        (Some(Sign::Zero), _) | (Some(_), None | Some(Sign::Zero)) => Class::Tangent,
        (Some(Sign::Negative), Some(_)) => Class::Empty,
        (Some(Sign::Positive), Some(Sign::Positive)) => Class::Lone,
        (Some(Sign::Positive), Some(Sign::Negative)) => Class::Pair,
    }
}

/// **The retired coincidence row** (`glue::frame_rows` over
/// `cylinder_sphere_section`): written where the offset decided `Zero`,
/// both radii decided positive and `R − r` decided.
fn retired_row(e: f64, r: f64, big: f64) -> bool {
    use geom_core::Sign;
    sign(e) == Some(Sign::Zero)
        && sign(r) == Some(Sign::Positive)
        && sign(big) == Some(Sign::Positive)
        && sign(big - r).is_some()
}

/// The offset as the pose reads it: an offset decided `Zero` is the
/// coaxial pose, whose reach and girdle are `±(R − r)`. The retired arm
/// read `|e − r|` with the measured residual `e`, so where `R − r` lies
/// within `e ≤ zero` of a band edge the two can read different signs;
/// the pose's reading is the coaxial one it decided.
fn decided_offset(e: f64) -> f64 {
    if sign(e) == Some(geom_core::Sign::Zero) {
        0.0
    } else {
        e
    }
}

/// **The escalation widths past the escalate edge within which the
/// value's ruling sweep may escalate an extreme of `Δ`.** The sweep reads
/// `Δ = R − ρ` along the wall's rulings; its extremes are the near reach
/// `R − |e − r|` (at the near ruling) and the far reach `R − (e + r)` (at
/// the far one). Where an extreme stands `x` widths past the edge, the
/// ruling angle about it reads in the band (`|Δ| <` escalate) between
/// `φ_a`, where `Δ` has fallen `x` widths, and `φ_b`, where it has fallen
/// `2 + x`. The cell from the extreme's ruling is never monotone, so the
/// sweep must cut it at a decided angle short of `φ_a`, and its cuts are
/// the middle and ±⅛, ±¼ of a cell's width, a ratio of three end to end.
/// It finds one wherever `φ_b / φ_a` is under three. `Δ` falls from an
/// extreme at least linearly in the angle (a kink, where the near ruling
/// runs through the centre) and at most quadratically (a smooth extreme),
/// so `φ_b / φ_a` lies between `√((2 + x)/x)` and `(2 + x)/x`, under three
/// once `x` is past a quarter (smooth) or one (kink). Measured
/// (2026-11-04): over 46 614 poses, one or the other extreme swept through
/// four widths past the edge at ε 1e-6, 1e-9 and 1e-12, every ruling
/// escalation stood within 0.29 of a width of the edge.
const SWEEP_ZONE_WIDTHS: f64 = 1.0;

/// **Whether the value's ruling sweep may escalate a crossing the retired
/// formulas count**: an extreme of `Δ` within [`SWEEP_ZONE_WIDTHS`] past the
/// escalate edge.
fn sweep_may_escalate(e: f64, r: f64, big: f64) -> bool {
    let k = band().escalate();
    [big - (e - r).abs(), big - (e + r)]
        .iter()
        .any(|m| m.abs() <= k * (1.0 + SWEEP_ZONE_WIDTHS))
}

/// Whether the value's `new` reading stands against the retired `old`:
/// the same, or the ruling sweep's escalation of a crossing
/// [`sweep_may_escalate`] names, counted in `escalated`.
fn reads_as_retired(
    new: (Class, bool),
    old: (Class, bool),
    (e, r, big): (f64, f64, f64),
    escalated: &mut usize,
) -> bool {
    if new == old {
        return true;
    }
    let crossing = matches!(old, (Class::Lone | Class::Pair, false));
    let escalates = new == (Class::Tangent, false) && crossing && sweep_may_escalate(e, r, big);
    *escalated += usize::from(escalates);
    escalates
}

/// The value's reading of a pair: its guard class, and whether it
/// records a coincidence.
fn read_class(a: &Surface<f64>, b: &Surface<f64>) -> (Class, bool) {
    match geom_brep::pair_section(a, b, None, None::<geom_core::NoLane>, band()) {
        Ok(SectionRead::Built(s)) => {
            let class = if s.tangency().is_some() {
                match s.counted().expect("a counted section") {
                    [c] if c.shape == ComponentShape::Point && c.witness.is_some() => Class::Touch,
                    _ => Class::Tangent,
                }
            } else {
                match s.counted().expect("a counted section").len() {
                    0 => Class::Empty,
                    1 => Class::Lone,
                    2 => Class::Pair,
                    n => panic!("{n} components"),
                }
            };
            (class, s.coincidence().is_some())
        }
        Err(SectionError::Escalated(_)) => (Class::Tangent, false),
        other => panic!("positive radii build or escalate, got {other:?}"),
    }
}

/// **The boundary enumeration**: every offset and radius boundary of the
/// pose, at and either side of the band's edges, in both orders. Off the
/// band the value reads the retired arm's class and writes the retired
/// coincidence row exactly; an offset inside the band (`zero < e <
/// escalate`) is the one ruling step 1a moved: the pose escalates the
/// offset itself, so the guard reads a tangency where the retired arm
/// read the reach and girdle of an off-axis pose. An offset decided
/// `Zero` but not exactly zero is read as the coaxial pose
/// ([`decided_offset`]).
#[test]
fn the_pose_reads_the_retired_formulas_at_every_boundary() {
    let b = band();
    let (z, k) = (b.zero(), b.escalate());
    let r = 0.5;
    let offsets = [
        0.0,
        0.3 * z,
        z,
        2.0 * z,
        0.5 * (z + k),
        k,
        1.5 * k,
        3.0 * k,
        1e-3,
        0.1,
        0.2,
        0.5,
        0.7,
        1.2,
    ];
    let nudges = [
        -3.0 * k,
        -k,
        -0.5 * (z + k),
        -z,
        -0.3 * z,
        0.0,
        0.3 * z,
        z,
        0.5 * (z + k),
        k,
        3.0 * k,
        0.05,
        -0.05,
    ];
    let (mut n, mut in_band, mut escalated) = (0, 0, 0);
    for e in offsets {
        let sph_centre = Point3::new(e, 0.0, 0.2);
        for base in [(e - r).abs(), e + r, r, 0.3, 0.9] {
            for nudge in nudges {
                let big = base + nudge;
                if big <= 3.0 * k {
                    continue;
                }
                let (cyl, sph) = (cylinder(r), sphere_at(sph_centre, big));
                let old = (
                    retired_guard(decided_offset(e), r, big),
                    retired_row(e, r, big),
                );
                for (x, y) in [(&cyl, &sph), (&sph, &cyl)] {
                    n += 1;
                    let new = read_class(x, y);
                    let what = format!(
                        "e {e:e}, R−|e−r| {:e}, R−(e+r) {:e}, R−r {:e}",
                        big - (e - r).abs(),
                        big - (e + r),
                        big - r
                    );
                    if e > z && e < k {
                        in_band += 1;
                        assert_eq!(new, (Class::Tangent, false), "in the band: {what}");
                    } else {
                        assert!(
                            reads_as_retired(new, old, (e, r, big), &mut escalated),
                            "off the band: {what}: {new:?} against {old:?}"
                        );
                    }
                }
            }
        }
    }
    println!("{n} readings, {in_band} in the band, {escalated} escalated by the ruling sweep");
    assert!(
        n > 1000 && in_band > 100,
        "{n} readings, {in_band} in the band, {escalated} escalated by the ruling sweep"
    );
}

/// **The counterexample search**: random poses, any axis and origin,
/// pushed onto their coaxiality, their tangencies and the band's edge,
/// in both orders. Off the band the value writes the retired coincidence
/// row exactly where it was written and reads the retired guard's class.
#[test]
fn no_pose_off_the_band_moves_from_the_retired_formulas() {
    use test_utils::fuzz;
    let mut g = fuzz::start("pair_section::retired_formulas");
    let b = band();
    let (mut rows, mut checked, mut escalated, mut zone_exact) = (0, 0, 0, 0);
    let poses = fuzz::scaled(5_000);
    for k in 0..poses {
        let origin = Point3::new(g.unit() - 0.5, g.unit() - 0.5, g.unit() - 0.5);
        let axis = loop {
            let v = Vec3::new(g.range(-1.0, 1.0), g.range(-1.0, 1.0), g.range(-1.0, 1.0));
            let n = v.norm();
            if n > 0.2 && n < 1.0 {
                break v * (1.0 / n);
            }
        };
        let r = 0.05 + g.unit();
        let off = match k % 3 {
            0 => 0.0,
            1 => b.escalate() * 3.0 * g.unit(),
            _ => 1.5 * g.unit(),
        };
        // Two arms put one extreme of the sweep's `Δ` up to twice
        // [`SWEEP_ZONE_WIDTHS`] past the escalate edge, the other where the
        // offset puts it: the zone where the sweep may escalate, and past
        // it, where it must answer as the retired formulas do.
        let zone = b.escalate() * (1.0 + 2.0 * SWEEP_ZONE_WIDTHS * g.unit());
        let big = match k % 9 {
            0 => r,
            1 => (off - r).abs(),
            2 => off + r,
            3 => (off - r).abs() + b.zero() * 0.5,
            // `k % 3`: 4 near the axis, 5 and 8 anywhere off it.
            4 | 5 => (off - r).abs() + zone,
            8 => off + r + if g.unit() < 0.5 { zone } else { -zone },
            _ => 0.05 + 2.0 * g.unit(),
        };
        // The retired formulas read a radius decided positive; one in the
        // band escalates by its name instead
        // ([`a_radius_in_the_band_escalates_by_its_name`]).
        if big <= b.escalate() * 1.001 || (off > b.zero() * 0.999 && off < b.escalate() * 1.001) {
            continue;
        }
        let c = origin + axis * g.range(-1.0, 1.0) + square_to(axis) * off;
        let (cyl, sph) = (cylinder_about(origin, axis, r), sphere_at(c, big));
        // The retired formulas read the offset as measured, not as drawn.
        let q = c - origin;
        let e = (q - axis * q.dot(axis)).norm();
        let old = (
            retired_guard(decided_offset(e), r, big),
            retired_row(e, r, big),
        );
        let past_the_zone = matches!(k % 9, 4 | 5 | 8)
            && matches!(old.0, Class::Lone | Class::Pair)
            && !sweep_may_escalate(e, r, big);
        for (x, y) in [(&cyl, &sph), (&sph, &cyl)] {
            let new = read_class(x, y);
            zone_exact += usize::from(past_the_zone);
            assert!(
                reads_as_retired(new, old, (e, r, big), &mut escalated),
                "pose {k} (off {off:e}, r {r}, R {big}): {new:?} against {old:?}; {}",
                fuzz::replay()
            );
            rows += usize::from(new.1);
            checked += 1;
        }
    }
    println!(
        "{checked} readings, {escalated} escalated by the ruling sweep, {zone_exact} crossings \
         just past its zone read exactly"
    );
    assert!(
        rows > poses / 10 && checked > poses && zone_exact > poses / 40,
        "{rows} rows, {checked} readings, {escalated} escalated by the ruling sweep; {}",
        fuzz::replay()
    );
}

/// The wall point at azimuth `θ` of the section of [`cylinder`]`(r)` and
/// [`sphere`]`(d, big)`, on the upper (`+1`) or lower (`−1`) sheet;
/// `None` where the azimuth has none.
fn wall_point(r: f64, d: f64, big: f64, theta: f64, sheet: f64) -> Option<Point3<f64>> {
    let h2 = big * big - r * r - d * d + 2.0 * r * d * theta.cos();
    (h2 >= 0.0).then(|| Point3::new(r * theta.cos(), r * theta.sin(), 0.2 + sheet * h2.sqrt()))
}

/// Whether the cyclic sequence `ts` on a closed span of length `period`
/// runs one way round exactly once.
fn turns_once(ts: &[f64], period: f64) -> bool {
    let steps: Vec<f64> = ts
        .iter()
        .zip(ts.iter().cycle().skip(1))
        .map(|(a, b)| (b - a).rem_euclid(period))
        .collect();
    let fwd: f64 = steps.iter().sum();
    let back: f64 = steps.iter().map(|s| period - s).sum();
    (fwd - period).abs() < 1e-6 * period || (back - period).abs() < 1e-6 * period
}

/// **Two loops keep their sites and their order, down to the node**:
/// `R` past `d + r` by a wide margin and by hairs, so the loops nearly
/// meet at the far ruling. In either order every analytic site of one
/// sheet has its foot on one component, the two sheets' on two, and the
/// feet run round each loop in the azimuth's order, once. Marches: in
/// the slow set.
#[test]
fn two_loops_keep_their_sites_and_order_near_the_node() {
    let r = 0.5;
    for (d, big) in [(0.1, 0.7), (0.2, 0.71), (0.2, 0.701)] {
        let (cyl, sph) = (cylinder(r), sphere(d, big));
        for (x, y) in [(&cyl, &sph), (&sph, &cyl)] {
            let s = built(x, y);
            let c = s
                .carry(Some(SsiLane::marched()), band())
                .unwrap_or_else(|e| panic!("d {d}, R {big}: {e:?}"));
            assert_eq!(c.components().len(), 2, "d {d}, R {big}");
            let mut seen = Vec::new();
            for sheet in [1.0, -1.0] {
                let mut ts = Vec::new();
                let mut want = None;
                for i in 0..97 {
                    // Densest near the far ruling, θ = π.
                    let u = f64::from(i) / 97.0;
                    let theta = std::f64::consts::PI * (1.0 + (2.0 * u - 1.0).powi(3));
                    let p = wall_point(r, d, big, theta, sheet).unwrap();
                    let at = format!("d {d}, R {big}, θ {theta}");
                    let f = on_arc(c.site(p, band()).unwrap_or_else(|e| panic!("{at}: {e:?}")));
                    assert_eq!(*want.get_or_insert(f.component), f.component, "{at}");
                    ts.push(f.t);
                }
                let want = want.expect("a site on the sheet");
                assert!(
                    !seen.contains(&want),
                    "d {d}, R {big}: each sheet its own loop"
                );
                seen.push(want);
                let (lo, hi) = c.components()[want].span();
                assert!(turns_once(&ts, hi - lo), "d {d}, R {big}, sheet {sheet}");
            }
        }
    }
}

/// **One loop keeps its order, down to the node**: the centre on the
/// wall, and `R` short of `d + r` by hairs, so the loop's two lobes pass
/// close at the far side. In either order every site's foot lies on the
/// one component and the feet run round it once in the loop's own order.
/// Marches: in the slow set.
#[test]
fn one_loop_keeps_its_order_near_the_node() {
    let r = 0.5;
    for (d, big) in [(0.5, 0.3), (0.2, 0.69), (0.2, 0.699)] {
        let (cyl, sph) = (cylinder(r), sphere(d, big));
        let t0 = ((r * r + d * d - big * big) / (2.0 * r * d)).acos();
        for (x, y) in [(&cyl, &sph), (&sph, &cyl)] {
            let c = built(x, y)
                .carry(Some(SsiLane::marched()), band())
                .unwrap_or_else(|e| panic!("d {d}, R {big}: {e:?}"));
            assert_eq!(c.components().len(), 1, "d {d}, R {big}");
            let mut ts = Vec::new();
            for i in 0..200 {
                let tau = 4.0 * t0 * (f64::from(i) + 0.5) / 200.0;
                let (theta, sheet) = if tau < 2.0 * t0 {
                    (tau - t0, 1.0)
                } else {
                    (3.0 * t0 - tau, -1.0)
                };
                let Some(p) = wall_point(r, d, big, theta, sheet) else {
                    continue;
                };
                let f = on_arc(
                    c.site(p, band())
                        .unwrap_or_else(|e| panic!("d {d}, R {big}, τ {tau}: {e:?}")),
                );
                assert_eq!(f.component, 0);
                ts.push(f.t);
            }
            let (lo, hi) = c.components()[0].span();
            assert!(turns_once(&ts, hi - lo), "d {d}, R {big}");
        }
    }
}

/// **Near the node, no site reads on the other sheet's loop**: the two
/// loops of the sphere at `d 0.2` whose radius `R` runs across
/// `0.7003–0.705`, past `d + r` by hairs, in either order. Every site
/// whose foot is read lies on its own sheet's component, and the two
/// sheets' components differ; every pose carries, and a foot may
/// refuse, but most sites read. Marches: in the slow set.
#[test]
fn near_the_node_no_site_reads_on_the_other_sheets_loop() {
    let (r, d) = (0.5, 0.2);
    let (mut read, mut refused) = (0usize, 0usize);
    for k in 0..8 {
        let big = 0.7003 + (0.705 - 0.7003) * f64::from(k) / 7.0;
        let (cyl, sph) = (cylinder(r), sphere(d, big));
        for (x, y) in [(&cyl, &sph), (&sph, &cyl)] {
            let c = built(x, y)
                .carry(Some(SsiLane::marched()), band())
                .unwrap_or_else(|e| panic!("R {big}: the pose carries, got {e:?}"));
            let mut owner: [Option<usize>; 2] = [None, None];
            for (s, sheet) in [1.0, -1.0].into_iter().enumerate() {
                for i in 0..97 {
                    let u = f64::from(i) / 97.0;
                    let theta = std::f64::consts::PI * (1.0 + (2.0 * u - 1.0).powi(3));
                    let Some(p) = wall_point(r, d, big, theta, sheet) else {
                        continue;
                    };
                    let Ok(geom_brep::SiteReading::OnArc(f)) = c.site(p, band()) else {
                        refused += 1;
                        continue;
                    };
                    read += 1;
                    let at = format!("R {big}, sheet {sheet}, θ {theta}");
                    assert_eq!(
                        *owner[s].get_or_insert(f.component),
                        f.component,
                        "{at}: a site on its sheet's own loop"
                    );
                }
            }
            if let [Some(a), Some(b)] = owner {
                assert_ne!(a, b, "R {big}: each sheet its own loop");
            }
        }
    }
    eprintln!("near the node: {read} sites read, {refused} refusals");
    // The row is a reading, not a run of refusals: 2716 of its 3104
    // sites read at every ε when it landed.
    assert!(read >= 2500, "{read} sites read, {refused} refusals");
}

/// **A closed form is seated by its span**: each of the coaxial pose's
/// circles, seated at any angle, is its own carrier over that angle to
/// a turn on, with no lane asked for and no certificate. Its seat point
/// is the circle's point at that angle, so a chord cut from it starts
/// there.
#[test]
fn a_closed_form_is_seated_by_its_span() {
    let (cyl, sph) = (cylinder(1.0), sphere(0.0, 2.0));
    let section = built(&cyl, &sph);
    let carried = section
        .carry(None::<geom_core::NoLane>, band())
        .expect("closed forms carry");
    for c in carried.components() {
        let (lo, hi) = c.span();
        assert!(c.closed() && c.certificate().is_none(), "a closed form");
        for at in [lo, lo + 1.0, lo + 3.0, lo - 2.5, hi + 0.5] {
            let seated = section
                .seat(c, at)
                .unwrap_or_else(|e| panic!("seat {at}: {e:?}"));
            assert_eq!(seated.span(), (at, at + (hi - lo)), "seated at {at}");
            assert!(
                seated
                    .carrier()
                    .eval(at)
                    .equals_exactly(c.carrier().eval(at)),
                "seat {at}: the carrier is as it was"
            );
        }
    }
}

/// The foot of a site off every node: these sections list none.
fn on_arc(reading: geom_brep::SiteReading<f64>) -> geom_brep::SiteFoot<f64> {
    match reading {
        geom_brep::SiteReading::OnArc(foot) => foot,
        geom_brep::SiteReading::AtNode(n) => panic!("a site at node {n} of a section with none"),
        geom_brep::SiteReading::AtJoint(j) => panic!("a site at {j:?} of a section with none"),
    }
}

// ---------------------------------------------------------------------
// A plane tilted against a torus.
// ---------------------------------------------------------------------

/// The plane at height `h` over the origin along the unit normal turned
/// from `z` toward `x` by the sine `s`.
fn tilted_plane(s: f64, h: f64) -> Surface<f64> {
    let n = Vec3::new(s, 0.0, (1.0 - s * s).sqrt());
    Surface::Plane {
        frame: geom::Frame::new(Point3::origin() + n * h, n, Vec3::new(0.0, 1.0, 0.0)),
    }
}

/// The ring torus `(2, 0.5)` about `z` through the origin.
fn ring() -> Surface<f64> {
    Surface::Torus {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        ring: geom::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()),
    }
}

/// **A tilted plane counts its loops on the torus by its tube rows**,
/// both orders: `s` the normal's tilt off the axis and `h` its height
/// over the centre, the tube circles of the meridian plane through the
/// normal stand `h ∓ 2s` from it. Cutting both (`2s < 0.5`), two loops
/// round the axis; passing between them, two round the tube; cutting
/// one, one null loop, whose witness lies on both surfaces; neither, and
/// not between, none; touching one (`h = 2s + 0.5`), a tangency.
#[test]
fn a_tilted_plane_counts_its_loops_on_the_torus() {
    use geom_brep::Components;
    let torus = ring();
    for (what, s, h, loops, winds) in [
        ("round the axis", 0.1, 0.0, 2, true),
        ("round the tube", 0.5, 0.0, 2, true),
        ("one null loop", 0.5, 0.9, 1, false),
        ("one null loop on the far tube circle", 0.5, -0.9, 1, false),
        ("missing it", 0.5, 2.0, 0, false),
    ] {
        let plane = tilted_plane(s, h);
        for (a, b, torus_first) in [(&plane, &torus, false), (&torus, &plane, true)] {
            let section = built(a, b);
            assert!(section.decided().is_empty(), "{what}: transverse");
            let Components::Counted(listed) = section.components() else {
                panic!("{what}: counted, got {:?}", section.components());
            };
            assert_eq!(listed.len(), loops, "{what}: the count");
            for c in listed {
                assert!(
                    matches!(c.carrier, ClassCarrier::General),
                    "{what}: the general rung's"
                );
                let on_torus = c.winds[usize::from(!torus_first)];
                assert_eq!(on_torus, winds, "{what}: winds about the torus");
                assert!(
                    !c.winds[usize::from(torus_first)],
                    "{what}: a plane has no channel"
                );
                if let Some(w) = c.witness {
                    on_both(w, a, b, what);
                }
            }
            if loops == 1 {
                assert!(
                    listed[0].witness.is_some(),
                    "{what}: the null loop's witness"
                );
            }
        }
    }
    let section = built(&tilted_plane(0.5, 1.5), &torus);
    assert!(
        matches!(
            section.decided(),
            [geom_brep::ZeroVerdict {
                decision: geom_brep::SectionDecision::Tangency(read),
                ..
            }] if *read == geom_brep::PlaneTorusRead::NearTube.erased()),
        "touching the near tube circle: {:?}",
        section.decided()
    );
}

/// **A tilted plane's loops carry through the march**, matched to the
/// count: two closed loops round the axis (`2s < 0.5`), two round the
/// tube, one null loop on the near tube circle and one on the far, each
/// a certified periodic spline; and a plane square to the axis is the
/// closed form's, its two circles carried whole with no march.
#[test]
fn a_tilted_plane_carries_its_loops_through_the_march() {
    let torus = ring();
    for (s, h, loops) in [(0.1, 0.0, 2), (0.5, 0.0, 2), (0.5, 0.9, 1), (0.5, -0.9, 1)] {
        let carried = built(&tilted_plane(s, h), &torus)
            .carry(Some(SsiLane::marched()), band())
            .unwrap_or_else(|e| panic!("s {s}, h {h}: carries, got {e:?}"));
        assert_eq!(carried.components().len(), loops, "s {s}, h {h}: the count");
        for c in carried.components() {
            assert!(
                c.closed()
                    && c.certificate().is_some()
                    && matches!(**c.carrier(), Curve3::Periodic(_)),
                "s {s}, h {h}: a closed certified loop"
            );
        }
    }
    let square = built(&tilted_plane(0.0, 0.2), &torus)
        .carry(None::<geom_core::NoLane>, band())
        .unwrap_or_else(|e| panic!("square to the axis: carries with no lane, got {e:?}"));
    assert!(
        square.components().len() == 2
            && square.components().iter().all(|c| c.closed()
                && c.certificate().is_none()
                && matches!(**c.carrier(), Curve3::Circle(_))),
        "square to the axis, the closed form's two circles"
    );
}

/// **A tangent plane's component is a point at an extreme and a loop at a
/// saddle.** Against the ring torus `(2, 0.5)` a plane tilted by the sine
/// `0.5` has critical heights `±(sR + r) = ±1.5`, the maximum and the
/// minimum, where it touches the tube's outer half at an elliptic point,
/// and `±(sR − r) = ±0.5`, the two saddles on its inner half, where the
/// section is a node. At an extreme the one component is a point whose
/// witness lies on both surfaces; at a saddle it is a loop with no
/// witness, classification only.
#[test]
fn a_tangent_plane_lists_a_point_at_an_extreme_and_a_loop_at_a_saddle() {
    use geom_brep::Components;
    let torus = ring();
    for (what, h, point) in [
        ("the maximum", 1.5, true),
        ("the minimum", -1.5, true),
        ("the upper saddle", 0.5, false),
        ("the lower saddle", -0.5, false),
    ] {
        let plane = tilted_plane(0.5, h);
        let section = built(&plane, &torus);
        assert!(
            matches!(
                section.decided(),
                [geom_brep::ZeroVerdict {
                    decision: geom_brep::SectionDecision::Tangency(_),
                    ..
                }]
            ),
            "{what}: a tangency, {:?}",
            section.decided()
        );
        let Components::Counted(listed) = section.components() else {
            panic!("{what}: counted");
        };
        let [c] = &listed[..] else {
            panic!("{what}: one tangent component, got {}", listed.len());
        };
        if point {
            assert_eq!(c.shape, ComponentShape::Point, "{what}: a point");
            let w = c.witness.unwrap_or_else(|| panic!("{what}: its witness"));
            on_both(w, &plane, &torus, what);
        } else {
            assert_eq!(c.shape, ComponentShape::Loop, "{what}: a loop");
            assert!(c.witness.is_none(), "{what}: no point stands for a node");
        }
    }
}

/// **The count is the Morse count, at every pose near every critical
/// height** (the review's probe, as a row). The ring torus `(2, 0.5)` in
/// a turned frame off the origin; the plane tilted from its axis by the
/// sine `s`, at height `h` over its centre. The height `n·x` on the torus
/// has four critical values `±sR ± r`; between the sorted values the
/// level set has 1, 2 and 1 components, and none outside. At every `s`
/// and every `h` (0, 0.01, −0.3, and each critical value offset by
/// `±1e-2`, `±1e-4`, `±1e-6`), in both orders, the value either counts
/// exactly that many loops, or decides a tangency, or refuses in band;
/// it never miscounts. A height nearer a critical value than the band's
/// reach (its escalation, `K·ε`) cannot be read transverse; every pose
/// past that reach counts its loops, neither refusing nor deciding a
/// tangency, and the reach stays under the offset `1e-4`, so at least the
/// 418 poses at the plain heights and the offsets `±1e-2`, `±1e-4` are
/// held to it. A transverse pose carries (in one order, the offsets
/// `±1e-2` and the three plain heights) to exactly the counted loops, or
/// refuses typed; it never desyncs.
#[test]
fn the_count_is_the_morse_count_at_every_pose_near_every_critical_height() {
    use geom_brep::Components;
    let axis = Vec3::new(0.2, 0.9, -0.4).normalize();
    let u = axis.cross(Vec3::new(1.0, 0.0, 0.0)).normalize();
    let center = Point3::new(0.3, -0.7, 1.1);
    let torus = Surface::Torus {
        frame: geom::Frame::new(center, axis, u),
        ring: geom::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()),
    };
    let (big, r) = (2.0_f64, 0.5_f64);
    let reach = band().escalate();
    assert!(
        reach < 1e-4,
        "the band's reach {reach:e} covers the offset 1e-4, so the row would hold only its \
         plain heights and the offsets ±1e-2 past it"
    );
    let (mut past, mut missed) = (0, Vec::new());
    for s in [
        0.05, 0.2, 0.24, 0.249, 0.251, 0.26, 0.3, 0.5, 0.7, 0.9, 0.99,
    ] {
        let n = u * s + axis * (1.0 - s * s).sqrt();
        let side = n.cross(axis).normalize();
        let mut crit = [s * big + r, s * big - r, -s * big + r, -s * big - r];
        crit.sort_by(f64::total_cmp);
        let morse = |h: f64| match crit.iter().filter(|&&c| c < h).count() {
            1 | 3 => 1,
            2 => 2,
            _ => 0,
        };
        let mut heights: Vec<(f64, bool)> = vec![(0.0, true), (0.01, true), (-0.3, true)];
        for c in crit {
            for d in [1e-2, 1e-4, 1e-6] {
                heights.push((c + d, d == 1e-2));
                heights.push((c - d, d == 1e-2));
            }
        }
        for (h, carry) in heights {
            let plane = Surface::Plane {
                frame: geom::Frame::new(center + n * h, n, side),
            };
            let what = format!("s {s}, h {h}");
            let past_reach = crit.iter().all(|c| (h - c).abs() >= reach);
            for (k, (a, b)) in [(&plane, &torus), (&torus, &plane)].into_iter().enumerate() {
                let section =
                    match geom_brep::pair_section(a, b, None, None::<geom_core::NoLane>, band()) {
                        Ok(SectionRead::Built(section)) => section,
                        Ok(SectionRead::Elsewhere(_)) => {
                            panic!("{what}: a tilted plane is the value's")
                        }
                        Err(SectionError::Escalated(_)) => {
                            if past_reach {
                                missed.push(format!("{what} (order {k}): escalated"));
                            }
                            continue;
                        }
                        Err(e) => panic!("{what}: {e:?}"),
                    };
                if !section.decided().is_empty() {
                    if past_reach {
                        missed.push(format!(
                            "{what} (order {k}): decided {:?}",
                            section.decided()
                        ));
                    }
                    continue;
                }
                let Components::Counted(listed) = section.components() else {
                    panic!("{what}: counted");
                };
                assert_eq!(listed.len(), morse(h), "{what}: the Morse count");
                past += usize::from(past_reach);
                if carry && k == 0 && !listed.is_empty() {
                    match section.carry(Some(SsiLane::marched()), band()) {
                        Ok(carried) => assert_eq!(
                            carried.components().len(),
                            morse(h),
                            "{what}: the carried loops"
                        ),
                        Err(CarryError::Desync(why)) => panic!("{what}: the carry desyncs: {why}"),
                        Err(CarryError::Refused(_) | CarryError::Escalated(_)) => {}
                    }
                }
            }
        }
    }
    assert!(
        missed.is_empty(),
        "{} poses past the band's reach {reach:e} did not count transverse ({past} did): {missed:#?}",
        missed.len()
    );
}

/// **A torus at a placement that is no finite number escalates against
/// every kind**, loud and typed, never a section: its ring is sizes, so
/// only its placement can be poison, and the torus's ball is then
/// poison (`Ring::ball` on `ExtentBall::of_covered`), which a reading
/// levered at it escalates. A NaN centre and an infinite one, against a
/// plane, a sphere, a cylinder, a cone and a torus, in both orders.
#[test]
fn a_torus_at_a_placement_that_is_no_number_escalates_against_every_kind() {
    use geom::{Frame, Radius, RingTorus, Surface};
    use geom_core::{Point3, Tol, Vec3};
    let tol = Tol::witness();
    let at = |p: Point3<f64>| Frame::new(p, Vec3::unit_z(), Vec3::unit_x());
    let o = Point3::new(0.1, -0.2, 0.3);
    let others = [
        Surface::Plane { frame: at(o) },
        Surface::Sphere {
            frame: at(o),
            radius: Radius::fixture(1.0, tol),
        },
        Surface::Cylinder {
            frame: at(o),
            radius: Radius::fixture(1.0, tol),
        },
        Surface::Cone(geom::Cone::at_apex(
            at(o),
            geom::ConeSlope::fixture_half_angle(0.5),
        )),
        Surface::Torus {
            frame: at(o),
            ring: RingTorus::fixture(2.0, 0.5, tol),
        },
    ];
    let band = geom_core::Band::linear(tol).expect("the run's band");
    for poison in [f64::NAN, f64::INFINITY] {
        let torus = Surface::Torus {
            frame: at(Point3::new(poison, 0.0, 0.0)),
            ring: RingTorus::fixture(2.0, 0.5, tol),
        };
        for other in &others {
            for (a, b) in [(&torus, other), (other, &torus)] {
                let read = geom_brep::pair_section(a, b, None, None::<geom_core::NoLane>, band)
                    .map(|_| "a section");
                assert!(
                    matches!(
                        read,
                        Err(geom_brep::SectionError::Escalated(diag)) if diag.margin.is_invalid()
                    ),
                    "a torus at {poison} against a {:?}: {read:?}",
                    other.kind()
                );
            }
        }
    }
}

/// **A coaxial tangency's margin is proved only where its coaxiality is**
/// (`geom_brep::coaxial_tangent`): the circle stands on two Zeros, the
/// pose's coaxiality and its wall row, and its margin joins both. At the
/// symbolic scalar a cylinder and a sphere of one radius, exactly
/// coaxial, read a proved margin; with the cylinder's axis moved a tenth
/// of the zero band off, the coaxiality is decided Zero by its value
/// alone while the radii still meet exactly, and the margin is not
/// proved. The torus arms' tube and wall rows are read across the
/// coaxiality's offset and a rounding charge, so they are never proved
/// and their joint is not read by its proof; the sphere × torus arm's is
/// read by its value
/// (`a_coaxial_tangency_on_a_torus_reads_its_coaxialitys_margin`).
#[test]
fn a_coaxial_tangencys_margin_is_proved_only_where_its_coaxiality_is() {
    use geom_core::sym::with_session;
    use geom_core::{Real, Sym, SymBudget};
    type S = Sym<f64>;
    let frame = |x: f64| geom::Frame::new(Point3::new(x, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x());
    let budget = SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    for (x, proved) in [(0.0, true), (0.1 * band().zero(), false)] {
        let (margin, _) = with_session(budget, || {
            let cylinder = Surface::Cylinder {
                frame: frame(x),
                radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
            }
            .fixture_at(geom_core::lift::Embed);
            let sphere = Surface::Sphere {
                frame: frame(0.0),
                radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
            }
            .fixture_at(geom_core::lift::Embed);
            geom_brep::coaxial_tangent(
                &cylinder,
                &sphere,
                geom_core::test_support::fixture_lever(S::from_f64(10.0)),
                band(),
            )
            .expect("the pose reads")
            .along()
            .expect("a tangent circle")
            .margin
        });
        assert_eq!(
            margin.marked_proven(),
            proved,
            "the axis {x:e} off: the margin is proved where both Zeros are, {margin:?}"
        );
    }
}

/// **A coaxial tangency on a torus reads its coaxiality's margin**
/// (`geom_brep::coaxial_tangent`): the margin joins the coaxiality's Zero
/// and the tube or wall row's, and keeps the coaxiality's reading (the
/// receiver's, [`geom_core::MarginDiag::jointly`]). A ball resting on
/// the torus `R = 2, r = 0.5`, exactly coaxial and with its centre moved
/// a tenth and three tenths of the zero band off the axis, reads the
/// offset itself, where its tube row reads it plus a rounding charge
/// (`1.24e-14` exactly coaxial). A rod round the torus reads the offset
/// too, but there the wall row reads the same, so its arm's join is not
/// told apart by the value
/// (`a_coaxial_tangencys_margin_is_proved_only_where_its_coaxiality_is`
/// reads the cylinder × sphere arm's by its proof). A second ring, a cone
/// about the torus's axis, and a ball in a cone read it alike.
#[test]
fn a_coaxial_tangency_on_a_torus_reads_its_coaxialitys_margin() {
    let frame =
        |x: f64, z: f64| geom::Frame::new(Point3::new(x, 0.0, z), Vec3::unit_z(), Vec3::unit_x());
    let torus = Surface::Torus {
        frame: frame(0.0, 0.0),
        ring: geom::RingTorus::fixture(2.0, 0.5, Tol::witness()),
    };
    for x in [0.0, 0.1 * band().zero(), 0.3 * band().zero()] {
        let ball = Surface::Sphere {
            frame: frame(x, 1.5),
            radius: geom::Radius::fixture(2.0, geom_core::Tol::witness()),
        };
        let rod = Surface::Cylinder {
            frame: frame(x, 0.0),
            radius: geom::Radius::fixture(1.5, geom_core::Tol::witness()),
        };
        let ring = Surface::Torus {
            frame: frame(x, 0.6),
            ring: geom::RingTorus::fixture(2.8, 0.5, Tol::witness()),
        };
        // Its wall passes a tube's radius from the tube's centre, 45° up.
        let cone = Surface::Cone(geom::Cone::at_apex(
            frame(x, 0.5 * std::f64::consts::SQRT_2 - 2.0),
            geom::ConeSlope::fixture_half_angle(std::f64::consts::FRAC_PI_4),
        ));
        let in_cone = Surface::Sphere {
            frame: frame(x, 0.5 * std::f64::consts::SQRT_2 - 1.0),
            radius: geom::Radius::fixture(0.5 * std::f64::consts::SQRT_2, Tol::witness()),
        };
        let cone_on_axis = Surface::Cone(geom::Cone::at_apex(
            frame(0.0, 0.5 * std::f64::consts::SQRT_2 - 2.0),
            geom::ConeSlope::fixture_half_angle(std::f64::consts::FRAC_PI_4),
        ));
        for (name, other, torus) in [
            ("a ball on it", &ball, &torus),
            ("a rod round it", &rod, &torus),
            ("a ring on it", &ring, &torus),
            ("a cone through it", &cone, &torus),
            ("a ball in a cone", &in_cone, &cone_on_axis),
        ] {
            let margin = geom_brep::coaxial_tangent(
                other,
                torus,
                geom_core::test_support::fixture_lever(10.0),
                band(),
            )
            .expect("the pose reads")
            .along()
            .expect("a tangent circle")
            .margin;
            assert_eq!(
                format!("{margin:?}"),
                format!("{:?}", geom_core::MarginDiag::value(x)),
                "{name}, the axis {x:e} off: the coaxiality's reading"
            );
        }
    }
}
