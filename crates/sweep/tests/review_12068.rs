//! Probes for the review of PR 12068. Each prints what it measured.
#![allow(clippy::all, clippy::pedantic, missing_docs, dead_code)]

use geom_core::{Point2, Tol, WorkAllowance};
use std::collections::BTreeMap;
use sweep::Revolution;
use sweep::blend::fillet_edges;
use sweep::test_support::{block, finished, prism, revolved_about_y};
use topo::{AtRestBody, Body, EdgeKey, FaceKey, NoFlatEnd, Opening, OpeningMode, ShellError};

fn p(x: f64, y: f64) -> Point2<f64> {
    Point2::new(x, y)
}

fn kind(b: &Body<f64>, f: FaceKey) -> String {
    match b.face_surface(f) {
        Ok(s) => format!("{s:?}").split([' ', '(', '{']).next().unwrap().to_owned(),
        Err(_) => "?".into(),
    }
}

/// The edges of `b` whose two ends satisfy `take`.
fn edges_where(b: &Body<f64>, take: impl Fn([[f64; 3]; 2]) -> bool) -> Vec<EdgeKey> {
    b.edges()
        .map(|(k, _)| k)
        .filter(|&k| {
            let at = |v| b.vertex_points().find(|(k, _)| *k == v).unwrap().1;
            let (s, e) = b.edge_vertices(k).unwrap();
            let (s, e) = (at(s), at(e));
            take([[s.x, s.y, s.z], [e.x, e.y, e.z]])
        })
        .collect()
}

fn bodies(tol: Tol) -> Vec<(String, AtRestBody<f64>, f64)> {
    let mut out: Vec<(String, AtRestBody<f64>, f64)> = Vec::new();
    let mut put = |name: String, b: Body<f64>, scale: f64| {
        out.push((name.clone(), finished("probe", b, tol), scale));
    };
    let sharp = finished("block", block::<f64>(0.06, 0.04, 0.03, tol), tol);
    let all: Vec<EdgeKey> = sharp.edges().map(|(k, _)| k).collect();
    for (what, n) in [("all", 12usize), ("one", 1)] {
        let r = 0.004;
        if let Ok(b) = fillet_edges(&sharp, &all[..n], r, tol) {
            put(format!("box rounded {what} r=.004"), Body::clone(&b.body), 0.03);
        }
    }
    put("box".into(), block::<f64>(0.06, 0.04, 0.03, tol), 0.03);
    for sag in [0.02, 0.05, 0.1, 0.3, 0.7, 1.0] {
        put(
            format!("bar chord sag {sag}"),
            prism(vec![(p(-1.0, 0.0), sag), (p(1.0, 0.0), 0.0)], 1.0, tol),
            1.0,
        );
    }
    // A slot: two flats tangent to two half rounds.
    put(
        "stadium".into(),
        prism(
            vec![(p(-1.0, -0.5), 0.0), (p(1.0, -0.5), 1.0), (p(1.0, 0.5), 0.0), (p(-1.0, 0.5), 1.0)],
            1.0,
            tol,
        ),
        1.0,
    );
    // Wedges of a leaning wall.
    for deg in [2.0f64, 5.0, 10.0, 20.0, 45.0, 70.0] {
        let h = 2.0 * deg.to_radians().tan();
        put(
            format!("wedge {deg}"),
            prism(vec![(p(0.0, 0.0), 0.0), (p(2.0, 0.0), 0.0), (p(2.0, h), 0.0)], 1.0, tol),
            h.min(1.0),
        );
    }
    // Turned bodies: narrowing neck, dome on a rod, frustums, half ball.
    let full = Revolution::Full;
    put(
        "tangent dome on a rod".into(),
        revolved_about_y(
            vec![(p(0.0, 0.0), 0.0), (p(0.5, 0.0), 0.0), (p(0.5, 1.0), (std::f64::consts::FRAC_PI_8).tan()), (p(0.0, 1.5), 0.0)],
            full, tol),
        0.5,
    );
    for lean in [-0.3, -0.1, 0.1, 0.3] {
        put(
            format!("frustum top r {}", 0.5 + lean),
            revolved_about_y(
                vec![(p(0.0, 0.0), 0.0), (p(0.5, 0.0), 0.0), (p(0.5 + lean, 1.0), 0.0), (p(0.0, 1.0), 0.0)],
                full, tol),
            0.5,
        );
    }
    put(
        "half ball".into(),
        revolved_about_y(
            vec![(p(0.0, 0.0), 0.0), (p(0.5, 0.0), (std::f64::consts::FRAC_PI_8).tan()), (p(0.0, 0.5), 0.0)],
            full, tol),
        0.5,
    );
    put(
        "shallow cap".into(),
        revolved_about_y(
            vec![(p(0.0, 0.0), 0.0), (p(0.5, 0.0), 0.1), (p(0.0, 0.1), 0.0)],
            full, tol),
        0.1,
    );
    out
}

