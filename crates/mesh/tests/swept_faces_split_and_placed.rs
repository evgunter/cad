//! **Swept faces split and placed, on the chart lane** (issue #653): an
//! iso side carried by several edges, under an oblique placement, meshes
//! watertight and encloses its own volume, for every chart class the
//! revolve builds; and a pole-to-pole band wider than a half turn meshes
//! its own volume, split or placed. The chart lane reads each side from
//! its stored lift, so a side carried by several edges is the same chart
//! line on each of them.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::{axis_y, ball, cone, donut, rounded_prism, validated, washer};
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, RawLoop};
use sweep::{ExtrudeSide, Extrusion, Revolution, extrude, revolve};
use topo::construction::Construct;
use topo::{Body, EdgeKey};

/// The die pip fixture's name.
const DIE_PIP: &str = "die pip (boolean cut)";

fn fixtures() -> Vec<(&'static str, topo::AtRestBody<f64>)> {
    let pi = core::f64::consts::PI;
    vec![
        ("ball", ball()),
        ("sphere band (pi/2)", sphere_band(pi / 2.0)),
        (
            "sphere band (2pi - 0.08)",
            sphere_band(core::f64::consts::TAU - 0.08),
        ),
        ("cone", cone()),
        ("mirror nappe (pi + 0.05)", mirror_nappe(pi + 0.05)),
        ("washer", washer()),
        ("donut", donut()),
        ("wedge(pi/2)", wedge(pi / 2.0)),
        ("wedge(pi)", wedge(pi)),
        ("wedge(2pi - 0.05)", wedge(core::f64::consts::TAU - 0.05)),
        ("axis wedge(pi/2)", axis_wedge(pi / 2.0)),
        ("axis wedge(pi + 0.5)", axis_wedge(pi + 0.5)),
        ("rounded prism", rounded_prism()),
        (DIE_PIP, die_pip()),
    ]
}

/// **No fixture refuses**, unsplit and unplaced, at a coarse and a fine δ,
/// and each meshes watertight.
#[test]
fn no_fixture_refuses_through_the_public_entry_point() {
    for (name, body) in fixtures() {
        for delta in [0.25, 0.04] {
            let mesh = mesh::tessellate(&body, delta, Tol::witness())
                .unwrap_or_else(|e| panic!("{name} at delta={delta} refused: {e:?}"));
            mesh::validate::check_mesh(&mesh)
                .unwrap_or_else(|e| panic!("{name} at delta={delta} meshed dirty: {e:?}"));
        }
    }
}

/// **Every edge of every fixture split, the body placed obliquely, meshes
/// watertight and encloses the fixture's volume** (issue #653's two
/// ingredients, applied wholesale: one body per edge and split pattern).
/// A typed refusal is not a counterexample; `Ok` with a dirty mesh, or a
/// mesh enclosing another volume, is. Participation is asserted per
/// fixture, so a fixture that stops contributing reds here; the totals
/// are pinned so a change in the sweep is visible.
#[test]
fn every_edge_split_then_placed_meshes_watertight_and_encloses_its_volume() {
    const PATTERNS: [&[f64]; 2] = [&[0.5], &[0.312_9, 0.156_45]];
    let (mut checked, mut refused) = (0usize, 0usize);
    let mut dirty: Vec<String> = Vec::new();
    for (name, body) in fixtures() {
        let edges = body.edges().count();
        let mut here = 0usize;
        let props = enclosed(&body);
        for fracs in PATTERNS {
            let (placed, skipped) = split_each_edge_then_place(&body, fracs);
            assert!(
                skipped.is_empty(),
                "{name} @{fracs:?}: the sweep dropped edges silently — {skipped:?}"
            );
            assert_eq!(
                placed.len(),
                edges,
                "{name} @{fracs:?}: every one of the fixture's {edges} edges must produce a \
                 split, placed body"
            );
            for (i, placed) in placed {
                match mesh::tessellate(
                    &topo::test_support::finished(
                        "the body",
                        placed.clone(),
                        geom_core::Tol::witness(),
                    ),
                    0.1,
                    Tol::witness(),
                ) {
                    Ok(mesh) => {
                        checked += 1;
                        here += 1;
                        if let Err(e) = mesh::validate::check_mesh(&mesh) {
                            dirty.push(format!("{name} edge {i} @{fracs:?}: {e:?}"));
                        }
                        if let Err(e) = mesh::validate::check_volume(&mesh, props.0, props.1, 0.1) {
                            dirty.push(format!("{name} edge {i} @{fracs:?}: volume {e:?}"));
                        }
                    }
                    Err(_) => refused += 1,
                }
            }
        }
        assert!(
            here > 0,
            "{name} contributed no meshed configuration at all"
        );
    }
    assert!(
        dirty.is_empty(),
        "of {checked} meshed configurations ({refused} refused typed), {} meshed \
         non-watertight or off their volume: {dirty:?}",
        dirty.len()
    );
    assert_eq!(
        (checked, refused),
        (238, 0),
        "the sweep's totals moved: (meshed, refused)"
    );
}

