//! **A torus's parallel leg reads a spline edge that stands off its torus
//! on the right side, at every tube angle**
//! ([`geom_brep::curve_pair::on_surface::SurfaceCurve`]'s surface square
//! to the torus along the leg): the strip of the torus `(2, 0.5)` between
//! two Villarceau circles of a torus moved from it within the band, each
//! circle on eight rational quadratics that are exactly its arcs. A
//! station's side is read off the edge's foot at the station's own tube
//! angle, solved for.

use super::*;
use crate::region::{Path, QueryFoot, fixture_spline_of_arc, read_path};
use core::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};
use geom_core::{Interval, Point2, Real};

const BIG: f64 = 2.0;
const SMALL: f64 = 0.5;
/// How far each moved edge stands off the face's torus, at most.
const STAND: f64 = 0.9e-9;
/// The second circle's turn about the axis from the first's.
const WIDTH: f64 = 0.7;
/// How many bands along its parallel a station stands from an edge's foot.
const TOPS: [f64; 5] = [1.5, 10.0, 50.0, 300.0, 1e5];

/// The torus the edges lie on, against the face's at the origin about `z`.
#[derive(Clone, Copy, Debug)]
struct Own {
    origin: Vec3<f64>,
    /// The axis's turn about `y`.
    tilt: f64,
    big: f64,
    small: f64,
}

const FACES: Own = Own {
    origin: Vec3::new(0.0, 0.0, 0.0),
    tilt: 0.0,
    big: BIG,
    small: SMALL,
};

/// The edges' tori: each way one stands `STAND` or less off the face's,
/// both signs.
fn moved() -> Vec<Own> {
    let mut out = Vec::new();
    for s in [STAND, -STAND] {
        let shift = |x, y, z| Own {
            origin: Vec3::new(x, y, z),
            ..FACES
        };
        out.extend([
            Own {
                small: SMALL + s,
                ..FACES
            },
            Own {
                big: BIG + s,
                ..FACES
            },
            shift(s, 0.0, 0.0),
            shift(0.0, s, 0.0),
            shift(0.0, 0.0, s),
            Own {
                tilt: s / 3.0,
                ..FACES
            },
        ]);
    }
    out
}

impl Own {
    /// A direction of this torus's frame.
    fn dir(&self, v: Vec3<f64>) -> Vec3<f64> {
        let (s, c) = self.tilt.sin_cos();
        Vec3::new(c * v.x + s * v.z, v.y, c * v.z - s * v.x)
    }

    /// This torus's strip, `WIDTH` across.
    fn strip(&self) -> (TorusFaceRegion<f64>, [geom::Curve3<f64>; 2]) {
        strip([self.villarceau(0.0), self.villarceau(WIDTH)])
    }

    /// The Villarceau circle of this torus turned `phi` about its axis.
    fn villarceau(&self, phi: f64) -> geom::Curve3<f64> {
        let turned = |v: Vec3<f64>| {
            let (s, c) = phi.sin_cos();
            self.dir(Vec3::new(c * v.x - s * v.y, s * v.x + c * v.y, v.z))
        };
        let sin = self.small / self.big;
        let cos = (1.0 - sin * sin).sqrt();
        geom::Curve3::circle(
            Point3::origin() + self.origin + turned(Vec3::new(0.0, self.small, 0.0)),
            turned(Vec3::new(-sin, 0.0, cos)),
            geom_core::Size::fixture(self.big),
            turned(Vec3::new(cos, 0.0, sin)),
        )
    }
}

