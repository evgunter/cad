//! Reviewer probe (PR 10256, r2): selections, thicknesses and poses the
//! unit's own rows do not try. Prints a table; asserts nothing.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout)]

use geom_core::{Affine3, Mat3, Point3, Tol, Vec3};
use sweep::blend::fillet_edges;
use sweep::test_support::{block, finished};
use topo::{Body, EdgeKey, FaceKey};

const BLOCK: [f64; 3] = [0.06, 0.04, 0.03];

type Pick = fn([Point3<f64>; 2]) -> bool;

fn z0(p: [Point3<f64>; 2]) -> bool {
    p.iter().all(|q| q.z.abs() < 1e-9)
}
fn ztop(p: [Point3<f64>; 2]) -> bool {
    p.iter().all(|q| (q.z - BLOCK[2]).abs() < 1e-9)
}
fn vert(p: [Point3<f64>; 2]) -> bool {
    (p[0].z - p[1].z).abs() > 1e-9
}
fn x_is(p: [Point3<f64>; 2], x: f64) -> bool {
    p.iter().all(|q| (q.x - x).abs() < 1e-9)
}
fn y_is(p: [Point3<f64>; 2], y: f64) -> bool {
    p.iter().all(|q| (q.y - y).abs() < 1e-9)
}

fn pick_edges(body: &Body<f64>, pick: Pick) -> Vec<EdgeKey> {
    let at = |v| body.vertex_points().find(|(k, _)| *k == v).unwrap().1;
    body.edges()
        .map(|(k, _)| k)
        .filter(|&e| {
            let (a, b) = body.edge_vertices(e).unwrap();
            pick([at(a), at(b)])
        })
        .collect()
}

/// `dims` rounded by each `(pick, r)` in turn; `Err` names the refusal.
fn rounded(dims: [f64; 3], steps: &[(Pick, f64)], tol: Tol) -> Result<Body<f64>, String> {
    let mut body: Body<f64> = block::<f64>(dims[0], dims[1], dims[2], tol);
    for (pick, r) in steps {
        let fin = finished("step", body, tol);
        let edges = pick_edges(&fin, *pick);
        if edges.is_empty() {
            return Err("no edge picked".into());
        }
        body = topo::Body::clone(&fillet_edges(&fin, &edges, *r, tol).map_err(|e| format!("fillet: {e}"))?.body);
    }
    Ok(body)
}

fn top(body: &Body<f64>) -> Option<FaceKey> {
    body.faces().map(|(k, _)| k).find(|&f| {
        matches!(body.face_surface(f), Ok(geom::Surface::Plane { frame, .. })
            if (frame.origin().z - BLOCK[2]).abs() < 1e-9 && frame.axis().z.abs() > 0.5)
    })
}

fn volume(what: &str, body: Body<f64>, tol: Tol) -> Result<(f64, f64), String> {
    let fin = finished(what, body, tol);
    let p = topo::mass_properties(&fin, tol, topo::test_support::pinned_resolution(tol))
        .map_err(|e| format!("mass: {e:?}"))?
        .enclosure;
    Ok((p.volume, p.volume_pad))
}

fn generic_pose() -> Affine3<f64> {
    // Rodrigues: 0.7 rad about (1, 2, 3)/sqrt(14), then far from the origin.
    let n = 14f64.sqrt();
    let (x, y, z) = (1.0 / n, 2.0 / n, 3.0 / n);
    let (s, c) = 0.7f64.sin_cos();
    let k = 1.0 - c;
    let cols = [
        Vec3::new(c + x * x * k, y * x * k + z * s, z * x * k - y * s),
        Vec3::new(x * y * k - z * s, c + y * y * k, z * y * k + x * s),
        Vec3::new(x * z * k + y * s, y * z * k - x * s, c + z * z * k),
    ];
    Affine3::from_parts(Mat3::from_cols(cols[0], cols[1], cols[2]), Vec3::new(300.0, -400.0, 200.0))
}

