//! **A turned part whose walls meet tangent along a parallel comes back
//! as it was built**: a meridian whose arcs run tangent into a taper or
//! into another arc revolves to a cone, torus or sphere tangent to its
//! neighbour along a circle about the shared axis
//! (`geom_brep::coaxial_tangent_circle_by`). Import states that edge as the
//! pair's tangency, and the body that comes back has the built body's
//! census, face kinds and closed-form volume.
//!
//! A cone's carrier goes on through its apex, and its other nappe can meet
//! the torus too: a second crossing, or a second tangency. The edge is the
//! circle its printed curve lies on either way.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;

use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};

use common::arena_census;
use geom::SurfaceKind;
use geom_core::{Point2, Tol, Vec2};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use step_export::{StepOptions, step_string};
use step_import::{
    InterpretationReading, InterpretationRefusal, StepImport, StepImportError, import_step,
};
use sweep::{Revolution, RevolveAxis, revolve};
use topo::AtRestBody;
use topo::test_support::finished;

/// One run of a meridian, in (radius, height).
#[derive(Clone, Copy)]
enum Run {
    /// The segment from this point to the next run's start.
    Line((f64, f64)),
    /// The arc about `.0` of radius `.1`, from angle `.2` to `.3`.
    Arc((f64, f64), f64, f64, f64),
}

impl Run {
    fn start(self) -> (f64, f64) {
        match self {
            Self::Line(p) => p,
            Self::Arc((x, y), r, from, _) => (x + r * from.cos(), y + r * from.sin()),
        }
    }
}

/// The volume the closed meridian `runs`, counterclockwise, sweeps in a
/// full turn: `π∮x²dy`, run by run.
fn swept_volume(runs: &[Run]) -> f64 {
    let next = |i: usize| runs[(i + 1) % runs.len()].start();
    runs.iter()
        .enumerate()
        .map(|(i, run)| match *run {
            Run::Line((x0, y0)) => {
                let (x1, y1) = next(i);
                PI * (x0 * x0 + x0 * x1 + x1 * x1) / 3.0 * (y1 - y0)
            }
            Run::Arc((c, _), r, from, to) => {
                let at = |t: f64| {
                    let (s, k) = t.sin_cos();
                    c * c * s + c * r * (t + s * k) + r * r * (s - s * s * s / 3.0)
                };
                PI * r * (at(to) - at(from))
            }
        })
        .sum()
}

/// `runs` revolved a full turn about the height axis.
fn turned(name: &str, runs: &[Run], tol: Tol) -> AtRestBody<f64> {
    let verts = runs
        .iter()
        .map(|run| {
            let (x, y) = run.start();
            let bulge = match *run {
                Run::Line(_) => 0.0,
                Run::Arc(_, _, from, to) => ((to - from) / 4.0).tan(),
            };
            (Point2::new(x, y), bulge)
        })
        .collect();
    let profile = Profile::new(SketchPlane::xy(), vec![bulge_loop(verts)])
        .validate(tol)
        .unwrap_or_else(|e| panic!("{name}: the profile: {e:?}"));
    let axis = RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    let built = revolve(&profile, axis, Revolution::Full, tol)
        .unwrap_or_else(|e| panic!("{name}: the revolve: {e:?}"))
        .body
        .into_body();
    finished(name, built, tol)
}

fn export(name: &str, body: &AtRestBody<f64>, tol: Tol) -> String {
    step_string(
        body,
        &StepOptions {
            product_name: name.to_owned(),
            ..StepOptions::default()
        },
        tol,
    )
    .unwrap_or_else(|e| panic!("{name}: export: {e:?}"))
}

fn kinds(body: &AtRestBody<f64>) -> Vec<SurfaceKind> {
    let mut kinds: Vec<_> = body
        .faces()
        .map(|(f, _)| body.face_surface(f).unwrap().kind())
        .collect();
    kinds.sort_by_key(|k| k.name());
    kinds
}

