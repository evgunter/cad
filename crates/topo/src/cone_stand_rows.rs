//! **A cone's parallel leg reads an edge that stands off its cone on the
//! right side, at every half-angle**
//! ([`geom_brep::curve_pair::on_surface::SurfaceCurve`]'s surface square
//! to the cone along the leg): the strip of a cone between two of its
//! sections, the face's cone moved along its normal under them. A
//! station's side is read off the edge's foot on the face's cone along the
//! station's ruling.

use super::*;
use crate::region::{
    Path, RegionEdge, fixture_spline_of_conic, fixture_turn, fixture_turn_interval, read_path,
};
use core::f64::consts::{FRAC_PI_2, PI, TAU};
use geom::Curve3;
use geom_core::{Interval, Point2, Real};

/// The half-angles, in degrees.
const HALF_ANGLES: [f64; 7] = [5.0, 20.0, 45.0, 70.0, 80.0, 89.0, 89.9];

/// What the strip's two edges are.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Edges {
    /// Two of the cone's parallels.
    Circles,
    /// Two plane sections tilted half way to the rulings.
    Ellipses,
    /// The same on splines.
    Splines,
}

/// The cone the edges lie on, its apex at the origin.
#[derive(Clone, Copy, Debug)]
struct Pose {
    half_angle: f64,
    edges: Edges,
    /// How far the face's cone stands along its normal from the edges'.
    moved: f64,
}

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

impl Pose {
    /// The edges' planes' tilt.
    fn tip(&self) -> f64 {
        match self.edges {
            Edges::Circles => 0.0,
            Edges::Ellipses | Edges::Splines => (FRAC_PI_2 - self.half_angle) / 2.0,
        }
    }

    /// How far down the axis the face's apex stands.
    fn up(&self) -> f64 {
        -self.moved / self.half_angle.sin()
    }

    fn face(&self) -> geom::Surface<f64> {
        geom::Surface::Cone {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, self.up()),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            half_angle: geom::HalfAngle::fixture(self.half_angle),
        }
    }

    /// The plane section whose crossing of the axis is at the slant `level`'s
    /// height, at the azimuth `u`: a parallel's slant is its `level`.
    fn point(&self, level: f64, u: f64) -> Point3<f64> {
        let ((sin, cos), (st, ct)) = (self.half_angle.sin_cos(), self.tip().sin_cos());
        let slant = level * cos / (ct * cos - st * sin * u.cos());
        Point3::new(slant * sin * u.cos(), slant * sin * u.sin(), slant * cos)
    }

    fn section(&self, level: f64) -> Curve3<f64> {
        let (p, q) = (self.point(level, 0.0), self.point(level, PI));
        let centre = p.mid(q);
        let size = geom_core::Size::fixture;
        if self.edges == Edges::Circles {
            return Curve3::circle(
                centre,
                Vec3::new(0.0, 0.0, 1.0),
                size((p - q).norm() / 2.0),
                Vec3::new(1.0, 0.0, 0.0),
            );
        }
        let (st, ct) = self.tip().sin_cos();
        let minor = ((centre.z * self.half_angle.tan()).powi(2) - centre.x.powi(2)).sqrt();
        Curve3::ellipse(
            centre,
            Vec3::new(-st, 0.0, ct),
            size((p - q).norm() / 2.0),
            size(minor),
            Vec3::new(ct, 0.0, st),
        )
        .unwrap()
    }

    fn region(&self, levels: [f64; 2]) -> RuledFaceRegion<f64> {
        let mut edges = Vec::new();
        for (level, forward) in levels.into_iter().zip([true, false]) {
            let conic = self.section(level);
            for (t0, t1) in [(0.0, PI), (PI, TAU)] {
                let spline = self.edges == Edges::Splines;
                edges.push(RegionEdge {
                    edge: crate::EdgeKey::default(),
                    r#loop: crate::entity::LoopKey::default(),
                    cycle: 0,
                    carrier: if spline {
                        fixture_spline_of_conic(&conic, (t0, t1))
                    } else {
                        conic.clone()
                    },
                    t0: if spline { 0.0 } else { t0 },
                    t1: if spline { 1.0 } else { t1 },
                    turn: (!spline).then(|| fixture_turn(t0, t1)).flatten(),
                    forward,
                    slit: false,
                });
            }
        }
        on(&self.face(), edges)
    }

    /// The edge's foot on the face's cone at the azimuth `u`: its slant.
    fn foot(&self, level: f64, u: f64) -> f64 {
        let p = self.point(level, u);
        let (sin, cos) = self.half_angle.sin_cos();
        p.x.hypot(p.y) * sin + (p.z - self.up()) * cos
    }

    /// Every station a few bands to a thousand from an edge's foot along
    /// its ruling and past the band from it, and whether it is in the
    /// strip.
    fn stations(&self, levels: [f64; 2], band: Band) -> Vec<((f64, f64), bool)> {
        let ks = [1.2, 2.0, 5.0, 15.0, 100.0, 1000.0];
        self.stations_at(levels, band, &[0.3, 1.6, 2.9, -0.2, -2.0], &ks, 1.05)
    }

    /// [`Self::stations`] at the azimuths `us` and `ks` bands from the foot,
    /// those at least `least` bands from it.
    fn stations_at(
        &self,
        levels: [f64; 2],
        band: Band,
        us: &[f64],
        ks: &[f64],
        least: f64,
    ) -> Vec<((f64, f64), bool)> {
        let (top, sin) = (band.escalate(), self.half_angle.sin());
        let mut out = Vec::new();
        for &u in us {
            for (level, inner) in levels.into_iter().zip([1.0, -1.0]) {
                for &k in ks {
                    for side in [1.0, -1.0] {
                        let slant = self.foot(level, u);
                        let v = slant + side * k * top;
                        // Least over the edge's foot nearby, on the cone
                        // rolled flat about the station.
                        let from = |w: f64| (self.foot(level, u + w) - v).hypot(slant * sin * w);
                        let reach = 1.5 * k * top / (slant * sin);
                        let (mut lo, mut hi) = (-reach, reach);
                        for _ in 0..60 {
                            let (a, b) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
                            if from(a) < from(b) { hi = b } else { lo = a }
                        }
                        if from(0.5 * (lo + hi)) > least * top {
                            out.push(((u, v), side * inner > 0.0));
                        }
                    }
                }
            }
        }
        out
    }
}

