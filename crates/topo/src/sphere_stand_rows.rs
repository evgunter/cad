//! **A sphere's small-circle leg reads an edge that stands off its sphere
//! on the right side, at every angular radius**
//! ([`geom_brep::curve_pair::on_surface::SurfaceCurve`]'s surface square
//! to the sphere along the leg): the cap of a sphere above a circle of
//! it, the face's sphere grown or shrunk under the circle, read along the
//! second leg of two-leg paths whose corner stands a few bands from the
//! edge.

use super::*;
use crate::region::{
    Path, fixture_spline_of_conic, fixture_turn, fixture_turn_interval, read_path,
};
use core::f64::consts::{FRAC_PI_2, PI, TAU};
use geom::Curve3;
use geom_core::{Interval, Real};

/// The rim's plane's height over the centre.
const LEVEL: f64 = 0.3;

/// The angular radii of the paths' second legs.
const RADII: [f64; 9] = [0.005, 0.02, 0.1, 0.5, 0.78, 0.79, 1.2, 1.5, FRAC_PI_2];

/// Readings that name the right side, the wrong one, and none.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Tally {
    right: usize,
    wrong: usize,
    unread: usize,
}

impl Tally {
    fn note(&mut self, got: Option<bool>, want: bool) {
        match got {
            Some(got) if got == want => self.right += 1,
            Some(_) => self.wrong += 1,
            None => self.unread += 1,
        }
    }
}

/// The cap's axis and two directions square to it.
fn axes() -> [Vec3<f64>; 3] {
    let n = Vec3::new(0.48, 0.6, 0.64);
    let e = Vec3::new(0.0, 0.0, 1.0).cross(n).normalize();
    [n, e, n.cross(e)]
}

/// The unit at the latitude `lat` over the cap's equator, `t` round.
fn at(lat: f64, t: f64) -> Vec3<f64> {
    let [n, e, f] = axes();
    n * lat.sin() + (e * t.cos() + f * t.sin()) * lat.cos()
}

