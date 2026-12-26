//! Helpers shared by the SHELL-8 suites (`shell8_multi_solid`,
//! `shell8_dump`, `shell8_r1_probes`, `shell8_r2_probes`): the
//! multi-solid fixtures and the readers every row uses. Authored across
//! the unit's lane and its two review lanes, and kept in ONE place —
//! the same helper spelled per suite is the same helper drifting per
//! suite.

#![allow(dead_code, clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point3, Tol, Vec3};
use topo::{Body, EdgeKey, FaceKey, ShellKey, SolidKey, VertexKey};

pub(crate) fn tol() -> Tol {
    Tol::witness()
}

/// `body` with `other` placed `by` beside it, as a second solid of one
/// body — the public disjoint-graft door, which is what a user
/// assembling two parts reaches for. Validated, since every row that
/// uses it is a claim about a valid operand.
pub(crate) fn beside_by(body: &Body<f64>, other: &Body<f64>, by: Vec3<f64>) -> Body<f64> {
    let out = beside_raw(body, other, by).0;
    assert_eq!(
        topo::validate_geometric(&out, tol()),
        Ok(()),
        "the multi-solid operand is valid"
    );
    out
}

/// [`beside_by`] without the validation, and with the placed copy's new
/// solid key — for the rows that build a deliberately odd operand.
pub(crate) fn beside_raw(
    body: &Body<f64>,
    other: &Body<f64>,
    by: Vec3<f64>,
) -> (Body<f64>, SolidKey) {
    let mut out = body.clone();
    let placed = topo::transform_rigid(other, &geom_core::RigidMotion::translation(by).unwrap())
        .expect("a rigid map");
    let key = topo::graft_disjoint(&mut out, &placed).expect("the placed copy grafts");
    (out, key)
}

/// `other` placed `dx` along `+x` beside `body`.
pub(crate) fn beside(body: &Body<f64>, other: &Body<f64>, dx: f64) -> Body<f64> {
    beside_by(body, other, Vec3::new(dx, 0.0, 0.0))
}

pub(crate) fn volume(body: &(impl topo::test_support::Finishing<Scalar = f64> + Clone)) -> f64 {
    topo::test_support::pinned_volume(
        "props",
        &topo::test_support::finished("the measured body", body.clone(), tol()),
        tol(),
    )
    .volume
}

/// The solid a face belongs to ([`Body::solid_of_face`], which every
/// face of these suites' bodies has).
pub(crate) fn solid_of(body: &Body<f64>, face: FaceKey) -> SolidKey {
    body.solid_of_face(face)
        .expect("every face has an owning solid")
}

/// Every face of `solid`, in arena order ([`Body::faces_of_solid`]).
pub(crate) fn faces_of(body: &Body<f64>, solid: SolidKey) -> Vec<FaceKey> {
    body.faces_of_solid(solid).expect("the solid resolves")
}

/// Every vertex point of `body`, in arena order.
pub(crate) fn points(body: &Body<f64>) -> Vec<(VertexKey, Point3<f64>)> {
    body.vertex_points().collect()
}

/// The bit pattern of a point — the only comparison that says
/// "untouched" rather than "close".
pub(crate) fn bits(p: &Point3<f64>) -> (u64, u64, u64) {
    (p.x.to_bits(), p.y.to_bits(), p.z.to_bits())
}

/// A DEEP per-solid dump: every face's sense, rings and surface, every
/// edge's carrier, parameters and description, every vertex's point as
/// BITS. This is what "untouched" has to mean for a solid a door was
/// not asked about — a vertex-point comparison alone would miss a
/// re-authored edge description whose geometry is unchanged.
pub(crate) fn deep_dump(body: &Body<f64>, solid: SolidKey) -> Vec<String> {
    let owners = topo::SolidOwners::of(body);
    let mine = |face: FaceKey| owners.face(face).expect("every face has an owning solid") == solid;
    let mut out: Vec<String> = Vec::new();
    for (f, d) in body.faces() {
        if !mine(f) {
            continue;
        }
        out.push(format!(
            "face sense={} rings={} surface={:?}",
            d.sense.same_sense(),
            d.rings.len(),
            body.face_surface(f)
        ));
    }
    for (k, e) in body.edges() {
        if !mine(body.face_of_half_edge(e.he_plus).unwrap()) {
            continue;
        }
        let c = body
            .get_curve_geom(e.curve)
            .and_then(topo::CurveGeom::certified)
            .unwrap();
        out.push(format!(
            "edge {k:?} carrier={:?} params={:?} description={:?}",
            c.carrier(),
            c.params(),
            described(body, c)
        ));
    }
    for (k, p) in body.vertex_points() {
        if owners.vertex(k).expect("every vertex has an owning solid") != solid {
            continue;
        }
        out.push(format!("vertex bits={:?}", bits(&p)));
    }
    out.sort();
    out
}

