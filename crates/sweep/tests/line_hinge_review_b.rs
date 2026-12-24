//! **A wall-arc join a few ε off tangent, by its sizes**: a leg `w` into
//! an arc of radius `r` turned `φ`, swept, and put through the Booleans in
//! both orders, splits and offsets. What builds stands at rest at its
//! closed form.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Arc2, Point2, Point3, Tol, Vec3};
use profile::{Profile, ProfileLoop, RawLoop, Segment, SketchPlane};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::{AtRestBody, Body, BooleanError, BooleanResult};

fn tol() -> Tol {
    Tol::witness()
}

/// A leg `w` up, an arc of radius `r` and length `len` turned `phi` off
/// it, and home: extruded `depth`.
fn leg_and_arc(w: f64, r: f64, len: f64, phi: f64, depth: f64) -> Result<AtRestBody<f64>, String> {
    let h = std::f64::consts::FRAC_PI_2 + phi;
    let sweep = len / r;
    let p1 = Point2::new(0.0, w);
    let c = Point2::new(p1.x - r * h.sin(), p1.y + r * h.cos());
    let a0 = (p1.y - c.y).atan2(p1.x - c.x);
    let q = Point2::new(c.x + r * (a0 + sweep).cos(), c.y + r * (a0 + sweep).sin());
    let back = (w + len) * 2.0;
    let p = Profile::new(
        SketchPlane::xy(),
        vec![ProfileLoop::new(vec![
            (Point2::new(0.0, 0.0), Segment::Line),
            (p1, Segment::Arc(Arc2 { centre: c, radius: r, sweep })),
            (q, Segment::Line),
            (Point2::new(-back, q.y), Segment::Line),
            (Point2::new(-back, 0.0), Segment::Line),
        ])],
    );
    let v = p.validate(tol()).map_err(|e| format!("profile {}", short(&e)))?;
    let along = Extrusion::Distance { depth, side: ExtrudeSide::Along };
    Ok(extrude(&v, along, tol())
        .map_err(|e| format!("extrude {}", short(&e)))?
        .body)
}

fn finish(body: Body<f64>) -> Result<AtRestBody<f64>, String> {
    topo::finish(topo::Built::of(body), tol()).map_err(|e| format!("finish {}", short(&e)))
}

fn short<E: std::fmt::Debug>(e: &E) -> String {
    let e = format!("{e:?}");
    e.chars().take(150).collect()
}

