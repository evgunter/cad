//! **A corner of four planes, three of which share a line, is where the
//! fourth crosses it**: two wedges of different angle stacked on one corner
//! line, and turned off the axes. Printed to 8 digits the three no longer
//! share the line exactly, and two of them cross metres away along it. That
//! crossing is not the corner, and the file is not refused for it.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use step_import::{ImportOptions, StepImport, import_step};
use sweep::test_support as ts;
use topo::{AtRestBody, BooleanResult};

use crate::common::step_text::rounded;
use crate::common::{arena_census, at_rest};

fn tol() -> Tol {
    Tol::witness()
}

/// The turn the wedges stand at.
fn turn(by: f64) -> Affine3<f64> {
    Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.3, 1.0, -0.4), by)
}

/// A wedge of the angle `lower` and one of `upper` on it, each 1 high and
/// with sides of 2, on one corner line and one wall, [`turn`]ed.
fn wedges(lower: f64, upper: f64, by: f64) -> AtRestBody<f64> {
    let wedge = |angle: f64, z: f64| {
        let (s, c) = angle.sin_cos();
        let corners = [(0.0, 0.0), (2.0, 0.0), (2.0 * c, 2.0 * s)];
        let corners = corners.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec();
        at_rest(&ts::prism_at(corners, z, 1.0, tol()))
    };
    let both = topo::union(&wedge(lower, 0.0), &wedge(upper, 1.0), tol()).unwrap();
    let BooleanResult::Body(both) = both else {
        panic!("two wedges make one body");
    };
    let turn = geom_core::test_support::rigid(&turn(by), tol());
    at_rest(&topo::transform_rigid(&at_rest(&both.body), &turn).unwrap())
}

fn exported(body: &AtRestBody<f64>) -> String {
    step_export::step_string(body, &step_export::StepOptions::default(), tol()).unwrap()
}

/// `text` as a tool that prints 8 digits, and declares 1e-6, prints it.
fn to_8_digits(text: &str) -> String {
    let text = rounded(text, 8);
    let declares = "UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(";
    let from = text.find(declares).unwrap() + declares.len();
    let to = from + text[from..].find(')').unwrap();
    format!("{}1.0E-6{}", &text[..from], &text[to..])
}

fn read(text: &str) -> Result<AtRestBody<f64>, String> {
    match import_step(text, &ImportOptions::default(), tol()) {
        Ok(StepImport::Solid { body, .. }) => Ok(body),
        Ok(other) => panic!("one solid: {other:?}"),
        Err(e) => Err(e.render()),
    }
}

/// At full print each body reads back. At 8 digits it reads where the run's ε
/// is no finer than the print. Where it is finer the four planes have no one
/// point at ε, and the refusal is of an edge that ends there
/// (`a-corner-of-four-faces-printed-coarser-than-eps-has-no-point`): its words
/// are not held, but it does not say that the file misses itself by metres.
#[test]
fn a_corner_on_a_line_three_faces_share_reads_back() {
    for (lower, upper, by) in [(0.67, 1.19, 0.71), (0.74, 1.28, 1.02), (1.09, 1.73, 2.57)] {
        let what = format!("wedges of {lower} and {upper} turned by {by}");
        let native = wedges(lower, upper, by);
        let volume = 2.0 * (f64::sin(lower) + f64::sin(upper));
        let text = exported(&native);
        let same = |text: &str, within: f64| -> Result<(), String> {
            let body = read(text)?;
            assert_eq!(arena_census(&body), arena_census(&native), "{what}");
            let got = topo::test_support::pinned_volume(&what, &body, tol()).volume;
            assert!((got - volume).abs() < within, "{what}: {got} for {volume}");
            Ok(())
        };
        same(&text, 1e-9).unwrap_or_else(|e| panic!("{what}, at full print: {e}"));
        let printed = same(&to_8_digits(&text), 1e-5);
        if tol().get().eps >= 1e-6 {
            printed.unwrap_or_else(|e| panic!("{what}, to 8 digits: {e}"));
        } else if let Err(said) = printed {
            assert!(!said.contains("VertexBuilt"), "{what}: {said}");
        }
    }
}

/// **A corner that the file prints elsewhere is still refused**, by how far:
/// it is moved 1 mm along the line that the three planes share, where only
/// the fourth tells.
#[test]
fn a_corner_printed_along_the_line_from_its_place_refuses() {
    let (by, off) = (0.4, 1e-3);
    let text = exported(&wedges(0.6, 1.1, by));
    let along = |z: f64| turn(by).transform_point(Point3::new(0.0, 0.0, z));
    let at = |line: &str| -> Option<Point3<f64>> {
        let (_, listed) = line.split_once("CARTESIAN_POINT('', (")?;
        let listed: Vec<f64> = listed
            .trim_end_matches("));")
            .split(", ")
            .map(|x| x.parse().unwrap())
            .collect();
        Some(Point3::new(listed[0], listed[1], listed[2]))
    };
    let lines: Vec<&str> = text.lines().collect();
    let mut moved = 0;
    let text: Vec<String> = (0..lines.len())
        .map(|i| {
            let of_a_vertex = lines.get(i + 1).is_some_and(|l| l.contains("VERTEX_POINT"));
            match at(lines[i]) {
                Some(p) if of_a_vertex && p.distance(along(1.0)) < 1e-9 => {
                    moved += 1;
                    let p = along(1.0 + off);
                    let id = lines[i].split(' ').next().unwrap();
                    format!(
                        "{id} = CARTESIAN_POINT('', ({:?}, {:?}, {:?}));",
                        p.x, p.y, p.z
                    )
                }
                _ => lines[i].to_owned(),
            }
        })
        .collect();
    assert_eq!(moved, 1, "the corner is stated once");
    let said = read(&text.join("\n")).expect_err("a corner 1 mm off");
    let (_, miss) = said
        .split_once("miss each other by ")
        .unwrap_or_else(|| panic!("{said}"));
    let miss: f64 = miss.split(' ').next().unwrap().parse().unwrap();
    assert!(said.contains("VertexBuilt"), "{said}");
    assert!((miss - off).abs() < 1e-9, "{said}");
}
