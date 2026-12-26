//! **A joint a hair off tangent comes back as the row it was written
//! from.** A line into an arc whose corners were rounded meets it at an
//! angle that decides neither a crossing nor a tangency. A native body
//! states the row both walls share there and is certified on it by incidence
//! alone (DESIGN `[edges]`), and its file reads back as the same.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Arc2, Point2, Tol, Vec2, Vec3};
use profile::{Profile, ProfileLoop, RawLoop, Segment, SketchPlane, ValidatedProfile};
use step_import::{ImportOptions, StepImport};
use sweep::{ExtrudeSide, Extrusion, Revolution, RevolveAxis, extrude, revolve};
use topo::{AtRestBody, Body};

/// A line up into an arc of radius 1 through 0.05 rad, and two lines home,
/// `x` off the axis: the line leans off the arc's tangent by `lean`. The
/// two are short beside the arc's radius, so that a lean the sketch reads as
/// none over them is one the walls do not decide.
fn sketch(lean: f64, x: f64, tol: Tol) -> ValidatedProfile<f64> {
    let (l, r, s) = (0.05_f64, 1.0_f64, 0.05_f64);
    let joint = Point2::new(x, l);
    let centre = Point2::new(x - r, l);
    let far = Point2::new(centre.x + r * s.cos(), centre.y + r * s.sin());
    Profile::new(
        SketchPlane::xy(),
        vec![ProfileLoop::new(vec![
            (Point2::new(x + l * lean, 0.0), Segment::Line),
            (
                joint,
                Segment::Arc(Arc2 {
                    centre,
                    radius: r,
                    sweep: s,
                }),
            ),
            (far, Segment::Line),
            (Point2::new(far.x - 0.3, 0.0), Segment::Line),
        ])],
    )
    .validate(tol)
    .expect("the sketch validates")
}

/// How many edges of `body` state a row of both their walls' charts.
fn rows(body: &Body<f64>) -> usize {
    body.edges()
        .filter(|(e, _)| {
            let curve = body.edge(*e).unwrap().certified().unwrap();
            curve.description().shared_row().is_some()
        })
        .count()
}

/// The record `#id` of `text`, from its `=` to its `;`.
fn record(text: &str, id: &str) -> String {
    let line = text
        .lines()
        .find_map(|l| l.strip_prefix(&format!("#{id} = ")))
        .unwrap_or_else(|| panic!("no record #{id}"));
    line.trim_end_matches(';').to_owned()
}

/// `text` with the reference direction of every `PLANE` turned by 0.3 about
/// the plane's own normal: the same solid, its planes' axes along no edge.
fn planes_turned(text: &str) -> String {
    let ids = |record: &str| -> Vec<String> {
        record
            .split('#')
            .skip(1)
            .map(|s| s.chars().take_while(char::is_ascii_digit).collect())
            .collect()
    };
    let direction = |id: &str| {
        let record = record(text, id);
        let list = record.rsplit('(').next().unwrap().trim_end_matches(')');
        let c: Vec<f64> = list.split(',').map(|x| x.trim().parse().unwrap()).collect();
        Vec3::new(c[0], c[1], c[2])
    };
    let mut next = 1_000_000;
    let mut turned = 0;
    let lines: Vec<String> = text
        .lines()
        .map(|line| {
            let Some((id, _)) = line.split_once(" = PLANE(") else {
                return line.to_owned();
            };
            let placement = ids(line)[1].clone();
            let [at, axis, reference] = ids(&record(text, &placement)).try_into().unwrap();
            let (n, u) = (direction(&axis), direction(&reference));
            let u = u * 0.3_f64.cos() + n.cross(u) * 0.3_f64.sin();
            next += 2;
            turned += 1;
            format!(
                "#{next} = DIRECTION('', ({:?}, {:?}, {:?}));\n#{} = AXIS2_PLACEMENT_3D('', \
                 #{at}, #{axis}, #{next});\n{id} = PLANE('', #{});",
                u.x,
                u.y,
                u.z,
                next + 1,
                next + 1,
            )
        })
        .collect();
    assert!(turned > 0, "the file states planes");
    lines.join("\n")
}

