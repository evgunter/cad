//! Reviewer probe (PR 7686, delta round): the directions a clockwise
//! tangent-arc loop stores, constructed and validated, bit for bit, so
//! a head-against-main run says where a signed zero in a line's director
//! comes from.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol};
use profile::{ConstructedProfile, Open, SegmentDirections, SegmentKind, SketchPlane, Start};

#[test]
fn a_clockwise_tangent_loops_directions_bit_for_bit() {
    let t = Tol::witness();
    let p = |x: f64, y: f64| Point2::new(x, y);
    let built = Open
        .at(p(0.0, 0.0))
        .line_to(p(2.0, 0.0), t)
        .unwrap()
        .tangent()
        .tangent_arc_to(p(3.0, -1.0), t)
        .unwrap()
        .line_to(p(0.0, -2.0), t)
        .unwrap()
        .line_to(Start, t)
        .unwrap();
    for (i, d) in built
        .loop_
        .clone()
        .into_loop()
        .directions()
        .iter()
        .enumerate()
    {
        match d {
            Some(SegmentDirections::Line(v)) => {
                println!("DIR constructed {i} line {:?} {:?}", v.x, v.y)
            }
            Some(SegmentDirections::Arc { start, end }) => println!(
                "DIR constructed {i} arc {:?} {:?} / {:?} {:?}",
                start.x, start.y, end.x, end.y
            ),
            None => println!("DIR constructed {i} none"),
        }
    }
    let vp = ConstructedProfile::new(SketchPlane::xy(), vec![built.loop_])
        .validate(t)
        .expect("validates");
    for (i, s) in vp.loops()[0].segments().iter().enumerate() {
        println!("DIR validated {i} {:?}", s.kind);
        if let SegmentKind::Line { .. } = s.kind {
            let dbg = format!("{:?}", s.kind);
            println!(
                "DIR validated {i} has-negative-zero: {}",
                dbg.contains("-0.0")
            );
        }
    }
}
