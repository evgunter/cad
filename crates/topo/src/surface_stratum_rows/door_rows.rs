//! **A cone's point door beside a vertex where a ruling ends**: the
//! station's own ruling runs a few ε from the edge's, and the two meet
//! only at the apex ([`crate::region`]'s `stands_beside`).

use core::f64::consts::PI;

use geom_core::{Band, Point3};

use super::{CONE, FaceKey, Kind, Patch, Pose, Side, posed, tol};
use crate::Body;
use crate::contain::FaceContainment;

fn eps() -> f64 {
    tol().eps()
}

/// The band a face whose stops are certified is placed at: its top the
/// trim's error.
fn trim_band() -> Band {
    Band::new(0.5005 * eps(), 1.001 * eps()).unwrap()
}

/// Where the door places `p` against `face`: in it or out of it, `None`
/// where it names neither.
fn door<T: geom_core::Certifies + geom_brep::ScalarLanes + crate::props::AtRestPolicy>(
    body: &Body<T>,
    face: FaceKey,
    p: Point3<f64>,
) -> Option<bool> {
    let at = p.map(T::from_f64);
    match crate::contain::curved_face_containment(body, face, at, trim_band()) {
        Ok(Some(FaceContainment::In)) => Some(true),
        Ok(Some(FaceContainment::Out)) => Some(false),
        _ => None,
    }
}

/// The cone's patch down to its apex, which is its vertex.
const TIPPED: Patch = Patch {
    v: (0.0, 1.5),
    ..CONE
};

/// The cone's patch on a cylinder, whose rulings meet nowhere.
const WALL: Patch = Patch {
    kind: Kind::Cylinder(0.6),
    ..CONE
};

/// A face of the cone or the wall: its carrier's patch, and the corner cut out of it
/// (`u` past the first, `v` past the second), if any.
#[derive(Clone, Copy, Debug)]
struct Face {
    patch: Patch,
    less: Option<(f64, f64)>,
}

impl Face {
    fn whole(patch: Patch) -> Self {
        Self { patch, less: None }
    }

    fn sides(&self) -> Vec<Side> {
        let p = &self.patch;
        let Some((u1, v1)) = self.less else {
            return p.sides();
        };
        let ((u0, u2), (v0, v2)) = (p.u, p.v);
        vec![
            p.parallel(v0, (u0, u2)),
            p.meridian(u2, (v0, v1)),
            p.parallel(v1, (u2, u1)),
            p.meridian(u1, (v1, v2)),
            p.parallel(v2, (u1, u0)),
            p.meridian(u0, (v2, v0)),
        ]
    }

    fn holds(&self, p: Point3<f64>) -> bool {
        let (u, v) = self.patch.chart(p);
        self.patch.holds(p) && self.less.is_none_or(|(u1, v1)| u < u1 || v < v1)
    }

    /// The point `across` metres round the parallel and `up` along the
    /// ruling from the chart's `(u, v)`.
    fn beside(&self, (u, v): (f64, f64), across: f64, up: f64) -> Point3<f64> {
        let v1 = v + up;
        let round = (self.patch.jet(u, v1).0 - self.patch.jet(u + PI, v1).0).norm() / 2.0;
        self.patch.jet(u + across / round, v1).0
    }
}

/// The L whose corner at `(0.75, 1)` is reflex.
fn reflex() -> Face {
    Face {
        patch: CONE,
        less: Some((0.75, 1.0)),
    }
}

/// **A station level with a vertex where a ruling ends, a few ε round
/// from it, is placed on its own side**, as built and turned: its
/// parallel runs through the vertex and its ruling a few ε beside the
/// edge's, so only a path along the ruling and then round names the side.
/// - outside a corner of a rectangle of a cone's nappe, of one that runs
///   to the apex and of a cylinder, `9.8ε` and `3ε` round from it;
/// - inside a face whose corner is reflex there;
/// - and `10ε` to either side of a ruling's middle, whose own parallel
///   crosses it.
///
/// Red where a line edge beside a ruling leg is left to the crossing
/// reading, or where the leg's corner is not read, so that no edge stands
/// beside a leg toward the apex.
fn level_with_a_vertex<
    T: geom_core::Certifies + geom_brep::ScalarLanes + crate::props::AtRestPolicy,