/// Every turned part here, by name, with the two kinds that meet tangent.
fn parts() -> Vec<(&'static str, [SurfaceKind; 2], Vec<Run>)> {
    use Run::{Arc, Line};
    use SurfaceKind::{Cone, Sphere, Torus};
    // The point `f` off `at` along `toward`.
    let off =
        |at: (f64, f64), f: f64, toward: f64| (at.0 + f * toward.cos(), at.1 + f * toward.sin());
    let taper_fillet = off((0.5, 0.5), 0.3, FRAC_PI_4);
    // Inside the arc about (0.6, 0.5) of radius 0.4, at 45°.
    let inner = off((0.6, 0.5), 0.2, FRAC_PI_4);
    // A cone of half-angle 20° under a ball of radius 0.2 about (0, 1).
    let nose = 20.0_f64.to_radians();
    let on_nose = (0.2 * nose.cos(), 1.0 + 0.2 * nose.sin());
    // A cone of half-angle 80°, its apex at the origin and opening upward,
    // touching the tube R = 1, r = 0.3 at its top: the nappe opening
    // downward crosses that tube.
    let dish = 80.0_f64.to_radians();
    let dish_touch = FRAC_PI_2 + (FRAC_PI_2 - dish);
    let dish_center = (1.0, -(0.3 - dish.cos()) / dish.sin());
    // A double cone about the tube's own centre height: both nappes touch
    // it, one at its top and one at its bottom.
    let wedge = 0.3_f64.acos();
    let bore = (0.4, 0.4 / wedge.tan());
    vec![
        (
            "a taper filleted into a neck",
            [Cone, Torus],
            vec![
                Line((0.0, 0.0)),
                Line((1.0, 0.0)),
                // Clockwise, about a centre outside the neck.
                Arc(taper_fillet, 0.3, 5.0 * FRAC_PI_4, PI),
                Line((taper_fillet.0 - 0.3, taper_fillet.1)),
                Line((taper_fillet.0 - 0.3, taper_fillet.1 + 0.3)),
                Line((0.0, taper_fillet.1 + 0.3)),
            ],
        ),
        (
            "two arcs that turn against each other",
            [Torus, Torus],
            vec![
                Line((0.0, 0.0)),
                Line((1.0, 0.0)),
                Arc((0.7, 0.5), 0.3, 0.0, FRAC_PI_2),
                Arc((0.7, 1.1), 0.3, 3.0 * FRAC_PI_2, PI),
                Line((0.4, 1.1)),
                Line((0.0, 1.1)),
            ],
        ),
        (
            "two arcs that turn one way",
            [Torus, Torus],
            vec![
                Line((0.0, 0.0)),
                Line((1.0, 0.0)),
                Arc((0.6, 0.5), 0.4, 0.0, FRAC_PI_4),
                Arc(inner, 0.2, FRAC_PI_4, FRAC_PI_2),
                Line((inner.0, inner.1 + 0.2)),
                Line((0.0, inner.1 + 0.2)),
            ],
        ),
        (
            "a taper with a ball nose",
            [Cone, Sphere],
            vec![
                Line((0.0, 0.0)),
                Line((on_nose.0 + on_nose.1 * nose.tan(), 0.0)),
                Arc((0.0, 1.0), 0.2, nose, FRAC_PI_2),
                Line((0.0, 1.2)),
            ],
        ),
        (
            "a dish whose cone's other nappe crosses its rim's torus",
            [Cone, Torus],
            vec![
                Line((0.0, -0.8)),
                Line((1.3, -0.8)),
                Arc(dish_center, 0.3, 0.0, dish_touch),
                Line(off(dish_center, 0.3, dish_touch)),
                Line((0.0, 0.0)),
            ],
        ),
        ("a Klein bottle's bulb", [Cone, Torus], bulb()),
        (
            "a wedge ring whose rim both nappes touch",
            [Cone, Torus],
            vec![
                Line((bore.0, -bore.1)),
                Arc((1.0, 0.0), 0.3, wedge - PI, PI - wedge),
                Line(off((1.0, 0.0), 0.3, PI - wedge)),
                Line(bore),
            ],
        ),
    ]
}

