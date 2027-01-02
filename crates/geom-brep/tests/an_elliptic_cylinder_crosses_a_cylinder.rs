//! **An elliptic cylinder crossing a cylinder, round or elliptic, on the
//! section value** (`geom_brep::pair_section`): the pose read by the walls'
//! half-widths along the common perpendicular, the loops counted by the
//! narrower wall's rulings, and each carried by the march.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Surface;
use geom_brep::{
    CarriedSection, CcStance, ClassCarrier, ComponentEnds, ComponentShape, ExtentBall, PairPose,
    PairSection, SectionError, SectionRead, SsiLane,
};
use geom_core::{Band, Point3, Tol, Vec3};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// The elliptic wall of semi-axes `a` along `long` and `b` across it.
fn oval(origin: Point3<f64>, axis: Vec3<f64>, long: Vec3<f64>, [a, b]: [f64; 2]) -> Surface<f64> {
    Surface::EllipticCylinder {
        frame: geom::Frame::new(origin, axis, long),
        section: geom::SectionAxes::fixture(a, b, Tol::witness()),
    }
}

fn rod(origin: Point3<f64>, axis: Vec3<f64>, r: f64) -> Surface<f64> {
    let axis = axis.normalize();
    Surface::Cylinder {
        frame: geom::Frame::new(origin, axis, axis.orthonormal_basis().0),
        radius: geom::Radius::fixture(r, Tol::witness()),
    }
}

/// A post of semi-axes 0.5 and 0.3, leaning.
fn post() -> Surface<f64> {
    oval(
        Point3::new(0.05, -0.02, 0.1),
        Vec3::new(0.3, 0.1, 1.0),
        Vec3::new(1.0, 0.4, 0.0),
        [0.5, 0.3],
    )
}

fn read(
    a: &Surface<f64>,
    b: &Surface<f64>,
    region: ExtentBall<f64>,
) -> Result<PairSection<f64>, SectionError> {
    match geom_brep::pair_section(a, b, Some(region), None::<geom_core::NoLane>, band())? {
        SectionRead::Built(section) => Ok(section),
        SectionRead::Elsewhere(door) => panic!("read elsewhere: {door:?}"),
    }
}

fn whole() -> ExtentBall<f64> {
    ExtentBall::fixture(Point3::origin(), 4.0)
}

fn carried(section: &PairSection<f64>, what: &str) -> CarriedSection<f64> {
    section
        .carry(Some(SsiLane::marched()), band())
        .unwrap_or_else(|e| panic!("{what}: carries: {e:?}"))
}

/// `p` is within `pad` of both walls.
fn near_both(p: Point3<f64>, pad: f64, walls: [&Surface<f64>; 2], what: &str) {
    for s in walls {
        let r = geom_brep::implicit_residual(s, p);
        assert!(r.abs() <= pad, "{what}: {p:?} is {r:e} off {s:?}");
    }
}

