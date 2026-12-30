//! **An elliptic cylinder and a cone on the section value**: the cone's rulings
//! are read on the wall's round image, and every meeting of a ruling with the
//! wall inside the region lies on a carried component.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::TAU;

use geom::Surface;
use geom_brep::{CarriedSection, ComponentShape, ExtentBall, PairSection, SectionRead, SsiLane};
use geom_core::{Band, Point3, Tol, Vec3};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// A leaning wall of semi-axes `a` and `b`.
fn wall([a, b]: [f64; 2]) -> Surface<f64> {
    Surface::EllipticCylinder {
        frame: geom::Frame::new(
            Point3::new(0.05, -0.02, 0.1),
            Vec3::new(0.3, 0.1, 1.0),
            Vec3::new(1.0, 0.4, 0.0),
        ),
        section: geom::SectionAxes::fixture(a, b, Tol::witness()),
    }
}

/// The double cone from the apex at `(x, y, z)` of `wall`'s own axes about
/// `axis` in them.
fn cone(wall: &Surface<f64>, [x, y, z]: [f64; 3], axis: [f64; 3], half: f64) -> Surface<f64> {
    let Surface::EllipticCylinder { frame, .. } = wall else {
        panic!("elliptic")
    };
    let of = |[x, y, z]: [f64; 3]| frame.u_ref() * x + frame.v_ref() * y + frame.axis() * z;
    let axis = of(axis).normalize();
    let at = geom::Frame::new(
        frame.origin() + of([x, y, z]),
        axis,
        axis.orthonormal_basis().0,
    );
    Surface::Cone(geom::Cone::at_apex(
        at,
        geom::ConeSlope::fixture_half_angle(half),
    ))
}

fn region() -> ExtentBall<f64> {
    ExtentBall::fixture(Point3::origin(), 2.5)
}

fn section(a: &Surface<f64>, b: &Surface<f64>, what: &str) -> PairSection<f64> {
    match geom_brep::pair_section(a, b, Some(region()), None::<geom_core::NoLane>, band()) {
        Ok(SectionRead::Built(section)) => section,
        other => panic!("{what}: {other:?}"),
    }
}

fn carried(a: &Surface<f64>, b: &Surface<f64>, what: &str) -> CarriedSection<f64> {
    section(a, b, what)
        .carry(Some(SsiLane::marched()), band())
        .unwrap_or_else(|e| panic!("{what}: carries: {e:?}"))
}

/// **Where the cone's rulings meet the wall inside the region**, off the wall's
/// own equation: `n` rulings of the turn, each solved in the section's unit
/// coordinates.
fn meetings(wall: &Surface<f64>, cone: &Surface<f64>, n: u32) -> Vec<Point3<f64>> {
    let (&Surface::EllipticCylinder { frame, section }, &Surface::Cone(cone)) = (wall, cone) else {
        panic!("a wall and a cone")
    };
    let (at, slope) = (cone.apex_frame(), cone.slope());
    let unit = |w: Vec3<f64>| {
        (
            w.dot(frame.u_ref()) / section.semi_u(),
            w.dot(frame.v_ref()) / section.semi_v(),
        )
    };
    let (sin, cos) = slope.sin_cos();
    let (x0, y0) = unit(at.origin() - frame.origin());
    let mut out = Vec::new();
    for k in 0..n {
        let (s, c) = (TAU * (f64::from(k) + 0.5) / f64::from(n)).sin_cos();
        let v = at.axis() * cos + (at.u_ref() * c + at.v_ref() * s) * sin;
        let (dx, dy) = unit(v);
        let (p2, p1, p0) = (
            dx * dx + dy * dy,
            x0 * dx + y0 * dy,
            x0 * x0 + y0 * y0 - 1.0,
        );
        let under = p1 * p1 - p2 * p0;
        if under < 1e-6 || p2 < 1e-9 {
            continue;
        }
        for side in [1.0, -1.0] {
            let p = at.origin() + v * ((side * under.sqrt() - p1) / p2);
            if p.distance(region().center()) < region().radius() - 1e-2 {
                out.push(p);
            }
        }
    }
    out
}

