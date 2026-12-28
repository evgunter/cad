//! Moves of a flat cut across a joint of two rods, over a family of joints:
//! each moved body against an independent volume, and what each held arc of
//! the joint's loop stores.
//!
//! `cargo run -p sweep --example rod_joint_flat_probe -- [--rows]`
//! (`CAD_TOLERANCE_EPS` picks the row).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use std::collections::BTreeMap;
use std::sync::Mutex;
use sweep::test_support::{brick, finished, prism_at};
use topo::{AtRestBody, FaceKey, ReplaceFaceError};

/// One joint: the second rod's radius, its axis' tilt off square and its
/// height over the first's axis, and the flat's height.
#[derive(Clone, Copy, Debug)]
struct Joint {
    r: f64,
    tilt: f64,
    lift: f64,
    flat: f64,
}

const LONG: f64 = 4.0;

fn rod(r: f64, tol: Tol) -> AtRestBody<f64> {
    let ends = vec![(Point2::new(-r, 0.0), 1.0), (Point2::new(r, 0.0), 1.0)];
    finished("a rod", prism_at(ends, -LONG, 2.0 * LONG, tol), tol)
}

fn boolean(
    got: Result<topo::BooleanResult<f64>, topo::BooleanError>,
    tol: Tol,
) -> Option<AtRestBody<f64>> {
    let got = got.ok()?;
    Some(finished("a joint", (*got.body()?.body).clone(), tol))
}

fn whole(j: Joint, tol: Tol) -> Option<AtRestBody<f64>> {
    let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), PI / 2.0 - j.tilt);
    let up = Affine3::translation(Vec3::new(0.0, j.lift, 0.0));
    let mut second = rod(j.r, tol);
    for by in [turn, up] {
        let by = geom_core::test_support::rigid(&by, tol);
        second = finished("placed", topo::transform_rigid(&second, &by).ok()?, tol);
    }
    boolean(topo::union(&rod(1.0, tol), &second, tol), tol)
}

fn cut(whole: &AtRestBody<f64>, y: f64, tol: Tol) -> Option<AtRestBody<f64>> {
    let past = brick::<f64>((-9.0, 9.0), (y, 9.0), (-9.0, 9.0), tol);
    boolean(
        topo::subtract(whole, &finished("past", past, tol), tol),
        tol,
    )
}

/// The volume of the joint under `y = top`, by its sections at each height.
fn volume(j: Joint, top: f64) -> f64 {
    let half = |r: f64, y: f64| (r * r - y * y).max(0.0).sqrt();
    let area = |y: f64| {
        let (a, b) = (half(1.0, y), half(j.r, y - j.lift));
        2.0 * a * 2.0 * LONG + 2.0 * b * 2.0 * LONG - 4.0 * a * b / j.tilt.cos()
    };
    let mut stops = vec![-1.0, 1.0, j.lift - j.r, j.lift + j.r];
    stops.retain(|&s| s < top);
    stops.push(top);
    stops.sort_by(f64::total_cmp);
    let n = 2000;
    stops
        .windows(2)
        .map(|w| {
            let (mid, reach) = (0.5 * (w[0] + w[1]), 0.5 * (w[1] - w[0]));
            (0..n)
                .map(|k| {
                    let (s, c) = ((f64::from(k) + 0.5) * PI / f64::from(n)).sin_cos();
                    area(mid + reach * c) * reach * s * PI / f64::from(n)
                })
                .sum::<f64>()
        })
        .sum()
}

fn flat(body: &AtRestBody<f64>, y: f64) -> Vec<FaceKey> {
    body.faces()
        .map(|(f, _)| f)
        .filter(|&f| {
            matches!(body.face_surface(f), Ok(geom::Surface::Plane { frame, .. })
                if (frame.origin().y - y).abs() < 1e-7 && frame.axis().y.abs() > 0.99)
        })
        .collect()
}

fn push(
    body: &AtRestBody<f64>,
    y: f64,
    d: f64,
    tol: Tol,
) -> Result<AtRestBody<f64>, ReplaceFaceError<f64>> {
    let mut b = (**body).clone();
    topo::replace_faces_offset(
        &mut b,
        &flat(body, y),
        d,
        tol,
        geom_core::WorkAllowance::ONE,
    )?;
    Ok(finished("moved", b, tol))
}

/// Each arc between two round walls: its span, and whether it is a loop's.
fn arcs(body: &AtRestBody<f64>) -> Vec<((f64, f64), bool)> {
    let mut out: Vec<_> = body
        .edge_views()
        .filter_map(|view| {
            let c = view.certified()?;
            match c.stored_carrier().curve() {
                geom::Curve3::Periodic(_) => Some((c.params(), true)),
                geom::Curve3::Nurbs(_) => Some((c.params(), false)),
                _ => None,
            }
        })
        .collect();
    out.sort_by(|a, b| a.0.0.total_cmp(&b.0.0).then(a.0.1.total_cmp(&b.0.1)));
    out
}

