//! **The export path's one question of a mesh** (`stl::solid_boundary`):
//! does each shell of the body have an inside in it
//! (`crates/mesh/README.md` `[mesh.winding]`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, Tol};
use mesh::Mesh;
use mesh::validate::{ShellSignError, triangle_count};
use profile::test_support::bulge_loop;
use stl::{BinaryOptions, NoInside, solid_boundary, write_binary};
use sweep::{Revolution, revolve};
use topo::construction::Construct;
use topo::{AtRestBody, Body};

use crate::common::{axis_y, brick, validated};

fn tol() -> Tol {
    Tol::witness()
}

fn finished(what: &str, body: Body<f64>) -> AtRestBody<f64> {
    topo::finish(topo::Built::of(body), tol())
        .unwrap_or_else(|e| panic!("{what}: at rest, got {e:?}"))
}

/// A ball of radius 1.05 bored through along `y` at radius 1, a shell
/// 0.05 thick, with a sphere face round the bore (`sign` −1) or a torus
/// face (+1): `mesh`'s `split_rulings::bored_ball`.
fn bored_ball(sign: f64) -> Body<f64> {
    let h = (1.05f64 * 1.05 - 1.0).sqrt();
    let theta = 2.0 * h.atan2(1.0);
    let lp = bulge_loop(vec![
        (Point2::new(1.0, -h), 0.0),
        (Point2::new(1.0, h), sign * (theta / 4.0).tan()),
    ]);
    revolve(&validated(vec![lp]), axis_y(), Revolution::Full, tol())
        .unwrap()
        .body
        .into_body()
}

/// `ball` with its bore's seam split at its middle: the same faces under
/// the same keys, and no finished body (the vertex `split_edge` leaves).
fn seam_split(ball: &Body<f64>) -> Body<f64> {
    let mut split = ball.clone();
    let lines: Vec<_> = split
        .edges()
        .filter(|(_, e)| {
            matches!(
                split
                    .get_curve_geom(e.curve)
                    .and_then(|g| g.certified())
                    .map(|c| c.carrier()),
                Some(geom::Curve3::Line(..))
            )
        })
        .map(|(ek, _)| ek)
        .collect();
    let [seam] = lines[..] else {
        panic!("the bore has one seam");
    };
    let (t0, t1) = split
        .get_curve_geom(split.get_edge(seam).unwrap().curve)
        .unwrap()
        .certified()
        .unwrap()
        .params();
    split.split_edge(seam, t0 + (t1 - t0) * 0.5, tol()).unwrap();
    split
}

/// The bytes `write_binary` writes for `mesh`.
fn written(mesh: &Mesh) -> Vec<u8> {
    let mut out = Vec::new();
    write_binary(mesh, &BinaryOptions::default(), &mut out).expect("writes");
    out
}

/// **The door refuses a ball thinner than δ, naming δ and its shell, and
/// hands it on where δ is finer.** The bored ball (a shell 0.05 thick)
/// at rest, with the mesh `tessellate` returns for it with its seam
/// split: a closed manifold within δ of the ball's faces, under the
/// ball's own face keys. With a sphere face round the bore, at δ 3, 1,
/// 0.3 and 0.1 that mesh is one sheet counted twice with a negative
/// volume: the door refuses [`ShellSignError::Inverted`] on the ball's
/// shell, as an outer one, with the δ it was handed, and says a finer δ
/// is the lever. At δ 0.05 and 0.01, and with a torus face round the
/// bore at every δ, the mesh has an inside and the door answers the mesh,
/// which writes.
///
/// The mesh is the split ball's because no at-rest body is known to mesh
/// with no inside by itself: at those δ `tessellate` refuses the unsplit
/// ball, and the split one does not finish. The door reads the mesh it
/// is handed against the body it is handed.
///
/// *Breaks if* the door does not call the check (every cell is handed
/// on), or carries another δ than its caller's.
#[test]
fn the_door_refuses_a_ball_thinner_than_delta_and_hands_it_on_finer() {
    for sign in [-1.0, 1.0] {
        let ball = bored_ball(sign);
        let split = seam_split(&ball);
        let at_rest: AtRestBody<f64> = finished("the bored ball", ball);
        let [(shell, _)] = at_rest.shells().collect::<Vec<_>>()[..] else {
            panic!("the ball has one shell");
        };
        for delta in [3.0, 1.0, 0.3, 0.1, 0.05, 0.01] {
            let what = format!("the ball bored with sign {sign}, δ {delta}");
            let mesh = mesh::tessellate(&split, delta, tol())
                .unwrap_or_else(|e| panic!("{what}: meshes, got {e:?}"));
            mesh::validate::check_mesh(&mesh).unwrap_or_else(|e| panic!("{what}: {e:?}"));
            let got = solid_boundary(&at_rest, &mesh, delta);
            if sign < 0.0 && delta >= 0.1 {
                let Err(NoInside {
                    delta: named,
                    found:
                        ShellSignError::Inverted {
                            shell: found,
                            outer: true,
                        },
                }) = got
                else {
                    panic!("{what}: refuses its shell as inverted, got {got:?}");
                };
                assert_eq!(named.to_bits(), delta.to_bits(), "{what}: the δ named");
                assert_eq!(found.shell, shell, "{what}: the shell named");
                assert!(
                    found.volume < -0.03,
                    "{what}: its volume, got {}",
                    found.volume
                );
                let said = got.unwrap_err().to_string();
                assert!(
                    said.contains(&format!("δ = {delta:e}"))
                        && said.contains("a finer δ is the lever"),
                    "{what}: the refusal names δ as the lever, got {said:?}"
                );
            } else {
                let handed = got.unwrap_or_else(|e| panic!("{what}: has an inside, got {e}"));
                assert!(core::ptr::eq(handed, &mesh), "{what}: the mesh handed on");
                assert_eq!(
                    written(handed).len(),
                    84 + 50 * triangle_count(&mesh),
                    "{what}: every triangle written"
                );
            }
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
