//! **A face tilted a few ε off the sketch plane draws no trace mark
//! where its rays stand within the band of it over their run**
//! (`trace_marks`, through `topo::boolean::trace::ray_crossings`). A
//! passage is a definite sign of the ray's sine against the face, levered
//! at the ray's reach from the crossing: what the sine moves the ray by
//! over the run the trace reads it across.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom_core::{Point2, Point3, RigidMotion, Vec3};

/// A unit square face in the plane through the origin tilted `s` about
/// the sketch's `y`, its trace marked across `[−1, 1]²` by 8 rays along
/// each axis under the band `(10⁻⁹, 10⁻⁸)`. The trace is the sketch's
/// `y` axis: each ray along `x` crosses it, at the sine `s`, and each ray
/// along `y` runs beside it and crosses nothing.
fn marks(s: f64) -> editor_core::TraceMarks {
    let band = geom_core::Band::new(1e-9, 1e-8).unwrap();
    let c = (1.0 - s * s).sqrt();
    let surface = geom::Surface::Plane {
        frame: geom::Frame::new(
            Point3::origin(),
            Vec3::new(-s, 0.0, c),
            Vec3::new(c, 0.0, s),
        ),
    };
    let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
        .map(|(x, y): (f64, f64)| Point3::new(x * c, y, x * s));
    let face = editor_core::trace::TracedFace {
        surface: Ok(surface),
        sense: true,
        nappe: Ok(None),
        cover: Ok(geom::cover::Cover::points(corners.to_vec()).unwrap()),
        sketch_to_body: RigidMotion::identity(),
        body_to_sketch: RigidMotion::identity(),
    };
    editor_core::trace::trace_marks(&face, Point2::new(0.0, 0.0), 1.0, 8, band).unwrap()
}

/// At `s = 3·10⁻⁹` every ray along `x` stands within the band of the face
/// over its run from the crossing, so its passage reads in band and is
/// refused: no mark. Levered at the scene's reach instead (the trace's
/// lever before it was read from the crossing), 6 of the 8 read a
/// definite passage and were marked. At `s = 10⁻³` all 8 are marked, on
/// the trace, and none is refused.
#[test]
fn a_face_tilted_a_few_eps_marks_no_passage_its_run_holds_in_band() {
    let few = marks(3e-9);
    assert!(
        few.marks.is_empty() && few.refused == 16,
        "tilted 3·10⁻⁹, every crossing ray reads in band: {} marks, {} refused",
        few.marks.len(),
        few.refused
    );
    let square = marks(1e-3);
    assert!(
        square.marks.len() == 8 && square.refused == 0,
        "tilted 10⁻³, each ray along x marks the trace: {} marks, {} refused",
        square.marks.len(),
        square.refused
    );
    assert!(
        square.marks.iter().all(|m| m.at.x.abs() < 1e-12),
        "the marks lie on the trace, the sketch's y axis"
    );
}
