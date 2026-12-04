//! **The sign of each shell, read off a mesh against its body**
//! (`mesh::validate::check_shell_signs`, `crates/mesh/README.md`
//! `[mesh.winding]`). The meshes here are a brick's and two Booleans' of
//! bricks, moved by hand into what a body thinner than δ meshes as; the
//! bodies that do so by themselves are `split_rulings`' bored ball.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Point3};
use mesh::Mesh;
use mesh::validate::{ShellSignError, check_mesh, check_shell_signs, shell_volumes, signed_volume};
use sweep::test_support::brick;
use topo::{Body, ShellKey};

use crate::reach_probes::{op_of, posed, tol};

const DELTA: f64 = 0.1;

fn meshed(body: &Body<f64>) -> Mesh {
    let mesh = mesh::tessellate(body, DELTA, tol()).expect("bricks mesh");
    check_mesh(&mesh).expect("closed");
    mesh
}

fn cube(lo: f64, hi: f64) -> topo::AtRestBody<f64> {
    posed(
        "a cube",
        brick((lo, hi), (lo, hi), (lo, hi), tol()),
        Affine3::identity(),
    )
}

/// `mesh` with the triangles of `shell`'s faces wound the other way.
fn flipped(body: &Body<f64>, mesh: &Mesh, shell: ShellKey) -> Mesh {
    let mut out = mesh.clone();
    for patch in &mut out.patches {
        if body.get_face(patch.face).unwrap().shell == shell {
            for t in &mut patch.triangles {
                t.swap(1, 2);
            }
        }
    }
    out
}

/// `mesh` with each point of `shell`'s triangles moved by `f`.
fn moved(
    body: &Body<f64>,
    mesh: &Mesh,
    shell: ShellKey,
    f: impl Fn(Point3<f64>) -> Point3<f64>,
) -> Mesh {
    let mut out = mesh.clone();
    let mut done = vec![false; out.positions.len()];
    for patch in &mesh.patches {
        if body.get_face(patch.face).unwrap().shell == shell {
            for &i in patch.triangles.iter().flatten() {
                if !core::mem::replace(&mut done[i as usize], true) {
                    out.positions[i as usize] = f(out.positions[i as usize]);
                }
            }
        }
    }
    out
}

/// The body's shells with their volumes in `mesh`, the largest first.
fn by_size(body: &Body<f64>, mesh: &Mesh) -> Vec<(ShellKey, f64)> {
    let mut shells: Vec<_> = shell_volumes(body, mesh)
        .unwrap()
        .iter()
        .map(|s| (s.shell, s.volume))
        .collect();
    shells.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()));
    shells
}

/// **A shell wound inside out refuses, and one squashed to a sheet
/// refuses as unresolved, whatever sign its rounding left.** A cube of
/// side 2 about the origin, meshed: it passes at volume 8. Every
/// triangle wound the other way is the same closed manifold at −8, and
/// refuses [`ShellSignError::Inverted`] naming the cube's shell as an
/// outer one. Squashed along `z` by 10⁻¹⁷ it is one sheet twice with a
/// volume of 8·10⁻¹⁷, positive and under its rounding (8 epsilons of the
/// coordinate scale times the mesh's area, and the sum's own): it refuses
/// [`ShellSignError::Unresolved`]. Squashed by 10⁻⁹ it is a thin plate
/// f64 resolves, and passes: the check reads no ε and no δ.
///
/// *Breaks if* the sign is not read (the flipped cube passes), or a
/// volume is held against zero and not against its rounding (the sheet
/// passes as positive), or the allowance is of the size of the volumes
/// it judges (the thin plate refuses).
#[test]
fn a_negative_shell_refuses_and_a_sheet_is_unresolved() {
    let body = cube(-1.0, 1.0);
    let mesh = meshed(&body);
    let [(shell, volume)] = by_size(&body, &mesh)[..] else {
        panic!("a cube has one shell");
    };
    assert!(
        (volume - 8.0).abs() < 1e-12,
        "the cube's volume, got {volume}"
    );
    assert_eq!(check_shell_signs(&body, &mesh), Ok(()), "the cube");

    match check_shell_signs(&body, &flipped(&body, &mesh, shell)) {
        Err(ShellSignError::Inverted {
            shell: found,
            outer: true,
        }) => {
            assert_eq!(found.shell, shell, "the flipped cube: the shell named");
            assert!(
                (found.volume + 8.0).abs() < 1e-12,
                "the flipped cube: its volume"
            );
        }
        other => panic!("the flipped cube refuses as inverted, got {other:?}"),
    }

    let squashed = |by: f64| moved(&body, &mesh, shell, |p| Point3::new(p.x, p.y, p.z * by));
    let sheet = squashed(1e-17);
    assert!(
        signed_volume(&sheet) > 0.0,
        "the sheet's volume is positive"
    );
    match check_shell_signs(&body, &sheet) {
        Err(ShellSignError::Unresolved { shell: found }) => {
            assert_eq!(found.shell, shell, "the sheet: the shell named");
            assert!(
                found.volume > 0.0 && found.volume <= found.allowance,
                "the sheet: a positive volume inside its allowance, got {found:?}"
            );
            assert!(
                found.allowance < 1e-12,
                "the sheet: the allowance is rounding's, got {:e}",
                found.allowance
            );
        }
        other => panic!("the sheet refuses as unresolved, got {other:?}"),
    }
    assert_eq!(
        check_shell_signs(&body, &squashed(1e-9)),
        Ok(()),
        "a plate of 2·10⁻⁹"
    );
    let flat = squashed(0.0);
    assert!(
        matches!(
            check_shell_signs(&body, &flat),
            Err(ShellSignError::Unresolved { .. })
        ),
        "a volume of exactly zero is unresolved"
    );
}