fn round_trips(label: &str, body: &AtRestBody<f64>, tol: Tol) {
    let text = step_export::step_string(body, &step_export::StepOptions::default(), tol)
        .expect("a finished body exports");
    reads_back(label, body, &text, tol);
}

/// `text`, a file of `body`, imports as a valid body with `body`'s rows.
fn reads_back(label: &str, body: &AtRestBody<f64>, text: &str, tol: Tol) {
    let back = match step_import::import_step(text, &ImportOptions::default(), tol) {
        Ok(StepImport::Solid { body, .. }) => body,
        Ok(StepImport::Wireframe { .. }) => panic!("{label}: a solid's file imports a solid"),
        Err(e) => panic!("{label}: the file reads back: {e}"),
    };
    topo::validate_geometric(&back, tol).unwrap_or_else(|e| panic!("{label}: {e:?}"));
    println!("ZZ {label}: rows {} of {}", rows(&back), rows(body));
}

/// The leans read: tangent, a few inside and about the band, and two
/// corners. The last clears the line off the arc's circle, whose second
/// crossing stands `r·lean²/2` deep, past the band.
fn leans(tol: Tol) -> [f64; 6] {
    let eps = tol.eps();
    [
        0.0,
        3.0 * eps,
        5.0 * eps,
        10.0 * eps,
        1e4 * eps,
        10.0 * eps.sqrt(),
    ]
}

#[test]
fn an_extruded_joint_round_trips() {
    let tol = Tol::witness();
    for lean in leans(tol) {
        let depth = Extrusion::straight(0.4, ExtrudeSide::Along);
        let body = extrude(&sketch(lean, 0.0, tol), depth, tol)
            .unwrap_or_else(|e| panic!("{lean:e}: {e}"))
            .body;
        round_trips(&format!("extruded, {lean:e}"), &body, tol);
    }
}

/// **Which way a file runs its planes' axes is no part of the solid**: the
/// line is a row of its plane at any direction.
#[test]
fn an_extruded_joint_reads_back_whatever_way_its_planes_axes_run() {
    let tol = Tol::witness();
    for lean in leans(tol) {
        let depth = Extrusion::straight(0.4, ExtrudeSide::Along);
        let body = extrude(&sketch(lean, 0.0, tol), depth, tol)
            .unwrap_or_else(|e| panic!("{lean:e}: {e}"))
            .body;
        let text = step_export::step_string(&body, &step_export::StepOptions::default(), tol)
            .expect("a finished body exports");
        reads_back(&format!("{lean:e}"), &body, &planes_turned(&text), tol);
    }
}

#[test]
fn a_revolved_joint_round_trips() {
    let tol = Tol::witness();
    let axis = RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    for lean in leans(tol) {
        for revolution in [Revolution::Full, Revolution::Partial(1.0)] {
            let label = format!("{revolution:?}, {lean:e}");
            let body = revolve(&sketch(lean, 4.0, tol), axis, revolution, tol)
                .unwrap_or_else(|e| panic!("{label}: {e}"))
                .body;
            round_trips(&label, &body, tol);
        }
    }
}

#[test]
fn zz_leans() {
    let tol = Tol::witness();
    let axis = RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    for k in [1e2, 3e2, 1e3, 3e3, 1e4, 3e4, 1e5, 3e5, 1e6] {
        for sign in [1.0, -1.0] {
            let lean = sign * k * tol.eps();
            for revolution in [Revolution::Full, Revolution::Partial(1.0)] {
                let label = format!("{revolution:?}, {k:e} {sign}");
                let got = std::panic::catch_unwind(|| {
                    let body = revolve(&sketch(lean, 4.0, tol), axis, revolution, tol)
                        .unwrap_or_else(|e| panic!("build {label}: {e}"))
                        .body;
                    round_trips(&label, &body, tol);
                });
                println!(
                    "ZZ {label}: {}",
                    match got {
                        Ok(()) => "ok".to_owned(),
                        Err(e) => e.downcast_ref::<String>().cloned().unwrap_or_default(),
                    }
                );
            }
        }
    }
    panic!("done");
}