fn volume(b: &AtRestBody<f64>, tol: Tol) -> f64 {
    match topo::mass_properties(b, tol, topo::test_support::pinned_resolution(tol)) {
        Ok(m) => m.enclosure.volume,
        Err(_) => f64::NAN,
    }
}

type Out = Result<(), ShellError<f64>>;
fn open_flat(b: &AtRestBody<f64>, t: f64, faces: &[FaceKey], tol: Tol) -> Out {
    topo::shell_open(b, t, &Opening::of_list(faces.to_vec(), OpeningMode::Flat).unwrap(), tol, WorkAllowance::ONE).map(|_| ())
}

fn head(s: &str) -> String {
    s.chars().take(230).collect()
}

/// Every face of every body, at eight thicknesses: what refuses, what the
/// door's own words were, and whether the advice opens it.
#[test]
fn survey() {
    let tol = Tol::witness();
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    for (name, body, scale) in bodies(tol) {
        let faces: Vec<FaceKey> = body.faces().map(|(k, _)| k).collect();
        for &f in &faces {
            for frac in [0.02, 0.1, 0.13, 0.15, 0.2, 0.3, 0.45, 0.8, 1.2] {
                let t = scale * frac;
                let closed = topo::shell(&body, t, tol, WorkAllowance::ONE).map(|_| ());
                let r = open_flat(&body, t, &[f], tol);
                let tag = match &r {
                    Ok(()) => "opens".to_owned(),
                    Err(ShellError::NoFlatEnd { why, .. }) => format!("NoFlatEnd::{why:?}"),
                    Err(e) => format!("{e:?}").split([' ', '{', '(']).next().unwrap().to_owned(),
                };
                *tally.entry(tag.clone()).or_default() += 1;
                let Err(e) = r else { continue };
                let said = match e {
                    ShellError::NoFlatEnd { face, why, error, .. } => {
                        let hid = ShellError::Face { face, error }.to_string();
                        let thinner = [0.5, 0.25, 0.1, 0.02, 0.002]
                            .into_iter()
                            .find(|k| open_flat(&body, t * k, &[f], tol).is_ok());
                        let other = faces.iter().find(|&&g| g != f && open_flat(&body, t, &[g], tol).is_ok());
                        format!("{why:?} thinner={thinner:?} other_face={} HID: {}", other.is_some(), head(&hid))
                    }
                    e => head(&e.to_string()),
                };
                println!(
                    "{name} | {} {f:?} t={t:.4} | {tag} | closed={} | {said}",
                    kind(&body, f),
                    match closed { Ok(()) => "ok".into(), Err(e) => head(&e.to_string()).chars().take(90).collect::<String>() },
                );
            }
        }
    }
    println!("TALLY {tally:#?}");
}

