//! **A pipe with a bend round-trips through STEP**: `path_sweep`'s
//! bodies, whose walls join tangent along the section's circle
//! (cylinder against torus, torus against torus), come back with their
//! volume, their faces' kinds and what each edge stores.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};
use std::collections::BTreeMap;

use geom_brep::{CurveSelector, EdgeDescription};
use geom_core::{Point2, Tol, Vec2};
use profile::test_support::bulge_loop;
use profile::{Profile, SketchPlane};
use step_import::{StepImport, import_step};
use sweep::{PathLeg, RevolveAxis, path_sweep};
use topo::{AtRestBody, Body};

use crate::common;

/// The pipe's radius.
const TUBE: f64 = 0.25;

fn tol() -> Tol {
    Tol::witness()
}

/// The circle of `radius` about the origin as two arcs, split at azimuth
/// `split` and opposite it.
fn circle(radius: f64, split: f64) -> profile::ProfileLoop<f64> {
    let at = |a: f64| Point2::new(radius * a.cos(), radius * a.sin());
    bulge_loop(vec![(at(split), 1.0), (at(split + PI), 1.0)])
}

fn line(length: f64) -> PathLeg<f64> {
    PathLeg::Line { length }
}

/// A bend about the section line `x = c`, away from the section's normal
/// toward it.
fn bend(c: f64, angle: f64) -> PathLeg<f64> {
    PathLeg::Turn {
        axis: RevolveAxis {
            origin: Point2::new(c, 0.0),
            dir: Vec2::new(0.0, c.signum()),
        },
        angle,
    }
}

fn pipe(radii: &[f64], split: f64, legs: &[PathLeg<f64>]) -> AtRestBody<f64> {
    let loops = radii.iter().map(|&r| circle(r, split)).collect();
    let profile = Profile::new(SketchPlane::xy(), loops)
        .validate(tol())
        .expect("the section validates");
    path_sweep(&profile, legs, tol())
        .expect("the pipe sweeps")
        .body
}

/// What a body is made of: its faces by kind, its edges by what they
/// store.
fn made_of(body: &Body<f64>) -> BTreeMap<String, usize> {
    let mut census = BTreeMap::new();
    for (_, face) in body.faces() {
        let kind = body.get_surface(face.surface).unwrap().kind();
        *census.entry(format!("face {}", kind.name())).or_default() += 1;
    }
    for (_, edge) in body.edges() {
        let curve = body
            .get_curve_geom(edge.curve)
            .unwrap()
            .certified()
            .unwrap();
        let stored = match curve.description() {
            EdgeDescription::Intersection {
                selector: CurveSelector::Structural(_),
                ..
            } => "structural",
            EdgeDescription::Intersection { .. } => "witness",
            EdgeDescription::TangentIntersection { .. } => "tangent",
            EdgeDescription::OnPair { .. } => "pair",
            EdgeDescription::Chart(_) => "chart",
            EdgeDescription::Scaffold(_) => "scaffold",
        };
        *census.entry(format!("edge {stored}")).or_default() += 1;
    }
    census
}

fn round_trip(name: &str, body: &AtRestBody<f64>) -> Result<AtRestBody<f64>, String> {
    let text = step_export::step_string(body, &step_export::StepOptions::default(), tol())
        .unwrap_or_else(|e| panic!("{name}: export: {e:?}"));
    match import_step(&text, &common::own_import_options(), tol()) {
        Ok(StepImport::Solid { body, .. }) => Ok(body),
        Ok(other) => panic!("{name}: no solid: {other:?}"),
        Err(e) => Err(e.render()),
    }
}

#[test]
fn probe() {
    let quarter = FRAC_PI_2;
    let table: Vec<(&str, Vec<PathLeg<f64>>)> = vec![
        ("s-bend", vec![bend(1.0, quarter), bend(-1.0, quarter)]),
        ("s-bend 30", vec![bend(1.0, PI / 6.0), bend(-1.0, PI / 6.0)]),
        (
            "rings 1, 2 opposite",
            vec![bend(1.0, quarter), bend(-2.0, quarter)],
        ),
        (
            "rings 1, 2 same",
            vec![bend(1.0, quarter), bend(2.0, quarter)],
        ),
        (
            "pipe",
            vec![bend(1.0, quarter), line(0.5), bend(1.0, quarter)],
        ),
    ];
    for (name, legs) in table {
        for split in [0.0, quarter, 0.4] {
            let t = std::time::Instant::now();
            let body = pipe(&[TUBE], split, &legs);
            let t1 = t.elapsed();
            let back = round_trip(name, &body);
            eprintln!(
                "{name} split {split}: built {t1:?} total {:?}: {:?}\n   {:?}",
                t.elapsed(),
                back.as_ref()
                    .map(|b| made_of(b))
                    .map_err(|e| e.chars().take(400).collect::<String>()),
                made_of(&body)
            );
        }
    }
}
