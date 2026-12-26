//! **A planar face as its whole sector at the point** ([`cleared_fan`]),
//! against its piece ([`face_piece`]): two prisms that touch at a corner, an
//! edge or inside a face, read by [`rest::judge`] and each by itself by
//! [`rest::one_material`], never rest one way and cross the other; and a
//! touch that pieces leave in band reads by sectors what it reads by pieces a
//! little further along.

#![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

// Gated to the reader it checks and the band it decides with.
test_utils::gated_to![
    "crates/topo/src/link.rs",
    "crates/geom-core/src/predicate.rs",
    "crates/geom-core/src/tolerance.rs",
];

use geom_core::Tol;
use test_utils::fuzz::{self, Rng};

use super::*;

fn band() -> Band {
    Band::linear(Tol::witness()).expect("the witness tolerance is a band")
}

/// A polygonal face of a prism: its outward normal, and its ring with its
/// interior on the left, each corner by its number in the prism.
struct Flat {
    outward: Vec3<f64>,
    ring: Vec<usize>,
}

/// A prism over `plan`, turned counterclockwise, from `z = −1` to its top at
/// `z = 0`: the corners `0..n` around the top, and `n..2n` below them.
struct Prism {
    corners: Vec<Point3<f64>>,
    faces: Vec<Flat>,
}

fn prism(plan: &[(f64, f64)]) -> Prism {
    let n = plan.len();
    let at = |z| move |&(x, y): &(f64, f64)| Point3::new(x, y, z);
    let mut faces = vec![
        Flat {
            outward: Vec3::new(0.0, 0.0, 1.0),
            ring: (0..n).collect(),
        },
        Flat {
            outward: Vec3::new(0.0, 0.0, -1.0),
            ring: (n..2 * n).rev().collect(),
        },
    ];
    for i in 0..n {
        let j = (i + 1) % n;
        let (dx, dy) = (plan[j].0 - plan[i].0, plan[j].1 - plan[i].1);
        faces.push(Flat {
            outward: Vec3::new(dy, -dx, 0.0).normalize(),
            ring: vec![n + i, n + j, j, i],
        });
    }
    Prism {
        corners: plan
            .iter()
            .map(at(0.0))
            .chain(plan.iter().map(at(-1.0)))
            .collect(),
        faces,
    }
}

/// Where a prism is touched, on its top.
#[derive(Clone, Copy, Debug)]
enum Stands {
    Corner(usize),
    /// Inside the edge from this corner to the next, this far along it.
    Edge(usize, f64),
    Inside(f64, f64),
}

/// How a face holds a point, where it does.
type HoldOf = dyn Fn(&Flat) -> Option<Hold>;

