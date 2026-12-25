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

/// **A trace is marked wherever its face's plane stores its origin, and a
/// parallel plane past the band has none.** The plane is leant `√(2.5ε)`
/// and stands `0.2` of that lean from the sketch's origin, so its trace
/// is the line `x = 0.2`; its origin is stored under the sketch's own, or
/// slid along the plane. A plane `20ε` off, parallel, refuses `NoTrace`.
///
/// *Breaks if* the lean is levered at the stored origin's distance.
#[test]
fn a_trace_is_marked_wherever_its_plane_stores_its_origin() {
    let tol = geom_core::Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let read = |lean: f64, off: f64, slid: f64| {
        let (s, c) = lean.sin_cos();
        let along = Vec3::new(c, 0.0, -s);
        let origin = Point3::new(0.0, 0.0, off) + along * slid + Vec3::new(0.0, slid, 0.0);
        let face = editor_core::trace::TracedFace {
            surface: Ok(geom::Surface::Plane {
                frame: geom::Frame::new(origin, Vec3::new(s, 0.0, c), along),
            }),
            sense: true,
            nappe: Ok(None),
            cover: Ok(geom::cover::Cover::points(vec![
                Point3::new(-1.0, -1.0, off),
                Point3::new(1.0, 1.0, off),
            ])
            .unwrap()),
            sketch_to_body: RigidMotion::identity(),
            body_to_sketch: RigidMotion::identity(),
        };
        editor_core::trace::trace_marks(&face, Point2::new(0.0, 0.0), 1.0, 8, band)
    };
    let lean = (2.5 * tol.eps()).sqrt();
    for slid in [0.0, 1.0, -300.0] {
        let marks = read(lean, 0.2 * lean.tan(), slid).unwrap();
        assert!(
            marks.marks.len() == 8 && marks.marks.iter().all(|m| (m.at.x - 0.2).abs() < 1e-9),
            "slid {slid}: {marks:?}"
        );
        assert_eq!(
            read(0.0, 20.0 * tol.eps(), slid).err(),
            Some(editor_core::TraceStepFault::NoTrace),
            "a parallel plane, slid {slid}"
        );
    }
}

/// **A trace is marked in the window it crosses, past the session box
/// too**: a plane leant `1/met` from one the sketch stands 1 over is met
/// `met` along, and a window there holds its marks; `NoTrace` is said only
/// where no ray crosses it.
///
/// *Breaks if* the miss is asked before the rays are read.
#[test]
fn a_trace_past_the_box_is_marked_in_the_window_it_crosses() {
    let band = geom_core::Band::linear(geom_core::Tol::witness()).unwrap();
    for met in [1500.0_f64, 2000.0, 5000.0] {
        let (s, c) = met.recip().atan().sin_cos();
        let face = editor_core::trace::TracedFace {
            surface: Ok(geom::Surface::Plane {
                frame: geom::Frame::new(
                    Point3::new(0.0, 0.0, 1.0),
                    Vec3::new(s, 0.0, c),
                    Vec3::new(c, 0.0, -s),
                ),
            }),
            sense: true,
            nappe: Ok(None),
            cover: Ok(geom::cover::Cover::points(vec![
                Point3::new(-1.0, -1.0, 1.0),
                Point3::new(1.0, 1.0, 1.0),
            ])
            .unwrap()),
            sketch_to_body: RigidMotion::identity(),
            body_to_sketch: RigidMotion::identity(),
        };
        let marks =
            editor_core::trace::trace_marks(&face, Point2::new(met, 0.0), 1.0, 4, band).unwrap();
        assert_eq!((marks.marks.len(), marks.refused), (4, 0), "met {met}");
    }
}