fn on<T: geom::StoresFoot>(
    surface: &geom::Surface<T>,
    edges: Vec<RegionEdge<T>>,
) -> RuledFaceRegion<T> {
    let geom::Surface::Cone { frame, .. } = surface else {
        unreachable!("the rows' face is a cone's")
    };
    let hull = edges
        .iter()
        .map(|e| {
            e.carrier
                .cover_over(geom::cover::ParamWindow::new(e.t0, e.t1))
                .unwrap_or_else(|_| panic!("an edge's cover"))
        })
        .reduce(geom::cover::Cover::hull);
    RuledFaceRegion {
        charted: Charted::record(crate::SurfaceKey::default(), surface),
        surface: Ruled::of(surface).unwrap(),
        sense: geom_brep::FaceSense::ALONG,
        reach: RuledReach::Apex(geom_brep::ExtentBall::of_cover_from(
            hull.as_ref(),
            frame.origin(),
        )),
        edges,
    }
}

/// The region at `Interval`, every number a point.
fn enclosed(region: &RuledFaceRegion<f64>) -> RuledFaceRegion<Interval> {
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
    on(
        &region.charted.surface().fixture_at(geom_core::lift::Embed),
        edges.collect(),
    )
}

/// One region's stations, read by the door, and by each of the two
/// parallel legs alone.
fn read<T: geom::StoresFoot + geom_brep::ScalarLanes>(
    region: &RuledFaceRegion<T>,
    stations: &[((f64, f64), bool)],
    band: Band,
) -> [Tally; 2] {
    let [mut door, mut legs] = [Tally::default(); 2];
    let surface = region.charted.surface();
    for &((u, v), want) in stations {
        let (u, v) = (T::from_f64(u), T::from_f64(v));
        door.note(
            region.contains(surface.eval(u, v), band).ok().flatten(),
            want,
        );
        let foot = QueryFoot::of_chart(surface, Point2::new(u, v));
        for forward in [true, false] {
            let path = Path::Single {
                parallel: true,
                forward,
            };
            legs.note(read_path(region, foot, path, band).ok(), want);
        }
    }
    [door, legs]
}

/// The two bands a region is handed at the tolerance `eps`: the trim's,
/// whose top is the tolerance, and the run's own.
fn bands(eps: f64) -> [Band; 2] {
    [
        Band::new(0.5 * eps, eps).unwrap(),
        Band::new(eps, 10.0 * eps).unwrap(),
    ]
}

/// The levels of the strip's edges ([`Pose::point`]).
const LEVELS: [f64; 2] = [1.0, 3.0];

/// How each pose's edges stand off the face's cone at the tolerance `eps`.
fn stands(eps: f64) -> [f64; 3] {
    [0.0, 0.9 * eps, -0.9 * eps]
}

