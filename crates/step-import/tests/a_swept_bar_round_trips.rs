//! **A bar swept through its bends round-trips through STEP**, whatever
//! straight sides and arcs its section has: a slanted side sweeps a cone,
//! which meets the next side's in a circle about the bend's axis and the
//! next leg's along a ruling both are tangent on.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI, TAU};

use geom_core::{Point2, Point3, RigidMotion, Vec2, Vec3};
use profile::test_support::bulge_loop;
use profile::{Profile, SketchPlane};
use step_import::{InterpretationRefusal, StepImportError};
use sweep::{PathLeg, Revolution, RevolveAxis, path_sweep, revolve};
use topo::{AtRestBody, Body};

use crate::a_bent_pipe_round_trips::{
    Path, askew, bend, faces_of, holds, line, p3, read, round_trip, tol,
};
use crate::common::step_text::Text;

/// A section's corners, counter-clockwise, each with the bulge of the side
/// that leaves it.
type Section = Vec<(Point2<f64>, f64)>;

fn polygon(corners: &[(f64, f64)]) -> Section {
    corners
        .iter()
        .map(|&(x, y)| (Point2::new(x, y), 0.0))
        .collect()
}

/// The regular polygon of `n` sides and circumradius 0.25, a corner at
/// azimuth `turn`.
fn regular(n: u8, turn: f64) -> Section {
    let at = |i: u8| {
        let a = turn + TAU * f64::from(i) / f64::from(n);
        (0.25 * a.cos(), 0.25 * a.sin())
    };
    polygon(&(0..n).map(at).collect::<Vec<_>>())
}

/// A section's area and centroid: its corners' polygon, and the segment
/// each arc adds to it.
fn area_and_centroid(section: &Section) -> (f64, Vec2<f64>) {
    let (mut area, mut moment) = (0.0, Vec2::new(0.0, 0.0));
    for (i, &(p, bulge)) in section.iter().enumerate() {
        let q = section[(i + 1) % section.len()].0;
        let a = 0.5 * (p.x * q.y - q.x * p.y);
        area += a;
        moment = moment + Vec2::new(p.x + q.x, p.y + q.y) * (a / 3.0);
        if bulge != 0.0 {
            let turn = 4.0 * bulge.atan();
            let chord = q - p;
            let r = chord.norm() / (2.0 * (0.5 * turn).sin());
            let out = Vec2::new(chord.y, -chord.x) * chord.norm().recip();
            let mid = Vec2::new(0.5 * (p.x + q.x), 0.5 * (p.y + q.y));
            let centre = mid - out * (r * (0.5 * turn).cos());
            let a = 0.5 * r * r * (turn - turn.sin());
            let off = 4.0 * r * (0.5 * turn).sin().powi(3) / (3.0 * (turn - turn.sin()));
            area += a;
            moment = moment + (centre + out * off) * a;
        }
    }
    (area, moment * area.recip())
}

fn sweep_bar(section: &Section, legs: Path) -> AtRestBody<f64> {
    let profile = Profile::new(SketchPlane::xy(), vec![bulge_loop(section.clone())])
        .validate(tol())
        .expect("the section validates");
    path_sweep(&profile, legs, tol())
        .expect("the bar sweeps")
        .body
}

/// The bar's volume, by Pappus: the section's area by its centroid's path.
fn volume(section: &Section, legs: Path) -> f64 {
    let (area, at) = area_and_centroid(section);
    legs.iter()
        .map(|leg| match leg {
            PathLeg::Line { length } => area * length,
            PathLeg::Turn { axis, angle } => area * (axis.origin.x - at.x).abs() * angle,
        })
        .sum()
}

