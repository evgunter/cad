//! PROBE (not committed): the reviewer's Q5 end to end.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{PI, TAU};

use geom_core::{Affine3, Arc2, Point2, Tol, Vec3};
use profile::{Profile, ProfileLoop, RawLoop, Segment, SketchPlane};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::AtRestBody;

use crate::common::differential::{every_op_both_orders, outcome};

fn tol() -> Tol {
    Tol::witness()
}

fn extruded(loops: Vec<ProfileLoop<f64>>, z0: f64, h: f64) -> AtRestBody<f64> {
    let profile = Profile::new(SketchPlane::<f64>::xy(), loops)
        .validate(tol())
        .unwrap();
    let depth = Extrusion::Distance {
        depth: h,
        side: ExtrudeSide::Along,
    };
    let body = extrude(&profile, depth, tol()).unwrap().body;
    let placed = Affine3::translation(Vec3::new(0.0, 0.0, z0));
    let body =
        topo::transform_rigid(&body, &geom_core::test_support::rigid(&placed, tol())).unwrap();
    topo::test_support::finished("an operand", body, tol())
}

fn arc(c: (f64, f64), r: f64, a: f64, sweep: f64) -> (Point2<f64>, Segment<f64>) {
    (
        Point2::new(c.0 + r * a.cos(), c.1 + r * a.sin()),
        Segment::Arc(Arc2 {
            centre: Point2::new(c.0, c.1),
            radius: r,
            sweep,
        }),
    )
}

#[test]
fn zz_probe_q5_keyhole_end_to_end() {
    let mut said: Vec<String> = Vec::new();
    let band = geom_core::Band::linear(tol()).unwrap();
    for (slot, slot_name) in [(TAU - 6.28, "0.0032 rad"), (0.0, "none")] {
        for bands in [10.0, 100.0] {
            let d = bands * band.escalate();
            for rod_az in [0.0] {
                let square = RawLoop::polygon([
                    Point2::new(-2.0, -2.0),
                    Point2::new(2.0, -2.0),
                    Point2::new(2.0, 2.0),
                    Point2::new(-2.0, 2.0),
                ]);
                let hole = if slot > 0.0 {
                    RawLoop::new([
                        arc((0.0, 0.0), 1.0, slot, TAU - slot),
                        (Point2::new(1.0, 0.0), Segment::Line),
                        arc((0.0, 0.0), 1.2, 0.0, slot),
                        (
                            Point2::new(1.2 * slot.cos(), 1.2 * slot.sin()),
                            Segment::Line,
                        ),
                    ])
                } else {
                    RawLoop::new([arc((0.0, 0.0), 1.0, 0.0, TAU)])
                };
                let plate = extruded(vec![square, hole], 0.0, 1.0);
                let rod = extruded(vec![RawLoop::new([arc((d, 0.0), 1.0 - d, rod_az, TAU)])], -1.0, 3.0);
                let slot_area = 0.5 * slot * (1.44 - 1.0);
                let vb = (16.0 - PI - slot_area) * 1.0;
                let va = PI * (1.0 - d) * (1.0 - d) * 3.0;
                for (op, r, want) in every_op_both_orders(&rod, &plate, (va, vb, 0.0), tol()) {
                    if let Ok(built) = &r {
                        if let Some(bb) = built.body() {
                            if let Err(e) = topo::validate_pseudomanifold(&bb.body, bb.contacts(), tol()) {
                                for x in e.iter().take(6) {
                                    said.push(format!("Q5E slot {slot_name} bands {bands} rod_az {rod_az}: {op}: T3P {x}"));
                                }

                            }
                        }
                    }
                    let line = outcome(r, want, tol());
                    said.push(format!("Q5E slot {slot_name} bands {bands} rod_az {rod_az}: {op}: {}", &line[..line.len().min(300)]));
                }
            }
        }
    }
    panic!("PROBE OUTPUT\n{}", said.join("\n"));
}
