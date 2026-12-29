//! SHELLFIX PR-1's bit-identity corpus: the sealed box, the box cup,
//! the box tube, the sealed vessel and the sealed tube (#1048's
//! acceptance shapes plus the sealed revolves), each written through
//! [`crate::common::bitdump`] to `$BITDUMP_DIR/<name>.txt`. Run at a
//! merge base and at a head, then `diff`. Unarmed when the variable is
//! unset (an explicit clean skip).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, dead_code)]

use geom_core::Tol;
use sweep::test_support::block;
use topo::{Body, FaceKey};

use crate::common::bitdump::{dump, dump_dir, save};
use crate::common::shell_operands::{tube, vessel};
use sweep::test_support::finished;

fn plane_face_at_z(body: &Body<f64>, z: f64) -> FaceKey {
    body.faces()
        .find(|(fk, _)| {
            matches!(
                body.face_surface(*fk),
                Ok(geom::Surface::Plane { frame, .. })
                    if (frame.origin().z - z).abs() < 1e-9 && frame.axis().x.abs() < 1e-9 && frame.axis().y.abs() < 1e-9
            )
        })
        .map(|(k, _)| k)
        .unwrap()
}

#[test]
fn shellfix1_bitdump_corpus() {
    let Some(dir) = dump_dir() else {
        println!("[shellfix1_bitdump] BITDUMP_DIR unset; clean skip");
        return;
    };
    let write_dump = |name: &str, body: &Body<f64>| save(&dir, name, &dump(body));
    let (w, d, h, t) = (2.0, 3.0, 4.0, 0.25);
    let body = block::<f64>(w, d, h, Tol::witness());
    write_dump(
        "sealed_box",
        &topo::shell(
            &finished("the operand", body.clone(), Tol::witness()),
            t,
            Tol::witness(),
            geom_core::WorkAllowance::ONE,
        )
        .unwrap()
        .body
        .into_body(),
    );
    let top = plane_face_at_z(&body, h);
    let bottom = plane_face_at_z(&body, 0.0);
    write_dump(
        "box_cup",
        &crate::common::shell_flat(
            &finished("the operand", body.clone(), Tol::witness()),
            t,
            &[top],
            Tol::witness(),
            geom_core::WorkAllowance::ONE,
        )
        .unwrap()
        .body,
    );
    write_dump(
        "box_tube",
        &crate::common::shell_flat(
            &finished("the operand", body.clone(), Tol::witness()),
            t,
            &[top, bottom],
            Tol::witness(),
            geom_core::WorkAllowance::ONE,
        )
        .unwrap()
        .body,
    );
    write_dump(
        "sealed_vessel",
        &topo::shell(
            &finished("the operand", vessel(1.0, 2.0), Tol::witness()),
            0.2,
            Tol::witness(),
            geom_core::WorkAllowance::ONE,
        )
        .unwrap()
        .body,
    );
    write_dump(
        "sealed_tube",
        &topo::shell(
            &finished("the operand", tube(0.6, 1.0, 2.0), Tol::witness()),
            0.1,
            Tol::witness(),
            geom_core::WorkAllowance::ONE,
        )
        .unwrap()
        .body,
    );
}
