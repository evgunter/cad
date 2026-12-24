//! **Two faces a record ties along a touch line, cell against cell**
//! ([`touch_apart`]): the plane `z = 0`, its outward side up, and a unit
//! cylinder lying on it along the `y` axis, the cylinder's circles read from
//! its lowest ruling.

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

/// The plate and the rod over one cell each, `at` the point of the line
/// the record's tie names on each for `named` (the faces' keys in turn).
struct Pair {
    plate: Surface<Interval>,
    rod: Surface<Interval>,
    bounds: [Boundary; 2],
}

/// The rod sunk `sink` into the plate where the line starts, and `slope`
/// deeper per metre along it; the plate's outward side `sense`; the tie
/// between the faces `named`.
fn pair(sink: f64, slope: f64, sense: geom_brep::FaceSense, named: [u64; 2]) -> Pair {
    let v = |x: f64, y: f64, z: f64| Vec3::new(at(x), at(y), at(z));
    let p = |x: f64, y: f64, z: f64| Point3::new(at(x), at(y), at(z));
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

impl Pair {
    /// Whether the plate's whole cell and the rod's cell `u × v` are read
    /// apart, asked both ways round, which must agree.
    fn apart(&self, u: (f64, f64), v: (f64, f64)) -> bool {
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
        let plate = cell(0, &self.plate, (-2.0, 2.0), (-2.0, 2.0));
        let rod = cell(1, &self.rod, u, v);
        let read = touch_apart(&plate, &rod, band());
        assert_eq!(read, touch_apart(&rod, &plate, band()), "either way round");
        read
    }
}

const ON: geom_brep::FaceSense = geom_brep::FaceSense::ALONG;

/// The rod's cells over which the reading decides: one across the line, one
/// ending on it, one beside it, and one a turn on.
const CELLS: [(f64, f64); 4] = [
    (-0.5, 0.5),
    (0.0, 1.0),
    (0.4, 1.2),
    (TURN - 0.5, TURN + 0.5),
];

/// **A rod lying on a plate parts from it beside the line**, at every cell
/// under a quarter turn from the line, whichever of the two is asked of
/// which, and sunk by half the ε that the touch is confirmed within. A cell
/// that reaches a quarter turn away has no one bend, and is left to split.
/// Red where the line's column is not read on the cell's own turn, or the
/// one sign is not asked.
#[test]
fn a_rod_on_a_plate_parts_beside_the_line() {
    let eps = Tol::witness().eps();
    for sink in [0.0, 0.5 * eps] {
        let on = pair(sink, 0.0, ON, [PLATE, ROD]);
        for u in CELLS {
            assert!(on.apart(u, (0.0, 1.0)), "sunk {sink}, {u:?}");
        }
        assert!(!on.apart((0.4, 2.0), (0.0, 1.0)), "past a quarter turn");
    }
}

/// **A rod sunk past the line refuses**: by 3 ε and 20 ε, by 1e-6 (or 3 ε
/// where that is more) and by 0.01, over every cell that decides at
/// no sink. Red where the depth at the line is not read, or is conceded.
#[test]
fn a_rod_sunk_into_the_plate_is_not_read_apart() {
    let eps = Tol::witness().eps();
    for sink in [3.0 * eps, 20.0 * eps, 1e-6_f64.max(3.0 * eps), 0.01] {
        let sunk = pair(sink, 0.0, ON, [PLATE, ROD]);
        for u in CELLS {
            assert!(!sunk.apart(u, (0.0, 1.0)), "sunk {sink}, {u:?}");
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
    for sunk in [3.0, 100.0] {
        let sinking = pair(0.0, sunk * eps, ON, [PLATE, ROD]);
        for u in CELLS {
            assert!(sinking.apart(u, (0.0, 1e-3)), "at the start, {sunk}, {u:?}");
            assert!(!sinking.apart(u, (0.99, 1.0)), "at the end, {sunk}, {u:?}");
            assert!(!sinking.apart(u, (0.0, 1.0)), "over both, {sunk}, {u:?}");
        }
    }
}

/// **A rod on the plate's material side refuses**: the plate's outward side
/// turned over, the rod lies inside the plate's material, tangent from
/// inside. Red where the bend's sign is not held to the outward side.
#[test]
fn a_rod_tangent_from_inside_is_not_read_apart() {
    let inside = pair(0.0, 0.0, geom_brep::FaceSense::AGAINST, [PLATE, ROD]);
    for u in CELLS {
        assert!(!inside.apart(u, (0.0, 1.0)), "{u:?}");
    }
}

/// **Only the two faces a record ties are read by it**: the same two faces,
/// the tie naming a neighbour of either in its place. Red where a touch line
/// of one face is read for any face beside it.
#[test]
fn a_pair_the_record_does_not_name_is_not_read_apart() {
    for named in [[PLATE, 3], [3, ROD], [3, 4]] {
        let other = pair(0.0, 0.0, ON, named);
        for u in CELLS {
            assert!(!other.apart(u, (0.0, 1.0)), "{named:?}, {u:?}");
        }
    }
}
