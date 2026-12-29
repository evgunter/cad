//! **A file's plane or cylinder stated by a point far outside the session
//! box is held at its point nearest the origin** (`crates/geom-core/README.md`,
//! "Where a carrier is held"): a plane and an axis may be stated by any of
//! their points, and an exporter may state one 1,000 km off a part that
//! stands at the origin.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{PI, TAU};

use geom::Surface;
use geom_core::{Arc2, Point2, Tol};
use profile::{Profile, RawLoop, Segment, SketchPlane};
use step_export::{StepOptions, step_string};
use step_import::{ImportOptions, StepImport, import_step};
use sweep::{ExtrudeSide, Extrusion, extrude};

const RADIUS: f64 = 2.5;
/// How far off the far point is stated: past what the kernel reads of a
/// stored point at the default tolerance (731 km).
const FAR: f64 = 1e6;

/// A cylinder of radius [`RADIUS`] from `z = 0` to 1 m, as a file.
fn exported() -> String {
    let tol = Tol::witness();
    let rim = RawLoop::new([(
        Point2::new(RADIUS, 0.0),
        Segment::Arc(Arc2 {
            centre: Point2::new(0.0, 0.0),
            radius: RADIUS,
            sweep: TAU,
        }),
    )]);
    let profile = Profile::new(SketchPlane::<f64>::xy(), vec![rim])
        .validate(tol)
        .unwrap();
    let depth = Extrusion::straight(1.0, ExtrudeSide::Along);
    let body = extrude(&profile, depth, tol).unwrap().body;
    step_string(&body, &StepOptions::default(), tol).unwrap()
}

/// The record `#id` of `text`, its text after the `=`.
fn record<'t>(text: &'t str, id: &str) -> &'t str {
    let head = format!("{id} = ");
    text.lines()
        .find_map(|l| l.strip_prefix(head.as_str()))
        .unwrap_or_else(|| panic!("{id} is a record"))
}

/// The entity ids that `record` cites, in order.
fn cited(record: &str) -> Vec<&str> {
    record
        .split(|c: char| !(c == '#' || c.is_ascii_digit()))
        .filter(|t| t.len() > 1 && t.starts_with('#'))
        .collect()
}

/// `text` with every surface of `kind` stated by the point `to` of its own
/// point: a fresh placement each, on the old one's directions.
fn restated(text: &str, kind: &str, to: impl Fn([f64; 3]) -> [f64; 3]) -> String {
    let mut out = text.to_owned();
    let mut fresh = 90_000;
    for line in text.lines().filter(|l| l.contains(&format!("= {kind}("))) {
        let placement = cited(line)[1];
        let [at, axis, reference] = cited(record(text, placement))[..] else {
            panic!("a placement states a point and two directions")
        };
        let at = record(text, at);
        let open = at.rfind('(').unwrap();
        let numbers: Vec<f64> = at[open + 1..at.find(')').unwrap()]
            .split(',')
            .map(|n| n.trim().parse().unwrap())
            .collect();
        let [x, y, z] = to([numbers[0], numbers[1], numbers[2]]);
        let (point, placed) = (fresh, fresh + 1);
        fresh += 2;
        out = out.replace(line, &line.replace(placement, &format!("#{placed}")));
        let end = out.rfind("ENDSEC;").unwrap();
        out.insert_str(
            end,
            &format!(
                "#{point} = CARTESIAN_POINT('',({x:?},{y:?},{z:?}));\n\
                 #{placed} = AXIS2_PLACEMENT_3D('',#{point},{axis},{reference});\n"
            ),
        );
    }
    assert!(fresh > 90_000, "the file states a {kind}");
    out
}

/// The solid that `text` imports as, and its surfaces' stored points.
fn import(text: &str) -> (topo::AtRestBody<f64>, Vec<(&'static str, [f64; 3])>) {
    let tol = Tol::witness();
    let body = match import_step(text, &ImportOptions::default(), tol) {
        Ok(StepImport::Solid { body, .. }) => body,
        Ok(_) => panic!("the file holds a solid"),
        Err(refused) => panic!("the cylinder imports: {refused}"),
    };
    let volume = topo::test_support::pinned_volume("the cylinder", &body, tol).volume;
    assert!((volume - PI * RADIUS * RADIUS).abs() < 1e-9, "{volume}");
    let points = body
        .faces()
        .map(|(face, _)| {
            let surface: &Surface<f64> = body.face_surface(face).unwrap();
            let at = surface.frame().unwrap().origin();
            (surface.kind().name(), [at.x, at.y, at.z])
        })
        .collect();
    (body, points)
}

/// **A far plane and a far axis import, held in the box**, and what the
/// import then writes imports to the same points, bit for bit. *Breaks if*
/// either is stored where the file states it, which the finished-body gate
/// refuses, or if a held point moves on a second trip.
#[test]
fn a_far_plane_and_a_far_axis_are_held_nearest_the_origin() {
    let text = exported();
    let far = |z: f64| [0.6 * FAR, 0.8 * FAR, z];
    for (what, text) in [
        ("planes", restated(&text, "PLANE", |[.., z]| far(z))),
        (
            "axis",
            restated(&text, "CYLINDRICAL_SURFACE", |[x, y, _]| [x, y, -FAR]),
        ),
    ] {
        let (body, points) = import(&text);
        for (kind, at) in &points {
            let [x, y, z] = *at;
            assert!(
                [x, y] == [0.0, 0.0] && (z == 0.0 || z == 1.0),
                "{what}: {kind} {at:?}"
            );
        }
        let again = step_string(&body, &StepOptions::default(), Tol::witness()).unwrap();
        let bits = |points: Vec<(&'static str, [f64; 3])>| {
            let mapped = points.into_iter().map(|(k, at)| (k, at.map(f64::to_bits)));
            mapped.collect::<Vec<_>>()
        };
        assert_eq!(
            bits(import(&again).1),
            bits(points),
            "{what}: the second trip"
        );
    }
}