/// The faces of `prism` that hold the point `at`, each as `built` makes it,
/// turned by `turn` about that point, which is then the origin.
fn link(
    prism: &Prism,
    at: Stands,
    turn: impl Fn(Vec3<f64>) -> Vec3<f64>,
    built: impl Fn(&Planar<'_, f64>, Point3<f64>, &[Hold]) -> Result<Vec<FaceSector<f64>>, TouchUnread>,
) -> Result<Link<f64>, TouchUnread> {
    let n = prism.corners.len() / 2;
    let key = |k: usize| VertexKey::from(slotmap::KeyData::from_ffi(k as u64 + 1));
    let (p, holds): (_, Box<HoldOf>) = match at {
        Stands::Corner(k) => (
            prism.corners[k],
            Box::new(move |f| f.ring.contains(&k).then_some(Hold::Corner(key(k)))),
        ),
        Stands::Edge(k, t) => {
            let j = (k + 1) % n;
            (
                prism.corners[k] + (prism.corners[j] - prism.corners[k]) * t,
                Box::new(move |f| {
                    let both = f.ring.contains(&k) && f.ring.contains(&j);
                    both.then_some(Hold::Edge(key(k), key(j)))
                }),
            )
        }
        Stands::Inside(x, y) => (
            Point3::new(x, y, 0.0),
            Box::new(|f| (f.outward.z > 0.5).then_some(Hold::Inside)),
        ),
    };
    let origin = Point3::new(0.0, 0.0, 0.0);
    let mut sectors = Vec::new();
    for face in &prism.faces {
        let Some(hold) = holds(face) else {
            continue;
        };
        let ring: Vec<_> = (face.ring.iter())
            .map(|&k| origin + turn(prism.corners[k] - p))
            .collect();
        let outward = turn(face.outward);
        let across = (ring[1] - ring[0]).normalize();
        let planar = Planar {
            surface: geom::Surface::Plane {
                frame: geom::Frame::new(ring[0], outward, across),
            },
            sense: geom_brep::FaceSense::ALONG,
            outward,
            loops: &[face.ring.iter().map(|&k| key(k)).collect()],
            rings: vec![ring],
        };
        sectors.extend(built(&planar, origin, &[hold])?);
    }
    Link::of(origin, sectors)
}

fn whole(
    f: &Planar<'_, f64>,
    p: Point3<f64>,
    h: &[Hold],
) -> Result<Vec<FaceSector<f64>>, TouchUnread> {
    FaceSector::of_face_as(Faces::Sectors, f, p, h, band())
}

fn reached(
    f: &Planar<'_, f64>,
    p: Point3<f64>,
    h: &[Hold],
) -> Result<Vec<FaceSector<f64>>, TouchUnread> {
    FaceSector::of_face_as(Faces::Reached, f, p, h, band())
}

fn piece(
    f: &Planar<'_, f64>,
    p: Point3<f64>,
    h: &[Hold],
) -> Result<Vec<FaceSector<f64>>, TouchUnread> {
    FaceSector::of_face(f, p, h, band())
}

/// The rotation by `angle` about `axis`.
fn turned(axis: Vec3<f64>, angle: f64) -> impl Fn(Vec3<f64>) -> Vec3<f64> {
    let (s, c) = angle.sin_cos();
    move |v| v * c + axis.cross(v) * s + axis * (axis.dot(v) * (1.0 - c))
}

fn unit(r: &mut Rng) -> Vec3<f64> {
    loop {
        let v = Vec3::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0));
        if v.norm() > 0.2 && v.norm() < 1.0 {
            return v.normalize();
        }
    }
}

/// A prism on a plan that is star-shaped about the origin, every gap between
/// two corners under half a turn, and its reflex corners as they fall.
fn drawn(r: &mut Rng) -> (Prism, Stands) {
    let n = 3 + r.below(5);
    let plan: Vec<_> = (0..n)
        .map(|k| {
            let at = (k as f64 + r.range(0.3, 0.7)) * core::f64::consts::TAU / n as f64;
            let out = r.range(0.3, 1.5);
            (out * at.cos(), out * at.sin())
        })
        .collect();
    let touched = match r.below(3) {
        0 => Stands::Corner(r.below(n)),
        1 => Stands::Edge(r.below(n), r.range(0.2, 0.8)),
        _ => Stands::Inside(0.0, 0.0),
    };
    (prism(&plan), touched)
}