/// Asserts that no station of any pose of `edges` reads a wrong side, at
/// the door or along a parallel leg, and that the door reads every one:
/// at `f64`, and one in four at `Interval`. Beside a spline the door leaves
/// some unread, so there a floor on the stations it answers: 20 of 30 is the
/// least of any pose, at `Interval`, and two in three is asked at either
/// scalar.
fn no_wrong_side(edges: Edges, eps: f64) {
    for band in bands(eps) {
        for deg in HALF_ANGLES {
            for moved in stands(eps) {
                let pose = Pose {
                    half_angle: deg.to_radians(),
                    edges,
                    moved,
                };
                let region = pose.region(LEVELS);
                let stations = pose.stations(LEVELS, band);
                assert!(stations.len() >= 90, "{pose:?}: {}", stations.len());
                let some: Vec<_> = stations.iter().copied().step_by(4).collect();
                let lifted = enclosed(&region);
                for (scalar, n, [door, legs]) in [
                    ("f64", stations.len(), read(&region, &stations, band)),
                    ("Interval", some.len(), read(&lifted, &some, band)),
                ] {
                    let what = format!("{pose:?} at {band:?}, {scalar}: {door:?} {legs:?}");
                    assert_eq!((door.wrong, legs.wrong), (0, 0), "{what}");
                    if edges == Edges::Splines {
                        assert!(3 * door.right >= 2 * n, "{what}");
                    } else {
                        assert_eq!(door.right, n, "{what}");
                    }
                    // A parallel leg runs beside a parallel edge and meets
                    // nothing; it crosses an ellipse all but anywhere.
                    if edges == Edges::Ellipses {
                        assert!(20 * legs.right >= 19 * 2 * n, "{what}");
                    }
                }
            }
        }
    }
}

/// **A station beside an edge off its cone reads its side**, at every
/// half-angle and tolerance. Across the leg's own plane an edge `m` off
/// the cone is met `m·tan a` along the slope from its foot, and up to 5
/// stations in 12 read the wrong side.
fn beside_an_ellipse_every_station_reads_its_side() {
    for eps in [1e-6, 1e-9, 1e-12] {
        no_wrong_side(Edges::Ellipses, eps);
    }
}

/// [`beside_an_ellipse_every_station_reads_its_side`], the edges two of
/// the cone's parallels.
fn beside_a_parallel_every_station_reads_its_side() {
    for eps in [1e-6, 1e-9, 1e-12] {
        no_wrong_side(Edges::Circles, eps);
    }
}

/// [`beside_an_ellipse_every_station_reads_its_side`], the same edges on
/// splines.
fn beside_a_spline_no_station_reads_a_wrong_side() {
    for eps in [1e-6, 1e-9, 1e-12] {
        no_wrong_side(Edges::Splines, eps);
    }
}

/// **Where a parallel's plane gives way to the sphere every station reads
/// its side**: at a half-angle whose tangent is an eighth, on it and just
/// to either side.
fn at_the_border_between_the_plane_and_the_sphere_no_station_is_lost() {
    let border = 0.125_f64.atan();
    for eps in [1e-6, 1e-9, 1e-12] {
        for band in bands(eps) {
            for turn in [-1e-3, -1e-15, 0.0, 1e-15, 1e-3] {
                for moved in stands(eps) {
                    let pose = Pose {
                        half_angle: border + turn,
                        edges: Edges::Ellipses,
                        moved,
                    };
                    let stations = pose.stations(LEVELS, band);
                    let [door, legs] = read(&pose.region(LEVELS), &stations, band);
                    let what = format!("{pose:?} at {band:?}: {door:?} {legs:?}");
                    assert_eq!((door.right, legs.wrong), (stations.len(), 0), "{what}");
                    assert!(20 * legs.right >= 19 * 2 * stations.len(), "{what}");
                }
            }
        }
    }
}

/// **However near an edge's foot a station stands, no reading of it is
/// wrong**: an edge all but the tolerance off its cone is past the band
/// from stations a small share of the band from its foot. On a slender
/// cone the leg's own plane meets the edge up to an eighth of its stand
/// from the foot, which the meeting's reach holds. It tells where the edge
/// runs all but along the leg, by the ellipse's ends: there a station that
/// near the foot is still bands from it along its parallel.
fn a_station_by_an_edges_foot_reads_no_wrong_side() {
    let eps = 1e-9;
    let band = bands(eps)[0];
    let us = [0.002, 0.005, 0.01, 0.03, 0.1, 0.9, 3.0, 3.1, 3.13, 3.138];
    let ks = [0.01, 0.03, 0.06, 0.09, 0.12, 0.2, 0.5];
    for deg in [3.0, 5.0, 7.1, 7.2, 45.0, 80.0, 89.0] {
        for moved in [0.999 * eps, -0.999 * eps] {
            let pose = Pose {
                half_angle: f64::to_radians(deg),
                edges: Edges::Ellipses,
                moved,
            };
            let stations = pose.stations_at(LEVELS, band, &us, &ks, 0.0);
            let [door, legs] = read(&pose.region(LEVELS), &stations, band);
            assert_eq!(
                (door.wrong, legs.wrong),
                (0, 0),
                "{pose:?}: {door:?} {legs:?}"
            );
        }
    }
}

