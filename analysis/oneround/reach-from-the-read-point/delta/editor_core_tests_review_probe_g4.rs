#![allow(clippy::unwrap_used, clippy::panic)]
use geom_core::{Point3, Vec3};

/// Review probe (G4): the trace marks of a plane face tilted `s` about
/// the sketch's `y` off the sketch plane, read across `[−1, 1]²`.
#[test]
fn review_probe_g4_trace_marks_tilted_plane() {
    use geom_core::{Point2, RigidMotion};
    let band = geom_core::Band::new(1e-9, 1e-8).unwrap();
    for s in [2.0e-9_f64, 2.4e-9, 2.7e-9, 3.0e-9, 3.5e-9] {
        let c = (1.0 - s * s).sqrt();
        let surface = geom::Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::new(-s, 0.0, c), Vec3::new(c, 0.0, s)),
        };
        let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .map(|(x, y): (f64, f64)| Point3::new(x * c, y, x * s));
        let face = editor_core::TracedFace {
            surface: Ok(surface),
            sense: true,
            cover: Ok(geom::cover::Cover::points(corners.to_vec()).unwrap()),
            sketch_to_body: RigidMotion::identity(),
            body_to_sketch: RigidMotion::identity(),
        };
        let got = editor_core::trace_marks(&face, Point2::new(0.0, 0.0), 1.0, 8, band);
        match got {
            Ok(m) => eprintln!("PROBE g4 s={s:e}: marks {} refused {}", m.marks.len(), m.refused),
            Err(e) => eprintln!("PROBE g4 s={s:e}: Err {e:?}"),
        }
    }
}
