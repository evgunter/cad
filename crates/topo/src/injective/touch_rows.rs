//! **Two faces a record ties along a touch line, cell against cell**
//! ([`touch_apart`]): the plane `z = 0`, its outward side up, and a unit
//! cylinder lying on it along the `y` axis, the cylinder's circles read from
//! its lowest ruling. Each row is read of the two as they are and turned off
//! every axis ([`Pose`]): a sum that cancels a coordinate at a time only for
//! a body square to the axes is red in the second.

use super::*;
use geom_core::Tol;

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn face(n: u64) -> FaceKey {
    slotmap::KeyData::from_ffi((1u64 << 32) | n).into()
}

const PLATE: u64 = 1;
const ROD: u64 = 2;

/// Where a pair stands: as written, or turned off every axis and moved.
#[derive(Clone, Copy, Debug)]
enum Pose {
    Square,
    Turned,
}

const POSES: [Pose; 2] = [Pose::Square, Pose::Turned];

impl Pose {
    fn point(self, x: f64, y: f64, z: f64) -> Point3<Interval> {
        let p = self.map().transform_point(Point3::new(x, y, z));
        Point3::new(at(p.x), at(p.y), at(p.z))
    }

    fn vector(self, x: f64, y: f64, z: f64) -> Vec3<Interval> {
        let v = self.map().transform_vec(Vec3::new(x, y, z));
        Vec3::new(at(v.x), at(v.y), at(v.z))
    }

    fn map(self) -> geom_core::Affine3<f64> {
        match self {
            Self::Square => geom_core::Affine3::translation(Vec3::zero()),
            Self::Turned => geom_core::test_support::askew(1.1),
        }
    }
}

/// The plate and the rod over one cell each, `at` the point of the line
/// the record's tie names on each for `named` (the faces' keys in turn).
struct Pair {
    plate: Surface<Interval>,
    rod: Surface<Interval>,
    bounds: [Boundary; 2],
}

