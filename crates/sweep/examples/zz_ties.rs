//! **Long edges drawn over two solids that lie within ε of each other**, each
//! classed as over the same two flush: the draw behind the table of
//! `work/attempts/a-tie-is-read-past-the-sheets-where-neither-faces-run-is-known.md`,
//! kept so that it can be taken again. By itself it meets each pose with four
//! tools and leaves out the lofts and the spline barrel, whose tools take most
//! of a minute each. `DRAWS` is how many tools a pose is met by (the table's
//! 60), `DRAW_POSE` picks the poses whose name it begins, those too, and
//! `DRAW_SEED` the draw (1).
//!
//! Each pose is two solids that touch at the origin. The second leans about an
//! axis through it by 0.3, 0.6 or 0.9 ε as far as the two run, and a prism
//! with an edge 30 long either way through the origin is cut from them, united
//! with them, and met with them, in both orders of the two.
#![allow(clippy::expect_used, clippy::panic, clippy::print_stdout)]

use geom_core::{Point2, Point3, RigidMotion, Tol, UnitVec3, Vec2, Vec3};
use profile::{Profile, ProfileLoop, RawLoop as _, SketchPlane, test_support::bulge_loop};
use std::f64::consts::{FRAC_PI_2, PI, TAU};
use sweep::test_support::{extruded, finished, stacked_at};
use sweep::{Revolution, RevolveAxis};
use topo::{AtRestBody, BooleanResult, SideCode, SplitPart};

type Solid = AtRestBody<f64>;

/// Two solids that touch at the origin, and how the second may lean.
struct Pose {
    first: Solid,
    second: Solid,
    /// The axis it leans about, or any one in the plane `z = 0`.
    about: Option<UnitVec3<f64>>,
    /// How far the two run from the axis.
    run: f64,
}

fn tol() -> Tol {
    Tol::witness()
}

fn unit(v: [f64; 3]) -> UnitVec3<f64> {
    let band = geom_core::Band::linear(tol()).expect("the witness band");
    let site = geom_core::test_support::StandIn::Reading;
    UnitVec3::new(Vec3::from_array(v), site, band).expect("a direction")
}

fn moved(body: &Solid, by: RigidMotion<f64>) -> Solid {
    body.moved_by(&topo::Isometry::Proper(by), tol())
        .expect("a moved body")
}

fn turned(body: &Solid, about: UnitVec3<f64>, by: f64) -> Solid {
    moved(body, RigidMotion::rotation(about, by).expect("a turn"))
}

fn shifted(body: &Solid, by: [f64; 3]) -> Solid {
    let by = RigidMotion::translation(Vec3::from_array(by)).expect("a shift");
    moved(body, by)
}

/// The corners `(x, y, bulge)` extruded from `z` up by `tall`.
fn prism(corners: &[(f64, f64, f64)], z: f64, tall: f64) -> Solid {
    let corners = corners.iter().map(|&(x, y, b)| (Point2::new(x, y), b));
    let plane = SketchPlane::xy_at(Point3::new(0.0, 0.0, z));
    let body = extruded(plane, vec![bulge_loop(corners.collect())], tall, tol());
    finished("a prism", body, tol())
}

fn less(from: &Solid, tool: &Solid) -> Solid {
    match topo::subtract(from, tool, tol()) {
        Ok(BooleanResult::Body(body)) => body.body,
        other => panic!("a body: {other:?}"),
    }
}

/// The parts of `body` below and above the plane through the origin of normal
/// `n`.
fn parted(body: &Solid, n: [f64; 3]) -> [Solid; 2] {
    let n = Vec3::from_array(n).normalize();
    let plane = topo::test_support::split_plane(Point3::new(0.0, 0.0, 0.0), n, tol());
    let split = topo::split(body, &plane, tol()).expect("a split");
    [split.below, split.above].map(|part| match part {
        SplitPart::Body(body) => body,
        SplitPart::Empty => panic!("a part on either side"),
    })
}

/// The polygon `(radius, height)` turned about the y axis from `z = 0` by
/// `by`.
fn revolved(polygon: &[(f64, f64)], by: f64) -> Solid {
    let outline = ProfileLoop::polygon(polygon.iter().map(|&(x, y)| Point2::new(x, y)));
    let profile = Profile::new(SketchPlane::xy(), vec![outline])
        .validate(tol())
        .expect("a profile");
    let axis = RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    let body = sweep::revolve(&profile, axis, Revolution::Partial(by), tol()).expect("a turn");
    finished("a turned solid", body.body.into_body(), tol())
}