fn a_bar_comes_back(sections: &[(&str, Section)]) {
    let quarter = FRAC_PI_2;
    let paths: [(&str, Path); 6] = [
        ("one bend", &[bend(1.0, quarter)]),
        ("an s-bend", &[bend(1.0, quarter), bend(-1.0, quarter)]),
        (
            "an s-bend of two rings",
            &[bend(1.0, quarter), bend(-1.3, 0.7)],
        ),
        ("to one side", &[bend(1.0, quarter), bend(3.0, 0.5)]),
        (
            "a straight between",
            &[bend(1.0, quarter), line(0.5), bend(1.0, quarter)],
        ),
        ("straight ends", &[line(0.5), bend(1.0, quarter), line(0.3)]),
    ];
    for (section_name, section) in sections {
        for (path_name, legs) in paths {
            let name = format!("{section_name}, {path_name}");
            let body = sweep_bar(section, legs);
            let back = round_trip(&name, &body, volume(section, legs));
            assert_eq!(faces_of(&back), faces_of(&body), "{name}");
        }
    }
}

/// **A bar of polygon section re-imports**: hexagons with a corner, a side
/// and neither toward the axis, and polygons of other sides, over bends to
/// either side, a straight between and straight ends.
#[test]
fn a_hexagonal_bar_comes_back_as_it_was_swept() {
    a_bar_comes_back(&[
        ("a hexagon", regular(6, 0.0)),
        ("a hexagon turned", regular(6, 0.2)),
        ("a hexagon, flats across", regular(6, PI / 6.0)),
    ]);
}

#[test]
fn a_polygonal_bar_comes_back_as_it_was_swept() {
    let near = |lift: f64| polygon(&[(-0.2, -0.2), (0.2, -0.2 + lift), (0.2, 0.2), (-0.2, 0.2)]);
    a_bar_comes_back(&[
        ("a triangle", regular(3, 0.3)),
        ("a pentagon", regular(5, 0.0)),
        ("a diamond", regular(4, 0.0)),
        ("a side all but square to the axis", near(1e-3)),
        (
            "a side all but along the axis",
            polygon(&[(-0.2, -0.2), (0.2, -0.2), (0.2 + 1e-2, 0.2), (-0.2, 0.2)]),
        ),
        (
            "a notched section",
            polygon(&[
                (-0.2, -0.2),
                (0.2, -0.1),
                (0.0, 0.0),
                (0.1, 0.2),
                (-0.2, 0.1),
            ]),
        ),
    ]);
}

/// Sections of lines and arcs: an arc sweeps a torus, and a sphere where
/// its centre is on the bend's axis.
#[test]
fn a_bar_of_lines_and_arcs_comes_back_as_it_was_swept() {
    let quarter_arc = (PI / 8.0).tan();
    // Centred on the first bend's axis, x = 1.
    let (r, half) = (1.2_f64, 0.15);
    let x = 1.0 - (r * r - half * half).sqrt();
    let on_axis = (0.5 * (half / r).asin()).tan();
    a_bar_comes_back(&[
        (
            "a rounded wedge",
            vec![
                (Point2::new(-0.2, -0.1), 0.0),
                (Point2::new(0.1, -0.2), quarter_arc),
                (Point2::new(0.2, 0.1), 0.0),
            ],
        ),
        (
            "an arc about the bend's axis",
            vec![
                (Point2::new(x, half), on_axis),
                (Point2::new(x, -half), 0.0),
                (Point2::new(0.2, -half), 0.0),
                (Point2::new(0.2, half), 0.0),
            ],
        ),
    ]);
}

