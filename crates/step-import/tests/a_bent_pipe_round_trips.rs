//! **A pipe with a bend round-trips through STEP**: `path_sweep`'s
//! bodies, whose walls join tangent along the section's circle
//! (cylinder against torus, torus against torus), come back with their
//! volume, their faces' kinds and what each edge stores. So does a bend
//! that runs into a taper or a ball, which cross it along that circle, or
//! into a flare, which crosses it or touches it there.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};
use std::collections::BTreeMap;

use geom::Curve3;
use geom_brep::{CurveSelector, EdgeDescription, SectionCircleRead};
use geom_core::{Point2, Point3, RigidMotion, Tol, UnitVec3, Vec2, Vec3};
use profile::test_support::bulge_loop;
use profile::{Profile, SketchPlane};
use step_import::{
    InterpretationReading, InterpretationRefusal, StepImport, StepImportError, import_step,
};
use sweep::{PathLeg, RevolveAxis, path_sweep};
use topo::{AtRestBody, Body};

use crate::common;
use crate::common::step_text::Text;

/// A path's legs, as a table names them.
pub(super) type Path<'a> = &'a [PathLeg<f64>];

/// The pipe's radius.
const TUBE: f64 = 0.25;

pub(super) fn tol() -> Tol {
    Tol::witness()
}

/// The circle of `radius` about the origin as two arcs, split at azimuth
/// `split` and opposite it.
fn circle(radius: f64, split: f64) -> profile::ProfileLoop<f64> {
    let at = |a: f64| Point2::new(radius * a.cos(), radius * a.sin());
    bulge_loop(vec![(at(split), 1.0), (at(split + PI), 1.0)])
}

pub(super) fn line(length: f64) -> PathLeg<f64> {
    PathLeg::Line { length }
}

/// A bend about the section line `x = c`, away from the section's normal
/// toward it.
pub(super) fn bend(c: f64, angle: f64) -> PathLeg<f64> {
    PathLeg::Turn {
        axis: RevolveAxis {
            origin: Point2::new(c, 0.0),
            dir: Vec2::new(0.0, c.signum()),
        },
        angle,
    }
}

fn pipe(radii: &[f64], split: f64, legs: &[PathLeg<f64>]) -> AtRestBody<f64> {
    let loops = radii.iter().map(|&r| circle(r, split)).collect();
    let profile = Profile::new(SketchPlane::xy(), loops)
        .validate(tol())
        .expect("the section validates");
    path_sweep(&profile, legs, tol())
        .expect("the pipe sweeps")
        .body
}

/// What a body is made of: its faces by kind, its edges by what they
/// store.
fn made_of(body: &Body<f64>) -> BTreeMap<String, usize> {
    let mut census = BTreeMap::new();
    for (_, face) in body.faces() {
        let kind = body.get_surface(face.surface).unwrap().kind();
        *census.entry(format!("face {}", kind.name())).or_default() += 1;
    }
    for (_, edge) in body.edges() {
        let curve = body
            .get_curve_geom(edge.curve)
            .unwrap()
            .certified()
            .unwrap();
        let stored = match curve.description() {
            EdgeDescription::Intersection {
                selector: CurveSelector::Structural(_),
                ..
            } => "structural",
            EdgeDescription::Intersection { .. } => "witness",
            EdgeDescription::TangentIntersection { .. } => "tangent",
            EdgeDescription::OnPair { .. } => "pair",
            EdgeDescription::Chart(_) => "chart",
            EdgeDescription::Scaffold(_) => "scaffold",
        };
        *census.entry(format!("edge {stored}")).or_default() += 1;
    }
    census
}

/// `made_of`'s faces alone.
pub(super) fn faces_of(body: &Body<f64>) -> BTreeMap<String, usize> {
    let mut census = made_of(body);
    census.retain(|name, _| name.starts_with("face"));
    census
}

/// The length of a planar path's centre line.
fn length(legs: &[PathLeg<f64>]) -> f64 {
    legs.iter()
        .map(|leg| match leg {
            PathLeg::Line { length } => *length,
            PathLeg::Turn { axis, angle } => axis.origin.x.abs() * angle,
        })
        .sum()
}

/// `body` exported and imported again, its volume `want` (m³) both times.
pub(super) fn round_trip(name: &str, body: &AtRestBody<f64>, want: f64) -> AtRestBody<f64> {
    let text = step_export::step_string(body, &step_export::StepOptions::default(), tol())
        .unwrap_or_else(|e| panic!("{name}: export: {e:?}"));
    let back = read(&text).unwrap_or_else(|e| panic!("{name}: {}", e.render()));
    for (when, body) in [("swept", body), ("imported", &back)] {
        holds(&format!("{name}, {when}"), body, want);
    }
    back
}

/// `body` holds `want` (m³), within its measure's own pad and rounding.
pub(super) fn holds(name: &str, body: &AtRestBody<f64>, want: f64) {
    holds_within(name, body, want, 1e-13);
}

/// [`holds`], the rounding a `part` of the volume.
fn holds_within(name: &str, body: &AtRestBody<f64>, want: f64, part: f64) {
    let e = body
        .measure(topo::test_support::pinned_resolution::<f64>(tol()))
        .unwrap_or_else(|e| panic!("{name}: measure: {e:?}"))
        .enclosure;
    assert!(
        (e.volume - want).abs() <= e.volume_pad + part * want,
        "{name}: volume {} against {want}, pad {}",
        e.volume,
        e.volume_pad
    );
}

/// One leg of a pipe written as a file: straight on, or turned by `angle`
/// about an axis `ring` from the pipe's centre, toward azimuth `toward` of
/// the section.
#[derive(Clone, Copy)]
enum Leg {
    Straight(f64),
    /// Straight on for `length`, to the radius `to`.
    Taper {
        length: f64,
        to: f64,
    },
    Turn {
        ring: f64,
        toward: f64,
        angle: f64,
    },
    /// Straight on, the wall an arc of radius `fillet` turned about the
    /// pipe's line, over the angles `from..to` from where it runs along it:
    /// at its waist there, or round its outside for a `bulb`.
    Flare {
        fillet: f64,
        from: f64,
        to: f64,
        bulb: bool,
    },
}

/// What a wall of the file is stated off its true place by.
#[derive(Clone, Copy, Default)]
struct Off {
    /// The leg whose walls are moved.
    leg: usize,
    /// Along the leg's start section, away from the bend's axis (mm).
    out: f64,
    /// Along the pipe at the leg's start (mm).
    along: f64,
    /// The tube's radius (mm).
    tube: f64,
    /// The wall's axis, turned about the pipe's direction at the leg's
    /// start (radians).
    lean: f64,
    /// A bend's axis, tipped along the pipe at the leg's start (radians).
    tip: f64,
    /// Whether one arc of the joint that the leg starts at is stated the
    /// other way round, its two walls' uses of it turned to match; for any
    /// leg but the first, whose start is a cap.
    flip: bool,
}

