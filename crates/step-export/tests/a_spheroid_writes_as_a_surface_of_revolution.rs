//! **A spheroid face writes as a `SURFACE_OF_REVOLUTION` over its half
//! meridian**, held by a reading of the file that shares no code with the
//! writer: the records are parsed back, the surface is rebuilt from the
//! entity's own definition, and its points and its outward normal are
//! compared with the kernel's. Each body is a revolve's, at rest.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI, TAU};
use std::collections::HashMap;

use crate::common::{self, WHOLE, lower_zone, spheroid};
use crate::m5_pr13_curved::{placement, real, records, refs, top_args, triple};
use geom::Surface;
use geom_core::{Ellipse2, Point2, Point3, RigidMotion, Tol, UnitVec2, UnitVec3, Vec2, Vec3};
use step_export::{StepOptions, step_string};
use sweep::Revolution;
use topo::{AtRestBody, Body};

type Records = HashMap<u64, (String, String)>;

fn vector([x, y, z]: [f64; 3]) -> Vec3<f64> {
    Vec3::new(x, y, z)
}

/// A conic as its record defines it: `P(t) = centre + x·(first·cos t) +
/// y·(second·sin t)`, with `y = z × x` of its placement.
struct Conic {
    centre: Point3<f64>,
    first: Vec3<f64>,
    second: Vec3<f64>,
}

impl Conic {
    /// The `CIRCLE` or `ELLIPSE` at `id`, and `None` for any other curve.
    fn read(recs: &Records, id: u64) -> Option<Self> {
        let (keyword, args) = &recs[&id];
        let args = top_args(args);
        let (first, second) = match keyword.as_str() {
            "CIRCLE" => (real(&args[2]), real(&args[2])),
            "ELLIPSE" => (real(&args[2]), real(&args[3])),
            _ => return None,
        };
        let (centre, z, x) = placement(recs, refs(&args[1])[0]);
        let (z, x) = (vector(z), vector(x));
        Some(Self {
            centre: Point3::origin() + vector(centre),
            first: x * first,
            second: z.cross(x) * second,
        })
    }

    fn at(&self, t: f64) -> Point3<f64> {
        self.centre + self.first * t.cos() + self.second * t.sin()
    }

    /// The parameter of `p`, on the conic, in `[0, 2π)`.
    fn parameter(&self, p: Point3<f64>) -> f64 {
        let along = |axis: Vec3<f64>| (p - self.centre).dot(axis) / axis.dot(axis);
        along(self.second).atan2(along(self.first)).rem_euclid(TAU)
    }
}

/// A rational `B_SPLINE_CURVE_WITH_KNOTS`, as its record defines it.
struct Spline {
    degree: usize,
    /// Every knot, as often as its multiplicity says.
    knots: Vec<f64>,
    /// The control points from the origin, each beside its weight.
    control: Vec<(Vec3<f64>, f64)>,
}

impl Spline {
    fn read(recs: &Records, id: u64) -> Self {
        let record = &recs[&id].1;
        let after = |start: &str| {
            let (_, rest) = record.split_once(start).expect(start);
            rest
        };
        let list = |text: &str| -> Vec<String> {
            let items = text.split_once('(').unwrap().1.split_once(')').unwrap().0;
            items.split(", ").map(str::to_owned).collect()
        };
        let curve = after(" B_SPLINE_CURVE(");
        let knots = after("B_SPLINE_CURVE_WITH_KNOTS(");
        let (often, values) = (list(knots), list(knots.split_once(')').unwrap().1));
        let weights = list(after("RATIONAL_B_SPLINE_CURVE("));
        let points = list(curve);
        assert_eq!(points.len(), weights.len(), "a weight a point: {record}");
        Self {
            degree: curve.split_once(',').unwrap().0.parse().unwrap(),
            knots: often
                .iter()
                .zip(&values)
                .flat_map(|(n, t)| std::iter::repeat_n(real(t), n.parse().unwrap()))
                .collect(),
            control: points
                .iter()
                .zip(&weights)
                .map(|(p, w)| (vector(triple(&recs[&refs(p)[0]])), real(w)))
                .collect(),
        }
    }

    /// The parameters that the curve runs between.
    fn ends(&self) -> (f64, f64) {
        (self.knots[self.degree], self.knots[self.control.len()])
    }

