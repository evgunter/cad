//! **A wall's one spline edge moved across itself refuses at every door that
//! moves it.** The solid is a prism whose outline is one spline side and two
//! lines. The spline is a bulb on a neck 0.394 units wide: moved in by more than
//! half of that, each flat end's one spline edge crosses itself twice, and no
//! two of its edges meet.
//!
//! A unit is 300 ε, so that the moved wall's fit is the same at every ε.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom::{Curve3, NurbsSurface, Surface};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, Pcurve, StatedCurve};
use geom_core::ladder::Refusal;
use geom_core::spline::KnotVector;
use geom_core::{Interval, Point3, Tol, UnitVec3, WorkAllowance};
use sweep::test_support::finished;
use topo::construction::{Construct, FaceSurface};
use topo::{
    AtRestBody, AtRestPolicy, Body, EdgeKey, FaceKey, ReplaceFaceError, SelfMeetingUnread,
    ShellError,
};

/// The unit of the solids here, in metres.
fn unit() -> f64 {
    300.0 * Tol::witness().eps()
}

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
fn over(poles: &[(f64, f64)]) -> (AtRestBody<f64>, FaceKey) {
    let (body, wall) = over_at::<f64>(poles);
    (finished("the prism", body, Tol::witness()), wall)
}

/// [`over`]'s body at a scalar, before it is finished.
fn over_at<T: AtRestPolicy>(poles: &[(f64, f64)]) -> (Body<T>, FaceKey) {
    let (tol, s, f) = (Tol::witness(), unit(), T::from_f64);
    let poles: Vec<_> = poles.iter().map(|&(x, y)| (x * s, y * s)).collect();
    let (right, left) = (poles[0], poles[poles.len() - 1]);
    let tall = TALL * s;
    let outline = [left, (0.0, -2.0 * s), right];
    let made = topo::test_support::prism::<T>(&outline, tall, tol);
    // The same prism with the same keys, whose corners are numbers.
    let plain = topo::test_support::prism::<f64>(&outline, tall, tol).body;
    let (mut body, wall) = (made.body, made.side_faces[2]);
    let knots = cubic(poles.len());
    let row = |z: f64| {
        poles
            .iter()
            .map(move |&(x, y)| Point3::new(f(x), f(y), f(z)))
    };
    let net: Vec<_> = poles
        .iter()
        .flat_map(|&(x, y)| [0.0, tall].map(|z| Point3::new(f(x), f(y), f(z))))
        .collect();
    let across = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let weights = vec![f(1.0); net.len()];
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
        let end = |v| *plain.get_point(plain.get_vertex(v).unwrap().point).unwrap();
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
            let weights = vec![f(1.0); run.len()];
            let curve = geom::NurbsCurve3::new(knots.clone(), run, weights).unwrap();
            (Curve3::Nurbs(Arc::new(curve)), ([u, v], [du, 0.0]), f(1.0))
        } else {
            let u = if from.x > 0.0 { 0.0 } else { 1.0 };
            let (origin, up) = (from.map(f), (to.z - from.z).signum());
            let (dir, long) = UnitVec3::chord(to.map(f) - origin);
            let line = geom::Line { origin, dir };
            let at = [u, from.z / tall];
            (Curve3::Line(line), (at, [0.0, up / tall]), long)
        };
        let image = Pcurve::iso_line_for_tests(image.0, image.1).unwrap();
        let spec = EdgeCurveSpec {
            description: EdgeDescriptionSpec::chart_image(chart, image),
            carrier: StatedCurve::new(carrier),
            param_start: f(0.0),
            param_end: stop,
        };
        body.set_edge_curve(edge, spec, tol).unwrap();
    }
    topo::mint_pcurves(&mut body, tol).unwrap();
    (body, wall)
}

/// `body` written to STEP and read back, with its spline wall.
fn read_back(body: &AtRestBody<f64>) -> (AtRestBody<f64>, FaceKey) {
    let tol = Tol::witness();
    let text = step_export::step_string(body, &step_export::StepOptions::default(), tol).unwrap();
    let body = match step_import::import_step(&text, &crate::common::own_import_options(), tol) {
        Ok(step_import::StepImport::Solid { body, .. }) => body,
        other => panic!("one solid reads back, got {other:?}"),
    };
    let splined = |f: &FaceKey| matches!(body.face_surface(*f), Ok(Surface::Nurbs(_)));
    let wall = body.faces().map(|(f, _)| f).find(splined).unwrap();
    (body, wall)
}