/// One row: the body shelled at `t`, closed and open, against the
/// differential cavity (the smaller block rounded at `r - t`).
fn row(name: &str, steps: &[(Pick, f64)], t: f64, posed: bool) {
    let tol = Tol::witness();
    let body = match rounded(BLOCK, steps, tol) {
        Ok(b) => b,
        Err(e) => {
            println!("ROW {name} t={t}: ROUNDING REFUSED: {e}");
            return;
        }
    };
    let open_face = top(&body);
    let (v_outer, _) = volume("outer", body.clone(), tol).unwrap();
    let body = if posed {
        topo::transform_rigid(&body, &geom_core::test_support::rigid(&generic_pose(), tol)).unwrap()
    } else {
        body
    };
    let body = finished("the rounded block", body, tol);
    let [w, d, h] = BLOCK;
    for (how, open, up) in [("closed", false, 2.0 * t), ("open", true, t)] {
        let faces: Vec<FaceKey> = if open { open_face.into_iter().collect() } else { Vec::new() };
        if open && faces.is_empty() {
            println!("ROW {name} t={t} posed={posed} {how}: no flat top");
            continue;
        }
        let cav_dims = [w - 2.0 * t, d - 2.0 * t, h - up];
        // The cavity: rounds at r - t where that is positive, else sharp.
        let cav_steps: Vec<(Pick, f64)> =
            steps.iter().filter(|(_, r)| r - t > 1e-7).map(|(p, r)| (*p, r - t)).collect();
        // The picks read BLOCK's own coordinates, so the cavity is built
        // at BLOCK's size class by a scaled copy: build it by closed form
        // instead where the picks cannot be reused.
        let want = cavity_volume(cav_dims, &cav_steps, tol).map(|vc| v_outer - vc);
        match topo::shell_open(&body, t, &faces, tol) {
            Err(e) => println!("ROW {name} t={t} posed={posed} {how}: REFUSED: {e}"),
            Ok(s) => {
                let valid = topo::validate_geometric(&s.body, tol);
                let got = topo::mass_properties(&s.body, tol, topo::test_support::pinned_resolution(tol))
                    .map(|m| (m.enclosure.volume, m.enclosure.volume_pad));
                println!(
                    "ROW {name} t={t} posed={posed} {how}: BUILT valid={} got={got:?} want={want:?} diff={:?}",
                    valid.is_ok(),
                    match (&got, &want) {
                        (Ok(g), Ok(w)) => Some(g.0 - w),
                        _ => None,
                    }
                );
                if let Err(e) = valid {
                    println!("    invalid: {e:?}");
                }
            }
        }
    }
}

/// The cavity's volume: a block of `dims` whose picks are read at
/// BLOCK's coordinates, so the block is built at BLOCK's size and the
/// picks rescaled.
fn cavity_volume(dims: [f64; 3], steps: &[(Pick, f64)], tol: Tol) -> Result<f64, String> {
    let mut body: Body<f64> = block::<f64>(dims[0], dims[1], dims[2], tol);
    let scale = move |p: Point3<f64>| {
        let s = |c: f64, from: f64, to: f64| if (c - from).abs() < 1e-9 { to } else { c };
        Point3::new(s(p.x, dims[0], BLOCK[0]), s(p.y, dims[1], BLOCK[1]), s(p.z, dims[2], BLOCK[2]))
    };
    for (pick, r) in steps {
        let fin = finished("cavity step", body, tol);
        let at = |v| fin.vertex_points().find(|(k, _)| *k == v).unwrap().1;
        let edges: Vec<EdgeKey> = fin
            .edges()
            .map(|(k, _)| k)
            .filter(|&e| {
                let (a, b) = fin.edge_vertices(e).unwrap();
                pick([scale(at(a)), scale(at(b))])
            })
            .collect();
        body = topo::Body::clone(&fillet_edges(&fin, &edges, *r, tol).map_err(|e| format!("cavity fillet: {e}"))?.body);
    }
    volume("cavity", body, tol).map(|v| v.0)
}

const R: f64 = 0.004;
const W: f64 = 0.06;
const D: f64 = 0.04;

