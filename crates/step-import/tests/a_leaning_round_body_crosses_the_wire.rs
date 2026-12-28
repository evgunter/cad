//! **An extrusion of arcs along a leaning vector exports, re-imports and
//! meshes**: an obround bored by a circle, from the slightest lean whose
//! walls are elliptic cylinders to a far one, and a leaf of two arcs, whose
//! walls meet each other.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom::Surface;
use geom_core::{Point2, Tol, Vec3};
use profile::test_support::bulge_loop;
use profile::{Profile, ProfileLoop, SketchPlane};
use step_export::{StepOptions, step_string};
use step_import::{ImportOptions, StepImport, StepImportError, import_step};
use sweep::{Extrusion, extrude};
use topo::AtRestBody;

fn loop_of(corners: &[(f64, f64, f64)]) -> ProfileLoop<f64> {
    bulge_loop(
        corners
            .iter()
            .map(|&(x, y, bulge)| (Point2::new(x, y), bulge))
            .collect(),
    )
}

fn along(loops: Vec<ProfileLoop<f64>>, v: Vec3<f64>) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let profile = Profile::new(SketchPlane::xy(), loops)
        .validate(tol)
        .unwrap();
    extrude(&profile, Extrusion::Vector(v), tol)
        .unwrap_or_else(|e| panic!("along {v:?}: {e}"))
        .body
}

fn through_the_wire(body: &AtRestBody<f64>) -> Result<AtRestBody<f64>, StepImportError> {
    let tol = Tol::witness();
    let text = step_string(body, &StepOptions::default(), tol).expect("the body exports");
    match import_step(&text, &ImportOptions::default(), tol)? {
        StepImport::Solid { body, .. } => Ok(body),
        StepImport::Wireframe { .. } => panic!("the file states a solid"),
    }
}

/// How many faces lie on an elliptic cylinder, and how many on a circular
/// one.
fn round_faces(body: &AtRestBody<f64>) -> (usize, usize) {
    let count = |want: geom::SurfaceKind| {
        body.faces()
            .filter(|(f, _)| body.face_surface(*f).unwrap().kind() == want)
            .count()
    };
    (
        count(geom::SurfaceKind::EllipticCylinder),
        count(geom::SurfaceKind::Cylinder),
    )
}

/// The certified volume and area, each with its pad.
fn measures(body: &AtRestBody<f64>) -> [(f64, f64); 2] {
    let tol = Tol::witness();
    let got = topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol))
        .expect("the body measures")
        .enclosure;
    [
        (got.volume, got.volume_pad),
        (got.surface_area, got.area_pad),
    ]
}

/// An elliptic wall reads back elliptic where its section's semi-axes are two
/// numbers, and circular where a slight lean rounds them to one, which is the
/// circle the file then states. Between that and a lean the band does not
/// see a body may refuse
/// (`work/importgate/a-round-body-leaned-by-less-than-the-band-refuses-to-re-import-as-ambiguous.md`).
///
/// Mutant: an extruded ellipse imported by the kernel's reading of its form.
#[test]
fn a_leaned_bored_obround_round_trips_and_meshes() {
    let tol = Tol::witness();
    let base = 2.0 + PI * 0.25 - PI * 0.04;
    for lean in [12.0 * tol.eps(), 1e-4, 0.03, 0.7, 4.0] {
        for (c, s, rise) in [(0.6, 0.8, 1.5), (0.0, -1.0, -1.5)] {
            let what = format!("leaned {lean} toward ({c}, {s}), rise {rise}");
            let obround = loop_of(&[
                (-1.0, -0.5, 0.0),
                (1.0, -0.5, 1.0),
                (1.0, 0.5, 0.0),
                (-1.0, 0.5, 1.0),
            ]);
            let bore = loop_of(&[(0.7, 0.1, 1.0), (0.3, 0.1, 1.0)]);
            let v = Vec3::new(lean * c, lean * s, rise);
            let built = along(vec![obround, bore], v);
            assert_eq!(round_faces(&built), (4, 0), "{what}");

            let back = through_the_wire(&built).unwrap_or_else(|e| panic!("{what}: {e}"));
            let rounded = built
                .faces()
                .filter(|(f, _)| match built.face_surface(*f).unwrap() {
                    Surface::EllipticCylinder { section, .. } => {
                        section.semi_u() == section.semi_v()
                    }
                    _ => false,
                })
                .count();
            assert!(rounded == 0 || lean < 1e-7, "{what}: {rounded} rounded");
            assert_eq!(round_faces(&back), (4 - rounded, rounded), "{what}: walls");
            let volume = (base * 1.5, 0.0);
            let ((built_v, built_a), (back_v, back_a)) = {
                let ([v, a], [w, b]) = (measures(&built), measures(&back));
                ((v, a), (w, b))
            };
            for (name, got, want) in [
                ("built volume", built_v, volume),
                ("imported volume", back_v, volume),
                ("imported area", back_a, built_a),
            ] {
                let slack = got.1 + want.1 + 1e-11 * want.0;
                assert!((got.0 - want.0).abs() <= slack, "{what}: {name}: {got:?}");
            }

            let delta = 1e-2;
            let mesh = mesh::tessellate(&back, delta, tol)
                .unwrap_or_else(|e| panic!("{what}: the mesh: {e:?}"));
            mesh::validate::check_mesh(&mesh).unwrap_or_else(|e| panic!("{what}: closed: {e:?}"));
            mesh::validate::check_volume(&mesh, built_v.0, built_a.0, delta)
                .unwrap_or_else(|e| panic!("{what}: the mesh's volume: {e:?}"));
        }
    }
}

