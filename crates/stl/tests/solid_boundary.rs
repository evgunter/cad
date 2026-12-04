//! **The export path's one question of a mesh** (`stl::solid_boundary`):
//! does each shell of the body have an inside in it
//! (`crates/mesh/README.md` `[mesh.winding]`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, Tol};
use mesh::Mesh;
use mesh::validate::{ShellSignError, triangle_count};
use profile::test_support::bulge_loop;
use profile::{Profile, ProfileLoop, SketchPlane};
use stl::{BinaryOptions, NoInside, solid_boundary, write_binary};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::{AtRestBody, Body};

use crate::common::brick;

fn tol() -> Tol {
    Tol::witness()
}

fn finished(what: &str, body: Body<f64>) -> AtRestBody<f64> {
    topo::finish(topo::Built::of(body), tol())
        .unwrap_or_else(|e| panic!("{what}: at rest, got {e:?}"))
}

/// A rod of radius 1 over `z` 0 to 1, less a 16-gon prism of
/// circumradius 0.99 inside it over `z` 0.01 to 0.99: one solid of two
/// shells, a wall 0.01 thick, at rest.
fn thin_walled_rod() -> AtRestBody<f64> {
    let prism_on = |z0: f64, depth: f64, lp: ProfileLoop<f64>| {
        let plane = SketchPlane::xy_at(Point3::new(0.0, 0.0, z0));
        let profile = Profile::new(plane, vec![lp]).validate(tol()).unwrap();
        let side = ExtrudeSide::Along;
        let body = extrude(&profile, Extrusion::Distance { depth, side }, tol())
            .unwrap()
            .body
            .into_body();
        finished("an operand", body)
    };
    let rod = prism_on(
        0.0,
        1.0,
        profile::circle(Point2::new(0.0, 0.0), 1.0, tol())
            .unwrap()
            .into(),
    );
    let corners = (0..16).map(|k| {
        let turn = core::f64::consts::TAU * f64::from(k) / 16.0;
        (Point2::new(0.99 * turn.cos(), 0.99 * turn.sin()), 0.0)
    });
    let core = prism_on(0.01, 0.98, bulge_loop(corners.collect()));
    let hollow = topo::subtract(&rod, &core, tol()).expect("the difference builds");
    let hollow = hollow.body().expect("a body, not the empty result");
    hollow.body.clone()
}

/// The bytes `write_binary` writes for `mesh`.
fn written(mesh: &Mesh) -> Vec<u8> {
    let mut out = Vec::new();
    write_binary(mesh, &BinaryOptions::default(), &mut out).expect("writes");
    out
}

/// **The door refuses a body thinner than δ, naming δ and a shell, and
/// hands it on where δ is finer.** The thin-walled rod
/// ([`thin_walled_rod`]), at rest and built by public doors, its wall 0.01
/// thick. At δ 10⁹ (the viewer's probe), 0.3 and 0.1 the outer
/// cylinder meshes as an octagonal prism of volume 2√2 and the cavity is
/// exact, a 16-gon prism of −2.9405: the whole mesh is negative, and the
/// door refuses [`ShellSignError::Inverted`] on the cavity's shell, the
/// larger of the two in the mesh, with the δ it was handed, and says a
/// finer δ is the lever; a writer handed that mesh without the door writes
/// it. At δ 0.03 and 0.01 the cylinder's polygon is outside the cavity's,
/// and the door answers the mesh, which writes.
///
/// *Breaks if* the door does not call the check (every cell is handed
/// on), or carries another δ than its caller's.
#[test]
fn the_door_refuses_a_body_thinner_than_delta_and_hands_it_on_finer() {
    let rod = thin_walled_rod();
    assert_eq!((rod.solids().count(), rod.shells().count()), (1, 2));
    for delta in [1e9, 0.3, 0.1, 0.03, 0.01] {
        let what = format!("the thin-walled rod, δ {delta}");
        let mesh = mesh::tessellate(&rod, delta, tol())
            .unwrap_or_else(|e| panic!("{what}: meshes, got {e:?}"));
        mesh::validate::check_mesh(&mesh).unwrap_or_else(|e| panic!("{what}: {e:?}"));
        let whole = mesh::validate::signed_volume(&mesh);
        let got = solid_boundary(&rod, &mesh, delta);
        if delta >= 0.1 {
            let Err(NoInside {
                delta: named,
                found: ShellSignError::Inverted { shell: found, .. },
            }) = got
            else {
                panic!("{what}: refuses a shell as inverted, got {got:?}");
            };
            assert_eq!(named.to_bits(), delta.to_bits(), "{what}: the δ named");
            let cavity = 8.0 * 0.99 * 0.99 * (core::f64::consts::TAU / 16.0).sin() * 0.98;
            assert!(
                (found.volume + cavity).abs() < 1e-9,
                "{what}: the cavity's volume, −{cavity}, got {}",
                found.volume
            );
            assert!(
                (whole - (2.0 * core::f64::consts::SQRT_2 - cavity)).abs() < 1e-9,
                "{what}: an octagonal prism less the cavity, got {whole}"
            );
            let said = got.unwrap_err().to_string();
            assert!(
                said.contains(&format!("δ = {delta:e}")) && said.contains("a finer δ is the lever"),
                "{what}: the refusal names δ as the lever, got {said:?}"
            );
            assert_eq!(
                written(&mesh).len(),
                84 + 50 * triangle_count(&mesh),
                "{what}: a writer, not asked through the door, writes it"
            );
        } else {
            let handed = got.unwrap_or_else(|e| panic!("{what}: has an inside, got {e}"));
            assert!(core::ptr::eq(handed, &mesh), "{what}: the mesh handed on");
            assert!(whole > 0.09, "{what}: the wall's volume, got {whole}");
            assert_eq!(
                written(handed).len(),
                84 + 50 * triangle_count(&mesh),
                "{what}: every triangle written"
            );
        }
    }
}