/// What a door that offsets faces said of `body` with `faces` moved in by
/// `t` units: the wall alone, or every face together.
fn moved<T: AtRestPolicy + geom::StoresFoot>(
    body: &Body<T>,
    faces: Option<FaceKey>,
    t: f64,
) -> Result<Body<T>, ReplaceFaceError<T>> {
    let (tol, mut out) = (Tol::witness(), body.clone());
    let inward = |f| {
        body.get_face(f)
            .unwrap()
            .sense
            .signed(T::from_f64(-t * unit()))
    };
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
        _ => false,
    };
    let end = body.faces().map(|(f, _)| f).find(end).unwrap();
    let ends: &[FaceKey] = if open { &[end] } else { &[] };
    let (tol, t) = (Tol::witness(), t * unit());
    topo::shell_open(body, t, ends, tol, WorkAllowance::ONE).map(|made| made.body)
}

/// Each door refuses `body` at `t` units for the edge of `wall` that meets
/// itself, and names the wall: decided, or as a question that the band
/// leaves open.
fn refuses(label: &str, (body, wall): &(AtRestBody<f64>, FaceKey), t: f64, decided: bool) {
    let itself = |label: &str, error: &ReplaceFaceError<f64>| {
        let named = match error {
            ReplaceFaceError::MovedEdgeMeetsItself { wall, .. } if decided => wall,
            ReplaceFaceError::MovedEdgeItselfUnread { wall, .. } if !decided => wall,
            other => panic!("{label}: {other:?}"),
        };
        assert_eq!(named, wall, "{label}");
        // It stands as it ends: by the margin that left it open, or by the
        // lever alone.
        if let ReplaceFaceError::MovedEdgeItselfUnread { why, .. } = error {
            let stands = match why {
                SelfMeetingUnread::Escalated(source) => Refusal::Margin(*source),
                _ => Refusal::InBand,
            };
            assert_eq!(error.refusal(), Ok(stands), "{label}");
        }
    };
    for faces in [Some(*wall), None] {
        let label = format!("{label}, in by {t}, {faces:?}");
        itself(
            &label,
            &moved(body, faces, t).map(|_| ()).expect_err(&label),
        );
    }
    for open in [false, true] {
        let label = format!("{label}, a wall {t} thick, open {open}");
        let refused = shelled(body, t, open).map(|_| ()).expect_err(&label);
        let ShellError::Face { face, error } = &refused else {
            panic!("{label}: {refused:?}");
        };
        assert_eq!(face, wall, "{label}");
        itself(&label, error);
        let said = refused.to_string();
        assert!(said.contains("itself"), "{label}: {said}");
    }
}

/// Each door serves `body` at `t` units. The shells, which tier 3 has passed
/// where a door returns them, have the volume that `areas` gives them, and
/// mesh.
fn serves(label: &str, (body, wall): &(AtRestBody<f64>, FaceKey), poles: &[(f64, f64)], t: f64) {
    let tol = Tol::witness();
    for faces in [Some(*wall), None] {
        let out = moved(body, faces, t);
        assert!(out.is_ok(), "{label}, in by {t}, {faces:?}: {out:?}");
    }
    let (outer, inner) = areas(poles, t);
    for (open, ends) in [(false, 2.0), (true, 1.0)] {
        let label = format!("{label}, a wall {t} thick, open {open}");
        let out = shelled(body, t, open).unwrap_or_else(|e| panic!("{label}: {e:?}"));
        let question = topo::test_support::pinned_resolution(tol);
        let read = topo::mass_properties(&out, tol, question)
            .unwrap()
            .enclosure;
        let want = outer * TALL - inner * (TALL - ends * t);
        // Less than half a percent, the read's own pad with it. The fitted
        // wall may stand ε off the moved one all over, which would be about
        // that much; it stands far nearer.
        let (got, pad) = (
            read.volume / unit().powi(3),
            read.volume_pad / unit().powi(3),
        );
        assert!(
            (got - want).abs() + pad <= 0.002 * want,
            "{label}: {got} give or take {pad}, not {want}"
        );
        let mesh = mesh::tessellate(&out, 0.02 * unit(), tol).map(|_| ());
        assert!(mesh.is_ok(), "{label}: it meshes: {mesh:?}");
    }
}

