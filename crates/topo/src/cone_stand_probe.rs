//! Probe: a cone's parallel leg against an ellipse and a spline off its cone.
use super::*;
use crate::region::{Path, RegionEdge, fixture_spline_of_conic, read_path};
use core::f64::consts::{PI, TAU};
use geom::Curve3;
use geom_core::Point2;

fn cone(a: f64, up: f64) -> geom::Surface<f64> {
    geom::Surface::Cone {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, up),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        half_angle: geom::HalfAngle::fixture(a),
    }
}
/// The slant at the azimuth `u` of the plane section `n·p = d`, `n` tipped `tip`.
fn slant(a: f64, tip: f64, d: f64, u: f64) -> f64 {
    d / (tip.cos() * a.cos() - tip.sin() * a.sin() * u.cos())
}
fn point(a: f64, s: f64, u: f64) -> Point3<f64> {
    Point3::new(s * a.sin() * u.cos(), s * a.sin() * u.sin(), s * a.cos())
}
fn ellipse(a: f64, tip: f64, d: f64) -> Curve3<f64> {
    let (p, q) = (
        point(a, slant(a, tip, d, 0.0), 0.0),
        point(a, slant(a, tip, d, PI), PI),
    );
    let c = p.mid(q);
    let minor = ((c.z * a.tan()).powi(2) - c.x * c.x).sqrt();
    let size = geom_core::Size::fixture;
    Curve3::ellipse(
        c,
        Vec3::new(-tip.sin(), 0.0, tip.cos()),
        size((p - q).norm() / 2.0),
        size(minor),
        Vec3::new(tip.cos(), 0.0, tip.sin()),
    )
    .unwrap()
}
fn edge(
    carrier: Curve3<f64>,
    (t0, t1): (f64, f64),
    forward: bool,
    spline: bool,
) -> RegionEdge<f64> {
    let (carrier, t0, t1, turn) = if spline {
        (fixture_spline_of_conic(&carrier, (t0, t1)), 0.0, 1.0, None)
    } else {
        (carrier, t0, t1, crate::region::fixture_turn(t0, t1))
    };
    RegionEdge {
        edge: Default::default(),
        r#loop: Default::default(),
        cycle: 0,
        carrier,
        t0,
        t1,
        turn,
        forward,
        slit: false,
    }
}

#[test]
fn cone_stand_table() {
    let m = 0.9e-9;
    for (top, band) in [
        (1e-9, Band::new(0.5e-9, 1e-9).unwrap()),
        (1e-8, Band::new(1e-9, 1e-8).unwrap()),
    ] {
        for deg in [45.0_f64, 80.0, 89.0] {
            let a = deg.to_radians();
            let tip = (PI / 2.0 - a) / 2.0;
            for spline in [false, true] {
                for h in [0.0, m, -m] {
                    let up = -h / a.sin();
                    let surface = cone(a, up);
                    let (d1, d2) = (a.cos(), 3.0 * a.cos());
                    let (e1, e2) = (ellipse(a, tip, d1), ellipse(a, tip, d2));
                    let mut edges = Vec::new();
                    for (e, forward) in [(&e1, true), (&e2, false)] {
                        for span in [(0.0, PI), (PI, TAU)] {
                            edges.push(edge(e.clone(), span, forward, spline));
                        }
                    }
                    let covers: Vec<_> = edges
                        .iter()
                        .map(|e| {
                            Ok::<_, ()>(
                                e.carrier
                                    .cover_over(geom::cover::ParamWindow::new(e.t0, e.t1))
                                    .unwrap_or_else(|_| panic!("cover")),
                            )
                        })
                        .collect();
                    let hull = covers
                        .into_iter()
                        .map(|c| c.unwrap())
                        .reduce(geom::cover::Cover::hull);
                    let region = RuledFaceRegion {
                        charted: Charted::record(Default::default(), &surface),
                        surface: Ruled::of(&surface).unwrap(),
                        sense: geom_brep::FaceSense::ALONG,
                        reach: RuledReach::Apex(geom_brep::ExtentBall::of_cover_from(
                            hull.as_ref(),
                            Point3::new(0.0, 0.0, up),
                        )),
                        edges,
                    };
                    // The foot's slant on the face's cone.
                    let foot = |d: f64, u: f64| {
                        let p = point(a, slant(a, tip, d, u), u);
                        p.x.hypot(p.y) * a.sin() + (p.z - up) * a.cos()
                    };
                    let mut door = [0usize; 3];
                    let mut legs = [0usize; 3];
                    let mut worst = 0.0_f64;
                    for u in [0.3, 0.9, 1.6, 2.4, 2.9, -0.2, -1.2, -2.0] {
                        for (d, inner) in [(d1, 1.0), (d2, -1.0)] {
                            for k in [1.2, 2.0, 3.0, 5.0, 8.0, 15.0, 40.0, 100.0, 1000.0] {
                                for side in [1.0, -1.0] {
                                    let v = foot(d, u) + side * k * top;
                                    let q = surface.eval(u, v);
                                    let far = (-400..=400)
                                        .map(|i| {
                                            let w = u + f64::from(i) * k * top * 0.02
                                                / (foot(d, u) * a.sin());
                                            (surface.eval(w, foot(d, w)) - q).norm()
                                        })
                                        .fold(f64::INFINITY, f64::min);
                                    if far <= 1.02 * top {
                                        continue;
                                    }
                                    let want = side * inner > 0.0;
                                    let i = |got: Option<bool>| {
                                        got.map_or(2, |g| usize::from(g != want))
                                    };
                                    let got = i(region.contains(q, band).ok().flatten());
                                    door[got] += 1;
                                    for forward in [true, false] {
                                        let got = i(read_path(
                                            &region,
                                            QueryFoot::of_chart(&surface, Point2::new(u, v)),
                                            Path::Single {
                                                parallel: true,
                                                forward,
                                            },
                                            band,
                                        )
                                        .ok());
                                        legs[got] += 1;
                                        if got == 1 {
                                            worst = worst.max(far);
                                        }
                                    }
                                }
                            }
                        }
                    }
                    println!(
                        "CONE {deg} top {top:e} {} moved {h:+e}: door {door:?} parallel legs {legs:?} farthest wrong {worst:e}",
                        if spline { "spline" } else { "ellipse" }
                    );
                }
            }
        }
    }
}