/// The pipe's radius in a written file, mm.
const R: f64 = 250.0;

pub(super) fn p3(v: Vec3<f64>) -> [f64; 3] {
    [v.x, v.y, v.z]
}

/// **A solid pipe along any chain of legs, as a file states it**
/// ([`written_hollow`]).
fn written(start: RigidMotion<f64>, legs: &[Leg], off: Off) -> (String, f64) {
    written_hollow(start, legs, off, None)
}

/// **A pipe along any chain of legs, as a file states it**, starting at
/// `start` along its `w`: two half walls to a leg, split at the section's
/// azimuths 0 and π, and its volume in mm³ (Pappus: the section's area by
/// its centre's path, and a taper's frustum). `bore` is the hollow's
/// radius over the pipe's, all along it.
fn written_hollow(
    start: RigidMotion<f64>,
    legs: &[Leg],
    off: Off,
    bore: Option<f64>,
) -> (String, f64) {
    let mut t = Text::default();
    let mut faces = Vec::new();
    let mut volume = 0.0;
    let mut rims = Vec::new();
    for (scale, outer) in [(Some(1.0), true), (bore, false)] {
        let Some(scale) = scale else { continue };
        let (enclosed, ends) = wall(&mut t, start, legs, off, (scale, outer), &mut faces);
        volume += if outer { enclosed } else { -enclosed };
        rims.push(ends);
    }
    for (end, ahead) in [(0, false), (1, true)] {
        let (c, u, w, _) = rims[0][end];
        let frame = t.frame(p3(c), p3(w), p3(u));
        let plane = t.add(format!("PLANE('',#{frame})"));
        let bounds: Vec<[(usize, bool); 2]> = rims
            .iter()
            .enumerate()
            .map(|(k, rim)| {
                let [a, b] = rim[end].3;
                // The outer rim runs round the cap's normal, the bore's
                // against it.
                if ahead == (k == 0) {
                    [(a, true), (b, true)]
                } else {
                    [(b, false), (a, false)]
                }
            })
            .collect();
        let bounds: Vec<&[(usize, bool)]> = bounds.iter().map(|b| &b[..]).collect();
        faces.push(t.face_loops(plane, &bounds, ahead));
    }
    (t.solid(&faces, "1.E-6"), volume)
}

/// A pipe's end: its centre, its section's azimuth 0, its direction, and
/// the rim's two arcs.
type End = (Vec3<f64>, Vec3<f64>, Vec3<f64>, [usize; 2]);

/// The walls of one of a pipe's tubes, `scale` of its radius, put in
/// `faces`; what it encloses, and its two ends.
fn wall(
    t: &mut Text,
    start: RigidMotion<f64>,
    legs: &[Leg],
    off: Off,
    (scale, outer): (f64, bool),
    faces: &mut Vec<usize>,
) -> (f64, [End; 2]) {
    let o = Point3::origin();
    let (mut c, mut u, mut w) = (start.origin() - o, start.linear().c0, start.linear().c2);
    let mut r = R * scale;
    let mut volume = 0.0;
    let flipped = |i: usize| off.flip && off.leg == i;
    // The section where leg `i` starts.
    let station = |t: &mut Text, i: usize, c: Vec3<f64>, u: Vec3<f64>, w: Vec3<f64>, r: f64| {
        let ends = [u, -u].map(|d| t.vertex(p3(c + d * r)));
        let circle = t.circle(p3(c), p3(w), p3(u), r);
        let one = t.edge(ends[0], ends[1], circle);
        let other = if flipped(i) {
            let back = t.circle(p3(c), p3(-w), p3(u), r);
            t.edge(ends[0], ends[1], back)
        } else {
            t.edge(ends[1], ends[0], circle)
        };
        (ends, [one, other])
    };
    let mut near = station(t, 0, c, u, w, r);
    let first = (c, u, w, near.1);
    for (i, &leg) in legs.iter().enumerate() {
        let off = if off.leg == i { off } else { Off::default() };
        let v = w.cross(u);
        let (from, was) = (c, w);
        let (surface, struts, far);
        // Whether the surface's normal leaves the pipe.
        let mut outward = true;
        match leg {
            Leg::Straight(length) => {
                c = c + w * length;
                volume += PI * r * r * length;
                let lines = [u, -u].map(|d| t.line(p3(from + d * r), p3(w)));
                far = station(t, i + 1, c, u, w, r);
                struts = [0, 1].map(|j| t.edge(near.0[j], far.0[j], lines[j]));
                let axis = w * off.lean.cos() + u * off.lean.sin();
                let f = t.frame(p3(from + u * off.out), p3(axis), p3(u));
                surface = t.add(format!("CYLINDRICAL_SURFACE('',#{f},{:?})", r + off.tube));
            }
            Leg::Taper { length, to } => {
                c = c + w * length;
                let to = to * scale;
                volume += PI * length * (r * r + r * to + to * to) / 3.0;
                let lines = [u, -u].map(|d| {
                    let along = w * length + d * (to - r);
                    t.line(p3(from + d * r), p3(along.normalize()))
                });
                far = station(t, i + 1, c, u, w, to);
                struts = [0, 1].map(|j| t.edge(near.0[j], far.0[j], lines[j]));
                // Stated from its narrow end, along which it widens.
                let (at, wide, narrow) = if to > r { (from, w, r) } else { (c, -w, to) };
                let axis = wide * off.lean.cos() + u * off.lean.sin();
                let f = t.frame(p3(at + u * off.out), p3(axis), p3(u));
                let half_angle = ((to - r).abs() / length).atan();
                surface = t.add(format!(
                    "CONICAL_SURFACE('',#{f},{:?},{half_angle:?})",
                    narrow + off.tube
                ));
                r = to;
            }
            Leg::Flare {
                fillet,
                from: start,
                to,
                bulb,
            } => {
                // The fillet bows away from the pipe's line, or toward it.
                let bow = if bulb { 1.0 } else { -1.0 };
                let ring = r - bow * fillet * start.cos();
                let centre = c - w * (fillet * start.sin());
                // π∫(ring + bow·fillet·cos)²·fillet·cos over the turn.
                let under = |a: f64| {
                    let (sin, cos) = a.sin_cos();
                    ring * ring * sin
                        + bow * ring * fillet * (a + sin * cos)
                        + fillet * fillet * (sin - sin.powi(3) / 3.0)
                };
                volume += PI * fillet * (under(to) - under(start));
                let circles = [u, -u].map(|e| {
                    let out = e * bow;
                    t.circle(p3(centre + e * ring), p3(out.cross(w)), p3(out), fillet)
                });
                c = centre + w * (fillet * to.sin());
                r = ring + bow * fillet * to.cos();
                far = station(t, i + 1, c, u, w, r);
                struts = [0, 1].map(|j| t.edge(near.0[j], far.0[j], circles[j]));
                let axis = w * off.lean.cos() + u * off.lean.sin();
                let f = t.frame(p3(centre + u * off.out + w * off.along), p3(axis), p3(u));
                surface = t.add(format!(
                    "TOROIDAL_SURFACE('',#{f},{ring:?},{:?})",
                    fillet + off.tube
                ));
                outward = bulb;
            }
            Leg::Turn {
                ring,
                toward,
                angle,
            } => {
                let d = u * toward.cos() + v * toward.sin();
                let a = w.cross(d);
                let about = from + d * ring;
                volume += PI * r * r * ring * angle;
                let turn = |x: Vec3<f64>| {
                    a * x.dot(a) + (x - a * x.dot(a)) * angle.cos() + a.cross(x) * angle.sin()
                };
                let circles = [u, -u].map(|e| {
                    let p = from + e * r - about;
                    let up = a * p.dot(a);
                    let out = p - up;
                    t.circle(p3(about + up), p3(a), p3(out.normalize()), out.norm())
                });
                (c, u, w) = (about + turn(from - about), turn(u), turn(w));
                far = station(t, i + 1, c, u, w, r);
                struts = [0, 1].map(|j| t.edge(near.0[j], far.0[j], circles[j]));
                let axis = a * off.lean.cos() + d * off.lean.sin() + was * off.tip;
                let at = about - d * off.out + was * off.along;
                let f = t.frame(p3(at), p3(axis), p3(was));
                surface = t.add(format!(
                    "TOROIDAL_SURFACE('',#{f},{ring:?},{:?})",
                    r + off.tube
                ));
            }
        }
        for j in [0, 1] {
            let bound = [
                (near.1[j], j == 0 || !flipped(i)),
                (struts[1 - j], true),
                (far.1[j], j == 1 && flipped(i + 1)),
                (struts[j], false),
            ];
            faces.push(if outer {
                t.face_sensed(surface, &bound, outward)
            } else {
                t.face_sensed(
                    surface,
                    &bound
                        .map(|(e, ahead)| (e, !ahead))
                        .into_iter()
                        .rev()
                        .collect::<Vec<_>>(),
                    !outward,
                )
            });
        }
        near = far;
    }
    (volume, [first, (c, u, w, near.1)])
}