/// **On a cone hundreds of metres wide the door reads every station
/// too**: the sphere about the apex is as large as the face is far from
/// it, and a spline's crossing of one past the session box is refused, so
/// a parallel leg may read none and a ruling reads its side.
fn on_a_wide_cone_no_station_reads_a_wrong_side() {
    let band = bands(1e-9)[0];
    for deg in [7.2, 45.0, 80.0] {
        for (edges, moved) in [
            (Edges::Ellipses, 0.9e-9),
            (Edges::Ellipses, -0.9e-9),
            (Edges::Splines, 0.9e-9),
        ] {
            let pose = Pose {
                half_angle: f64::to_radians(deg),
                edges,
                moved,
            };
            // The nearer edge's parallels are about 200 m in radius.
            let near = 200.0 / pose.half_angle.sin();
            let levels = [near, 3.0 * near];
            let stations = pose.stations(levels, band);
            let [door, legs] = read(&pose.region(levels), &stations, band);
            let what = format!("{pose:?}: {door:?} {legs:?}");
            assert_eq!((door.wrong, legs.wrong), (0, 0), "{what}");
            if edges == Edges::Ellipses {
                assert_eq!(door.right, stations.len(), "{what}");
            }
        }
    }
}

/// **An edge on the other nappe is no crossing of a parallel leg**: the
/// sphere about the apex that the leg's edges are read across cuts the
/// cone in the leg's mirror as well. Under the strip stands another on the
/// other nappe, its edges sections that cross the mirror, or a parallel
/// that is the mirror of the station's own.
fn an_edge_on_the_other_nappe_is_no_crossing() {
    let [band, _] = bands(1e-9);
    for deg in [5.0_f64, 45.0, 80.0, 89.0] {
        let pose = Pose {
            half_angle: deg.to_radians(),
            edges: Edges::Ellipses,
            moved: 0.0,
        };
        let one = pose.region(LEVELS);
        let stations = pose.stations(LEVELS, band);
        let both = |mirrored: RuledFaceRegion<f64>| {
            on(&pose.face(), [one.edges.clone(), mirrored.edges].concat())
        };
        let n = stations.len();
        let [door, legs] = read(&both(pose.region(LEVELS.map(|l| -l))), &stations, band);
        assert_eq!(
            (door.right, legs.right),
            (n, 2 * n),
            "{deg}°: {door:?} {legs:?}"
        );
        for &((u, v), want) in stations.iter().step_by(7) {
            let rings = Pose {
                edges: Edges::Circles,
                ..pose
            };
            let region = both(rings.region([-v, -2.0 * v]));
            let [door, legs] = read(&region, &[((u, v), want)], band);
            assert_eq!((door.right, legs.right), (1, 2), "{deg}° at {u}, {v}");
        }
    }
}

#[path = "cone_leg_review.rs"]
#[allow(clippy::all, clippy::pedantic, dead_code)]
pub(crate) mod cone_leg_review;

pub(crate) fn run(name: &str) -> bool {
 match name {
  "beside_an_ellipse_every_station_reads_its_side" => beside_an_ellipse_every_station_reads_its_side(),
  "beside_a_parallel_every_station_reads_its_side" => beside_a_parallel_every_station_reads_its_side(),
  "beside_a_spline_no_station_reads_a_wrong_side" => beside_a_spline_no_station_reads_a_wrong_side(),
  "at_the_border_between_the_plane_and_the_sphere_no_station_is_lost" => at_the_border_between_the_plane_and_the_sphere_no_station_is_lost(),
  "a_station_by_an_edges_foot_reads_no_wrong_side" => a_station_by_an_edges_foot_reads_no_wrong_side(),
  "on_a_wide_cone_no_station_reads_a_wrong_side" => on_a_wide_cone_no_station_reads_a_wrong_side(),
  "an_edge_on_the_other_nappe_is_no_crossing" => an_edge_on_the_other_nappe_is_no_crossing(),
  _ => return cone_leg_review::run(name),
 }
 true
}
