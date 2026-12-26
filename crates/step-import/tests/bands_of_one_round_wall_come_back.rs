//! **Two bands of one round wall come back with the circle between them**:
//! a cylinder's or a cone's wall that stands as two faces on one surface,
//! whose shared edge is a parallel of it, whole or in arcs (DESIGN
//! `[edges]`, `Chart(ChartCurve)`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom_core::{Point2, RigidMotion, Tol, UnitVec3, Vec2};
use profile::{Profile, ProfileLoop, SketchPlane};
use step_import::{ImportOptions, StepImport, import_step};
use sweep::{Revolution, RevolveAxis, revolve};
use topo::{AtRestBody, BooleanResult};

use crate::common::step_text::Text;

fn volume(body: &AtRestBody<f64>) -> (f64, f64) {
    let tol = Tol::witness();
    let measured =
        topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol)).unwrap();
    (measured.enclosure.volume, measured.enclosure.volume_pad)
}

fn import(what: &str, text: &str) -> AtRestBody<f64> {
    match import_step(text, &ImportOptions::default(), Tol::witness()) {
        Ok(StepImport::Solid { body, .. }) => body,
        Ok(_) => panic!("{what}: one solid"),
        Err(e) => panic!("{what}: imports: {}", e.render()),
    }
}

/// How many edges of `body` two faces of one round surface share along a
/// circle, each described as a curve of that surface's chart.
fn parallels(what: &str, body: &AtRestBody<f64>) -> usize {
    let mut found = 0;
    for (key, _) in body.edges() {
        let [a, b] = topo::edge_faces(body, key);
        let surface = |f| body.get_face(f).unwrap().surface;
        let curve = body.stored_curve(key).unwrap();
        if a == b || surface(a) != surface(b) || !matches!(curve.carrier(), geom::Curve3::Circle(_))
        {
            continue;
        }
        assert!(
            matches!(
                curve.description(),
                geom_brep::EdgeDescription::Chart(chart) if chart.surface == surface(a)
            ),
            "{what}: a curve of the one chart"
        );
        found += 1;
    }
    found
}

/// `half`, `(ρ, y)`, turned by `by` about `y`, begun at `from` round it.
fn turned(half: &[(f64, f64)], by: Revolution<f64>, from: f64) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let outline = ProfileLoop::polygon(half.iter().map(|&(x, y)| Point2::new(x, y)));
    let place = RigidMotion::rotation(UnitVec3::exact_y(), from).unwrap();
    let profile = Profile::new(SketchPlane::from_frame(place), vec![outline])
        .validate(tol)
        .unwrap();
    let axis = RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    revolve(&profile, axis, by, tol).unwrap().body
}

fn body(what: &str, result: Result<BooleanResult<f64>, topo::BooleanError>) -> AtRestBody<f64> {
    match result {
        Ok(BooleanResult::Body(body)) => body.body,
        other => panic!("{what}: builds: {other:?}"),
    }
}

/// Bodies of ours, exported and read back: as many cells, the volume, the
/// parallels, and the text a second trip prints.
#[test]
fn a_wall_of_ours_in_two_bands_round_trips() {
    let tol = Tol::witness();
    // The bore's radius at `y`, straight and tapered.
    for (kind, slope) in [("cylinder", 0.0), ("cone", 0.25), ("closing cone", -0.25)] {
        let bore = |y: f64| 0.5 + slope * y;
        let ring = |(y0, y1): (f64, f64), wide: f64, from: f64| {
            let half = [(bore(y0), y0), (wide, y0), (wide, y1), (bore(y1), y1)];
            turned(&half, Revolution::Full, from)
        };
        let drill = |body_: &AtRestBody<f64>| {
            // Out through the wall across the circle at y = 0.4.
            let hole = Profile::new(
                SketchPlane::xy(),
                vec![ProfileLoop::polygon([
                    Point2::new(-0.1, 0.3),
                    Point2::new(0.1, 0.3),
                    Point2::new(0.1, 0.5),
                    Point2::new(-0.1, 0.5),
                ])],
            )
            .validate(tol)
            .unwrap();
            let through = sweep::Extrusion::Distance {
                depth: 3.0,
                side: sweep::ExtrudeSide::Along,
                slide: Vec2::new(0.0, 0.0),
            };
            let tool = sweep::extrude(&hole, through, tol).unwrap().body;
            body("a window", topo::subtract(body_, &tool, tol))
        };
        for (seams, turn) in [("one seam", 0.0), ("two seams", 0.7)] {
            let stacked = body(
                "two rings",
                topo::union(
                    &ring((0.0, 0.4), 1.0, 0.0),
                    &ring((0.4, 1.0), 1.2, turn),
                    tol,
                ),
            );
            // The seams cut the circle where they end on it.
            let whole = if turn == 0.0 { 1 } else { 2 };
            let windowed = drill(&stacked);
            let cases = [
                ("whole", stacked, Some(whole)),
                ("windowed", windowed, None),
            ];
            for (state, native, circles) in cases {
                let what = format!("{kind}, {seams}, {state}");
                there_and_back(&what, &native, circles);
            }
        }
        // A side drawn in two, turned part of the way: an arc from cap to cap.
        let side = [
            (0.1, 0.0),
            (bore(0.0), 0.0),
            (bore(0.4), 0.4),
            (bore(1.0), 1.0),
            (0.1, 1.0),
        ];
        let part = turned(&side, Revolution::Partial(2.0), 0.3);
        there_and_back(&format!("{kind}, part turn"), &part, Some(1));
    }
}

