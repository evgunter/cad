//! **An edge's class where a door changes how wide its faces are.** A
//! strip `w` wide beside a unit wall, turned off it by 500·ε, parts from
//! it by `500·ε·w`: smooth under 2 mm wide, a corner past 20 mm. The
//! crease between the two is read at rest over the narrower face, so a
//! door that moves the strip's far side moves the class of an edge that
//! it never touches.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_brep::{Dihedral, EdgeDescription, Station};
use geom_core::{Band, Decide, Interval, Point3, Tol, Vec3};
use topo::construction::Construct as _;
use topo::test_support::{Prism, prism, split_plane};
use topo::{AtRestBody, Body, EdgeKey, SplitPart};

const HEIGHT: f64 = 3.0;

/// The wall, the strip and the room behind them, the crease described
/// where it rests, with the crease's key.
fn walls<T: Decide + geom_core::CertifiedBounds + topo::CertifiedPolicy>(
    width: f64,
    tol: Tol,
) -> (Prism<T>, EdgeKey) {
    let rise = width * 500.0 * tol.eps();
    let outline = [
        (-1.0, 0.0),
        (0.0, 0.0),
        (width, rise),
        (width, 1.0),
        (-1.0, 1.0),
    ];
    let mut p = prism::<T>(&outline, HEIGHT, tol);
    let ends = [p.bottom[1], p.top[1]];
    let (crease, _) = p
        .body
        .edges()
        .find(|&(e, _)| {
            let (a, b) = p.body.edge_vertices(e).unwrap();
            [a, b] == ends || [b, a] == ends
        })
        .unwrap();
    if matches!(description(&p.body, crease), EdgeDescription::Scaffold(_)) {
        p.body.describe_at_rest(crease, tol).unwrap();
    }
    topo::validate_geometric(&p.body, tol).expect("the walls stand at rest");
    (p, crease)
}

fn description<T: Decide>(body: &Body<T>, edge: EdgeKey) -> &EdgeDescription<T> {
    body.get_curve_geom(body.get_edge(edge).unwrap().curve)
        .unwrap()
        .certified()
        .unwrap()
        .description()
}

/// Whether the crease is stored as a corner, and whether it reads as one
/// at rest.
fn corner<T: Decide + geom_core::CertifiedBounds + topo::CertifiedPolicy>(
    body: &Body<T>,
    edge: EdgeKey,
    tol: Tol,
) -> (bool, bool) {
    let stored = matches!(
        description(body, edge),
        EdgeDescription::Intersection { .. }
    );
    let band = Band::linear(tol).unwrap();
    let curve = body
        .get_curve_geom(body.get_edge(edge).unwrap().curve)
        .unwrap()
        .certified()
        .unwrap();
    let (t0, t1) = curve.params();
    let [a, b] = topo::edge_faces(body, edge).map(|f| body.face_surface(f).unwrap());
    let reach = topo::edge_wedge_reach(body, edge, band).unwrap();
    let station = Station::on(curve.carrier(), geom::mid_param(t0, t1));
    let read = geom_brep::classify_dihedral_at(a, b, station, reach.bounds(), band).unwrap();
    (stored, matches!(read, Dihedral::Corner(_)))
}

/// The creases on the axis of `body`, each stored and read at rest.
fn creases(body: &Body<f64>, tol: Tol) -> Vec<(bool, bool)> {
    let on_axis = |p: Point3<f64>| p.x.hypot(p.y) < 1e-9;
    body.edges()
        .map(|(e, _)| e)
        .filter(|&e| {
            let (a, b) = body.edge_vertices(e).unwrap();
            [a, b]
                .iter()
                .all(|&v| on_axis(*body.get_point(body.get_vertex(v).unwrap().point).unwrap()))
        })
        .map(|e| corner(body, e, tol))
        .collect()
}

fn at_rest(body: Body<f64>, tol: Tol) -> AtRestBody<f64> {
    topo::finish(topo::Built::of(body), tol).unwrap()
}

