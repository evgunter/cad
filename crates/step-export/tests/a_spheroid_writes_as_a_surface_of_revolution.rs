//! **A spheroid face writes as a `SURFACE_OF_REVOLUTION` over its meridian
//! `ELLIPSE`**, held by a reading of the file that shares no code with the
//! writer: the records are parsed back, the surface is rebuilt from the
//! entity's own definition, and its points and its outward normal are
//! compared with the kernel's.
//!
//! No door makes a spheroid that the at-rest gate reads, so each body is a
//! sphere's, stretched ([`common::stretched`]).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, TAU};
use std::collections::HashMap;

use crate::common::{self, stretched, unit_ball, unit_zone};
use crate::m5_pr13_curved::{placement, real, records, refs, top_args, triple};
use geom::Surface;
use geom_core::{Point3, RigidMotion, Tol, UnitVec3, Vec3};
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

    fn rate(&self, t: f64) -> Vec3<f64> {
        self.second * t.cos() - self.first * t.sin()
    }

    /// The parameter of `p`, on the conic, in `[0, 2π)`.
    fn parameter(&self, p: Point3<f64>) -> f64 {
        let along = |axis: Vec3<f64>| (p - self.centre).dot(axis) / axis.dot(axis);
        along(self.second).atan2(along(self.first)).rem_euclid(TAU)
    }
}

