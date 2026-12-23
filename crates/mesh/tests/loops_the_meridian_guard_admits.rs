//! **A rim-only cap wearing a spur** — a meridian strut from the rim
//! toward the pole, walked up and back — measured for what `tessellate`
//! answers, beside the valid seamed cap it only looks like.
//!
//! **A cap wearing a strut stands outside `tessellate`'s contract.** The
//! strut is a scaffolding edge (`EdgeCurveSpec::arc_of_circle`), not the
//! face's wrap edge, and its tip is a valence-1 vertex: `topo::validate`
//! passes the body and `topo::validate_closed` refuses it
//! (`ScaffoldingStrutVertex`). The strut that stops short leaves the pole
//! interior, so the cap's lift winds the chart round the pole, and the
//! chart lane's domain read refuses it typed (`DomainUnread`). A STEP
//! file stating it never reaches this lane: import makes the pole the
//! tip of one wrap edge, the seamed statement
//! (`step-import/tests/chart_singularity_vertex.rs`).
//!
//! **The valid body is the seamed cap**: the same shape with a WRAP edge
//! from rim to pole and back (`the_one_face_ball::wrap_tip_hemisphere`,
//! tier-3 valid). It is what a strut reaching the pole only looks like,
//! and it is the body the row holds to "meshes watertight".
//!
//! Every outcome here is read where debug assertions run, which is
//! every profile this workspace builds; the census is a `debug_assert`,
//! so the rows are gated on it.
#![cfg(debug_assertions)]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::SurfaceKind;
use geom_core::Tol;

/// What `tessellate` answers for `body`, reduced to the part that is a
/// disposition: the refusal's variant, the panic's opening words, or —
/// for a mesh — whether the first face on a `kind` surface emitted
/// anything and which `check_mesh` verdict the whole mesh gets. Payload
/// numbers are dropped on purpose: they move with δ and ε, and the rows
/// pin dispositions.
fn disposition(body: &topo::AtRestBody<f64>, kind: SurfaceKind, delta: f64) -> String {
    let tol = Tol::witness();
    let answered = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        mesh::tessellate(body, delta, tol)
    }));
    let word = |debug: String| {
        debug
            .split([' ', '(', '{'])
            .next()
            .unwrap_or_default()
            .to_owned()
    };
    match answered {
        Err(payload) => {
            let said = payload
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| payload.downcast_ref::<&str>().map(|s| (*s).to_owned()))
                .unwrap_or_default();
            format!("panic: {}", said.chars().take(13).collect::<String>())
        }
        Ok(Err(refusal)) => format!("refused: {}", word(format!("{refusal:?}"))),
        Ok(Ok(mesh)) => {
            let emitted = mesh
                .patches
                .iter()
                .find(|p| body.face_surface(p.face).unwrap().kind() == kind)
                .is_some_and(|p| !p.triangles.is_empty());
            let verdict = match mesh::validate::check_mesh(&mesh) {
                Ok(()) => "watertight".to_owned(),
                Err(e) => word(format!("{e:?}")),
            };
            format!(
                "mesh: {kind:?} face {}, {verdict}",
                if emitted { "emitted" } else { "EMPTY" }
            )
        }
    }
}

/// **The valid seamed cap meshes watertight at two δ** (a wrap edge
/// from rim to pole and back, tier-3 valid): a promise, a valid body
/// meshed.
#[test]
fn the_valid_seamed_cap_meshes_watertight() {
    let seamed = topo::test_support::finished(
        "the seamed cap",
        crate::the_one_face_ball::wrap_tip_hemisphere(),
        Tol::witness(),
    );
    for delta in [0.01, 0.1] {
        assert_eq!(
            disposition(&seamed, SurfaceKind::Sphere, delta),
            "mesh: Sphere face emitted, watertight",
            "δ {delta}"
        );
    }
}
