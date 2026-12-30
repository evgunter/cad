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
#![allow(warnings, clippy::all, clippy::expect_used, clippy::panic, clippy::print_stdout)]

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
    let made = match made.ok()? {
        BooleanResult::Body(made) => made,
        BooleanResult::Empty => return Some(Vec::new()),
    };
    let rows = made.naming.edge_classes.iter().filter(|c| c.operand == of);
    let mut classes: Vec<_> = rows.map(|c| c.class).collect();
    classes.sort();
    Some(classes)
}


use std::sync::atomic::Ordering::Relaxed;
use topo::rv;

fn corner(tangents: [f64; 2], turns: [f64; 2], reach: f64) -> Vec<(f64, f64, f64)> {
    let at = |d: f64, r: f64| (r * d.to_radians().cos(), r * d.to_radians().sin());
    let bulge = |t: f64| (t.to_radians() / 4.0).tan();
    let ends = [tangents[0] + turns[0] / 2.0, tangents[1] - turns[1] / 2.0];
    let p = |(x, y): (f64, f64), b| (x, y, b);
    let mut out = vec![p((0.0, 0.0), bulge(turns[0])), p(at(ends[0], reach), 0.0)];
    if ends[1] - ends[0] >= 80.0 { out.push(p(at(0.5 * (ends[0] + ends[1]), 1.1 * reach), 0.0)); }
    out.push(p(at(ends[1], reach), bulge(turns[1])));
    out
}


/// A block whose foot at z = 0 has a trench of pieces that touch at the
/// origin: `through` is a piece with an edge through it (its curvature), if
/// any, and `corners` ones with a corner there.
fn pinched(corners: &[Vec<(f64, f64, f64)>], through: Option<f64>, side: f64) -> Option<Solid> {
    let tall = |k: usize| 0.13 + 0.05 * k as f64;
    let mut pieces: Vec<Solid> = Vec::new();
    if let Some(bend) = through {
        let half = 0.3_f64;
        let sin = half * bend.abs();
        let rise = if bend == 0.0 { 0.0 } else { (1.0 - (1.0 - sin * sin).sqrt()) / bend };
        let bulge = (sin.asin() / 2.0).tan() * bend.signum();
        pieces.push(prism(&[(-half, rise, bulge), (half, rise, 0.0), (half, 0.33, 0.0), (-half, 0.33, 0.0)], 0.0, 0.1));
    }
    for (k, c) in corners.iter().enumerate() { pieces.push(prism(c, 0.0, tall(k))); }
    let mut pieces = pieces.into_iter();
    let mut tool = pieces.next()?;
    let say = |k: &str, e: topo::BooleanError| if env("WHY", 0) == 1 { println!("  {k}: {:?}", e.kind()) };
    for p in pieces {
        tool = match topo::union(&tool, &p, tol()) { Ok(BooleanResult::Body(b)) => b.body, Err(e) => { say("unite", e); return None }, _ => return None };
    }
    let block = prism(&[(-side, -0.8 * side, 0.0), (1.2 * side, -0.8 * side, 0.0), (1.2 * side, side, 0.0), (-side, side, 0.0)], 0.0, 0.4);
    match topo::subtract(&block, &tool, tol()) { Ok(BooleanResult::Body(b)) => Some(b.body), Err(e) => { say("cut", e); None }, _ => None }
}

fn env(name: &str, or: u64) -> u64 { std::env::var(name).map_or(or, |v| v.parse().unwrap()) }

struct Rng(u64);
impl Rng {
    fn f(&mut self) -> f64 {
        self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17;
        f64::from(u32::try_from(self.0 >> 33).unwrap()) / f64::from(1_u32 << 31)
    }
    fn of(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.f() }
}

