//! A ball of radius 10 mm with poles on ±z, the cap `x > 8` cut away and
//! its sphere split at the equator into two faces on ONE spherical
//! surface (`side_cut_equator_split.step`), or with its lower face split
//! again along the meridian through the south pole
//! (`side_cut_meridian_split.step`). Each file puts a chart pole inside a
//! face, or inside an edge, without making it a vertex. A chart
//! singularity in a face is a vertex of it, so import makes each pole one
//! (`chart_singularity_vertex.rs`): a face holding a pole reaches it by
//! one wrap edge walked out and back, and an edge through one is split
//! there. Tier 3 reads the sphere's seam region's side, so a flipped
//! sphere face is named, alone or with the rest.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Tol;
use step_import::{ImportOptions, StepImport, import_step};

/// Each file, with the number of faces its sphere comes in AS THE FILE
/// STATES IT: the two halves the equator split states, or those with the
/// lower half split again along its meridian. The import ends with the
/// merge (`docs/DESIGN.md`, maximal faces), which glues the equator's
/// two halves into one face and records it (`MergedFaces`); the
/// meridian file's three faces it leaves standing. The kernel's count is
/// read through those records ([`import`]).
const FILES: [(&str, usize); 2] = [
    ("side_cut_equator_split.step", 2),
    ("side_cut_meridian_split.step", 3),
];

/// The sphere's faces in the kernel, as measured (PR 7941): the
/// equator file's two halves merged into one, the meridian file's three
/// left standing. Pinned beside the count [`import_with`] reads off the
/// import's records, so the two cannot drift together.
fn kernel_faces(name: &str) -> usize {
    match name {
        "side_cut_equator_split.step" => 1,
        "side_cut_meridian_split.step" => 3,
        other => panic!("no measured count for {other}"),
    }
}

/// The file `name` imported, with the number of faces its sphere comes
/// in in the kernel: `stated` less what the import's `MergedFaces`
/// records absorbed (each run of `n` faces is one).
fn import_with(name: &str, stated: usize) -> (topo::Body<f64>, usize) {
    let path = format!(
        "{}/tests/fixtures/seam-region/{name}",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).unwrap();
    let imported = import_step(&text, &ImportOptions::default(), Tol::witness())
        .unwrap_or_else(|e| panic!("{name} does not import: {e:?}"));
    let absorbed: usize = imported
        .normalizations()
        .iter()
        .filter(|n| n.kind == step_import::NormalizationKind::MergedFaces)
        .map(|n| n.file_census.faces - n.kernel_census.faces)
        .sum();
    match imported {
        StepImport::Solid { body, .. } => (body.into_body(), stated.saturating_sub(absorbed)),
        other => panic!("{name} does not import as a solid: {other:?}"),
    }
}

/// The file `name` imported.
fn import(name: &str) -> topo::Body<f64> {
    import_with(name, 0).0
}

/// The faces of the sphere: the body's faces on a sphere.
fn sphere_faces(body: &topo::Body<f64>) -> Vec<topo::FaceKey> {
    body.faces()
        .map(|(k, _)| k)
        .filter(|&k| body.face_surface(k).map(geom::Surface::kind) == Ok(geom::SurfaceKind::Sphere))
        .collect()
}

#[test]
fn a_side_cut_ball_holding_its_poles_inside_its_faces_imports_and_measures() {
    let tol = Tol::witness();
    let (r, h) = (0.010_f64, 0.002_f64);
    let exact = core::f64::consts::PI * (4.0 * r * r * r - h * h * (3.0 * r - h)) / 3.0;
    for (name, _) in FILES {
        let body = import(name);
        topo::validate_geometric(&body, tol)
            .unwrap_or_else(|e| panic!("{name}: tier 3 refuses it: {e:?}"));
        let volume = topo::test_support::pinned_volume(
            "the measured body",
            &topo::test_support::finished("the measured body", body.clone(), tol),
            tol,
        )
        .volume;
        assert!(
            (volume - exact).abs() <= 1e-9 * exact,
            "{name}: measures {volume}, the closed form is {exact}"
        );
    }
}

/// Each sphere face flipped alone: the region's side is read at a pole
/// on one of its interior edges, and the flipped face is named.
#[test]
fn a_flipped_sphere_face_is_named_by_its_regions_side() {
    let tol = Tol::witness();
    for (name, stated) in FILES {
        let (body, faces) = import_with(name, stated);
        let sphere = sphere_faces(&body);
        assert_eq!(
            sphere.len(),
            faces,
            "{name}: the sphere's faces: {sphere:?}"
        );
        assert_eq!(
            faces,
            kernel_faces(name),
            "{name}: the records' count is the measured one"
        );
        for face in sphere {
            let flipped = body
                .flipped_face_sense_for_tests(face, geom_core::Tol::witness())
                .unwrap();
            let errs = topo::validate_geometric(&flipped, tol).unwrap_err();
            assert!(
                errs.iter().any(
                    |e| matches!(e, topo::ValidationError::CurvedSenseInverted { face: f } if *f == face)
                ),
                "{name}: {face:?} flipped is not named CurvedSenseInverted: {errs:?}"
            );
        }
    }
}