fn selections() -> Vec<(&'static str, Vec<(Pick, f64)>)> {
    vec![
        ("opposite-bottom(front,back)", vec![((|p| z0(p) && (y_is(p, 0.0) || y_is(p, D))) as Pick, R)]),
        ("three-bottom", vec![((|p| z0(p) && !x_is(p, W)) as Pick, R)]),
        ("one-vertical", vec![((|p| vert(p) && x_is(p, 0.0) && y_is(p, 0.0)) as Pick, R)]),
        ("two-vertical-adjacent", vec![((|p| vert(p) && y_is(p, 0.0)) as Pick, R)]),
        ("two-vertical-diagonal", vec![((|p| vert(p) && ((x_is(p, 0.0) && y_is(p, 0.0)) || (x_is(p, W) && y_is(p, D)))) as Pick, R)]),
        ("three-vertical", vec![((|p| vert(p) && !(x_is(p, W) && y_is(p, D))) as Pick, R)]),
        ("four-vertical", vec![(vert as Pick, R)]),
        ("vertical+one-bottom-meeting", vec![((|p| (vert(p) && x_is(p, 0.0) && y_is(p, 0.0)) || (z0(p) && y_is(p, 0.0))) as Pick, R)]),
        ("vertical+one-bottom-apart", vec![((|p| (vert(p) && x_is(p, 0.0) && y_is(p, 0.0)) || (z0(p) && y_is(p, D))) as Pick, R)]),
        ("ball-corner(3 at origin)", vec![((|p| (vert(p) && x_is(p, 0.0) && y_is(p, 0.0)) || (z0(p) && (y_is(p, 0.0) || x_is(p, 0.0)))) as Pick, R)]),
        ("one-top", vec![((|p| ztop(p) && y_is(p, 0.0)) as Pick, R)]),
        ("all-top", vec![(ztop as Pick, R)]),
        ("all-twelve", vec![((|_| true) as Pick, R)]),
        ("unequal-bottom(front 4, left 3)", vec![((|p| z0(p) && y_is(p, 0.0)) as Pick, 0.004), ((|p| z0(p) && x_is(p, 0.0)) as Pick, 0.003)]),
        ("unequal-bottom(front 3, left 4)", vec![((|p| z0(p) && y_is(p, 0.0)) as Pick, 0.003), ((|p| z0(p) && x_is(p, 0.0)) as Pick, 0.004)]),
        ("unequal vertical 4 + bottom 3", vec![((|p| vert(p) && x_is(p, 0.0) && y_is(p, 0.0)) as Pick, 0.004), ((|p| z0(p) && y_is(p, 0.0)) as Pick, 0.003)]),
    ]
}

fn wanted(name: &str) -> bool {
    std::env::var("PROBE_ONLY").map_or(true, |f| f.split(',').any(|f| name.contains(f)))
}

#[test]
fn selections_at_half_the_round() {
    for (name, steps) in selections() {
        if wanted(name) {
            row(name, &steps, 0.002, false);
        }
    }
}

#[test]
fn thicknesses_about_the_round() {
    for (name, steps) in selections() {
        if !wanted(name) {
            continue;
        }
        for t in [0.0005, 0.0039, 0.003_999_999, 0.004, 0.004_000_001, 0.0041, 0.006] {
            row(name, &steps, t, false);
        }
    }
}

#[test]
fn posed_far_and_turned() {
    for (name, steps) in selections() {
        if wanted(name) {
            row(name, &steps, 0.002, true);
        }
    }
}

