//! **A dihedral along a line edge is levered from the edge's line**
//! (`crates/geom-core/README.md`, "What a tilt proves"), read where an
//! operation writes an edge: a strip `W` wide and [`HEIGHT`] tall beside a
//! unit wall, turned `θ` off it, parts from it by `W·sin θ` whatever its
//! height.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_brep::{Dihedral, Station};
use geom_core::{Band, Decide, Interval, Point3, Tol, Vec3};
use topo::construction::Construct as _;
use topo::test_support::{Prism, prism, split_plane};
use topo::{AtRestPolicy, SplitPart};

const HEIGHT: f64 = 100.0;

/// The strip's turn, at which a millimetre parts by half of `ε` and a
/// metre by five hundred.
fn turn(tol: Tol) -> f64 {
    500.0 * tol.eps()
}

/// The wall, the strip `width` wide and the room behind them, up the `z`
/// axis; the crease between the two is the edge over the outline's second
/// corner, the origin.
fn walls<T: Decide + AtRestPolicy>(width: f64, tol: Tol) -> Prism<T> {
    let rise = width * turn(tol);
    let outline = [
        (-1.0, 0.0),
        (0.0, 0.0),
        (width, rise),
        (width, 1.0),
        (-1.0, 1.0),
    ];
    prism::<T>(&outline, HEIGHT, tol)
}

/// Whether the crease reads a corner over the carrier it stores, as a door
/// about to write it reads it.
fn is_a_corner<T: Decide + AtRestPolicy>(walls: &Prism<T>, tol: Tol) -> bool {
    let body = &walls.body;
    let (foot, head) = (walls.bottom[1], walls.top[1]);
    let (edge, _) = body
        .edges()
        .find(|&(edge, _)| {
            let (a, b) = body.edge_vertices(edge).unwrap();
            [(foot, head), (head, foot)].contains(&(a, b))
        })
        .unwrap();
    let band = Band::linear(tol).unwrap();
    let curve = body
        .get_curve_geom(body.get_edge(edge).unwrap().curve)
        .unwrap()
        .certified()
        .unwrap();
    let (t0, t1) = curve.params();
    let [a, b] = topo::edge_faces(body, edge).map(|face| body.face_surface(face).unwrap());
    let reach = topo::edge_wedge_reach_over(body, edge, curve.carrier(), (t0, t1), band);
    let station = Station::on(curve.carrier(), geom::mid_param(t0, t1));
    match geom_brep::classify_dihedral_at(a, b, station, reach.bounds(), band).unwrap() {
        Dihedral::Tangent(_) => false,
        Dihedral::Corner(_) => true,
    }
}

fn the_class_is_the_widths<T: Decide + AtRestPolicy>() {
    let tol = Tol::witness();
    for (width, corner) in [(1e-3, false), (1.0, true)] {
        let got = is_a_corner(&walls::<T>(width, tol), tol);
        assert_eq!(got, corner, "{width} m wide");
    }
}

/// **A long narrow strip reads smooth, and the same turn on a wide one a
/// corner.** Levered from the edge's middle, fifty metres along it, the
/// narrow strip would part by `25000·ε`.
#[test]
fn a_strip_is_a_corner_by_its_width() {
    the_class_is_the_widths::<f64>();
}

/// The same at `Interval`.
#[test]
fn a_strip_is_a_corner_by_its_width_at_interval() {
    the_class_is_the_widths::<Interval>();
}

/// **A split across the crease stores each piece by the strip's width**:
/// the pieces of a smooth crease carry no intersection of the two planes
/// and those of a corner do, and both halves are bodies at rest.
#[test]
fn a_split_across_the_crease_reads_the_strips_width() {
    let tol = Tol::witness();
    for (width, corner) in [(1e-3, false), (1.0, true)] {
        let mut built = walls::<f64>(width, tol).body;
        // The smooth crease comes to rest on its two faces.
        let scaffolds: Vec<_> = built
            .edges()
            .map(|(edge, _)| edge)
            .filter(|&edge| {
                let curve = built.get_curve_geom(built.get_edge(edge).unwrap().curve);
                matches!(
                    curve.unwrap().certified().unwrap().description(),
                    geom_brep::EdgeDescription::Scaffold(_)
                )
            })
            .collect();
        assert_eq!(scaffolds.len(), usize::from(!corner));
        for edge in scaffolds {
            built.describe_at_rest(edge, tol).unwrap();
        }
        let body = topo::finish(topo::Built::of(built), tol).unwrap();
        let plane = split_plane(
            Point3::new(0.0, 0.0, HEIGHT / 3.0),
            Vec3::new(0.0, 0.0, 1.0),
            tol,
        );
        let cut = topo::split(&body, &plane, tol).unwrap();
        for part in [cut.above, cut.below] {
            let SplitPart::Body(half) = part else {
                panic!("a half each side")
            };
            let on_axis = |p: Point3<f64>| p.x.hypot(p.y) < 1e-12;
            let creases: Vec<_> = half
                .curves()
                .filter_map(|(_, curve)| curve.certified())
                .filter(|curve| {
                    let (t0, t1) = curve.params();
                    [t0, t1].iter().all(|&t| on_axis(curve.carrier().eval(t)))
                })
                .collect();
            let [stored] = creases[..] else {
                panic!("one crease")
            };
            assert_eq!(
                matches!(
                    stored.description(),
                    geom_brep::EdgeDescription::Intersection { .. }
                ),
                corner,
                "{width} m wide: {:?}",
                stored.description()
            );
        }
    }
}