/// A partial-revolve sphere band — the pole-to-pole wedge whose
/// walk is hardest (`revolves.rs`'s `survives_sphere_wedges_...`
/// shape), absent from the sweep until the review asked for it.
fn sphere_band(theta: f64) -> topo::AtRestBody<f64> {
    let lp = bulge_loop(vec![
        (Point2::new(0.0, -1.0), 1.0),
        (Point2::new(0.0, 1.0), 0.0),
    ]);
    revolve(
        &validated(vec![lp]),
        axis_y(),
        Revolution::Partial(theta),
        Tol::witness(),
    )
    .unwrap()
    .body
}

fn wedge(theta: f64) -> topo::AtRestBody<f64> {
    let lp = ProfileLoop::polygon([
        Point2::new(1.0, 0.0),
        Point2::new(2.0, 0.0),
        Point2::new(2.0, 1.0),
        Point2::new(1.0, 1.0),
    ]);
    revolve(
        &validated(vec![lp]),
        axis_y(),
        Revolution::Partial(theta),
        Tol::witness(),
    )
    .unwrap()
    .body
}

/// Axis-touching partial wedge (`tests/common::axis_wedge`): the
/// axis edge is an ordinary boundary edge shared by the two caps,
/// which is one of the two shapes an earlier review lane built
/// *because the walk is hardest there*.
fn axis_wedge(theta: f64) -> topo::AtRestBody<f64> {
    let lp = ProfileLoop::polygon([
        Point2::new(0.0, 0.0),
        Point2::new(1.0, 0.0),
        Point2::new(1.0, 1.0),
        Point2::new(0.0, 1.0),
    ]);
    revolve(
        &validated(vec![lp]),
        axis_y(),
        Revolution::Partial(theta),
        Tol::witness(),
    )
    .unwrap()
    .body
}

/// The mirror-nappe diamond (`review_m2_pr6_walk_shapes.rs`'s
/// `diamond_profile`): a downward-opening cone under a partial
/// revolve, so the nappe walls carry junction u/v assignments —
/// the other hardest-walk shape.
fn mirror_nappe(theta: f64) -> topo::AtRestBody<f64> {
    let lp = ProfileLoop::polygon([
        Point2::new(1.0, 0.0),
        Point2::new(2.0, 1.0),
        Point2::new(1.0, 2.0),
    ]);
    revolve(
        &validated(vec![lp]),
        axis_y(),
        Revolution::Partial(theta),
        Tol::witness(),
    )
    .unwrap()
    .body
}