/// The unit's own five selections and a few more at `Interval`, the
/// edges and the top picked by the keys the `f64` build of the same
/// construction mints.
#[test]
fn at_interval() {
    use crate::common::interval::iv;
    use geom_core::Interval;
    let tol = Tol::witness();
    let t = 0.002;
    let more: Vec<(&'static str, Vec<(Pick, f64)>)> = vec![
        ("two-bottom-that-meet", vec![((|p| z0(p) && (y_is(p, 0.0) || x_is(p, 0.0))) as Pick, R)]),
        ("one-bottom", vec![((|p| z0(p) && y_is(p, 0.0)) as Pick, R)]),
        ("all-bottom", vec![(z0 as Pick, R)]),
        ("vertical-and-bottom", vec![((|p| vert(p) || z0(p)) as Pick, R)]),
    ];
    for (name, steps) in more.into_iter().chain(selections()) {
        if !wanted(name) || steps.len() != 1 {
            continue;
        }
        let (pick, r) = steps[0];
        let sharp64 = finished("f64 block", block::<f64>(BLOCK[0], BLOCK[1], BLOCK[2], tol), tol);
        let edges = pick_edges(&sharp64, pick);
        let round64 = topo::Body::clone(&fillet_edges(&sharp64, &edges, r, tol).unwrap().body);
        let top64 = top(&round64);
        let (v_outer, _) = volume("outer", round64.clone(), tol).unwrap();
        let sharp = finished("iv block", block::<Interval>(BLOCK[0], BLOCK[1], BLOCK[2], tol), tol);
        let round = match fillet_edges(&sharp, &edges, iv(r), tol) {
            Ok(b) => topo::Body::clone(&b.body),
            Err(e) => {
                println!("IV {name}: FILLET REFUSED at Interval: {e}");
                continue;
            }
        };
        println!(
            "IV {name}: faces f64={} iv={}",
            round64.faces().count(),
            round.faces().count()
        );
        let body = finished("iv rounded", round, tol);
        let [w, d, h] = BLOCK;
        for (how, open, up) in [("closed", false, 2.0 * t), ("open", true, t)] {
            let faces: Vec<FaceKey> = if open { top64.into_iter().collect() } else { Vec::new() };
            let want = cavity_volume([w - 2.0 * t, d - 2.0 * t, h - up], &[(pick, r - t)], tol).map(|vc| v_outer - vc);
            match topo::shell_open(&body, iv(t), &faces, tol) {
                Err(e) => println!("IV {name} {how}: REFUSED: {e}"),
                Ok(s) => {
                    let got = topo::mass_properties(&s.body, tol, topo::test_support::pinned_resolution(tol))
                        .map(|m| (m.enclosure.volume, m.enclosure.volume_pad));
                    println!(
                        "IV {name} {how}: BUILT valid={:?} got={got:?} want={want:?}",
                        topo::validate_geometric(&s.body, tol).is_ok()
                    );
                }
            }
        }
    }
}

/// What `foot_within(..).gap()` reads for a line's span when the point's
/// nearest point of the whole line lies beyond the span's end.
#[test]
fn a_lines_gap_over_a_span() {
    use geom::{Curve3, Line};
    let band = geom_core::Band::linear(Tol::witness()).unwrap();
    let line = Curve3::Line(Line::chord(Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0)).0);
    let q = Point3::new(5.0, 0.1, 0.0);
    let seed = line.param_near(q, 0.0).unwrap();
    let gap = line.foot_within(q, (0.0, 1.0), seed, band).gap();
    println!("LINE gap over (0,1) of a point at x=5, 0.1 off: {gap} (the span's own distance is {})", (16.0f64 + 0.01).sqrt());
}

