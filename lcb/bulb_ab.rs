//! Scratch.
//! **A wall's one spline edge moved across itself refuses at every door that
//! moves it.** The solid is a prism whose outline is one spline side and two
//! lines. The spline is a bulb on a neck 0.394 units wide: moved in by more than
//! half of that, each flat end's one spline edge crosses itself twice, and no
//! two of its edges meet.
//!
//! A unit is 300 ε, so that the moved wall's fit is the same at every ε.
#![allow(clippy::all, clippy::disallowed_macros, clippy::disallowed_methods, unused, clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom::{Curve3, NurbsSurface, Surface};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, Pcurve, StatedCurve};
use geom_core::spline::KnotVector;
use geom_core::{Point3, Tol, UnitVec3, WorkAllowance};
use sweep::test_support::finished;
use topo::construction::{Construct, FaceSurface};
use topo::{AtRestBody, Body, EdgeKey, FaceKey, ReplaceFaceError, ShellError};

/// The unit of the solids here, in metres.
fn unit() -> f64 {
    300.0 * Tol::witness().eps()
}

#[doc(hidden)]
/// How tall they are, in units.
const TALL: f64 = 0.8;

/// The bulb's control points, right to left: its half neck is 0.197 wide.
const BULB: [(f64, f64); 8] = [
    (2.5, 0.0),
    (-1.635, 1.6),
    (3.4, 1.6),
    (1.2, 4.0),
    (-1.2, 4.0),
    (-3.4, 1.6),
    (1.635, 1.6),
    (-2.5, 0.0),
];

/// A finger's, whose tip turns half round on a radius of 0.17.
const FINGER: [(f64, f64); 8] = [
    (2.0, 0.0),
    (0.9, 0.5),
    (0.4, 2.0),
    (0.25, 3.0),
    (-0.25, 3.0),
    (-0.4, 2.0),
    (-0.9, 0.5),
    (-2.0, 0.0),
];

/// The clamped cubic knots of `n` control points, the inner ones even.
fn cubic(n: usize) -> KnotVector {
    let spans = n - 3;
    let inner = (1..spans).map(|k| k as f64 / spans as f64);
    let knots = [0.0; 4].into_iter().chain(inner).chain([1.0; 4]);
    KnotVector::clamped(knots.collect(), 3).unwrap()
}

/// The prism over the spline of `poles`, `poles`' ends joined to a corner
/// two units under them, and its spline wall.
fn over(poles: &[(f64, f64)], nets: &[bool]) -> (AtRestBody<f64>, FaceKey) {
    let (tol, s) = (Tol::witness(), unit());
    let poles: Vec<_> = poles.iter().map(|&(x, y)| (x * s, y * s)).collect();
    let (right, left) = (poles[0], poles[poles.len() - 1]);
    let tall = TALL * s;
    let made = topo::test_support::prism::<f64>(&[left, (0.0, -2.0 * s), right], tall, tol);
    let (mut body, wall) = (made.body, made.side_faces[2]);
    let knots = cubic(poles.len());
    let row = |z: f64| poles.iter().map(move |&(x, y)| Point3::new(x, y, z));
    let net: Vec<_> = poles
        .iter()
        .flat_map(|&(x, y)| [0.0, tall].map(|z| Point3::new(x, y, z)))
        .collect();
    let across = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let weights = vec![1.0; net.len()];
    let surface = NurbsSurface::new(knots.clone(), across, net, weights).unwrap();
    // The four edges are drawn on it once it stands.
    let chart = body
        .set_face_surface_unvouched_for_tests(
            wall,
            FaceSurface::New {
                surface: Surface::Nurbs(Arc::new(surface)),
                sense: FaceSense::ALONG,
            },
        )
        .unwrap();
    let edges: Vec<EdgeKey> = body
        .face(wall)
        .unwrap()
        .half_edges()
        .into_iter()
        .map(|he| body.get_half_edge(he).unwrap().edge)
        .collect();
    for edge in edges {
        let he = body
            .get_half_edge(body.get_edge(edge).unwrap().he_plus)
            .unwrap();
        let end = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
        let (from, to) = (
            end(he.start),
            end(body.get_half_edge(he.next).unwrap().start),
        );
        let (carrier, image, stop) = if from.z == to.z {
            let v = from.z / tall;
            let mut run: Vec<_> = row(from.z).collect();
            let (u, du) = if from.x > 0.0 {
                (0.0, 1.0)
            } else {
                (1.0, -1.0)
            };
            if du < 0.0 {
                run.reverse();
            }
            let weights = vec![1.0; run.len()];
            let curve = geom::NurbsCurve3::new(knots.clone(), run, weights).unwrap();
            (Curve3::Nurbs(Arc::new(curve)), ([u, v], [du, 0.0]), 1.0)
        } else {
            let u = if from.x > 0.0 { 0.0 } else { 1.0 };
            let (dir, long) = UnitVec3::chord(to - from);
            let line = geom::Line { origin: from, dir };
            let at = [u, from.z / tall];
            (Curve3::Line(line), (at, [0.0, dir.get().z / tall]), long)
        };
        let image = Pcurve::iso_line_for_tests(image.0, image.1).unwrap();
        let spec = EdgeCurveSpec {
            description: EdgeDescriptionSpec::chart_image(chart, image),
            carrier: StatedCurve::new(carrier),
            param_start: 0.0,
            param_end: stop,
        };
        body.set_edge_curve(edge, spec, tol).unwrap();
    }
    let ends: Vec<FaceKey> = body.faces().map(|(f, _)| f).filter(|&f| match body.face_surface(f) {
        Ok(Surface::Plane { frame }) => frame.axis().z.abs() > 0.5, _ => false }).collect();
    assert_eq!(ends.len(), 2);
    for (&end, &on) in ends.iter().zip(nets) {
        if !on { continue }
        let sense = body.get_face(end).unwrap().sense;
        let Ok(Surface::Plane { frame }) = body.face_surface(end) else { panic!() };
        let (up, z) = (frame.axis().z > 0.0, frame.origin().z);
        let mut net = vec![];
        for i in 0..2 { for j in 0..2 {
            let (i, j) = if up { (i, j) } else { (j, i) };
            net.push(Point3::new((-6.0 + 12.0 * i as f64) * s, (-4.0 + 10.0 * j as f64) * s, z));
        } }
        let k = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let flat = NurbsSurface::new(k(), k(), net, vec![1.0; 4]).unwrap();
        let named: Vec<EdgeKey> = body.face(end).unwrap().half_edges().into_iter().map(|h| body.get_half_edge(h).unwrap().edge).collect();
        let key = body.set_face_surface_unvouched_for_tests(end, FaceSurface::New { surface: Surface::Nurbs(Arc::new(flat)), sense }).unwrap();
        for e in named {
            let (hp, hm) = { let e = body.get_edge(e).unwrap(); (e.he_plus, e.he_minus) };
            let side = [hp, hm].map(|h| { let f = body.get_loop(body.get_half_edge(h).unwrap().parent_loop).unwrap().face; body.get_face(f).unwrap().surface }).into_iter().find(|&k| k != key).unwrap();
            let cert = body.edge(e).unwrap().certified().unwrap().clone();
            let (lo, hi) = cert.params();
            let carrier = cert.carrier().clone();
            let mid = carrier.eval(0.5 * (lo + hi));
            let kind = matches!(carrier, Curve3::Nurbs(_));
            let mut said = String::new();
            for (word, description) in [
                ("section", EdgeDescriptionSpec::Intersection { pair: geom_brep::SurfacePair::new(side, key), selector: geom_brep::CurveSelector::Witness(mid) }),
                ("on the pair", EdgeDescriptionSpec::on_pair(geom_brep::SurfacePair::new(side, key))),
                ("image in the net", EdgeDescriptionSpec::chart(key)),
            ] {
                let spec = EdgeCurveSpec { description, carrier: StatedCurve::new(carrier.clone()), param_start: lo, param_end: hi };
                match body.set_edge_curve(e, spec, tol) { Ok(_) => { said += &format!("{word} ok"); break } Err(e) => said += &format!("{word}: {}; ", cut(format!("{e:?}"))) }
            }
            println!("edge {e:?} spline {kind}: {said}");
        }
    }
    topo::mint_pcurves(&mut body, tol).unwrap();
    (finished("the prism", body, tol), wall)
}

