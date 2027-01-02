//! **Two bands of one round wall come back with the curve between them**:
//! a cylinder's or a cone's wall that stands as two faces on one surface,
//! whose shared edge is a parallel of it or the section of it by a leaning
//! plane, whole or in arcs (DESIGN `[edges]`, `Chart(ChartCurve)`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom_core::{Point2, RigidMotion, Tol, UnitVec3, Vec2};
use profile::{Profile, ProfileLoop, RawLoop, SketchPlane};
use step_import::{ImportOptions, StepImport, import_step};
use sweep::{Revolution, RevolveAxis, revolve};
use topo::{AtRestBody, BooleanResult};

use crate::common::step_text::{Text, rounded};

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

/// How many edges of `body` two faces of one round surface share along no
/// ruling, each described as a curve of that surface's chart.
fn crossings(what: &str, body: &AtRestBody<f64>) -> usize {
    let mut found = 0;
    for (key, _) in body.edges() {
        let [a, b] = topo::edge_faces(body, key);
        let surface = |f| body.get_face(f).unwrap().surface;
        let curve = body.stored_curve(key).unwrap();
        if a == b || surface(a) != surface(b) || matches!(curve.carrier(), geom::Curve3::Line(_)) {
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

/// `half`, `(ρ, y)`, turned once about `y`, begun at `from` round it.
fn turned(half: &[(f64, f64)], from: f64) -> AtRestBody<f64> {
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
    revolve(&profile, axis, Revolution::Full, tol).unwrap().body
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
            turned(&half, from)
        };
        // Half the wall gone about the circle at y = 0.4, cut along the axis.
        let windowed = |whole: &AtRestBody<f64>| {
            let corners = [(0.0, 0.3), (3.0, 0.3), (3.0, 0.5), (0.0, 0.5)];
            let outline = ProfileLoop::polygon(corners.map(|(x, y)| Point2::new(x, y)));
            let back = SketchPlane::from_frame(
                RigidMotion::world_at(geom_core::Point3::new(0.0, 0.0, -3.0)).unwrap(),
            );
            let hole = Profile::new(back, vec![outline]).validate(tol).unwrap();
            let through = sweep::Extrusion::Distance {
                depth: 6.0,
                side: sweep::ExtrudeSide::Along,
                slide: None,
            };
            let tool = sweep::extrude(&hole, through, tol).unwrap().body;
            body("a window", topo::subtract(whole, &tool, tol))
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
            let cut = windowed(&stacked);
            let cases = [("whole", stacked, Some(whole)), ("windowed", cut, None)];
            for (state, native, circles) in cases {
                let what = format!("{kind}, {seams}, {state}");
                there_and_back(&what, &native, circles, 0.0);
            }
        }
    }
}

/// The extrusion of `corners`, in the plane `z = −9`, to `z = 9`.
fn bar(corners: &[(f64, f64)]) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let outline = ProfileLoop::polygon(corners.iter().map(|&(x, y)| Point2::new(x, y)));
    let back = SketchPlane::from_frame(
        RigidMotion::world_at(geom_core::Point3::new(0.0, 0.0, -9.0)).unwrap(),
    );
    let through = sweep::Extrusion::Distance {
        depth: 18.0,
        side: sweep::ExtrudeSide::Along,
        slide: None,
    };
    let profile = Profile::new(back, vec![outline]).validate(tol).unwrap();
    sweep::extrude(&profile, through, tol).unwrap().body
}

/// A tube `0 ≤ y ≤ 2` of walls `0.3 + slope y` and `0.6 + slope y`, cut
/// through its middle by a plane leaning `lean` and united again.
fn slant_cut_tube(what: &str, slope: f64, lean: f64) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let tube = turned(
        &[
            (0.3, 0.0),
            (0.6, 0.0),
            (0.6 + 2.0 * slope, 2.0),
            (0.3 + 2.0 * slope, 2.0),
        ],
        0.0,
    );
    let (s, c) = lean.sin_cos();
    let above = [(-9.0, 0.0), (9.0, 0.0), (9.0, 9.0), (-9.0, 9.0)]
        .map(|(x, y)| (c * x - s * y, 1.0 + s * x + c * y));
    let tool = bar(&above);
    let below = body(what, topo::subtract(&tube, &tool, tol));
    let above = body(what, topo::intersect(&tube, &tool, tol));
    body(what, topo::union(&below, &above, tol))
}