/// **A body with a void passes, its cavity's shell negative, and each
/// shell is held to its own sign.** A cube of side 4 less a cube of side
/// 2 inside it is one solid of two shells: the mesh reads +64 and −8 and
/// passes. With the cavity's triangles wound the other way it reads +64
/// and +8, a whole-mesh volume that is positive, and refuses the cavity's
/// shell as a cavity's. With the outer shell's wound the other way it
/// refuses the outer shell as an outer one.
///
/// **A cavity larger in the mesh than its outer shell refuses.** The
/// cavity's points scaled by 3 about the centre read +64 and −216: the
/// cavity reaches outside its material, the largest shell is the
/// negative one, and it refuses as an outer shell.
///
/// *Breaks if* every shell is owed a positive volume (the body refuses),
/// or the volumes are summed over the mesh and not over each shell (the
/// flipped cavity passes), or the outer shell is taken by its place in
/// the solid's list and not by its size (one of the two orders passes
/// the large cavity).
#[test]
fn a_body_with_a_void_passes_and_each_shell_owes_its_own_sign() {
    let body = op_of(&cube(-2.0, 2.0), &cube(-1.0, 1.0), "A ∖ B");
    assert_eq!((body.solids().count(), body.shells().count()), (1, 2));
    let mesh = meshed(&body);
    let [(outer, big), (cavity, small)] = by_size(&body, &mesh)[..] else {
        panic!("two shells");
    };
    assert!(
        (big - 64.0).abs() < 1e-10 && (small + 8.0).abs() < 1e-10,
        "{big}, {small}"
    );
    assert_eq!(check_shell_signs(&body, &mesh), Ok(()), "the hollow cube");

    let filled = flipped(&body, &mesh, cavity);
    assert!(signed_volume(&filled) > 0.0, "the whole mesh is positive");
    match check_shell_signs(&body, &filled) {
        Err(ShellSignError::Inverted {
            shell,
            outer: false,
        }) => {
            assert_eq!(shell.shell, cavity, "the flipped cavity is the shell named");
        }
        other => panic!("a positive cavity refuses, got {other:?}"),
    }
    match check_shell_signs(&body, &flipped(&body, &mesh, outer)) {
        Err(ShellSignError::Inverted { shell, outer: true }) => {
            assert_eq!(
                shell.shell, outer,
                "the flipped outer shell is the shell named"
            );
        }
        other => panic!("a negative outer shell refuses, got {other:?}"),
    }

    let grown = moved(&body, &mesh, cavity, |p| {
        Point3::new(3.0 * p.x, 3.0 * p.y, 3.0 * p.z)
    });
    match check_shell_signs(&body, &grown) {
        Err(ShellSignError::Inverted { shell, outer: true }) => {
            assert_eq!(shell.shell, cavity, "the grown cavity is the shell named");
            assert!(
                (shell.volume + 216.0).abs() < 1e-9,
                "its volume, got {}",
                shell.volume
            );
        }
        other => panic!("a cavity larger than its outer shell refuses, got {other:?}"),
    }
}

/// **A body of two lumps is read a shell at a time.** A cube of side 4
/// and a unit cube apart from it are two solids of one shell each, and
/// the mesh passes. With the unit cube's triangles wound the other way
/// the whole mesh still encloses +63, and the check refuses the unit
/// cube's shell as an outer one: it is its own solid's only shell, not
/// the smaller shell of the large cube's.
///
/// *Breaks if* the sign is read off the whole mesh, or the outer shell is
/// the largest of the body and not of its solid.
#[test]
fn a_body_of_two_lumps_is_read_a_shell_at_a_time() {
    let body = op_of(&cube(-2.0, 2.0), &cube(5.0, 6.0), "A ∪ B");
    assert_eq!((body.solids().count(), body.shells().count()), (2, 2));
    let mesh = meshed(&body);
    assert_eq!(check_shell_signs(&body, &mesh), Ok(()), "two cubes");
    let [(_, big), (small_shell, small)] = by_size(&body, &mesh)[..] else {
        panic!("two shells");
    };
    assert!(
        (big - 64.0).abs() < 1e-10 && (small - 1.0).abs() < 1e-10,
        "{big}, {small}"
    );
    let one_flipped = flipped(&body, &mesh, small_shell);
    assert!(
        (signed_volume(&one_flipped) - 63.0).abs() < 1e-9,
        "the whole mesh"
    );
    match check_shell_signs(&body, &one_flipped) {
        Err(ShellSignError::Inverted { shell, outer: true }) => {
            assert_eq!(
                shell.shell, small_shell,
                "the flipped lump is the shell named"
            );
        }
        other => panic!("a lump wound inside out refuses, got {other:?}"),
    }
}

/// **A mesh of another body's faces refuses by the face.** A patch whose
/// face the body does not hold is no part of any of its shells.
#[test]
fn a_patch_of_a_face_the_body_does_not_hold_refuses() {
    let body = cube(-1.0, 1.0);
    let mut mesh = meshed(&body);
    let foreign = topo::FaceKey::default();
    assert!(
        body.get_face(foreign).is_none(),
        "the null key is no face of the cube"
    );
    mesh.patches[0].face = foreign;
    assert_eq!(
        check_shell_signs(&body, &mesh),
        Err(ShellSignError::ForeignFace { face: foreign })
    );
}