/// What a door that offsets faces said of `body` with `faces` moved in by
/// `t` units: the wall alone, or every face together.
fn moved(
    body: &AtRestBody<f64>,
    faces: Option<FaceKey>,
    t: f64,
) -> Result<Body<f64>, ReplaceFaceError<f64>> {
    let (tol, mut out) = (Tol::witness(), (**body).clone());
    let inward = |f| body.get_face(f).unwrap().sense.signed(-t * unit());
    let done = match faces {
        Some(f) => topo::replace_face_offset(&mut out, f, inward(f), tol, WorkAllowance::ONE),
        None => {
            let each = |(f, _)| topo::ChartMove {
                faces: vec![f],
                distance: inward(f),
            };
            let moves: Vec<_> = body.faces().map(each).collect();
            let band = geom_core::Band::linear(tol).unwrap();
            topo::offset_surfaces_together(&mut out, &moves, band, tol, WorkAllowance::ONE)
        }
    };
    done.map(|_| out)
}

/// `body` shelled at `t` units, open at one flat end where `open`.
fn shelled(body: &AtRestBody<f64>, t: f64, open: bool) -> Result<AtRestBody<f64>, ShellError<f64>> {
    let end = |f: &FaceKey| match body.face_surface(*f) {
        Ok(Surface::Plane { frame }) => frame.axis().z.abs() > 0.5,
        Ok(Surface::Nurbs(n)) => n.control().len() == 4,
        _ => false,
    };
    let end = body.faces().map(|(f, _)| f).find(end).unwrap();
    let ends: &[FaceKey] = if open { &[end] } else { &[] };
    let (tol, t) = (Tol::witness(), t * unit());
    topo::shell_open(body, t, ends, tol, WorkAllowance::ONE).map(|made| made.body)
}


fn cut(x: String) -> String { x.chars().take(420).collect() }
fn main() {
    let tol = Tol::witness();
    for nets in [[false, false], [true, true], [true, false]] {
        let (body, wall) = over(&BULB, &nets);
        println!("== ends on nets {nets:?}: tier 3 {:?}", topo::validate_geometric(&body, tol).is_ok());
        for t in [0.24, 0.27, 0.3] {
            for (name, faces) in [("wall", Some(wall)), ("all", None)] {
                match moved(&body, faces, t) {
                    Err(e) => println!("{t} offset {name}: refuses {}", cut(format!("{e:?}"))),
                    Ok(b) => { println!("{t} offset {name}: Ok; as it stands tier 3: {}", cut(format!("{:?}", topo::validate_geometric(&b, tol))));
                        println!("      finished: {}", cut(match topo::finish(topo::Built::of(b), tol) { Ok(_) => "Ok".into(), Err(e) => format!("{e:?}") })); }
                }
            }
            for open in [false, true] { println!("{t} shell open {open}: {}", cut(match shelled(&body, t, open) { Ok(b) => format!("Ok, {} faces", b.faces().count()), Err(e) => format!("refuses {e:?}") })); }
        }
    }
}
