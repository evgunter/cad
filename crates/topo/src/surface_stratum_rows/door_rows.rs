//! **A cone's point door beside a vertex where a ruling ends**: the
//! station's own ruling runs a few ε from the edge's, and the two meet
//! only at the apex ([`crate::region::Course::clear_of`]).

use core::f64::consts::PI;

use geom_core::{Band, Point3};

use super::{CONE, FaceKey, Kind, Patch, Pose, Side, posed, tol};
use crate::Body;
use crate::contain::FaceContainment;

fn eps() -> f64 {
    tol().eps()
}

/// The band the door is handed on `face`, its top the trim's error.
fn trim_band(body: &Body<f64>, face: FaceKey) -> Band {
    let wide = Band::linear(tol()).unwrap();
    let band = crate::test_support::trim_band(body, face, wide).unwrap();
    assert!(band.escalate() < 2.0 * eps(), "a certified trim: {band:?}");
    band
}

/// Where the door places `p` against `face`, asked at `band`: in it or out
/// of it, `None` where it names neither.
fn door<T: geom_core::Certifies + geom_brep::ScalarLanes + crate::props::AtRestPolicy>(
    body: &Body<T>,
    face: FaceKey,
    p: Point3<f64>,
    band: Band,
) -> Option<bool> {
    let at = p.map(T::from_f64);
    match crate::contain::curved_face_containment(body, face, at, band) {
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
        let asked = [
            (
                cone,
                vec![
                    ((0.25, 1.5), -1.0),
                    ((1.25, 1.5), 1.0),
                    ((0.25, 0.5), -1.0),
                    ((1.25, 0.5), 1.0),
                    ((1.25, 1.0), -1.0),
                    ((1.25, 1.0), 1.0),
                ],
            ),
            (
                tipped,
                vec![
                    ((0.25, 1.5), -1.0),
                    ((1.25, 1.5), 1.0),
                    ((0.25, 0.75), -1.0),
                    ((0.25, 0.75), 1.0),
                ],
            ),
            (wall, vec![((0.25, 1.5), -1.0), ((1.25, 0.5), 1.0)]),
            (l, vec![((0.75, 1.0), -1.0), ((0.75, 1.5), 1.0)]),
        ];
        for (face, stations) in asked {
            let (body, [key, _]) = face.patch.bounded_by::<T>(&face.sides());
            let (at_f64, [face_at_f64, _]) = face.patch.bounded_by::<f64>(&face.sides());
            let band = trim_band(&at_f64, face_at_f64);
            for ((at, way), off) in stations
                .into_iter()
                .flat_map(|station| [3.0, 9.8].map(|off| (station, off)))
            {
                let p = face.beside(at, way * off * e, 0.0);
                let got = door(&body, key, p, band);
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
/// ruling at the top, and as far the other way at the bottom. The two arcs
/// that end there keep their own spans, so each vertex stands `by` off its
/// arc's end, as an edge's certified error lets it.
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

/// **A station beside a ruling stored up to `0.8ε` off its line, to either
/// side, is placed**, on a cone's rectangle and a cylinder's: `3ε` and
/// `9.8ε` out from each of its ends, level with it, and `10ε` to either side
/// of its middle. Red where the door answers nothing beside such an edge.
/// Left to the crossing reading, one of them is not placed: `3ε` from the
/// cone's top, the edge stored `0.45ε` off.
#[test]
fn a_station_beside_a_ruling_stored_off_its_line_is_placed_on_its_own_side() {
    let e = eps();
    let mut wrong = Vec::new();
    for patch in [CONE, WALL] {
        let face = Face::whole(posed(patch, Pose::turned()));
        let ((u0, _), (v0, v1)) = (face.patch.u, face.patch.v);
        for by in [-0.8, -0.45, 0.45, 0.8] {
            let (body, key) = skewed(&face, by * e);
            let band = trim_band(&body, key);
            for (v, off) in [
                (v0, -3.0),
                (v0, -9.8),
                (v1, -3.0),
                (v1, -9.8),
                (0.5 * (v0 + v1), -10.0),
                (0.5 * (v0 + v1), 10.0),
            ] {
                let got = door(&body, key, face.beside((u0, v), off * e, 0.0), band);
                if got != Some(off > 0.0) {
                    wrong.push(format!(
                        "{off} ε round at {v}, stored {by} ε off: {got:?} on {face:?}"
                    ));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **No station is placed on the wrong side**, at random within a hundred
/// ε of a corner or beside a ruling's middle, on each face, its side
/// ruling stored true or up to `0.8ε` off to either side: each is read
/// against the face by its closed form, and a station within `2ε` of the
/// trim is not drawn. A station the door leaves unread passes here: that
/// it answers beside a ruling is the fixtures' above.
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
        let bodies: Vec<_> = bodies
            .into_iter()
            .map(|(body, key)| (trim_band(&body, key), body, key))
            .collect();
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
            for (band, body, key) in &bodies {
                assert!(
                    door(body, *key, p, *band).is_none_or(|got| got == holds),
                    "station {k} on {what}, {:.3} ε across and {:.3} ε up from {corner:?}, \
                     which the face holds: {holds}; {replay}",
                    across / e,
                    up / e
                );
            }
        }
    }
}

/// **A station on a cone's mirror nappe is never read on its opening one**: a
/// sector of the mirror nappe, on flat cones up to a kilometre off, held at the
/// apex and at a circle, and stations over it whose height over the apex is
/// within a few roundings of the band's top, read at the least trim error that a
/// run may have, whatever this run's is. In the band the height does not say the nappe, and
/// the chart's own foot is on the opening one by convention, a rounding from
/// where the band ends. None is off the face; one a hundred bands up is in it.
/// Red if the nappe is read off that foot.
#[test]
fn a_station_on_a_cones_mirror_nappe_is_never_read_on_its_opening_one() {
    let mut rng = test_utils::fuzz::start("a_cones_mirror_nappe");
    let mut built = 0;
    let worst = 1.37e-12;
    let least = Band::new(0.5 * worst, worst).unwrap();
    for case in 0..48 {
        let angle = [1.4, 1.45, 1.5, 1.54][case % 4];
        let mut o = || rng.range(-900.0, 900.0);
        let patch = Patch {
            kind: Kind::Cone(angle),
            pose: Pose {
                o: Point3::new(o(), o(), o()),
                ..Pose::turned()
            },
            u: (-1.3, 1.3),
            v: (0.0, 1.0),
        };
        let stored = super::Stored {
            mirror: true,
            held: (case % 3 == 0).then(|| rng.log_uniform(1e-2, 1.0)),
        };
        let surface = stored.surface::<f64>(&patch);
        let Some((body, [face, _])) = super::bounded_on(surface.clone(), &patch.sides()) else {
            continue;
        };
        built += 1;
        let up = |height: f64, u: f64| {
            let s = height / angle.cos();
            let ((u, _), (v, _)) = stored.cell(&patch, (u, u), (s, s));
            door(&body, face, surface.eval(u, v), least)
        };
        assert_eq!(up(100.0 * worst, 0.0), Some(true), "{patch:?}, {stored:?}");
        // A few units in the last place of the origin's coordinates.
        let few = 1e-15 * (patch.pose.o - Point3::origin()).norm();
        for _ in 0..60 {
            let (h, u) = (worst + rng.range(-1.0, 1.0) * few, rng.range(-0.3, 0.3));
            assert_ne!(
                up(h, u),
                Some(false),
                "{patch:?}, {stored:?}: at azimuth {u}, {} of the band's top high, {}",
                h / worst,
                test_utils::fuzz::replay()
            );
        }
    }
    assert!(built > 0, "no patch was built");
}