/// A placement no axis of which lies along the world's.
pub(super) fn askew() -> RigidMotion<f64> {
    RigidMotion::rotation_about_axis(
        Point3::new(100.0, -200.0, 50.0),
        UnitVec3::along(Vec3::new(1.0, 2.0, 3.0)),
        1.1,
    )
    .unwrap()
}

pub(super) fn read(text: &str) -> Result<AtRestBody<f64>, StepImportError> {
    import_step(text, &common::own_import_options(), tol()).map(|import| match import {
        StepImport::Solid { body, .. } => body,
        other => panic!("no solid: {other:?}"),
    })
}

const QUARTER: f64 = FRAC_PI_2;

/// **Each joint of a bent pipe re-imports**, a bend against a bend and
/// against a straight, to either side, wherever the section's walls are
/// split.
#[test]
fn a_bent_pipe_comes_back_as_it_was_swept() {
    let joints: [(&str, Path); 5] = [
        ("s-bend", &[bend(1.0, QUARTER), bend(-1.0, QUARTER)]),
        (
            "s-bend of 30°",
            &[bend(1.0, PI / 6.0), bend(-1.0, PI / 6.0)],
        ),
        (
            "rings 1 and 2, opposite",
            &[bend(1.0, QUARTER), bend(-2.0, QUARTER)],
        ),
        (
            "rings 1 and 2, one side",
            &[bend(1.0, QUARTER), bend(2.0, QUARTER)],
        ),
        (
            "a straight between",
            &[bend(1.0, QUARTER), line(0.5), bend(1.0, QUARTER)],
        ),
    ];
    for (name, legs) in joints {
        for split in [0.0, 0.4] {
            let name = format!("{name}, split at {split}");
            let body = pipe(&[TUBE], split, legs);
            let back = round_trip(&name, &body, PI * TUBE * TUBE * length(legs));
            assert_eq!(made_of(&back), made_of(&body), "{name}");
            // The joint is a row of both walls' charts, two arcs of it.
            assert_eq!(
                made_of(&back).get("edge structural"),
                Some(&(2 * (legs.len() - 1))),
                "{name}"
            );
        }
    }
}

/// **A pipe whose two rings are nearly one comes back** at the tolerance
/// it was built at, whatever they differ by, its joint where it was swept;
/// and what comes back is written as it was read.
#[test]
fn a_pipe_of_two_nearly_equal_bends_comes_back() {
    let profile = Profile::new(SketchPlane::xy(), vec![circle(TUBE, 0.4)])
        .validate(tol())
        .expect("the section validates");
    let mut swept = 0;
    for wider in [1e-9, 1e-8, 1e-7, 1e-6, 1e-5, 1e-4, 1e-3] {
        let legs = [bend(1.0, QUARTER), bend(1.0 + wider, 0.5)];
        // The sweep refuses rings that its band does not tell apart.
        let Ok(pipe) = path_sweep(&profile, &legs, tol()) else {
            continue;
        };
        swept += 1;
        let name = format!("rings 1 and 1 + {wider:e}");
        // Its own volume: a sweep whose band reads the rings as one builds one.
        let want = pipe
            .body
            .measure(topo::test_support::pinned_resolution::<f64>(tol()))
            .expect("the pipe measures")
            .enclosure
            .volume;
        let back = round_trip(&name, &pipe.body, want);
        assert_eq!(made_of(&back), made_of(&pipe.body), "{name}");
        let again = round_trip(&name, &back, want);
        for (a, b) in joints(&back).into_iter().zip(joints(&again)) {
            assert!(a.distance(b) < 1e-14, "{name}: {a:?} moved to {b:?}");
        }
    }
    assert!(swept >= 4, "{swept} of the seven sweep");
}

/// The centres of a body's circles, by its edges' order.
fn joints(body: &Body<f64>) -> Vec<Point3<f64>> {
    body.edges()
        .filter_map(
            |(_, edge)| match body.get_curve_geom(edge.curve)?.certified()?.carrier() {
                Curve3::Circle(circle) => Some(circle.frame().origin()),
                _ => None,
            },
        )
        .collect()
}

/// A hollow pipe's bore joins as its outside does, the Klein bottle's
/// loop among them.
#[test]
fn a_hollow_pipe_comes_back_as_it_was_swept() {
    let hollow: [(&str, [f64; 2], Path); 2] = [
        (
            "a straight between",
            [0.25, 0.2],
            &[bend(1.0, QUARTER), line(0.5), bend(-1.0, QUARTER)],
        ),
        (
            "the Klein bottle's loop",
            [0.275, 0.225],
            &[bend(1.2, 3.0 * QUARTER), bend(-1.2, QUARTER)],
        ),
    ];
    for (name, radii, legs) in hollow {
        let body = pipe(&radii, 0.0, legs);
        let area = PI * (radii[0] * radii[0] - radii[1] * radii[1]);
        let back = round_trip(name, &body, area * length(legs));
        assert_eq!(made_of(&back), made_of(&body), "{name}");
    }
}