/// A wall's semi-axes, the cone's apex, axis and half-angle in the wall's own
/// axes, and how many components the region holds.
type Pose = (&'static str, [f64; 2], [f64; 3], [f64; 3], f64, usize);

fn poses() -> Vec<Pose> {
    let post = [0.5, 0.3];
    let across = [0.2, 1.0, 0.1];
    vec![
        (
            "a drill through the post",
            post,
            [0.1, -1.5, 0.1],
            across,
            0.06,
            2,
        ),
        (
            "one off its flank",
            post,
            [0.45, -1.5, 0.1],
            [0.0, 1.0, 0.0],
            0.1,
            1,
        ),
        (
            "one round the post",
            post,
            [0.05, 0.1, 1.2],
            [0.1, 0.1, 1.0],
            0.6,
            2,
        ),
        (
            "one on the post's axis",
            post,
            [0.0, 0.0, 0.3],
            [0.0, 0.0, 1.0],
            0.5,
            2,
        ),
        (
            "an apex inside",
            post,
            [0.1, 0.05, 0.0],
            [1.0, 0.3, 0.2],
            0.4,
            2,
        ),
        (
            "a slender wall",
            [1.0, 0.1],
            [0.3, -1.0, 0.1],
            across,
            0.1,
            2,
        ),
        (
            "a slender wall, end on",
            [1.0, 0.1],
            [-2.0, 0.0, 0.1],
            [1.0, 0.01, 0.0],
            0.03,
            2,
        ),
    ]
}

/// **Every meeting is on a carried component**, the first pose's in either
/// order, and every carried point on both walls to its pad.
///
/// Mutants, each red: the wall's shares of its two axes exchanged in the
/// rulings' form, and the ruling's distance from the axis read off the image.
#[test]
fn a_cone_across_an_elliptic_wall_is_carried_whole() {
    for (what, semi, apex, axis, half, components) in poses() {
        let wall = wall(semi);
        let cone = cone(&wall, apex, axis, half);
        let orders = [(&wall, &cone), (&cone, &wall)];
        let turns = if what == poses()[0].0 { 2 } else { 1 };
        for (a, b) in orders.into_iter().take(turns) {
            let carried = carried(a, b, what);
            assert_eq!(carried.components().len(), components, "{what}");
            let mut points = Vec::new();
            for c in carried.components() {
                let (from, to) = c.span();
                for k in 0..=2000 {
                    let p = c.carrier().eval(from + (to - from) * f64::from(k) / 2000.0);
                    for s in [a, b] {
                        let off = crate::shared::surf::section_residual(s, p).abs();
                        assert!(off <= c.pad, "{what}: {p:?} is {off:e} off {s:?}");
                    }
                    points.push(p);
                }
            }
            let met = meetings(&wall, &cone, 720);
            assert!(met.len() > 100, "{what}: {} meetings", met.len());
            for p in met {
                let near = points
                    .iter()
                    .map(|q| q.distance(p))
                    .fold(f64::INFINITY, f64::min);
                assert!(near < 5e-3, "{what}: {p:?} is {near} off every component");
            }
        }
    }
}

/// **An angle on a slender wall is levered at its lesser semi-axis**, however
/// wide the wall is, and a loop that goes round the wall is told so.
///
/// Mutants, each red: the arm of the greater semi-axis, and no axis of the
/// wall's to wind about.
#[test]
fn a_slender_walls_arm_and_the_loops_round_it() {
    let wall = wall([0.5, 0.05]);
    let round = cone(&wall, [0.05, 0.01, 1.2], [0.1, 0.1, 1.0], 0.6);
    let drill = cone(&wall, [0.1, -1.5, 0.1], [0.2, 1.0, 0.1], 0.06);
    for (what, tool, about) in [("round it", round, true), ("a drill", drill, false)] {
        for (a, b, at) in [(&wall, &tool, 0), (&tool, &wall, 1)] {
            let section = section(a, b, what);
            assert_eq!(section.lever().length(), 0.05, "{what}");
            let listed = section.counted().unwrap();
            assert_eq!(listed.len(), 2, "{what}");
            for c in listed {
                assert_eq!(c.winds[at], about, "{what}");
            }
        }
    }
}

/// **An apex on the wall is told so**: a cone standing out of the wall's sharp
/// end touches it there and nowhere else beside its other nappe's crossing, and
/// one lying along the wall has a node there, where its arcs end.
///
/// Mutant: the wall's normal at the apex read as a round wall's.
#[test]
fn an_apex_on_an_elliptic_wall_is_a_touch_or_a_node() {
    let wall = wall([0.5, 0.3]);
    let (sin, cos) = 0.7_f64.sin_cos();
    let at = [0.5 * cos, 0.3 * sin, 0.2];
    let out = [0.3 * cos, 0.5 * sin, 0.0];
    let standing = cone(&wall, at, out, 0.3);
    let lying = cone(&wall, at, [-0.2 * sin, 0.1 * cos, 1.0], 0.3);

    let touch = section(&standing, &wall, "standing");
    let points = touch.counted().unwrap();
    let points = points.iter().filter(|c| c.shape == ComponentShape::Point);
    assert_eq!(points.count(), 1, "the apex");
    let node = section(&lying, &wall, "lying");
    let [apex] = node.nodes() else {
        panic!("one node")
    };
    let normal = geom_brep::implicit_gradient(&wall, apex.point).normalize();
    assert!(
        apex.normal.cross(normal).norm() < 1e-12,
        "the wall's normal"
    );
    for (what, cone, got) in [("standing", &standing, &touch), ("lying", &lying, &node)] {
        assert!(got.tangency().is_none(), "{what}: the apex is no tangency");
        let Surface::Cone(cone) = cone else {
            panic!("a cone")
        };
        let off = geom_brep::implicit_residual(&wall, cone.apex()).abs();
        assert!(off < 1e-15, "{what}: its apex is {off:e} off the wall");
    }
    let arcs = carried(&lying, &wall, "lying");
    let met = meetings(&wall, &lying, 360);
    for p in met {
        let near = arcs
            .components()
            .iter()
            .flat_map(|c| {
                let (from, to) = c.span();
                (0..=2000).map(move |k| c.carrier().eval(from + (to - from) * f64::from(k) / 2e3))
            })
            .map(|q| q.distance(p))
            .fold(f64::INFINITY, f64::min);
        assert!(near < 5e-3, "lying: {p:?} is {near} off every arc");
    }
}

/// **How deep the cone's rulings run in the wall**, in the section's unit
/// coordinates: one less a ruling's distance from the axis there, at the ruling
/// where it is most (`deepest`) or least.
fn depth(wall: &Surface<f64>, cone: &Surface<f64>, deepest: bool) -> f64 {
    let (&Surface::EllipticCylinder { frame, section }, &Surface::Cone(cone)) = (wall, cone) else {
        panic!("a wall and a cone")
    };
    let (at, slope) = (cone.apex_frame(), cone.slope());
    let unit = |w: Vec3<f64>| {
        (
            w.dot(frame.u_ref()) / section.semi_u(),
            w.dot(frame.v_ref()) / section.semi_v(),
        )
    };
    let (sin, cos) = slope.sin_cos();
    let (x, y) = unit(at.origin() - frame.origin());
    let sign = if deepest { 1.0 } else { -1.0 };
    let read = |phi: f64| {
        let (s, c) = phi.sin_cos();
        let (dx, dy) = unit(at.axis() * cos + (at.u_ref() * c + at.v_ref() * s) * sin);
        sign * (1.0 - (x * dy - y * dx).abs() / dx.hypot(dy))
    };
    let step = TAU / 4096.0;
    let best = (0..4096)
        .map(|k| step * f64::from(k))
        .max_by(|a, b| read(*a).total_cmp(&read(*b)))
        .unwrap();
    let (mut lo, mut hi) = (best - step, best + step);
    for _ in 0..100 {
        let (a, b) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
        if read(a) < read(b) {
            lo = a;
        } else {
            hi = b;
        }
    }
    sign * read(0.5 * (lo + hi))
}

/// **A cone that only grazes the wall is told so**: a slender one beside the
/// post, moved in along `u_ref` until its nearest ruling grazes the wall,
/// touches it from outside in one point of both; and one moved on until its
/// farthest ruling grazes it from inside has a node there, where its arcs end.
///
/// Mutants, each red: the ruling's distance from the axis read off the round
/// image, and the node's lines off the curvatures of a round wall.
#[test]
fn a_cone_that_grazes_an_elliptic_wall_names_the_point() {
    let wall = wall([0.5, 0.3]);
    let beside = |x: f64| cone(&wall, [x, -1.5, 0.1], [0.1, 1.0, 0.2], 0.08);
    let graze = |deepest: bool, mut out: f64, mut inside: f64| {
        for _ in 0..60 {
            let mid = 0.5 * (out + inside);
            if depth(&wall, &beside(mid), deepest) < 0.0 {
                out = mid;
            } else {
                inside = mid;
            }
        }
        beside(0.5 * (out + inside))
    };
    let near = |p: Point3<f64>, cone: &Surface<f64>| {
        for s in [&wall, cone] {
            let off = crate::shared::surf::section_residual(s, p).abs();
            assert!(off < 1e-9, "{p:?} is {off:e} off {s:?}");
        }
    };
    let touching = graze(true, 0.9, 0.4);
    let got = section(&touching, &wall, "touching");
    assert!(got.tangency().is_some());
    let [touch] = got.counted().unwrap() else {
        panic!("one touch")
    };
    assert_eq!(touch.shape, ComponentShape::Point);
    near(touch.witness.unwrap(), &touching);

    let crossing = graze(false, 0.3, 0.2);
    let got = section(&crossing, &wall, "crossing");
    assert!(got.tangency().is_some());
    let [node] = got.nodes() else {
        panic!("one node")
    };
    near(node.point, &crossing);
    // The arcs leave it along its two lines, to the first order.
    let beside: Vec<_> = meetings(&wall, &crossing, 20_000)
        .into_iter()
        .map(|p| p - node.point)
        .filter(|d| (1e-3..1e-2).contains(&d.norm()))
        .collect();
    assert!(beside.len() > 8, "{} meetings beside it", beside.len());
    for d in beside {
        let off = node.lines.map(|l| l.cross(d.normalize()).norm());
        assert!(
            off[0].min(off[1]) < 0.03,
            "{d:?} is {off:?} off the two lines"
        );
    }
}