/// Every sphere face flipped: each claims its complement, which holds
/// the pole the face does not reach, off any vertex of it, so each face
/// is named twice: by the region's side and by that pole. (The cover
/// census leaves this region unread: `seam_region` reads no region whose
/// faces walk a wrap edge out and back; see
/// `the_cover_census_reads_a_seam_region_holding_a_wrap_tip`.)
#[test]
fn the_side_cut_ball_flipped_whole_names_each_face_by_its_side_and_its_pole() {
    let tol = Tol::witness();
    for (name, stated) in FILES {
        let (body, faces) = import_with(name, stated);
        let sphere = sphere_faces(&body);
        assert_eq!(
            sphere.len(),
            faces,
            "{name}: the sphere's faces: {sphere:?}"
        );
        assert_eq!(
            faces,
            kernel_faces(name),
            "{name}: the records' count is the measured one"
        );
        let flipped = sphere.iter().fold(body.clone(), |b, &k| {
            b.flipped_face_sense_for_tests(k, geom_core::Tol::witness())
                .unwrap()
        });
        let errs = topo::validate_geometric(&flipped, tol).unwrap_err();
        for face in sphere {
            assert!(
                errs.iter().any(
                    |e| matches!(e, topo::ValidationError::CurvedSenseInverted { face: f } if *f == face)
                ),
                "{name}: {face:?} is not named CurvedSenseInverted: {errs:?}"
            );
            // A region of one face holds both poles as vertices, so its
            // complement holds none: the pole names only a face of a
            // region of several.
            if faces > 1 {
                assert!(
                    errs.iter().any(|e| matches!(
                        e,
                        topo::ValidationError::ChartSingularityNotAVertex { face: f, .. } if *f == face
                    )),
                    "{name}: {face:?} is not named by the pole its complement holds: {errs:?}"
                );
            }
        }
    }
}

/// **The cover census reads a seam region holding a wrap tip.** Every
/// sphere face flipped claims its complement, so the region is claimed
/// once per face, and check 6's census should say so
/// (`SeamRegionOvercovered`). Pinned red at every ε: `seam_region`
/// leaves a region whose faces walk a minted wrap edge out and back
/// unread, so the census names nothing
/// (`work/measuredoor/a-seam-region-holding-a-minted-wrap-tip-leaves-the-cover-census-unread.md`).
/// The meridian file's three faces witness it. The equator file's two
/// halves import as one face (the import's merge), a region claimed
/// once, with no over-cover to read, so it is skipped.
#[test]
fn the_cover_census_reads_a_seam_region_holding_a_wrap_tip() {
    let tol = Tol::witness();
    test_utils::pinned_red::row(
        tol.eps(),
        &test_utils::pinned_red::every_row(),
        "the flipped side-cut ball's cover census",
        &["side_cut_meridian_split.step: the census reads no over-cover"],
        || {
            for (name, stated) in FILES {
                let (body, faces) = import_with(name, stated);
                assert_eq!(faces, kernel_faces(name), "{name}: the records' count");
                if faces < 2 {
                    continue;
                }
                let sphere = sphere_faces(&body);
                let flipped = sphere.iter().fold(body.clone(), |b, &k| {
                    b.flipped_face_sense_for_tests(k, geom_core::Tol::witness())
                        .unwrap()
                });
                let errs = topo::validate_geometric(&flipped, tol).unwrap_err();
                assert!(
                    errs.iter().any(|e| matches!(
                        e,
                        topo::ValidationError::SeamRegionOvercovered { times, .. } if *times == faces
                    )),
                    "{name}: the census reads no over-cover: {errs:?}"
                );
            }
        },
    );
}

/// **A finished ball of two lunes hollows** (`two_lunes.step`: the unit
/// ball in two lunes of one sphere meeting along a meridian, pole to
/// pole). The merge would close the period across both meridians, so it
/// records the run as skipped and check 12 lets the lunes stand: a
/// finished operand whose poles are vertices whose only surface is the
/// sphere. `shell` takes it at `t = 0.001`: the result is tier-3 valid,
/// two shells of two lunes each, at the closed form `4/3·π(1 − 0.999³)`.
/// The import witness of `shell`'s sphere arms on a finished operand,
/// after the hand-cut two-arc sphere's `shell` rows went with check 12.
/// `f64` alone: no door imports or builds this body at `Interval`.
#[test]
fn a_ball_of_two_lunes_imports_finished_and_hollows() {
    let tol = Tol::witness();
    let body = import("two_lunes.step");
    let sphere = sphere_faces(&body);
    assert_eq!(sphere.len(), 2, "the two lunes stand at rest: {sphere:?}");
    let poles: Vec<_> = body
        .vertex_points()
        .filter(|(v, _)| {
            body.half_edges()
                .filter(|(_, d)| d.start == *v)
                .filter_map(|(h, _)| body.face_of_half_edge(h))
                .all(|f| sphere.contains(&f))
        })
        .collect();
    assert_eq!(
        poles.len(),
        2,
        "both poles are sphere-only vertices: {poles:?}"
    );
    let shelled = topo::shell(
        &topo::test_support::finished("the lunes", body, tol),
        0.001,
        tol,
        geom_core::WorkAllowance::ONE,
    )
    .expect("the ball of two lunes hollows");
    let out = topo::Body::clone(&shelled.body);
    assert_eq!(
        topo::validate_geometric(&out, tol),
        Ok(()),
        "the hollow is tier-3 valid"
    );
    assert_eq!(out.shells().count(), 2, "outer and cavity");
    assert_eq!(out.faces().count(), 4, "two lunes on each shell");
    let volume = topo::test_support::pinned_volume(
        "the hollow",
        &topo::test_support::finished("the hollow", out, tol),
        tol,
    )
    .volume;
    let want = 4.0 / 3.0 * core::f64::consts::PI * (1.0 - 0.999_f64.powi(3));
    assert!(
        (volume - want).abs() <= 1e-9 * want,
        "the hollow measures {volume}, the closed form is {want}"
    );
}