fn a_far_wall_moved_out<T: Decide + geom_core::CertifiedBounds + topo::CertifiedPolicy>() {
    let tol = Tol::witness();
    for d in [0.1, 0.5] {
        let (p, crease) = walls::<T>(1e-3, tol);
        let mut body = p.body;
        topo::replace_face_offset(&mut body, p.side_faces[2], T::from_f64(d), tol)
            .expect("the door answers Ok");
        assert_eq!(corner(&body, crease, tol), (false, true), "moved {d}");
        assert!(
            topo::validate_geometric(&body, tol).is_err(),
            "moved {d}: the stale class is refused at rest"
        );
    }
}

/// **Pins a defect.** The strip's far wall moved out makes the crease a
/// corner. The door returns `Ok` with the crease stored smooth, and tier 3
/// refuses the body. It should store the corner.
#[test]
fn a_far_wall_moved_out_leaves_its_crease_stored_smooth() {
    a_far_wall_moved_out::<f64>();
}

/// The same at `Interval`.
#[test]
fn a_far_wall_moved_out_leaves_its_crease_stored_smooth_at_interval() {
    a_far_wall_moved_out::<Interval>();
}

/// **Pins a defect.** A corner's strip cut down to where the two part by
/// less than ε. The crease is not touched and keeps its corner, so the
/// result is refused at rest. It should be stored smooth and build.
#[test]
fn a_corners_strip_cut_down_refuses_at_rest() {
    let tol = Tol::witness();
    let body = at_rest(walls::<f64>(1.0, tol).0.body, tol);
    for (keep, builds) in [
        (0.5, true),
        (0.03, true),
        (1.9e-3, false),
        (1e-3, false),
        (1e-4, false),
    ] {
        let plane = split_plane(Point3::new(keep, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), tol);
        let cut = topo::split(&body, &plane, tol);
        assert_eq!(cut.is_ok(), builds, "split at {keep}: {:?}", cut.err());
        if let Ok(cut) = cut {
            let SplitPart::Body(half) = cut.below else {
                panic!("the strip's half")
            };
            assert_eq!(creases(&half, tol), [(true, true)], "split at {keep}");
        }
        let knife = topo::test_support::brick::<f64>((keep, 2.0), (-1.0, 2.0), (-1.0, 4.0), tol);
        let less = topo::subtract(&body, &at_rest(knife, tol), tol);
        assert_eq!(less.is_ok(), builds, "cut at {keep}: {:?}", less.err());
    }
}

/// **A smooth strip widened by a union is a corner**, in either order.
#[test]
fn a_smooth_strip_widened_by_a_union_is_stored_a_corner() {
    let tol = Tol::witness();
    let turn = 500.0 * tol.eps();
    for w in [0.5, 1e-3, 1e-4] {
        let narrow = at_rest(walls::<f64>(w, tol).0.body, tol);
        let outline = [(w, w * turn), (1.0, turn), (1.0, 1.0), (w, 1.0)];
        let rest = at_rest(prism::<f64>(&outline, HEIGHT, tol).body, tol);
        for (a, b) in [(&narrow, &rest), (&rest, &narrow)] {
            let whole = topo::union(a, b, tol).unwrap();
            assert_eq!(
                creases(&whole.body().unwrap().body, tol),
                [(true, true)],
                "{w}"
            );
        }
    }
}

/// **Pins a defect.** A cap moved up a corner keeps it. Moved up the
/// narrow strip, whose crease is smooth and at rest on its two faces, the
/// door refuses to redraw a straight line. It should build.
#[test]
fn a_cap_moved_up_a_smooth_crease_is_refused() {
    let tol = Tol::witness();
    for d in [0.5, 40.0, -0.5] {
        let (p, crease) = walls::<f64>(1.0, tol);
        let mut body = p.body;
        topo::replace_face_offset(&mut body, p.top_face, d, tol).unwrap();
        topo::validate_geometric(&body, tol).unwrap();
        assert_eq!(corner(&body, crease, tol), (true, true), "by {d}");

        let mut body = walls::<f64>(1e-3, tol).0.body;
        let got = topo::replace_face_offset(&mut body, p.top_face, d, tol);
        assert!(
            matches!(
                got,
                Err(topo::ReplaceFaceError::CarrierLaneUnsupported { .. })
            ),
            "by {d}: {:?}",
            got.err()
        );
    }
}