    /// The point and its derivative at `t`, by de Boor's recurrence on the
    /// weighted points: the last step's two points give both.
    fn at(&self, t: f64) -> (Point3<f64>, Vec3<f64>) {
        let (p, k) = (self.degree, &self.knots);
        let span = (p..self.control.len()).rfind(|&i| k[i] <= t && k[i] < k[i + 1]);
        let span = span.expect("a parameter on the curve");
        let mut d: Vec<(Vec3<f64>, f64)> = (span - p..=span)
            .map(|i| (self.control[i].0 * self.control[i].1, self.control[i].1))
            .collect();
        let mut rate = d[0];
        for r in 1..=p {
            for j in (r..=p).rev() {
                let (lo, hi) = (k[span - p + j], k[span + 1 + j - r]);
                let ((a, u), (b, v)) = (d[j - 1], d[j]);
                if r == p {
                    let by = f64::from(u32::try_from(p).unwrap()) / (hi - lo);
                    rate = ((b - a) * by, (v - u) * by);
                }
                let s = (t - lo) / (hi - lo);
                d[j] = (a * (1.0 - s) + b * s, u * (1.0 - s) + v * s);
            }
        }
        let (top, w) = d[p];
        let point = top * (1.0 / w);
        (
            Point3::origin() + point,
            (rate.0 - point * rate.1) * (1.0 / w),
        )
    }
}

/// A `SURFACE_OF_REVOLUTION` as ISO 10303-42 defines it: `S(u, v)` is the
/// swept curve's `P(v)` turned by `u`, right-handed, about the axis line.
struct Revolved {
    swept: Spline,
    location: Point3<f64>,
    axis: Vec3<f64>,
}

impl Revolved {
    fn read(recs: &Records, id: u64) -> Self {
        let (keyword, args) = &recs[&id];
        assert_eq!(keyword, "SURFACE_OF_REVOLUTION");
        let [swept, axis_position] = refs(args)[..] else {
            panic!("a swept curve and an axis: {args}");
        };
        let (keyword, args) = &recs[&axis_position];
        assert_eq!(keyword, "AXIS1_PLACEMENT");
        let [location, axis] = refs(args)[..] else {
            panic!("a location and a direction: {args}");
        };
        Self {
            swept: Spline::read(recs, swept),
            location: Point3::origin() + vector(triple(&recs[&location])),
            axis: vector(triple(&recs[&axis])),
        }
    }

    fn turned(&self, w: Vec3<f64>, u: f64) -> Vec3<f64> {
        let k = self.axis;
        w * u.cos() + k * (k.dot(w) * (1.0 - u.cos())) + k.cross(w) * u.sin()
    }

    /// The point, and `∂u × ∂v`, the surface's own normal.
    fn at(&self, u: f64, v: f64) -> (Point3<f64>, Vec3<f64>) {
        let (p, rate) = self.swept.at(v);
        let out = self.turned(p - self.location, u);
        let normal = self.axis.cross(out).cross(self.turned(rate, u));
        (self.location + out, normal)
    }
}

fn export(body: &AtRestBody<f64>, name: &str) -> String {
    let options = StepOptions {
        product_name: name.to_owned(),
        uncertainty_m: Some(1e-9),
        ..StepOptions::default()
    };
    step_string(body, &options, Tol::witness()).unwrap()
}

