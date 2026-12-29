//! **An opening that a wall stands up beside, through a STEP file**: the
//! part read back opens as the part does, and what it opens to reads back
//! as itself. The rim's faces lie on one plane and face both ways, so a
//! reader that takes a face's side from its plane alone would turn one of
//! them over.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, Tol, UnitVec3, WorkAllowance};
use step_export::{StepOptions, step_string};
use step_import::{ImportOptions, StepImport, import_step};
use sweep::test_support::{finished, prism_at};
use topo::readback::euler_counts;
use topo::{AtRestBody, Body, FaceKey, RimOutline};

fn read_back(what: &str, body: &AtRestBody<f64>) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let text = step_string(body, &StepOptions::default(), tol).unwrap();
    match import_step(&text, &ImportOptions::default(), tol) {
        Ok(StepImport::Solid { body, .. }) => finished(what, body.into_body(), tol),
        other => panic!("{what}: a solid, and not {:?}", other.map(|_| ())),
    }
}

/// [`read_back`], and `None` at a coarse ε where the import cannot tell an
/// edge's end from a step of its section's march
/// (`work/importgate/an-edges-section-is-cut-at-the-edges-own-end-and-refuses-at-some-bands.md`).
fn read_back_unless_cut_in_band(what: &str, body: &AtRestBody<f64>) -> Option<AtRestBody<f64>> {
    let tol = Tol::witness();
    let text = step_string(body, &StepOptions::default(), tol).unwrap();
    if let Err(refused) = import_step(&text, &ImportOptions::default(), tol) {
        let said = refused.render();
        let exit = said.contains("has gone past the edge's own end is undecided");
        assert!(
            exit && tol.eps() > 1e-7,
            "{what}: it reads back, got {said}"
        );
        test_utils::vacuity::stood_down(what, "its import at a coarse ε");
        return None;
    }
    Some(read_back(what, body))
}

fn volume(body: &AtRestBody<f64>) -> f64 {
    let tol = Tol::witness();
    topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol))
        .unwrap()
        .enclosure
        .volume
}

/// The one flat face of `body` that faces along `way` at `height` on it.
fn face(body: &AtRestBody<f64>, way: UnitVec3<f64>, height: f64) -> FaceKey {
    let found: Vec<FaceKey> = body
        .faces()
        .map(|(face, _)| face)
        .filter(|&face| {
            topo::face_normal::face_plane(body, face).is_some_and(|plane| {
                plane.normal.dot(way.get()) > 1.0 - 1e-9
                    && ((plane.origin - Point3::origin()).dot(way.get()) - height).abs() < 1e-9
            })
        })
        .collect();
    let [only] = found[..] else {
        panic!("{} faces at {height}", found.len())
    };
    only
}

fn prism(outline: &[(f64, f64)], z: (f64, f64)) -> Body<f64> {
    let corners = outline.iter().map(|&(x, y)| (Point2::new(x, y), 0.0));
    prism_at(corners.collect(), z.0, z.1 - z.0, Tol::witness())
}

fn less(a: Body<f64>, b: Body<f64>) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let (a, b) = (finished("a part", a, tol), finished("a tool", b, tol));
    let cut = topo::subtract(&a, &b, tol).unwrap();
    finished("the cut", Body::clone(&cut.body().unwrap().body), tol)
}