fn torus() -> geom::Surface<f64> {
    geom::Surface::Torus {
        frame: geom::Frame::new(
            Point3::origin(),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        ring: geom::RingTorus::fixture(BIG, SMALL, geom_core::Tol::witness()),
    }
}

/// The azimuth and tube angle of `p`'s foot on the face's torus.
fn chart(p: Point3<f64>) -> (f64, f64) {
    (p.y.atan2(p.x), p.z.atan2(p.x.hypot(p.y) - BIG))
}

fn wrap(d: f64) -> f64 {
    d - TAU * (d / TAU).round()
}

/// Where `curve`'s foot stands at the tube angle `v`: its parameter and
/// its azimuth. The foot's tube angle runs one way round the circle.
fn foot_at(curve: &geom::Curve3<f64>, v: f64) -> (f64, f64) {
    let gap = |t: f64| wrap(chart(curve.eval(t)).1 - v);
    let n = 64;
    let at = |i: i32| f64::from(i) * TAU / f64::from(n) + 0.0137;
    let (mut lo, mut hi) = (0..n)
        .map(|i| (at(i), at(i + 1)))
        .find(|&(a, b)| gap(a) * gap(b) <= 0.0 && gap(a).abs() < 1.0)
        .unwrap();
    let rises = gap(hi) > gap(lo);
    for _ in 0..60 {
        let mid = 0.5 * (lo + hi);
        if (gap(mid) < 0.0) == rises {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    (lo, chart(curve.eval(lo)).0)
}

/// The least distance from `s` to `curve`'s foot by the parameter `t`.
fn from_foot(curve: &geom::Curve3<f64>, t: f64, s: Point3<f64>) -> f64 {
    let at = |t: f64| {
        let (u, v) = chart(curve.eval(t));
        (torus().eval(u, v) - s).norm()
    };
    let (mut lo, mut hi) = (t - 1e-3, t + 1e-3);
    for _ in 0..80 {
        let (a, b) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
        if at(a) < at(b) { hi = b } else { lo = a }
    }
    at(0.5 * (lo + hi))
}

/// The strip's region on the face's torus between the first circle and
/// the second, and the two.
fn strip(circles: [geom::Curve3<f64>; 2]) -> (TorusFaceRegion<f64>, [geom::Curve3<f64>; 2]) {
    let mut edges = Vec::new();
    for (circle, forward) in circles.iter().zip([true, false]) {
        // One arc centred on the top crest's crossing.
        let crest = foot_at(circle, FRAC_PI_2).0;
        edges.extend((0..8).map(|i| {
            let t0 = crest - FRAC_PI_4 / 2.0 + f64::from(i) * FRAC_PI_4;
            fixture_spline_of_arc(&RegionEdge {
                edge: crate::EdgeKey::default(),
                r#loop: crate::entity::LoopKey::default(),
                cycle: 0,
                carrier: circle.clone(),
                t0,
                t1: t0 + FRAC_PI_4,
                turn: crate::region::fixture_turn(t0, t0 + FRAC_PI_4),
                forward,
                slit: false,
            })
        }));
    }
    let region = TorusFaceRegion::on(
        Charted::record(crate::SurfaceKey::default(), &torus()),
        geom_brep::FaceSense::ALONG,
        edges,
    );
    (region, circles)
}

/// The region at `Interval`, every number a point.
fn enclosed(region: &TorusFaceRegion<f64>) -> TorusFaceRegion<Interval> {
    let edges = region.edges.iter().map(|e| RegionEdge {
        edge: e.edge,
        r#loop: e.r#loop,
        cycle: e.cycle,
        carrier: e.carrier.fixture_at(geom_core::lift::Embed),
        t0: Interval::from_f64(e.t0),
        t1: Interval::from_f64(e.t1),
        turn: None,
        forward: e.forward,
        slit: e.slit,
    });
    TorusFaceRegion::on(
        Charted::record(
            crate::SurfaceKey::default(),
            &torus().fixture_at(geom_core::lift::Embed),
        ),
        region.sense,
        edges.collect(),
    )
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

/// The two bands a region is handed: the trim's, whose top is the
/// tolerance, and the run's own.
fn bands() -> [Band; 2] {
    [
        Band::new(0.5e-9, 1e-9).unwrap(),
        Band::new(1e-9, 1e-8).unwrap(),
    ]
}

/// Every station [`TOPS`] of the band along the parallel at each tube
/// angle of `vs`, either side of either circle's foot and past the band
/// from it, and whether it is in the strip.
fn stations(circles: &[geom::Curve3<f64>; 2], vs: &[f64], band: Band) -> Vec<((f64, f64), bool)> {
    let mut out = Vec::new();
    for &v in vs {
        for (which, circle) in circles.iter().enumerate() {
            let (t, u) = foot_at(circle, v);
            for k in TOPS {
                for side in [1.0, -1.0] {
                    let at = u + side * k * band.escalate() / (BIG + SMALL * v.cos());
                    if from_foot(circle, t, torus().eval(at, v)) > 1.02 * band.escalate() {
                        out.push(((at, v), (side > 0.0) == (which == 0)));
                    }
                }
            }
        }
    }
    out
}

/// One region's stations, read by the door, and by each of the two
/// parallel legs alone.
fn read<T: geom::StoresFoot + geom_brep::ScalarLanes>(
    region: &TorusFaceRegion<T>,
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

/// The tube angles `off` from each crest, on either side.
fn by_the_crests(off: &[f64]) -> Vec<f64> {
    let crests = [FRAC_PI_2, -FRAC_PI_2];
    let one = |crest| off.iter().flat_map(move |d| [crest + d, crest - d]);
    crests
        .into_iter()
        .chain(crests.into_iter().flat_map(one))
        .collect()
}

/// Asserts every station at the tube angles `vs` read by the door, and by
/// both parallel legs, on its own side.
fn all_right<T: geom::StoresFoot + geom_brep::ScalarLanes>(
    lane: impl Fn(&TorusFaceRegion<f64>) -> TorusFaceRegion<T>,
    owns: &[Own],
    vs: &[f64],
) {
    for band in bands() {
        for own in owns {
            let (region, circles) = own.strip();
            let stations = stations(&circles, vs, band);
            let n = stations.len();
            assert!(n >= 16 * vs.len(), "{n} stations past the band");
            let all = |right| Tally {
                right,
                ..Tally::default()
            };
            assert_eq!(
                read(&lane(&region), &stations, band),
                [all(n), all(2 * n)],
                "the door and the legs at {band:?}, the edges on {own:?}"
            );
        }
    }
}

/// **By the crests every station reads its side**, at the door and along
/// each parallel leg, the edges off the torus every way or on it. The
/// leg's own plane is tangent to the torus there: read across it, a
/// moved edge puts up to 1 station in 9 on the wrong side, and an edge on
/// the torus grazes the leg.
#[test]
fn by_the_crests_every_station_reads_its_side() {
    let vs = by_the_crests(&[1e-9, 3e-4, 1e-2]);
    let poses = moved().len() / 2;
    let (out, inward) = (moved(), moved().split_off(poses));
    // Every pose, its sign alternating.
    let some = (0..poses).map(|i| if i % 2 == 0 { out[i] } else { inward[i] });
    let owns: Vec<Own> = core::iter::once(FACES).chain(some).collect();
    all_right(Clone::clone, &owns, &vs);
}

/// [`by_the_crests_every_station_reads_its_side`] at `Interval`.
#[test]
fn by_the_crests_every_station_reads_its_side_at_interval() {
    let vs = [FRAC_PI_2, FRAC_PI_2 + 3e-4, 1e-2 - FRAC_PI_2];
    let [out, inward] = [STAND, -STAND].map(|s| Own {
        small: SMALL + s,
        ..FACES
    });
    all_right(enclosed, &[FACES, out, inward], &vs);
}

/// **Away from the crests too**: where the sphere gives way to the cone,
/// and by an equator while the cone's nappes stand apart, on both sides of
/// the tube, the other nappe's crossings none of the leg's.
#[test]
fn between_the_crests_and_the_equators_every_station_reads_its_side() {
    let off = [1e-3, 0.05, 0.3, FRAC_PI_4 - 1e-3, FRAC_PI_4 + 1e-3];
    let vs: Vec<f64> = off.iter().flat_map(|&v| [v, -v, PI - v, v - PI]).collect();
    let some: Vec<Own> = moved().into_iter().step_by(3).collect();
    all_right(Clone::clone, &[&[FACES][..], &some].concat(), &vs);
    all_right(enclosed, &some[..1], &vs[4..8]);
}

/// **By an equator no station reads a wrong side, and the door reads every
/// one**: on it each leg does, across its own plane, and close by it a leg
/// may read none.
#[test]
fn by_an_equator_no_station_reads_a_wrong_side() {
    for v in [0.0, PI] {
        all_right(Clone::clone, &moved(), &[v]);
    }
    let vs = [
        1e-9,
        1e-8,
        1e-7,
        -1e-6,
        1e-5,
        PI - 1e-9,
        PI - 1e-7,
        1e-5 - PI,
    ];
    for band in bands() {
        for own in moved() {
            let (region, circles) = own.strip();
            let stations = stations(&circles, &vs, band);
            let [door, legs] = read(&region, &stations, band);
            assert_eq!(door.right, stations.len(), "{door:?} at {band:?}, {own:?}");
            assert_eq!(legs.wrong, 0, "{legs:?} at {band:?}, {own:?}");
        }
    }
}

/// **A leg crosses a strip narrower than its edges' stands in order**: the
/// strip's edges are off the torus to opposite sides, and its feet are
/// `4e-9` apart along the parallel. From a station a radian away the leg
/// leaves the strip where it enters it last, whatever surface it reads the
/// edges across. A plane or a sphere not square to the tube there moves
/// the two crossings opposite ways, past each other.
#[test]
fn a_leg_crosses_a_strip_narrower_than_its_edges_stands_in_order() {
    let [band, _] = bands();
    for s in [STAND, -STAND] {
        let [first, second] = [s, -s].map(|s| Own {
            small: SMALL + s,
            ..FACES
        });
        for v in [0.6, 0.78, 0.79, 1.0, 1.5, PI - 0.7, PI - 1.2, -0.75, -0.9] {
            let azimuth = |c: &geom::Curve3<f64>| foot_at(c, v).1;
            let one = first.villarceau(0.0);
            let apart = 4e-9 / (BIG + SMALL * v.cos());
            let turn = apart - wrap(azimuth(&second.villarceau(0.0)) - azimuth(&one));
            let (region, _) = strip([one.clone(), second.villarceau(turn)]);
            let away = [1.0, -1.0].map(|du| ((azimuth(&one) + du, v), false));
            let [_, legs] = read(&region, &away, band);
            assert_eq!(
                (legs.right, legs.wrong),
                (4, 0),
                "at the tube angle {v}, the first edge {s:e} out"
            );
        }
    }
}

/// **Where one surface gives way to the next, no station is lost between
/// them**: at `|sin v| = |cos v|`, the sphere on one side and the cone on
/// the other; and at the last tube angle read across the leg's own plane,
/// 8 bands from an equator. Just past that the cone's nappes are no
/// farther apart than the reading can tell, and a leg may read none, but
/// none reads a wrong side and the door reads every station.
///
/// Which of the sphere and the cone a tube angle whose enclosure straddles
/// `|sin v| = |cos v|` takes is not held here. Both are square to the torus
/// along the leg, so either crosses an edge where its foot meets the leg,
/// and a poor choice only loses the reading: the sphere's radius grows
/// without bound toward an equator, and the cone's apex goes off toward a
/// crest.
#[test]
fn at_each_border_between_the_surfaces_no_station_is_lost() {
    let turn = [0.0, 1e-15, -1e-15, 1e-12, -1e-12];
    let vs: Vec<f64> = turn
        .iter()
        .flat_map(|d| [FRAC_PI_4 + d, 3.0 * FRAC_PI_4 + d, d - FRAC_PI_4])
        .collect();
    let some: Vec<Own> = moved().into_iter().step_by(5).collect();
    all_right(Clone::clone, &some, &vs);
    all_right(enclosed, &some[..1], &vs[..3]);
    for band in bands() {
        // The outer equator's parallels are `BIG + SMALL` from the axis.
        let last = 8.0 * band.escalate() / (BIG + SMALL);
        for own in &some {
            let (region, circles) = own.strip();
            for (v, plane) in [(0.999 * last, true), (1.001 * last, false)] {
                for v in [v, -v] {
                    let stations = stations(&circles, &[v], band);
                    let [door, legs] = read(&region, &stations, band);
                    let n = stations.len();
                    assert_eq!((door.right, legs.wrong), (n, 0), "{v:e} {band:?} {own:?}");
                    assert!(!plane || legs.right == 2 * n, "{legs:?} at {v:e} {band:?}");
                }
            }
        }
    }
}

/// **A spindle sheet's parallels read the same way**, by its crest and in
/// to the apex, where the parallel closes on the axis: the normal at the
/// tube angle `v` is the torus formula's, so the sphere square to it is.
/// Two splines run up the apple `(0.4, 1)` obliquely, a radian apart, the
/// sheet's tube moved under them; both keep their chart, sharing one core
/// circle.
#[test]
fn a_sheets_parallels_read_an_edge_off_it_on_its_side() {
    let (major, slope) = (0.4, 0.8);
    let sheet = |minor| geom::Surface::Spindle {
        frame: geom::Frame::new(
            Point3::origin(),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        sheet: geom::SpindleSheet::fixture(major, minor, geom_core::Tol::witness()),
    };
    let azimuth = |v: f64| slope * (v - FRAC_PI_2);
    let edge = |from: f64, forward| {
        let points: Vec<_> = (0..=300_i32)
            .map(|i| 1.2 + 0.0025 * f64::from(i))
            .map(|v| sheet(1.0).eval(from + azimuth(v), v))
            .collect();
        let spline = geom::NurbsCurve3::interpolate(&points, 3).unwrap();
        let (t0, t1) = spline.domain();
        RegionEdge {
            edge: crate::EdgeKey::default(),
            r#loop: crate::entity::LoopKey::default(),
            cycle: 0,
            carrier: geom::Curve3::Nurbs(std::sync::Arc::new(spline)),
            t0,
            t1,
            turn: None,
            forward,
            slit: false,
        }
    };
    let edges = vec![edge(0.0, false), edge(1.0, true)];
    for band in bands() {
        for minor in [1.0, 1.0 + STAND, 1.0 - STAND] {
            let region = TorusFaceRegion::on(
                Charted::record(crate::SurfaceKey::default(), &sheet(minor)),
                geom_brep::FaceSense::ALONG,
                edges.clone(),
            );
            for v in [1.3, FRAC_PI_2, FRAC_PI_2 + 3e-4, FRAC_PI_2 - 1e-2, 1.8, 1.9] {
                for (from, left) in [(0.0, true), (1.0, false)] {
                    for k in [10.0, 50.0, 300.0, 1e5] {
                        for side in [1.0, -1.0] {
                            let rho = major + v.cos();
                            let u = from + azimuth(v) + side * k * band.escalate() / rho;
                            let foot =
                                QueryFoot::of_chart(region.charted.surface(), Point2::new(u, v));
                            for forward in [true, false] {
                                let path = Path::Single {
                                    parallel: true,
                                    forward,
                                };
                                assert_eq!(
                                    read_path(&region, foot, path, band).ok(),
                                    Some((side > 0.0) == left),
                                    "{k} bands at {v}, the tube {minor}, {band:?}"
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}