/// The three quads, at heights `at`, joined by a loft of degree 2.
fn lofted(quads: [[(f64, f64); 4]; 3], at: [f64; 3]) -> Solid {
    let sections: Vec<_> = quads
        .map(|quad| vec![ProfileLoop::polygon(quad.map(|(x, y)| Point2::new(x, y)))])
        .into();
    let (at, matched) = (stacked_at(&at), sweep::LoftMatch::InOrder);
    let body = sweep::loft_body::<f64>(&sections, &at, &matched, 2, tol()).expect("a loft");
    finished("a loft", body.body.into_body(), tol())
}

/// Two bars of `section`, end to end at `z = 0`.
fn end_to_end(section: &[(f64, f64, f64)], run: f64) -> Pose {
    Pose {
        first: prism(section, -0.5, 0.5),
        second: prism(section, 0.0, 0.5),
        about: None,
        run,
    }
}

/// A shaft's section with a flat on `y = 0`, half `hw` wide and round above
/// it, its rim in `rims` arcs.
fn flat_shaft(hw: f64, rims: usize) -> Vec<(f64, f64, f64)> {
    // The centre stands 0.75 hw off the flat.
    let round = PI + 2.0 * 0.75_f64.atan();
    let radius = 1.25 * hw;
    let from = -0.75_f64.atan();
    let bulge = (round / 4.0 / rims as f64).tan();
    let mut corners: Vec<_> = (0..rims)
        .map(|k| from + round * k as f64 / rims as f64)
        .map(|at| {
            (
                radius * at.cos() - 0.05,
                radius * at.sin() + 0.75 * hw,
                bulge,
            )
        })
        .collect();
    corners.push((-hw - 0.05, 0.0, 0.0));
    corners
}

/// A block whose foot at `z = 0` is slit from `x = -0.4` to the origin, by a
/// trench whose keel lies in it.
fn slit_block() -> Solid {
    let side = 0.4;
    let block = prism(
        &[
            (-side, -side, 0.0),
            (side, -side, 0.0),
            (side, side, 0.0),
            (-side, side, 0.0),
        ],
        0.0,
        side,
    );
    let trench = prism(
        &[(0.0, 0.0, 0.0), (0.3, 0.6, 0.0), (-0.3, 0.6, 0.0)],
        0.0,
        1.0,
    );
    let trench = turned(&trench, UnitVec3::exact_x(), FRAC_PI_2);
    let trench = turned(&trench, UnitVec3::exact_z(), FRAC_PI_2);
    less(&block, &shifted(&trench, [-1.0, 0.0, 0.0]))
}

/// A spline barrel of radius 1 on `z = 0`, cut by the generators at `cuts` of
/// its turn, shifted so that `at` is at the origin.
fn barrel(cuts: (f64, f64), at: [f64; 2]) -> Solid {
    let wall = topo::test_support::straight_barrel();
    let solid = topo::test_support::barrel_solid(&wall, cuts, tol());
    shifted(&finished("a barrel", solid, tol()), [-at[0], -at[1], 0.0])
}

/// `body` and itself turned over under `z = 0`, about the x axis.
fn foot_to_foot(body: &Solid, about: Option<UnitVec3<f64>>, run: f64) -> Pose {
    Pose {
        first: turned(body, UnitVec3::exact_x(), PI),
        second: body.clone(),
        about,
        run,
    }
}