/// An L bar with a fillet in its inside corner (a concave round, the one
/// axis the solid has), shelled closed and open at its top cap.
#[test]
fn a_concave_round_alone() {
    use geom_core::Point2;
    use sweep::test_support::prism;
    let tol = Tol::witness();
    let h = 2.0;
    for (r, t) in [(0.5, 0.1), (0.5, 0.45), (0.5, 0.6), (0.05, 0.2)] {
        let b = -(core::f64::consts::PI / 8.0).tan();
        let section = vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(3.0, 0.0), 0.0),
            (Point2::new(3.0, 1.0), 0.0),
            (Point2::new(1.0 + r, 1.0), b),
            (Point2::new(1.0, 1.0 + r), 0.0),
            (Point2::new(1.0, 3.0), 0.0),
            (Point2::new(0.0, 3.0), 0.0),
        ];
        let body = finished("the L", prism(section, h, tol), tol);
        let k = 1.0 - core::f64::consts::PI / 4.0;
        let outer = (5.0 + r * r * k) * h;
        let cav_area = (3.0 - 2.0 * t) * (1.0 - 2.0 * t) + (1.0 - 2.0 * t) * 2.0 + (r + t) * (r + t) * k;
        let top_face = body.faces().map(|(f, _)| f).find(|&f| {
            matches!(body.face_surface(f), Ok(geom::Surface::Plane { frame, .. })
                if (frame.origin().z - h).abs() < 1e-9 && frame.axis().z.abs() > 0.5)
        });
        for (how, open, up) in [("closed", false, 2.0 * t), ("open", true, t)] {
            let faces: Vec<FaceKey> = if open { top_face.into_iter().collect() } else { Vec::new() };
            let want = outer - cav_area * (h - up);
            match topo::shell_open(&body, t, &faces, tol) {
                Err(e) => println!("CONCAVE r={r} t={t} {how}: REFUSED: {e}"),
                Ok(s) => {
                    let got = topo::mass_properties(&s.body, tol, topo::test_support::pinned_resolution(tol))
                        .map(|m| (m.enclosure.volume, m.enclosure.volume_pad));
                    println!(
                        "CONCAVE r={r} t={t} {how}: BUILT valid={} got={got:?} want={want} diff={:?}",
                        topo::validate_geometric(&s.body, tol).is_ok(),
                        got.as_ref().ok().map(|g| g.0 - want)
                    );
                }
            }
        }
    }
}

/// The block with one bottom edge round (axial about the round): one
/// face moved alone, by either sign, at the axial door.
#[test]
fn one_face_moved_alone() {
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let steps: Vec<(Pick, f64)> = vec![((|p| z0(p) && y_is(p, 0.0)) as Pick, R)];
    let body = rounded(BLOCK, &steps, tol).unwrap();
    let (v0, _) = volume("outer", body.clone(), tol).unwrap();
    println!("ALONE axial={:?} v0={v0}", topo::is_axial(&body, band).map_err(|e| e.to_string()));
    let kinds: Vec<(&str, FaceKey)> = body
        .faces()
        .map(|(f, _)| f)
        .filter_map(|f| match body.face_surface(f) {
            Ok(geom::Surface::Plane { frame, .. }) if frame.axis().y.abs() > 0.5 && frame.origin().y.abs() < 1e-9 => Some(("front wall", f)),
            Ok(geom::Surface::Plane { frame, .. }) if frame.axis().z.abs() > 0.5 && frame.origin().z.abs() < 1e-9 => Some(("floor", f)),
            Ok(geom::Surface::Plane { .. }) => None,
            Ok(_) => Some(("round", f)),
            Err(_) => None,
        })
        .collect();
    for (name, face) in kinds {
        for d in [0.001, -0.001, 1e-7, -1e-7, 2e-9, -2e-9] {
            let mut out = body.clone();
            let moves: Vec<topo::ChartMove<f64>> = body
                .faces()
                .map(|(f, _)| topo::ChartMove { faces: vec![f], distance: if f == face { d } else { 0.0 } })
                .collect();
            match topo::offset_charts_together(&mut out, &moves, band, tol) {
                Err(e) => println!("ALONE {name} d={d}: REFUSED: {e}"),
                Ok(_) => {
                    let valid = topo::validate_geometric(&out, tol);
                    let tangents = out
                        .edges()
                        .filter(|(_, e)| format!("{e:?}").contains("TangentIntersection"))
                        .count();
                    let moved = out.clone();
                    let v = std::panic::catch_unwind(move || volume("moved", moved, tol))
                        .ok()
                        .and_then(Result::ok)
                        .map(|m| m.0 - v0);
                    println!("ALONE {name} d={d}: BUILT valid={:?} dV={v:?} tangent-edges={tangents}", valid.is_ok());
                    if let Err(e) = valid {
                        println!("    {}", format!("{e:?}").chars().take(400).collect::<String>());
                    }
                }
            }
        }
    }
}