/// Corners about the origin, disjoint: `n` of them, each with straight or bent
/// edges, `kind` 0 straight, 1 mild arcs, 2 strongly bent, 3 shallow (one next to the other).
fn draw_corners(r: &mut Rng, n: usize, kind: u64) -> Vec<Vec<(f64, f64, f64)>> {
    let start = r.of(0.0, 360.0);
    let mut at = start;
    let room = 360.0 / n as f64;
    let mut out = Vec::new();
    for k in 0..n {
        let bend: f64 = match kind { 0 | 3 => 0.0, 1 => 40.0, _ => 120.0 };
        let (gap, wide) = if kind == 3 { (if k == 0 { 0.02 } else { r.of(5.0, 60.0) }, r.of(20.0, 80.0)) }
            else { (r.of(8.0, room * 0.35), r.of(20.0, room * 0.55)) };
        let t = [at + gap, at + gap + wide];
        // Bends that keep the corner simple: each edge's chord inside.
        let turns = [r.of(0.0, bend.min(wide)), r.of(0.0, bend.min(wide))];
        let turns = if r.f() < 0.5 { turns } else { [-turns[0].min(gap), -turns[1].min(gap)] };
        let turns = if r.f() < 0.3 { [turns[0], 0.0] } else { turns };
        out.push(corner(t, turns, r.of(0.03, 0.35)));
        at += room;
    }
    out
}

fn tied() {
    let (seed, draws, kind, count) = (env("SEED", 1), env("DRAWS", 10), env("KIND", 0), env("N", 2) as usize);
    let turn_all = env("TURN", 0) == 1;
    let eps = tol().eps();
    let mut r = Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
    let mut t = std::collections::BTreeMap::<String, u32>::new();
    let start = std::time::Instant::now();
    let mut k = 0;
    while k < draws && start.elapsed().as_secs() < env("SECS", 100) {
        k += 1;
        let through = (env("THROUGH", 1) == 1).then(|| if kind == 0 || kind == 3 { 0.0 } else { r.of(-2.5, 2.5) });
        // Past an edge through the point, the corners lie under it.
        let corners: Vec<_> = if through.is_some() {
            let room = 180.0 / count as f64;
            (0..count).map(|k| {
                let lo = 180.0 + room * k as f64;
                let gap = if kind == 3 { [0.0, 0.05, 1.0][(r.f() * 3.0) as usize] } else { r.of(5.0, 0.4 * room) };
                let wide = r.of(15.0_f64.min(0.3 * room), 0.55 * room);
                let b: f64 = match kind { 0 | 3 => 0.0, 1 => 40.0, _ => 110.0 };
                let mut t = [r.of(0.0, b.min(wide)), r.of(0.0, b.min(wide))];
                if r.f() < 0.4 { t[0] = 0.0; }
                if r.f() < 0.4 { t = [-t[0].min(gap), -t[1].min(gap)]; }
                corner([lo + gap, lo + gap + wide], t, r.of(0.03, 0.28))
            }).collect()
        } else { draw_corners(&mut r, count, kind) };
        rv::set(0);
        let made = std::panic::catch_unwind(|| pinched(&corners, through, 0.4)).ok().flatten();
        let Some(second) = made else { *t.entry("unbuilt".into()).or_default() += 1; continue };
        let first = if r.f() < 0.5 { turned(&second, UnitVec3::exact_x(), PI) }
            else { prism(&[(-0.4, -0.3, 0.0), (0.45, -0.3, 0.0), (0.45, 0.35, 0.0), (-0.4, 0.35, 0.0)], -0.3, 0.3) };
        let at = TAU * r.f();
        let about = unit([at.cos(), at.sin(), 0.0]);
        let share = [0.3, 0.6, 0.9][(k % 3) as usize] * if r.f() < 0.5 { 1.0 } else { -1.0 };
        let lean = share * eps / 0.6;
        let (bearing, tilt, spin) = (TAU * r.f(), (r.of(-0.4, 0.4)).asin(), TAU * r.f());
        let swapped = r.f() < 0.5;
        let any = |r: &mut Rng| (unit([r.of(-1.0, 1.0), r.of(-1.0, 1.0), 1.0]), r.of(0.3, 3.0));
        let by = any(&mut r);
        let place = |s: &Solid| if turn_all { turned(s, by.0, by.1) } else { s.clone() };
        let tool = prism(&[(-30.0, 0.0, 0.0), (30.0, 0.0, 0.0), (0.0, 30.0, 0.0)], 0.0, 20.0);
        let tool = turned(&tool, UnitVec3::exact_x(), spin);
        let tool = turned(&tool, UnitVec3::exact_y(), -tilt);
        let tool = place(&turned(&tool, UnitVec3::exact_z(), bearing));
        let pose = Pose { first, second, about: None, run: 0.6 };
        let bodies = [0.0, lean].map(|lean| gathered(&pose, about, lean, swapped).map(|b| place(&b)));
        let [Some(flush), Some(leant)] = bodies else { *t.entry("ungathered".into()).or_default() += 1; continue };
        for verb in 0..4 {
            let mut run = |mode: u32, on: &Solid| {
                rv::set(mode);
                let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| classes(on, &tool, verb)));
                rv::set(0);
                got.unwrap_or(None)
            };
            let [fm, lm, fh, lh] = [run(rv::MAIN, &flush), run(rv::MAIN, &leant), run(rv::CHECK, &flush), run(rv::CHECK, &leant)];
            let say = |f: &Option<Vec<SideCode>>, l: &Option<Vec<SideCode>>| match (f, l) {
                (None, None) => "refuse both", (None, _) => "flush refuses", (_, None) => "LOST",
                (Some(a), Some(b)) if a == b => "same", _ => "DIFFER" };
            let flushes = if fm == fh { "" } else { " | FLUSH main!=here" };
            let key = format!("main {} | here {}{flushes}", say(&fm, &lm), say(&fh, &lh));
            if key.contains("DIFFER") || key.contains("FLUSH") { println!("  draw {k} verb {verb} lean {share}: {key}: {fm:?} {lm:?} {fh:?} {lh:?}"); }
            *t.entry(key).or_default() += 1;
        }
    }
    let long = rv::LONG.lock().unwrap();
    println!("kind {kind} n {count} turn {turn_all} seed {seed}: {k} draws {:?}s", start.elapsed().as_secs());
    for (k, n) in &t { println!("  {n:4} {k}"); }
    println!("  refused {} passed {} bounded {} none {} checked {} long {}", rv::REFUSED.load(Relaxed), rv::PASSED.load(Relaxed), rv::BOUNDED.load(Relaxed), rv::BOUNDEDNONE.load(Relaxed), rv::CHECKED.load(Relaxed), long.len());
    let mut uniq: Vec<_> = long.iter().collect(); uniq.sort(); uniq.dedup();
    for l in uniq.iter().take(14) { println!("    {l}"); }
}