/// The unbuilt modes against every other fault at once.
#[test]
fn unbuilt_modes_read_nothing() {
    let tol = Tol::witness();
    let body = finished("b", block::<f64>(1.0, 1.0, 1.0, tol), tol);
    let f = body.faces().next().unwrap().0;
    for mode in [OpeningMode::Square, OpeningMode::Mitred] {
        for t in [0.1, -1.0, 0.0, f64::NAN, f64::INFINITY] {
            for faces in [vec![f], vec![f, f], vec![FaceKey::default()]] {
                let r = topo::shell_open(&body, t, &Opening::of_list(faces, mode).unwrap(), tol, WorkAllowance::ONE);
                assert!(matches!(r, Err(ShellError::ModeNotBuilt { mode: m }) if m == mode));
            }
        }
    }
    let e = topo::shell_open(&body, 0.1, &Opening::of([f], OpeningMode::Flat), tol, WorkAllowance::ONE).unwrap();
    println!("box 1 open .1: volume {} want {}", volume(&e.body, tol), 1.0 - 0.8 * 0.8 * 0.9);
}

/// The smooth advice followed: round only what does not touch the top.
#[test]
fn the_smooth_advice() {
    let tol = Tol::witness();
    let (w, d, h) = (0.06, 0.04, 0.03);
    let sharp = finished("block", block::<f64>(w, d, h, tol), tol);
    let below = edges_where(&sharp, |[a, b]| !(a[2] > h - 1e-9 && b[2] > h - 1e-9));
    for r in [0.001, 0.002, 0.004] {
        for t in [0.0005, 0.002, 0.004, 0.006] {
            let all: Vec<EdgeKey> = sharp.edges().map(|(k, _)| k).collect();
            for (what, es) in [("all", &all), ("sharp top", &below)] {
                let b = match fillet_edges(&sharp, es, r, tol) {
                    Ok(b) => finished("r", Body::clone(&b.body), tol),
                    Err(e) => { println!("{what} r={r}: fillet {e}"); continue }
                };
                let top = b.faces().map(|(k, _)| k).find(|&f| {
                    let Ok(geom::Surface::Plane { frame, .. }) = b.face_surface(f) else { return false };
                    (frame.origin().z - h).abs() < 1e-9 && frame.axis().z.abs() > 0.99
                }).unwrap();
                let closed = topo::shell(&b, t, tol, WorkAllowance::ONE).map(|_| ());
                let r1 = open_flat(&b, t, &[top], tol);
                let hid = match r1.as_ref().err() {
                    Some(ShellError::NoFlatEnd { error, face, .. }) => ShellError::Face { face: *face, error: error.clone() }.to_string(),
                    _ => String::new(),
                };
                println!("{what} r={r} t={t}: closed {} | open {} | HID {}",
                    closed.map_or_else(|e| head(&e.to_string()), |_| "ok".into()),
                    r1.map_or_else(|e| head(&e.to_string()), |_| "ok".into()), head(&hid));
            }
        }
    }
}

fn plane_at(b: &Body<f64>, axis: usize, at: f64) -> Vec<FaceKey> {
    b.faces().map(|(k, _)| k).filter(|&f| {
        let Ok(geom::Surface::Plane { frame, .. }) = b.face_surface(f) else { return false };
        let (o, n) = (frame.origin(), frame.axis());
        ([o.x, o.y, o.z][axis] - at).abs() < 1e-9 && [n.x, n.y, n.z][axis].abs() > 0.99
    }).collect()
}

fn told(b: &AtRestBody<f64>, r: Result<topo::Shelled<f64>, ShellError<f64>>, tol: Tol) -> String {
    match r {
        Ok(s) => format!("OPENS volume {:.9} of {:.9}", volume(&s.body, tol), volume(b, tol)),
        Err(ShellError::NoFlatEnd { why, face, error, .. }) => format!("NoFlatEnd::{why:?}; HID {}", head(&ShellError::Face { face, error }.to_string())),
        Err(e) => format!("{} : {}", format!("{e:?}").split([' ', '{', '(']).next().unwrap(), head(&e.to_string())),
    }
}
fn open1(b: &AtRestBody<f64>, t: f64, f: &[FaceKey], tol: Tol) -> Result<topo::Shelled<f64>, ShellError<f64>> {
    topo::shell_open(b, t, &Opening::of_list(f.to_vec(), OpeningMode::Flat).unwrap(), tol, WorkAllowance::ONE)
}