/// `curve`'s description with each surface it names written out, since two
/// bodies that hold one surface need not hold it under one key.
fn described(body: &Body<f64>, curve: &geom_brep::EdgeCurve<f64>) -> String {
    let mut text = format!("{:?}", curve.description());
    for (f, d) in body.faces() {
        text = text.replace(
            &format!("{:?}", d.surface),
            &format!("{:?}", body.face_surface(f)),
        );
    }
    text
}

/// Every edge of `body` keyed by its own key, with the carrier,
/// parameters and description it carries — the reading that says
/// whether an edge was RE-AUTHORED, whatever the geometry came out as.
pub(crate) fn edge_rows(body: &Body<f64>) -> Vec<(EdgeKey, String)> {
    body.edges()
        .map(|(k, e)| {
            let c = body
                .get_curve_geom(e.curve)
                .and_then(topo::CurveGeom::certified)
                .unwrap();
            (
                k,
                format!(
                    "carrier={:?} params={:?} description={:?}",
                    c.carrier(),
                    c.params(),
                    described(body, c)
                ),
            )
        })
        .collect()
}

/// The whole CHART of `shell` whose plane is normal to `axis` (a unit
/// world direction) and sits at `value` along it — every face of the
/// shell's SOLID wearing it, since a full revolve splits a cap into two
/// half-discs and the rim surgery lifts a solid's chart as one.
pub(crate) fn cap(body: &Body<f64>, shell: ShellKey, axis: Vec3<f64>, value: f64) -> Vec<FaceKey> {
    let data = body.get_shell(shell).unwrap();
    for &face in &data.faces {
        let f = body.get_face(face).unwrap();
        let Ok(geom::Surface::Plane {
            frame: carrier_frame,
            ..
        }) = body.face_surface(face)
        else {
            continue;
        };
        let (origin, normal) = (carrier_frame.origin(), carrier_frame.axis());
        if normal.cross(axis).norm() > 1e-9 {
            continue;
        }
        if (Vec3::new(origin.x, origin.y, origin.z).dot(axis) - value).abs() < 1e-9 {
            return wearers(body, data.solid, f.surface);
        }
    }
    panic!("no cap of {shell:?} normal to {axis:?} at {value}")
}

/// `solid`'s faces wearing `chart`, in arena order: a chart is
/// body-wide, and what a door takes as one is one solid's wearers.
pub(crate) fn wearers(body: &Body<f64>, solid: SolidKey, chart: topo::SurfaceKey) -> Vec<FaceKey> {
    faces_of(body, solid)
        .into_iter()
        .filter(|&g| body.get_face(g).unwrap().surface == chart)
        .collect()
}

/// The whole chart of `solid` whose plane is normal to `+z` and sits at
/// `z` — the solid's own wearers of it.
pub(crate) fn top_chart(body: &Body<f64>, solid: SolidKey, z: f64) -> Vec<FaceKey> {
    for face in faces_of(body, solid) {
        let f = body.get_face(face).unwrap();
        let Ok(geom::Surface::Plane { frame, .. }) = body.face_surface(face) else {
            continue;
        };
        let (origin, normal) = (frame.origin(), frame.axis());
        if normal.x.abs() > 1e-9 || normal.y.abs() > 1e-9 || (origin.z - z).abs() > 1e-9 {
            continue;
        }
        return wearers(body, solid, f.surface);
    }
    panic!("no z = {z} cap on {solid:?}")
}

/// The `(outer, void)` shells of a two-shell solid, decided through the
/// shell classifier restricted to that solid's own shells.
/// NOT `common::shell_operands::outer_and_void`, which reads a one-solid
/// body whole: this is its per-SOLID twin on a multi-solid body.
pub(crate) fn outer_and_void_of(body: &Body<f64>, solid: SolidKey) -> (ShellKey, ShellKey) {
    let shells = body.shells_of_solid(solid).unwrap();
    let roles = topo::classify_shells_of(
        &topo::test_support::finished("the body", body.clone(), tol()),
        shells,
        tol(),
    )
    .expect("the solid classifies");
    let pick = |r: topo::ShellRole| {
        roles
            .iter()
            .find(|c| c.role == r)
            .unwrap_or_else(|| panic!("no {r:?} shell on {solid:?}"))
            .shell
    };
    (pick(topo::ShellRole::Outer), pick(topo::ShellRole::Void))
}