/// The slant cuts: an ellipse on a cylinder and on a cone, and a hyperbola
/// on a cone, by the wall's slope and the cut's lean.
const SLANTS: [(&str, f64, f64); 5] = [
    ("cylinder", 0.0, 0.05),
    ("cylinder", 0.0, 1.0),
    ("cone in an ellipse", 0.25, 1.0),
    ("steep cone in an ellipse", 1.0, 0.7),
    ("steep cone in a hyperbola", 1.0, 1.0),
];

/// Bodies of ours whose bands meet in a plane section of their wall, whole
/// and in the arcs that a window leaves.
#[test]
fn a_wall_of_ours_cut_on_a_slant_round_trips() {
    // Pinned red at every row since SECTARMS PR 12075 (a closed wall's seam crossed
    // is joined): the steep cone cut in a hyperbola prints its second trip differently
    // from its first, past the row's strays (`work/sectarms/a-steep-cone-cut-in-a-hyperbola-prints-another-second-trip-since-pr-12075.md`).
    test_utils::pinned_red::row(
        Tol::witness().eps(),
        &test_utils::pinned_red::every_row(),
        "a wall of ours cut on a slant",
        &["steep cone in a hyperbola: its second trip prints what its first did"],
        a_wall_of_ours_cut_on_a_slant_round_trips_row,
    );
}

/// The row [`a_wall_of_ours_cut_on_a_slant_round_trips`] runs, under its pin.
fn a_wall_of_ours_cut_on_a_slant_round_trips_row() {
    // The kernel builds the section again from the printed plane at each
    // trip, which settles within a few: a hyperbola's controls are the last
    // to, by 3e-14.
    let strays = 1e-13;
    for (kind, slope, lean) in SLANTS {
        let whole = slant_cut_tube(kind, slope, lean);
        there_and_back(kind, &whole, None, strays);
        // The steep cone's window is a row of its own, below.
        if kind.ends_with("hyperbola") {
            continue;
        }
        there_and_back(
            &format!("{kind}, windowed"),
            &windowed(kind, &whole),
            None,
            strays,
        );
    }
}

/// `whole`, a tube of [`SLANTS`], less a window across its cut.
fn windowed(kind: &str, whole: &AtRestBody<f64>) -> AtRestBody<f64> {
    let window = bar(&[(0.0, 0.8), (3.0, 0.8), (3.0, 1.2), (0.0, 1.2)]);
    body(kind, topo::subtract(whole, &window, Tol::witness()))
}

/// **A cone cut in a hyperbola and then slotted comes back.** The slot leaves
/// pieces of the hyperbola, each printed as an edge on the whole of it, and
/// whether the cone's apex lies in the face is read off the pieces. One trip:
/// a second prints otherwise, as the cone's does before the slot
/// (`a-steep-cone-cut-in-a-hyperbola-prints-another-second-trip-since-pr-12075`).
#[test]
fn a_cone_cut_in_a_hyperbola_and_slotted_comes_back() {
    let (kind, slope, lean) = SLANTS[4];
    let cut = windowed(kind, &slant_cut_tube(kind, slope, lean));
    // At 1e-6 the winding of one face is still not stated
    // (`work/importgate/a-cone-cut-by-a-slot-whose-face-turns-half-round-on-a-hyperbola-refuses-its-winding.md`).
    test_utils::pinned_red::row(
        Tol::witness().eps(),
        &[1e-6],
        "a slotted cone",
        &["boundary's winding about the surface axis its own geometry cannot state"],
        || {
            there("a slotted cone", &cut, None);
        },
    );
}

/// The list of what stands between `open` and the next `)` in `line`.
fn listed<'a>(line: &'a str, open: &str) -> Vec<&'a str> {
    let from = line.find(open).unwrap() + open.len();
    let to = from + line[from..].find(')').unwrap();
    line[from..to].split(',').map(str::trim).collect()
}

/// The homogeneous quadratic of blossom `f` over `over`, a conic's arc, as a
/// rational spline of [`SPANS`] spans with its controls moved by `waves`: its
/// points and weights, and its knots inside `over`.
fn conic_in_spans(
    f: impl Fn(f64, f64) -> [f64; 4],
    (from, to): (f64, f64),
    waves: &[(usize, [f64; 3])],
) -> (Vec<[f64; 3]>, Vec<f64>, Vec<f64>) {
    let at = |i: usize| match i {
        0 => from,
        SPANS => to,
        i => from + (to - from) * i as f64 / SPANS as f64,
    };
    let lifted: Vec<[f64; 4]> = (0..SPANS + 2)
        .map(|i| f(at(i.saturating_sub(1)), at(i.min(SPANS))))
        .collect();
    let mut points: Vec<[f64; 3]> = lifted
        .iter()
        .map(|&[x, y, z, w]| [x / w, y / w, z / w])
        .collect();
    for &(i, by) in waves {
        for (x, by) in points[i].iter_mut().zip(by) {
            *x += by;
        }
    }
    let weights = lifted.iter().map(|c| c[3]).collect();
    (points, weights, (1..SPANS).map(at).collect())
}