/// The poses of the draw, main against here.
fn poses_main_here() {
    let picked = std::env::var("DRAW_POSE").unwrap_or_default();
    let mut r = Rng(env("SEED", 1).wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
    let start = std::time::Instant::now();
    let mut t = std::collections::BTreeMap::<String, u32>::new();
    let eps = tol().eps();
    while start.elapsed().as_secs() < env("SECS", 100) {
        for (name, pose) in poses() {
            if name.contains("spline barrel") || name.starts_with("lofts") || !name.starts_with(&picked) { continue }
            if start.elapsed().as_secs() >= env("SECS", 100) { break }
            let Ok(pose) = std::panic::catch_unwind(pose) else { continue };
            let at = TAU * r.f();
            let about = pose.about.unwrap_or_else(|| unit([at.cos(), at.sin(), 0.0]));
            let lean = r.of(-0.9, 0.9) * eps / pose.run;
            let (bearing, tilt, spin) = (TAU * r.f(), (r.of(-1.0, 1.0)).asin(), TAU * r.f());
            let by = (unit([r.of(-1.0, 1.0), r.of(-1.0, 1.0), 1.0]), r.of(0.3, 3.0));
            let place = |s: &Solid| turned(s, by.0, by.1);
            let tool = prism(&[(-30.0, 0.0, 0.0), (30.0, 0.0, 0.0), (0.0, 30.0, 0.0)], 0.0, 20.0);
            let tool = turned(&tool, UnitVec3::exact_x(), spin);
            let tool = turned(&tool, UnitVec3::exact_y(), -tilt);
            let tool = place(&turned(&tool, UnitVec3::exact_z(), bearing));
            let [Some(flush), Some(leant)] = [0.0, lean].map(|l| gathered(&pose, about, l, false).map(|b| place(&b))) else { continue };
            for verb in 0..2 {
                let run = |mode: u32, on: &Solid| { rv::set(mode);
                    let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| classes(on, &tool, verb))).unwrap_or(None); rv::set(0); got };
                let [fm, lm, fh, lh] = [run(rv::MAIN, &flush), run(rv::MAIN, &leant), run(0, &flush), run(0, &leant)];
                let a = if fm == fh && lm == lh { "main = here" } else { "main != here" };
                let b = match (&fh, &lh) { (Some(a), Some(b)) => if a == b { "same as flush" } else { "DIFFERS from flush" }, (Some(_), None) => "leant refuses", _ => "flush refuses" };
                if a == "main != here" || b.contains("DIFF") { println!("  {name} verb {verb}: {fm:?} {lm:?} {fh:?} {lh:?}"); }
                *t.entry(format!("{a}, {b}")).or_default() += 1;
            }
        }
    }
    for (k, n) in &t { println!("  {n:4} {k}"); }
    println!("  refused {}", rv::REFUSED.load(Relaxed));
}