/// A pose's name and how it is built.
type Named = (&'static str, fn() -> Pose);

fn poses() -> Vec<Named> {
    fn beside(first: Solid, second: Solid) -> Pose {
        Pose {
            first,
            second,
            about: Some(UnitVec3::exact_z()),
            run: 0.5,
        }
    }
    const HALF: f64 = 0.5;
    fn left() -> Solid {
        let corners = [
            (0.0, 0.0, 0.0),
            (0.0, HALF, 0.0),
            (-HALF, HALF, 0.0),
            (-HALF, 0.0, 0.0),
        ];
        prism(&corners, -0.25, 0.5)
    }
    fn right() -> Solid {
        let corners = [
            (0.0, 0.0, 0.0),
            (HALF, 0.0, 0.0),
            (HALF, HALF, 0.0),
            (0.0, HALF, 0.0),
        ];
        prism(&corners, -0.25, 0.5)
    }
    // A wall on the unit cylinder about (1, 0), and its socket.
    fn round() -> Solid {
        let (s, c) = HALF.sin_cos();
        let corners = [
            (0.0, 0.0, 0.0),
            (HALF, 0.0, 0.0),
            (HALF, s, 0.0),
            (1.0 - c, s, (HALF / 4.0).tan()),
        ];
        prism(&corners, -0.25, 0.5)
    }
    fn socket() -> Solid {
        let (s, c) = HALF.sin_cos();
        let corners = [
            (0.0, 0.0, -(HALF / 4.0).tan()),
            (1.0 - c, s, 0.0),
            (-HALF, s, 0.0),
            (-HALF, 0.0, 0.0),
        ];
        prism(&corners, -0.25, 0.5)
    }
    fn drilled(wall: &Solid) -> Solid {
        let rod = prism(&[(0.05, 0.0, 1.0), (-0.05, 0.0, 1.0)], -1.0, 2.0);
        let rod = turned(&rod, UnitVec3::exact_y(), FRAC_PI_2);
        less(wall, &shifted(&rod, [0.0, 0.25, -0.1]))
    }
    // The part under a plane that leans both ways.
    fn topped(wall: &Solid) -> Solid {
        let [low, _] = parted(wall, [0.2, -0.4, 1.0]);
        low
    }
    // On a cone about the y axis, by its ruling from (1.2, 0) to (0.8, 0.5),
    // a share `t` up it at the origin.
    fn on_a_cone(second: &Solid, t: f64) -> Pose {
        let inner = revolved(&[(0.5, 0.0), (1.2, 0.0), (0.8, 0.5), (0.5, 0.5)], 0.4);
        let at = [-(1.2 - 0.4 * t), -0.5 * t, 0.0];
        Pose {
            first: shifted(&inner, at),
            second: shifted(second, at),
            about: Some(unit([-0.4, 0.5, 0.0])),
            run: 0.5,
        }
    }
    fn cone_socket(t: f64) -> Pose {
        let outer = revolved(&[(1.2, 0.0), (1.6, 0.0), (1.6, 0.5), (0.8, 0.5)], 0.4);
        on_a_cone(&outer, t)
    }
    fn cone_plane(t: f64) -> Pose {
        let corners = [
            (1.2, 0.0, 0.0),
            (1.6, 0.0, 0.0),
            (1.6, 0.5, 0.0),
            (0.8, 0.5, 0.0),
        ];
        on_a_cone(&prism(&corners, -0.5, 0.5), t)
    }
    fn rod(lean: [f64; 3], about: [f64; 3]) -> Pose {
        let rod = prism(&[(0.0, 0.0, 1.0), (0.9, 0.0, 1.0)], -1.0, 2.0);
        let [first, second] = parted(&rod, lean);
        Pose {
            first,
            second,
            about: Some(unit(about)),
            run: 1.0,
        }
    }
    // Lofts on either side of `y = 0`, bounded there by `x = m(z)` and by
    // `x = 0.6` or a parabola bent the other way.
    fn spline_sided(m: [f64; 3], other: [f64; 3], at: [f64; 3]) -> Pose {
        let side = |low: f64, high: f64| {
            let quads = [0, 1, 2].map(|i| {
                let (m, o) = (m[i], other[i]);
                [(m, low), (o, low), (o, high), (m, high)]
            });
            lofted(quads, at)
        };
        Pose {
            first: side(0.0, 0.4),
            second: side(-0.4, 0.0),
            about: Some(UnitVec3::exact_z()),
            run: 0.7,
        }
    }
    // Lofts on either side of the spline wall `x = m(z)`.
    fn spline_wall(m: [f64; 3], at: [f64; 3]) -> Pose {
        let left = m.map(|m| [(-0.6, 0.0), (m, 0.0), (m, 0.4), (-0.6, 0.4)]);
        let right = m.map(|m| [(m, 0.0), (0.6, 0.0), (0.6, 0.4), (m, 0.4)]);
        beside(lofted(left, at), lofted(right, at))
    }
    // About the y axis from `z = 0`, a tube of radius 0.3 whose centre runs at 1.
    fn tube(verts: &[(f64, f64, f64)], by: f64) -> Solid {
        let verts = verts.iter().map(|&(x, y, b)| (Point2::new(x, y), b)).collect();
        let profile = Profile::new(SketchPlane::xy(), vec![bulge_loop(verts)]).validate(tol()).expect("a profile");
        let axis = RevolveAxis { origin: Point2::new(0.0, 0.0), dir: Vec2::new(0.0, 1.0) };
        let body = sweep::revolve(&profile, axis, Revolution::Partial(by), tol()).expect("a turn");
        finished("a turned solid", body.body.into_body(), tol())
    }
    fn quarter() -> f64 { (PI / 8.0).tan() }
    fn tube_core(by: f64) -> Solid { tube(&[(1.0, -0.3, quarter()), (1.3, 0.0, quarter()), (1.0, 0.3, 0.0)], by) }
    fn tube_socket(by: f64) -> Solid { tube(&[(1.0, -0.3, 0.0), (1.6, -0.3, 0.0), (1.6, 0.3, 0.0), (1.0, 0.3, -quarter()), (1.3, 0.0, -quarter())], by) }
    fn in_tube(by: f64, about: [f64; 3]) -> Pose {
        Pose { first: shifted(&tube_socket(by), [-1.3, 0.0, 0.0]), second: shifted(&tube_core(by), [-1.3, 0.0, 0.0]), about: Some(unit(about)), run: 0.6 }
    }
    // The tube cut through (1.3, 0) by a plane along its axis, off it by `a`.
    fn cut_tube(a: f64, about: [f64; 3], round: bool) -> Pose {
        let whole = if round { tube(&[(1.0, -0.3, 1.0), (1.0, 0.3, quarter()), (0.7, 0.0, quarter())], 1.2) } else { tube(&[(1.0, -0.3, quarter()), (1.3, 0.0, quarter()), (1.0, 0.3, quarter()), (0.7, 0.0, quarter())], 1.2) };
        let _ = round;
        let made = [-0.6, 0.6].into_iter().find_map(|by| {
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let at = shifted(&turned(&whole, UnitVec3::exact_y(), by), [-1.3, 0.0, 0.0]);
                parted(&at, [a.sin(), 0.0, a.cos()])
            })).ok()
        });
        let [first, second] = made.expect("two parts");
        Pose { first, second, about: Some(unit(about)), run: 0.6 }
    }
    // A block whose foot is slit along a circle to the origin.
    fn curved_slit(back: bool) -> Solid {
        let side = 0.4;
        let block = prism(&[(-side, -side, 0.0), (side, -side, 0.0), (side, side, 0.0), (-side, side, 0.0)], 0.0, side);
        let groove = tube(&[(1.0, 0.0, 0.0), (1.3, 0.6, 0.0), (0.7, 0.6, 0.0)], 1.0);
        let groove = turned(&groove, UnitVec3::exact_x(), FRAC_PI_2);
        let groove = if back { shifted(&groove, [-1.0, 0.0, 0.0]) } else { turned(&shifted(&groove, [-1.0, 0.0, 0.0]), UnitVec3::exact_z(), 0.4) };
        less(&block, &groove)
    }
    // Turned about the z axis, whole or by `by`: the section's (radius, height).
    fn turned_up(verts: &[(f64, f64, f64)], by: Option<f64>) -> Solid {
        let verts = verts.iter().map(|&(x, y, b)| (Point2::new(x, y), b)).collect();
        let profile = Profile::new(SketchPlane::xy(), vec![bulge_loop(verts)]).validate(tol()).expect("a profile");
        let axis = RevolveAxis { origin: Point2::new(0.0, 0.0), dir: Vec2::new(0.0, 1.0) };
        let by = by.map_or(Revolution::Full, Revolution::Partial);
        let body = sweep::revolve(&profile, axis, by, tol()).expect("a turn");
        turned(&finished("a turned solid", body.body.into_body(), tol()), UnitVec3::exact_x(), FRAC_PI_2)
    }
    fn spike(by: Option<f64>) -> Pose {
        Pose {
            first: turned_up(&[(0.0, -0.3, 0.0), (0.6, -0.3, 0.0), (0.6, 0.5, 0.0), (0.4, 0.5, 0.0), (0.0, 0.0, 0.0)], by),
            second: turned_up(&[(0.0, 0.0, 0.0), (0.4, 0.5, 0.0), (0.0, 0.5, 0.0)], by),
            about: None, run: 0.65,
        }
    }
    fn pole(by: Option<f64>) -> Pose {
        Pose {
            first: turned_up(&[(0.0, -0.3, 0.0), (0.8, -0.3, 0.0), (0.8, 0.5, 0.0), (0.5, 0.5, -quarter()), (0.0, 0.0, 0.0)], by),
            second: turned_up(&[(0.0, 0.0, quarter()), (0.5, 0.5, 0.0), (0.0, 0.5, 0.0)], by),
            about: None, run: 0.8,
        }
    }
    // The tube and its socket, each notched from its end so that both have a
    // corner of three quarters of a turn at one point of the wall.
    fn one_core(by: f64) -> Solid { tube(&[(1.0, -0.3, 1.0), (1.0, 0.3, 0.0)], by) }
    fn one_socket(by: f64) -> Solid { tube(&[(1.0, -0.3, 0.0), (1.6, -0.3, 0.0), (1.6, 0.3, 0.0), (1.0, 0.3, -1.0)], by) }
    fn notched_tube(same: bool, about: [f64; 3]) -> Pose {
        let low = tube(&[(0.8, 0.1, 0.0), (1.8, 0.1, 0.0), (1.8, 0.5, 0.0), (0.8, 0.5, 0.0)], 0.5);
        let high = tube(&[(0.8, -0.5, 0.0), (1.8, -0.5, 0.0), (1.8, 0.1, 0.0), (0.8, 0.1, 0.0)], 0.5);
        let [low, high] = [low, high].map(|t| {
            // From 0.2 before the tube's end to 0.3 past it, whichever way it turns.
            let z = t.vertex_points().map(|(_, q)| q.z).fold(0.0, |m: f64, z| if z.abs() > m.abs() { z } else { m });
            turned(&t, UnitVec3::exact_y(), if z < 0.0 { -0.2 } else { 0.2 })
        });
        let on = Point3::new(1.0 + 0.08_f64.sqrt(), 0.1, 0.0);
        let at = |body: &Solid| {
            let turn = [0.3, -0.3].map(|by| turned(body, UnitVec3::exact_y(), by));
            // Whichever way the sweep turns, the notch's corner to the origin.
            let near = |s: &Solid| s.vertex_points().map(|(_, q)| (q - on).norm()).fold(f64::INFINITY, f64::min);
            let [a, b] = turn;
            println!("    a corner within {:e} or {:e}", near(&a), near(&b));
            shifted(if near(&a) <= near(&b) { &a } else { &b }, [-on.x, -on.y, 0.0])
        };
        Pose { first: at(&less(&one_socket(0.7), if same { &low } else { &high })), second: at(&less(&one_core(0.7), &low)), about: Some(unit(about)), run: 0.6 }
    }
    // A tube with a flat along its axis, at x = 1.15: spiric edges.
    // An elbow and the straight pipe that runs on from it, cut by a plane along
    // both: the flat's outline runs from a spiric into a line, at the origin.
    fn flat_elbow(about: Option<[f64; 3]>, slab: bool) -> Pose {
        let say = |what: &str, got: &Result<BooleanResult<f64>, topo::BooleanError>| if !matches!(got, Ok(BooleanResult::Body(_))) { println!("    {what}: {}", format!("{got:?}").chars().take(330).collect::<String>()) };
        let elbow = one_core(0.5);
        let down = elbow.vertex_points().any(|(_, q)| q.z < -0.1);
        let rod = prism(&[(1.0, -0.3, 1.0), (1.0, 0.3, 0.0)], if down { 0.0 } else { -0.5 }, 0.5);
        let cut = prism(&[(1.15, -1.0, 0.0), (2.0, -1.0, 0.0), (2.0, 1.0, 0.0), (1.15, 1.0, 0.0)], -2.0, 4.0);
        let body = |what: &str, got: Result<BooleanResult<f64>, topo::BooleanError>| {
            say(what, &got);
            match got { Ok(BooleanResult::Body(b)) => Some(b.body), _ => None }
        };
        let whole = body("pipe", topo::union(&elbow, &rod, tol())).expect("a pipe");
        let below = body("flat", topo::subtract(&whole, &cut, tol())).expect("a flat");
        let by = [-1.15, -(0.09_f64 - 0.0225).sqrt(), 0.0];
        for s in [&below] {
            println!("    {:?}", s.vertex_points().map(|(_, q)| [q.x + by[0], q.y + by[1], q.z].map(|x| (x * 1e4).round() / 1e4)).collect::<Vec<_>>());
        }
        let slab_body = prism(&[(1.15, -0.5, 0.0), (1.6, -0.5, 0.0), (1.6, 0.5, 0.0), (1.15, 0.5, 0.0)], -0.3, 0.6);
        Pose { first: shifted(&below, by), second: if slab { shifted(&slab_body, by) } else { turned(&shifted(&below, by), UnitVec3::exact_y(), PI) }, about: about.map(unit), run: 0.6 }
    }
    // Lofts either side of a spline wall, each notched to a corner on it.
    fn notched_lofts(m: [f64; 3], same: bool) -> Pose {
        let left = m.map(|m| [(-0.6, -0.4), (m, -0.4), (m, 0.4), (-0.6, 0.4)]);
        let right = m.map(|m| [(m, -0.4), (0.6, -0.4), (0.6, 0.4), (m, 0.4)]);
        let cut = |y: f64| prism(&[(-0.3, y, 0.0), (0.3, y, 0.0), (0.3, y + 0.6, 0.0), (-0.3, y + 0.6, 0.0)], -1.0, 1.0);
        let (a, b) = (lofted(left, [-0.4, 0.0, 0.4]), lofted(right, [-0.4, 0.0, 0.4]));
        let mut pose = beside(less(&a, &cut(0.0)), less(&b, &cut(if same { 0.0 } else { -0.6 })));
        pose.run = 0.6;
        pose
    }
    const LEVEL: [f64; 3] = [-0.4, 0.0, 0.4];
    const UP: [f64; 3] = [0.0, 0.3, 0.6];
    vec![
        ("blocks at a corner", || {
            end_to_end(
                &[
                    (0.0, 0.0, 0.0),
                    (1.0, 0.0, 0.0),
                    (1.0, 1.0, 0.0),
                    (0.0, 1.0, 0.0),
                ],
                1.5,
            )
        }),
        ("blocks at a side", || {
            end_to_end(
                &[
                    (-0.5, 0.0, 0.0),
                    (0.4, 0.0, 0.0),
                    (0.4, 0.5, 0.0),
                    (-0.5, 0.5, 0.0),
                ],
                0.75,
            )
        }),
        ("blocks at a reflex corner", || {
            let l = [
                (-0.5, -0.5, 0.0),
                (0.5, -0.5, 0.0),
                (0.5, 0.0, 0.0),
                (0.0, 0.0, 0.0),
                (0.0, 0.5, 0.0),
                (-0.5, 0.5, 0.0),
            ];
            end_to_end(&l, 0.75)
        }),
        ("walls, planar", || beside(left(), right())),
        ("walls, drilled", || {
            beside(drilled(&left()), drilled(&right()))
        }),
        ("walls, one drilled", || beside(drilled(&left()), right())),
        ("cylinder on a plane", || beside(left(), round())),
        ("cylinder on a cylinder", || {
            beside(turned(&round(), UnitVec3::exact_y(), PI), round())
        }),
        ("cylinder in its socket", || beside(socket(), round())),
        ("topped cylinder in its socket", || {
            let at = [0.0, 0.0, 0.1];
            let [a, b] = [socket(), round()].map(|wall| shifted(&topped(&wall), at));
            beside(a, b)
        }),
        ("topped cylinder in its socket, at the top", || {
            beside(topped(&socket()), topped(&round()))
        }),
        ("topped cylinder on a plane, at the top", || {
            beside(topped(&left()), topped(&round()))
        }),
        ("cone in its socket", || cone_socket(0.45)),
        ("cone in its socket, at its wide end", || cone_socket(0.0)),
        ("cone in its socket, at its narrow end", || cone_socket(1.0)),
        ("cone on a plane", || cone_plane(0.45)),
        ("cone on a plane, at its wide end", || cone_plane(0.0)),
        ("cone on a plane, at its narrow end", || cone_plane(1.0)),
        ("bars, half round", || {
            end_to_end(&[(0.4972, 0.0, 1.0), (-0.1778, 0.0, 0.0)], 0.6)
        }),
        ("bars, a shaft with a flat, one arc", || {
            end_to_end(&flat_shaft(0.3, 1), 0.8)
        }),
        ("bars, a shaft with a flat, two arcs", || {
            end_to_end(&flat_shaft(0.3, 2), 0.8)
        }),
        ("bars, a shaft with a flat, at its arc's end", || {
            let section = flat_shaft(0.3, 1);
            let (x, ..) = section[0];
            let at: Vec<_> = section.iter().map(|&(u, v, b)| (u - x, v, b)).collect();
            end_to_end(&at, 1.0)
        }),
        ("bars, half round with a corner on the flat", || {
            end_to_end(
                &[(0.4972, 0.0, 1.0), (-0.1778, 0.0, 0.0), (0.0, 0.0, 0.0)],
                0.6,
            )
        }),
        ("bars, half elliptic", || {
            // A rod of radius 0.3 cut askew, its flat half laid on y = 0.
            let half = prism(&[(0.35, 0.0, 1.0), (-0.25, 0.0, 0.0)], -1.0, 2.0);
            let [first, second] = parted(&half, [-0.4, 0.0, 1.0]);
            Pose {
                first,
                second,
                about: Some(unit([1.0, 0.0, 0.4])),
                run: 0.4,
            }
        }),
        ("bars, a spline barrel at its rim's vertex", || {
            let wall = topo::test_support::straight_barrel();
            let at = wall.eval(0.2, 0.0);
            foot_to_foot(&barrel((0.2, 0.7), [at.x, at.y]), None, 2.1)
        }),
        ("discs at the rim", || {
            end_to_end(&[(0.0, 0.0, 1.0), (1.0, 0.0, 1.0)], 1.0)
        }),
        ("stadiums at the end of an arc", || {
            let quarter = (PI / 8.0).tan();
            end_to_end(
                &[
                    (0.0, 0.0, 0.0),
                    (0.0, -0.5, 0.0),
                    (0.5, -0.5, 0.0),
                    (0.5, 0.5, quarter),
                ],
                0.75,
            )
        }),
        ("a rod cut askew, one way", || {
            rod([-0.3, 0.0, 1.0], [0.0, 1.0, 0.0])
        }),
        ("a rod cut askew, the other", || {
            rod([0.0, -0.4, 1.0], [0.0, 1.0, 0.4])
        }),
        ("a rod cut askew, both ways", || {
            rod([0.3, -0.4, 1.0], [0.0, 1.0, 0.4])
        }),
        ("lofts at a spline edge", || {
            spline_sided([0.1, 0.0, 0.1], [0.6; 3], LEVEL)
        }),
        ("lofts at a spline edge, bent out", || {
            spline_sided([-0.1, 0.0, -0.1], [0.6; 3], LEVEL)
        }),
        ("lofts at a spline edge's end", || {
            spline_sided([0.0, 0.05, 0.2], [0.6; 3], UP)
        }),
        ("lofts between two spline edges", || {
            spline_sided([0.1, 0.0, 0.1], [0.3, 0.8, 0.3], LEVEL)
        }),
        ("lofts at a straight edge, a spline round it", || {
            spline_sided([0.0; 3], [0.2, 1.0, 0.2], LEVEL)
        }),
        ("lofts on a spline wall", || {
            spline_wall([0.1, 0.0, 0.1], LEVEL)
        }),
        ("lofts on a spline wall, at its end", || {
            spline_wall([0.0, 0.05, 0.2], UP)
        }),
        ("apex, whole", || spike(None)),
        ("apex, a part over half a turn", || spike(Some(4.0))),
        ("apex, a part", || spike(Some(2.0))),
        ("pole, whole", || pole(None)),
        ("pole, a part over half a turn", || pole(Some(4.0))),
        ("flat elbow, its other part, about y", || flat_elbow(Some([0.0, 1.0, 0.0]), false)),
        ("flat elbow, its other part, about z", || flat_elbow(Some([0.0, 0.0, 1.0]), false)),
        ("flat elbow, a slab", || flat_elbow(Some([0.0, 0.0, 1.0]), true)),
        ("notched tube, alike, about y", || notched_tube(true, [0.0, 1.0, 0.0])),
        ("notched tube, alike, about z", || notched_tube(true, [0.0, 0.0, 1.0])),
        ("notched tube, across, about y", || notched_tube(false, [0.0, 1.0, 0.0])),
        ("notched tube, across, about z", || notched_tube(false, [0.0, 0.0, 1.0])),
        ("notched lofts, alike", || notched_lofts([0.1, 0.0, 0.1], true)),
        ("notched lofts, across", || notched_lofts([0.1, 0.0, 0.1], false)),
        ("new tube in its socket, about y", || in_tube(0.6, [0.0, 1.0, 0.0])),
        ("new tube in its socket, about z", || in_tube(0.6, [0.0, 0.0, 1.0])),
        ("new tube in its socket, about both", || in_tube(2.5, [0.0, 1.0, 1.0])),
        ("new tube cut along its axis, about y", || cut_tube(0.4, [0.0, 1.0, 0.0], false)),
        ("new tube cut along its axis, across", || cut_tube(0.4, [(0.4_f64).cos(), 0.0, -(0.4_f64).sin()], false)),
        ("new tube cut along its axis, back", || cut_tube(-0.3, [0.0, 1.0, 0.0], false)),
        ("new curved slits' tips", || foot_to_foot(&curved_slit(true), None, 0.6)),
        ("new curved slits' tips, turned", || foot_to_foot(&curved_slit(false), None, 0.6)),
        ("new curved slit over a corner", || Pose { first: prism(&[(0.0, 0.0, 0.0), (0.4, 0.0, 0.0), (0.4, 0.4, 0.0), (0.0, 0.4, 0.0)], -0.4, 0.4), second: curved_slit(true), about: None, run: 0.6 }),
        ("new curved slit over a straight one", || Pose { first: turned(&slit_block(), UnitVec3::exact_x(), PI), second: curved_slit(true), about: None, run: 0.6 }),
        ("new lofts on a narrow foot, 1e-4", || spline_sided([0.0; 3], [1e-4, 0.3, 0.6], UP)),
        ("new lofts on a narrow foot, 1e-5", || spline_sided([0.0; 3], [1e-5, 0.05, 0.6], UP)),
        ("new lofts on a narrow foot, bent", || spline_sided([0.0, 0.02, 0.1], [1e-4, 0.3, 0.6], UP)),
        ("slits' tips", || foot_to_foot(&slit_block(), None, 0.6)),
        ("slits' tips, one turned", || {
            let mut pose = foot_to_foot(&slit_block(), None, 0.6);
            pose.first = turned(&pose.first, UnitVec3::exact_z(), FRAC_PI_2);
            pose
        }),
        ("slits' tips, one turned back", || {
            let mut pose = foot_to_foot(&slit_block(), None, 0.6);
            pose.first = turned(&pose.first, UnitVec3::exact_z(), PI);
            pose
        }),
        ("a slit's tip over a corner", || Pose {
            first: prism(
                &[
                    (0.0, 0.0, 0.0),
                    (0.4, 0.0, 0.0),
                    (0.4, 0.4, 0.0),
                    (0.0, 0.4, 0.0),
                ],
                -0.4,
                0.4,
            ),
            second: slit_block(),
            about: None,
            run: 0.6,
        }),
    ]
}