/// How many spans a conic is printed in ([`conic_in_spans`]).
const SPANS: usize = 16;

/// The rational quadratic of [`conic_in_spans`], its points at `refs`.
fn rational_quadratic(
    refs: &[usize],
    weights: &[f64],
    (from, to): (f64, f64),
    inner: &[f64],
) -> String {
    let list = |of: &[f64]| {
        let of: Vec<String> = of.iter().map(|x| format!("{x:?}")).collect();
        of.join(",")
    };
    let ones = "1,".repeat(inner.len());
    format!(
        "( BOUNDED_CURVE() B_SPLINE_CURVE(2,({}),.UNSPECIFIED.,.U.,.U.) \
         B_SPLINE_CURVE_WITH_KNOTS((3,{ones}3),({from:?},{},{to:?}),.UNSPECIFIED.) CURVE() \
         GEOMETRIC_REPRESENTATION_ITEM() RATIONAL_B_SPLINE_CURVE(({})) \
         REPRESENTATION_ITEM('') )",
        crate::common::step_text::refs(refs),
        list(inner),
        list(weights),
    )
}

/// `text` with each of its hyperbolas, a rational quadratic spline between
/// its edge's vertices, printed as one arc of the same hyperbola that runs on
/// past both by `over` metres of the curve, or by 2% of its parameter where
/// that is `None`, one of its middle controls moved by `wave`. How many it
/// printed so.
fn hyperbolas_run_past_their_edges(
    text: &str,
    over: Option<f64>,
    wave: [f64; 3],
) -> (String, usize) {
    let mut next = text.matches("\n#").count() + 1;
    let (mut added, mut out, mut found) = (String::new(), String::new(), 0);
    let point = |id: &str| -> [f64; 3] {
        let at = format!("\n{id} = CARTESIAN_POINT('', (");
        let xyz: Vec<f64> = listed(text, &at)
            .iter()
            .map(|x| x.parse().unwrap())
            .collect();
        xyz.try_into().unwrap()
    };
    let reals = |line: &str, open: &str| -> Vec<f64> {
        listed(line, open)
            .iter()
            .map(|x| x.parse().unwrap())
            .collect()
    };
    for line in text.lines() {
        if !line.contains("RATIONAL_B_SPLINE_CURVE") {
            out += &format!("{line}\n");
            continue;
        }
        let id = line.split(' ').next().unwrap();
        let weights = reals(line, "RATIONAL_B_SPLINE_CURVE((");
        let knots_at = line.find("B_SPLINE_CURVE_WITH_KNOTS((").unwrap();
        let knots = reals(&line[knots_at..], "), (");
        // The homogeneous quadratic, by its blossom `f(u, v)` at the first
        // three controls: `f(a, a)`, `f(a, b)` and `f(b, c)`.
        let lifted: Vec<[f64; 4]> = listed(line, "B_SPLINE_CURVE(2, (")
            .into_iter()
            .zip(&weights)
            .map(|(p, &w)| {
                let [x, y, z] = point(p);
                [w * x, w * y, w * z, w]
            })
            .collect();
        let (a, b, end) = (knots[0], knots[1], knots[knots.len() - 1]);
        let c = knots[2.min(knots.len() - 1)];
        let blossom = |u: f64, v: f64| {
            [0, 1, 2, 3].map(|k| {
                let (one, two) = (
                    (lifted[1][k] - lifted[0][k]) / (b - a),
                    (lifted[2][k] - lifted[1][k]) / (c - a),
                );
                let square = (two - one) / (b - a);
                let slope = one - square * a;
                lifted[0][k] + slope * (u + v - 2.0 * a) + square * (u * v - a * a)
            })
        };
        let last = lifted[lifted.len() - 1];
        for (is, was) in blossom(end, end).into_iter().zip(last) {
            assert!((is - was).abs() < 1e-9, "one quadratic: {is} is {was}");
        }
        // The weight is zero at the parameter 0, so neither end passes it.
        let place = |t: f64| {
            let [x, y, z, w] = blossom(t, t);
            [x / w, y / w, z / w]
        };
        let past = |t: f64, other: f64| {
            let share = if t.abs() < other.abs() { -0.02 } else { 0.02 };
            let step = share * t;
            let Some(over) = over else { return t + step };
            // The curve is straight over so short a run.
            let small = 1e-4 * step;
            let (here, there) = (place(t), place(t + small));
            let ran = here.iter().zip(there).map(|(a, b)| (b - a).powi(2));
            t + small * over / ran.sum::<f64>().sqrt()
        };
        let (from, to) = (past(a, end), past(end, a));
        let waves = [(SPANS / 2, wave)];
        let (points, weights, inner) = conic_in_spans(blossom, (from, to), &waves);
        let refs: Vec<usize> = (next..next + points.len()).collect();
        next += points.len();
        for ([x, y, z], at) in points.into_iter().zip(&refs) {
            added += &format!("#{at} = CARTESIAN_POINT('', ({x:?}, {y:?}, {z:?}));\n");
        }
        let print = rational_quadratic(&refs, &weights, (from, to), &inner);
        out += &format!("{id} = {print};\n");
        found += 1;
    }
    let ends = out.rfind("ENDSEC;").unwrap();
    out.insert_str(ends, &added);
    (out, found)
}