fn there_and_back(what: &str, native: &AtRestBody<f64>, circles: Option<usize>) {
    let tol = Tol::witness();
    let print = |body: &AtRestBody<f64>| {
        step_export::step_string(body, &step_export::StepOptions::default(), tol)
            .unwrap_or_else(|e| panic!("{what}: exports: {e:?}"))
    };
    let shared = parallels(what, native);
    match circles {
        Some(circles) => assert_eq!(shared, circles, "{what}: the native wall's circles"),
        None => assert!(shared > 0, "{what}: the native wall is two bands"),
    }
    let text = print(native);
    let back = import(what, &text);
    assert_eq!(
        crate::common::arena_census(&back),
        crate::common::arena_census(native),
        "{what}: cells"
    );
    assert_eq!(parallels(what, &back), shared, "{what}: circles");
    let ((was, pad), (is, wide)) = (volume(native), volume(&back));
    assert!(
        (was - is).abs() <= pad + wide,
        "{what}: {is} ± {wide} is {was} ± {pad}"
    );
    let again = print(&back);
    assert_eq!(
        print(&import(what, &again)),
        again,
        "{what}: its second trip prints what its first did"
    );
}

/// How a file states the shaft of [`shaft`].
#[derive(Clone, Copy, Debug)]
struct Spelling {
    /// The upper band's seam, round from the lower's: apart, they cut the
    /// circle in two arcs.
    seam: f64,
    /// The upper band's surface in a record of its own, its axis point and,
    /// on a cylinder, its axis the other way.
    two_records: bool,
    /// The circle's axis down, and its edges run that way.
    downward: bool,
    /// The circle as a rational spline.
    spline: bool,
}