/// The two gathered, the second leaning by `lean`.
fn gathered(pose: &Pose, about: UnitVec3<f64>, lean: f64, swapped: bool) -> Option<Solid> {
    let by = RigidMotion::rotation(about, lean).expect("a turn");
    let mut both = topo::Assembled::<f64>::new();
    let mut pair = [(&pose.first, None), (&pose.second, Some(by))];
    if swapped {
        pair.reverse();
    }
    for (solid, by) in pair {
        both.graft_finished(solid, by, tol()).ok()?;
    }
    Some(topo::finish_assembled(both, tol()).ok()?.body)
}

/// The class of each of the tool's edges at a crossing, by verb; `None` where
/// the Boolean refuses.
fn classes(both: &Solid, tool: &Solid, verb: usize) -> Option<Vec<SideCode>> {
    let (made, of) = match verb {
        0 => (topo::subtract(both, tool, tol()), topo::Operand::B),
        1 => (topo::subtract(tool, both, tol()), topo::Operand::A),
        2 => (topo::union(both, tool, tol()), topo::Operand::B),
        _ => (topo::intersect(both, tool, tol()), topo::Operand::B),
    };
    if let Err(why) = &made && std::env::var_os("WHY").is_some() {
        let why = format!("{why:?}");
        println!("    WHY {}", why.chars().take(260).collect::<String>());
    }
    let made = match made.ok()? {
        BooleanResult::Body(made) => made,
        BooleanResult::Empty => return Some(Vec::new()),
    };
    let rows = made.naming.edge_classes.iter().filter(|c| c.operand == of);
    let mut classes: Vec<_> = rows.map(|c| c.class).collect();
    classes.sort();
    Some(classes)
}