/// A `SURFACE_OF_REVOLUTION` as ISO 10303-42 defines it: `S(u, v)` is the
/// swept curve's `P(v)` turned by `u`, right-handed, about the axis line.
struct Revolved {
    swept: Conic,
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
        assert_eq!(recs[&swept].0, "ELLIPSE");
        let (keyword, args) = &recs[&axis_position];
        assert_eq!(keyword, "AXIS1_PLACEMENT");
        let [location, axis] = refs(args)[..] else {
            panic!("a location and a direction: {args}");
        };
        Self {
            swept: Conic::read(recs, swept).unwrap(),
            location: Point3::origin() + vector(triple(&recs[&location])),
            axis: vector(triple(&recs[&axis])),
        }
    }

    fn turned(&self, w: Vec3<f64>, u: f64) -> Vec3<f64> {
        let k = self.axis;
        w * u.cos() + k * (k.dot(w) * (1.0 - u.cos())) + k.cross(w) * u.sin()
    }

    fn at(&self, u: f64, v: f64) -> Point3<f64> {
        self.location + self.turned(self.swept.at(v) - self.location, u)
    }

    /// `∂u × ∂v`, the surface's own normal.
    fn normal(&self, u: f64, v: f64) -> Vec3<f64> {
        let across = self.axis.cross(self.at(u, v) - self.location);
        across.cross(self.turned(self.swept.rate(v), u))
    }

    /// How far `p` is from the spheroid with these axes, as a fraction of
    /// the lesser radius: its height and its distance from the axis put
    /// into `(r/a)² + (h/c)² = 1`.
    fn off(&self, p: Point3<f64>) -> f64 {
        let w = p - self.location;
        let height = w.dot(self.axis);
        let from_axis = (w - self.axis * height).norm();
        (from_axis / self.swept.first.norm()).hypot(height / self.swept.second.norm()) - 1.0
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

/// A flat-topped block with the lower half of the unit ball taken out of
/// it: the ball's face is a pit's, whose material is outside the ball.
fn pitted() -> Body<f64> {
    let tol = Tol::witness();
    let wide = (-2.0, 2.0);
    let block = common::brick(wide, (-2.0, 0.0), wide, tol);
    let cut = topo::subtract(
        &common::at_rest(&block),
        &common::at_rest(&unit_ball(Revolution::Full)),
        tol,
    );
    (*cut.unwrap().body().expect("the pitted block").body).clone()
}

/// `body` and its polar axis, turned off every coordinate direction and
/// carried away from the origin.
fn posed(body: &Body<f64>) -> (Body<f64>, (Point3<f64>, Vec3<f64>)) {
    let by = Vec3::new(3.0, -2.0, 5.0);
    let mut out = (body.clone(), (Point3::origin() + by, Vec3::unit_y()));
    for (about, angle) in [(UnitVec3::exact_x(), 1.1), (UnitVec3::exact_z(), 0.7)] {
        let turn = RigidMotion::rotation(about, angle).unwrap();
        out.0 = topo::transform_rigid(&out.0, &turn).unwrap();
        out.1.1 = turn.linear() * out.1.1;
    }
    out.0 = topo::transform_rigid(&out.0, &RigidMotion::translation(by).unwrap()).unwrap();
    out
}

/// Every spheroid face of `body`'s file against the kernel's: the surface
/// point for point over the kernel's own domain, the outward normal with
/// `same_sense` folded in, and each edge an arc of the surface that runs
/// from its first vertex to its second through the kernel's middle.
/// Answers the faces' `same_sense` flags.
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
    let mut senses = Vec::new();
    for (id, key) in ids("ADVANCED_FACE").into_iter().zip(faces) {
        let surface = body.face_surface(key).unwrap();
        let Surface::Spheroid { radii, .. } = surface else {
            continue;
        };
        let args = top_args(&recs[&id].1);
        let written = Revolved::read(&recs, refs(&args[2])[0]);
        let same_sense = args[3] == ".T.";
        let sense = body.get_face(key).unwrap().sense.same_sense();
        let near = 1e-14 * (10.0 + radii.greatest());
        for (i, j) in (0..=8).flat_map(|i| (-6_i32..=6).map(move |j| (i, j))) {
            let (u, v) = (TAU * f64::from(i) / 8.0, FRAC_PI_2 * f64::from(j) / 6.0);
            let miss = (written.at(u, v) - surface.eval(u, v)).norm();
            assert!(miss < near, "{at}: ({u}, {v}) stands {miss} off");
            if j.abs() == 6 {
                continue; // a pole, where `∂u` is zero
            }
            let outward =
                |n: Vec3<f64>, sense: bool| n * (if sense { 1.0 } else { -1.0 } / n.norm());
            let read = outward(written.normal(u, v), same_sense);
            let kernel = outward(surface.normal(u, v), sense);
            let miss = (read - kernel).norm();
            assert!(miss < 1e-12, "{at}: ({u}, {v}): {read:?} for {kernel:?}");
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
                    let off = written.off(p);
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

/// `body`'s file read back ([`read_back`]), its one spheroid face written
/// with `sense`: ten times as long as it is wide, half as long again, and
/// ten times as wide, each upright at the origin and tilted away from it.
fn reads_back(name: &str, body: &Body<f64>, sense: bool) {
    let upright = (body.clone(), (Point3::origin(), Vec3::unit_y()));
    for (pose, (body, axis)) in [("upright", upright), ("tilted", posed(body))] {
        let body = common::at_rest(&body);
        for ratio in [10.0, 1.5, 0.1] {
            let at = format!("{name}, {pose}, {ratio}");
            assert_eq!(
                read_back(&at, &stretched(&body, axis, ratio)),
                [sense],
                "{at}"
            );
        }
    }
}

/// **A face with both poles on it is the kernel's in the file**, whole and
/// a wedge. Mutants, each red here: the ellipse's radii exchanged; its
/// plane's normal, or the axis, the other way round, which turns the
/// surface inside out; the axis line through the origin.
#[test]
fn a_whole_spheroid_and_a_wedge_read_back() {
    reads_back("whole", &unit_ball(Revolution::Full), true);
    reads_back("wedge", &unit_ball(Revolution::Partial(4.0)), true);
}

/// **A face between two parallels is the kernel's in the file**: its closed
/// edges are whole circles.
#[test]
fn a_zone_reads_back() {
    reads_back("zone", &unit_zone(Revolution::Full), true);
}

/// **A face between two parallels and two meridians is the kernel's in the
/// file.**
#[test]
fn a_band_reads_back() {
    reads_back("band", &unit_zone(Revolution::Partial(2.0)), true);
}

/// **A pit's face is written `.F.`**, on the surface that the boss's is.
#[test]
fn a_pit_reads_back() {
    reads_back("pit", &pitted(), false);
}

/// **The committed spheroid files are the writer's own**, byte for byte,
/// so what `scripts/check_step.sh` hands FreeCAD is what the writer writes.
#[test]
fn the_spheroid_fixtures_are_byte_golden() {
    for (name, body) in common::spheroid_fixtures() {
        let path = format!("{}/tests/fixtures/{name}.step", env!("CARGO_MANIFEST_DIR"));
        let committed = std::fs::read_to_string(&path).unwrap();
        assert_eq!(export(&body, name), committed, "{name}.step drifted");
    }
}