fn boxes() { rv::boxes() }

fn raise(c: &[(f64, f64, f64)], z: (f64, f64)) -> Solid { prism(c, z.0, z.1 - z.0) }

/// A slab under pieces that touch at the point, and a corner into it.
fn pairs() {
    let (seed, kind, count) = (env("SEED", 1), env("KIND", 0), env("N", 1) as usize);
    let mut r = Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
    let mut t = std::collections::BTreeMap::<String, u32>::new();
    let start = std::time::Instant::now();
    let mut n = 0;
    while start.elapsed().as_secs() < env("SECS", 80) {
        n += 1;
        let bend = if kind == 0 || kind == 3 { 0.0 } else { r.of(0.05, 0.9) };
        let half = 0.9_f64; let sin: f64 = half * bend;
        let rise = if bend == 0.0 { 0.0 } else { (1.0 - (1.0 - sin * sin).sqrt()) / bend };
        let thr = prism(&[(-half, rise, (sin.asin() / 2.0).tan()), (half, rise, 0.0), (half, 1.2, 0.0), (-half, 1.2, 0.0)], 1.0, 1.0);
        let room = 180.0 / count as f64;
        let mut over = Some(thr);
        for k in 0..count {
            let lo = 180.0 + room * k as f64;
            let gap = if kind == 3 { [0.0, 0.05, 1.0][(r.f() * 3.0) as usize] } else { r.of(3.0, 0.4 * room) };
            let wide = r.of(15.0_f64.min(0.3 * room), 0.55 * room);
            let b: f64 = match kind { 0 | 3 => 0.0, 1 => 40.0, _ => 140.0 };
            let mut tr = [r.of(0.0, b.min(wide)), r.of(0.0, b.min(wide))];
            if r.f() < 0.4 { tr[0] = 0.0; }
            if r.f() < 0.4 { tr = [-tr[0].min(2.0 * gap), -tr[1].min(2.0 * gap)]; }
            let c = corner([lo + gap, lo + gap + wide], tr, r.of(0.02, 0.5));
            over = over.and_then(|o| match topo::union(&o, &prism(&c, 1.0, 1.0 + 0.1 * k as f64), tol()) { Ok(BooleanResult::Body(b)) => Some(b.body), _ => None });
        }
        let Some(over) = over else { *t.entry("no over".into()).or_default() += 1; continue };
        let slab = prism(&[(-0.6, -0.55, 0.0), (0.6, -0.55, 0.0), (0.6, 0.6, 0.0), (-0.6, 0.6, 0.0)], 0.0, 1.0);
        let Ok(BooleanResult::Body(a)) = topo::union(&over, &slab, tol()) else { *t.entry("no a".into()).or_default() += 1; continue };
        let a = a.body;
        let from = r.of(0.0, 360.0); let wide = r.of(20.0, 170.0);
        let bt = if kind == 0 || kind == 3 { [0.0; 2] } else { [r.of(-10.0, 10.0), r.of(-10.0, 10.0)] };
        let z = if r.f() < 0.7 { (0.4, 1.0) } else { (0.4, 1.6) };
        let b = raise(&corner([from, from + wide], bt, r.of(0.1, 0.5)), z);
        // Lean b by a share of the band about an axis in the top's plane.
        let at = TAU * r.f();
        let lean = r.of(-0.9, 0.9) * tol().eps() / 0.55;
        let up = |b: &Solid, l: f64| shifted(&turned(&shifted(b, [0.0, 0.0, -1.0]), unit([at.cos(), at.sin(), 0.0]), l), [0.0, 0.0, 1.0]);
        let bl = up(&b, lean);
        let by = (unit([r.of(-1.0, 1.0), r.of(-1.0, 1.0), 1.0]), r.of(0.3, 3.0));
        let pairs = [(a.clone(), b.clone()), (a.clone(), bl.clone()), (turned(&a, by.0, by.1), turned(&b, by.0, by.1)), (turned(&a, by.0, by.1), turned(&bl, by.0, by.1))];
        let vol = |s: &Solid| topo::mass_properties_structural(s, tol()).map_or(f64::NAN, |m| m.volume);
        let (va, vb) = (vol(&a), vol(&b));
        let mut rows = Vec::new();
        for (a, b) in &pairs {
            for mode in [rv::MAIN, rv::CHECK] {
                rv::set(mode);
                let said: Vec<Result<f64, String>> = (0..3).map(|k| {
                    let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match k { 0 => topo::union(a, b, tol()), 1 => topo::intersect(b, a, tol()), _ => topo::subtract(b, a, tol()) }));
                    match got { Ok(Ok(BooleanResult::Body(b))) => Ok(vol(&b.body)), Ok(Ok(BooleanResult::Empty)) => Ok(0.0), Ok(Err(e)) => Err(format!("{:?}", e.kind())), Err(_) => Err("PANIC".into()) }
                }).collect();
                rows.push(said);
            }
        }
        rv::set(0);
        // Every built answer must agree with every other: union = va + vb - both etc.
        let boths: Vec<f64> = rows.iter().flat_map(|s| s.iter().enumerate().filter_map(|(k, v)| v.as_ref().ok().map(|v| match k { 0 => va + vb - v, 1 => *v, _ => vb - v }))).collect();
        let wrong = boths.iter().any(|x| (x - boths[0]).abs() > 1e-6);
        if wrong { println!("  VOLUMES draw {n}: {boths:?} {rows:?}"); *t.entry("volumes disagree".into()).or_default() += 1; }
        for (p, name) in ["flush", "lean", "flush turned", "lean turned"].iter().enumerate() {
            for k in 0..3 {
                let (m, h, fl) = (&rows[2 * p][k], &rows[2 * p + 1][k], &rows[1][k]);
                let one = |x: &Result<f64, String>| match x { Ok(_) => "builds".to_string(), Err(e) => e.clone() };
                let key = if one(m) == one(h) { format!("same: {}", if m.is_ok() { "builds" } else { "refuses" }) } else { format!("{name}: main {} here {} (flush square here {})", one(m), one(h), one(fl)) };
                *t.entry(key).or_default() += 1;
            }
        }
    }
    println!("kind {kind} n {count} seed {seed}: {n} draws");
    for (k, n) in &t { println!("  {n:4} {k}"); }
    let long = rv::LONG.lock().unwrap();
    println!("  refused {} passed {} bounded {} none {} checked {} long {}", rv::REFUSED.load(Relaxed), rv::PASSED.load(Relaxed), rv::BOUNDED.load(Relaxed), rv::BOUNDEDNONE.load(Relaxed), rv::CHECKED.load(Relaxed), long.len());
    let mut uniq: Vec<_> = long.iter().collect(); uniq.sort(); uniq.dedup();
    for l in uniq.iter().take(14) { println!("    {l}"); }
}