/// The areas inside the outline over `poles`, and inside it moved in by
/// `t`, off points of the spline moved along its own normal.
fn areas(poles: &[(f64, f64)], t: f64) -> (f64, f64) {
    const N: usize = 20_000;
    let control: Vec<_> = poles.iter().map(|&(x, y)| Point3::new(x, y, 0.0)).collect();
    let weights = vec![1.0; poles.len()];
    let curve = geom::NurbsCurve3::new(cubic(poles.len()), control, weights).unwrap();
    let curve = Curve3::Nurbs(Arc::new(curve));
    let at = |k: usize, t: f64| {
        let u = k as f64 / N as f64;
        let (p, d) = (curve.eval(u), curve.deriv(u));
        let long = d.x.hypot(d.y);
        // The run is counterclockwise, so its left is the inside.
        (p.x - t * d.y / long, p.y + t * d.x / long)
    };
    let twice = |points: &[(f64, f64)]| -> f64 {
        let next = points.iter().cycle().skip(1);
        points
            .iter()
            .zip(next)
            .map(|(p, q)| p.0 * q.1 - q.0 * p.1)
            .sum()
    };
    let area = |t: f64| {
        // Between the two lines moved in, which meet at the axis.
        let (x, y) = poles[0];
        let long = x.hypot(y + 2.0);
        let above = |(px, py): (f64, f64)| ((py + 2.0) * x - px.abs() * (y + 2.0)) / long - t;
        let mut points = vec![(0.0, -2.0 + t * long / x)];
        let run: Vec<_> = (0..=N).map(|k| at(k, t)).collect();
        for pair in run.windows(2) {
            let (a, b) = (above(pair[0]), above(pair[1]));
            if a >= 0.0 {
                points.push(pair[0]);
            }
            if a * b < 0.0 {
                let s = a / (a - b);
                let ((px, py), (qx, qy)) = (pair[0], pair[1]);
                points.push((px + s * (qx - px), py + s * (qy - py)));
            }
        }
        0.5 * twice(&points)
    };
    (area(0.0), area(t))
}

/// **The bulb, at each door**: moved in by 0.1 it is simple and served.
#[test]
fn a_bulb_moved_in_by_less_than_half_its_neck_is_served() {
    serves("the bulb", &over(&BULB), &BULB, 0.1);
}

/// The same, read back from a file.
#[test]
fn a_bulb_read_back_moved_in_by_less_than_half_its_neck_is_served() {
    serves("the bulb read back", &read_back(&over(&BULB).0), &BULB, 0.1);
}

/// **Moved in past half the neck it refuses at each door**, for the wall
/// itself and before the body is built. At 0.2 the two sides are past each
/// other by less than the band tells, and each door says that it cannot
/// decide.
///
/// Red where no door reads an edge against itself: the two offset doors
/// serve it, and the shells refuse the finished body with no word of the
/// wall.
#[test]
fn a_bulb_moved_in_past_half_its_neck_refuses() {
    let made = over(&BULB);
    refuses("the bulb", &made, 0.2, false);
    refuses("the bulb", &made, 0.22, true);
}

/// The same, read back from a file.
#[test]
fn a_bulb_read_back_moved_in_past_half_its_neck_refuses() {
    let made = read_back(&over(&BULB).0);
    refuses("the bulb read back", &made, 0.2, false);
    refuses("the bulb read back", &made, 0.22, true);
}

/// **A spline wall that turns half round on a tight radius is served**: the
/// moved edge turns on a radius of 0.07, and meets itself nowhere.
#[test]
fn a_spline_wall_that_turns_sharply_is_served() {
    serves("the finger", &over(&FINGER), &FINGER, 0.1);
}

/// **At `Interval` the doors answer alike**: the per-chart one serves the
/// bulb's wall moved in by 0.1, and refuses it at 0.22 for the wall itself.
#[test]
fn a_bulbs_wall_moved_across_itself_refuses_at_interval() {
    let (body, wall) = over_at::<Interval>(&BULB);
    let served = moved(&body, Some(wall), 0.1);
    assert!(served.is_ok(), "{served:?}");
    let refused = moved(&body, Some(wall), 0.22).map(|_| ());
    let named = |e: &ReplaceFaceError<Interval>| match *e {
        ReplaceFaceError::MovedEdgeMeetsItself { wall, .. }
        | ReplaceFaceError::MovedEdgeItselfUnread { wall, .. } => Some(wall),
        _ => None,
    };
    let named = refused.as_ref().err().and_then(named);
    assert_eq!(named, Some(wall), "{refused:?}");
}