/// Red where a reference's side of the other solid's face is read at the long
/// edge's distance, or past how far a face runs.
fn main() {
    let env = |name: &str, or: u64| {
        std::env::var(name).map_or(or, |v| v.parse().expect("a whole number"))
    };
    let picked = std::env::var("DRAW_POSE").unwrap_or_default();
    let (seed, draws) = (env("DRAW_SEED", 1), env("DRAWS", 4));
    let eps = tol().eps();
    let (mut other, mut compared) = (0, 0);
    println!(
        "pose | classed otherwise | both build | the leaning alone refuses | the flush refuse"
    );
    let picks = |name: &str| {
        let slow = name.starts_with("lofts") || name.contains("spline barrel");
        name.starts_with(&picked) && !(picked.is_empty() && slow)
    };
    for (name, pose) in poses().into_iter().filter(|(name, _)| picks(name)) {
        let Ok(pose) = std::panic::catch_unwind(pose) else {
            println!("{name} | not built");
            continue;
        };
        let mut state = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1;
        let mut draw = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            f64::from(u32::try_from(state >> 33).expect("31 bits")) / f64::from(1_u32 << 31)
        };
        let [mut differ, mut built, mut lost, mut flushless] = [0_u32; 4];
        for k in 0..draws {
            let at = TAU * draw();
            let about = pose
                .about
                .unwrap_or_else(|| unit([at.cos(), at.sin(), 0.0]));
            let share = [0.3, 0.6, 0.9][(k % 3) as usize] * if draw() < 0.5 { 1.0 } else { -1.0 };
            let lean = share * eps / pose.run;
            let (bearing, tilt, spin) = (TAU * draw(), (2.0 * draw() - 1.0).asin(), TAU * draw());
            let swapped = draw() < 0.5;
            let tool = prism(
                &[(-30.0, 0.0, 0.0), (30.0, 0.0, 0.0), (0.0, 30.0, 0.0)],
                0.0,
                20.0,
            );
            let tool = turned(&tool, UnitVec3::exact_x(), spin);
            let tool = turned(&tool, UnitVec3::exact_y(), -tilt);
            let tool = turned(&tool, UnitVec3::exact_z(), bearing);
            let bodies = [0.0, lean].map(|lean| gathered(&pose, about, lean, swapped));
            let [Some(flush), Some(leant)] = bodies else {
                flushless += 4;
                continue;
            };
            for verb in 0..4 {
                match (classes(&flush, &tool, verb), classes(&leant, &tool, verb)) {
                    (None, _) => flushless += 1,
                    (Some(_), None) => lost += 1,
                    (Some(flush), Some(leant)) => {
                        built += 1;
                        if flush != leant {
                            differ += 1;
                            println!("  {name}: draw {k}, verb {verb}, lean {share} ε");
                        }
                    }
                }
            }
        }
        let runs: Vec<_> = topo::link::ZZ_RUNS.iter().map(|n| n.swap(0, std::sync::atomic::Ordering::Relaxed)).collect();
        println!("{name} | {differ} | {built} | {lost} | {flushless} | both unknown {}, one unknown and the other not holding {}, one unknown {}, rest {} | runs known, not: {:?}", runs[0], runs[1], runs[2], runs[3], topo::star::run::ZZ_ASKED.iter().map(|n| n.swap(0, std::sync::atomic::Ordering::Relaxed)).collect::<Vec<_>>());
        other += differ;
        compared += built;
    }
    assert!(compared > 0, "a pose that builds over both");
    println!("{other} otherwise of {compared}");
}
