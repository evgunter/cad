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

/// **A rod nearly as wide as the post, its axis nearly meeting the post's, is
/// told by the band**, at any ε: where the widths and the axes both agree to it
/// the walls cross in the four arcs of two conics, where either is in the band's gap the margin
/// escalates, and once one is past the gap the loops are counted, two where the
/// widths differ by more than the axes miss and one where by less. As much as
/// each other, a pinch.
///
/// The widths are told at the post's farthest reach over its half-width there,
/// 1.12 to 1: about how far, per metre that the widths are off, a point of one wall
/// in a conic's plane stands from the other wall. So widths `0.9 ε` apart are
/// undecided, which two round walls' are not.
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
            Err(SectionError::Escalated(_)) => Err("escalates"),
            Err(e) => panic!("{wider}, {miss}: {e:?}"),
        }
    };
    let conics = Ok((Some(4), false));
    let (two, one, pinch) = (
        Ok((Some(2), false)),
        Ok((Some(1), false)),
        Ok((Some(2), true)),
    );
    for (wider, miss, want) in [
        (0.0, 0.0, conics),
        (0.5, 0.5, conics),
        (0.9, 0.0, Err("escalates")),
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

/// **Widths that agree as lengths and not on a flat wall refuse as a pinch**,
/// never one count or the other: a wall fifty times as wide as thick, seen along
/// its thickness, and a rod `0.5 ε` off its half-width. The conics stand within ε
/// of both walls, and a point of one wall in a conic's plane up to about 25 ε
/// from the other.
#[test]
fn a_flat_wall_nearly_as_wide_as_a_rod_refuses() {
    let flat = oval(
        Point3::origin(),
        Vec3::unit_z(),
        Vec3::unit_x(),
        [1.0, 0.02],
    );
    let eps = Tol::witness().eps();
    for off in [0.5, -0.5] {
        let rod = rod(Point3::origin(), Vec3::unit_x(), 0.02 + off * eps);
        for (x, y) in [(&flat, &rod), (&rod, &flat)] {
            let got = read(x, y, whole());
            assert!(matches!(got, Err(SectionError::Pinched { .. })), "{got:?}");
        }
    }
}

/// The semi-axes of `s`'s section, along its frame.
fn semi(s: &Surface<f64>) -> (geom::Frame<f64>, [f64; 2]) {
    match *s {
        Surface::Cylinder { frame, radius } => (frame, [radius.get(); 2]),
        Surface::EllipticCylinder { frame, section } => {
            (frame, [section.semi_u(), section.semi_v()])
        }
        _ => panic!("a cylinder: {s:?}"),
    }
}

/// `s` with its section scaled to reach `half` along `n`.
fn as_wide(s: &Surface<f64>, n: Vec3<f64>, half: f64) -> Surface<f64> {
    let (frame, [a, b]) = semi(s);
    let k = half / f64::hypot(a * n.dot(frame.u_ref()), b * n.dot(frame.v_ref()));
    match s {
        Surface::Cylinder { .. } => rod(frame.origin(), frame.axis(), a * k),
        _ => oval(frame.origin(), frame.axis(), frame.u_ref(), [a * k, b * k]),
    }
}

/// `s`'s unit outward normal at `p`, and its second form there against it: half
/// the form `(x/a)² + (y/b)²`'s own second derivative over half its slope.
fn bend(s: &Surface<f64>, p: Point3<f64>, v: Vec3<f64>) -> (Vec3<f64>, f64) {
    let (frame, [a, b]) = semi(s);
    let (u, w, at) = (frame.u_ref(), frame.v_ref(), p - frame.origin());
    let slope = u * (at.dot(u) / (a * a)) + w * (at.dot(w) / (b * b));
    let second = (v.dot(u) / a).powi(2) + (v.dot(w) / b).powi(2);
    (slope / slope.norm(), second / slope.norm())
}

/// Two walls as wide as each other on axes that meet, one of them elliptic:
/// a round and an elliptic one, two elliptic, and an upright and a leaned one
/// that share their circle at the height of nothing.
fn equally_wide() -> Vec<(&'static str, Surface<f64>, Surface<f64>)> {
    let at = Point3::new(0.1, -0.2, 0.05);
    let mut pairs = Vec::new();
    for (what, one, two) in [
        (
            "round and elliptic",
            rod(at, Vec3::new(0.1, 0.0, 1.0), 0.4),
            oval(
                at,
                Vec3::new(1.0, 0.3, 0.2),
                Vec3::new(0.1, 0.5, 1.0),
                [0.5, 0.2],
            ),
        ),
        (
            "two elliptic",
            oval(
                at,
                Vec3::new(0.0, 0.2, 1.0),
                Vec3::new(1.0, 0.7, 0.0),
                [0.5, 0.3],
            ),
            oval(
                at,
                Vec3::new(1.0, 0.3, -0.4),
                Vec3::new(0.3, 0.2, 1.0),
                [0.2, 0.6],
            ),
        ),
        (
            "a flat one at a small angle",
            oval(at, Vec3::unit_z(), Vec3::new(1.0, 0.3, 0.0), [0.6, 0.1]),
            rod(at, Vec3::new(0.3, 0.1, 1.0), 0.3),
        ),
    ] {
        let axis = |s| semi(s).0.axis();
        let n = axis(&one).cross(axis(&two)).normalize();
        let (frame, [a, b]) = semi(&one);
        let half = f64::hypot(a * n.dot(frame.u_ref()), b * n.dot(frame.v_ref()));
        let two = as_wide(&two, n, half);
        pairs.push((what, one, two));
    }
    // The circle of radius 0.4 in the plane `z = 0`, along `(0.5, 0.2, 1)`.
    let lean = Vec3::new(0.5, 0.2, 1.0);
    let flat = Vec3::new(0.5, 0.2, 0.0).normalize();
    let axis = lean.normalize();
    let down = flat - axis * flat.dot(axis);
    let leaned = oval(at, axis, down, [0.4 * down.norm(), 0.4]);
    pairs.push(("a circle in common", rod(at, Vec3::unit_z(), 0.4), leaned));
    pairs
}

/// **Walls as wide as each other on meeting axes cross in two plane conics
/// through two nodes**, in either order, against the walls themselves: every
/// point of each arc on both; at each node one normal, both walls' own; its
/// lines tangent, turned counterclockwise about it and null for `II₁ − II₂`;
/// the side listed on each sector that form's sign at the sector's middle; and
/// one arc end along each ray, the way its carrier leaves. The planes are the
/// arcs' own, each at the partner's distance that its lever bounds.
///
/// Mutants, each red: the second conic taken as the first's mirror in the axes,
/// as round walls' is; the wall's lean `p` dropped from the node; the lever
/// read off an axis, `2|a × n|`, which is nothing where the circle is shared; and
/// the axis given for a direction along the plane, which it is square to there.
#[test]
fn walls_as_wide_as_each_other_cross_in_two_plane_conics() {
    use geom_brep::{PairSide, SectionNode};
    for (what, a, b) in equally_wide() {
        for (order, x, y) in [("a, b", &a, &b), ("b, a", &b, &a)] {
            let what = format!("{what}, {order}");
            let section = read(x, y, whole()).unwrap_or_else(|e| panic!("{what}: {e:?}"));
            assert_eq!(section.nodes().len(), 2, "{what}: two nodes");
            for node in section.nodes() {
                near_both(node.point, 1e-12, [x, y], &what);
                for s in [x, y] {
                    let (out, _) = bend(s, node.point, node.lines[0]);
                    assert!((out - node.normal).norm() < 1e-9, "{what}: one normal");
                }
                let form = |v: Vec3<f64>| bend(x, node.point, v).1 - bend(y, node.point, v).1;
                let [l0, l1] = node.lines;
                for l in [l0, l1] {
                    assert!((l.norm() - 1.0).abs() < 1e-12, "{what}: unit");
                    assert!(l.dot(node.normal).abs() < 1e-12, "{what}: tangent");
                    assert!(form(l).abs() < 1e-9, "{what}: null, {:e}", form(l));
                }
                assert!(l0.cross(l1).dot(node.normal) > 0.01, "{what}: the turn");
                let rays = node.rays();
                for i in 0..4 {
                    let middle = (rays[i] + rays[(i + 1) % 4]).normalize();
                    let side = if form(middle) < 0.0 {
                        PairSide::First
                    } else {
                        PairSide::Second
                    };
                    assert_eq!(node.above_in(i), Some(side), "{what}: sector {i}");
                }
            }
            let PairPose::CylinderCylinder(pose) = section.pose() else {
                panic!("{what}: two cylinders")
            };
            let planes = pose.node_planes().expect("two planes").planes;
            let listed = section.counted().expect("counted");
            assert_eq!(listed.len(), 4, "{what}: four arcs");
            let mut ends = [[0usize; 4]; 2];
            for (k, c) in listed.iter().enumerate() {
                let ComponentShape::Open { ends: at } = c.shape else {
                    panic!("{what}: an arc: {:?}", c.shape);
                };
                let ClassCarrier::Span { curve, span } = &c.carrier else {
                    panic!("{what}: {:?}", c.carrier);
                };
                let plane = planes[k / 2];
                let point = |i: u32| curve.eval(span.0 + (span.1 - span.0) * f64::from(i) / 64.0);
                for i in 0..=64 {
                    let p = point(i);
                    near_both(p, 1e-12, [x, y], &what);
                    assert!((p - plane.origin).dot(plane.normal).abs() < 1e-12, "{what}");
                }
                // A step off the plane along a wall moves the partner by the
                // lever's multiple of the step at the most, and somewhere by a
                // third of that.
                let step = 1e-6;
                for (on, (wall, partner)) in [(x, y), (y, x)].into_iter().enumerate() {
                    let axis = semi(wall).0.axis();
                    let off = |i| {
                        let p = point(i);
                        // Off the plane by `step`, along the wall.
                        let (out, _) = bend(wall, p, axis);
                        let way = plane.normal - out * plane.normal.dot(out);
                        let q = p + way * (step / way.dot(plane.normal));
                        let slope = bend(partner, p, axis).0;
                        ((q - p).dot(slope) / step).abs()
                    };
                    let most = (0..=64).map(off).fold(0.0, f64::max);
                    let lever = plane.lever[on];
                    let along = plane.along[on].normalize();
                    assert!(along.cross(plane.normal).norm() > 0.1, "{what}: {along:?}");
                    assert!(most <= lever * (1.0 + 1e-6), "{what}: {most} past {lever}");
                    assert!(most >= lever / 8.0, "{what}: {most} far under {lever}");
                }
                for (end, t, sign) in [(at.nodes.start, span.0, 1.0), (at.nodes.end, span.1, -1.0)]
                {
                    let end = end.expect("each end stands at a node");
                    let node = &section.nodes()[end.node];
                    assert!(
                        (curve.eval(t) - node.point).norm() < 1e-12,
                        "{what}: the end"
                    );
                    let leaves = curve.deriv(t).normalize() * sign;
                    assert!(
                        (node.ray(end.line, end.sense) - leaves).norm() < 1e-9,
                        "{what}: the way the carrier leaves"
                    );
                    ends[end.node][SectionNode::<f64>::ray_index(end.line, end.sense)] += 1;
                }
            }
            assert_eq!(ends, [[1; 4]; 2], "{what}: one end along each ray");
            assert_eq!(section.node_sets().len(), 1, "{what}: one set");
            assert_eq!(
                section.node_sets()[0].winds,
                [true, true],
                "{what}: round both"
            );
            section
                .carry(None::<geom_core::NoLane>, band())
                .unwrap_or_else(|e| panic!("{what}: closed forms carry: {e:?}"));
        }
    }
}