/// The circle two cones on one axis cross in serves a revolve as it does a
/// bend.
#[test]
fn a_revolved_ring_of_hexagonal_section_comes_back() {
    let section = regular(6, 0.2);
    let profile = Profile::new(SketchPlane::xy(), vec![bulge_loop(section.clone())])
        .validate(tol())
        .unwrap();
    let axis = RevolveAxis {
        origin: Point2::new(1.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    let body = revolve(&profile, axis, Revolution::Full, tol())
        .expect("the ring revolves")
        .body;
    let want = volume(&section, &[bend(1.0, TAU)]);
    let back = round_trip("the ring", &body, want);
    assert_eq!(faces_of(&back), faces_of(&body));
}

/// One leg of a bar written as a file: straight on, or turned about the
/// line of the leg's start section through `at` along azimuth `along`,
/// both in the section's own axes.
#[derive(Clone, Copy)]
enum Leg {
    Straight(f64),
    Turn {
        at: (f64, f64),
        along: f64,
        angle: f64,
    },
}

/// What one wall of a written bar is stated off its true place by.
#[derive(Clone, Copy, Default)]
struct Off {
    leg: usize,
    side: usize,
    /// Outward at the leg's start (mm).
    out: f64,
    /// Turned about the bar's direction there (radians).
    lean: f64,
    /// Whether a flat wall's chart is turned off the bar's direction.
    askew: bool,
}

/// **A bar of polygon section along any chain of legs, as a file states
/// it** (mm), and its volume in m³.
fn written(
    start: RigidMotion<f64>,
    section: &[(f64, f64)],
    legs: &[Leg],
    off: Off,
) -> (String, f64) {
    let o = Point3::origin();
    let (mut c, mut u, mut w) = (start.origin() - o, start.u().get(), start.w().get());
    let mut t = Text::default();
    let sides = section.len();
    let place = |c: Vec3<f64>, u: Vec3<f64>, w: Vec3<f64>| {
        let v = w.cross(u);
        section
            .iter()
            .map(|&(x, y)| c + u * x + v * y)
            .collect::<Vec<_>>()
    };
    let station = |t: &mut Text, at: &[Vec3<f64>]| {
        let vertices: Vec<_> = at.iter().map(|&p| t.vertex(p3(p))).collect();
        let edges: Vec<_> = (0..sides)
            .map(|i| {
                let j = (i + 1) % sides;
                let l = t.line(p3(at[i]), p3((at[j] - at[i]).normalize()));
                t.edge(vertices[i], vertices[j], l)
            })
            .collect();
        (vertices, edges)
    };
    let (area, centroid) = area_and_centroid(&polygon(section));
    let mut near = place(c, u, w);
    let mut ring = station(&mut t, &near);
    let first = (t.frame(p3(c), p3(w), p3(u)), ring.1.clone());
    let mut path = 0.0;
    let mut faces = Vec::new();
    for (l, &leg) in legs.iter().enumerate() {
        let v = w.cross(u);
        let was = (near.clone(), ring, w);
        // The turn's axis, a point and a direction.
        let mut about = None;
        match leg {
            Leg::Straight(length) => {
                c = c + w * length;
                path += length;
            }
            Leg::Turn { at, along, angle } => {
                let on = c + u * at.0 + v * at.1;
                let line = u * along.cos() + v * along.sin();
                let middle = c + u * centroid.x + v * centroid.y;
                let out = |p: Vec3<f64>| (p - on) - line * (p - on).dot(line);
                // The turn carries the section on along `w`.
                let a = if line.cross(out(middle)).dot(w) > 0.0 {
                    line
                } else {
                    -line
                };
                path += out(middle).norm() * angle;
                let turn = |x: Vec3<f64>| {
                    a * x.dot(a) + (x - a * x.dot(a)) * angle.cos() + a.cross(x) * angle.sin()
                };
                (c, u, w) = (on + turn(c - on), turn(u), turn(w));
                about = Some((on, a));
            }
        }
        near = place(c, u, w);
        ring = station(&mut t, &near);
        let struts: Vec<_> = (0..sides)
            .map(|i| {
                let curve = match about {
                    None => t.line(p3(was.0[i]), p3(was.2)),
                    Some((on, a)) => {
                        let foot = on + a * (was.0[i] - on).dot(a);
                        let out = was.0[i] - foot;
                        t.circle(p3(foot), p3(a), p3(out.normalize()), out.norm())
                    }
                };
                t.edge(was.1.0[i], ring.0[i], curve)
            })
            .collect();
        for i in 0..sides {
            let j = (i + 1) % sides;
            let side = (was.0[j] - was.0[i]).normalize();
            let outward = side.cross(was.2);
            let off = if (off.leg, off.side) == (l, i) {
                off
            } else {
                Off::default()
            };
            let p = was.0[i] + outward * off.out;
            let lean = |x: Vec3<f64>| x * off.lean.cos() + was.2.cross(x) * off.lean.sin();
            let slope = about.map(|(_, a)| side.dot(a).abs());
            let (surface, sense) = match (about, slope) {
                (Some((on, a)), Some(slope)) if slope > 1e-9 => {
                    let foot = on + a * (p - on).dot(a);
                    let out = p - foot;
                    let r = out.norm();
                    let sense = outward.dot(out) > 0.0;
                    if slope > 1.0 - 1e-12 {
                        let f = t.frame(p3(foot), p3(lean(a)), p3(was.2));
                        (t.add(format!("CYLINDRICAL_SURFACE('',#{f},{r:?})")), sense)
                    } else {
                        // The radius grows along the axis stated.
                        let rises = side.dot(out) / r;
                        let up = a * (side.dot(a) * rises).signum();
                        let angle = (rises / side.dot(a)).abs().atan();
                        let f = t.frame(p3(foot), p3(lean(up)), p3(was.2));
                        let cone = format!("CONICAL_SURFACE('',#{f},{r:?},{angle:?})");
                        (t.add(cone), sense)
                    }
                }
                _ => {
                    let x = if off.askew {
                        was.2 * 0.8 + side * 0.6
                    } else {
                        was.2
                    };
                    let f = t.frame(p3(p), p3(lean(outward)), p3(x));
                    (t.add(format!("PLANE('',#{f})")), true)
                }
            };
            let uses = [
                (was.1.1[i], true),
                (struts[j], true),
                (ring.1[i], false),
                (struts[i], false),
            ];
            faces.push(t.face_sensed(surface, &uses, sense));
        }
    }
    let cap = t.add(format!("PLANE('',#{})", first.0));
    let uses: Vec<_> = first.1.iter().rev().map(|&e| (e, false)).collect();
    faces.push(t.face_sensed(cap, &uses, false));
    let f = t.frame(p3(c), p3(w), p3(u));
    let cap = t.add(format!("PLANE('',#{f})"));
    let uses: Vec<_> = ring.1.iter().map(|&e| (e, true)).collect();
    faces.push(t.face(cap, &uses));
    (t.solid(&faces, "1.E-6"), area * path * 1e-9)
}

fn turn(at: (f64, f64), along: f64, angle: f64) -> Leg {
    Leg::Turn { at, along, angle }
}

/// Each corner in mm.
fn mm(section: &Section) -> Vec<(f64, f64)> {
    section
        .iter()
        .map(|(p, _)| (p.x * 1e3, p.y * 1e3))
        .collect()
}

fn count(body: &Body<f64>, kind: &str) -> usize {
    faces_of(body)
        .get(&format!("face {kind}"))
        .copied()
        .unwrap_or(0)
}

/// **The second bend may lie in any plane**, where a side's two cones
/// have any two half-angles and a side along the first axis sweeps a
/// cylinder and then a cone; in world axes and askew.
#[test]
fn a_bend_out_of_the_first_ones_plane_imports() {
    let square = [
        (-200.0, -200.0),
        (200.0, -200.0),
        (200.0, 200.0),
        (-200.0, 200.0),
    ];
    // One side runs through (1000, 1000), at 45° to both section axes.
    let aimed = [
        (-200.0, -200.0),
        (150.0, -100.0),
        (100.0, 100.0),
        (-150.0, 100.0),
    ];
    let first = turn((1000.0, 0.0), FRAC_PI_2, 1.0);
    let hexagon = mm(&regular(6, 0.2));
    for (name, section, legs) in [
        (
            "a hexagon, turned 30°",
            &hexagon[..],
            vec![first, turn((0.0, 1200.0), PI / 6.0, 0.9)],
        ),
        (
            "a hexagon, turned square",
            &hexagon,
            vec![first, turn((0.0, -1200.0), 0.0, 0.9)],
        ),
        (
            "a hexagon, a straight between",
            &hexagon,
            vec![
                first,
                Leg::Straight(400.0),
                turn((0.0, 1200.0), PI / 6.0, 0.9),
            ],
        ),
        (
            "a square, whose cylinders run into cones",
            &square,
            vec![first, turn((-1200.0, 0.0), 1.2, 0.9)],
        ),
        (
            "cones of one apex",
            &aimed,
            vec![first, turn((1000.0, 1000.0), 2.8, 0.7)],
        ),
        (
            "cones of one apex and two shared rulings",
            &aimed,
            vec![first, turn((1000.0, 1000.0), 0.0, 0.7)],
        ),
        // The two bends curve the lower side alike where both axes stand
        // as far below it, at its middle.
        (
            "walls that part to one side and then the other",
            &square,
            vec![
                turn((0.0, -1000.0), 0.1, 0.5),
                turn((0.0, -1000.0), -0.1, 0.5),
            ],
        ),
    ] {
        for (pose, start) in [("world", RigidMotion::world()), ("askew", askew())] {
            let name = format!("{name}, {pose}");
            let (text, want) = written(start, section, &legs, Off::default());
            let body = read(&text).unwrap_or_else(|e| panic!("{name}: {}", e.render()));
            holds(&name, &body, want);
            assert_eq!(
                body.faces().count(),
                section.len() * legs.len() + 2,
                "{name}"
            );
            assert!(count(&body, "cone") > 0, "{name}");
        }
    }
}

/// A joint's name, its bar's section and legs, and the leg and the side the
/// joint is at.
type Joint = (&'static str, Vec<(f64, f64)>, Vec<Leg>, usize, usize);

/// The joints a wall is moved at: cone × cone in one plane and in two,
/// cone × cylinder and cone × plane, the moved wall on either side.
fn joints() -> Vec<Joint> {
    let square = vec![
        (-200.0, -200.0),
        (200.0, -200.0),
        (200.0, 200.0),
        (-200.0, 200.0),
    ];
    let hexagon = mm(&regular(6, 0.2));
    let first = turn((1000.0, 0.0), FRAC_PI_2, 1.0);
    let back = turn((-1000.0, 0.0), FRAC_PI_2, 1.0);
    vec![
        ("cones, one plane", hexagon.clone(), vec![first, back], 1, 1),
        (
            "cones, two planes",
            hexagon.clone(),
            vec![first, turn((0.0, 1200.0), PI / 6.0, 0.9)],
            1,
            1,
        ),
        (
            "a cylinder, then a cone",
            square,
            vec![first, turn((-1200.0, 0.0), 1.2, 0.9)],
            1,
            1,
        ),
        (
            "a cone, then a plane",
            hexagon,
            vec![first, Leg::Straight(400.0)],
            1,
            1,
        ),
    ]
}

/// Two walls whose rulings stand half ε apart are joined.
#[test]
fn walls_whose_rulings_agree_within_eps_are_joined() {
    for (name, section, legs, leg, side) in joints() {
        let off = Off {
            leg,
            side,
            out: 0.5e3 * tol().eps(),
            ..Off::default()
        };
        let (text, _) = written(RigidMotion::world(), &section, &legs, off);
        read(&text).unwrap_or_else(|e| panic!("{name}: {}", e.render()));
    }
}

/// **A wall further off is not joined**: three ε off, the ruling's reading
/// is undecided and refuses as that, offering no tolerance, and a wall
/// clear of its neighbour, or leaned across the ruling so that the two
/// cross there, is not taken for tangent.
#[test]
fn a_wall_off_its_neighbours_ruling_refuses() {
    // Clear of the run's band and of the file's own uncertainty.
    let clear = 1e3 * tol().eps().max(1e-9);
    for (name, section, legs, leg, side) in joints() {
        let off = Off {
            leg,
            side,
            out: 3e3 * tol().eps(),
            ..Off::default()
        };
        let (text, _) = written(RigidMotion::world(), &section, &legs, off);
        match read(&text) {
            Err(e @ StepImportError::BuildEscalated { source, .. }) => {
                assert_eq!(
                    source.predicate,
                    Some(geom_brep::SharedRulingRead::Rulings.erased()),
                    "{name}"
                );
                let told = e.render();
                assert!(
                    told.contains("so they touch along it") && !told.contains("tolerance below"),
                    "{name}: only touching joins the walls: {told}"
                );
            }
            Err(e) => panic!("{name}, three ε off: {e:?}"),
            Ok(_) => panic!("{name}, three ε off: imports"),
        }
        for (how, out, lean) in [
            ("clear", clear, 0.0),
            // The side is a quarter metre or more.
            ("leaned", 0.0, clear / 0.25),
        ] {
            let off = Off {
                leg,
                side,
                out: out * 1e3,
                lean,
                askew: false,
            };
            let (text, _) = written(RigidMotion::world(), &section, &legs, off);
            let refused = read(&text).err();
            let refused = refused.unwrap_or_else(|| panic!("{name}, {how}: imports"));
            let typed = matches!(
                refused,
                StepImportError::BuildEscalated { .. }
                    | StepImportError::BuildSpent { .. }
                    | StepImportError::NotYetSupported { .. }
                    | StepImportError::Interpretation { .. }
            );
            assert!(typed, "{name}, {how}: {refused:?}");
        }
    }
}

/// **A flat wall may state any chart**: one askew to the ruling holds it as
/// no row, and the joint imports as the pair the ruling was built from.
#[test]
fn a_flat_wall_of_a_chart_askew_to_its_ruling_imports() {
    let off = Off {
        leg: 1,
        side: 1,
        askew: true,
        ..Off::default()
    };
    let legs = [turn((1000.0, 0.0), FRAC_PI_2, 1.0), Leg::Straight(400.0)];
    let section = mm(&regular(6, 0.2));
    let (text, want) = written(RigidMotion::world(), &section, &legs, off);
    let body = read(&text).unwrap_or_else(|e| panic!("{}", e.render()));
    holds("askew", &body, want);
}

/// The wedge between a cone about `z`, its apex at the origin, and a plane
/// through that apex, at most 1 m high, as a file whose uncertainty is `eps_in`
/// (m): the two cross in two rulings, and the cone bulges `bulge` (m) off
/// the plane between them at the wedge's top. With its volume (m³).
fn wedge(half_angle: f64, bulge: f64, eps_in: f64) -> (String, f64) {
    let mut t = Text::default();
    // Two rulings this close are placed to a rounding of the height over the
    // angle between them, so a finer ε takes a shorter wedge.
    let h = (tol().eps() * 1e12).clamp(1.0, 1000.0);
    let r = h * half_angle.tan();
    // Half the angle about `z` between the rulings.
    let w = 2.0 * (bulge * 1e3 / (2.0 * r * half_angle.cos())).sqrt().asin();
    let corner = |side: f64| [r * w.cos(), side * r * w.sin(), h];
    let unit = |[x, y, z]: [f64; 3]| {
        let n = (x * x + y * y + z * z).sqrt();
        [x / n, y / n, z / n]
    };
    let (o, p, q) = ([0.0; 3], corner(-1.0), corner(1.0));
    let [vo, vp, vq] = [o, p, q].map(|at| t.vertex(at));
    let line = t.line(o, unit(p));
    let op = t.edge(vo, vp, line);
    let line = t.line(o, unit(q));
    let oq = t.edge(vo, vq, line);
    let circle = t.circle([0.0, 0.0, h], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], r);
    let arc = t.edge(vp, vq, circle);
    let line = t.line(p, [0.0, 1.0, 0.0]);
    let chord = t.edge(vp, vq, line);
    // The cone is stated at its apex, so that no rounding moves it there.
    let f = t.frame(o, [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let cone = t.add(format!("CONICAL_SURFACE('',#{f},0.,{half_angle:?})"));
    let f = t.frame([0.0, 0.0, h], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let top = t.add(format!("PLANE('',#{f})"));
    let f = t.frame(o, unit([-h, 0.0, r * w.cos()]), [0.0, 1.0, 0.0]);
    let side = t.add(format!("PLANE('',#{f})"));
    let faces = [
        t.face(cone, &[(oq, true), (arc, false), (op, false)]),
        t.face(top, &[(arc, true), (chord, false)]),
        t.face(side, &[(op, true), (chord, true), (oq, false)]),
    ];
    // A third of the cap's area by the height: `(2w − sin 2w)/2` in series.
    let x = 2.0 * w;
    let segment = x.powi(3) / 12.0 * (1.0 - x * x / 20.0 + x.powi(4) / 840.0);
    let eps = format!("1.E{}", (eps_in * 1e3).log10().round());
    (t.solid(&faces, &eps), r * r * segment * h / 3.0 * 1e-9)
}

/// **A plane and a cone that cross in two close rulings are joined on
/// them** where the run tells the two apart, also in a file whose own
/// uncertainty does not.
#[test]
fn a_plane_and_a_cone_that_cross_in_two_close_rulings_import() {
    let eps = tol().eps();
    for half_angle in [0.8, 1.4] {
        for (bulge, eps_in) in [(30.0, 1.0), (100.0, 1.0), (100.0, 1e3), (300.0, 1e3)] {
            let name = format!("{half_angle} rad, {bulge} ε, in a file of {eps_in} ε");
            let (text, want) = wedge(half_angle, bulge * eps, eps_in * eps);
            let body = read(&text).unwrap_or_else(|e| panic!("{name}: {}", e.render()));
            let got = body
                .measure(topo::test_support::pinned_resolution::<f64>(tol()))
                .unwrap_or_else(|e| panic!("{name}: measure: {e:?}"))
                .enclosure;
            // The file's digits give so thin a wedge to a few parts in 1e6.
            assert!(
                (got.volume - want).abs() <= got.volume_pad + 1e-5 * want,
                "{name}: volume {} against {want}, pad {}",
                got.volume,
                got.volume_pad
            );
        }
    }
}

/// **Two rulings too close to tell apart refuse with the tolerance that
/// tells them**, since the walls can be joined by crossing and not by
/// touching alone: where the file's uncertainty is the run's ε, and where
/// it is coarser and reads one ruling.
#[test]
fn rulings_too_close_to_tell_apart_offer_a_finer_tolerance() {
    let eps = tol().eps();
    for eps_in in [1.0, 1e3] {
        let (text, _) = wedge(0.8, 8.0 * eps, eps_in * eps);
        let told = match read(&text) {
            Err(e) => e.render(),
            Ok(_) => panic!("in a file of {eps_in} ε: imports"),
        };
        assert!(
            told.contains("tolerance") && !told.contains("so they touch along it"),
            "in a file of {eps_in} ε: {told}"
        );
    }
}

/// **A ruling only the file's band leaves undecided is the file's
/// ambiguity**: the run reads the walls clearly apart, and a finer ε_in is
/// what answers.
#[test]
fn a_wall_off_its_ruling_by_the_files_own_band_is_the_files_ambiguity() {
    for (name, section, legs, leg, side) in joints() {
        let off = Off {
            leg,
            side,
            out: 3e6 * tol().eps(),
            ..Off::default()
        };
        let (text, _) = written(RigidMotion::world(), &section, &legs, off);
        let eps_in = format!("1.E{}", (tol().eps() * 1e6).log10().round());
        let stated = "LENGTH_MEASURE(1.E-6)";
        assert!(text.contains(stated), "{name}: the file states 1.E-6 mm");
        let text = text.replace(stated, &format!("LENGTH_MEASURE({eps_in})"));
        match read(&text) {
            Err(StepImportError::Interpretation {
                refusal: InterpretationRefusal::SectionInBand { .. },
                ..
            }) => {}
            Err(e) => panic!("{name}: {e:?}"),
            Ok(_) => panic!("{name}: imports"),
        }
    }
}

/// **Walls joined on a ruling at the file's uncertainty and apart at the
/// run's refuse**: a hundred ε off, in a file that states an uncertainty of
/// a thousand. No reading at the run's band has a curve to carry the edge
/// on, and a cone against a plane, whose section names the tangency, says so.
#[test]
fn walls_on_one_ruling_in_the_file_and_off_it_in_the_run_refuse() {
    for (name, section, legs, leg, side) in joints() {
        let off = Off {
            leg,
            side,
            out: 1e5 * tol().eps(),
            ..Off::default()
        };
        let (text, _) = written(RigidMotion::world(), &section, &legs, off);
        let eps_in = format!("1.E{}", (tol().eps() * 1e6).log10().round());
        let stated = "LENGTH_MEASURE(1.E-6)";
        assert!(text.contains(stated), "{name}: the file states 1.E-6 mm");
        let text = text.replace(stated, &format!("LENGTH_MEASURE({eps_in})"));
        match read(&text) {
            Err(StepImportError::NotYetSupported { what, .. }) => assert!(
                name != "a cone, then a plane" || what.contains("tangent at the file's band and"),
                "{name}: {what}"
            ),
            Err(e) => panic!("{name}: {e:?}"),
            Ok(_) => panic!("{name}: imports"),
        }
    }
}
