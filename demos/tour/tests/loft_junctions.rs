//! **The demo lofts state each wall–wall junction as one row of both
//! walls' charts** (D2's structural selector, `sweep::loft`): the lily's
//! lens blade, the rim-tangent loft
//! (`common::rim_tangent_loft`) and a square and a round wire along a coil
//! (`common::coil_loft`). Each edge between two spline walls is a shared row,
//! and its contact mark is the class its certificate reads: a crease
//! transverse, a smooth junction a tangency. Red where a junction is held
//! on one wall, or marked against its class.

mod tests {
    use crate::common::coil_loft::{WIRE_H, coil_loft};
    use crate::common::rim_tangent_loft::rim_tangent_loft;
    use demo_tour::lily::{leaf_a, leaf_a_plan};
    use pncad::authoring::{p2, polygon};
    use pncad::geom_brep::{CurveSelector, EdgeDescription, Structural};
    use pncad::geom_core::Tol;
    use pncad::prelude::circle_split;
    use pncad::topo::{Body, ContactMark, Surface};

    /// Each edge between two spline walls: `(shared rows, transverse
    /// among them, smooth among them, held on one wall)`.
    fn junctions(name: &str, body: &Body<f64>) -> (usize, usize, usize, usize) {
        let tol = Tol::witness();
        let marks = pncad::topo::contact_marks(body, tol)
            .unwrap_or_else(|e| panic!("{name}: the body is valid: {e:?}"));
        let spline = |f| matches!(body.face_surface(f), Ok(Surface::Nurbs(_)));
        let mut tally = (0, 0, 0, 0);
        for (e, mark) in &marks {
            let [a, b] = pncad::topo::edge_faces(body, e);
            if !(spline(a) && spline(b)) {
                continue;
            }
            let edge = body.get_edge(e).expect("a live edge");
            let curve = body
                .get_curve_geom(edge.curve)
                .and_then(pncad::topo::CurveGeom::certified)
                .unwrap_or_else(|| panic!("{name}: {e:?} is a certified edge"));
            if matches!(
                curve.description(),
                EdgeDescription::Intersection {
                    selector: CurveSelector::Structural(Structural::SharedRow(_)),
                    ..
                }
            ) {
                tally.0 += 1;
                match mark {
                    ContactMark::Transverse => tally.1 += 1,
                    ContactMark::Tangent | ContactMark::SmoothUnderdetermined => tally.2 += 1,
                    other => panic!("{name}: {e:?} is marked {other:?}"),
                }
            } else {
                tally.3 += 1;
            }
        }
        tally
    }

    #[test]
    fn the_lily_blades_tips_are_crossing_shared_rows() {
        let body = leaf_a::<f64>(leaf_a_plan(), Tol::witness());
        assert_eq!(junctions("lily leaf_a", &body), (2, 2, 0, 0));
    }

    #[test]
    fn the_rim_tangent_lofts_junctions_are_touching_shared_rows() {
        let body = rim_tangent_loft::<f64>(Tol::witness()).into_body();
        assert_eq!(junctions("rim-tangent loft", &body), (8, 0, 8, 0));
    }

    #[test]
    fn the_coils_junctions_are_shared_rows_of_their_class() {
        let tol = Tol::witness();
        let h = WIRE_H;
        let square = polygon(&[(-h, -h), (h, -h), (h, h), (-h, h)], tol).expect("a square wire");
        let square = coil_loft(square, tol);
        assert_eq!(junctions("square coil", &square), (4, 4, 0, 0));
        let round = circle_split(p2(0.0, 0.0), h, 4, 0.0, tol).expect("a round wire");
        let round = coil_loft(round.into(), tol);
        assert_eq!(junctions("round coil", &round), (4, 0, 4, 0));
    }
}