/// **The door refuses a sheet as unresolved, and the writers do not
/// ask.** A cube's mesh squashed along `z` by 10⁻¹⁷ is one sheet counted
/// twice, its volume positive and inside its rounding: the door refuses
/// [`ShellSignError::Unresolved`] with its δ. `write_binary`, handed the
/// same mesh, writes it: the writers hold no body, and the refusal is
/// the door's alone.
///
/// *Breaks if* the door passes a volume that is positive by rounding, or
/// a writer takes up the check.
#[test]
fn the_door_refuses_a_sheet_as_unresolved_and_the_writers_do_not_ask() {
    let cube = finished(
        "a cube",
        brick((-1.0, 1.0), (-1.0, 1.0), (-1.0, 1.0), tol()),
    );
    let mut mesh = mesh::tessellate(&cube, 0.5, tol()).expect("a cube meshes");
    assert_eq!(
        solid_boundary(&cube, &mesh, 0.5).map(|_| ()),
        Ok(()),
        "the cube"
    );
    for p in &mut mesh.positions {
        *p = Point3::new(p.x, p.y, p.z * 1e-17);
    }
    assert!(
        mesh::validate::signed_volume(&mesh) > 0.0,
        "positive by rounding"
    );
    let got = solid_boundary(&cube, &mesh, 0.5);
    let Err(NoInside {
        delta,
        found: ShellSignError::Unresolved { shell },
    }) = got
    else {
        panic!("the sheet refuses as unresolved, got {got:?}");
    };
    assert_eq!(delta.to_bits(), 0.5f64.to_bits(), "the δ named");
    assert!(
        shell.volume <= shell.allowance,
        "inside its rounding: {shell:?}"
    );
    assert!(
        got.unwrap_err()
            .to_string()
            .contains("a finer δ is the lever"),
        "the refusal names δ as the lever"
    );
    assert_eq!(
        written(&mesh).len(),
        84 + 50 * 12,
        "the writer writes the sheet"
    );
}

/// **The check has one caller, and it is the export door.** Over the
/// sources of every crate and of the demos, outside tests, the only call
/// of `check_shell_signs` is `stl::solid_boundary`'s, and
/// `solid_boundary` is called by nothing in `mesh` or `viewer`:
/// `tessellate` returns a mesh with no inside for a body thinner than δ,
/// and the viewer asks for every body at a δ far above its size
/// (`viewer::scene::SCALE_PROBE_DELTA`).
///
/// *Breaks if* `tessellate`, the viewer or any other reader takes up the
/// check, or the export path calls it from a second place.
#[test]
fn the_check_has_one_caller_and_it_is_the_export_door() {
    use test_utils::source::{code_only, repo_root, rust_sources};
    let root = repo_root(env!("CARGO_MANIFEST_DIR"));
    let calls = |needle: &str, dirs: &[String]| -> Vec<String> {
        let mut found = Vec::new();
        for dir in dirs {
            for path in rust_sources(&root.join(dir)) {
                let text = std::fs::read_to_string(&path).unwrap();
                if !text.contains(needle) {
                    continue;
                }
                let code = code_only(&text);
                let hits = code
                    .match_indices(needle)
                    .filter(|(at, _)| !code[..*at].ends_with("fn "))
                    .count();
                if hits > 0 {
                    let rel = path.strip_prefix(&root).unwrap().to_string_lossy();
                    found.push(format!("{rel}: {hits}"));
                }
            }
        }
        found
    };
    // Each crate's `src` and the demos' (a crate reaches `mesh` through
    // `pncad` too): not their tests, which call the check to hold it.
    let mut every_src: Vec<String> = std::fs::read_dir(root.join("crates"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .map(|name| format!("crates/{name}/src"))
        .filter(|src| root.join(src).is_dir())
        .chain(["demos/tour/src".to_owned(), "demos/wild/src".to_owned()])
        .collect();
    every_src.sort();
    assert!(
        [
            "crates/mesh/src",
            "crates/viewer/src",
            "crates/stl/src",
            "crates/pncad/src"
        ]
        .iter()
        .all(|src| every_src.iter().any(|walked| walked == src)),
        "the readers of a mesh are walked: {every_src:?}"
    );
    assert_eq!(
        calls("check_shell_signs(", &every_src),
        ["crates/stl/src/solid.rs: 1"],
        "the callers of the check"
    );
    assert_eq!(
        calls(
            "solid_boundary(",
            &["crates/mesh/src".to_owned(), "crates/viewer/src".to_owned()]
        ),
        Vec::<String>::new(),
        "the door's callers in `mesh` and `viewer`"
    );
}