/// A hose of rounded-rectangle section: its corners' joints are arcs of
/// section circles, a quarter turn each, beside creased and flat walls.
#[test]
fn a_rounded_hose_comes_back_as_it_was_swept() {
    let (half, flat) = (0.25, 0.1);
    let corner = (PI / 8.0).tan();
    let section = bulge_loop(
        [
            (-flat, -half, 0.0),
            (flat, -half, corner),
            (half, -flat, 0.0),
            (half, flat, corner),
            (flat, half, 0.0),
            (-flat, half, corner),
            (-half, flat, 0.0),
            (-half, -flat, corner),
        ]
        .map(|(x, y, bulge)| (Point2::new(x, y), bulge))
        .to_vec(),
    );
    let legs = [bend(1.0, QUARTER), line(0.5), bend(-1.0, QUARTER)];
    let profile = Profile::new(SketchPlane::xy(), vec![section])
        .validate(tol())
        .expect("the section validates");
    let body = path_sweep(&profile, &legs, tol())
        .expect("the hose sweeps")
        .body;
    let r = half - flat;
    let area = 4.0 * half * half - (4.0 - PI) * r * r;
    let back = round_trip("hose", &body, area * length(&legs));
    assert_eq!(faces_of(&back), faces_of(&body));
}

fn turn(ring: f64, toward: f64, angle: f64) -> Leg {
    Leg::Turn {
        ring,
        toward,
        angle,
    }
}

/// **The second bend may lie in any plane**: turned out of the first's by
/// any angle, of the same ring, of another, and of one whose centre
/// stands square across from the first's axis; a cylinder between; in
/// world axes and askew.
#[test]
fn a_bend_out_of_the_first_ones_plane_imports() {
    for (i, x) in [0.05, PI / 6.0, QUARTER, 2.0, PI].into_iter().enumerate() {
        let start = if i % 2 == 0 {
            askew()
        } else {
            RigidMotion::world()
        };
        let across = 1000.0 / x.cos().abs().max(0.1);
        for (name, legs) in [
            (
                "rings 1 and 1.5",
                vec![turn(1000.0, 0.7, 1.0), turn(1500.0, 0.7 + x, 0.9)],
            ),
            (
                "one ring",
                vec![turn(1000.0, 0.0, 1.0), turn(1000.0, x, 0.9)],
            ),
            (
                "centres square across",
                vec![turn(1000.0, 0.0, 1.0), turn(across, x, 0.05)],
            ),
            (
                "a straight between",
                vec![
                    turn(1000.0, 0.7, 1.0),
                    Leg::Straight(400.0),
                    turn(1500.0, 0.7 + x, 0.9),
                ],
            ),
        ] {
            let name = format!("{name}, turned {x}");
            let (text, want) = written(start, &legs, Off::default());
            let body = read(&text).unwrap_or_else(|e| panic!("{name}: {}", e.render()));
            holds(&name, &body, want * 1e-9);
            let made = made_of(&body);
            assert_eq!(
                made.get("edge structural"),
                Some(&(2 * (legs.len() - 1))),
                "{name}: {made:?}"
            );
        }
    }
}

/// The file of `legs` with a wall moved `miss` metres off its neighbour's
/// section circle, the way `unit` moves it.
fn moved(legs: &[Leg], unit: Off, miss: f64) -> Result<AtRestBody<f64>, StepImportError> {
    // The file is in mm.
    let by = miss * 1e3;
    let off = Off {
        leg: 1,
        out: unit.out * by,
        along: unit.along * by,
        tube: unit.tube * by,
        lean: unit.lean * by,
        tip: unit.tip * by,
        flip: unit.flip,
    };
    read(&written(RigidMotion::world(), legs, off).0)
}

const OUT: Off = Off {
    leg: 1,
    out: 1.0,
    along: 0.0,
    tube: 0.0,
    lean: 0.0,
    tip: 0.0,
    flip: false,
};
const ALONG: Off = Off {
    out: 0.0,
    along: 1.0,
    ..OUT
};
const WIDE: Off = Off {
    out: 0.0,
    tube: 1.0,
    ..OUT
};
/// Leaned by what moves the end of the bend's ring by one unit.
const LEAN: Off = Off {
    out: 0.0,
    lean: 1.0 / 1500.0,
    ..OUT
};

fn two_bends() -> [Leg; 2] {
    [turn(1000.0, 0.0, 1.0), turn(1500.0, 2.0, 0.9)]
}

fn into_a_straight() -> [Leg; 2] {
    [turn(1500.0, 0.0, 0.9), Leg::Straight(400.0)]
}

/// Two walls whose section circles stand within ε of each other are
/// joined, on the circle built for them.
#[test]
fn walls_whose_section_circles_agree_within_eps_are_joined() {
    // Leaned by what moves the tube's rim by one unit, which the far end of
    // the straight stands off by more.
    let rim = Off {
        lean: 1.0 / R,
        ..LEAN
    };
    for (name, legs, unit, part) in [
        ("two bends, along", two_bends(), ALONG, 0.9),
        ("a straight, wider", into_a_straight(), WIDE, 0.9),
        ("a straight, leaned", into_a_straight(), rim, 0.4),
    ] {
        let body = moved(&legs, unit, part * tol().eps())
            .unwrap_or_else(|e| panic!("{name}: {}", e.render()));
        assert_eq!(made_of(&body).get("edge structural"), Some(&2), "{name}");
    }
}

/// **The arcs of a joint stand on one circle whichever way round each is
/// stated**, which gives the two walls to it in either order: the second of
/// two bends off by up to 0.9 ε, one arc turned.
#[test]
fn a_joint_whose_arcs_are_stated_opposite_ways_is_one_circle() {
    let off_by = |unit: Off, flip| Off { flip, ..unit };
    let tip = Off {
        out: 0.0,
        tip: 1.0 / 1500.0,
        ..OUT
    };
    // Tipped by more, the far end of the bend stands off its edges.
    for (name, unit, parts) in [
        ("along", ALONG, [0.4, 0.9]),
        ("out", OUT, [0.4, 0.9]),
        ("tipped", tip, [0.2, 0.4]),
    ] {
        for part in parts {
            let [plain, turned] = [false, true]
                .map(|flip| moved(&two_bends(), off_by(unit, flip), part * tol().eps()));
            match (plain, turned) {
                (Ok(plain), Ok(turned)) => {
                    let [a, b] = [&plain, &turned].map(|body| joints(body));
                    assert_eq!(a.len(), b.len(), "{name}, {part} ε");
                    let apart = a.iter().zip(&b).map(|(a, b)| a.distance(*b));
                    let most = apart.fold(0.0, f64::max);
                    assert!(most < 1e-13, "{name}, {part} ε: {most:e} apart");
                    let made = made_of(&turned);
                    assert_eq!(made.get("edge structural"), Some(&2), "{name}: {made:?}");
                }
                (plain, turned) => panic!(
                    "{name}, {part} ε: {:?} plain, {:?} turned",
                    plain.err().map(|e| e.render()),
                    turned.err().map(|e| e.render())
                ),
            }
        }
    }
}