/// The cap on the sphere of radius `size + moved`, its rim on the sphere of
/// radius `size`.
fn cap(size: f64, moved: f64, spline: bool) -> SphereFaceRegion<f64> {
    let [n, e, _] = axes();
    let surface = geom::Surface::Sphere {
        frame: geom::Frame::new(
            Point3::origin(),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: geom::Radius::fixture(size + moved, geom_core::Tol::witness()),
    };
    let rim = size * (1.0 - LEVEL * LEVEL).sqrt();
    let circle = Curve3::circle(
        Point3::origin() + n * (size * LEVEL),
        n,
        geom_core::Size::fixture(rim),
        e,
    );
    let edges = [(0.0, PI), (PI, TAU)].map(|(t0, t1)| RegionEdge {
        edge: crate::EdgeKey::default(),
        r#loop: crate::entity::LoopKey::default(),
        cycle: 0,
        carrier: if spline {
            fixture_spline_of_conic(&circle, (t0, t1))
        } else {
            circle.clone()
        },
        t0: if spline { 0.0 } else { t0 },
        t1: if spline { 1.0 } else { t1 },
        turn: (!spline).then(|| fixture_turn(t0, t1)).flatten(),
        forward: true,
        slit: false,
    });
    SphereFaceRegion::on(
        Charted::record(crate::SurfaceKey::default(), &surface),
        geom_brep::FaceSense::ALONG,
        edges.to_vec(),
    )
}

/// The region at `Interval`, every number a point.
fn enclosed(region: &SphereFaceRegion<f64>) -> SphereFaceRegion<Interval> {
    let edges = region.edges.iter().map(|e| RegionEdge {
        edge: e.edge,
        r#loop: e.r#loop,
        cycle: e.cycle,
        carrier: e.carrier.fixture_at(geom_core::lift::Embed),
        t0: Interval::from_f64(e.t0),
        t1: Interval::from_f64(e.t1),
        turn: e
            .turn
            .as_ref()
            .and_then(|_| fixture_turn_interval(e.t0, e.t1)),
        forward: e.forward,
        slit: e.slit,
    });
    SphereFaceRegion::on(
        Charted::record(
            crate::SurfaceKey::default(),
            &region.charted.surface().fixture_at(geom_core::lift::Embed),
        ),
        region.sense,
        edges.collect(),
    )
}

/// A two-leg path from a point beside the rim: the query, its target on
/// the rim, the way its first leg runs, and whether the query is in the
/// cap.
type Aimed = (Point3<f64>, Point3<f64>, bool, bool);

/// The paths whose second leg is of the angular radius `psi`, their
/// corners 1.5 to 200 bands from the rim on either side.
fn paths(size: f64, moved: f64, psi: f64, band: Band) -> Vec<Aimed> {
    let mut out = Vec::new();
    let lat = LEVEL.asin();
    let on_face = |p: Vec3<f64>| Point3::origin() + p * (size + moved);
    for t in [0.4, 2.9, 4.0] {
        for past in [1.0, -1.0] {
            // A right angle from the query the rim runs out of reach
            // nearer its own pole.
            let p = at(lat + past * psi.min(1.0) / 2f64.sqrt(), t);
            for eta in [1.5, 6.0, 25.0, 200.0] {
                for sign in [1.0, -1.0] {
                    for first in [true, false] {
                        let corner = |b: Vec3<f64>| {
                            let side = p.cross(b).normalize() * if first { 1.0 } else { -1.0 };
                            p * p.dot(b) + side * p.cross(b).norm()
                        };
                        // A target of the rim at `psi` from the query, its
                        // path's corner beside the rim: solved for over the
                        // rim, and the angular radius is what comes out.
                        let gap = |s: f64| {
                            corner(at(lat, s)).dot(axes()[0]).asin()
                                - lat
                                - sign * eta * band.escalate() / size
                        };
                        let n = 720;
                        let s = |i: i32| f64::from(i) * TAU / f64::from(n) + 1e-3;
                        let best = (0..n).filter(|&i| gap(s(i)) * gap(s(i + 1)) <= 0.0).min_by(
                            |&a, &b| {
                                let off = |i: i32| {
                                    (p.dot(at(lat, s(i))).clamp(-1.0, 1.0).acos() - psi).abs()
                                };
                                off(a).total_cmp(&off(b))
                            },
                        );
                        let Some(i) = best else { continue };
                        let (mut lo, mut hi) = (s(i), s(i + 1));
                        let rises = gap(hi) > gap(lo);
                        for _ in 0..60 {
                            let mid = 0.5 * (lo + hi);
                            if (gap(mid) < 0.0) == rises {
                                lo = mid
                            } else {
                                hi = mid
                            }
                        }
                        out.push((on_face(p), on_face(at(lat, lo)), first, past > 0.0));
                    }
                }
            }
        }
    }
    out
}

/// The door at each path's query, and the path alone, its second leg run
/// each way.
fn read<T: geom::StoresFoot + geom_brep::ScalarLanes>(
    region: &SphereFaceRegion<T>,
    paths: &[Aimed],
    band: Band,
) -> [Tally; 2] {
    let [mut door, mut legs] = [Tally::default(); 2];
    let lift = |p: Point3<f64>| p.map(T::from_f64);
    for &(q, target, first_forward, want) in paths {
        door.note(region.contains(lift(q), band).ok().flatten(), want);
        for then_forward in [true, false] {
            let path = Path::Aimed {
                target: lift(target),
                parallel_first: false,
                first_forward,
                then_forward,
            };
            let foot = QueryFoot::read(region.charted.surface(), lift(q), band);
            legs.note(read_path(region, foot, path, band).ok(), want);
        }
    }
    [door, legs]
}

/// **A station beside a circle off its sphere reads its side along every
/// two-leg path**, at every angular radius of the second leg and every
/// tolerance, on the circle and on its spline. Across the leg's own plane
/// an edge `m` off the sphere is met `m·cot ψ` from its foot, and up to a
/// path in 6 reads the wrong side. The door reads a great circle first,
/// and places every station.
///
/// At `Interval` a leg may read none where its enclosures leave a
/// crossing open, and at `1e-12` a leg of angular radius `0.005` may at
/// either scalar: the residual against a sphere that small is as many
/// times wider in rounding as the rim is larger than it.
fn no_wrong_side(spline: bool) {
    for eps in [1e-6, 1e-9, 1e-12] {
        for band in [
            Band::new(0.5 * eps, eps).unwrap(),
            Band::new(eps, 10.0 * eps).unwrap(),
        ] {
            for psi in RADII {
                for moved in [0.0, 0.9 * eps, -0.9 * eps] {
                    let region = cap(1.0, moved, spline);
                    let paths = paths(1.0, moved, psi, band);
                    assert!(paths.len() >= 24, "{} paths at {psi}", paths.len());
                    let some: Vec<_> = paths.iter().copied().step_by(4).collect();
                    let lifted = enclosed(&region);
                    for (scalar, n, [door, legs]) in [
                        ("f64", paths.len(), read(&region, &paths, band)),
                        ("Interval", some.len(), read(&lifted, &some, band)),
                    ] {
                        let what = format!(
                            "{psi}, moved {moved:e}, {band:?}, {scalar}: {door:?} {legs:?}"
                        );
                        assert_eq!((door.right, legs.wrong), (n, 0), "{what}");
                    }
                }
            }
        }
    }
}

fn beside_a_circle_no_path_reads_a_wrong_side() {
    no_wrong_side(false);
}

fn beside_a_spline_no_path_reads_a_wrong_side() {
    no_wrong_side(true);
}

/// **On a sphere of 200 m every path reads its side**, at every angular
/// radius and on a spline too: the sphere square to the face stays inside
/// the session box a spline's crossing is posed in until the leg's own
/// plane takes over.
fn on_a_wide_sphere_every_path_reads_its_side() {
    let band = Band::new(0.5e-9, 1e-9).unwrap();
    for psi in [0.005, 0.5, 1.2, 1.5] {
        for (spline, moved) in [(false, 0.9e-9), (true, 0.9e-9), (true, -0.9e-9)] {
            let paths = paths(200.0, moved, psi, band);
            let [door, legs] = read(&cap(200.0, moved, spline), &paths, band);
            assert_eq!(
                (door.right, legs.right),
                (paths.len(), 2 * paths.len()),
                "{psi}, moved {moved:e}, spline {spline}: {door:?} {legs:?}"
            );
        }
    }
}

#[path = "sphere_leg_review.rs"]
#[allow(clippy::all, clippy::pedantic, dead_code)]
pub(crate) mod sphere_leg_review;

pub(crate) fn run(name: &str) -> bool {
 match name {
  "beside_a_circle_no_path_reads_a_wrong_side" => beside_a_circle_no_path_reads_a_wrong_side(),
  "beside_a_spline_no_path_reads_a_wrong_side" => beside_a_spline_no_path_reads_a_wrong_side(),
  "on_a_wide_sphere_every_path_reads_its_side" => on_a_wide_sphere_every_path_reads_its_side(),
  _ => return sphere_leg_review::run(name),
 }
 true
}