/// The walls of [`crossings_count_and_carry`], each with the loops it
/// makes with [`post`] and whether they wind about it and about the post.
fn partners() -> [(&'static str, Surface<f64>, usize, [bool; 2]); 5] {
    let long = Vec3::new(0.2, 1.0, 0.1);
    [
        (
            "a drill through the post",
            rod(Point3::new(0.0, 0.0, 0.1), long, 0.1),
            2,
            [true, false],
        ),
        (
            "a drill breaking out of its flank",
            rod(Point3::new(0.42, 0.0, 0.1), Vec3::unit_y(), 0.15),
            1,
            [false, false],
        ),
        (
            "a pipe the post passes through",
            rod(Point3::new(0.0, 0.1, 0.0), Vec3::new(1.0, 0.1, 0.2), 0.9),
            2,
            [false, true],
        ),
        (
            "an elliptic drill",
            oval(
                Point3::new(0.0, 0.0, 0.1),
                long,
                Vec3::new(0.3, 0.0, 1.0),
                [0.2, 0.08],
            ),
            2,
            [true, false],
        ),
        (
            "an elliptic drill breaking out",
            oval(
                Point3::new(0.0, 0.33, 0.0),
                Vec3::unit_x(),
                Vec3::new(0.0, 1.0, 0.7),
                [0.2, 0.1],
            ),
            1,
            [false, false],
        ),
    ]
}

/// **An elliptic wall's crossings are counted by the half-widths**, in
/// either order: a wall through the other in two loops that wind about it,
/// one that breaks out in one loop that winds about neither, each witnessed
/// on both walls.
///
/// Mutants, each red here: the partner's lean `p′` dropped from the roots,
/// the ruled wall's `p` dropped from its offset, and the half-width read as
/// the greater semi-axis.
#[test]
fn crossings_are_counted() {
    let post = post();
    for (what, wall, loops, winds) in partners() {
        for (x, y, winds) in [(&wall, &post, winds), (&post, &wall, [winds[1], winds[0]])] {
            let section = read(x, y, whole()).unwrap();
            assert!(section.tangency().is_none(), "{what}: transverse");
            let listed = section.counted().expect("counted");
            assert_eq!(listed.len(), loops, "{what}");
            for c in listed {
                assert_eq!(c.shape, ComponentShape::Loop, "{what}");
                assert_eq!(c.winds, winds, "{what}: winding");
                assert!(matches!(c.carrier, ClassCarrier::General), "{what}");
                near_both(c.witness.expect("a witness"), 1e-12, [x, y], what);
            }
        }
    }
}

/// **A region is placed against the pair's own ball, which holds a flat
/// wall's ends**: a wall eight times as wide as thick with a rod along its
/// width, whose two loops stand a width off the axis. A region about the axis
/// that reaches neither lists nothing, one about an end lists that end's loop,
/// and one round both lists the two.
///
/// Mutant, red: the ball sized by the lesser semi-axis, which the first
/// region holds whole and the second is clear of.
#[test]
fn a_region_is_placed_against_a_flat_walls_whole_width() {
    let flat = oval(
        Point3::origin(),
        Vec3::unit_z(),
        Vec3::unit_x(),
        [1.0, 0.125],
    );
    let rod = rod(Point3::origin(), Vec3::new(1.0, 0.0, 0.1), 0.05);
    for (what, centre, radius, loops) in [
        ("about the axis", 0.0, 0.5, 0),
        ("about an end", 1.0, 0.5, 1),
        ("round both", 0.0, 4.0, 2),
    ] {
        let region = ExtentBall::fixture(Point3::new(centre, 0.0, 0.0), radius);
        for (x, y) in [(&flat, &rod), (&rod, &flat)] {
            let section = read(x, y, region).unwrap();
            let listed = section.counted().expect("counted");
            assert_eq!(listed.len(), loops, "{what}");
            for c in listed {
                assert_eq!(c.shape, ComponentShape::Loop, "{what}");
                let at = c.witness.expect("a witness");
                assert!((at - region.center()).norm() < radius, "{what}: {at:?}");
                near_both(at, 1e-12, [x, y], what);
            }
        }
    }
}

/// **They are carried through the march**: a closed branch a loop, its
/// limbs and its tube proved against the elliptic wall as against the round
/// one, every carried point on both walls to its pad; and the ruling angle's
/// coverage, which the march asserts, holds the same count. The drills of
/// either section, and the round one that breaks out.
#[test]
fn crossings_carry() {
    let post = post();
    let [drill, flank, _, oval, _] = partners();
    for (what, wall, loops, _) in [drill, flank, oval] {
        let section = read(&wall, &post, whole()).unwrap();
        let carried = carried(&section, what);
        assert_eq!(carried.components().len(), loops, "{what}: carried");
        for c in carried.components() {
            assert!(c.closed(), "{what}");
            let (from, to) = c.span();
            for k in 0..64 {
                let t = from + (to - from) * f64::from(k) / 64.0;
                near_both(c.carrier().eval(t), c.pad, [&wall, &post], what);
            }
        }
    }
}

/// **The half-widths are how far each wall reaches along the common
/// perpendicular**, against the walls' own points sampled round their
/// sections: the greatest offset from the axis there, to the sampling's
/// second order.
///
/// Mutant: the two semi-axes exchanged.
#[test]
fn a_strip_is_the_walls_reach_along_the_common_perpendicular() {
    let post = post();
    for (what, wall, ..) in partners() {
        let section = read(&wall, &post, whole()).unwrap();
        let PairPose::CylinderCylinder(pose) = section.pose() else {
            panic!("{what}: two cylinders")
        };
        let CcStance::Crossing { normal, strips, .. } = pose.stance() else {
            panic!("{what}: crossing")
        };
        for (s, strip) in [&wall, &post].into_iter().zip(strips) {
            let origin = s.frame().unwrap().origin();
            let most = (0..4096)
                .map(|k| {
                    let u = core::f64::consts::TAU * f64::from(k) / 4096.0;
                    (s.eval(u, 0.0) - origin).dot(normal)
                })
                .fold(0.0, f64::max);
            assert!(
                most <= strip.half() * (1.0 + 1e-12) && strip.half() - most < 1e-6,
                "{what}: {most} against {}",
                strip.half()
            );
        }
    }
}

/// **A region that cuts the loops lists the arcs it leaves**, each end on
/// its sphere and on both walls, and the march's branches end there.
#[test]
fn a_region_cuts_an_elliptic_walls_loops() {
    let (post, region) = (
        post(),
        ExtentBall::fixture(Point3::new(0.16, 0.3, 0.1), 0.1),
    );
    let (what, wall, ..) = partners()[0].clone();
    let section = read(&wall, &post, region).unwrap();
    let arcs = section.counted().expect("counted");
    assert!(!arcs.is_empty(), "the region cuts a loop");
    for c in arcs {
        let ends = c.cut_ends.expect("cut ends");
        for p in ends {
            near_both(p, 1e-12, [&wall, &post], what);
            let off = (p - region.center()).norm() - region.radius();
            assert!(off.abs() <= 10.0 * band().zero(), "{off:e} off the sphere");
        }
    }
    let carried = carried(&section, what);
    assert_eq!(carried.components().len(), arcs.len());
    for c in carried.components() {
        assert_eq!(
            c.shape,
            ComponentShape::Open {
                ends: ComponentEnds::cut()
            }
        );
    }
}

/// The rod of radius `r` along `axis` whose nearest approach to
/// [`post`]'s axis is `gap` along their common perpendicular, about 0.2
/// up the post, and the post's half-width that way.
fn at_gap(axis: Vec3<f64>, r: f64, gap: impl Fn(f64) -> f64) -> (Surface<f64>, f64) {
    let post = post();
    let Surface::EllipticCylinder { frame, section } = post else {
        panic!("elliptic")
    };
    let n = frame.axis().cross(axis).normalize();
    let half =
        (section.semi_u() * n.dot(frame.u_ref())).hypot(section.semi_v() * n.dot(frame.v_ref()));
    let foot = frame.origin() + frame.axis() * 0.2;
    (rod(foot + n * gap(half), axis, r), half)
}

/// **Walls that only touch are told so, and where**: a rod whose strip
/// meets the post's edge to edge from outside is a touch at one point of
/// both walls, and one whose strip shares an edge with the wider post's
/// from inside is a pinch, its node on both walls. Neither point is on the
/// common perpendicular. Past the touch the walls are clear.
///
/// Mutant: the touch left on the common perpendicular.
#[test]
fn walls_that_touch_name_the_point() {
    let post = post();
    let axis = Vec3::new(0.3, 1.0, 0.2);
    let r = 0.1;
    let (rod, _) = at_gap(axis, r, |half| half + r);
    let section = read(&rod, &post, whole()).unwrap();
    assert!(section.tangency().is_some());
    let [touch] = section.counted().unwrap() else {
        panic!("one touch")
    };
    assert_eq!(touch.shape, ComponentShape::Point);
    near_both(touch.witness.unwrap(), 1e-12, [&rod, &post], "the touch");

    for side in [1.0, -1.0] {
        let (rod, _) = at_gap(axis, r, |half| side * (half - r));
        for (x, y) in [(&rod, &post), (&post, &rod)] {
            let section = read(x, y, whole()).unwrap();
            let PairPose::CylinderCylinder(pose) = section.pose() else {
                panic!("two cylinders")
            };
            assert!(pose.pinched());
            let [node] = pose.nodes()[..] else {
                panic!("one node")
            };
            near_both(node, 1e-12, [x, y], "the pinch");
        }
    }

    let (rod, _) = at_gap(axis, r, |half| half + 1.01 * r);
    let section = read(&rod, &post, whole()).unwrap();
    assert!(section.tangency().is_none() && section.counted().unwrap().is_empty());
}

/// **The pose with no reading refuses by name**: axes that meet with the walls
/// as wide as each other across them.
#[test]
fn the_pose_with_no_reading_refuses() {
    let axis = Vec3::new(0.3, 1.0, 0.2);
    let (_, half) = at_gap(axis, 0.1, |_| 0.0);
    let (level, _) = at_gap(axis, half, |_| 0.0);
    let got = read(&level, &post(), whole());
    assert!(
        matches!(got, Err(SectionError::RoutesToGeneralRung { .. })),
        "{got:?}"
    );
}

/// **A rod nearly as wide as the post, its axis nearly meeting the post's, is
/// told by the band**, at any ε: where the widths and the axes both agree to it
/// the pose has no section, where either is in the band's gap the margin
/// escalates, and once one is past the gap the loops are counted, two where the
/// widths differ by more than the axes miss and one where by less. As much as
/// each other, a pinch.
#[test]
fn a_rod_nearly_as_wide_as_the_post_is_told_by_the_band() {
    let post = post();
    let axis = Vec3::new(0.3, 1.0, 0.2);
    let eps = Tol::witness().eps();
    let (_, half) = at_gap(axis, 0.1, |_| 0.0);
    let told = |wider: f64, miss: f64| {
        let (rod, _) = at_gap(axis, half + wider * eps, |_| miss * eps);
        match read(&rod, &post, whole()) {
            Ok(section) => {
                let pinched =
                    matches!(section.pose(), PairPose::CylinderCylinder(pose) if pose.pinched());
                Ok((section.counted().map(<[_]>::len), pinched))
            }
            Err(SectionError::RoutesToGeneralRung { .. }) => Err("no section"),
            Err(SectionError::Escalated(_)) => Err("escalates"),
            Err(e) => panic!("{wider}, {miss}: {e:?}"),
        }
    };
    let (two, one, pinch) = (
        Ok((Some(2), false)),
        Ok((Some(1), false)),
        Ok((Some(2), true)),
    );
    for (wider, miss, want) in [
        (0.0, 0.0, Err("no section")),
        (0.5, 0.5, Err("no section")),
        (0.0, 3.0, Err("escalates")),
        (3.0, 0.0, Err("escalates")),
        (3.0, 5.0, Err("escalates")),
        (0.0, 30.0, one),
        (3.0, 30.0, one),
        (30.0, 0.0, two),
        (30.0, 5.0, two),
        (30.0, 30.0, pinch),
        (30.0, 1e3, one),
        (1e3, 30.0, two),
    ] {
        for side in [1.0, -1.0] {
            assert_eq!(told(side * wider, miss), want, "{side} {wider}, {miss}");
        }
    }
}