/// The block with two bottom edges that meet rounded, at the general
/// door: the floor, the two rounds and the walls they touch moved, by
/// one distance and by distances that part them.
#[test]
fn the_floor_corner_moved_by_parts() {
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let steps: Vec<(Pick, f64)> = vec![((|p| z0(p) && (y_is(p, 0.0) || x_is(p, 0.0))) as Pick, R)];
    let body = rounded(BLOCK, &steps, tol).unwrap();
    let (v0, _) = volume("outer", body.clone(), tol).unwrap();
    let name = |f: FaceKey| -> &'static str {
        match body.face_surface(f) {
            Ok(geom::Surface::Plane { frame, .. }) => {
                let (n, o) = (frame.axis(), frame.origin());
                if n.z.abs() > 0.5 && o.z.abs() < 1e-9 {
                    "floor"
                } else if n.y.abs() > 0.5 && o.y.abs() < 1e-9 {
                    "front"
                } else if n.x.abs() > 0.5 && o.x.abs() < 1e-9 {
                    "left"
                } else {
                    "far"
                }
            }
            Ok(geom::Surface::Cylinder { frame, .. }) => {
                if frame.axis().x.abs() > 0.5 { "roundA" } else { "roundB" }
            }
            _ => "other",
        }
    };
    let d = 0.001;
    let cases: Vec<(&str, Vec<(&str, f64)>)> = vec![
        ("all five in", vec![("floor", -d), ("front", -d), ("left", -d), ("roundA", -d), ("roundB", -d)]),
        ("all five out", vec![("floor", d), ("front", d), ("left", d), ("roundA", d), ("roundB", d)]),
        ("B half", vec![("floor", -d), ("front", -d), ("left", -d), ("roundA", -d), ("roundB", -d / 2.0)]),
        ("B and left half", vec![("floor", -d), ("front", -d), ("left", -d / 2.0), ("roundA", -d), ("roundB", -d / 2.0)]),
        ("floor half", vec![("floor", -d / 2.0), ("front", -d), ("left", -d), ("roundA", -d), ("roundB", -d)]),
        ("floor alone", vec![("floor", -d)]),
        ("floor alone out", vec![("floor", d)]),
        ("B off by 3e-8", vec![("floor", -d), ("front", -d), ("left", -d), ("roundA", -d), ("roundB", -d + 3e-8)]),
        ("B and left off by 3e-8", vec![("floor", -d), ("front", -d), ("left", -d + 3e-8), ("roundA", -d), ("roundB", -d + 3e-8)]),
        ("floor off by 3e-8", vec![("floor", -d + 3e-8), ("front", -d), ("left", -d), ("roundA", -d), ("roundB", -d)]),
        ("floor off by 5e-10", vec![("floor", -d + 5e-10), ("front", -d), ("left", -d), ("roundA", -d), ("roundB", -d)]),
    ];
    for (case, by) in cases {
        let mut out = body.clone();
        let moves: Vec<topo::ChartMove<f64>> = body
            .faces()
            .map(|(f, _)| topo::ChartMove {
                faces: vec![f],
                distance: by.iter().find(|(n, _)| *n == name(f)).map_or(0.0, |(_, d)| *d),
            })
            .collect();
        match topo::offset_surfaces_together(&mut out, &moves, band, tol) {
            Err(e) => println!("PARTS {case}: REFUSED: {e}"),
            Ok(_) => {
                let valid = topo::validate_geometric(&out, tol);
                let moved = out.clone();
                let v = std::panic::catch_unwind(move || volume("moved", moved, tol))
                    .ok()
                    .and_then(Result::ok)
                    .map(|m| m.0 - v0);
                println!("PARTS {case}: BUILT valid={} dV={v:?}", valid.is_ok());
                if let Err(e) = valid {
                    println!("    {}", format!("{e:?}").chars().take(300).collect::<String>());
                }
            }
        }
    }
    // What the two uniform moves should change the volume by.
    for s in [-d, d] {
        let dims = [BLOCK[0] + s, BLOCK[1] + s, BLOCK[2] + s];
        let v = cavity_volume(dims, &[(steps[0].0, R + s)], tol);
        println!("PARTS want for {s}: dV={:?}", v.map(|v| v - v0));
    }
}