#[test]
fn an_opening_beside_a_risen_wall_survives_a_step_file() {
    let tol = Tol::witness();
    let ell = [
        (0., 0.),
        (4., 0.),
        (4., 1.5),
        (1.5, 1.5),
        (1.5, 4.),
        (0., 4.),
    ];
    let rect = |x: (f64, f64), y: (f64, f64)| [(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)];
    let block = || prism(&rect((0., 4.), (0., 4.)), (0., 2.));
    // A slot through the foot of the L, nearer to the wall that rises than
    // the walls are thick, so that a hole's outline crosses as well.
    let slot = prism(&rect((1.6, 2.4), (-1., 2.)), (0.6, 1.4));
    let (y, z) = (UnitVec3::exact_y(), UnitVec3::exact_z());
    for (what, body, way, height, opened, ends) in [
        (
            "an L",
            finished("an L", prism(&ell, (0., 2.)), tol),
            y,
            1.5,
            1,
            1,
        ),
        (
            "an L with a slot",
            less(prism(&ell, (0., 2.)), slot),
            y,
            1.5,
            2,
            1,
        ),
        (
            "a pocket",
            less(block(), prism(&rect((1., 3.), (1., 3.)), (1., 3.))),
            z,
            1.,
            0,
            1,
        ),
        (
            "a step",
            less(block(), prism(&rect((1., 5.), (-1., 5.)), (1., 3.))),
            z,
            1.,
            1,
            1,
        ),
    ] {
        let open = |body: &AtRestBody<f64>| {
            let at = face(body, way, height);
            let made = topo::shell_open(
                body,
                0.2,
                &topo::Opening::of([at], topo::OpeningMode::Flat),
                tol,
                WorkAllowance::ONE,
            )
            .unwrap_or_else(|e| panic!("{what}: {e}"));
            let of = |side| {
                let parts = &made.naming.rims[0].parts;
                parts.iter().filter(|part| part.of == side).count()
            };
            assert_eq!(
                (of(RimOutline::Opened), of(RimOutline::Hollow)),
                (opened, ends),
                "{what}"
            );
            made.body
        };
        let native = open(&body);
        for (which, got) in [
            ("read back, then opened", open(&read_back(what, &body))),
            ("opened, then read back", read_back(what, &native)),
        ] {
            let (a, b) = (volume(&got), volume(&native));
            assert!(
                (a - b).abs() < 1e-9 * b,
                "{what}, {which}: {a}, and not {b}"
            );
            assert_eq!(euler_counts(&got), euler_counts(&native), "{what}, {which}");
        }
    }
}

/// The end that a seam slides past a corner of on the inset walls
/// ([`slid_seam`]): the rim's outline is parted otherwise than the face's,
/// and read back it is the same.
#[test]
fn an_opening_where_a_seam_slides_past_a_corner_survives_a_step_file() {
    use sweep::test_support::slid_seam::{Across, slid_end, slid_seam};
    let (tol, t) = (Tol::witness(), 0.01);
    for across in [Across::Groove, Across::Bar] {
        let what = format!("{across:?}");
        let body = slid_seam(across, 0.0, tol);
        let want = volume(&body) - volume(&slid_seam(across, t, tol));
        let open = |body: &AtRestBody<f64>| {
            let opening = topo::Opening::of([slid_end(body)], topo::OpeningMode::Flat);
            let made = topo::shell_open(body, t, &opening, tol, WorkAllowance::ONE)
                .unwrap_or_else(|e| panic!("{what}: {e}"));
            let kinds = |many: bool| {
                let origins = made.naming.rims[0]
                    .parts
                    .iter()
                    .flat_map(|p| &p.hollow_edges);
                let slid = origins.filter(|(_, of)| match of {
                    topo::EdgeOrigin::Edge(_) => false,
                    topo::EdgeOrigin::Whole(_) => many,
                    topo::EdgeOrigin::PartOf(_) => !many,
                });
                slid.count()
            };
            let slid = (kinds(true) > 0, kinds(false) > 0);
            assert_eq!(
                slid,
                (across == Across::Groove, across == Across::Bar),
                "{what}"
            );
            made.body
        };
        let native = open(&body);
        let mut made = vec![("opened", native.clone())];
        // A round crossing a round is a marched edge, which the import cannot
        // always end at a coarse ε.
        let back =
            |which: &str, body| read_back_unless_cut_in_band(&format!("{what}, {which}"), body);
        let first = back("read back, then opened", &body);
        made.extend(first.map(|body| ("read back, then opened", open(&body))));
        let last = back("opened, then read back", &native);
        made.extend(last.map(|body| ("opened, then read back", body)));
        for (which, got) in made {
            assert_eq!(
                topo::validate_geometric(&got, tol),
                Ok(()),
                "{what}, {which}"
            );
            let mesh = mesh::tessellate(&got, 1e-4, tol).unwrap();
            assert_eq!(mesh::validate::check_mesh(&mesh), Ok(()), "{what}, {which}");
            let got_volume = volume(&got);
            assert!(
                (got_volume - want).abs() < 1e-8 * want + 0.6 * tol.eps(),
                "{what}, {which}: {got_volume}, and not {want}"
            );
            assert_eq!(euler_counts(&got), euler_counts(&native), "{what}, {which}");
        }
    }
}