/// **A leaf of two arcs extruded along a leaning vector crosses the wire**:
/// its two elliptic walls meet each other along rulings, and an edge is built
/// from its faces' section. The volume is the arcs' two circular segments
/// over the height.
#[test]
fn a_leaned_leaf_round_trips_and_meshes() {
    let bulges = [0.3, 0.2];
    let leaf = loop_of(&[(0.0, 0.0, bulges[0]), (1.0, 0.0, bulges[1])]);
    let built = along(vec![leaf], Vec3::new(0.3, 0.4, 1.0));
    let back = through_the_wire(&built).unwrap_or_else(|e| panic!("the leaf: {e}"));
    let segment = |b: f64| {
        let (half, r) = (2.0 * b.atan(), (1.0 + b * b) / (4.0 * b));
        r * r * (half - half.sin() * half.cos())
    };
    let volume: f64 = bulges.into_iter().map(segment).sum();
    let ([built_v, built_a], [back_v, back_a]) = (measures(&built), measures(&back));
    for (what, got, want) in [
        ("the built volume", built_v, (volume, 0.0)),
        ("the imported volume", back_v, (volume, 0.0)),
        ("the imported area", back_a, built_a),
    ] {
        let slack = got.1 + want.1 + 1e-11 * want.0;
        assert!((got.0 - want.0).abs() <= slack, "{what}: {got:?}, {want:?}");
    }
    for (what, body) in [("built", &built), ("imported", &back)] {
        let walls = body
            .faces()
            .filter(|(f, _)| {
                matches!(
                    body.face_surface(*f).unwrap(),
                    Surface::EllipticCylinder { .. }
                )
            })
            .count();
        assert_eq!(walls, 2, "{what}: a leaf's two walls");
        let mesh = mesh::tessellate(body, 1e-3, Tol::witness())
            .unwrap_or_else(|e| panic!("{what}: the mesh: {e:?}"));
        mesh::validate::check_mesh(&mesh).unwrap_or_else(|e| panic!("{what}: closed: {e:?}"));
    }
}

/// **The halves of a leaned obround cross the wire and mesh**, cut level,
/// leaning and along its walls.
#[test]
fn a_split_leaned_obrounds_halves_round_trip_and_mesh() {
    let tol = Tol::witness();
    let obround = loop_of(&[
        (-1.0, -0.5, 0.0),
        (1.0, -0.5, 1.0),
        (1.0, 0.5, 0.0),
        (-1.0, 0.5, 1.0),
    ]);
    let v = Vec3::new(0.7, -0.4, 2.0);
    let built = along(vec![obround], v);
    let middle = geom_core::Point3::origin() + v * 0.5;
    for (what, n) in [
        ("level", Vec3::unit_z()),
        ("leaning", Vec3::new(0.1, 0.05, 1.0)),
        ("along the wall", v.cross(Vec3::new(0.3, 1.0, 0.0))),
    ] {
        let plane = topo::test_support::split_plane(middle, n, tol);
        let cut =
            topo::splitting::split(&built, &plane, tol).unwrap_or_else(|e| panic!("{what}: {e}"));
        for side in [&cut.above, &cut.below] {
            let half = side
                .body()
                .unwrap_or_else(|| panic!("{what}: a side is empty"));
            let back = through_the_wire(half).unwrap_or_else(|e| panic!("{what}: {e}"));
            assert_eq!(round_faces(&back), round_faces(half), "{what}: walls");
            let ([built_v, built_a], [back_v, back_a]) = (measures(half), measures(&back));
            for ((got, pad), (want, more)) in [(back_v, built_v), (back_a, built_a)] {
                assert!(
                    (got - want).abs() <= pad + more + 1e-11 * want,
                    "{what}: {got} against {want}"
                );
            }
            let delta = 1e-2;
            let mesh = mesh::tessellate(half, delta, tol)
                .unwrap_or_else(|e| panic!("{what}: the mesh: {e:?}"));
            mesh::validate::check_mesh(&mesh).unwrap_or_else(|e| panic!("{what}: closed: {e:?}"));
            mesh::validate::check_volume(&mesh, built_v.0, built_a.0, delta)
                .unwrap_or_else(|e| panic!("{what}: the mesh's volume: {e:?}"));
        }
    }
}