#[test]
fn torus() {
    let mut r = Rng(env("SEED", 1).wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
    let mut t = std::collections::BTreeMap::<String, u32>::new();
    let start = std::time::Instant::now(); let mut n = 0; let mut shown = 0;
    while start.elapsed().as_secs() < env("SECS", 60) {
        n += 1;
        let (big, a) = (1.0, r.of(0.2, 0.45));
        let by = [r.of(0.3, 1.2), PI / 2.0, r.of(1.2, 3.0), r.of(3.2, 6.0)][(r.f() * 4.0) as usize];
        let made = std::panic::catch_unwind(|| {
            let lp = bulge_loop(vec![(Point2::new(big + a, 0.0), 1.0), (Point2::new(big - a, 0.0), 1.0)]);
            let p = Profile::new(SketchPlane::xy(), vec![lp]).validate(tol()).unwrap();
            let axis = RevolveAxis { origin: Point2::new(0.0, 0.0), dir: Vec2::new(0.0, 1.0) };
            finished("elbow", sweep::revolve(&p, axis, Revolution::Partial(by), tol()).unwrap().body.into_body(), tol())
        });
        let Ok(elbow) = made else { *t.entry("no elbow".into()).or_default() += 1; continue };
        let th = if r.f() < 0.5 { [0.0, PI][(r.f() * 2.0) as usize] } else { TAU * r.f() };
        let at = [big + a * th.cos(), a * th.sin(), 0.0];
        // A corner in z = 0 leaving outward of the rim, or anyhow.
        let d = th.to_degrees() + if r.f() < 0.7 { r.of(-85.0, 20.0) } else { r.of(0.0, 360.0) };
        let w = r.of(20.0, 140.0); let l = r.of(0.1, 0.6);
        let (z, tall) = [(0.0, 0.3), (-0.3, 0.3), (-0.3, 0.6)][(r.f() * 3.0) as usize];
        let c = corner([d, d + w], [0.0, 0.0], l);
        let b = shifted(&prism(&c, z, tall), at);
        let dir = (unit([r.of(-1.0, 1.0), r.of(-1.0, 1.0), 1.0]), r.of(0.3, 3.0));
        let turn = r.f() < 0.5;
        let (x, y) = if turn { (turned(&elbow, dir.0, dir.1), turned(&b, dir.0, dir.1)) } else { (elbow, b) };
        for k in 0..3 {
            let mut run = |mode: u32| { rv::set(mode); let was = rv::REFUSED.load(Relaxed);
                let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match k { 0 => topo::union(&x, &y, tol()), 1 => topo::intersect(&x, &y, tol()), _ => topo::subtract(&x, &y, tol()) }));
                rv::set(0);
                (match got { Ok(Ok(BooleanResult::Body(b))) => format!("builds {:.7}", topo::mass_properties_structural(&b.body, tol()).map_or(f64::NAN, |m| m.volume)), Ok(Ok(_)) => "empty".into(), Ok(Err(e)) => format!("{:?}", e.kind()), Err(_) => "PANIC".into() }, rv::REFUSED.load(Relaxed) - was) };
            let ((m, _), (h, passed)) = (run(rv::MAIN), run(0));
            let short = |s: &String| s.split(' ').next().unwrap().to_string();
            let key = format!("{}{}", if m == h { format!("same {}", if short(&m) == "builds" { "builds" } else { "other" }) } else { format!("main {} here {}", short(&m), short(&h)) }, if passed > 0 { ", refused a reference for a run" } else { "" });
            if m != h && shown < 6 { shown += 1; println!("  by {by} a {a} th {th} corner {d} + {w} l {l} z {z} tall {tall} turned {turn} op {k}: {m} | {h}"); }
            *t.entry(key).or_default() += 1;
        }
    }
    println!("{n} draws"); for (k, n) in &t { println!("  {n:4} {k}"); }
}
