//! **A cut that narrows a strip leaves the crease beside it alone.** A
//! strip `w` wide beside a unit wall, turned off it by 500·ε, parts from it
//! by `500·ε·w`: less than ε under 2 mm wide. A door that moves the strip's
//! far side does not touch the crease, whose line lies in both planes as it
//! did, and whose two faces run on to opposite sides of it (DESIGN
//! `[edges]`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_brep::EdgeDescription;
use geom_core::{Point3, Tol, Vec3};
use topo::test_support::{brick, prism, split_plane};
use topo::{AtRestBody, Body, SplitPart};

const HEIGHT: f64 = 3.0;

fn at_rest(body: Body<f64>, tol: Tol) -> AtRestBody<f64> {
    topo::finish(topo::Built::of(body), tol).unwrap()
}

/// The wall, the strip of width 1 and the room behind them.
fn walls(tol: Tol) -> AtRestBody<f64> {
    let rise = 500.0 * tol.eps();
    let outline = [
        (-1.0, 0.0),
        (0.0, 0.0),
        (1.0, rise),
        (1.0, 1.0),
        (-1.0, 1.0),
    ];
    at_rest(prism::<f64>(&outline, HEIGHT, tol).body, tol)
}

/// The one edge of `body` on the axis states the line its two planes hold.
fn holds_its_crease(body: &Body<f64>, label: &str) {
    let on_axis: Vec<_> = body
        .edges()
        .map(|(e, _)| e)
        .filter(|&e| {
            let (a, b) = body.edge_vertices(e).unwrap();
            [a, b].into_iter().all(|v| {
                let p = topo::readback::vertex_point(body, v).unwrap();
                p.x.hypot(p.y) < 1e-9
            })
        })
        .collect();
    let [crease] = on_axis[..] else {
        panic!("{label}: {} edges on the axis", on_axis.len())
    };
    let stored = body.edge(crease).unwrap().certified().unwrap();
    assert!(
        matches!(stored.description(), EdgeDescription::Intersection { .. }),
        "{label}: {:?}",
        stored.description()
    );
}

/// **The strip is cut down past where the two part by ε**, by a plane and
/// by a block, and the crease stands.
#[test]
fn a_strip_cut_narrow_keeps_its_crease() {
    let tol = Tol::witness();
    let body = walls(tol);
    for keep in [0.5, 0.03, 1.9e-3, 1e-3, 1e-4] {
        let plane = split_plane(Point3::new(keep, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), tol);
        let cut =
            topo::split(&body, &plane, tol).unwrap_or_else(|e| panic!("split at {keep}: {e:?}"));
        let SplitPart::Body(half) = cut.below else {
            panic!("the strip's half")
        };
        topo::validate_geometric(&half, tol).unwrap();
        holds_its_crease(&half, &format!("split at {keep}"));

        let knife = at_rest(
            brick::<f64>((keep, 2.0), (-1.0, 2.0), (-1.0, 4.0), tol),
            tol,
        );
        let less =
            topo::subtract(&body, &knife, tol).unwrap_or_else(|e| panic!("cut at {keep}: {e:?}"));
        holds_its_crease(&less.body().unwrap().body, &format!("cut at {keep}"));
    }
}