/// A hyperbola between two bands whose printed curve is longer than its edge.
/// It runs on a little way only: the reading of whether the wall's apex lies in
/// a face walks the printed curves whole, before any edge is built, and bridges
/// no wide gap between two of them.
#[test]
fn a_hyperbola_printed_past_its_edge_is_built_between_its_ends() {
    let tol = Tol::witness();
    let what = "a hyperbola printed past its edge";
    let native = slant_cut_tube(what, 1.0, 1.0);
    let options = step_export::StepOptions::default();
    let text = step_export::step_string(&native, &options, tol).unwrap();
    let (past, found) = hyperbolas_run_past_their_edges(&text, None, [0.0; 3]);
    assert_eq!(found, 2, "one on each wall");
    let (body, normalizations) = match import_step(&past, &ImportOptions::default(), tol) {
        Ok(StepImport::Solid {
            body,
            normalizations,
            ..
        }) => (body, normalizations),
        Ok(_) => panic!("{what}: one solid"),
        Err(e) => panic!("{what}: imports: {}", e.render()),
    };
    assert_eq!(crossings(what, &body), 2);
    let ((was, pad), (is, wide)) = (volume(&native), volume(&body));
    assert!(
        (was - is).abs() <= pad + wide + 1e-12 * was,
        "{is} ± {wide} is {was} ± {pad}"
    );
    // The report says how far the edge moved, which is by no more than a
    // nanometre or the run's ε, and not how far its print runs on.
    let finest = tol.get().eps.max(1e-9);
    for entry in &normalizations {
        if let step_import::NormalizationKind::CarrierBuilt { moved_by } = entry.kind {
            assert!(moved_by < finest, "{entry:?}");
        }
    }
    // The same print waving out of its plane between the vertices. A control
    // moved by `d` moves the curve by three quarters of that.
    let uncertainty = 1e-6;
    let options = ImportOptions {
        eps_in: Some(uncertainty),
    };
    let square = [-f64::sin(1.0), f64::cos(1.0), 0.0];
    // However little the print runs on.
    let all = [(0.3, true), (1.5, false), (10.0, false)];
    let two = [(0.0, true), (1.5, false)];
    for (over, strays) in [
        (None, &all[..]),
        (Some(1.5), &two),
        (Some(5.0), &two),
        (Some(10.0), &two),
    ] {
        for &(stray, comes_in) in strays {
            let wave = square.map(|x| x * stray * uncertainty / 0.75);
            let (waving, _) =
                hyperbolas_run_past_their_edges(&text, over.map(|x| x * uncertainty), wave);
            let how = format!("over by {over:?} uncertainties, {stray} out of the plane");
            match import_step(&waving, &options, tol) {
                Ok(_) => assert!(comes_in, "{how}: comes in"),
                Err(e) => {
                    let why = e.render();
                    assert!(
                        !comes_in && why.contains("neither a generator"),
                        "{how}: {why}"
                    );
                }
            }
        }
    }
}