/// The die pip (`sweep`'s `m5_s13_pips` shape): a 4 × 4 × 1 slab
/// with a radius-0.5 ball subtracted 0.2 above its top face. The
/// cavity's sphere face is the only curved face in this crate's
/// reach that a BOOLEAN produced rather than a sweep.
fn die_pip() -> topo::AtRestBody<f64> {
    let lp = <ProfileLoop<f64> as RawLoop<f64>>::polygon([
        Point2::new(0.0, 0.0),
        Point2::new(4.0, 0.0),
        Point2::new(4.0, 4.0),
        Point2::new(0.0, 4.0),
    ]);
    let slab = extrude(
        &validated(vec![lp]),
        Extrusion::Distance {
            depth: 1.0,
            side: ExtrudeSide::Along,
        },
        Tol::witness(),
    )
    .unwrap()
    .body;
    let half = bulge_loop(vec![
        (Point2::new(0.0, -0.5), 1.0),
        (Point2::new(0.0, 0.5), 0.0),
    ]);
    let ball = revolve(
        &validated(vec![half]),
        axis_y(),
        Revolution::Full,
        Tol::witness(),
    )
    .unwrap()
    .body;
    let ball = topo::transform_rigid(
        &ball,
        &geom_core::RigidMotion::translation(Vec3::new(2.0, 2.0, 1.2)).unwrap(),
    )
    .unwrap();
    let slab = topo::test_support::finished("the die slab", slab, Tol::witness());
    let ball = topo::test_support::finished("the die ball", ball, Tol::witness());
    let cut = topo::boolean::subtract(&slab, &ball, Tol::witness()).expect("the die pip cuts");
    topo::test_support::finished(
        "the body",
        (*cut.body().expect("a pip is a dent, not a void").body).clone(),
        geom_core::Tol::witness(),
    )
}

/// A fixture's volume and area, measured by props on the body as built
/// (a revolve, which tier 3 is not asked to pass here).
fn enclosed(body: &topo::AtRestBody<f64>) -> (f64, f64) {
    // Raw door: a revolve as built here, with no tier-3 pass asked of it;
    // the rows read its volume and area, not its validity.
    let m = topo::test_support::measure_unvalidated(
        body,
        Tol::witness(),
        topo::test_support::pinned_resolution(Tol::witness()),
    )
    .expect("the fixture measures")
    .enclosure;
    (m.volume, m.surface_area)
}

/// Every edge of `body` split at `fracs` of its own parameter
/// range, then the whole body placed by an oblique rigid map —
/// #653's two ingredients, applied to a fixture wholesale.
///
/// One body per (edge, fracs) pair, because splitting every edge of
/// one body at once would also change which faces are adjacent to
/// which and stop being a controlled comparison.
///
/// Returns `(placed bodies, skipped edges)`. **The skips are
/// returned rather than `continue`d silently**: an edge that drops
/// out here is an edge the row above never covers, and a helper
/// that swallows them lets a fixture stop contributing without any
/// row going red. The caller asserts the skip list is empty.
fn split_each_edge_then_place(
    body: &topo::AtRestBody<f64>,
    fracs: &[f64],
) -> (Vec<(usize, Body<f64>)>, Vec<String>) {
    // Deliberately irrational-ish (see `split_and_placed_frustum_wedge`):
    // an axis-aligned or dyadic placement keeps the sub-edge
    // azimuths bitwise equal and the rows below go green for the
    // wrong reason.
    let irr = Vec3::new(0.317_8_f64, 0.941_2, -0.110_9);
    let irr = irr * (1.0 / irr.norm());
    let placement = Affine3::from_parts(
        Affine3::rotation_about_axis(Point3::origin(), irr, 1.0 / 3.0).linear,
        Vec3::new(0.117, -0.339_1, 5.001_7),
    );
    let (mut out, mut skipped) = (Vec::new(), Vec::new());
    for (i, ek) in body.edges().map(|(k, _)| k).enumerate() {
        let Some(curve) = body
            .get_edge(ek)
            .and_then(|e| body.get_curve_geom(e.curve))
            .and_then(|g| g.certified())
        else {
            skipped.push(format!("edge {i}: no certified curve geometry"));
            continue;
        };
        let (t0, t1) = curve.params();
        let mut b = body.clone().into_body();
        let mut failed = None;
        for &f in fracs {
            // Not `ok &= …`: the second split of a failed first is
            // meaningless, and the first failure is the reportable
            // one.
            if let Err(e) = b.split_edge(ek, t0 + (t1 - t0) * f, Tol::witness()) {
                failed = Some(format!("edge {i} @{f}: split_edge {e:?}"));
                break;
            }
        }
        if let Some(why) = failed {
            skipped.push(why);
            continue;
        }
        match topo::transform_rigid(
            &b,
            &geom_core::test_support::rigid(&placement, Tol::witness()),
        ) {
            Ok(placed) => out.push((i, placed)),
            Err(e) => skipped.push(format!("edge {i}: transform_rigid {e:?}")),
        }
    }
    (out, skipped)
}