/// The meridian of `demos/tour/src/klein.rs`'s bulb: a wall 0.05 thick
/// down its neck, flared at 30°, turned back on itself round a wide rim
/// and up a straight tube, each joint tangent.
fn bulb() -> Vec<Run> {
    use Run::{Arc, Line};
    let (tube, half, neck_top, flare, rim) = (0.25, 0.025, 3.0, PI / 6.0, 0.8);
    let (sa, ca) = flare.sin_cos();
    let run = rim * (1.0 + ca);
    let rim_center = (tube + rim, 2.5 - run * ca / sa - rim * sa);
    // The blend's centre stands its radius off the flare, on the side away
    // from the axis, as the rim's stands off it on the near side.
    let along = rim_center.0 * ca + rim_center.1 * sa + rim + 0.3;
    let blend_x = tube + 0.3;
    let blend = (blend_x, (along - blend_x * ca) / sa);
    let on = |c: (f64, f64), r: f64, t: f64| (c.0 + r * t.cos(), c.1 + r * t.sin());
    vec![
        Line((tube - half, neck_top)),
        Arc(blend, 0.3 + half, PI, PI + flare),
        Line(on(blend, 0.3 + half, PI + flare)),
        Arc(rim_center, rim - half, flare, -PI),
        Line((tube + half, rim_center.1)),
        Line((tube + half, 0.6)),
        Line((tube - half, 0.6)),
        Arc(rim_center, rim + half, -PI, flare),
        Line(on(rim_center, rim + half, flare)),
        Arc(blend, 0.3 - half, PI + flare, PI),
        Line((tube + half, blend.1)),
        Line((tube + half, neck_top)),
    ]
}

/// The part `name` comes back with its census, its faces' kinds and its
/// closed form, and passes tier 3.
fn imports_as_built(name: &str) {
    let tol = Tol::witness();
    let (_, tangent, runs) = parts()
        .into_iter()
        .find(|(part, ..)| *part == name)
        .expect("a part of the table");
    let want = swept_volume(&runs);
    let built = turned(name, &runs, tol);
    for kind in tangent {
        assert!(kinds(&built).contains(&kind), "{name}: a {}", kind.name());
    }
    let text = export(name, &built, tol);
    let back = match import_step(&text, &common::own_import_options(), tol) {
        Ok(StepImport::Solid { body, .. }) => body,
        Ok(other) => panic!("{name}: imported as something other than a solid: {other:?}"),
        Err(e) => panic!("{name}: import: {}", e.render()),
    };
    assert_eq!(arena_census(&back), arena_census(&built), "{name}: census");
    assert_eq!(kinds(&back), kinds(&built), "{name}: the faces' kinds");
    assert_eq!(
        topo::validate_geometric(&back, tol),
        Ok(()),
        "{name}: tier 3"
    );
    for (which, body) in [("built", &built), ("imported", &back)] {
        let got = topo::test_support::pinned_volume(name, body, tol).volume;
        assert!(
            (got - want).abs() <= 1e-9 * want,
            "{name}: the {which} volume {got} against the closed form {want}"
        );
    }
}

#[test]
fn a_taper_filleted_into_a_neck_imports_as_built() {
    imports_as_built("a taper filleted into a neck");
}

#[test]
fn two_arcs_that_turn_against_each_other_import_as_built() {
    imports_as_built("two arcs that turn against each other");
}

#[test]
fn two_arcs_that_turn_one_way_import_as_built() {
    imports_as_built("two arcs that turn one way");
}

#[test]
fn a_taper_with_a_ball_nose_imports_as_built() {
    imports_as_built("a taper with a ball nose");
}

#[test]
fn the_klein_bottles_bulb_imports_as_built() {
    imports_as_built("a Klein bottle's bulb");
}

/// The cone's other nappe crosses the torus its near nappe touches.
#[test]
fn a_dish_whose_other_nappe_crosses_its_rim_imports_as_built() {
    imports_as_built("a dish whose cone's other nappe crosses its rim's torus");
}

/// One torus and one double cone, tangent along two circles: each edge is
/// carried on its own.
#[test]
fn a_wedge_ring_both_nappes_touch_imports_as_built() {
    imports_as_built("a wedge ring whose rim both nappes touch");
}

/// `text` with the tube radius of its torus `of`, counted from 0, moved.
fn tube_moved(text: &str, of: usize, by: f64) -> String {
    let (at, _) = text
        .match_indices("TOROIDAL_SURFACE(")
        .nth(of)
        .expect("a torus of the file");
    let end = at + text[at..].find(')').expect("the torus's arguments end");
    let radius = text[..end].rfind(',').expect("the tube radius is last") + 1;
    let stated: f64 = text[radius..end].trim().parse().expect("a tube radius");
    format!("{}{:?}{}", &text[..radius], stated + by, &text[end..])
}

