//! **SHELL-8's differential instrument: the HOLLOW-and-OPENED corpus.**
//! Prints a deterministic dump of every fixture whose sealed arm leaves
//! several solids and whose rim surgery then runs in one of them — the
//! shapes whose lift door is read per solid rather than over the whole
//! result — plus the sealed hollow fixtures they are built from. The
//! same file compiled at the merge base and at the head is diffed line
//! by line; it asserts nothing beyond "the fixture builds", the diff is
//! the verdict. Kept free of every symbol the unit adds, so it compiles
//! on both trees.
//!
//! Run with `--nocapture`, grep `[dump8]`, sort and diff across trees.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Vec3;
use topo::{Body, FaceKey};

use crate::common::shell_operands::{hollow_box, outer_and_void, two_void_box, vessel};
use crate::shell8_common::{cap, tol};
use sweep::test_support::finished;

fn dump(label: &str, body: &Body<f64>) {
    println!(
        "[dump8] {label}: solids={} shells={} faces={} edges={} vertices={}",
        body.solids().count(),
        body.shells().count(),
        body.faces().count(),
        body.edges().count(),
        body.vertices().count()
    );
    for (k, f) in body.faces() {
        println!(
            "[dump8] {label}: face {k:?} shell={:?} sense={} rings={} surface_key={:?} surface={:?}",
            f.shell,
            f.sense.same_sense(),
            f.rings.len(),
            f.surface,
            body.face_surface(k)
        );
    }
    for (k, e) in body.edges() {
        let (fa, fb) = (
            body.face_of_half_edge(e.he_plus).unwrap(),
            body.face_of_half_edge(e.he_minus).unwrap(),
        );
        let (start, end) = body.edge_vertices(k).unwrap();
        let c = body
            .get_curve_geom(e.curve)
            .and_then(|g| g.certified())
            .unwrap();
        println!(
            "[dump8] {label}: edge {k:?} faces=({fa:?},{fb:?}) verts=({start:?},{end:?}) carrier={:?} params={:?} description={:?}",
            c.carrier(),
            c.params(),
            c.description()
        );
    }
    for (k, p) in body.vertex_points() {
        let mut faces = body.faces_of_vertex(k).unwrap();
        faces.sort();
        let mut surfaces: Vec<_> = faces
            .iter()
            .map(|f| body.get_face(*f).unwrap().surface)
            .collect();
        surfaces.sort();
        surfaces.dedup();
        println!(
            "[dump8] {label}: vertex {k:?} point={:?} faces={faces:?} distinct_surfaces={surfaces:?}",
            p
        );
    }
    // A body tier 3 refuses prints its refusal and is not measured.
    match topo::finish(topo::Built::of(topo::Body::clone(body)), tol()) {
        Err(errors) => println!("[dump8] {label}: not at rest {errors:?}"),
        Ok(finished) => match topo::mass_properties(
            &finished,
            tol(),
            topo::test_support::pinned_resolution(tol()),
        ) {
            Ok(p) => println!(
                "[dump8] {label}: volume={:?} pad={:?} area={:?}",
                p.enclosure.volume, p.enclosure.volume_pad, p.enclosure.surface_area
            ),
            Err(e) => println!("[dump8] {label}: props Err {e:?}"),
        },
    }
    println!(
        "[dump8] {label}: tier3={:?}",
        topo::validate_geometric(body, tol())
    );
    crate::common::pcurve_rows::print_rows(label, body);
}

fn opened(label: &str, body: &Body<f64>, t: f64, faces: &[FaceKey]) {
    match crate::common::shell_flat(
        &finished("the operand", body.clone(), tol()),
        t,
        faces,
        tol(),
        geom_core::WorkAllowance::ONE,
    ) {
        Ok(s) => dump(label, &s.body),
        Err(e) => println!(
            "[dump8] {label}: shell_open Err {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        ),
    }
}

/// Every hollow operand this crate builds, sealed and then opened on
/// each of its walls in turn.
#[test]
fn shell8_dump_hollow_and_opened_corpus() {
    let z = Vec3::new(0.0, 0.0, 1.0);
    let y = Vec3::new(0.0, 1.0, 0.0);

    // ---- The planar hollow box: `offset_planes_together` on the way
    // in, the general door on the lift. ----
    let hollow = hollow_box();
    dump("hollow box operand", &hollow);
    let (outer, void) = outer_and_void(&hollow);
    opened("hollow box sealed", &hollow, 0.05, &[]);
    opened(
        "hollow box, outer lid open",
        &hollow,
        0.05,
        &cap(&hollow, outer, z, 4.0),
    );
    opened(
        "hollow box, void ceiling open",
        &hollow,
        0.05,
        &cap(&hollow, void, z, 3.75),
    );

    // ---- Two voids in one solid: three thin solids, then a
    // designation on each wall in turn. ----
    let (two, _) = two_void_box();
    dump("two-void box operand", &two);
    opened("two-void box sealed", &two, 0.15, &[]);
    let shells: Vec<topo::ShellKey> = two.shells().map(|(k, _)| k).collect();
    for (i, &shell) in shells.iter().enumerate() {
        let at = if i == 0 { 4.0 } else { 3.0 };
        opened(
            &format!("two-void box, shell {i} top open"),
            &two,
            0.15,
            &cap(&two, shell, z, at),
        );
    }

    // ---- The hollow vessel: `ChartsTogether` on the way in, and a
    // lift whose door was read over the whole result body and is now
    // read over the designated face's own solid. ----
    let hollow_vessel = topo::shell(
        &finished("the operand", vessel(1.0, 2.0), tol()),
        0.1,
        tol(),
        geom_core::WorkAllowance::ONE,
    )
    .expect("the vessel hollows")
    .body;
    dump("hollow vessel operand", &hollow_vessel);
    let (outer, void) = outer_and_void(&hollow_vessel);
    opened("hollow vessel sealed", &hollow_vessel, 0.02, &[]);
    opened(
        "hollow vessel, outer lid open",
        &hollow_vessel,
        0.02,
        &cap(&hollow_vessel, outer, y, 2.0),
    );
    opened(
        "hollow vessel, void ceiling open",
        &hollow_vessel,
        0.02,
        &cap(&hollow_vessel, void, y, 1.9),
    );
}