>() {
    let e = eps();
    let mut wrong = Vec::new();
    for pose in [Pose::as_built(), Pose::turned()] {
        let on = |f: Face| Face {
            patch: posed(f.patch, pose),
            ..f
        };
        let wall = on(Face::whole(WALL));
        let (cone, tipped, l) = (on(Face::whole(CONE)), on(Face::whole(TIPPED)), on(reflex()));
        let rows = [
            (cone, (0.25, 1.5), -1.0),
            (cone, (1.25, 1.5), 1.0),
            (cone, (0.25, 0.5), -1.0),
            (cone, (1.25, 0.5), 1.0),
            (tipped, (0.25, 1.5), -1.0),
            (tipped, (1.25, 1.5), 1.0),
            (wall, (0.25, 1.5), -1.0),
            (wall, (1.25, 0.5), 1.0),
            (l, (0.75, 1.0), -1.0),
            (l, (0.75, 1.5), 1.0),
            (tipped, (0.25, 0.75), -1.0),
            (tipped, (0.25, 0.75), 1.0),
            (cone, (1.25, 1.0), -1.0),
            (cone, (1.25, 1.0), 1.0),
        ];
        for (face, at, way) in rows {
            let (body, [key, _]) = face.patch.bounded_by::<T>(&face.sides());
            for off in [3.0, 9.8] {
                let p = face.beside(at, way * off * e, 0.0);
                let got = door(&body, key, p);
                if got != Some(face.holds(p)) {
                    wrong.push(format!(
                        "{off} ε round from {at:?} by {way}: {got:?} on {face:?}"
                    ));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "at {}: {wrong:#?}", T::NAME);
}

#[test]
fn a_station_level_with_a_vertex_is_placed_on_its_own_side_at_f64() {
    level_with_a_vertex::<f64>();
}

#[test]
fn a_station_level_with_a_vertex_is_placed_on_its_own_side_at_interval() {
    level_with_a_vertex::<geom_core::Interval>();
}

/// The rectangle's body with its side at `u0` stored `by` metres off its
/// ruling at the top, and as far the other way at the bottom.
fn skewed(face: &Face, by: f64) -> (Body<f64>, FaceKey) {
    let mut sides = face.sides();
    let ((u0, _), (v0, v1)) = (face.patch.u, face.patch.v);
    let last = sides.len() - 1;
    sides[last].ends = [
        face.beside((u0, v1), by, 0.0),
        face.beside((u0, v0), -by, 0.0),
    ];
    let (top, bottom) = (sides[last].ends[0], sides[last].ends[1]);
    sides[last - 1].ends[1] = top;
    sides[0].ends[0] = bottom;
    let (body, [key, _]) = face.patch.bounded_by::<f64>(&sides);
    (body, key)
}

/// **No station is placed on the wrong side**, at random within a hundred
/// ε of a corner or beside a ruling's middle, on each face, its side
/// ruling stored true or up to `0.8ε` off to either side: each is read
/// against the face by its closed form, and a station within `2ε` of the
/// trim is not drawn. How many the door leaves unread is printed.
#[test]
fn no_station_beside_a_ruling_is_placed_on_the_wrong_side() {
    let e = eps();
    let mut rng = test_utils::fuzz::start("cone_door_sides");
    let replay = test_utils::fuzz::replay();
    for (what, face) in [
        ("rectangle", Face::whole(CONE)),
        ("to the apex", Face::whole(TIPPED)),
        ("reflex", reflex()),
        ("wall", Face::whole(WALL)),
    ] {
        let face = Face {
            patch: posed(face.patch, Pose::turned()),
            ..face
        };
        let ((u0, u1), (v0, v1)) = (face.patch.u, face.patch.v);
        let mut at = vec![(u0, v1), (u1, 0.6 * v1), (u0, 0.7 * v1)];
        if v0 > 0.0 {
            at.extend([(u0, v0), (u1, v0)]);
        }
        at.push(face.less.unwrap_or((u1, v1)));
        let bodies: Vec<_> = if matches!(what, "rectangle" | "wall") {
            [-0.8, 0.0, 0.8].map(|by| skewed(&face, by * e)).into()
        } else {
            let (body, [key, _]) = face.patch.bounded_by::<f64>(&face.sides());
            vec![(body, key)]
        };
        let mut counts = [0usize; 3];
        for k in 0..test_utils::fuzz::scaled(150) {
            let corner = at[rng.below(at.len())];
            let (r, turn) = (
                rng.log_uniform(2.0 * e, 100.0 * e),
                rng.range(0.0, core::f64::consts::TAU),
            );
            let (across, up) = (r * turn.cos(), r * turn.sin());
            // Half of them level with the corner.
            let (across, up) = if rng.below(2) == 0 {
                (r * turn.cos().signum(), 0.0)
            } else {
                (across, up)
            };
            let p = face.beside(corner, across, up);
            let holds = face.holds(p);
            // Within two ε of the trim the closed form does not say which
            // side of the stored edge a station is on.
            if [(2.0, 0.0), (-2.0, 0.0), (0.0, 2.0), (0.0, -2.0)]
                .iter()
                .any(|&(a, b)| face.holds(face.beside(corner, across + a * e, up + b * e)) != holds)
            {
                continue;
            }
            for (body, key) in &bodies {
                match door(body, *key, p) {
                    None => counts[2] += 1,
                    Some(got) => {
                        counts[usize::from(!got)] += 1;
                        assert_eq!(
                            got,
                            holds,
                            "station {k} on {what}, {:.3} ε across and {:.3} ε up from \
                             {corner:?}; {replay}",
                            across / e,
                            up / e
                        );
                    }
                }
            }
        }
        println!(
            "DOOR\t{what}\tin {}\tout {}\tunread {}",
            counts[0], counts[1], counts[2]
        );
    }
}

mod probe;