/// **Where the walls place their joint, it does not follow the printed
/// edge**, so it cannot drift from one round trip to the next: rings of
/// 1 m and 1.1 m, one moved a twentieth of ε, touch half of ε from the edge
/// the file states, and the joint is built where they touch.
#[test]
fn a_joint_the_walls_place_stands_where_they_place_it() {
    let legs = [turn(1000.0, 0.0, 1.0), turn(1100.0, 0.0, 0.9)];
    let body = moved(&legs, ALONG, 0.05 * tol().eps()).unwrap_or_else(|e| panic!("{}", e.render()));
    let bends: Vec<_> = body
        .faces()
        .map(|(_, face)| body.get_surface(face.surface).unwrap().clone())
        .filter(|surface| matches!(surface, geom::Surface::Torus { .. }))
        .collect();
    let band = geom_core::Band::linear(tol()).unwrap();
    let stated = Point3::new(1.0 - 1f64.cos(), 0.0, 1f64.sin());
    // The one the walls place, whatever is printed beside it.
    let beside = geom_brep::Beside {
        center: stated,
        line: None,
        middle: stated,
    };
    let own = geom_brep::shared_curves(
        &bends[0],
        &bends[bends.len() - 1],
        &beside,
        geom_brep::ExtentBall::point(stated),
        geom_core::test_support::fixture_lever(1.0),
    )
    .into_iter()
    .find(|curve| curve.kind() == geom_brep::CurveKind::Leg && !curve.as_printed())
    .map(|curve| curve.read(band));
    let Some(Ok(Some((Curve3::Circle(own), geom_brep::SharedCurveTag::Touching)))) = own else {
        panic!("{own:?}");
    };
    let own = own.frame().origin();
    assert!(own.distance(stated) > 0.1 * tol().eps(), "the file's place");
    let off = joints(&body).into_iter().map(|at| at.distance(own));
    let nearest = off.fold(f64::INFINITY, f64::min);
    assert!(nearest < 1e-13, "{nearest:e} off the walls' own place");
}

/// **A bend tipped within ε at its own ring joins a ring of any size**: a
/// lean is counted at the tube, which is what it moves.
#[test]
fn a_bend_tipped_within_eps_joins_a_much_larger_ring() {
    let small = 300.0;
    let tip = Off {
        out: 0.0,
        tip: 1.0 / small,
        ..OUT
    };
    for ring in [5000.0, 20_000.0, 100_000.0] {
        for toward in [0.0, 2.0, PI] {
            // A quarter turn, whose end the tip leaves square to the bend.
            let legs = [turn(ring, 0.0, 300.0 / ring), turn(small, toward, QUARTER)];
            for part in [0.1, 0.3] {
                let name = format!("ring {ring} into {small} toward {toward}, {part} of ε");
                let body = moved(&legs, tip, part * tol().eps())
                    .unwrap_or_else(|e| panic!("{name}: {}", e.render()));
                assert_eq!(made_of(&body).get("edge structural"), Some(&2), "{name}");
            }
        }
    }
}

/// **A wall further off is not joined**: at three ε the circle's reading
/// is undecided and refuses as that, and at a clear miss there is no
/// circle to join on.
#[test]
fn a_wall_off_its_neighbours_section_circle_refuses() {
    // Clear of the run's band and of the file's own uncertainty.
    let clear = 1e3 * tol().eps().max(1e-9);
    match moved(&into_a_straight(), OUT, 3.0 * tol().eps()) {
        Err(e @ StepImportError::BuildEscalated { source, .. }) => {
            assert_eq!(source.predicate, SectionCircleRead::Circles.erased());
            let told = e.render();
            assert!(
                told.contains("so they touch along it") && !told.contains("tolerance below"),
                "only touching joins the walls: {told}"
            );
        }
        other => panic!("three ε off: {:?}", other.map(|b| made_of(&b))),
    }
    // A clear miss leaves the walls tangent there, on no circle.
    for (name, legs, unit) in [
        ("two bends, along", two_bends(), ALONG),
        ("a straight, out", into_a_straight(), OUT),
    ] {
        match moved(&legs, unit, clear) {
            Err(StepImportError::NotYetSupported { what, .. }) => assert!(
                what.contains("along no circle of theirs"),
                "{name}, clear: {what}"
            ),
            other => panic!("{name}, clear: {:?}", other.map(|b| made_of(&b))),
        }
    }
    // A lean leaves the edge's middle off the walls' section.
    match moved(&into_a_straight(), LEAN, clear) {
        Err(StepImportError::Interpretation {
            refusal:
                InterpretationRefusal::EvidenceMiss {
                    reading: InterpretationReading::EdgeOnDescription,
                    ..
                },
            ..
        }) => {}
        other => panic!("a straight, leaned: {:?}", other.map(|b| made_of(&b))),
    }
}

/// **Walls joined at the file's uncertainty and apart at the run's refuse,
/// and say so**: a hundred ε off, in a file that states an uncertainty of a
/// thousand.
#[test]
fn walls_joined_in_the_file_and_apart_in_the_run_refuse() {
    // The file is in mm.
    let by = 100.0 * tol().eps() * 1e3;
    let eps_in = format!("1.E{}", (tol().eps() * 1e6).log10().round());
    for (name, legs, off) in [
        ("two bends, along", two_bends(), Off { along: by, ..ALONG }),
        (
            "a straight, wider",
            into_a_straight(),
            Off { tube: by, ..WIDE },
        ),
    ] {
        let text = written(RigidMotion::world(), &legs, off).0;
        let stated = "LENGTH_MEASURE(1.E-6)";
        assert!(text.contains(stated), "{name}: the file states 1.E-6 mm");
        let text = text.replace(stated, &format!("LENGTH_MEASURE({eps_in})"));
        match read(&text) {
            Err(StepImportError::NotYetSupported { what, .. }) => assert!(
                what.contains("tangent at the file's band and"),
                "{name}: {what}"
            ),
            other => panic!("{name}: {:?}", other.map(|b| made_of(&b))),
        }
    }
}