/// **A split band wider than a half turn meshes its own volume.** A
/// rimless pole-to-pole band revolved most of the way round, one meridian
/// split near one pole and the other near the other, unplaced: its columns are the lift's, the
/// face's own branches. Read off the loop's area direction, the split
/// band took its complement sliver at 2π − 1e-3, which meshes watertight
/// and encloses a negative volume. Sphere bands, a lemon's and an
/// apple's spindle sheet, and each band reverted to its void, at two δ:
/// at the coarse one `δ·area` is loose, at the fine one it is not.
#[test]
fn a_split_band_wider_than_a_half_turn_meshes_its_own_volume() {
    use core::f64::consts::TAU;
    let revolved = |bulge: f64, theta: f64| {
        revolve(
            &validated(vec![bulge_loop(vec![
                (Point2::new(0.0, -1.0), bulge),
                (Point2::new(0.0, 1.0), 0.0),
            ])]),
            axis_y(),
            Revolution::Partial(theta),
            Tol::witness(),
        )
        .unwrap()
        .body
        .into_body()
    };
    let theta = TAU - 1e-3;
    for (name, body) in [
        ("sphere band", sphere_band(theta)),
        (
            "lemon band",
            topo::test_support::finished(
                "the body",
                revolved(0.5, theta),
                geom_core::Tol::witness(),
            ),
        ),
        (
            "apple band",
            topo::test_support::finished(
                "the body",
                revolved(1.6, theta),
                geom_core::Tol::witness(),
            ),
        ),
    ] {
        let (volume, area) = enclosed(&body);
        // The band's two meridians; the third edge is the axis, the caps'.
        let meridians: Vec<EdgeKey> = body
            .edges()
            .map(|(ek, _)| ek)
            .filter(|&ek| {
                let carrier = body
                    .get_edge(ek)
                    .and_then(|e| body.get_curve_geom(e.curve))
                    .and_then(|g| g.certified())
                    .map(|c| c.carrier());
                !matches!(carrier, Some(geom::Curve3::Line(..)))
            })
            .collect();
        assert_eq!(
            meridians.len(),
            2,
            "{name}: a rimless band is two meridians"
        );
        // One meridian split near each end of the band.
        for (&ek, frac) in meridians.iter().zip([0.1, 0.9]) {
            let mut split = body.clone().into_body();
            let (t0, t1) = split
                .get_edge(ek)
                .and_then(|e| split.get_curve_geom(e.curve))
                .and_then(|g| g.certified())
                .unwrap()
                .params();
            split
                .split_edge(ek, t0 + (t1 - t0) * frac, Tol::witness())
                .unwrap_or_else(|e| panic!("{name} {ek:?}@{frac}: split: {e:?}"));
            let void = split.revert().unwrap();
            for (what, solid, sign) in [
                ("solid", &split, 1.0),
                (
                    "void",
                    &topo::test_support::finished(
                        "the body",
                        void.clone(),
                        geom_core::Tol::witness(),
                    ),
                    -1.0,
                ),
            ] {
                for delta in [0.1, 0.02] {
                    let mesh = mesh::tessellate(
                        &topo::test_support::finished(
                            "the body",
                            solid.clone(),
                            geom_core::Tol::witness(),
                        ),
                        delta,
                        Tol::witness(),
                    )
                    .unwrap_or_else(|e| panic!("{name} {what} {ek:?}@{frac} δ {delta}: {e:?}"));
                    assert_eq!(
                        mesh::validate::check_volume(&mesh, sign * volume, area, delta),
                        Ok(()),
                        "{name} {what} {ek:?}@{frac} δ {delta}: its own volume"
                    );
                }
            }
        }
    }
}