/// A shaft along `z` in two bands, `z ∈ [0, 20]` and `[20, 40]` mm, its
/// radius `10 + taper z`.
fn shaft(taper: f64, how: Spelling) -> String {
    let mut t = Text::default();
    let (up, x) = ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let radius = |z: f64| 10.0 + taper * z;
    let at = |a: f64, z: f64| [radius(z) * a.cos(), radius(z) * a.sin(), z];
    let surface = |t: &mut Text, z: f64, down: bool| {
        let axis = if down { [0.0, 0.0, -1.0] } else { up };
        let frame = t.frame([0.0, 0.0, z], axis, x);
        if taper == 0.0 {
            t.add(format!("CYLINDRICAL_SURFACE('',#{frame},10.)"))
        } else {
            let (r, half) = (radius(z), taper.atan());
            t.add(format!("CONICAL_SURFACE('',#{frame},{r:?},{half:?})"))
        }
    };
    let low = surface(&mut t, 0.0, false);
    let high = if how.two_records {
        surface(&mut t, 7.0, taper == 0.0)
    } else {
        low
    };
    let rim = |t: &mut Text, a: f64, z: f64| {
        let v = t.vertex(at(a, z));
        let circle = t.circle([0.0, 0.0, z], up, x, radius(z));
        (v, t.edge(v, v, circle))
    };
    let (v0, foot) = rim(&mut t, 0.0, 0.0);
    let (v3, top) = rim(&mut t, how.seam, 40.0);
    let v1 = t.vertex(at(0.0, 20.0));
    let v2 = if how.seam == 0.0 {
        v1
    } else {
        t.vertex(at(how.seam, 20.0))
    };
    let middle = if how.spline {
        nine_point_circle(&mut t, radius(20.0), 20.0, how.downward)
    } else {
        let axis = if how.downward { [0.0, 0.0, -1.0] } else { up };
        t.circle([0.0, 0.0, 20.0], axis, x, radius(20.0))
    };
    // The circle once round, upward, from each band's seam.
    let fwd = !how.downward;
    let (from_low, from_high) = if how.seam == 0.0 {
        let whole = t.edge(v1, v1, middle);
        (vec![(whole, fwd)], vec![(whole, fwd)])
    } else {
        let mut arc = |a, b| {
            (
                if fwd {
                    t.edge(a, b, middle)
                } else {
                    t.edge(b, a, middle)
                },
                fwd,
            )
        };
        let (first, second) = (arc(v1, v2), arc(v2, v1));
        (vec![first, second], vec![second, first])
    };
    let mut seam = |a: usize, b: usize, angle: f64, z: f64| {
        let (p, q) = (at(angle, z), at(angle, z + 20.0));
        let long = (400.0 * (1.0 + taper * taper)).sqrt();
        let line = t.line(p, [0, 1, 2].map(|i| (q[i] - p[i]) / long));
        t.edge(a, b, line)
    };
    let (lower, upper) = (seam(v0, v1, 0.0, 0.0), seam(v2, v3, how.seam, 20.0));
    let band = |t: &mut Text, on, below: &[(usize, bool)], up, above: &[(usize, bool)], out| {
        let mut uses = below.to_vec();
        uses.push((up, true));
        uses.extend(above.iter().rev().map(|&(e, f)| (e, !f)));
        uses.push((up, false));
        t.face_sensed(on, &uses, out)
    };
    let one = band(&mut t, low, &[(foot, true)], lower, &from_low, true);
    let two = band(&mut t, high, &from_high, upper, &[(top, true)], true);
    let cap = |t: &mut Text, z: f64, edge: (usize, bool), out: bool| {
        let frame = t.frame([0.0, 0.0, z], up, x);
        let plane = t.add(format!("PLANE('',#{frame})"));
        t.face_sensed(plane, &[edge], out)
    };
    let (base, lid) = (
        cap(&mut t, 0.0, (foot, false), false),
        cap(&mut t, 40.0, (top, true), true),
    );
    t.solid(&[one, two, base, lid], "1.E-6")
}

/// The circle of radius `r` at `z` in four rational quarters.
fn nine_point_circle(t: &mut Text, r: f64, z: f64, downward: bool) -> usize {
    let square = [
        (1.0, 0.0),
        (1.0, 1.0),
        (0.0, 1.0),
        (-1.0, 1.0),
        (-1.0, 0.0),
        (-1.0, -1.0),
        (0.0, -1.0),
        (1.0, -1.0),
        (1.0, 0.0),
    ];
    let side = if downward { -1.0 } else { 1.0 };
    let points = square.map(|(x, y)| t.point([r * x, side * r * y, z]));
    let refs = crate::common::step_text::refs(&points);
    let c = core::f64::consts::FRAC_1_SQRT_2;
    let weights = (0..9)
        .map(|i| {
            if i % 2 == 0 {
                "1.".to_owned()
            } else {
                format!("{c:?}")
            }
        })
        .collect::<Vec<_>>()
        .join(",");
    t.add(format!(
        "( BOUNDED_CURVE() B_SPLINE_CURVE(2,({refs}),.UNSPECIFIED.,.T.,.F.) \
         B_SPLINE_CURVE_WITH_KNOTS((3,2,2,2,3),(0.,1.,2.,3.,4.),.UNSPECIFIED.) CURVE() \
         GEOMETRIC_REPRESENTATION_ITEM() RATIONAL_B_SPLINE_CURVE(({weights})) \
         REPRESENTATION_ITEM('') )"
    ))
}

/// The same shaft from files that state it as other tools do.
#[test]
fn a_wall_in_two_bands_comes_in_however_it_is_stated() {
    for taper in [0.0, 0.25] {
        for case in 0..16_u32 {
            let on = |bit: u32| case >> bit & 1 == 1;
            let how = Spelling {
                seam: if on(0) { 0.7 } else { 0.0 },
                two_records: on(1),
                downward: on(2),
                spline: on(3),
            };
            let what = format!("taper {taper}, {how:?}");
            let body = import(&what, &shaft(taper, how));
            let circles = if on(0) { 2 } else { 1 };
            assert_eq!(parallels(&what, &body), circles, "{what}: circles");
            assert_eq!(body.faces().count(), 4, "{what}: faces");
            let (r, s) = (0.01, 0.01 + taper * 0.04);
            let want = PI * 0.04 * (r * r + r * s + s * s) / 3.0;
            let (is, pad) = volume(&body);
            assert!(
                (is - want).abs() <= pad + 1e-9 * want,
                "{what}: {is} ± {pad} is {want}"
            );
        }
    }
}