/// A drum about `y`, one wider than the spheroid of radii 1 off `y` and `c`
/// along it, with the spheroid left out of it: its lower half, as a pit in
/// the drum's top, or the whole of it, as a cavity. The spheroid's face has
/// its material outside the spheroid.
fn holed(c: f64, whole: bool) -> Body<f64> {
    use profile::{Profile, RawLoop, Segment, SketchPlane};
    let p = Point2::new;
    let wall = |sweep| {
        Segment::Ellipse(Ellipse2 {
            centre: p(0.0, 0.0),
            principal: UnitVec2::exact_x(),
            semi_u: 1.0,
            semi_v: c,
            sweep,
        })
    };
    let (foot, top) = (-c - 1.0, if whole { c + 1.0 } else { 0.0 });
    let mut section = vec![
        (p(0.0, foot), Segment::Line),
        (p(2.0, foot), Segment::Line),
        (p(2.0, top), Segment::Line),
    ];
    if whole {
        section.push((p(0.0, top), Segment::Line));
        section.push((p(0.0, c), wall(-PI)));
    } else {
        section.push((p(1.0, 0.0), wall(-FRAC_PI_2)));
    }
    section.push((p(0.0, -c), Segment::Line));
    let tol = Tol::witness();
    let section = Profile::new(SketchPlane::xy(), vec![RawLoop::new(section)])
        .validate(tol)
        .unwrap();
    let axis = sweep::RevolveAxis {
        origin: p(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    let drum = sweep::revolve(&section, axis, Revolution::Full, tol).unwrap();
    drum.body.into_body()
}

/// `body` turned off every coordinate direction and carried away from the
/// origin.
fn posed(body: &Body<f64>) -> Body<f64> {
    let mut out = body.clone();
    for (about, angle) in [(UnitVec3::exact_x(), 1.1), (UnitVec3::exact_z(), 0.7)] {
        let turn = RigidMotion::rotation(about, angle).unwrap();
        out = topo::transform_rigid(&out, &turn).unwrap();
    }
    let by = RigidMotion::translation(Vec3::new(3.0, -2.0, 5.0)).unwrap();
    topo::transform_rigid(&out, &by).unwrap()
}

/// The faces of each void in the file. A void is an `ORIENTED_CLOSED_SHELL`
/// of orientation `.F.`: its shell with every face reversed.
fn voids(recs: &Records) -> Vec<Vec<u64>> {
    let oriented = recs
        .values()
        .filter(|(kw, _)| kw == "ORIENTED_CLOSED_SHELL");
    oriented
        .map(|(_, args)| {
            assert_eq!(top_args(args).last().map(String::as_str), Some(".F."));
            refs(&recs[&refs(args)[0]].1)
        })
        .collect()
}

/// Every spheroid face of `body`'s file against the kernel's: the surface
/// point for point over the kernel's own domain, the outward normal with
/// `same_sense` folded in, and each edge an arc of the surface that runs
/// from its first vertex to its second through the kernel's middle.
/// Answers the faces' `same_sense` flags, each turned by its shell's own
/// orientation, which a void's is written with ([`voids`]).
fn read_back(at: &str, body: &AtRestBody<f64>) -> Vec<bool> {
    let text = export(body, "part");
    ruststep::parser::parse(&text).unwrap_or_else(|e| panic!("{at}: Part 21: {e}"));
    let recs = records(&text);
    let ids = |keyword: &str| {
        let mut ids: Vec<u64> = recs
            .iter()
            .filter(|(_, (kw, _))| kw == keyword)
            .map(|(&id, _)| id)
            .collect();
        ids.sort_unstable();
        ids
    };
    let (faces, edges) = common::walk_order(body);
    let edges: HashMap<u64, topo::EdgeKey> = ids("EDGE_CURVE").into_iter().zip(edges).collect();
    let void_faces: Vec<u64> = voids(&recs).into_iter().flatten().collect();
    let mut senses = Vec::new();
    for (id, key) in ids("ADVANCED_FACE").into_iter().zip(faces) {
        let surface = body.face_surface(key).unwrap();
        let Surface::Spheroid { frame, radii } = surface else {
            continue;
        };
        let (a, c) = (radii.equatorial_radius(), radii.polar_radius());
        // Off the axis and along it, each as a share of its radius.
        let shares = |p: Point3<f64>| {
            let w = p - frame.origin();
            let height = w.dot(frame.axis());
            ((w - frame.axis() * height).norm() / a, height / c)
        };
        let args = top_args(&recs[&id].1);
        let written = Revolved::read(&recs, refs(&args[2])[0]);
        let same_sense = (args[3] == ".T.") != void_faces.contains(&id);
        let sense = body.get_face(key).unwrap().sense.same_sense();
        let near = 1e-14 * (10.0 + radii.greatest());
        let (from, to) = written.swept.ends();
        let mut before = None;
        for j in 0..=12 {
            let v = from + (to - from) * f64::from(j) / 12.0;
            // The latitude is read off the point and not off `v`, which is
            // the file's own. It has to climb from one pole to the other.
            let (off_axis, height) = shares(written.at(0.0, v).0);
            let latitude = height.atan2(off_axis);
            let pole = match j {
                0 => Some(-FRAC_PI_2),
                12 => Some(FRAC_PI_2),
                _ => None,
            };
            if let Some(pole) = pole {
                let miss = (latitude - pole).abs();
                assert!(miss < 1e-12, "{at}: the curve ends {miss} off a pole");
            }
            assert!(before.is_none_or(|b| b < latitude), "{at}: {v} turns back");
            before = Some(latitude);
            for i in 0..=8 {
                let u = TAU * f64::from(i) / 8.0;
                let (point, normal) = written.at(u, v);
                let miss = (point - surface.eval(u, latitude)).norm();
                assert!(miss < near, "{at}: ({u}, {v}) stands {miss} off");
                if pole.is_some() {
                    continue; // where `∂u` is zero
                }
                let outward =
                    |n: Vec3<f64>, sense: bool| n * (if sense { 1.0 } else { -1.0 } / n.norm());
                let read = outward(normal, same_sense);
                let kernel = outward(surface.normal(u, latitude), sense);
                let miss = (read - kernel).norm();
                assert!(miss < 1e-12, "{at}: ({u}, {v}): {read:?} for {kernel:?}");
            }
        }
        for bound in refs(&args[1]) {
            let edge_loop = refs(&recs[&bound].1)[0];
            for oriented in refs(&recs[&edge_loop].1) {
                let id = refs(&recs[&oriented].1)[0];
                let [start, end, curve] = refs(&recs[&id].1)[..] else {
                    panic!("{at}: an edge curve has two vertices and a curve");
                };
                let vertex =
                    |id: u64| Point3::origin() + vector(triple(&recs[&refs(&recs[&id].1)[0]]));
                let (start, end) = (vertex(start), vertex(end));
                let conic = Conic::read(&recs, curve).expect("a circle or an ellipse");
                let from = conic.parameter(start);
                let turn = (conic.parameter(end) - from).rem_euclid(TAU);
                // A closed edge's turn reads as zero, or as a whole one.
                let closed = (start - end).norm() < near;
                let turn = if closed { TAU } else { turn };
                for i in 0..=8 {
                    let p = conic.at(from + turn * f64::from(i) / 8.0);
                    let (off_axis, height) = shares(p);
                    let off = off_axis.hypot(height) - 1.0;
                    assert!(
                        off.abs() < 1e-12,
                        "{at}: edge #{id} is {off} off its surface"
                    );
                }
                assert!((conic.at(from) - start).norm() < near, "{at}: #{id} start");
                assert!(
                    (conic.at(from + turn) - end).norm() < near,
                    "{at}: #{id} end"
                );
                let kernel = body.edge(edges[&id]).unwrap().certified().unwrap();
                let (t0, t1) = kernel.params();
                let middle = kernel.carrier().eval(0.5 * (t0 + t1));
                let miss = (conic.at(from + 0.5 * turn) - middle).norm();
                assert!(miss < near, "{at}: #{id} runs the other way: {miss}");
            }
        }
        senses.push(same_sense);
    }
    senses
}

/// The file of the body that `body` makes with each polar radius, read back
/// ([`read_back`]), its one spheroid face written with `sense`: ten times as
/// long as it is wide, half as long again, and ten times as wide, each
/// upright at the origin and tilted away from it.
fn reads_back(name: &str, body: impl Fn(f64) -> Body<f64>, sense: bool) {
    for c in [10.0, 1.5, 0.1] {
        let upright = body(c);
        let tilted = posed(&upright);
        for (pose, body) in [("upright", upright), ("tilted", tilted)] {
            let at = format!("{name}, {pose}, {c}");
            assert_eq!(read_back(&at, &common::at_rest(&body)), [sense], "{at}");
        }
    }
}

/// **A face with both poles on it is the kernel's in the file**, whole and
/// a wedge. Mutants, each red here: the radii exchanged; the meridian run
/// from north to south, or the axis the other way round, which turns the
/// surface inside out; the axis line through the origin; a weight wrong.
#[test]
fn a_whole_spheroid_and_a_wedge_read_back() {
    reads_back("whole", |c| spheroid(c, WHOLE, Revolution::Full), true);
    reads_back(
        "wedge",
        |c| spheroid(c, WHOLE, Revolution::Partial(4.0)),
        true,
    );
}

/// **A face between two parallels is the kernel's in the file**: its closed
/// edges are whole circles.
#[test]
fn a_zone_reads_back() {
    reads_back(
        "zone",
        |c| spheroid(c, lower_zone(), Revolution::Full),
        true,
    );
}

/// **A face between two parallels and two meridians is the kernel's in the
/// file.**
#[test]
fn a_band_reads_back() {
    reads_back(
        "band",
        |c| spheroid(c, lower_zone(), Revolution::Partial(2.0)),
        true,
    );
}

/// **A pit's face is written `.F.`**, on the surface that the boss's is.
#[test]
fn a_pit_reads_back() {
    reads_back("pit", |c| holed(c, false), false);
}

/// **A cavity walled by a spheroid reads back**: the solid's one void has
/// the one face, written `.T.` in a shell that is written `.F.`, which is
/// the pit's `.F.` against the material. Mutants, each red here: the void's
/// face written with the kernel's own flag; its shell written `.T.`.
#[test]
fn a_cavity_walled_by_a_spheroid_reads_back() {
    reads_back("cavity", |c| holed(c, true), false);

    let recs = records(&export(&common::at_rest(&holed(1.5, true)), "part"));
    let [ref wall] = voids(&recs)[..] else {
        panic!("one void");
    };
    let [face] = wall[..] else {
        panic!("one face walls it: {wall:?}");
    };
    let args = top_args(&recs[&face].1);
    assert_eq!(recs[&refs(&args[2])[0]].0, "SURFACE_OF_REVOLUTION");
    assert_eq!(args[3], ".T.", "the void's own face is written reversed");
    assert!(recs.values().any(|(kw, _)| kw == "BREP_WITH_VOIDS"));
}