/// `legs` imports with its volume and its walls, and each edge on a closed
/// form: a marched section's would be a spline.
fn tapers(name: &str, start: RigidMotion<f64>, legs: &[Leg], bore: Option<f64>) -> AtRestBody<f64> {
    let (text, want) = written_hollow(start, legs, Off::default(), bore);
    let body = read(&text).unwrap_or_else(|e| panic!("{name}: {}", e.render()));
    // A slight cone's volume is read from its apex, far down its axis.
    let slight = legs
        .iter()
        .any(|leg| matches!(leg, Leg::Taper { length, to } if (to - R).abs() < 0.02 * length));
    let part = if slight { 1e-12 } else { 1e-13 };
    holds_within(name, &body, want * 1e-9, part);
    let walls = 2 * (1 + usize::from(bore.is_some()));
    for (kind, legs) in [
        (
            "face cone",
            legs.iter()
                .filter(|leg| matches!(leg, Leg::Taper { .. }))
                .count(),
        ),
        (
            "face torus",
            legs.iter()
                .filter(|leg| matches!(leg, Leg::Turn { .. } | Leg::Flare { .. }))
                .count(),
        ),
    ] {
        let faces = faces_of(&body).get(kind).copied().unwrap_or_default();
        assert_eq!(faces, walls * legs, "{name}: {kind}");
    }
    for (key, edge) in body.edges() {
        let curve = body
            .get_curve_geom(edge.curve)
            .unwrap()
            .certified()
            .unwrap();
        assert!(
            matches!(curve.carrier(), Curve3::Circle(_) | Curve3::Line(_)),
            "{name}: edge {key:?} on {:?}",
            curve.carrier()
        );
    }
    body
}

fn taper(to: f64) -> Leg {
    Leg::Taper { length: 500.0, to }
}

/// **A taper between two bends imports on the circles it meets them at**,
/// the second bend out of the first's plane.
#[test]
fn a_taper_between_two_bends_imports_on_its_circles() {
    tapers(
        "between",
        askew(),
        &[turn(1000.0, 0.7, 1.0), taper(150.0), turn(800.0, 2.0, 0.9)],
        None,
    );
}

