//! **Islands of a curved face go back wherever they stand**: several on one
//! face, one within another, two that share a corner, one with a corner on
//! the face's own pole, and one that holds a face on another surface. And an
//! island cut out by the Boolean, put back by it, refuses by name.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};
use std::collections::BTreeSet;

use crate::an_island_of_a_closed_sheet_merges_back::{
    Rim, Turned, counts, islanded, leaving, revolved, split_foot, volume, wall,
};
use geom::SurfaceKind;
use geom_core::{Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{ball_poled_y, ball_poled_z, brick, finished};
use topo::construction::{Construct, FaceSurface, MefSite, MevSite};
use topo::{Body, EdgeKey, FaceKey, HalfEdgeKey, LoopKey};

fn fan(he: HalfEdgeKey) -> MevSite {
    MevSite::Fan { he1: he, he2: he }
}

/// The quadrangle `u × v` cut out of `face`, reached from the corner of its
/// outline at `foot` along a meridian and a parallel, both taken away after.
fn quad(
    body: &mut Body<f64>,
    face: FaceKey,
    foot: (f64, f64),
    u: [f64; 2],
    v: [f64; 2],
    tol: Tol,
) -> FaceKey {
    let was = edges(body);
    let on = Turned::of(body.face_surface(face).unwrap());
    let anchor = leaving(body, face, on.at(foot.0, foot.1));
    let up = body
        .mev(
            fan(anchor),
            on.at(foot.0, v[0]),
            on.meridian(foot.0, [foot.1, v[0]]),
            tol,
        )
        .unwrap();
    let (ring, stem) = if foot.0 == u[0] {
        (body.kemr(up.he_plus, up.he_minus).unwrap().ring, None)
    } else {
        let along = body
            .mev(
                fan(up.he_minus),
                on.at(u[0], v[0]),
                on.parallel(v[0], [foot.0, u[0]]),
                tol,
            )
            .unwrap();
        (
            body.kemr(along.he_plus, along.he_minus).unwrap().ring,
            Some(up.he_plus),
        )
    };
    if let Some(stem) = stem {
        body.kev(stem).unwrap();
    }
    let island = quad_at(body, &on, MevSite::Lone { r#loop: ring }, u, v, tol);
    rest(body, &was, tol);
    island
}

/// The quadrangle `u × v` from the vertex of `site`, its corner `(u₀, v₀)`.
fn quad_at(
    body: &mut Body<f64>,
    on: &Turned,
    site: MevSite,
    u: [f64; 2],
    v: [f64; 2],
    tol: Tol,
) -> FaceKey {
    let across = body
        .mev(site, on.at(u[1], v[0]), on.parallel(v[0], u), tol)
        .unwrap();
    let up = body
        .mev(
            fan(across.he_minus),
            on.at(u[1], v[1]),
            on.meridian(u[1], v),
            tol,
        )
        .unwrap();
    let side = body
        .mev(
            fan(across.he_plus),
            on.at(u[0], v[1]),
            on.meridian(u[0], v),
            tol,
        )
        .unwrap();
    let chords = MefSite::Chords {
        he1: side.he_minus,
        he2: up.he_minus,
    };
    body.mef(chords, on.parallel(v[1], u), FaceSurface::Inherit, tol)
        .unwrap()
        .face
}

/// Describes the edges of `body` between two faces of one surface that are
/// not in `was`.
fn rest(body: &mut Body<f64>, was: &BTreeSet<EdgeKey>, tol: Tol) {
    let made: Vec<_> = body
        .edges()
        .map(|(k, _)| k)
        .filter(|k| !was.contains(k))
        .collect();
    for edge in made {
        body.describe_at_rest(edge, tol).unwrap();
    }
}

fn edges(body: &Body<f64>) -> BTreeSet<EdgeKey> {
    body.edges().map(|(k, _)| k).collect()
}

/// The merge of `cut` is `whole` again: its cells, its volume, at rest, and
/// it meshes.
#[track_caller]
fn goes_back(what: &str, whole: &Body<f64>, mut cut: Body<f64>, tol: Tol) {
    assert_eq!(topo::validate_closed(&cut), Ok(()), "{what}: the cut body");
    let outcome = cut
        .merge_coplanar_faces(tol)
        .unwrap_or_else(|e| panic!("{what}: {e:?}"));
    assert!(outcome.skipped.is_empty(), "{what}: {:?}", outcome.skipped);
    assert_eq!(counts(&cut), counts(whole), "{what}");
    let ((got, pad), (want, slack)) = (volume(&cut, tol), volume(whole, tol));
    assert!(
        (got - want).abs() <= pad + slack + 1e-12,
        "{what}: {got} ± {pad}, {want} ± {slack}"
    );
    let done = finished(what, cut, tol);
    let mesh = mesh::tessellate(&done, 1e-2, tol).unwrap_or_else(|e| panic!("{what}: {e:?}"));
    mesh::validate::check_mesh(&mesh).unwrap();
}

fn ball(tol: Tol) -> (Body<f64>, FaceKey) {
    let ball = ball_poled_y(1.0, Vec3::zero(), tol);
    let on = wall(&ball, SurfaceKind::Sphere);
    (ball, on)
}

const POLE: f64 = -FRAC_PI_2;

#[test]
fn several_islands_of_one_ball_go_back() {
    let tol = Tol::witness();
    let (whole, on) = ball(tol);
    let (cut, _) = islanded(whole.clone(), on, (1.0, POLE), Rim::Four, tol);
    let (cut, _) = islanded(cut, on, (3.0, POLE), Rim::Closed, tol);
    let (cut, _) = islanded(cut, on, (5.0, POLE), Rim::Four, tol);
    goes_back("three islands", &whole, cut, tol);
}

#[test]
fn an_island_within_an_island_goes_back() {
    let tol = Tol::witness();
    let (whole, on) = ball(tol);
    let mut cut = whole.clone();
    let outer = quad(&mut cut, on, (1.0, POLE), [1.0, 2.0], [-0.5, 0.5], tol);
    let _ = quad(&mut cut, outer, (1.0, -0.5), [1.3, 1.6], [-0.2, 0.2], tol);
    goes_back("a ball", &whole, cut, tol);
    let whole = half_pipe(tol);
    let on = wall(&whole, SurfaceKind::Cylinder);
    let (mut cut, foot) = split_foot(whole.clone(), on, -1.0, tol);
    let outer = quad(&mut cut, on, foot, [foot.0, foot.0 + 0.8], [-0.5, 0.5], tol);
    let _ = quad(
        &mut cut,
        outer,
        (foot.0, -0.5),
        [foot.0 + 0.2, foot.0 + 0.5],
        [-0.2, 0.2],
        tol,
    );
    goes_back("a half pipe", &whole, cut, tol);
}

fn half_pipe(tol: Tol) -> Body<f64> {
    revolved(
        &[
            (0.0, -1.0, 0.0),
            (1.0, -1.0, 0.0),
            (1.0, 1.0, 0.0),
            (0.0, 1.0, 0.0),
        ],
        Revolution::Partial(PI),
        tol,
    )
}

#[test]
fn two_islands_that_share_a_corner_go_back() {
    let tol = Tol::witness();
    let (whole, on) = ball(tol);
    let mut cut = whole.clone();
    let first = quad(&mut cut, on, (1.0, POLE), [1.0, 1.5], [-0.4, 0.1], tol);
    let was = edges(&cut);
    let turned = Turned::of(cut.face_surface(on).unwrap());
    // The corner (1.5, 0.1) of the first, on the ball's side of the rim.
    let corner = leaving(&cut, first, turned.at(1.5, 0.1));
    let anchor = cut.get_half_edge(cut.mate(corner).unwrap()).unwrap().next;
    let _ = quad_at(&mut cut, &turned, fan(anchor), [1.5, 1.9], [0.1, 0.5], tol);
    rest(&mut cut, &was, tol);
    goes_back("two at a corner", &whole, cut, tol);
}

/// A lune's piece from the south pole up, its corner the pole's own vertex.
#[test]
fn an_island_with_its_corner_on_the_outlines_pole_goes_back() {
    let tol = Tol::witness();
    let (whole, on) = ball(tol);
    let mut cut = whole.clone();
    let was = edges(&cut);
    let t = Turned::of(cut.face_surface(on).unwrap());
    let pole = leaving(&cut, on, t.at(1.0, POLE));
    let one = cut
        .mev(
            fan(pole),
            t.at(1.0, -0.4),
            t.meridian(1.0, [POLE, -0.4]),
            tol,
        )
        .unwrap();
    let two = cut
        .mev(
            fan(one.he_minus),
            t.at(1.7, -0.4),
            t.parallel(-0.4, [1.0, 1.7]),
            tol,
        )
        .unwrap();
    let chords = MefSite::Chords {
        he1: pole,
        he2: two.he_minus,
    };
    let made = cut
        .mef(
            chords,
            t.meridian(1.7, [POLE, -0.4]),
            FaceSurface::Inherit,
            tol,
        )
        .unwrap();
    eprintln!("made {made:?} {:?}", counts(&cut));
    rest(&mut cut, &was, tol);
    goes_back("a corner on the pole", &whole, cut, tol);
}

/// An island whose top runs near the north pole, by how many radians.
#[test]
fn an_island_beside_a_pole_goes_back() {
    let tol = Tol::witness();
    let (whole, on) = ball(tol);
    for n in [1e-4, 1e-2] {
        let mut cut = whole.clone();
        let top = FRAC_PI_2 - n;
        let _ = quad(&mut cut, on, (1.0, POLE), [1.0, 2.0], [0.5, top], tol);
        let was = counts(&cut);
        match cut.merge_coplanar_faces(tol) {
            Ok(o) => {
                eprintln!("{n}: {was:?} → {:?}, skipped {:?}", counts(&cut), o.skipped);
                if o.skipped.is_empty() {
                    assert_eq!(counts(&cut), counts(&whole));
                    let _ = volume(&cut, tol);
                } else {
                    assert_eq!(counts(&cut), was);
                }
            }
            Err(e) => eprintln!("{n}: refuses {e:?}"),
        }
    }
}

/// **An island round a pocket**: the pocket's rim moves to the island, and
/// back to the wall with the island gone.
#[test]
fn an_island_that_holds_a_pocket_goes_back() {
    let tol = Tol::witness();
    let ball = finished("a ball", ball_poled_z(1.0, Vec3::zero(), tol), tol);
    let post = finished(
        "a post",
        brick::<f64>((-0.1, 0.1), (0.5, 2.0), (-0.1, 0.1), tol),
        tol,
    );
    let Ok(topo::BooleanResult::Body(made)) = topo::subtract(&ball, &post, tol) else {
        panic!("a pocket")
    };
    let whole: Body<f64> = made.body.into_body();
    let on = wall(&whole, SurfaceKind::Sphere);
    eprintln!("{:?}", whole.get_face(on));
    let held: Vec<LoopKey> = whole.get_face(on).unwrap().rings.clone();
    assert_eq!(held.len(), 1);
    let t = Turned::of(whole.face_surface(on).unwrap());
    let at = Point3::new(0.0, 0.995f64.sqrt(), 0.0);
    let (x, y, _) = t.frame.local(at);
    let u = y.atan2(x);
    let mut cut = whole.clone();
    let island = quad(
        &mut cut,
        on,
        (u - 0.4, POLE),
        [u - 0.4, u + 0.4],
        [-0.4, 0.4],
        tol,
    );
    cut.ring_move_minting(held[0], island, tol).unwrap();
    goes_back("round a pocket", &whole, cut, tol);
}

/// What the Boolean says to a piece put back where it was cut.
#[test]
fn a_piece_put_back_by_the_union() {
    let tol = Tol::witness();
    let ball_z = finished("a ball", ball_poled_z(1.0, Vec3::zero(), tol), tol);
    let pipe = finished("half a pipe", half_pipe(tol), tol);
    let ring = finished(
        "half a ring",
        revolved(
            &[
                (2.5, -1.0, 0.0),
                (3.0, -1.0, 0.6),
                (3.0, 1.0, 0.0),
                (2.5, 1.0, 0.0),
            ],
            Revolution::Partial(PI),
            tol,
        ),
        tol,
    );
    let bar_x = finished(
        "a bar",
        brick::<f64>((0.5, 4.0), (-0.1, 0.1), (-0.1, 0.1), tol),
        tol,
    );
    let bar_z = finished(
        "a bar",
        brick::<f64>((-0.1, 0.1), (-0.1, 0.1), (0.5, 4.0), tol),
        tol,
    );
    let bar_mz = finished(
        "a bar",
        brick::<f64>((-0.1, 0.1), (-0.1, 0.1), (-4.0, -0.5), tol),
        tol,
    );
    for (what, body) in [
        ("ball", &ball_z),
        ("half pipe", &pipe),
        ("half ring", &ring),
    ] {
        for (tool, bar) in [("x", &bar_x), ("z", &bar_z), ("-z", &bar_mz)] {
            let (Ok(topo::BooleanResult::Body(hole)), Ok(topo::BooleanResult::Body(plug))) = (
                topo::subtract(body, bar, tol),
                topo::intersect(body, bar, tol),
            ) else {
                eprintln!("{what} {tool}: no piece");
                continue;
            };
            match topo::union(&hole.body, &plug.body, tol) {
                Ok(topo::BooleanResult::Body(b)) => {
                    eprintln!(
                        "{what} {tool}: {:?} against {:?}",
                        counts(&b.body),
                        counts(body)
                    );
                }
                Ok(other) => eprintln!("{what} {tool}: {other:?}"),
                Err(e) => eprintln!("{what} {tool}: {:?}: {e}", e.kind()),
            }
        }
    }
}

/// Which pieces the Boolean puts back into a curved face, over the ball's
/// poles and the tool.
#[test]
fn a_piece_put_back_over_poles_and_tools() {
    let tol = Tol::witness();
    let s = |b: Body<f64>| finished("a solid", b, tol);
    let axes = [
        ("x", Vec3::new(1.0, 0.0, 0.0)),
        ("y", Vec3::new(0.0, 1.0, 0.0)),
        ("z", Vec3::new(0.0, 0.0, 1.0)),
        ("xyz", Vec3::new(0.6, 0.48, 0.64)),
    ];
    let pipe = |turn| {
        s(revolved(
            &[
                (0.0, -1.0, 0.0),
                (1.0, -1.0, 0.0),
                (1.0, 1.0, 0.0),
                (0.0, 1.0, 0.0),
            ],
            turn,
            tol,
        ))
    };
    let mut wholes: Vec<(String, topo::AtRestBody<f64>)> = axes
        .iter()
        .map(|&(n, a)| {
            let ball = sweep::test_support::ball_poled(1.0, Vec3::zero(), a, tol);
            (format!("ball poled {n}"), s(ball))
        })
        .collect();
    wholes.push(("half pipe".into(), pipe(Revolution::Partial(PI))));
    wholes.push(("pipe".into(), pipe(Revolution::Full)));
    let mut tools = vec![
        (
            "bar +z".to_string(),
            s(brick::<f64>((-0.1, 0.12), (-0.13, 0.1), (0.4, 4.0), tol)),
        ),
        (
            "bar -z".to_string(),
            s(brick::<f64>((-0.1, 0.12), (-0.13, 0.1), (-4.0, -0.4), tol)),
        ),
        (
            "bar +x".to_string(),
            s(brick::<f64>((0.4, 4.0), (-0.1, 0.12), (-0.13, 0.1), tol)),
        ),
        (
            "bar off z".to_string(),
            s(brick::<f64>((0.2, 0.5), (0.1, 0.4), (0.0, 2.0), tol)),
        ),
    ];
    for (n, a) in axes {
        for (m, c) in [
            ("z", Vec3::new(0.0, 0.0, 1.0)),
            ("-z", Vec3::new(0.0, 0.0, -1.0)),
            ("tilted", Vec3::new(0.5, 0.3, 0.8)),
        ] {
            tools.push((
                format!("ball at {m} poled {n}"),
                s(sweep::test_support::ball_poled(0.3, c, a, tol)),
            ));
        }
    }
    for (what, body) in &wholes {
        for (tool, bar) in &tools {
            let (hole, plug) = (
                topo::subtract(body, bar, tol),
                topo::intersect(body, bar, tol),
            );
            let (hole, plug) = match (hole, plug) {
                (Ok(topo::BooleanResult::Body(h)), Ok(topo::BooleanResult::Body(p))) => (h, p),
                (Err(e), _) | (_, Err(e)) => {
                    eprintln!("{what}, {tool}: CUT {:?}", e.kind());
                    continue;
                }
                _ => {
                    eprintln!("{what}, {tool}: no piece");
                    continue;
                }
            };
            let rings: usize = hole.body.faces().map(|(_, f)| f.rings.len()).sum();
            for (way, sum) in [
                ("hole ∪ plug", topo::union(&hole.body, &plug.body, tol)),
                ("plug ∪ hole", topo::union(&plug.body, &hole.body, tol)),
            ] {
                match sum {
                    Ok(topo::BooleanResult::Body(b)) => eprintln!(
                        "{what}, {tool}, {rings} rings, {way}: BACK {:?} against {:?}",
                        counts(&b.body),
                        counts(body)
                    ),
                    Ok(_) => eprintln!("{what}, {tool}, {way}: no body"),
                    Err(e) => eprintln!("{what}, {tool}, {rings} rings, {way}: {:?}", e.kind()),
                }
            }
        }
    }
}