/// The same bodies from files that round.
#[test]
fn a_wall_cut_on_a_slant_comes_in_from_a_file_that_rounds() {
    let tol = Tol::witness();
    for (kind, slope, lean) in SLANTS {
        let native = slant_cut_tube(kind, slope, lean);
        let options = step_export::StepOptions::default();
        let text = step_export::step_string(&native, &options, tol).unwrap();
        for (digits, uncertainty) in [(7, 1e-5), (8, 1e-6)] {
            let what = format!("{kind}, {digits} digits");
            let coarse = rounded(&text, digits);
            let options = ImportOptions {
                eps_in: Some(uncertainty),
            };
            let import = import_step(&coarse, &options, tol);
            let back = match import {
                Ok(StepImport::Solid { body, .. }) => body,
                Ok(_) => panic!("{what}: one solid"),
                Err(e) => panic!("{what}: imports: {}", e.render()),
            };
            assert_eq!(
                crossings(&what, &back),
                crossings(&what, &native),
                "{what}: curves inside one wall"
            );
            let ((was, _), (is, _)) = (volume(&native), volume(&back));
            assert!((was - is).abs() <= 1e-5 * was, "{what}: {is} is {was}");
        }
    }
}

/// The file of `body`.
fn print(what: &str, body: &AtRestBody<f64>) -> String {
    step_export::step_string(body, &step_export::StepOptions::default(), Tol::witness())
        .unwrap_or_else(|e| panic!("{what}: exports: {e:?}"))
}

/// Exports `native` and reads it back: its cells, its volume, and as many
/// curves inside one wall.
fn there(what: &str, native: &AtRestBody<f64>, circles: Option<usize>) -> AtRestBody<f64> {
    let shared = crossings(what, native);
    match circles {
        Some(circles) => assert_eq!(shared, circles, "{what}: the native wall's circles"),
        None => assert!(shared > 0, "{what}: the native wall is two bands"),
    }
    let text = print(what, native);
    let back = import(what, &text);
    assert_eq!(
        crate::common::arena_census(&back),
        crate::common::arena_census(native),
        "{what}: cells"
    );
    assert_eq!(crossings(what, &back), shared, "{what}: circles");
    let ((was, pad), (is, wide)) = (volume(native), volume(&back));
    assert!(
        (was - is).abs() <= pad + wide + 1e-12 * was,
        "{what}: {is} ± {wide} is {was} ± {pad}"
    );
    back
}

/// [`there`], and then once more, the numbers of the second file within
/// `strays` of the first's.
fn there_and_back(what: &str, native: &AtRestBody<f64>, circles: Option<usize>, strays: f64) {
    let again = print(what, &there(what, native, circles));
    let second = print(what, &import(what, &again));
    assert!(
        same_print(&second, &again, strays),
        "{what}: its second trip prints what its first did"
    );
}

/// Whether two files read alike, each number of one within `strays` of the
/// other's.
fn same_print(a: &str, b: &str, strays: f64) -> bool {
    let words = |text: &str| -> Vec<String> {
        text.split([',', '(', ')', ' ', '\n'])
            .map(str::to_owned)
            .collect()
    };
    let (a, b) = (words(a), words(b));
    let near = |x: &str, y: &str| matches!((x.parse::<f64>(), y.parse::<f64>()), (Ok(x), Ok(y)) if (x - y).abs() <= strays);
    a.len() == b.len() && a.iter().zip(&b).all(|(x, y)| x == y || near(x, y))
}