/// **Two arcs of almost one radius miss by what the file is out, and no
/// more**: a smaller arc run tangent into a larger one that turns the same
/// way, either torus's tube radius then moved. Within the zero band the
/// part imports, however near the two radii are; in the band's gap it
/// refuses, stating the miss itself.
#[test]
fn two_nested_arcs_miss_by_no_more_than_the_file_is_out() {
    use Run::{Arc, Line};
    let tol = Tol::witness();
    let (s, c) = FRAC_PI_4.sin_cos();
    for thinner in [0.2, 0.002] {
        let name = format!("two arcs, {thinner} apart");
        let inner = (0.6 + thinner * c, 0.5 + thinner * s);
        let small = 0.4 - thinner;
        let runs = [
            Line((0.0, 0.0)),
            Line((1.0, 0.0)),
            Arc((0.6, 0.5), 0.4, 0.0, FRAC_PI_4),
            Arc(inner, small, FRAC_PI_4, FRAC_PI_2),
            Line((inner.0, inner.1 + small)),
            Line((0.0, inner.1 + small)),
        ];
        let text = export(&name, &turned(&name, &runs, tol), tol);
        for of in [0, 1] {
            for widths in [0.2, -0.5, 3.0] {
                let by = widths * tol.eps();
                let moved = tube_moved(&text, of, by);
                let got = import_step(&moved, &common::own_import_options(), tol);
                let what = format!("{name}, torus {of} moved {by:e}");
                if widths < 1.0 {
                    assert!(got.is_ok(), "{what}: imports, got {:?}", got.map(|_| ()));
                    continue;
                }
                let Err(StepImportError::Interpretation {
                    refusal: InterpretationRefusal::SectionInBand { length, .. },
                    ..
                }) = &got
                else {
                    panic!("{what}: in band, got {:?}", got.map(|_| ()));
                };
                assert!(
                    (length - by.abs()).abs() < 1e-2 * by.abs(),
                    "{what}: the miss stated is {length:e}"
                );
            }
        }
    }
}

/// **A pair the file states tangent and its own numbers leave short of it
/// refuses typed**: the taper's fillet, its torus's tube radius moved
/// either way. In the band the section is undecided at the distance it was
/// moved, and past it the two surfaces cross or part, which the printed edge misses.
#[test]
fn a_fillet_that_misses_its_taper_by_a_hair_refuses_typed() {
    let tol = Tol::witness();
    let name = "a taper filleted into a neck";
    let (_, _, runs) = parts()
        .into_iter()
        .find(|(part, ..)| *part == name)
        .expect("a part of the table");
    let text = export(name, &turned(name, &runs, tol), tol);
    for widths in [3.0, -3.0, 1e3, -1e3] {
        let moved = tube_moved(&text, 0, widths * tol.eps());
        let got = import_step(&moved, &common::own_import_options(), tol).map(|_| "a body");
        let Err(StepImportError::Interpretation { refusal, .. }) = &got else {
            panic!("{widths} band widths off: refuses to read the edge, got {got:?}");
        };
        let off = widths.abs() * tol.eps();
        assert!(
            match refusal {
                InterpretationRefusal::SectionInBand {
                    reading, length, ..
                } =>
                    widths.abs() < 10.0
                        && *reading == InterpretationReading::EdgeSection
                        && (length - off).abs() < 1e-2 * off,
                InterpretationRefusal::EvidenceMiss { reading, .. } =>
                    widths.abs() > 10.0 && *reading == InterpretationReading::EdgeOnDescription,
                _ => false,
            },
            "{widths} band widths off: {refusal:?}"
        );
    }
}

/// **A pair tangent at the file's uncertainty and apart at the run's
/// refuses, and says so**: the same fillet out by a hundred ε, in a file
/// that states an uncertainty of a thousand. The file does not say that the
/// two part, and the run has no circle to carry the edge on.
#[test]
fn a_fillet_tangent_in_the_file_and_apart_in_the_run_refuses() {
    let tol = Tol::witness();
    let name = "a taper filleted into a neck";
    let (_, _, runs) = parts()
        .into_iter()
        .find(|(part, ..)| *part == name)
        .expect("a part of the table");
    let options = StepOptions {
        product_name: name.to_owned(),
        uncertainty_m: Some(1e3 * tol.eps()),
        ..StepOptions::default()
    };
    let text = step_string(&turned(name, &runs, tol), &options, tol)
        .unwrap_or_else(|e| panic!("export: {e:?}"));
    for widths in [100.0, -100.0] {
        let moved = tube_moved(&text, 0, widths * tol.eps());
        let got = import_step(&moved, &common::own_import_options(), tol).map(|_| "a body");
        assert!(
            matches!(&got, Err(StepImportError::NotYetSupported { what, .. })
                if what.contains("tangent at the file's band and")),
            "{widths} ε off: {got:?}"
        );
    }
}
