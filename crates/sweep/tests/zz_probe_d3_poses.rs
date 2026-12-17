//! PROBE (not committed as is): delta review 3's MAJORs end to end.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{PI, TAU};

use geom_core::{Affine3, Arc2, Point2, Tol, Vec3};
use profile::{Profile, ProfileLoop, RawLoop, Segment, SketchPlane};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::{AtRestBody, BooleanResult};

use crate::common::differential::every_op_both_orders;

fn tol() -> Tol {
    Tol::witness()
}

fn extruded(loops: Vec<ProfileLoop<f64>>, z0: f64, h: f64) -> AtRestBody<f64> {
    let profile = Profile::new(SketchPlane::<f64>::xy(), loops).validate(tol()).unwrap();
    let depth = Extrusion::Distance { depth: h, side: ExtrudeSide::Along };
    let body = extrude(&profile, depth, tol()).unwrap().body;
    let placed = Affine3::translation(Vec3::new(0.0, 0.0, z0));
    let body = topo::transform_rigid(&body, &geom_core::test_support::rigid(&placed, tol())).unwrap();
    topo::test_support::finished("an operand", body, tol())
}

fn arc(c: (f64, f64), r: f64, a: f64, sweep: f64) -> (Point2<f64>, Segment<f64>) {
    (
        Point2::new(c.0 + r * a.cos(), c.1 + r * a.sin()),
        Segment::Arc(Arc2 { centre: Point2::new(c.0, c.1), radius: r, sweep }),
    )
}

fn less_brick(body: &AtRestBody<f64>, x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Option<AtRestBody<f64>> {
    let brick = topo::test_support::finished("a brick", sweep::test_support::brick::<f64>(x, y, z, tol()), tol());
    match topo::subtract(body, &brick, tol()) {
        Ok(BooleanResult::Body(b)) => Some(b.body),
        other => {
            eprintln!("D3E the notch does not cut: {other:?}");
            None
        }
    }
}

fn said(r: &Result<BooleanResult<f64>, topo::BooleanError>) -> String {
    match r {
        Ok(BooleanResult::Body(b)) => format!(
            "body t3p={}",
            topo::validate_pseudomanifold(&b.body, b.contacts(), tol()).is_ok()
        ),
        Ok(other) => format!("{other:?}").chars().take(60).collect(),
        Err(e) => format!("ERR {e:?}").chars().take(160).collect(),
    }
}

#[test]
fn zz_probe_d3_poses() {
    let mut out = Vec::new();
    // MAJOR-A: a rod notched along the ruling x = 1, y = 0 over
    // z ∈ (0.4, 0.6) on the y > 0 side, against a half rod about (2, 0)
    // holding y ≥ 0, tangent outside along that ruling.
    let rod = extruded(vec![RawLoop::new([arc((0.0, 0.0), 1.0, PI, TAU)])], 0.0, 1.0);
    if let Some(notched) = less_brick(&rod, (0.0, 2.0), (0.0, 2.0), (0.4, 0.6)) {
        let half = extruded(
            vec![RawLoop::new([
                arc((2.0, 0.0), 1.0, 0.0, PI),
                (Point2::new(1.0, 0.0), Segment::Line),
            ])],
            0.0,
            1.0,
        );
        for (op, r, _) in every_op_both_orders(&notched, &half, (0.0, 0.0, 0.0), tol()) {
            out.push(format!("D3E A notched rod vs half rod: {op}: {}", said(&r)));
        }
        for (op, r, _) in every_op_both_orders(&rod, &half, (0.0, 0.0, 0.0), tol()) {
            out.push(format!("D3E A plain rod vs half rod: {op}: {}", said(&r)));
        }
    }
    // MAJOR-B: a rod seamed on the ruling (vertex at azimuth 0), its
    // bottom rim notched over azimuth ≈ (0.1, 0.3) up to z = 0.8, inside a
    // plate's bore of radius 1 + δ about (−δ, 0), tangent along x = 1.
    let band = geom_core::Band::linear(tol()).unwrap();
    for bands in [100.0, 1e4] {
        let d = bands * band.escalate();
        let seamed = extruded(vec![RawLoop::new([arc((0.0, 0.0), 1.0, 0.0, TAU)])], 0.0, 1.0);
        let square = RawLoop::polygon([
            Point2::new(-3.0, -3.0),
            Point2::new(3.0, -3.0),
            Point2::new(3.0, 3.0),
            Point2::new(-3.0, 3.0),
        ]);
        let plate = extruded(vec![square, RawLoop::new([arc((-d, 0.0), 1.0 + d, PI, TAU)])], 0.0, 1.0);
        for (what, rod) in [
            ("plain", Some(seamed.clone())),
            ("notched", less_brick(&seamed, (0.8, 1.2), (0.1, 0.3), (-1.0, 0.8))),
            ("notched across", less_brick(&seamed, (0.8, 1.2), (-0.3, -0.1), (-1.0, 0.8))),
        ] {
            let Some(rod) = rod else { continue };
            for (op, r, _) in every_op_both_orders(&rod, &plate, (0.0, 0.0, 0.0), tol()) {
                out.push(format!("D3E B {bands} bands, {what} rod in bore: {op}: {}", said(&r)));
            }
        }
    }
    panic!("PROBE OUTPUT\n{}", out.join("\n"));
}