/// Where the smooth neighbour is a hollow round, or the opened face a
/// dome, the moved wall does meet the opened face. The same bodies with
/// the joint a hair off smooth, beside the smooth one.
#[test]
fn smooth_where_the_moved_wall_meets_the_opened_face() {
    let tol = Tol::witness();
    let r = 0.5;
    for t in [0.05, 0.1] {
        for off in [0.0f64, 1e-4, 0.01, 0.1, 1.0, 5.0, -0.01, -1.0, -5.0] {
            let theta = (90.0 + 2.0 * off).to_radians();
            let Ok(step) = std::panic::catch_unwind(|| prism(vec![(p(0.0, 0.0), 0.0), (p(3.0, 0.0), 0.0), (p(3.0, 1.0), 0.0),
                (p(1.0 + r, 1.0), -(theta / 4.0).tan()), (p(1.0, 1.0 + r), 0.0), (p(1.0, 3.0), 0.0), (p(0.0, 3.0), 0.0)], 2.0, tol)) else { continue };
            let b = finished("step", step, tol);
            let tread = plane_at(&b, 1, 1.0);
            println!("step t={t} off={off}: {}", told(&b, open1(&b, t, &tread, tol), tol));
        }
        for off in [0.0f64, 1e-4, 0.01, 1.0, -0.01, -1.0] {
            let theta = (90.0 + 2.0 * off).to_radians();
            let Ok(rod) = std::panic::catch_unwind(|| revolved_about_y(vec![(p(0.0, 0.0), 0.0), (p(0.5, 0.0), 0.0), (p(0.5, 1.0), (theta / 4.0).tan()), (p(0.0, 1.5), 0.0)], Revolution::Full, tol)) else { continue };
            let b = finished("rod", rod, tol);
            let dome: Vec<FaceKey> = b.faces().map(|(k, _)| k).filter(|&f| kind(&b, f) == "Sphere").collect();
            println!("dome({}) t={t} off={off}: {}", dome.len(), told(&b, open1(&b, t, &dome, tol), tol));
        }
    }
}

/// `work/shell/opening-a-wall-tangent-to-a-fillet-cylinder-...`'s fixture.
#[test]
fn the_row_of_the_fillet_cylinder() {
    let tol = Tol::witness();
    let q = (std::f64::consts::FRAC_PI_8).tan();
    let b = finished("b", prism(vec![(p(0.0, 0.0), 0.0), (p(1.5, 0.0), q), (p(2.0, 0.5), 0.0), (p(2.0, 2.0), 0.0), (p(0.0, 2.0), 0.0)], 1.0, tol), tol);
    for t in [0.01, 0.2, 0.5, 0.6] {
        println!("t={t}: {}", told(&b, open1(&b, t, &plane_at(&b, 0, 2.0), tol), tol));
        println!("t={t}: closed {}", topo::shell(&b, t, tol, WorkAllowance::ONE).map_or_else(|e| head(&e.to_string()), |_| "ok".into()));
    }
}

/// Two faces opened at once, one of them smooth or short; and a body of two
/// solids whose other one is at fault.
#[test]
fn two_faults_at_once() {
    let tol = Tol::witness();
    let q = (std::f64::consts::FRAC_PI_8).tan();
    let b = finished("b", prism(vec![(p(0.0, 0.0), 0.0), (p(1.5, 0.0), q), (p(2.0, 0.5), 0.0), (p(2.0, 2.0), 0.0), (p(0.0, 2.0), 0.0)], 1.0, tol), tol);
    let (side, top, left) = (plane_at(&b, 0, 2.0), plane_at(&b, 2, 1.0), plane_at(&b, 0, 0.0));
    for t in [0.05, 0.3, 0.6, 0.99, 1.2] {
        for (what, faces) in [("top", vec![top[0]]), ("left+side", vec![left[0], side[0]]), ("side", vec![side[0]]), ("left", vec![left[0]])] {
            println!("t={t} {what}: {}", told(&b, open1(&b, t, &faces, tol), tol));
        }
    }
}