/// How a file states the shaft of [`shaft`].
#[derive(Clone, Copy, Debug, Default)]
struct Spelling {
    /// The lower band's seam, round from the point where the file's curves
    /// begin.
    from: f64,
    /// How far the plane of the curve between the bands leans on the axis,
    /// on a cylinder.
    lean: f64,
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
    /// How far, in mm, the two vertices of the curve between the bands stand
    /// off it along the axis, one above it and one below.
    off: f64,
    /// Each arc of a leaning curve as a rational spline of its own.
    arcs: bool,
    /// On such a print, a control's move, in mm: which, how far out from the
    /// axis, and how far along it.
    wave: Option<(usize, f64, f64)>,
    /// The second arc printed where the first runs.
    swapped: bool,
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
    let (first, second) = (how.from, how.from + how.seam);
    // The height of the curve between the bands.
    let tilt = how.lean.tan();
    let height = |a: f64| 20.0 + 10.0 * tilt * a.cos();
    let (v0, foot) = rim(&mut t, first, 0.0);
    let (v3, top) = rim(&mut t, second, 40.0);
    let v1 = t.vertex(at(first, height(first) + how.off));
    let v2 = if how.seam == 0.0 {
        v1
    } else {
        t.vertex(at(second, height(second) - how.off))
    };
    let middle = if how.spline && how.lean != 0.0 {
        smooth_section(&mut t, radius(20.0), 20.0, tilt, how.downward)
    } else if how.spline {
        nine_point_circle(&mut t, radius(20.0), 20.0, how.downward)
    } else if how.lean != 0.0 {
        let (s, c) = how.lean.sin_cos();
        let side = if how.downward { -1.0 } else { 1.0 };
        let frame = t.frame([0.0, 0.0, 20.0], [-s * side, 0.0, c * side], [c, 0.0, s]);
        t.add(format!("ELLIPSE('',#{frame},{:?},10.)", 10.0 / c))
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
        let mut arc = |a, b, over: (f64, f64)| {
            if how.arcs {
                let print = ellipse_arc(&mut t, tilt, over, how.wave);
                return (t.edge(a, b, print), true);
            }
            (
                if fwd {
                    t.edge(a, b, middle)
                } else {
                    t.edge(b, a, middle)
                },
                fwd,
            )
        };
        let round = if how.swapped {
            (second, first)
        } else {
            (second, first + 2.0 * PI)
        };
        let (first, second) = (arc(v1, v2, (first, second)), arc(v2, v1, round));
        (vec![first, second], vec![second, first])
    };
    let mut seam = |a: usize, b: usize, angle: f64, z: (f64, f64)| {
        let (p, q) = (at(angle, z.0), at(angle, z.1));
        let long = (z.1 - z.0) * (1.0 + taper * taper).sqrt();
        let line = t.line(p, [0, 1, 2].map(|i| (q[i] - p[i]) / long));
        t.edge(a, b, line)
    };
    let lower = seam(v0, v1, first, (0.0, height(first)));
    let upper = seam(v2, v3, second, (height(second), 40.0));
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

/// The arc over the angles `over` of the ellipse that [`shaft`]'s cylinder
/// has in common with the plane climbing `tilt`, on a rational spline, a
/// control of it moved by `wave`.
fn ellipse_arc(
    t: &mut Text,
    tilt: f64,
    (from, to): (f64, f64),
    wave: Option<(usize, f64, f64)>,
) -> usize {
    // By the tangent of half the angle from the arc's middle: `a` runs from
    // `-s` to `s`, and the weight is `1 + a²`.
    let (mid, s) = (0.5 * (from + to), (0.25 * (to - from)).tan());
    let (y, x) = mid.sin_cos();
    let blossom = |a: f64, b: f64| {
        let (c, d, w) = (10.0 * (1.0 - a * b), 10.0 * (a + b), 1.0 + a * b);
        let p = [c * x - d * y, c * y + d * x];
        [p[0], p[1], 20.0 * w + tilt * p[0], w]
    };
    let place = |(i, out, along): (usize, f64, f64)| {
        let at = from + (to - from) * i as f64 / (SPANS + 1) as f64;
        (i, [out * at.cos(), out * at.sin(), along])
    };
    let waves: Vec<_> = wave.map(place).into_iter().collect();
    let (points, weights, inner) = conic_in_spans(blossom, (-s, s), &waves);
    let refs: Vec<usize> = points.into_iter().map(|p| t.point(p)).collect();
    t.add(rational_quadratic(&refs, &weights, (-s, s), &inner))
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

/// The section of the cylinder of radius `r` by the plane through its axis at
/// `z` that climbs `tilt` along `x`, as one smooth cubic spline, which begins and ends on
/// `x` and strays from the ellipse by less than a nanometre.
fn smooth_section(t: &mut Text, r: f64, z: f64, tilt: f64, downward: bool) -> usize {
    const SPANS: usize = 128;
    let side = if downward { -1.0 } else { 1.0 };
    let step = 2.0 * PI / SPANS as f64;
    // Uniform controls on a circle this much wider run through `r` at each knot.
    let wide = r * 6.0 / (4.0 + 2.0 * step.cos());
    let at = |i: f64| {
        let (y, x) = (i * step).sin_cos();
        [wide * x, side * wide * y, z + tilt * wide * x]
    };
    let mix = |of: &[(f64, f64)]| {
        of.iter().fold([0.0; 3], |sum, &(i, part)| {
            let p = at(i);
            [0, 1, 2].map(|k| sum[k] + part * p[k])
        })
    };
    let n = SPANS as f64;
    let (third, sixth) = (1.0 / 3.0, 1.0 / 6.0);
    let mut controls = vec![
        mix(&[(-1.0, sixth), (0.0, 4.0 * sixth), (1.0, sixth)]),
        mix(&[(0.0, 2.0 * third), (1.0, third)]),
    ];
    controls.extend((1..SPANS).map(|i| at(i as f64)));
    controls.push(mix(&[(n, 2.0 * third), (n - 1.0, third)]));
    controls.push(controls[0]);
    let points: Vec<usize> = controls.into_iter().map(|p| t.point(p)).collect();
    let refs = crate::common::step_text::refs(&points);
    let inner = "1,".repeat(SPANS - 1);
    let knots: Vec<String> = (0..=SPANS).map(|i| format!("{i}.")).collect();
    t.add(format!(
        "B_SPLINE_CURVE_WITH_KNOTS('',3,({refs}),.UNSPECIFIED.,.T.,.F.,(4,{inner}4),({}),\
         .UNSPECIFIED.)",
        knots.join(",")
    ))
}

/// The same shaft from files that state it as other tools do.
#[test]
fn a_wall_in_two_bands_comes_in_however_it_is_stated() {
    for taper in [0.0, 0.25] {
        for case in 0..16_u32 {
            let on = |bit: u32| case >> bit & 1 == 1;
            let how = Spelling {
                from: 0.0,
                lean: 0.0,
                seam: if on(0) { 0.7 } else { 0.0 },
                two_records: on(1),
                downward: on(2),
                spline: on(3),
                ..Spelling::default()
            };
            let what = format!("taper {taper}, {how:?}");
            let body = import(&what, &shaft(taper, how));
            let circles = if on(0) { 2 } else { 1 };
            assert_eq!(crossings(&what, &body), circles, "{what}: circles");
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

/// The shaft whose bands meet in an ellipse, stated as other tools state it:
/// split where neither end is the file's curve's own start, so that one arc
/// runs over it, split so close that an arc is a hundredth of its radius,
/// and not split.
#[test]
fn a_wall_cut_on_a_slant_comes_in_however_it_is_stated() {
    for lean in [0.05, 0.6] {
        for (from, seam) in [(0.0, 0.0), (0.4, 0.0), (0.5, 2.0), (1.0, 0.01)] {
            for case in 0..8_u32 {
                let on = |bit: u32| case >> bit & 1 == 1;
                let how = Spelling {
                    from,
                    lean,
                    seam,
                    two_records: on(0),
                    downward: on(1),
                    spline: on(2),
                    ..Spelling::default()
                };
                // A whole closed spline begins where its edge does, and a
                // smooth one takes long to certify.
                let closed_elsewhere = from != 0.0 && seam == 0.0;
                if how.spline && (closed_elsewhere || lean < 0.5 || how.two_records) {
                    continue;
                }
                let what = format!("{how:?}");
                let text = shaft(0.0, how);
                let body = import(&what, &text);
                let curves = if seam == 0.0 { 1 } else { 2 };
                assert_eq!(crossings(&what, &body), curves, "{what}: curves");
                let want = PI * 0.04 * 0.01 * 0.01;
                let (is, pad) = volume(&body);
                assert!(
                    (is - want).abs() <= pad + 1e-9 * want,
                    "{what}: {is} ± {pad} is {want}"
                );
            }
        }
    }
}

/// What import says to `text`, or that it comes in as the shaft's volume.
fn answer(text: &str) -> Result<(), String> {
    match import_step(text, &ImportOptions::default(), Tol::witness()) {
        Ok(StepImport::Solid { body, .. }) => {
            let want = PI * 0.04 * 0.01 * 0.01;
            let (is, pad) = volume(&body);
            assert!((is - want).abs() <= pad + 1e-7 * want, "{is} is {want}");
            assert_eq!(crossings("the shaft", &body), 2, "two arcs");
            Ok(())
        }
        Ok(_) => panic!("one solid"),
        Err(e) => Err(e.render()),
    }
}

/// A print that strays from the wall's section by a plane, of a file that
/// states an uncertainty of 1e-6 mm: it comes in where it strays by less than
/// that, and refuses where it strays by more, out from the wall or along it.
#[test]
fn a_print_off_its_section_refuses() {
    if Tol::witness().get().eps > 1e-9 {
        test_utils::vacuity::stood_down("a stray print", "a run as fine as the file");
        return;
    }
    let shaft = |how: Spelling| {
        shaft(
            0.0,
            Spelling {
                from: 0.5,
                lean: 0.6,
                arcs: true,
                ..how
            },
        )
    };
    // A finer run may not tell how the two arcs of a leaning print lie where
    // they meet, and then refuses the body at rest: the print is no miss.
    let finer = Tol::witness().get().eps < 1e-9;
    // A control moved by `d` moves the curve by three quarters of that.
    for (stray, comes_in) in [
        (0.3e-6, true),
        (1.5e-6, false),
        (1e-5, false),
        (1e-3, false),
    ] {
        for (out, along) in [(stray, 0.0), (0.0, stray / f64::cos(0.6))] {
            let wave = Some((SPANS / 2, out / 0.75, along / 0.75));
            let text = shaft(Spelling {
                seam: 2.0,
                wave,
                ..Spelling::default()
            });
            match answer(&text) {
                Ok(()) => assert!(comes_in, "{wave:?} comes in"),
                Err(why) if comes_in => {
                    assert!(finer && why.contains("invalid at rest"), "{wave:?}: {why}")
                }
                Err(why) => assert!(why.contains("neither a generator"), "{wave:?}: {why}"),
            }
        }
    }
    // The other arc between the same ends.
    let swapped = shaft(Spelling {
        seam: 2.0,
        swapped: true,
        ..Spelling::default()
    });
    assert!(answer(&swapped).is_err());
    // The plane is read off the whole of a short arc: one that strays beside
    // its start, by less than the uncertainty, comes in.
    let stray = shaft(Spelling {
        seam: 0.1,
        wave: Some((2, 0.0, 0.4e-6)),
        ..Spelling::default()
    });
    assert_eq!(answer(&stray), Ok(()));
    // An arc too short for the file to say that it bows fixes no plane, on
    // either side of the band's zero.
    for (seam, bows) in [(5e-4, false), (1.5e-3, false), (0.02, true)] {
        let short = shaft(Spelling {
            seam,
            ..Spelling::default()
        });
        let is = answer(&short);
        assert_eq!(is.is_ok(), bows, "{seam}: {is:?}");
    }
}

/// Two vertices close by on an ellipse, off it by less than the file's
/// uncertainty: the long arc between them comes in as the short one does,
/// though their chord leans on its plane.
#[test]
fn a_long_arc_does_not_lean_with_the_short_one_beside_it() {
    // A finer run holds no vertex this far off its curve, and a coarser one
    // can't part the short arc's ends or say how the two arcs lie there.
    if !(1e-10..1e-8).contains(&Tol::witness().get().eps) {
        test_utils::vacuity::stood_down("vertices off their curve", "a run at 1e-9");
        return;
    }
    for (lean, seam, off) in [
        (1e-3, 1e-4, 0.0),
        (1e-5, 1e-2, 0.0),
        (1e-3, 0.03, 0.3e-6),
        (0.1, 0.03, 0.3e-6),
        (0.5, 0.3, 0.3e-6),
    ] {
        let how = Spelling {
            from: 0.5,
            lean,
            seam,
            off,
            ..Spelling::default()
        };
        assert_eq!(answer(&shaft(0.0, how)), Ok(()), "{how:?}");
    }
}

/// A ball of radius 10 mm in two faces on one sphere, which meet in the circle
/// that a plane leaning on the sphere's axis cuts from it.
#[test]
fn a_ball_in_two_faces_that_meet_in_a_leaning_circle_comes_in() {
    for lean in [0.01, 0.4, 1.2] {
        for height in [0.0, 3.0] {
            let mut t = Text::default();
            let (s, c) = f64::sin_cos(lean);
            let (axis, along) = ([s, 0.0, c], [c, 0.0, -s]);
            let r = f64::sqrt(100.0 - height * height);
            let centre = axis.map(|x| x * height);
            let circle = t.circle(centre, axis, along, r);
            let v = t.vertex([0, 1, 2].map(|i| centre[i] + r * along[i]));
            let edge = t.edge(v, v, circle);
            let frame = t.frame([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
            let ball = t.add(format!("SPHERICAL_SURFACE('',#{frame},10.)"));
            let faces = [true, false].map(|fwd| t.face(ball, &[(edge, fwd)]));
            let what = format!("lean {lean}, height {height}");
            let body = import(&what, &t.solid(&faces, "1.E-6"));
            // The ball's own seam may cut the circle.
            assert!(crossings(&what, &body) > 0, "{what}: circles");
            assert_eq!(body.faces().count(), 2, "{what}: faces");
            let want = 4.0 / 3.0 * PI * 1e-6;
            let (is, pad) = volume(&body);
            assert!(
                (is - want).abs() <= pad + 1e-9 * want,
                "{what}: {is} ± {pad} is {want}"
            );
        }
    }
}