/// **A band wider than a half turn meshes its own volume wherever it is
/// placed** (the split row above, unplaced, carries the class): the same
/// bands at θ = 2π − 0.08, 2π − 0.02 and 3π/2, every edge split and the
/// body rigidly placed, checked against props.
#[test]
fn a_placed_band_wider_than_a_half_turn_meshes_its_own_volume() {
    use core::f64::consts::TAU;
    for theta in [TAU - 0.08, TAU - 0.02, 1.5 * core::f64::consts::PI] {
        let body = sphere_band(theta);
        let (volume, area) = enclosed(&body);
        for fracs in [&[0.5][..], &[0.312_9, 0.156_45][..]] {
            let (placed, skipped) = split_each_edge_then_place(&body, fracs);
            assert!(skipped.is_empty(), "θ {theta} @{fracs:?}: {skipped:?}");
            for (i, placed) in placed {
                let mesh = mesh::tessellate(
                    &topo::test_support::finished(
                        "the body",
                        placed.clone(),
                        geom_core::Tol::witness(),
                    ),
                    0.1,
                    Tol::witness(),
                )
                .unwrap_or_else(|e| {
                    panic!("θ {theta} edge {i} @{fracs:?}: the band meshes: {e:?}")
                });
                assert_eq!(
                    mesh::validate::check_volume(&mesh, volume, area, 0.1),
                    Ok(()),
                    "θ {theta} edge {i} @{fracs:?}: the placed band encloses its own volume"
                );
            }
        }
    }
}

/// The counterexample body: a frustum wedge (`revolve` of a
/// trapezoid through π/2) whose first boundary edge is split TWICE
/// with the public [`topo::Body::split_edge`], then placed by a
/// rigid rotation+translation with no special structure.
///
/// Both halves matter. The split makes one iso side of the
/// cylindrical/conical face carry three edges, so its column comes
/// from three different `mid_azimuth` points of the same carrier;
/// the oblique placement is what stops those three `atan2`s from
/// landing on the same bits. Either alone meshes clean under an
/// EXACT comparison — it is the pair that produced the false
/// refusal (#653).
///
/// Nothing here is a kernel back door: `split_edge` is public API,
/// and the same topology is what every STEP exporter emits when a
/// vertex lands on an otherwise-straight face boundary.
fn split_and_placed_frustum_wedge() -> topo::AtRestBody<f64> {
    let lp = ProfileLoop::polygon([
        Point2::new(0.5, 0.0),
        Point2::new(2.0, 0.0),
        Point2::new(1.0, 2.0),
        Point2::new(0.5, 2.0),
    ]);
    let mut body = revolve(
        &validated(vec![lp]),
        axis_y(),
        Revolution::Partial(core::f64::consts::FRAC_PI_2),
        Tol::witness(),
    )
    .unwrap()
    .body
    .into_body();
    let ek = body.edges().map(|(k, _)| k).next().unwrap();
    let (t0, t1) = body
        .get_curve_geom(body.get_edge(ek).unwrap().curve)
        .unwrap()
        .certified()
        .unwrap()
        .params();
    body.split_edge(ek, t0 + (t1 - t0) * 0.312_9, Tol::witness())
        .unwrap();
    body.split_edge(ek, t0 + (t1 - t0) * 0.156_45, Tol::witness())
        .unwrap();
    // Deliberately irrational-ish: an axis-aligned or dyadic
    // placement keeps the sub-edge azimuths bitwise equal and the
    // row goes green for the wrong reason.
    let irr = Vec3::new(0.317_8_f64, 0.941_2, -0.110_9);
    let irr = irr * (1.0 / irr.norm());
    let placement = Affine3::from_parts(
        Affine3::rotation_about_axis(Point3::origin(), irr, 1.0 / 3.0).linear,
        Vec3::new(0.117, -0.339_1, 5.001_7),
    );
    topo::test_support::finished(
        "the body",
        topo::transform_rigid(
            &body,
            &geom_core::test_support::rigid(&placement, Tol::witness()),
        )
        .unwrap(),
        geom_core::Tol::witness(),
    )
}

/// **A split then placed swept face meshes** (issue #653): the frustum
/// wedge with one side split twice and placed obliquely. Its walked
/// faces take 28 triangles at δ 0.1.
#[test]
fn a_split_then_placed_swept_face_is_not_refused() {
    let body = split_and_placed_frustum_wedge();
    let mesh = mesh::tessellate(&body, 0.1, Tol::witness()).expect("must not refuse");
    mesh::validate::check_mesh(&mesh).expect("must mesh watertight");
    let n = mesh::validate::triangle_count(&mesh);
    assert_eq!(n, 28, "the split+placed wedge's triangle count at δ = 0.1");
}