/// A taper at either end of a bend, narrowing from it and widening, from
/// a hair off a cylinder to nearly flat; a hollow one; and one between a
/// straight and a bend.
#[test]
fn a_taper_at_either_end_of_a_bend_imports_on_its_circles() {
    let bend = turn(1000.0, 0.7, 1.0);
    let flat = |to| Leg::Taper { length: 1.0, to };
    for (i, (name, legs, bore)) in [
        ("narrowing out", vec![bend, taper(150.0)], None),
        ("widening out", vec![bend, taper(400.0)], None),
        ("narrowing in", vec![taper(150.0), bend], None),
        ("widening in", vec![taper(400.0), bend], None),
        ("half-angle 0.01", vec![bend, taper(255.0)], None),
        ("nearly flat", vec![bend, flat(200.0)], None),
        (
            "a tight bend",
            vec![turn(251.0, 0.7, 2.0), taper(400.0)],
            None,
        ),
        ("hollow", vec![bend, taper(150.0)], Some(0.8)),
        (
            "after a straight",
            vec![Leg::Straight(300.0), taper(150.0), bend],
            None,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let start = if i % 2 == 0 {
            askew()
        } else {
            RigidMotion::world()
        };
        tapers(name, start, &legs, bore);
    }
}

/// A taper whose width misses the bend's by three ε is undecided on the
/// circle's reading, and refuses as that.
#[test]
fn a_taper_off_the_section_circle_refuses_in_band() {
    let legs = [turn(1000.0, 0.7, 1.0), taper(150.0)];
    match moved(&legs, WIDE, 3.0 * tol().eps()) {
        Err(e @ StepImportError::BuildEscalated { source, .. }) => {
            assert_eq!(source.predicate, SectionCircleRead::Circles.erased());
            let told = e.render();
            assert!(
                told.contains("meet along the circle") && !told.contains("tolerance below"),
                "only meeting there joins the walls: {told}"
            );
        }
        other => panic!("three ε wide: {:?}", other.map(|b| made_of(&b))),
    }
}

/// **A ball on a bend's end round-trips on the circle it meets it at**: a
/// ball wider than the pipe, united with it, whose centre stands behind the
/// end on the pipe's own line. The union states the circle by a point on it,
/// and the import by the row it is of both walls.
#[test]
fn a_ball_on_a_bends_end_comes_back_on_its_circle() {
    let (behind, radius) = (0.1, TUBE.hypot(0.1));
    let elbow = pipe(&[TUBE], 0.0, &[bend(1.0, 1.0)]);
    let ball = turned(vec![
        (Point2::new(0.0, -behind - radius), 1.0),
        (Point2::new(0.0, -behind + radius), 0.0),
    ]);
    let knob = united(&elbow, &ball);
    // The bend, and the ball less its cap past the end.
    let cap = radius - behind;
    let want =
        PI * TUBE * TUBE + PI * (4.0 * radius.powi(3) - cap * cap * (3.0 * radius - cap)) / 3.0;
    let back = made_of(&round_trip("knob", &knob, want));
    let mut sent = made_of(&knob);
    let rows = back.get("edge structural").copied().unwrap_or(0);
    assert_eq!(rows, 2, "the circle's two halves: {back:?}");
    *sent.get_mut("edge witness").expect("the union's circle") -= rows;
    assert_eq!(sent.insert("edge structural".to_owned(), rows), None);
    assert_eq!(back, sent);
}

/// The half profile `(x, z)` with its bulges, turned about the pipe's line.
fn turned(half: Vec<(Point2<f64>, f64)>) -> AtRestBody<f64> {
    let upright = RigidMotion::rotation(UnitVec3::exact_x(), QUARTER).expect("a turn");
    let half = Profile::new(SketchPlane::from_frame(upright), vec![bulge_loop(half)])
        .validate(tol())
        .expect("the half profile validates");
    let about = RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    sweep::revolve(&half, about, sweep::Revolution::Full, tol())
        .expect("a turned body")
        .body
}

fn united(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> AtRestBody<f64> {
    match topo::union(a, b, tol()) {
        Ok(topo::BooleanResult::Body(body)) => {
            topo::test_support::finished("the union", body.body.into_body(), tol())
        }
        other => panic!("they join: {other:?}"),
    }
}

/// **A bend that opens on a flare round-trips on the circle they meet at**:
/// a quarter fillet of 0.1 m about the pipe's line, united with the pipe
/// where the bend starts, tangent to it.
#[test]
fn a_bend_that_opens_on_a_flare_comes_back_on_its_circle() {
    let elbow = pipe(&[TUBE], 0.0, &[bend(1.0, 1.0)]);
    let r = 0.1;
    let flare = turned(vec![
        (Point2::new(0.0, -r), 0.0),
        (Point2::new(TUBE + r, -r), -(PI / 8.0).tan()),
        (Point2::new(TUBE, 0.0), 0.0),
        (Point2::new(0.0, 0.0), 0.0),
    ]);
    let body = united(&elbow, &flare);
    // π∫(c - r cos)² r cos over a quarter turn, c the fillet's centre line.
    let c = TUBE + r;
    let opening = PI * r * (c * c - c * r * QUARTER + 2.0 * r * r / 3.0);
    let back = round_trip("flare", &body, PI * TUBE * TUBE + opening);
    assert_eq!(faces_of(&back), faces_of(&body));
    // The joint is a row of both walls' charts, as a swept pipe's is.
    assert_eq!(made_of(&back).get("edge structural"), Some(&2));
}

/// **A flare or a bulb on a bend imports on the circle it meets it at**, at
/// either end of the bend: touching it at the waist or round the outside,
/// and crossing it anywhere else. The circle is a row of both walls' charts
/// either way, and is stored as that: which it does is read off the body.
#[test]
fn a_flare_at_either_end_of_a_bend_imports_on_its_circles() {
    let bend = turn(1000.0, 0.7, 1.0);
    let flare = |from, to, bulb| Leg::Flare {
        fillet: 100.0,
        from,
        to,
        bulb,
    };
    for (i, (name, legs, touching)) in [
        ("tangent", vec![bend, flare(0.0, 1.0, false)], 1),
        ("a full quarter", vec![bend, flare(0.0, QUARTER, false)], 1),
        (
            "tangent, into the bend",
            vec![flare(-1.0, 0.0, false), bend],
            1,
        ),
        ("a bulb", vec![bend, flare(0.0, 1.0, true)], 1),
        ("sloped", vec![bend, flare(0.5, 1.3, false)], 0),
        ("a sloped bulb", vec![bend, flare(-0.6, 0.9, true)], 0),
        (
            "a waist between two bends",
            vec![bend, flare(-0.6, 0.6, false), turn(800.0, 2.0, 0.9)],
            0,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let start = if i % 2 == 0 {
            askew()
        } else {
            RigidMotion::world()
        };
        let body = tapers(name, start, &legs, None);
        let rows: Vec<_> = (body.edges())
            .filter(|(_, edge)| {
                let curve = body.get_curve_geom(edge.curve).unwrap();
                matches!(
                    curve.certified().unwrap().description(),
                    EdgeDescription::Intersection {
                        selector: CurveSelector::Structural(_),
                        ..
                    }
                )
            })
            .map(|(key, _)| topo::query::edge_turn(&body, key).expect("the joint has a class"))
            .collect();
        assert_eq!(rows.len(), 2 * (legs.len() - 1), "{name}");
        let smooth = rows.iter().filter(|&&t| t == topo::query::EdgeTurn::Smooth);
        assert_eq!(smooth.count(), 2 * touching, "{name}");
    }
}

/// A flare three ε off the bend's section circle, across the pipe or in its
/// width, is undecided there, and no smaller tolerance is offered. Along the
/// pipe the circle is a row of both walls still, and whether they touch on
/// it is not asked: what the file misses is the flare's far rim, printed off
/// its wall, or a vertex on it, by which of the two reads in the band.
#[test]
fn a_flare_off_the_section_circle_refuses_in_band() {
    let flare = Leg::Flare {
        fillet: 100.0,
        from: 0.0,
        to: 1.0,
        bulb: false,
    };
    for (name, unit) in [("across", OUT), ("wide", WIDE)] {
        match moved(&[turn(1000.0, 0.7, 1.0), flare], unit, 3.0 * tol().eps()) {
            Err(e @ StepImportError::BuildEscalated { source, .. }) => {
                let circles = SectionCircleRead::Circles.erased();
                assert_eq!(source.predicate, circles, "{name}");
                let told = e.render();
                assert!(told.contains("meet along the circle"), "{name}: {told}");
                assert!(!told.contains("tolerance below"), "{name}: {told}");
            }
            other => panic!("{name}, three ε off: {:?}", other.map(|b| made_of(&b))),
        }
    }
    let refused = moved(&[turn(1000.0, 0.7, 1.0), flare], ALONG, 3.0 * tol().eps());
    assert!(
        matches!(
            refused,
            Err(StepImportError::Interpretation {
                refusal: InterpretationRefusal::MissInBand {
                    reading: InterpretationReading::EdgeOnDescription
                        | InterpretationReading::VertexBuilt,
                    ..
                },
                ..
            })
        ),
        "along, three ε off: {:?}",
        refused.map(|b| made_of(&b))
    );
}

/// **A long fillet that leaves the bend almost tangent comes back**, on a
/// joint that is a row of both walls: it starts many ε of its arc past its
/// waist, where its slope moves the pipe's rim by a fraction of ε.
#[test]
fn a_long_fillet_almost_tangent_to_the_bend_comes_back() {
    let elbow = pipe(&[TUBE], 0.0, &[bend(1.0, 1.0)]);
    for (fillet, past) in [(10.0, 5.0), (40.0, 20.0), (40.0, -20.0)] {
        let name = format!("a fillet of {fillet} m, {past} ε past its waist");
        let start = past * tol().eps() / fillet;
        let turn = 0.4 / fillet;
        let end = start + turn;
        let flare = turned(vec![
            (Point2::new(0.0, fillet * (start.sin() - end.sin())), 0.0),
            (
                Point2::new(
                    TUBE + fillet * (start.cos() - end.cos()),
                    fillet * (start.sin() - end.sin()),
                ),
                -(turn / 4.0).tan(),
            ),
            (Point2::new(TUBE, 0.0), 0.0),
            (Point2::new(0.0, 0.0), 0.0),
        ]);
        let body = united(&elbow, &flare);
        let native = body
            .measure(topo::test_support::pinned_resolution::<f64>(tol()))
            .expect("it measures")
            .enclosure;
        let back = round_trip(&name, &body, native.volume);
        assert_eq!(faces_of(&back), faces_of(&body), "{name}");
        let made = made_of(&back);
        assert_eq!(made.get("edge structural"), Some(&2), "{name}: {made:?}");
    }
}

/// A rod of radius 200 mm bent through one radian on a ring of 1 m, in a
/// file as exact as the run: solid to half a radian, and from there on **a
/// wall folded back on itself**, its inner side a second record of the torus
/// `wider` mm off the outer one and facing the other way. The two sides meet
/// along the far rim, in no thickness.
fn a_rod_folded_back(wider: f64, eps_in: f64) -> String {
    const RING: f64 = 1000.0;
    const WALL: f64 = 200.0;
    let mut t = Text::default();
    // At turn `th`, the point `out` of the ring's axis.
    let at = |th: f64, out: f64| [RING - out * th.cos(), 0.0, out * th.sin()];
    let stations = [0.0, 0.5, 1.0];
    let ends = stations.map(|th| [RING + WALL, RING - WALL].map(|out| t.vertex(at(th, out))));
    let normal = |th: f64| [th.sin(), 0.0, th.cos()];
    let rims = [0, 1, 2].map(|i| {
        let th = stations[i];
        let toward = [-th.cos(), 0.0, th.sin()];
        let circle = t.circle(at(th, RING), normal(th), toward, WALL);
        let [a, b] = ends[i];
        [t.edge(a, b, circle), t.edge(b, a, circle)]
    });
    let centre = [RING, 0.0, 0.0];
    let (axis, start) = ([0.0, 1.0, 0.0], [-1.0, 0.0, 0.0]);
    let longs = [0, 1].map(|side| {
        let out = [RING + WALL, RING - WALL][side];
        let circle = t.circle(centre, axis, start, out);
        [0, 1].map(|from| t.edge(ends[from][side], ends[2][side], circle))
    });
    let mut torus = |ring: f64| {
        let frame = t.frame(centre, axis, start);
        t.add(format!("TOROIDAL_SURFACE('',#{frame},{ring:?},{WALL:?})"))
    };
    let (outer, inner) = (torus(RING), torus(RING + wider));
    let [[a, a_far], [b, b_far]] = longs;
    let [near, inside, far] = rims;
    let mut plane = |th: f64, up: f64| {
        let frame = t.frame(at(th, RING), normal(th).map(|x| up * x), [0.0, 1.0, 0.0]);
        t.add(format!("PLANE('',#{frame})"))
    };
    let (cap, disc) = (plane(0.0, -1.0), plane(0.5, 1.0));
    let faces = [
        t.face(cap, &[(near[1], false), (near[0], false)]),
        t.face(disc, &[(inside[0], true), (inside[1], true)]),
        t.face(
            outer,
            &[(near[0], true), (b, true), (far[0], false), (a, false)],
        ),
        t.face(
            outer,
            &[(near[1], true), (a, true), (far[1], false), (b, false)],
        ),
        t.face_sensed(
            inner,
            &[
                (inside[0], false),
                (a_far, true),
                (far[0], true),
                (b_far, false),
            ],
            false,
        ),
        t.face_sensed(
            inner,
            &[
                (inside[1], false),
                (b_far, true),
                (far[1], true),
                (a_far, false),
            ],
            false,
        ),
    ];
    t.solid(&faces, &format!("{:?}", eps_in * 1e3).replace('e', "E"))
}

/// **A wall folded back on itself is no wall**: the build reads the two
/// records of its torus to touch along the far rim, as they do, and says
/// nothing of the sides that their faces lie on. The at-rest gate refuses the
/// body, by the two faces that lie flat against each other. Red if the edge
/// built is ever taken for a sound one.
#[test]
fn a_rod_whose_wall_folds_back_on_itself_is_refused_at_rest() {
    let eps = tol().eps();
    for wider in [0.0, 0.3 * eps * 1e3] {
        let refused = read(&a_rod_folded_back(wider, eps)).expect_err("no body");
        let said = refused.render();
        assert!(
            said.contains("lie flat against each other from opposite sides"),
            "{wider}: {said}"
        );
    }
}

/// **Two records that the file reads as one torus are said to be that**,
/// where the run leaves whether they touch undecided: to move them until
/// they do would make a wall of no thickness.
#[test]
fn a_torus_stated_twice_and_facing_both_ways_is_said_to_be_one() {
    let eps = tol().eps();
    let refused = read(&a_rod_folded_back(5.0 * eps * 1e3, 1e3 * eps)).expect_err("no body");
    let said = refused.render();
    assert!(said.contains("state twice"), "{said}");
}

/// A bar whose side is two arcs of radius 1 m and `near` more,
/// tangent where they meet, bent round an axis, so that the side is two tori
/// about one axis; its other sides are square to that axis or round it. It is
/// written at an uncertainty of `near`, **which leaves undecided
/// whether the two tori are one**, and which the run tells apart.
fn a_bar_of_two_near_arcs(near: f64) -> String {
    let on = |c: Vec2<f64>, r: f64, a: f64| Point2::new(c.x + r * a.cos(), c.y + r * a.sin());
    let (origin, r) = (Vec2::new(0.0, 0.0), 1.0);
    let joint = on(origin, r, 0.5);
    let wider = Vec2::new(joint.x, joint.y) * -near;
    let end = on(wider, r + near, 1.0);
    let bulge = (0.125_f64).tan();
    let section = bulge_loop(vec![
        (Point2::new(r, 0.0), bulge),
        (joint, bulge),
        (end, 0.0),
        (Point2::new(0.1, end.y), 0.0),
        (Point2::new(0.1, 0.0), 0.0),
    ]);
    let profile = Profile::new(SketchPlane::xy(), vec![section])
        .validate(tol())
        .expect("the section validates");
    let body = path_sweep(&profile, &[bend(-3.0, 0.7)], tol())
        .expect("the bar sweeps")
        .body;
    let options = step_export::StepOptions {
        uncertainty_m: Some(near),
        ..Default::default()
    };
    step_export::step_string(&body, &options, tol()).expect("the bar exports")
}

/// **What the file leaves undecided, the run's band may decide of the file's
/// own numbers and of no others.** The bar comes back as it is written, its
/// two tori read to touch at the run's ε. With one of them printed a third of
/// the uncertainty off the axis, the snap puts it back on the axis, and the
/// run would read the same touch: but the file no longer says so, so the
/// edge is the file's ambiguity.
///
/// Mutant: `healed` not set by the snap.
#[test]
fn a_wall_that_import_moved_is_read_at_the_files_band() {
    // Far past the run's band, and no less than the sweep builds at a fine ε.
    let near = (1e3 * tol().eps()).max(1e-4);
    let text = a_bar_of_two_near_arcs(near);
    let back = read(&text).unwrap_or_else(|e| panic!("{}", e.render()));
    assert_eq!(faces_of(&back)["face torus"], 2);

    // The point that the second torus's axis stands on.
    let last = text.rfind("= TOROIDAL_SURFACE").expect("a torus");
    let entity = |id: &str| {
        let head = format!("\n{id} = ");
        text.split(&head).nth(1).unwrap().lines().next().unwrap()
    };
    let named = |s: &str| {
        let from = s.find('#').unwrap();
        s[from..].split([',', ')']).next().unwrap().to_owned()
    };
    let point = named(entity(&named(&text[last..])));
    let stated = entity(&point);
    let x = stated.split(['(', ',']).nth(3).unwrap().trim();
    let aside = x.parse::<f64>().unwrap() - 0.3 * near;
    let moved = text.replace(
        &format!("\n{point} = {stated}"),
        &format!("\n{point} = {}", stated.replace(x, &format!("{aside:?}"))),
    );
    assert_ne!(moved, text);
    let refused = read(&moved).expect_err("no body");
    assert!(
        matches!(refused, StepImportError::Interpretation { .. }),
        "{}",
        refused.render()
    );
}
