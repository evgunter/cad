//! Review probes of PR 12391: a ball resting on a flat at the vertex they share, both over the same ground.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use crate::body::Body;
use crate::clearance::{AsksOf as _, Budgets, DEFAULT_MAX_CELL_DEPTH, embedded};
use crate::construction::FaceSurface;
use crate::polyhedron_by_euler_ops::{Built, P, topology};
use crate::test_support_fixtures::{line, plane_every_face};
use geom::Curve3;
use geom_brep::{
    CurveSelector, EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, StatedCurve, SurfacePair,
};
use geom_core::{Band, Interval, Point3, Tol, Vec3};

fn tol() -> Tol {
    Tol::witness()
}
fn band() -> Band {
    Band::linear(tol()).unwrap()
}

/// `notch`: the floor has a reflex corner that far from the tip along its middle.
/// `sink`: how deep the ball's surface is in the floor; `slide`: its centre moved along x.
/// `flip`: mirrored through z = 0, the ball under the floor.
fn thorn<T: geom_core::Decide + crate::AtRestPolicy>(
    r: f64,
    sink: f64,
    slide: f64,
    notch: Option<f64>,
    flip: bool,
) -> Built<T> {
    let (l, w) = (0.5 * r, 0.2 * r);
    let h = r - (r * r - l * l - w * w).sqrt();
    let s = if flip { -1.0 } else { 1.0 };
    let mut corners: Vec<(&'static str, P)> = vec![
        ("v", [0.0, 0.0, 0.0]),
        ("a", [l, -w, 0.0]),
        ("b", [l, w, 0.0]),
        ("A", [l, -w, s * h]),
        ("B", [l, w, s * h]),
    ];
    let mut faces: Vec<(&'static str, Vec<&'static str>)> = vec![
        ("floor", vec!["v", "b", "a"]),
        ("ball", vec!["v", "A", "B"]),
        ("front", vec!["v", "a", "A"]),
        ("behind", vec!["v", "B", "b"]),
    ];
    if let Some(d) = notch {
        corners.push(("c", [d, 0.0, 0.0]));
        faces[0].1 = vec!["v", "b", "c", "a"];
        faces.push(("k0", vec!["c", "b", "B"]));
        faces.push(("k1", vec!["c", "B", "A"]));
        faces.push(("k2", vec!["c", "A", "a"]));
    } else {
        faces.push(("back", vec!["a", "b", "B", "A"]));
    }
    if flip {
        for f in &mut faces {
            f.1.reverse();
        }
    }
    let faces: Vec<(&'static str, &'static [&'static str])> = faces
        .into_iter()
        .map(|(n, c)| (n, &*Box::leak(c.into_boxed_slice())))
        .collect();
    let k = T::from_f64;
    let pt = |p: P| Point3::from_array(p.map(k));
    let v = |x: f64, y: f64, z: f64| Vec3::new(k(x), k(y), k(z));
    let pos = |n: &str| corners.iter().find(|(m, _)| *m == n).unwrap().1;
    let arc = |c: P, rad: f64, axis: P, t: (f64, f64)| {
        let circle = Curve3::circle(
            pt(c),
            v(axis[0], axis[1], axis[2]),
            geom_core::Size::fixture(k(rad)),
            v(0.0, 0.0, -s),
        );
        EdgeCurveSpec::arc_of_circle(StatedCurve::new(circle), k(t.0), k(t.1)).unwrap()
    };
    let d = l.hypot(w);
    let up = (d / r).asin();
    let rho = (r * r - l * l).sqrt();
    let across = (w / rho).asin();
    let spec = |a: &str, b: &str| -> EdgeCurveSpec<T> {
        // x_ref = (0,0,-s); the arc turns toward `to` about x_ref × to.
        let about = |to: P, sign: f64| {
            // (0,0,-s) × (x,y,0) = (s·y, -s·x, 0)
            [sign * s * to[1], -sign * s * to[0], 0.0]
        };
        let c = [0.0, 0.0, s * r];
        let side = |n: &str| if n == "A" { [l / d, -w / d, 0.0] } else { [l / d, w / d, 0.0] };
        match (a, b) {
            ("v", "A" | "B") => arc(c, r, about(side(b), 1.0), (0.0, up)),
            ("A" | "B", "v") => arc(c, r, about(side(a), -1.0), (-up, 0.0)),
            ("A", "B") => arc([l, 0.0, s * r], rho, about([0.0, 1.0, 0.0], 1.0), (-across, across)),
            ("B", "A") => arc([l, 0.0, s * r], rho, about([0.0, 1.0, 0.0], -1.0), (-across, across)),
            _ => line(pt(pos(a)), pt(pos(b))),
        }
    };
    let (mut built, _): (Built<T>, _) = topology(&corners, &faces, &spec);
    plane_every_face(&mut built.body, tol());
    let ball = geom::Surface::Sphere {
        frame: geom::Frame::new(pt([slide, 0.0, s * (r - sink)]), v(0.0, 1.0, 0.0), v(1.0, 0.0, 0.0)),
        radius: geom::Radius::fixture(k(r), tol()),
    };
    built
        .body
        .set_face_surface(built.faces["ball"], FaceSurface::New { surface: ball, sense: FaceSense::AGAINST })
        .unwrap();
    let edges: Vec<_> = built.body.edges().map(|(e, _)| e).collect();
    for e in edges {
        let (s1, s2) = crate::readback::edge_sides(&built.body, e).unwrap().surfaces();
        let curve = built.body.get_edge(e).unwrap().curve;
        let cert = built.body.get_curve_geom(curve).unwrap().certified().unwrap();
        let (carrier, (t0, t1)) = (cert.carrier().clone(), cert.params());
        let mid = carrier.eval(geom::mid_param(t0, t1));
        let spec = EdgeCurveSpec {
            description: EdgeDescriptionSpec::Intersection {
                pair: SurfacePair::new(s1, s2),
                selector: CurveSelector::Witness(mid),
            },
            carrier: StatedCurve::new(carrier),
            param_start: t0,
            param_end: t1,
        };
        built.body.set_edge_curve(e, spec, tol()).unwrap();
    }
    crate::pcurves::mint_pcurves(&mut built.body, tol()).expect("pcurves");
    built
}

macro_rules! say {
    ($t:ty, $what:expr, $r:expr, $sink:expr, $slide:expr, $notch:expr, $flip:expr) => {{
        let got = std::panic::catch_unwind(|| {
            let b = thorn::<$t>($r, $sink, $slide, $notch, $flip);
            let pair = [b.faces["floor"], b.faces["ball"]];
            let asks = format!("{:?}", b.body.asks_of(pair, band()));
            let body: &Body<$t> = &b.body;
            let whole = match crate::geometric(body, tol()) {
                Ok(of) => {
                    let q = |fs: Vec<_>| {
                        let r = embedded(&of, fs, band(), Budgets { max_cell_depth: DEFAULT_MAX_CELL_DEPTH, max_cell_pairs: 65_536 });
                        format!("{:?} splits {}", r.verdict, r.receipt.splits)
                    };
                    format!("PAIR {} | REV {} | BODY {}", q(pair.to_vec()), q(vec![pair[1], pair[0]]), q(body.faces().map(|(f, _)| f).collect()))
                }
                Err(e) => format!("not at rest: {}", format!("{e:?}").chars().take(500).collect::<String>()),
            };
            format!("asks {asks} | {whole}")
        });
        println!("{} {}: {}", $what, stringify!($t), got.unwrap_or_else(|e| format!("PANIC {:?}", e.downcast_ref::<String>())));
    }};
}

#[test]
fn a_ball_over_the_floor_it_rests_on() {
    let eps = tol().eps();
    for r in [0.01, 1.0, 40.0] {
        for flip in [false, true] {
            for sink in [0.0, 0.5, 0.9, -0.5] {
                let what = format!("r {r} flip {flip} sink {sink}");
                say!(f64, what, r, sink * eps, 0.0, None, flip);
            }
        }
        say!(Interval, format!("r {r}"), r, 0.0, 0.0, None, false);
        say!(Interval, format!("r {r} sink .9"), r, 0.9 * eps, 0.0, None, false);
    }
}

#[test]
fn a_floor_with_a_corner_under_the_ball() {
    let eps = tol().eps();
    for r in [1.0, 40.0] {
        for part in [0.5, 0.9, 2.0, 5.0] {
            let d = part * (2.0 * r * eps).sqrt();
            say!(f64, format!("r {r} notch {part} caps"), r, 0.0, 0.0, Some(d), false);
            say!(Interval, format!("r {r} notch {part} caps"), r, 0.0, 0.0, Some(d), false);
        }
    }
}
