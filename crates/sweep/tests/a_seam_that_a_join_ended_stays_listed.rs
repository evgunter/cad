//! **Every seam of an op leads to an edge of the result**, whichever stage
//! joined it: `BooleanNaming::seam_edges` lists it still, and `edge_joins`
//! says which edge holds it now.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::SurfaceKind;
use geom_core::{Point2, Tol};
use sweep::test_support::{brick, finished, prism_at};
use topo::query::face_surface_kind;
use topo::{AtRestBody, BooleanBody, BooleanResult};

type Solid = AtRestBody<f64>;

fn tol() -> Tol {
    Tol::witness()
}

fn body(built: Result<BooleanResult<f64>, topo::BooleanError>) -> BooleanBody<f64> {
    match built {
        Ok(BooleanResult::Body(built)) => built,
        Ok(_) => panic!("an op left nothing"),
        Err(refused) => panic!("{refused}"),
    }
}

/// The half of the space over `z = 3` that `y` bounds, as far as a rod of
/// radius 3 reaches.
fn over(y: (f64, f64)) -> Solid {
    finished(
        "slab",
        brick::<f64>((-5.0, 5.0), y, (3.0, 6.0), tol()),
        tol(),
    )
}

/// A wedge inside a rod of radius 3, whose edge is the wall's ruling at
/// `degrees`.
fn wedge(degrees: f64) -> Solid {
    let (y, x) = degrees.to_radians().sin_cos();
    let at = |u: f64, v: f64| {
        let along = 3.0 + u;
        (Point2::new(along * x - v * y, along * y + v * x), 0.0)
    };
    let outline = vec![at(0.0, 0.0), at(-1.0, 0.5), at(-1.0, -0.5)];
    finished("wedge", prism_at(outline, -1.0, 4.5, tol()), tol())
}

/// **A rod's end trimmed one half at a time, the wall parted with the second.**
/// The wedge slits the wall, whose two halves are then one face, and the halves
/// of its rims are joined: at the top, the half that this cut made and the half
/// that the cut before it did. The top rim holds a seam of this cut, and the
/// bottom one none. Red when the stage after the parting drops the seams that
/// are dead.
#[test]
fn a_rim_joined_after_a_parting_holds_the_cuts_seam() {
    // The wall's halves part at 0 and 180 degrees.
    let rod = |at: f64| (Point2::new(at, 0.0), 1.0);
    let rod = finished(
        "rod",
        prism_at(vec![rod(3.0), rod(-3.0)], 0.0, 4.0, tol()),
        tol(),
    );
    let halves = [(-5.0, 0.0), (0.0, 5.0)];
    for (first, second) in [(halves[0], halves[1]), (halves[1], halves[0])] {
        let trimmed = body(topo::subtract(&rod, &over(first), tol())).body;
        for degrees in [90.0, 270.0] {
            let what = format!("{first:?} first, the wedge at {degrees}");
            let tool = body(topo::union(&over(second), &wedge(degrees), tol())).body;
            let built = body(topo::subtract(&trimmed, &tool, tol()));
            let seams: Vec<_> = (built.naming.seam_edges.iter())
                .map(|&seam| built.naming.joined_edge(seam))
                .collect();
            let mut rims = Vec::new();
            for (edge, e) in built.body.edges() {
                let kinds = [e.he_plus, e.he_minus].map(|h| {
                    let face = built.body.face_of_half_edge(h).unwrap();
                    face_surface_kind(&built.body, face).unwrap()
                });
                let [from, to] = [e.he_plus, e.he_minus].map(|h| {
                    let start = built.body.get_half_edge(h).unwrap().start;
                    let start = built.body.get_vertex(start).unwrap().point;
                    built.body.get_point(start).unwrap().z.round()
                });
                // A rim ends at one height, and an edge of the slit does not.
                let ends = kinds.contains(&SurfaceKind::Plane) && from == to;
                if ends && kinds.contains(&SurfaceKind::Cylinder) {
                    rims.push((from, seams.contains(&edge)));
                }
            }
            rims.sort_by(|a, b| a.0.total_cmp(&b.0));
            assert_eq!(rims, [(0.0, false), (3.0, true)], "{what}");
        }
    }
}