/// **Neither reading contradicts the other**, over prisms on star-shaped
/// plans in any two places against each other, some with their tops on one
/// plane.
#[test]
fn a_whole_sector_and_a_piece_never_say_opposite_things() {
    let mut r = fuzz::start("a_whole_sector_and_a_piece_never_say_opposite_things");
    for case in 0..fuzz::scaled(3_000) {
        let (a, b) = (drawn(&mut r), drawn(&mut r));
        let (axis, angle) = (unit(&mut r), r.range(0.0, 3.0));
        let over = turned(Vec3::new(1.0, 0.0, 0.0), core::f64::consts::PI);
        let flush = r.below(3) == 0;
        let free = turned(axis, angle);
        let place = |v| if flush { over(v) } else { free(v) };
        let same = |v| v;
        let mut said: Vec<(&str, TouchVerdict)> = Vec::new();
        for (what, x, y) in [
            (
                "pieces",
                link(&a.0, a.1, same, piece),
                link(&b.0, b.1, place, piece),
            ),
            (
                "sectors",
                link(&a.0, a.1, same, whole),
                link(&b.0, b.1, place, whole),
            ),
            (
                "sectors no farther than they reach",
                link(&a.0, a.1, same, reached),
                link(&b.0, b.1, place, reached),
            ),
            (
                "one of each",
                link(&a.0, a.1, same, piece),
                link(&b.0, b.1, place, whole),
            ),
        ] {
            let (Ok(x), Ok(y)) = (x, y) else {
                continue;
            };
            for alone in [&x, &y] {
                assert_ne!(
                    rest::one_material(alone, band()),
                    TouchVerdict::Crossing,
                    "case {case}, {what}: a prism alone; {:?}, {:?}; {}",
                    a.1,
                    b.1,
                    fuzz::replay()
                );
            }
            said.push((what, rest::judge(&x, &y, band())));
        }
        let any = |want: fn(&TouchVerdict) -> bool| said.iter().any(|(_, v)| want(v));
        assert!(
            !(any(|v| matches!(v, TouchVerdict::Rest(_))) && any(|v| *v == TouchVerdict::Crossing)),
            "case {case}, flush {flush}, {:?} against {:?}: {said:?}; {}",
            a.1,
            b.1,
            fuzz::replay()
        );
    }
}

/// **A point a band or two off the centre of a square reads as one well off
/// it does** ([`Faces::in_turn`]): the square's piece is in band, two of its
/// corners being along one line from the point, and its whole sector gives a
/// corner that stands on it a rest, and one that leans into it a crossing. A
/// point as near an edge of the square has no sector either.
#[test]
fn a_touch_that_pieces_leave_in_band_reads_by_whole_sectors() {
    let square = prism(&[(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]);
    let same = |v| v;
    let made = |prism: &Prism, at, turn: &dyn Fn(Vec3<f64>) -> Vec3<f64>, faces| {
        link(prism, at, turn, |f, p, h| {
            FaceSector::of_face_as(faces, f, p, h, band())
        })
    };
    // The cube's corner stood on its space diagonal, and laid over.
    let corner = |lean: f64, faces| {
        let up = turned(
            Vec3::new(1.0, -1.0, 0.0).normalize(),
            (1.0 / 3.0_f64.sqrt()).acos() + lean,
        );
        let down = turned(Vec3::new(1.0, 0.0, 0.0), core::f64::consts::PI);
        made(&square, Stands::Corner(2), &|v| down(up(v)), faces)
    };
    let read = |lean: f64, at: Stands| {
        Faces::in_turn(
            |faces| match (corner(lean, faces), made(&square, at, &same, faces)) {
                (Ok(corner), Ok(floor)) => rest::judge(&corner, &floor, band()),
                (Err(why), _) | (_, Err(why)) => why.into(),
            },
        )
    };
    let off = |e: f64| Stands::Inside(e * band().zero(), 0.0);
    let in_band: Vec<f64> = [0.5, 1.5, 3.0, 5.0]
        .into_iter()
        .filter(|&e| {
            made(&square, off(e), &same, Faces::Pieces).err() == Some(TouchUnread::PieceInBand)
        })
        .collect();
    assert!(!in_band.is_empty(), "a piece in band near the centre");
    for at in in_band
        .into_iter()
        .map(off)
        .chain([Stands::Inside(0.1, 0.0)])
    {
        let stood = read(0.0, at);
        assert!(
            matches!(stood, TouchVerdict::Rest(_)),
            "{at:?}, stood on it: {stood:?}"
        );
        assert_eq!(read(1.0, at), TouchVerdict::Crossing, "{at:?}, leaning in");
    }
    let at_the_edge = Stands::Inside(1.0 - 3.0 * band().zero(), 0.0);
    assert!(matches!(read(0.0, at_the_edge), TouchVerdict::Unread(_)));
}