/// What a move answered: the first words of its refusal, or how its body
/// stands against the volume and what its arcs store.
fn said(
    got: &Result<AtRestBody<f64>, ReplaceFaceError<f64>>,
    want: f64,
    tol: Tol,
) -> (String, f64) {
    match got {
        Err(e) => {
            let s = format!("{e:?}");
            (s.split(['{', '(']).next().unwrap().trim().into(), 0.0)
        }
        Ok(b) => {
            let m = topo::mass_properties(b, tol, topo::test_support::pinned_resolution(tol))
                .expect("measures")
                .enclosure;
            let off = (m.volume - want).abs();
            let slack = m.volume_pad + m.surface_area * tol.eps() + 1e-9;
            let loops = arcs(b).iter().all(|a| a.1);
            let right = if off <= slack {
                "right"
            } else {
                "WRONG VOLUME"
            };
            (
                format!("Ok, {right}, {}", if loops { "loops" } else { "nets" }),
                off,
            )
        }
    }
}

fn main() {
    let tol = Tol::witness();
    let rows = std::env::args().any(|a| a == "--rows");
    let mut joints = Vec::new();
    for r in [0.3, 0.5, 0.8] {
        for tilt in [0.0, 0.3, 0.7] {
            for lift in [0.0, 0.15, 0.45] {
                for share in [-0.6, 0.0, 0.2, 0.7] {
                    let flat = lift + share * r;
                    if flat.abs() < 0.95 {
                        joints.push(Joint {
                            r,
                            tilt,
                            lift,
                            flat,
                        });
                    }
                }
            }
        }
    }
    let next = Mutex::new(joints.clone().into_iter());
    let counts: Mutex<BTreeMap<(&str, String), (usize, f64)>> = Mutex::default();
    let note = |what: &'static str, j: Joint, d: f64, (s, off): (String, f64)| {
        if rows {
            println!("{what} {j:?} d {d}: {s} {off:e}");
        }
        let mut c = counts.lock().unwrap();
        let e = c.entry((what, s)).or_default();
        e.0 += 1;
        e.1 = e.1.max(off);
    };
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                loop {
                    let Some(j) = next.lock().unwrap().next() else {
                        break;
                    };
                    let Some(body) = whole(j, tol).and_then(|w| cut(&w, j.flat, tol)) else {
                        note("joint", j, 0.0, ("not built".into(), 0.0));
                        continue;
                    };
                    let direct = said(&Ok(body.clone()), volume(j, j.flat), tol);
                    note("joint", j, 0.0, direct);
                    // Heights at which the flat still crosses both rods alike.
                    let holds = |y: f64| {
                        let clear = |s: f64| (y - s).abs() > 1e-3;
                        [-1.0, 1.0, j.lift - j.r, j.lift + j.r]
                            .into_iter()
                            .all(clear)
                            && y.abs() < 1.0
                            && (y - j.lift).abs() < j.r
                    };
                    for d in [0.01, 0.05, 0.15, 0.3, 0.6, -0.01, -0.05, -0.15, -0.3, -0.6] {
                        let y = j.flat + d;
                        let got = push(&body, j.flat, d, tol);
                        let what = match (holds(y), d > 0.0) {
                            (true, true) => "out",
                            (true, false) => "in",
                            (false, true) => "out past the joint",
                            (false, false) => "in past the joint",
                        };
                        note(what, j, d, said(&got, volume(j, y), tol));
                        let Ok(there) = got else { continue };
                        // Back again and as far past the first place.
                        let on = j.flat - 0.5 * d;
                        if !holds(y) || !holds(on) {
                            continue;
                        }
                        let what = if d > 0.0 {
                            "out, then in"
                        } else {
                            "in, then out"
                        };
                        let twice = push(&there, y, on - y, tol);
                        note(what, j, d, said(&twice, volume(j, on), tol));
                        if let (Ok(a), Ok(b)) = (&twice, &push(&body, j.flat, on - j.flat, tol)) {
                            let (a, b) = (arcs(a), arcs(b));
                            let off = a.iter().zip(&b).fold(0.0_f64, |m, (p, q)| {
                                m.max((p.0.0 - q.0.0).abs()).max((p.0.1 - q.0.1).abs())
                            });
                            let same = a.len() == b.len() && off < 1e-6 + 100.0 * tol.eps();
                            let s = if same {
                                "one push's spans"
                            } else {
                                "OTHER SPANS"
                            };
                            note("twice against once", j, d, (s.into(), off));
                        }
                    }
                }
            });
        }
    });
    println!("eps {:e}, {} joints", tol.eps(), joints.len());
    for ((what, s), (n, off)) in counts.lock().unwrap().iter() {
        println!("{what:22} {n:5}  {s}  (most off {off:.1e})");
    }
}
