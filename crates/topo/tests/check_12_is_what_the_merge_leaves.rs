//! **Tier 3's check 12 refuses exactly what `merge_coplanar_faces`
//! glues** (`docs/DESIGN.md`, maximal faces; Ev's PR 7891 ruling 1:
//! "maximal" means exactly what the merge leaves), on CURVED pairs: a
//! sphere dome split in two by a meridian arc, both halves on the
//! sphere's one record facing one way. The merge glues them, so check
//! 12 names that arc, and the merged body passes it. The first cut of
//! the check read planar pairs alone and finished this body (PR 7941's
//! review).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point3, Tol, Vec3};
use topo::construction::{Construct, FaceSurface, MefSite};
use topo::{Body, EdgeKey, LoopBoundary, ValidationError};

/// A unit sphere's cap above `z = ½` (the sphere's axis along `x`, so no
/// pole lies in the cap), its flat disc on `z = ½`, the cap cut in two by
/// the great circle through `(0, 0, 1)` in the `xz`-plane, every edge
/// then described at rest. The split arc's key with it.
fn split_dome() -> (Body<f64>, EdgeKey) {
    let tol = Tol::witness();
    let h = 0.5f64;
    let r = (1.0 - h * h).sqrt();
    let o = Point3::new(0.0, 0.0, 0.0);
    let (x, y, z) = (
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
    );
    let c = Point3::new(0.0, 0.0, h);
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(c + x * r, geom_brep::FaceSense::ALONG).unwrap();
    body.set_face_surface(
        seed.face,
        FaceSurface::New {
            surface: geom::Surface::Sphere {
                frame: geom::Frame::new(o, x, z),
                radius: geom::Radius::fixture(1.0, tol),
            },
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .unwrap();
    let rim = geom::Curve3::circle(c, z, geom_core::Size::fixture(r), x);
    let made = body
        .mef(
            MefSite::Lone {
                r#loop: seed.r#loop,
            },
            geom_brep::EdgeCurveSpec::arc_of_circle(rim, 0.0, core::f64::consts::TAU).unwrap(),
            FaceSurface::New {
                surface: geom::Surface::Plane {
                    frame: geom::Frame::new(c, -z, x),
                },
                sense: geom_brep::FaceSense::ALONG,
            },
            tol,
        )
        .unwrap();
    body.split_edge(made.edge, core::f64::consts::PI, tol)
        .unwrap();
    let outer = body.get_face(seed.face).unwrap().outer;
    let LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary else {
        panic!("the dome's loop is a cycle");
    };
    let cycle = body.loop_cycle(first).unwrap();
    let x_of = |he| {
        let v = body.get_half_edge(he).unwrap().start;
        body.get_point(body.get_vertex(v).unwrap().point).unwrap().x
    };
    let he0 = *cycle.iter().find(|&&he| x_of(he) > 0.0).unwrap();
    let he1 = *cycle.iter().find(|&&he| x_of(he) < 0.0).unwrap();
    let pi = core::f64::consts::PI;
    let meridian = geom::Curve3::circle(o, -y, geom_core::Size::fixture(1.0), x);
    let arc = body
        .mef(
            MefSite::Chords { he1: he0, he2: he1 },
            geom_brep::EdgeCurveSpec::arc_of_circle(meridian, pi / 6.0, 5.0 * pi / 6.0).unwrap(),
            FaceSurface::Inherit,
            tol,
        )
        .unwrap()
        .edge;
    let edges: Vec<EdgeKey> = body.edges().map(|(k, _)| k).collect();
    for e in edges {
        body.describe_at_rest(e, tol).unwrap();
    }
    (body, arc)
}

/// **A curved pair the merge glues is not maximal at rest**: the split
/// dome is a closed solid whose one finding is check 12's, at the
/// meridian arc; the merge kills that arc and nothing else, and its
/// result passes tier 3.
#[test]
fn a_sphere_dome_split_by_a_meridian_is_refused_where_the_merge_glues_it() {
    let tol = Tol::witness();
    let (body, arc) = split_dome();
    assert_eq!(topo::validate_closed(&body), Ok(()), "a closed solid");
    let found = topo::test_support::validate_completed(&body, tol);
    assert!(
        matches!(
            found.as_ref().map_err(Vec::as_slice),
            Err([ValidationError::MergeableFacesAtRest { edge, .. }]) if *edge == arc
        ),
        "check 12 refuses the split, at the arc, and nothing else: {found:?}"
    );
    let mut merged = body.clone();
    let outcome = merged
        .merge_coplanar_faces(tol)
        .expect("the merge glues it");
    let killed: Vec<EdgeKey> = outcome
        .groups
        .iter()
        .flat_map(|g| g.killed_edges.iter().copied())
        .collect();
    assert_eq!(killed, [arc], "the merge kills the arc and nothing else");
    assert!(outcome.skipped.is_empty(), "nothing recorded as skipped");
    assert_eq!(
        topo::test_support::validate_completed(&merged, tol),
        Ok(()),
        "what the merge leaves is maximal"
    );
}
