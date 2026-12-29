//! What the rows that shell a part and hold it to a volume share.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Tol;
use topo::{AtRestBody, Body, FaceKey};

/// The flat face of `body` at the height `high`, its top.
pub(crate) fn flat_top(body: &Body<f64>, high: f64) -> FaceKey {
    body.faces()
        .map(|(k, _)| k)
        .find(|&f| {
            matches!(body.face_surface(f), Ok(geom::Surface::Plane { frame, .. })
                if (frame.origin().z - high).abs() < 1e-6 * high && frame.axis().z.abs() > 0.999)
        })
        .expect("the top is flat")
}

/// `body`'s volume, and its pad.
pub(crate) fn volume(body: &AtRestBody<f64>, tol: Tol) -> Result<(f64, f64), String> {
    topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol))
        .map(|props| (props.enclosure.volume, props.enclosure.volume_pad))
        .map_err(|e| format!("{e:?}"))
}

/// The volume and its pad of `body` shelled at `t` with `open` opened:
/// valid at rest, and meshing closed at the chord `chord`.
pub(crate) fn shelled_volume(
    body: &AtRestBody<f64>,
    (t, open): (f64, &[FaceKey]),
    chord: f64,
    tol: Tol,
) -> Result<(f64, f64), String> {
    let shelled = crate::common::shell_flat(body, t, open, tol, geom_core::WorkAllowance::ONE)
        .map_err(|e| e.to_string())?
        .body;
    topo::validate_geometric(&shelled, tol).map_err(|e| format!("{e:?}"))?;
    let mesh = mesh::tessellate(&shelled, chord, tol).map_err(|e| format!("{e:?}"))?;
    mesh::validate::check_mesh(&mesh).map_err(|e| format!("mesh: {e:?}"))?;
    volume(&shelled, tol)
}