/// The rod sunk `sink` into the plate where the line starts, and `slope`
/// deeper per metre along it; the plate's outward side `sense`; the tie
/// between the faces `named`; the two standing as `pose` says.
fn pair(pose: Pose, sink: f64, slope: f64, sense: geom_brep::FaceSense, named: [u64; 2]) -> Pair {
    let v = |x: f64, y: f64, z: f64| pose.vector(x, y, z);
    let p = |x: f64, y: f64, z: f64| pose.point(x, y, z);
    let run = (1.0 + slope * slope).sqrt();
    // A tie names both its faces, so each holds the line against the other,
    // and a face it does not name holds none.
    let holding = |own: u64| {
        let touches = match named {
            [a, b] if a == own => BTreeMap::from([(face(b), p(0.0, 0.0, 0.0))]),
            [a, b] if b == own => BTreeMap::from([(face(a), p(0.0, 0.0, 0.0))]),
            _ => BTreeMap::new(),
        };
        let facts = Facts {
            touches,
            ..Facts::default()
        };
        Boundary {
            facts: Some(facts),
            ..Boundary::default()
        }
    };
    let mut bounds = [holding(PLATE), holding(ROD)];
    bounds[0].sense = sense;
    Pair {
        plate: Surface::Plane {
            frame: geom::Frame::new(p(0.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(1.0, 0.0, 0.0)),
        },
        rod: Surface::Cylinder {
            frame: geom::Frame::new(
                p(0.0, 0.0, 1.0 - sink),
                v(0.0, 1.0 / run, -slope / run),
                v(0.0, -slope / run, -1.0 / run),
            ),
            radius: geom::Radius::fixture(at(1.0), Tol::witness()),
        },
        bounds,
    }
}

/// The upper rod's cells, and the lower's, over which a rod on a rod decides:
/// two that bend against each other leave a wider enclosure of the bend.
const ON_A_ROD: [(f64, f64); 2] = [(-0.1, 0.1), (0.0, 0.2)];
const UNDER: ChartRect = ((-0.1, 0.1), (0.0, 1.0));

impl Pair {
    /// The plate a rod of radius 0.7 under the line, its axis along it.
    fn on_a_rod(self, pose: Pose) -> Self {
        let plate = Surface::Cylinder {
            frame: geom::Frame::new(
                pose.point(0.0, 0.0, -0.7),
                pose.vector(0.0, 1.0, 0.0),
                pose.vector(0.0, 0.0, 1.0),
            ),
            radius: geom::Radius::fixture(at(0.7), Tol::witness()),
        };
        Self { plate, ..self }
    }

    /// Whether the plate's whole cell and the rod's cell `u × v` are read
    /// apart, asked both ways round, which must agree.
    fn apart(&self, u: (f64, f64), v: (f64, f64)) -> bool {
        self.apart_over(((-2.0, 2.0), (-2.0, 2.0)), (u, v))
    }

    /// [`Self::apart`], over the plate's cell `plate`.
    fn apart_over(&self, plate: ChartRect, (u, v): ChartRect) -> bool {
        let local = Local::default();
        let origin = Point3::new(at(0.0), at(0.0), at(0.0));
        let cell = |k: usize, surface, u, v| Piece {
            toward: None,
            face: face([PLATE, ROD][k]),
            surface,
            whole: false,
            boundary: &self.bounds[k],
            u,
            v,
            local: &local,
            ball: Ball::holding(origin, origin),
        };
        let plate = cell(0, &self.plate, plate.0, plate.1);
        let rod = cell(1, &self.rod, u, v);
        let read = touch_apart(&plate, &rod, band());
        assert_eq!(read, touch_apart(&rod, &plate, band()), "either way round");
        read
    }
}

const ON: geom_brep::FaceSense = geom_brep::FaceSense::ALONG;

impl Pose {
    /// The rod's cells over which the reading decides: one across the line,
    /// one ending on it, one beside it, and one a turn on. Turned, the
    /// enclosure of the bend is wider, by a factor and not by the cell's
    /// length along the line, and decides over a shorter arc.
    fn cells(self) -> [(f64, f64); 4] {
        let beside = match self {
            Self::Square => (0.4, 1.2),
            Self::Turned => (0.4, 0.8),
        };
        let past = match self {
            Self::Square => 1.0,
            Self::Turned => 0.8,
        };
        [(-0.5, 0.5), (0.0, past), beside, (TURN - 0.5, TURN + 0.5)]
    }
}

/// **A rod lying on a plate parts from it beside the line**, at every cell
/// under a quarter turn from the line, whichever of the two is asked of
/// which, and sunk by half the ε that the touch is confirmed within. A cell
/// that reaches a quarter turn away has no one bend, and is left to split.
/// Red where the line's column is not read on the cell's own turn, or the
/// one sign is not asked.
#[test]
fn a_rod_on_a_plate_parts_beside_the_line() {
    let eps = Tol::witness().eps();
    for (pose, sink) in POSES.into_iter().flat_map(|p| [(p, 0.0), (p, 0.5 * eps)]) {
        let on = pair(pose, sink, 0.0, ON, [PLATE, ROD]);
        for u in pose.cells() {
            assert!(on.apart(u, (0.0, 1.0)), "{pose:?}, sunk {sink}, {u:?}");
        }
        assert!(!on.apart((0.4, 2.0), (0.0, 1.0)), "past a quarter turn");
    }
}

/// **A rod lying on another parts from it beside the line**, and not where it
/// is sunk 3 ε into it: the plate a rod of radius 0.7 under the line. Red
/// where the part of the ruling that is dropped is not the other rod's own.
#[test]
fn a_rod_on_a_rod_parts_beside_the_line() {
    let eps = Tol::witness().eps();
    for pose in POSES {
        for (sink, parts) in [(0.0, true), (0.5 * eps, true), (3.0 * eps, false)] {
            let on = pair(pose, sink, 0.0, ON, [PLATE, ROD]).on_a_rod(pose);
            for u in ON_A_ROD {
                let got = on.apart_over(UNDER, (u, (0.0, 1.0)));
                assert_eq!(got, parts, "{pose:?}, sunk {sink}, {u:?}");
            }
        }
    }
}

/// **A rod that leans off the plate by part of ε along the line is read with
/// its lean**: sunk half an ε where the line starts and 0.3 ε more a metre on
/// it is read apart over the metre; 0.8 ε more, it is within ε at the middle
/// and past it at the end, and is not. The same of one lying on another rod,
/// leaning off its ruling. Red where the part of the ruling across the plate,
/// or square to the other rod's axis, is dropped with the rest.
#[test]
fn a_rod_that_leans_by_part_of_the_band_keeps_its_lean() {
    let eps = Tol::witness().eps();
    for pose in POSES {
        for (lean, parts) in [(0.3, true), (0.8, false)] {
            let leaning = || pair(pose, 0.5 * eps, lean * eps, ON, [PLATE, ROD]);
            for u in pose.cells() {
                let got = leaning().apart(u, (0.0, 1.0));
                assert_eq!(got, parts, "{pose:?}, leaning {lean} ε, {u:?}");
            }
            for u in ON_A_ROD {
                let got = leaning().on_a_rod(pose).apart_over(UNDER, (u, (0.0, 1.0)));
                assert_eq!(got, parts, "{pose:?}, on a rod, {lean} ε, {u:?}");
            }
        }
    }
}

/// **Only a plane and a cylinder drop a part of a move**: along the axis a
/// cylinder keeps nothing but rounding, and in it a plane; a sphere, a cone
/// and a torus keep all of it, so they are read as over the cell's heights
/// themselves. A spline carrier has no such function, and is not read here at
/// all. Red where a carrier is taken for unchanged by a move that changes it.
#[test]
fn a_move_is_kept_whole_on_a_carrier_it_changes() {
    let pose = Pose::Turned;
    let (c, d) = (pose.point(0.0, 0.0, 0.0), pose.vector(0.0, 1.0, 0.0));
    let axis = UnitVec3::squared(d);
    let one = at(1.0);
    let small = |m: Vec3<Interval>| certified_hi(m.norm()) < 1e-14;
    let square = Implicit::Plane {
        o: c,
        n: pose.vector(0.0, 0.0, 1.0),
    };
    assert!(small(square.part_across(d)));
    assert!(small(
        Implicit::Cylinder { o: c, axis, r: one }.part_across(d)
    ));
    let changed = [
        Implicit::Sphere { c, r: one },
        Implicit::Cone {
            apex: c,
            axis,
            cos: at(0.8),
            sin: at(0.6),
            nappe: one,
        },
        Implicit::Torus {
            c,
            axis,
            major: at(2.0),
            minor: one,
        },
    ];
    for carrier in changed {
        let kept = carrier.part_across(d);
        let same = [(kept.x, d.x), (kept.y, d.y), (kept.z, d.z)]
            .iter()
            .all(|&(k, d)| {
                (certified_lo(k), certified_hi(k)) == (certified_lo(d), certified_hi(d))
            });
        assert!(same, "{carrier:?}");
    }
}

impl Pair {
    /// The tie's point `at` in place of the one under the axis.
    fn naming(mut self, pose: Pose, (x, y, z): (f64, f64, f64)) -> Self {
        for bound in &mut self.bounds {
            for at in (bound.facts.iter_mut()).flat_map(|f| f.touches.values_mut()) {
                *at = pose.point(x, y, z);
            }
        }
        self
    }
}

/// **The slope at the line's column counts**: a rod sunk 50 ε, the point its
/// tie names where the rod's wall leaves the plate, so that the distance is
/// zero there and the slope alone says that the wall dips below; and a rod
/// lying askew on another and sunk 50 ε, read a metre along where its lowest
/// ruling has come out of the other's wall. Neither is read apart, and with
/// nothing sunk both are. Red where the slope is dropped from the depth.
#[test]
fn a_column_off_the_tangent_counts_its_slope() {
    let eps = Tol::witness().eps();
    let sunk = 50.0 * eps;
    for pose in POSES {
        // The rod's wall is at the plate where `1 − cos δ` is the sink, and
        // ε off it, with nothing sunk, at `δ² = 2ε`.
        let off = (1.0 - sunk).acos();
        for (sink, off, parts) in [(sunk, off, false), (0.0, (2.0 * eps).sqrt(), true)] {
            let at = (off.sin(), 0.0, 1.0 - sink - off.cos());
            let named = pair(pose, sink, 0.0, ON, [PLATE, ROD]).naming(pose, at);
            let got = named.apart((-0.1, 0.1), (0.0, 1.0));
            assert_eq!(got, parts, "{pose:?}, named off the ruling, sunk {sink}");
        }
        // Turned by `yaw` in the plane, a point a metre along the lowest
        // ruling stands `yaw²/1.4` over the lower rod, of radius 0.7.
        // The cell is short along it, since what the yaw moves over the cell's
        // height is a box once turned.
        for (sink, over, parts) in [(sunk, sunk, false), (0.0, 0.1 * eps, true)] {
            let (sin, cos) = (1.4 * over).sqrt().sin_cos();
            let mut askew = pair(pose, sink, 0.0, ON, [PLATE, ROD]).on_a_rod(pose);
            askew.rod = Surface::Cylinder {
                frame: geom::Frame::new(
                    pose.point(0.0, 0.0, 1.0 - sink),
                    pose.vector(sin, cos, 0.0),
                    pose.vector(0.0, 0.0, -1.0),
                ),
                radius: geom::Radius::fixture(at(1.0), Tol::witness()),
            };
            for u in ON_A_ROD {
                let got = askew.apart_over(((-0.1, 0.1), (0.99, 1.01)), (u, (1.0 - 1e-6, 1.0)));
                assert_eq!(got, parts, "{pose:?}, askew, sunk {sink}, {u:?}");
            }
        }
    }
}

/// **A rod sunk past the line refuses**: by 3 ε and 20 ε, by 1e-6 (or 3 ε
/// where that is more) and by 0.01, over every cell that decides at
/// no sink. Red where the depth at the line is not read, or is conceded.
#[test]
fn a_rod_sunk_into_the_plate_is_not_read_apart() {
    let eps = Tol::witness().eps();
    let sinks = [3.0 * eps, 20.0 * eps, 1e-6_f64.max(3.0 * eps), 0.01];
    for (pose, sink) in POSES.into_iter().flat_map(|p| sinks.map(|s| (p, s))) {
        let sunk = pair(pose, sink, 0.0, ON, [PLATE, ROD]);
        for u in pose.cells() {
            assert!(!sunk.apart(u, (0.0, 1.0)), "{pose:?}, sunk {sink}, {u:?}");
        }
    }
}

/// **A rod that touches along the line and crosses further along it
/// refuses there**: lying on the plate at the line's start and sunk 3 ε, then
/// 100 ε, a metre on, it is read apart over the stretch where it has sunk
/// under ε, and not at the far end, nor over the whole metre. Red where the
/// depth is read at one point of the line and not along the cell.
#[test]
fn a_rod_that_sinks_along_the_line_is_not_read_apart_where_it_has() {
    let eps = Tol::witness().eps();
    for (pose, sunk) in POSES.into_iter().flat_map(|p| [(p, 3.0), (p, 100.0)]) {
        let sinking = pair(pose, 0.0, sunk * eps, ON, [PLATE, ROD]);
        for u in pose.cells() {
            assert!(
                sinking.apart(u, (0.0, 1e-3)),
                "{pose:?}, at the start, {sunk}, {u:?}"
            );
            assert!(
                !sinking.apart(u, (0.99, 1.0)),
                "{pose:?}, at the end, {sunk}, {u:?}"
            );
            assert!(
                !sinking.apart(u, (0.0, 1.0)),
                "{pose:?}, over both, {sunk}, {u:?}"
            );
        }
    }
}

/// **A rod on the plate's material side refuses**: the plate's outward side
/// turned over, the rod lies inside the plate's material, tangent from
/// inside. Red where the bend's sign is not held to the outward side.
#[test]
fn a_rod_tangent_from_inside_is_not_read_apart() {
    for (pose, u) in POSES.into_iter().flat_map(|p| p.cells().map(|u| (p, u))) {
        let inside = pair(pose, 0.0, 0.0, geom_brep::FaceSense::AGAINST, [PLATE, ROD]);
        assert!(!inside.apart(u, (0.0, 1.0)), "{pose:?}, {u:?}");
    }
}

/// **Only the two faces a record ties are read by it**: the same two faces,
/// the tie naming a neighbour of either in its place. Red where a touch line
/// of one face is read for any face beside it.
#[test]
fn a_pair_the_record_does_not_name_is_not_read_apart() {
    for named in [[PLATE, 3], [3, ROD], [3, 4]] {
        let other = pair(Pose::Square, 0.0, 0.0, ON, named);
        for u in Pose::Square.cells() {
            assert!(!other.apart(u, (0.0, 1.0)), "{named:?}, {u:?}");
        }
    }
}