fn block(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> AtRestBody<f64> {
    finish(topo::test_support::brick::<f64>(x, y, z, tol())).unwrap()
}

fn read(r: Result<BooleanResult<f64>, BooleanError>) -> String {
    match r {
        Ok(b) => match b.body() {
            Some(b) => {
                let v = topo::test_support::pinned_volume("probe", &b.body, tol()).volume;
                let valid = topo::validate_geometric(&b.body, tol()).is_ok();
                format!("ok v={v:.9} valid={valid}")
            }
            None => "ok empty".into(),
        },
        Err(e) => format!("REFUSED {}", short(&e)),
    }
}

/// How far the union's refusal by order reaches in the leg, the radius
/// and the turn.
#[test]
fn probe_union_order_by_size() {
    let eps = tol().eps();
    for (w, r, len, depth) in [
        (0.05, 1.0, 0.05, 1.0),
        (0.5, 1.0, 0.5, 1.0),
        (0.5, 20.0, 10.0, 5.0),
        (1.0, 5.0, 3.0, 10.0),
        (2.0, 5.0, 3.0, 10.0),
        (10.0, 5.0, 3.0, 10.0),
        (5.0, 100.0, 50.0, 20.0),
        (50.0, 5.0, 5.0, 20.0),
    ] {
        // The leg's end moved by k·ε: the turn a rounded coordinate leaves.
        for k in [0.0, 0.25, 0.5, 0.95] {
            let phi = k * eps / w;
            let what = format!("w={w} r={r} len={len} depth={depth} end off {k}ε");
            let body = match leg_and_arc(w, r, len, phi, depth) {
                Ok(b) => b,
                Err(e) => {
                    println!("{what}: {e}");
                    continue;
                }
            };
            // A block standing on the far wall, apart from the joint.
            let back = (w + len) * 2.0;
            let far = block((-back - 1.0, -back), (0.0, w), (0.0, depth));
            // A block across the cap, over the joint.
            let over = block((-back / 2.0, 1.0), (w / 2.0, w + len / 4.0), (depth / 2.0, depth * 1.5));
            for (name, b) in [("far", &far), ("over", &over)] {
                println!("{what}: P∪{name} {}", read(topo::union(&body, b, tol())));
                println!("{what}: {name}∪P {}", read(topo::union(b, &body, tol())));
            }
            println!("{what}: P∖over {}", read(topo::subtract(&body, &over, tol())));
            println!("{what}: P∩over {}", read(topo::intersect(&body, &over, tol())));
            println!("{what}: over∖P {}", read(topo::subtract(&over, &body, tol())));
        }
    }
}

/// Splits of the profile by planes across, along and beside the joint.
#[test]
fn probe_splits() {
    let eps = tol().eps();
    for (w, r, len, depth) in [(0.05, 1.0, 0.05, 1.0), (1.0, 5.0, 3.0, 10.0)] {
        for k in [0.0, 0.25, 0.5, 0.95] {
            let Ok(body) = leg_and_arc(w, r, len, k * eps / w, depth) else {
                println!("w={w} {k}: no body");
                continue;
            };
            let whole = topo::test_support::pinned_volume("whole", &body, tol()).volume;
            for (name, at, n) in [
                ("across", Point3::new(0.0, 0.0, depth / 3.0), Vec3::new(0.0, 0.0, 1.0)),
                ("tilted", Point3::new(0.0, w, depth / 3.0), Vec3::new(0.0, 1.0, 1.0)),
                ("through the joint", Point3::new(0.0, w, 0.0), Vec3::new(0.0, 1.0, 0.0)),
                ("beside", Point3::new(0.0, w * (1.0 - 1e-3), 0.0), Vec3::new(0.0, 1.0, 0.0)),
                ("near", Point3::new(0.0, w * (1.0 - 1e-5), 0.0), Vec3::new(0.0, 1.0, 0.0)),
                ("skew", Point3::new(0.0, w, 0.0), Vec3::new(0.3, 1.0, 0.0)),
            ] {
                let plane = topo::test_support::split_plane(at, n, tol());
                let what = format!("w={w} r={r} {k}ε {name}");
                match topo::split(&body, &plane, tol()) {
                    Ok(cut) => {
                        let mut sum = 0.0;
                        for part in [cut.above, cut.below] {
                            if let topo::SplitPart::Body(half) = part {
                                topo::validate_geometric(&half, tol())
                                    .unwrap_or_else(|e| panic!("{what}: {e:?}"));
                                sum +=
                                    topo::test_support::pinned_volume(&what, &half, tol()).volume;
                            }
                        }
                        println!("{what}: ok, off by {:e}", sum - whole);
                    }
                    Err(e) => println!("{what}: REFUSED {}", short(&e)),
                }
            }
        }
    }
}

/// The leg's wall and the arc's moved out together by `d`, the others held.
#[test]
fn probe_offset_of_the_joint() {
    let eps = tol().eps();
    let band = geom_core::Band::linear(tol()).unwrap();
    for (w, r, len, depth) in [(0.05, 1.0, 0.05, 1.0), (1.0, 5.0, 3.0, 10.0)] {
        for k in [0.0, 0.25, 0.5, 0.95] {
            let Ok(body) = leg_and_arc(w, r, len, k * eps / w, depth) else {
                println!("w={w} {k}: no body");
                continue;
            };
            for d in [0.5 * w, 3.0 * w, 10.0 * w, -0.5 * w, -3.0 * w] {
                for all in [false, true] {
                    let mut moved: Body<f64> = (*body).clone();
                    let joint = moved
                        .edges()
                        .map(|(e, _)| e)
                        .find(|&e| {
                            let (a, b) = moved.edge_vertices(e).unwrap();
                            [a, b].iter().all(|&v| {
                                let p = *moved.get_point(moved.get_vertex(v).unwrap().point).unwrap();
                                p.x.abs() < 1e-9 && (p.y - w).abs() < 1e-9
                            })
                        })
                        .unwrap();
                    let pair = topo::edge_faces(&moved, joint);
                    let moves: Vec<_> = moved
                        .faces()
                        .map(|(f, _)| topo::ChartMove {
                            faces: vec![f],
                            distance: if all || pair.contains(&f) { d } else { 0.0 },
                        })
                        .collect();
                    let what = format!("w={w} r={r} {k}ε d={d} all={all}");
                    match topo::offset_charts_together(&mut moved, &moves, band, tol()) {
                        Ok(_) => println!(
                            "{what}: ok, at rest {:?}",
                            topo::validate_geometric(&moved, tol()).map_err(|e| short(&e)).err()
                        ),
                        Err(e) => println!("{what}: REFUSED {}", short(&e)),
                    }
                }
            }
        }
    }
}
