//! Rows for [`super::RuledFaceRegion`]: cylinder and cone faces built
//! edge by edge, read at lattices of points whose side is known in closed
//! form.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::*;
use crate::entity::{EdgeKey, LoopKey};
use crate::region::refusal_class as class;
use crate::region::{Course as _, QueryFoot};
use core::f64::consts::{PI, TAU};
use geom_brep::curve_pair::on_surface::MeetingReach;
use slotmap::KeyData;

fn b() -> Band {
    Band::new(1e-9, 1e-8).unwrap()
}

fn z_axis() -> Vec3<f64> {
    Vec3::new(0.0, 0.0, 1.0)
}

fn x_axis() -> Vec3<f64> {
    Vec3::new(1.0, 0.0, 0.0)
}

fn key(k: u64) -> EdgeKey {
    EdgeKey::from(KeyData::from_ffi(k))
}

fn edge(k: u64, curve: geom::Curve3<f64>, (t0, t1): (f64, f64), forward: bool) -> Edge<f64> {
    RegionEdge {
        edge: key(k),
        r#loop: LoopKey::default(),
        cycle: 0,
        carrier: curve,
        t0,
        t1,
        turn: crate::region::fixture_turn(t0, t1),
        forward,
        slit: false,
        covered: Default::default(),
    }
}

/// The parallel of radius `r` at height `z`, over `span`.
fn rim(k: u64, z: f64, r: f64, span: (f64, f64), forward: bool) -> Edge<f64> {
    edge(
        k,
        geom::Curve3::circle(
            Point3::new(0.0, 0.0, z),
            z_axis(),
            geom_core::Size::fixture(r),
            x_axis(),
        ),
        span,
        forward,
    )
}

/// The segment from `a` to `b`, run from `a`.
fn segment(k: u64, a: Point3<f64>, b: Point3<f64>) -> Edge<f64> {
    let d = b - a;
    let len = d.norm();
    edge(
        k,
        geom::Curve3::line(a, geom::stated_direction(d / len)),
        (0.0, len),
        true,
    )
}

/// The region on `surface`, a cylinder or a cone, under the fixtures'
/// one record.
fn on(surface: &geom::Surface<f64>) -> (Charted<f64>, Ruled<f64>) {
    (
        Charted::record(Default::default(), surface),
        Ruled::of(surface).unwrap(),
    )
}

/// `edges`, each of a kind [`super::ruled_face_region`] admits: a row
/// reads no region the door would not hand out.
fn admitted(edges: Vec<Edge<f64>>) -> Vec<Edge<f64>> {
    for e in &edges {
        let kind = e.carrier.kind();
        assert!(super::ADMITS.contains(&kind), "{kind:?} is not admitted");
    }
    edges
}

fn cylinder(edges: Vec<Edge<f64>>) -> RuledFaceRegion<f64> {
    let (charted, surface) = on(&geom::Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), z_axis(), x_axis()),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    });
    RuledFaceRegion {
        stretched: None,
        charted,
        surface,
        sense: geom_brep::FaceSense::ALONG,
        reach: reach_of(&surface, 1.0),
        edges: admitted(edges),
    }
}

/// The unit cylinder's point at azimuth `u`, height `z`.
fn wall(u: f64, z: f64) -> Point3<f64> {
    Point3::new(u.cos(), u.sin(), z)
}

/// `region` read at every point of `points` whose side `truth` gives,
/// skipping those it calls too near the boundary (`None`).
fn reads(
    region: &RuledFaceRegion<f64>,
    points: impl IntoIterator<Item = (Point3<f64>, Option<bool>)>,
    what: &str,
) {
    let (mut right, mut refused, mut wrong) = (0, Vec::new(), Vec::new());
    for (p, truth) in points {
        let Some(truth) = truth else { continue };
        match region.contains(p, b()) {
            Ok(Some(got)) if got == truth => right += 1,
            Ok(got) => wrong.push((p, got, truth)),
            Err(e) => refused.push((p, e)),
        }
    }
    assert!(
        wrong.is_empty() && refused.is_empty() && right > 0,
        "{what}: {right} right, wrong at {wrong:?}, refused at {refused:?}"
    );
}

/// Whether `x` lies in `(lo, hi)` clear of its ends by `clear`, `None`
/// within `clear` of either.
fn within(x: f64, (lo, hi): (f64, f64), clear: f64) -> Option<bool> {
    if (x - lo).abs() < clear || (x - hi).abs() < clear {
        None
    } else {
        Some(x > lo && x < hi)
    }
}

fn both(a: Option<bool>, c: Option<bool>) -> Option<bool> {
    match (a, c) {
        (Some(false), _) | (_, Some(false)) => Some(false),
        (Some(true), Some(true)) => Some(true),
        _ => None,
    }
}

fn lattice() -> impl Iterator<Item = (f64, f64)> {
    (0..24).flat_map(|i| {
        let u = f64::from(i) * TAU / 24.0 - PI + 0.07;
        (0..13).map(move |j| (u, f64::from(j) * 0.25 - 0.9))
    })
}

/// **A full-turn band reads its height window at every azimuth.** Two
/// whole rims bound the wall `0 < z < 1`; its rims are the boundary.
#[test]
fn a_band_reads_its_height_window() {
    let band = cylinder(vec![
        rim(1, 0.0, 1.0, (0.0, TAU), true),
        rim(2, 1.0, 1.0, (0.0, TAU), false),
    ]);
    reads(
        &band,
        lattice().map(|(u, z)| (wall(u, z), within(z, (0.0, 1.0), 0.01))),
        "band",
    );
    for u in [0.3, 2.0, 5.0] {
        assert_eq!(band.contains(wall(u, 1.0), b()), Ok(None), "on the rim");
        assert_eq!(band.contains(wall(u, 1.0 - 1e-6), b()), Ok(Some(true)));
        assert_eq!(band.contains(wall(u, 1.0 + 1e-6), b()), Ok(Some(false)));
    }
}

/// The loop of the window `us × zs` on the unit cylinder, the face to
/// its left (`hole: false`) or the window a hole in it.
fn window(k: u64, (u0, u1): (f64, f64), (z0, z1): (f64, f64), hole: bool) -> Vec<Edge<f64>> {
    if hole {
        vec![
            rim(k, z0, 1.0, (u0, u1), false),
            segment(k + 1, wall(u0, z0), wall(u0, z1)),
            rim(k + 2, z1, 1.0, (u0, u1), true),
            segment(k + 3, wall(u1, z1), wall(u1, z0)),
        ]
    } else {
        vec![
            rim(k, z0, 1.0, (u0, u1), true),
            segment(k + 1, wall(u1, z0), wall(u1, z1)),
            rim(k + 2, z1, 1.0, (u0, u1), false),
            segment(k + 3, wall(u0, z1), wall(u0, z0)),
        ]
    }
}

/// **A windowed wall reads its rectangle**, and a hole in it reads as
/// outside: the ring is read in the same stride as the outer loop.
#[test]
fn a_windowed_wall_with_a_ring_reads_its_region() {
    let rect = cylinder(window(1, (0.0, 3.0), (0.0, 2.0), false));
    let az = |u: f64| u.rem_euclid(TAU);
    reads(
        &rect,
        lattice().map(|(u, z)| {
            let truth = both(within(az(u), (0.0, 3.0), 0.01), within(z, (0.0, 2.0), 0.01));
            (wall(u, z), truth)
        }),
        "rectangle",
    );
    let mut edges = window(1, (0.0, 3.0), (0.0, 2.0), false);
    edges.extend(window(11, (1.0, 2.0), (0.5, 1.5), true));
    let ringed = cylinder(edges);
    reads(
        &ringed,
        lattice().map(|(u, z)| {
            let outer = both(within(az(u), (0.0, 3.0), 0.01), within(z, (0.0, 2.0), 0.01));
            let hole = both(within(az(u), (1.0, 2.0), 0.01), within(z, (0.5, 1.5), 0.01));
            let truth = match (outer, hole) {
                (Some(true), Some(false)) => Some(true),
                (Some(false), _) => Some(false),
                (_, Some(true)) => Some(false),
                _ => None,
            };
            (wall(u, z), truth)
        }),
        "ringed",
    );
}

/// **A wall closed by a tilted section reads its height extreme inside
/// the edge.** The section `z = 1 + 0.4x` is an ellipse whose major
/// semi-axis is `√1.16`; the wall below it and above the rim `z = 0` is
/// the face.
#[test]
fn a_wall_under_a_tilted_section_reads_its_region() {
    let s = 1.16_f64.sqrt();
    let section = edge(
        2,
        geom::Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(
                Point3::new(0.0, 0.0, 1.0),
                Vec3::new(-0.4, 0.0, 1.0) / s,
                Vec3::new(1.0, 0.0, 0.4) / s,
            ),
            geom_core::Size::fixture(s),
            geom_core::Size::fixture(1.0),
        )),
        (0.0, TAU),
        false,
    );
    let region = cylinder(vec![rim(1, 0.0, 1.0, (0.0, TAU), true), section]);
    reads(
        &region,
        lattice().map(|(u, z)| {
            let top = 1.0 + 0.4 * u.cos();
            (wall(u, z), within(z, (0.0, top), 0.01))
        }),
        "tilted",
    );
}

/// A fixture's reach at `scale`: a wall's radius, or a cone's ball of
/// that radius about its apex.
fn reach_of(surface: &Ruled<f64>, scale: f64) -> RuledReach<f64> {
    match *surface {
        Ruled::Cylinder { .. } => RuledReach::Radius(scale),
        Ruled::Cone { apex, .. } => RuledReach::Apex(geom_brep::ExtentBall::fixture(apex, scale)),
    }
}

fn cone(edges: Vec<Edge<f64>>, scale: f64) -> RuledFaceRegion<f64> {
    let (charted, surface) = on(&geom::Surface::Cone(geom::Cone::at_apex(
        geom::Frame::new(Point3::origin(), z_axis(), x_axis()),
        geom::ConeSlope::fixture_half_angle(ALPHA),
    )));
    RuledFaceRegion {
        stretched: None,
        charted,
        surface,
        sense: geom_brep::FaceSense::ALONG,
        reach: reach_of(&surface, scale),
        edges: admitted(edges),
    }
}

const ALPHA: f64 = 0.5;

/// A cone fixture's sine and cosine, from the workspace's pure-Rust
/// `libm` ([`geom_core::Real`]): the same bits on every platform, where
/// std's are the system's.
fn sin_cos(x: f64) -> (f64, f64) {
    geom_core::Real::sin_cos(x)
}

/// The cone's point at azimuth `u`, signed slant `v`.
fn on_cone(u: f64, v: f64) -> Point3<f64> {
    let ((s, c), (su, cu)) = (sin_cos(ALPHA), sin_cos(u));
    Point3::new(v * s * cu, v * s * su, v * c)
}

/// The cone's parallel at slant `v > 0`, over `span`.
fn cone_rim(k: u64, v: f64, span: (f64, f64), forward: bool) -> Edge<f64> {
    let (s, c) = sin_cos(ALPHA);
    rim(k, v * c, v * s, span, forward)
}

fn cone_lattice() -> impl Iterator<Item = (f64, f64)> {
    (0..24).flat_map(|i| {
        let u = f64::from(i) * TAU / 24.0 - PI + 0.07;
        (0..17).map(move |j| (u, f64::from(j) * 0.25 - 1.9))
    })
}

/// **A frustum, an apex-closed cone and a window read their regions, and
/// the apex is a point like any other.** The frustum `1 < v < 2` has
/// its two rims; the apex-closed face is the disc `0 ≤ v < 2` under its
/// one rim, which holds the apex and nothing of the mirror nappe; the
/// window `0 < u < 2, 1 < v < 2` adds two generators.
#[test]
fn cone_faces_read_their_regions_through_the_apex() {
    let frustum = cone(
        vec![
            cone_rim(1, 1.0, (0.0, TAU), true),
            cone_rim(2, 2.0, (0.0, TAU), false),
        ],
        2.0,
    );
    reads(
        &frustum,
        cone_lattice()
            .filter(|&(_, v)| v.abs() > 0.01)
            .map(|(u, v)| (on_cone(u, v), within(v, (1.0, 2.0), 0.01))),
        "frustum",
    );
    assert_eq!(
        frustum.contains(Point3::origin(), b()),
        Ok(Some(false)),
        "the frustum does not hold the apex"
    );

    let closed = cone(vec![cone_rim(1, 2.0, (0.0, TAU), false)], 2.0);
    reads(
        &closed,
        cone_lattice()
            .filter(|&(_, v)| v.abs() > 0.01)
            .map(|(u, v)| (on_cone(u, v), within(v, (0.0, 2.0), 0.01))),
        "apex-closed",
    );
    assert_eq!(
        closed.contains(Point3::origin(), b()),
        Ok(Some(true)),
        "the apex-closed face holds its apex"
    );
    assert_eq!(
        closed.contains(on_cone(0.4, 1e-6), b()),
        Ok(Some(true)),
        "beside the apex"
    );

    let window = cone(
        vec![
            cone_rim(1, 1.0, (0.0, 2.0), true),
            segment(2, on_cone(2.0, 1.0), on_cone(2.0, 2.0)),
            cone_rim(3, 2.0, (0.0, 2.0), false),
            segment(4, on_cone(0.0, 2.0), on_cone(0.0, 1.0)),
        ],
        2.0,
    );
    let az = |u: f64| u.rem_euclid(TAU);
    reads(
        &window,
        cone_lattice()
            .filter(|&(_, v)| v.abs() > 0.01)
            .map(|(u, v)| {
                (
                    on_cone(u, v),
                    both(within(az(u), (0.0, 2.0), 0.01), within(v, (1.0, 2.0), 0.01)),
                )
            }),
        "window",
    );
}

/// **A face whose outward normal points at the axis reads the same
/// region from the same boundary run the other way.** The band's loops
/// reversed and its sense cleared describe the one point set.
#[test]
fn a_reversed_face_reads_the_same_region() {
    let band = RuledFaceRegion {
        sense: geom_brep::FaceSense::AGAINST,
        ..cylinder(vec![
            rim(1, 0.0, 1.0, (0.0, TAU), false),
            rim(2, 1.0, 1.0, (0.0, TAU), true),
        ])
    };
    reads(
        &band,
        lattice().map(|(u, z)| (wall(u, z), within(z, (0.0, 1.0), 0.01))),
        "reversed band",
    );
}

/// **A point near an edge is read by its distance from it, before any
/// path**: within the band's zero of a meridian it is on the boundary,
/// in the band it refuses.
#[test]
fn a_point_near_an_edge_is_read_before_any_path() {
    let rect = cylinder(window(1, (0.0, 3.0), (0.0, 2.0), false));
    for z in [0.3, 1.0, 1.7] {
        let on = wall(3.0, z);
        let out = Vec3::new(-(3.0_f64.sin()), 3.0_f64.cos(), 0.0);
        assert_eq!(rect.contains(on + out * 5e-10, b()), Ok(None), "z {z}");
        assert!(
            matches!(
                rect.contains(on + out * 5e-9, b()),
                Err(RegionRefusal::Escalated(_))
            ),
            "z {z}"
        );
    }
}

/// **A wall built edge by edge reads an edge inside it as no boundary,
/// and its null scaffolding as nothing.** The wall over `[0.2, 1.4] ×
/// [0, 1]` carries a strut up the ruling `u = 0.8` to `z = 0.5`, which
/// its loop runs both ways, and a null edge at the strut's tip
/// ([`crate::test_support_fixtures::kill_under_a_null_strut`]). The
/// strut has the face on both sides: a point on it is inside, and so is
/// one beside its tip.
#[test]
fn a_built_wall_reads_its_strut_as_inside_and_its_null_edge_as_nothing() {
    let (mut body, face, _, _, _) =
        crate::test_support_fixtures::kill_under_a_null_strut(geom_core::Tol::witness());
    // The fixture's loop bounds its window on the sense-false side.
    body.set_face_sense(face, geom_brep::FaceSense::AGAINST)
        .unwrap();
    let region = ruled_face_region(&body, face, b())
        .unwrap()
        .expect("a region");
    for z in [0.1, 0.25, 0.4] {
        assert_eq!(
            region.contains(wall(0.8, z), b()),
            Ok(Some(true)),
            "on the strut at z {z}"
        );
    }
    reads(
        &region,
        lattice().map(|(u, z)| {
            let truth = both(
                within(u.rem_euclid(TAU), (0.2, 1.4), 0.01),
                within(z, (0.0, 1.0), 0.01),
            );
            (wall(u, z), truth)
        }),
        "the built wall",
    );
}

/// **The aim is a point of the surface, wherever the boundary's middles
/// lie.** A band whose two rims start at opposite azimuths has its
/// middles on opposite sides of the axis, whose mean is on the axis, and
/// is aimed on the reference azimuth; a cone face reaching both nappes
/// has its middles' mean height at the apex; a face with no edge offers
/// none.
#[test]
fn the_aim_is_a_point_of_the_surface() {
    let opposite = edge(
        2,
        geom::Curve3::circle(
            Point3::new(0.0, 0.0, 1.0),
            z_axis(),
            geom_core::Size::fixture(1.0),
            -x_axis(),
        ),
        (0.0, TAU),
        false,
    );
    let band = cylinder(vec![rim(1, 0.0, 1.0, (0.0, TAU), true), opposite]);
    let aim = band.aim().expect("an aim");
    assert!(
        (aim - Point3::new(1.0, 0.0, 0.5)).norm() < 1e-12,
        "on the reference azimuth: {aim:?}"
    );

    let hourglass = cone(
        vec![
            cone_rim(1, 1.0, (0.0, TAU), true),
            rim(2, -sin_cos(ALPHA).1, sin_cos(ALPHA).0, (0.0, TAU), true),
        ],
        1.0,
    );
    let aim = hourglass.aim().expect("an aim");
    assert!(
        aim.x.is_finite() && aim.y.is_finite() && aim.z.is_finite(),
        "{aim:?}"
    );

    assert!(cylinder(Vec::new()).aim().is_none());
}

/// **A cone face's scale is never under its boundary's reach.** An
/// ellipse arc whose farthest point from the apex lies between its ends
/// and its middle is reached past all three; the scale is bounded by the
/// arc's carrier, its centre's distance plus its larger semi-axis.
#[test]
fn a_cone_faces_scale_bounds_its_reach_from_the_apex() {
    let arc = edge(
        1,
        geom::Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(
                Point3::new(0.0, 0.0, 2.0),
                Vec3::new(-0.3, 0.0, 1.0) / 1.09_f64.sqrt(),
                Vec3::new(1.0, 0.0, 0.3) / 1.09_f64.sqrt(),
            ),
            geom_core::Size::fixture(1.5),
            geom_core::Size::fixture(1.0),
        )),
        (-0.6, 1.8),
        true,
    );
    let reach = |t: f64| (arc.at(t) - Point3::origin()).norm();
    let sampled = (0..=2400)
        .map(|i| reach(-0.6 + 2.4 * f64::from(i) / 2400.0))
        .fold(0.0, f64::max);
    let three = [-0.6, 0.6, 1.8].map(reach).into_iter().fold(0.0, f64::max);
    assert!(
        sampled > three + 1e-3,
        "the far point is between the three: {sampled} {three}"
    );
    let (t0, t1) = (arc.t0, arc.t1);
    let cover = crate::cover::edge_cover_over(
        &arc.carrier,
        geom::cover::ParamWindow::new(t0, t1),
        (arc.at(t0), arc.at(t1)),
    );
    let scale = reach_bound(&cone_surface(), core::iter::once(cover)).scale();
    assert!(scale >= sampled, "scale {scale} under the reach {sampled}");
}

/// `p`'s foot on the region's surface, as the door reads it.
fn foot(region: &RuledFaceRegion<f64>, p: Point3<f64>) -> QueryFoot<f64> {
    QueryFoot::read(Legs::charted(region).surface(), p, b())
}

/// **A generator edge through the apex reaches both nappes**, read at
/// its ends: its middle on the opening nappe does not keep it off the
/// mirror one.
#[test]
fn a_generator_through_the_apex_reaches_both_nappes() {
    let region = cone(vec![segment(1, on_cone(0.0, -1.0), on_cone(0.0, 2.0))], 2.0);
    assert_eq!(region.reaches_nappe(false, b()), Ok(true));
    assert_eq!(region.reaches_nappe(true, b()), Ok(true));
    let opening = cone(vec![segment(1, on_cone(0.0, 0.5), on_cone(0.0, 2.0))], 2.0);
    assert_eq!(opening.reaches_nappe(false, b()), Ok(false));
}

/// **A generator meets a conic only on its own nappe.** The meridian
/// plane of the generator at azimuth 0 meets the mirror nappe's rim at
/// two points, one of them on the leg's radial side — on the opposite
/// generator, which the leg never runs on.
#[test]
fn a_generator_meets_no_conic_on_the_mirror_nappe() {
    let mirror = rim(1, -sin_cos(ALPHA).1, sin_cos(ALPHA).0, (0.0, TAU), true);
    let own = cone_rim(2, 2.0, (0.0, TAU), true);
    let region = cone(vec![mirror.clone(), own.clone()], 2.0);
    let leg = region
        .ruling(foot(&region, on_cone(0.0, 1.0)), true, true)
        .expect("the leg builds");
    assert!(
        crate::region::landings(&region, &mirror, &leg, b())
            .ok()
            .is_some_and(|l| l.is_empty())
    );
    assert_eq!(
        crate::region::landings(&region, &own, &leg, b())
            .ok()
            .map(|l| l.len()),
        Some(1)
    );
}

/// **A leg running along an edge grazes**: a ruling along a line edge
/// it reaches, and a parallel along a rim it reaches, abandon the path
/// rather than read past the edge.
#[test]
fn a_leg_along_an_edge_grazes() {
    let line = cylinder(vec![segment(1, wall(0.0, 0.0), wall(0.0, 2.0))]);
    assert!(matches!(
        region::read_path(
            &line,
            foot(&line, wall(0.0, -0.5)),
            region::Path::Single {
                family: region::LegFamily::Crossing,
                forward: true
            },
            b()
        ),
        Err(RayFault::Graze)
    ));
    let arc = cylinder(vec![rim(1, 0.0, 1.0, (0.0, 1.0), true)]);
    assert!(matches!(
        region::read_path(
            &arc,
            foot(&arc, wall(2.0, 0.0)),
            region::Path::Single {
                family: region::LegFamily::Parallels,
                forward: true
            },
            b()
        ),
        Err(RayFault::Graze)
    ));
}

/// **An aimed path's first leg reads nothing past its corner.** From
/// `(0.5, 0)` up the ruling to the corner at `z = 1`, then round the
/// parallel: the rim at `z = 1.5` lies on the first leg's line past the
/// corner, and the path's only crossing is the segment at `u = 1.2`,
/// which it leaves the face through. Read past the corner, the rim would
/// be the closest crossing and say the opposite.
#[test]
fn an_aimed_paths_first_leg_ends_at_its_corner() {
    let region = cylinder(vec![
        rim(1, 1.5, 1.0, (0.0, 1.0), true),
        segment(2, wall(1.2, 0.5), wall(1.2, 1.2)),
    ]);
    let spec = region::Path::Aimed {
        target: wall(1.5, 1.0),
        first: region::LegFamily::Crossing,
        first_forward: true,
        then_forward: true,
    };
    assert!(matches!(
        region::read_path(&region, foot(&region, wall(0.5, 0.0)), spec, b()),
        Ok(true)
    ));
}

/// **An aimed path turns at its target's reach from the apex, on `p`'s
/// own nappe, wherever the cone is held**
/// ([`RuledFaceRegion::aimed`]): from a point of either nappe to a target
/// on either, the first leg runs the difference of the two reaches and
/// the second passes the corner there, the cone held at its apex and at
/// circles below, between and above the two. Red where the target's `v`,
/// which from a circle is no reach, is read as one.
#[test]
fn an_aimed_path_turns_at_its_targets_reach_wherever_the_cone_is_held() {
    let apex = geom::Surface::Cone(geom::Cone::at_apex(
        geom::Frame::new(Point3::origin(), z_axis(), x_axis()),
        geom::ConeSlope::fixture_half_angle(ALPHA),
    ));
    let circles = [0.3, 1.2, 5.0].map(|up| {
        geom_brep::curve_face::conic_oracle::held_up(&apex, up, geom_core::Tol::witness())
    });
    for surface in core::iter::once(apex).chain(circles) {
        let (charted, ruled) = on(&surface);
        let region = RuledFaceRegion {
            stretched: None,
            charted,
            surface: ruled,
            sense: geom_brep::FaceSense::ALONG,
            reach: reach_of(&ruled, 6.0),
            edges: Vec::new(),
        };
        for (vp, vt) in [
            (0.8f64, 2.0f64),
            (2.0, 0.8),
            (0.8, -2.0),
            (-0.8, 2.0),
            (-2.0, -0.8),
        ] {
            let case = format!("{surface:?}: from {vp} at {vt}");
            let (first, second) = (region::LegFamily::Crossing, on_cone(1.5, vt));
            let (_, corner, then) = region
                .aimed(
                    foot(&region, on_cone(0.5, vp)),
                    second,
                    first,
                    true,
                    true,
                    b(),
                )
                .unwrap_or_else(|_| panic!("{case}: the path is read"));
            let run = (vt.abs() - vp.abs()).abs();
            assert!(
                (corner.place - run).abs() < 1e-12,
                "{case}: {}",
                corner.place
            );
            let then = then().unwrap_or_else(|_| panic!("{case}: the second leg is read"));
            let turn = on_cone(0.5, vt.abs().copysign(vp));
            let geom_brep::curve_pair::on_surface::Shape::Circle(round) =
                then.course.curve().shape()
            else {
                panic!("{case}: the second leg is a parallel")
            };
            let centre = round.frame().origin();
            let off = [(turn - centre).norm() - round.radius(), turn.z - centre.z];
            assert!(
                off.iter().all(|off| off.abs() < 1e-12),
                "{case}: {off:?} off {turn:?}"
            );
        }
    }
}

fn cone_surface() -> Ruled<f64> {
    Ruled::Cone {
        apex: Point3::origin(),
        axis: z_axis(),
        slope: geom::ConeSlope::fixture_half_angle(ALPHA),
        u_ref: x_axis(),
        frame: geom::Frame::of_motion(&geom_core::RigidMotion::squared_about_stated(
            Point3::origin(),
            geom_core::UnitVec3::along(z_axis()),
            x_axis(),
        )),
    }
}

/// **A generator ending at the apex stays on its nappe**: the apex is
/// on neither, so a quarter cone's two generators from the apex keep
/// the face off the mirror nappe, and a point there is outside.
#[test]
fn a_generator_from_the_apex_keeps_its_nappe() {
    let quarter = cone(
        vec![
            segment(1, Point3::origin(), on_cone(PI / 2.0, 2.0)),
            cone_rim(2, 2.0, (0.0, PI / 2.0), false),
            segment(3, on_cone(0.0, 2.0), Point3::origin()),
        ],
        2.0,
    );
    assert_eq!(quarter.reaches_nappe(false, b()), Ok(false));
    assert_eq!(quarter.contains(on_cone(0.7, -1.0), b()), Ok(Some(false)));
    assert_eq!(quarter.contains(on_cone(0.7, 1.0), b()), Ok(Some(true)));
}

/// **A generator toward the apex lands nowhere at the apex.** A ruling
/// leg run back toward the cone's apex ends there, and every generator
/// edge through the apex meets its plane at that end: the leg runs up to
/// the apex and not onto it, so the meeting is no place on it
/// ([`region::End::open`]). A generator edge clear of the apex is met
/// nowhere, and the rim the leg crosses short of the apex is its one
/// crossing.
#[test]
fn a_generator_toward_the_apex_lands_nowhere_at_it() {
    let through = segment(1, on_cone(1.0, 0.0), on_cone(1.0, 2.0));
    let clear = segment(2, on_cone(2.0, 0.5), on_cone(2.0, 2.0));
    let below = cone_rim(3, 0.5, (0.0, TAU), true);
    let region = cone(vec![through.clone(), clear.clone(), below.clone()], 2.0);
    let leg = region
        .ruling(foot(&region, on_cone(0.0, 1.0)), true, false)
        .expect("the leg builds");
    assert!(
        leg.end.is_some_and(|end| end.open),
        "the leg ends at the apex"
    );
    let at = |e: &Edge<f64>| {
        let landings = crate::region::landings(&region, e, &leg, b()).ok()?;
        let mut placed = 0;
        for (at, _, _) in landings {
            let (y, reach) = at.into_parts();
            if leg
                .values()
                .place(y, reach, RuledFaceRegion::<f64>::AT, b())
                .ok()?
                .is_some()
            {
                placed += 1;
            }
        }
        Some(placed)
    };
    assert_eq!(at(&through), Some(0), "the generator through the apex");
    assert_eq!(at(&clear), Some(0), "a generator clear of the apex");
    assert_eq!(at(&below), Some(1), "the rim short of the apex");
}

/// **A point off the surface reads as its foot**, on a cylinder and on a
/// cone: ten times the band's escalation off along the surface normal,
/// every lattice point clear of the boundary reads the side its foot
/// reads, and a point off a rim is on the boundary. The legs and the
/// boundary pre-pass read the foot (`region::QueryFoot`), never the point.
#[test]
fn a_point_off_the_surface_reads_as_its_foot() {
    let off = 10.0 * b().escalate();
    let rect = cylinder(window(1, (0.0, 3.0), (0.0, 2.0), false));
    let normal = |u: f64| Vec3::new(u.cos(), u.sin(), 0.0);
    for d in [off, -off] {
        reads(
            &rect,
            lattice().map(|(u, z)| {
                let truth = both(
                    within(u.rem_euclid(TAU), (0.0, 3.0), 0.01),
                    within(z, (0.0, 2.0), 0.01),
                );
                (wall(u, z) + normal(u) * d, truth)
            }),
            "the window, off its wall",
        );
        assert_eq!(
            rect.contains(wall(1.0, 2.0) + normal(1.0) * d, b()),
            Ok(None),
            "off the window's top rim by {d:e}: on the boundary"
        );
    }
    let frustum = cone(
        vec![
            cone_rim(1, 1.0, (0.0, TAU), true),
            cone_rim(2, 2.0, (0.0, TAU), false),
        ],
        2.0,
    );
    let (s, c) = sin_cos(ALPHA);
    let cone_normal = |u: f64| Vec3::new(c * u.cos(), c * u.sin(), -s);
    for d in [off, -off] {
        reads(
            &frustum,
            cone_lattice().filter(|&(_, v)| v > 0.01).map(|(u, v)| {
                (
                    on_cone(u, v) + cone_normal(u) * d,
                    within(v, (1.0, 2.0), 0.01),
                )
            }),
            "the frustum, off its cone",
        );
        assert_eq!(
            frustum.contains(on_cone(0.4, 2.0) + cone_normal(0.4) * d, b()),
            Ok(None),
            "off the frustum's rim by {d:e}: on the boundary"
        );
    }
}

/// `surface` on each of the frame pins' charts
/// ([`geom::test_support::CHART_FRAMES`]).
fn charts(surface: &geom::Surface<f64>) -> Vec<geom::Surface<f64>> {
    geom::test_support::CHART_FRAMES
        .iter()
        .map(|&(t, flip)| geom::test_support::reframed(surface, t, flip))
        .collect()
}

/// Every region of `regions` answers each of `queries` as the first does.
fn agree(what: &str, regions: &[RuledFaceRegion<f64>], queries: &[(String, Point3<f64>)]) {
    for (at, p) in queries {
        let first = class(regions[0].contains(*p, b()));
        for (k, region) in regions.iter().enumerate().skip(1) {
            assert_eq!(
                class(region.contains(*p, b())),
                first,
                "{what}: frame {k}, {at}"
            );
        }
    }
}

/// The offsets about the band's zero a frame pin reads a query at.
const ZERO_OFFSETS: [f64; 6] = [-5e-9, -1e-9, -5e-10, 5e-10, 1e-9, 5e-9];

/// The cone window `us × vs` of [`on_cone`], charted on `surface`.
fn cone_window(
    surface: &geom::Surface<f64>,
    us: (f64, f64),
    vs: (f64, f64),
) -> RuledFaceRegion<f64> {
    let (charted, surface) = on(surface);
    RuledFaceRegion {
        stretched: None,
        charted,
        surface,
        sense: geom_brep::FaceSense::ALONG,
        reach: reach_of(&surface, 2.0),
        edges: vec![
            cone_rim(1, vs.0, us, true),
            segment(2, on_cone(us.1, vs.0), on_cone(us.1, vs.1)),
            cone_rim(3, vs.1, us, false),
            segment(4, on_cone(us.0, vs.1), on_cone(us.0, vs.0)),
        ],
    }
}

/// The cone of [`on_cone`], apex at the origin about `+z`.
fn cone_z() -> geom::Surface<f64> {
    geom::Surface::Cone(geom::Cone::at_apex(
        geom::Frame::new(Point3::origin(), z_axis(), Vec3::new(1.0, 0.0, 0.0)),
        geom::ConeSlope::fixture_half_angle(ALPHA),
    ))
}

/// **A ruled face's answer about the band's zero depends on no chart
/// frame.** A window of a cylinder and one of a cone are each read on
/// the six frames of [`geom::test_support::CHART_FRAMES`], the axis
/// flipped on one: a flipped axis spans the same locus, and charts it
/// the other way. Each window is read at 60 stations along each of its
/// four edges, at `±5e-10`, `±1e-9` and `±5e-9` off it, 1440 queries a
/// window, and every frame answers as the first. (The measurement on
/// the row read 2400 queries a window, adding `±1e-8` and `±2e-8`: at
/// `±1e-8` some still answer by frame:
/// [`a_cones_circle_legs_read_no_chart_frame_at_the_escalation`].)
#[test]
fn a_ruled_faces_answer_about_the_bands_zero_depends_on_no_chart_frame() {
    let (us, zs) = ((0.4, 2.9), (0.0, 1.5));
    let cylinder = geom::Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), z_axis(), Vec3::new(1.0, 0.0, 0.0)),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let cylinders: Vec<_> = charts(&cylinder)
        .iter()
        .map(|surface| {
            let (charted, surface) = on(surface);
            RuledFaceRegion {
                stretched: None,
                charted,
                surface,
                sense: geom_brep::FaceSense::ALONG,
                reach: reach_of(&surface, 1.0),
                edges: window(1, us, zs, false),
            }
        })
        .collect();
    let mut queries = Vec::new();
    for i in 0..60 {
        let t = f64::from(i) / 60.0 + 0.004;
        let (u, z) = (us.0 + t * (us.1 - us.0), zs.0 + t * (zs.1 - zs.0));
        for o in ZERO_OFFSETS {
            queries.push((format!("rim z0, u {u}, {o:e} off"), wall(u, zs.0 + o)));
            queries.push((format!("rim z1, u {u}, {o:e} off"), wall(u, zs.1 + o)));
            queries.push((format!("ruling u0, z {z}, {o:e} off"), wall(us.0 + o, z)));
            queries.push((format!("ruling u1, z {z}, {o:e} off"), wall(us.1 + o, z)));
        }
    }
    agree("cylinder window", &cylinders, &queries);

    let vs = CONE_VS;
    let cones: Vec<_> = charts(&cone_z())
        .iter()
        .map(|surface| cone_window(surface, us, vs))
        .collect();
    agree("cone window", &cones, &cone_edge_queries(us, &ZERO_OFFSETS));
}

/// **A query whose height does not say its nappe is placed on neither**: a
/// point beside a cone's apex plane is as near one nappe as the other, and
/// the chart names one there by convention, the one its axis opens. Points at
/// `ρ = 3` beside the cone window, at heights `−5e-10`, `−1e-10`, `0` and
/// `1e-10`, are refused on every frame that charts the cone, whichever way its
/// axis runs, and at `±2e-8` the height says the nappe and every frame answers
/// alike: over the window inside it, and under the plane outside. Red if
/// the nappe is read off the chart's foot.
#[test]
fn a_query_beside_a_cones_apex_plane_is_placed_by_its_own_height_alone() {
    let (us, vs) = ((0.4, 2.9), (1.0, 2.0));
    for (k, surface) in charts(&cone_z()).iter().enumerate() {
        let region = cone_window(surface, us, vs);
        for u in [0.5f64, 1.65, 2.8] {
            let read = |h| region.contains(Point3::new(3.0 * u.cos(), 3.0 * u.sin(), h), b());
            for h in [-5e-10, -1e-10, 0.0, 1e-10] {
                assert!(
                    matches!(read(h), Err(RegionRefusal::Escalated(_))),
                    "frame {k}, azimuth {u}, height {h:e}: {:?}",
                    read(h)
                );
            }
            for (h, inside) in [(2e-8, true), (-2e-8, false)] {
                assert_eq!(
                    read(h),
                    Ok(Some(inside)),
                    "frame {k}, azimuth {u}, height {h:e}"
                );
            }
        }
    }
}

/// **A query under the other nappe's ruling is not on it**: beside the apex of
/// a square cone, nine tenths of the band's top under the apex plane, so that its
/// height does not say its nappe, straight under a ruling of a quarter of the
/// nappe over the plane, and farther than the band's top from that ruling and
/// from the apex. Refused, whichever nappe the cone stores as its opening one. Red
/// if the boundary is read at the chart's foot, which is on that ruling.
#[test]
fn a_query_under_the_other_nappes_ruling_is_not_on_it() {
    let up = |u: f64, h: f64| Point3::new(h * u.cos(), h * u.sin(), h);
    for opening in [true, false] {
        let axis = z_axis() * if opening { 1.0 } else { -1.0 };
        let cone = geom::Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(Point3::origin(), axis, x_axis()),
            geom::ConeSlope::fixture_half_angle(PI / 4.0),
        ));
        let (charted, surface) = on(&cone);
        let region = RuledFaceRegion {
            stretched: None,
            charted,
            surface,
            sense: geom_brep::FaceSense::ALONG,
            reach: reach_of(&surface, 2.0),
            edges: vec![
                segment(1, Point3::origin(), up(PI / 2.0, 1.0)),
                rim(2, 1.0, 1.0, (0.0, PI / 2.0), false),
                segment(3, up(0.0, 1.0), Point3::origin()),
            ],
        };
        let h = 0.9 * b().escalate();
        let got = region.contains(Point3::new(h, 0.0, -h), b());
        assert!(
            matches!(got, Err(RegionRefusal::Escalated(_))),
            "stored on its opening nappe {opening}: {got:?}"
        );
    }
}

/// **A cone's circle legs start at the query's closed-form foot, so the
/// crossing's place along them reads no chart frame in their start.**
/// The cone window of [`a_ruled_faces_answer_about_the_bands_zero_depends_on_no_chart_frame`],
/// on its six frames, read at the band's escalation, `±1e-8` off each
/// edge at 60 stations (480 queries). Every answer on every frame is the
/// window's own by its closed form. A frame may refuse where another
/// answers, on the last bits of the rulings, whose origin is their locus,
/// and of the frame a curve carries in its section
/// (`work/onecopy/a-cone-or-torus-leg-carries-its-charts-frame-into-a-crossing-at-the-band.md`):
/// about one query in ten. Where the legs start at `surface.eval(uv)`, the
/// chart's round trip of the foot, it is three in ten, which the ceiling of
/// one in five refuses.
#[test]
fn a_cones_circle_legs_read_no_chart_frame_at_the_escalation() {
    let (us, vs) = ((0.4, 2.9), CONE_VS);
    let cones: Vec<_> = charts(&cone_z())
        .iter()
        .map(|surface| cone_window(surface, us, vs))
        .collect();
    let by_frame: Vec<_> = cone_edge_queries(us, &[-1e-8, 1e-8])
        .into_iter()
        .filter_map(|(name, p)| {
            let all: Vec<_> = cones.iter().map(|r| class(r.contains(p, b()))).collect();
            let (u, v) = (p.y.atan2(p.x), (p - Point3::origin()).norm());
            let holds = us.0 < u && u < us.1 && vs.0 < v && v < vs.1;
            for (k, got) in all.iter().enumerate() {
                assert!(
                    got.as_ref().map_or(true, |got| *got == Some(holds)),
                    "{name}: frame {k} answers {got:?}, and the window holds it: {holds}"
                );
            }
            all.iter().any(|c| *c != all[0]).then_some((name, all))
        })
        .collect();
    assert!(
        by_frame.len() * 5 <= 480,
        "queries a frame answers otherwise at the escalation: {by_frame:?}"
    );
}

/// The frame pins' cone window's slant range.
const CONE_VS: (f64, f64) = (1.0, 2.0);

/// Queries `o` off each of the cone window `us × CONE_VS`'s four edges,
/// for each offset in `offsets`, at 60 stations along them, each named.
fn cone_edge_queries(us: (f64, f64), offsets: &[f64]) -> Vec<(String, Point3<f64>)> {
    let (vs, s) = (CONE_VS, sin_cos(ALPHA).0);
    let mut queries = Vec::new();
    for i in 0..60 {
        let t = f64::from(i) / 60.0 + 0.004;
        let (u, v) = (us.0 + t * (us.1 - us.0), vs.0 + t * (vs.1 - vs.0));
        for &o in offsets {
            queries.push((format!("rim v0, u {u}, {o:e} off"), on_cone(u, vs.0 + o)));
            queries.push((format!("rim v1, u {u}, {o:e} off"), on_cone(u, vs.1 + o)));
            let (g0, g1) = (
                on_cone(us.0 + o / (v * s), v),
                on_cone(us.1 + o / (v * s), v),
            );
            queries.push((format!("generator u0, v {v}, {o:e} off"), g0));
            queries.push((format!("generator u1, v {v}, {o:e} off"), g1));
        }
    }
    queries
}

/// **A parallel from the cone's apex is set aside, not a panic**: the
/// apex's parallel is a point ([`geom_brep::curve_pair::on_surface::FamilyRefusal::PointCircle`]),
/// so the path that would run it gives no ray (`Unread`) and the walk
/// reads another; a parallel off the apex builds. Red against the leg's
/// curve read as built whatever its family answered (the old
/// `unreachable!`).
#[test]
fn a_parallel_from_the_cones_apex_is_set_aside() {
    let region = cone(vec![cone_rim(1, 2.0, (0.0, TAU), true)], 2.0);
    let apex = foot(&region, on_cone(0.0, 0.0));
    assert!(matches!(
        region.single(apex, region::LegFamily::Parallels, true, b()),
        Err(RayFault::Unread)
    ));
    assert!(
        region
            .single(
                foot(&region, on_cone(0.0, 1.0)),
                region::LegFamily::Parallels,
                true,
                b()
            )
            .is_ok()
    );
}

/// The straight spline over `[at, at + 1]` in the plane `z = 0.8` that
/// crosses the plane `y = 0` at `at + 0.35`, at `x = x0`, at a slope of
/// `s` (`geom-brep`'s `section_side_rows` fixture).
fn straight_spline(k: u64, at: f64, x0: f64, s: f64) -> Edge<f64> {
    straight_spline_at(k, at, x0, s, 0.8)
}

/// [`straight_spline`] in the plane at height `z`.
fn straight_spline_at(k: u64, at: f64, x0: f64, s: f64, z: f64) -> Edge<f64> {
    let kv = geom_core::spline::KnotVector::clamped(vec![at, at, at + 1.0, at + 1.0], 1).unwrap();
    let ends = vec![
        Point3::new(x0 - 0.7, -0.7 * s, z),
        Point3::new(x0 + 1.3, 1.3 * s, z),
    ];
    let net = geom::NurbsCurve3::new(kv, ends, vec![1.0; 2]).unwrap();
    edge(
        k,
        geom::Curve3::Nurbs(std::sync::Arc::new(net)),
        (at, at + 1.0),
        true,
    )
}

/// The steep straight spline over `[10⁹, 10⁹ + 1]` in the plane
/// `z = 0.8` whose crossing of `y = 0` stands `3e-10` past a scalar of
/// its parameter, `x_lo` from the axis there, and the next scalar
/// `2.4e-7` further along `x` (`geom-brep`'s `section_side_rows::far_edge`).
fn far_spline(k: u64, x_lo: f64) -> Edge<f64> {
    let (at, step) = (1e9, 1.0 / 8_388_608.0);
    let lo = (0.35f64 / step).floor() * step;
    let root = lo + 3e-10;
    let a = Point3::new(x_lo - 2.0 * lo, -2.0 * root, 0.8);
    let b = Point3::new(a.x + 2.0, a.y + 2.0, 0.8);
    let kv = geom_core::spline::KnotVector::clamped(vec![at, at, at + 1.0, at + 1.0], 1).unwrap();
    let net = geom::NurbsCurve3::new(kv, vec![a, b], vec![1.0; 2]).unwrap();
    edge(
        k,
        geom::Curve3::Nurbs(std::sync::Arc::new(net)),
        (at, at + 1.0),
        true,
    )
}

/// **A spline crossing whose reach reaches across a ruling's bound is in
/// band**; one whose reach clears it lands or is no meeting. The ruling
/// at azimuth 0 runs in the half-plane `x > 0` of `y = 0`, bounded by the
/// axis; a crossing's reach is the edge's length over its bracket, and its
/// section side is decided at both bounds of it.
///
/// - A steep crossing over `[10⁹, 10⁹ + 1]` ([`far_spline`]) whose two
///   adjacent scalars stand `−1.2e-7` and `+1.2e-7` from the axis: its
///   reach, `3.4e-7`, straddles the axis, so the path is set aside in
///   band on the section's row, not blocked and not read past.
/// - The same with the lower scalar on the axis: the reach still reaches
///   the ruling's half, in band, not a graze.
/// - A crossing at a sine of `10⁻³` `3e-7` from the axis: its reach,
///   about `2e-5`, straddles it, in band; `0.3` from it, one sided landing.
/// - At 45° on `[0, 1]` its reach is a few ulps: on the ruling's half one
///   sided landing, on the mirror half none.
///
/// Mutant: the section read at the candidate alone (blocked, a graze, or
/// a landing on the near rows).
#[test]
fn a_spline_crossings_reach_across_a_rulings_bound_is_in_band() {
    let read = |spline: Edge<f64>| {
        let region = cylinder(vec![spline.clone()]);
        let leg = region
            .ruling(foot(&region, wall(0.0, 0.3)), true, true)
            .expect("the leg builds");
        crate::region::landings(&region, &spline, &leg, b())
    };
    let in_band = |label: &str, got: &Result<_, crate::region::Fault>| {
        assert!(
            matches!(
                got,
                Err(crate::ray_walk::RayFault::InBand(RegionRefusal::Escalated(d)))
                    if d.predicate == RuledFaceRegion::<f64>::COMPONENT.erased()
            ),
            "{label} sets the path aside in band on the section's row: {got:?}"
        );
    };
    in_band("two halves", &read(far_spline(7, -1.19e-7)));
    in_band("the axis beside one half", &read(far_spline(7, 0.0)));
    in_band(
        "a shallow crossing near the axis",
        &read(straight_spline(7, 0.0, 3e-7, 1e-3)),
    );
    let clear = read(straight_spline(7, 0.0, 0.3, 1e-3));
    assert!(
        matches!(&clear, Ok(l) if l.len() == 1 && !l[0].2),
        "a shallow crossing clear of the axis, one sided landing: {clear:?}"
    );
    let own = read(straight_spline(7, 0.0, 3e-7, 1.0));
    assert!(
        matches!(&own, Ok(l) if l.len() == 1 && !l[0].2 && (l[0].0.into_parts().0.x - 3e-7).abs() < 3e-7),
        "on the ruling's half, one sided landing: {own:?}"
    );
    let mirror = read(straight_spline(7, 0.0, -3e-7, 1.0));
    assert!(
        matches!(&mirror, Ok(l) if l.is_empty()),
        "on the mirror half, no meeting: {mirror:?}"
    );
}

/// The one landing of `spline` on the ruling at azimuth 0 from `z0`
/// upward, and that leg on the value channel with its end `end` along it
/// (closed, or `open`).
fn landed(
    spline: Edge<f64>,
    z0: f64,
    end: Option<(f64, bool)>,
) -> (
    geom_brep::curve_pair::on_surface::Reached<f64>,
    crate::region::Leg<f64, crate::region::Places<f64>>,
) {
    let region = cylinder(vec![spline.clone()]);
    let mut leg = region
        .ruling(foot(&region, wall(0.0, z0)), true, true)
        .expect("the leg builds");
    leg.end = end.map(|(place, open)| crate::region::End {
        place,
        row: RuledFaceRegion::<f64>::AT.erased(),
        open,
    });
    let got = crate::region::landings(&region, &spline, &leg, b()).expect("the edge lands");
    let [(at, _, _)] = &got[..] else {
        panic!("one landing: {got:?}")
    };
    (*at, leg.values())
}

/// Where the landing `at` stands along `leg`: `Some(place)`, `None` off
/// it, or the fault's class.
fn placed(
    at: geom_brep::curve_pair::on_surface::Reached<f64>,
    leg: &crate::region::Leg<f64, crate::region::Places<f64>>,
) -> Result<Option<f64>, &'static str> {
    let (y, reach) = at.into_parts();
    match leg.place(y, reach, RuledFaceRegion::<f64>::AT, b()) {
        Ok(spread) => Ok(spread.map(|s| s.place)),
        Err(crate::ray_walk::RayFault::Graze) => Err("graze"),
        Err(crate::ray_walk::RayFault::InBand(RegionRefusal::Escalated(d)))
            if d.predicate == RuledFaceRegion::<f64>::AT.erased() =>
        {
            Err("in band")
        }
        Err(other) => panic!("a fault the rows name: {other:?}"),
    }
}

/// **A kept crossing is placed along a ruling with its reach**: the
/// worked example. A spline edge crosses the ruling's plane at a sine of
/// `10⁻³` at `f64`, its reach about `2e-5` along the edge, which is its
/// image along the ruling. Its candidate stands `0.5` along the leg from
/// `z = 0.3`:
///
/// - a corner `5e-6` past the candidate is in band (the end's gap read
///   at `−1.5e-5` and `+2.5e-5`), and one `5e-5` on is decided short;
/// - a corner `5e-5` before it is decided past;
/// - a corner past it by the reach and half the band's zero reads `Zero`
///   at the near bound and a sign at the far: in band;
/// - a steep crossing's reach is a few ulps: a corner in the zero band of
///   it reads `Zero` at both bounds, a graze at a closed end and off the
///   leg at an open one;
/// - a start `5e-6` short of the candidate is straddled, in band, and one
///   `5e-5` short decided.
///
/// Mutants: the end, or the start, read at the candidate alone.
#[test]
fn a_kept_crossing_is_placed_along_a_ruling_with_its_reach() {
    let shallow = || straight_spline(7, 0.0, 0.3, 1e-3);
    let (at, leg) = landed(shallow(), 0.3, None);
    let (_, reach) = at.into_parts();
    let reach = reach.expect("a searched crossing has a reach").in_space();
    assert!(
        (1e-5..3e-5).contains(&reach),
        "the shallow reach: {reach:e}"
    );
    let s = placed(at, &leg).unwrap().expect("ahead of the start");
    assert!((s - 0.5).abs() < 1e-9, "the candidate's place: {s}");
    let with_end = |end: f64, open: bool| placed(at, &landed(shallow(), 0.3, Some((end, open))).1);
    assert_eq!(
        with_end(s + 5e-6, false),
        Err("in band"),
        "5 µm short of the corner"
    );
    assert_eq!(
        with_end(s + 5e-5, false),
        Ok(Some(s)),
        "50 µm short of the corner"
    );
    assert_eq!(with_end(s - 5e-5, false), Ok(None), "50 µm past the corner");
    assert_eq!(
        with_end(s + reach + 0.5e-9, false),
        Err("in band"),
        "Zero at the near bound, a sign at the far"
    );
    let steep = || straight_spline(7, 0.0, 0.3, 1.0);
    let (at, leg) = landed(steep(), 0.3, None);
    let s = placed(at, &leg).unwrap().expect("ahead of the start");
    let at_end = |open| placed(at, &landed(steep(), 0.3, Some((s + 0.5e-9, open))).1);
    assert_eq!(
        at_end(false),
        Err("graze"),
        "both bounds Zero at a closed end"
    );
    assert_eq!(at_end(true), Ok(None), "both bounds Zero at an open end");
    let from = |z0: f64| {
        let (at, leg) = landed(shallow(), z0, None);
        placed(at, &leg)
    };
    assert_eq!(from(0.8 - 5e-6), Err("in band"), "the start straddled");
    assert!(matches!(from(0.8 - 5e-5), Ok(Some(_))), "the start decided");
}

/// **The coarse fixture is in band where its candidate alone answered
/// short** (`work/scalar/a-kept-crossings-place-along-a-leg-is-read-at-the-candidate-alone.md`):
/// [`far_spline`] clear of the axis crosses at `10⁹` with a reach of
/// `3.4e-7`, the parameter's own step, and a corner `1.2e-7` past its
/// candidate along the ruling is inside it. Mutant: the end read at the
/// candidate alone answers short.
#[test]
fn the_coarse_fixtures_corner_inside_its_reach_is_in_band() {
    let far = || far_spline(7, 1e-3);
    let (at, leg) = landed(far(), 0.3, None);
    let s = placed(at, &leg).unwrap().expect("ahead of the start");
    let (_, end_leg) = landed(far(), 0.3, Some((s + 1.2e-7, false)));
    assert_eq!(placed(at, &end_leg), Err("in band"));
}

/// The straight spline over `[0, 1]` tangent to the unit cylinder's
/// parallel at height `0.5` at azimuth `theta`, rising through that
/// parallel's plane at `0.35` with a slope of `s`.
fn rising_spline(k: u64, theta: f64, s: f64) -> Edge<f64> {
    let c = wall(theta, 0.5);
    let d = Vec3::new(-theta.sin(), theta.cos(), s);
    let kv = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let net = geom::NurbsCurve3::new(kv, vec![c - d * 0.35, c + d * 0.65], vec![1.0; 2]).unwrap();
    edge(
        k,
        geom::Curve3::Nurbs(std::sync::Arc::new(net)),
        (0.0, 1.0),
        true,
    )
}

/// **A kept crossing is placed round a circle with its reach**: on the
/// unit cylinder's parallel at height `0.5`, from azimuth `0`, a spline
/// edge rising through its plane at a sine of `10⁻³` at azimuth `1` has a
/// reach of about `2e-5`, whose image round the circle is `R·a/(R − a)`.
/// A corner `5e-6` round past the candidate is in band and one `5e-5`
/// round decided short; a start `5e-6` short of the candidate is
/// straddled, in band. Mutants: the end, or the start, read at the
/// candidate alone.
#[test]
fn a_kept_crossing_is_placed_round_a_circle_with_its_reach() {
    let read = |from: f64, end: Option<f64>| {
        let spline = rising_spline(7, 1.0, 1e-3);
        let region = cylinder(vec![spline.clone()]);
        let mut leg = region
            .parallel(foot(&region, wall(from, 0.5)), true)
            .expect("the leg builds");
        leg.end = end.map(|place| crate::region::End {
            place,
            row: RuledFaceRegion::<f64>::AT.erased(),
            open: false,
        });
        let got = crate::region::landings(&region, &spline, &leg, b()).expect("the edge lands");
        let [(at, _, _)] = &got[..] else {
            panic!("one landing: {got:?}")
        };
        placed(*at, &leg.values())
    };
    let s = read(0.0, None).unwrap().expect("ahead of the start");
    assert!((s - 1.0).abs() < 1e-9, "the candidate's place: {s}");
    assert_eq!(
        read(0.0, Some(s + 5e-6)),
        Err("in band"),
        "5 µm short of the corner"
    );
    assert_eq!(
        read(0.0, Some(s + 5e-5)),
        Ok(Some(s)),
        "50 µm short of the corner"
    );
    assert_eq!(
        read(1.0 - 5e-6, None),
        Err("in band"),
        "the start straddled"
    );
    assert!(
        matches!(read(1.0 - 5e-5, None), Ok(Some(_))),
        "the start decided"
    );
}

/// **What the user sees when no path settles on a straddle**: the
/// worked example's corner `5e-6` past the candidate, its end read at
/// `−1.5e-5` and `+2.5e-5`, set aside in band and refused as the face's
/// escalation, read at rest as a point too close to the boundary
/// (`validate::close_to_boundary`), with the enclosure the two bounds
/// give.
#[test]
fn a_straddles_refusal_reads_as_a_point_too_close_to_the_boundary() {
    let shallow = || straight_spline(7, 0.0, 0.3, 1e-3);
    let (at, leg) = landed(shallow(), 0.3, None);
    let s = placed(at, &leg).unwrap().expect("ahead of the start");
    let (_, end_leg) = landed(shallow(), 0.3, Some((s + 5e-6, false)));
    let (y, reach) = at.into_parts();
    let Err(crate::ray_walk::RayFault::InBand(refusal)) =
        end_leg.place(y, reach, RuledFaceRegion::<f64>::AT, b())
    else {
        panic!("the corner is in band")
    };
    let error = refusal.of_face(crate::entity::FaceKey::default());
    let text = error.to_string();
    assert!(
        text.starts_with(
            "cannot tell what is inside the solid: whether a point lies inside a face, on its \
             boundary, or outside it is undecided: enclosure [-1.5"
        ) && text.contains(", 2.5"),
        "{text}"
    );
    assert_eq!(
        error.summary(),
        "the material witness escalated in band at the instance's boundary — undecided at this ε"
    );
    let (why, recourse, standing) = crate::validate::classify_point_in_solid(
        &error,
        geom_brep::recourse::ReadAt::Run(geom_brep::recourse::Reading::AtRest),
    );
    assert_eq!(
        (why.as_ref(), recourse.as_ref()),
        (
            "whether a point lies inside a face, on its boundary, or outside it is undecided at \
             this tolerance",
            "Recourse: move the point clearly inside or outside the face"
        )
    );
    assert_eq!(standing, Ok(geom_core::ladder::Refusal::InBand));
}

/// **A crossing whose reach straddles a ruling's axis lands somewhere or
/// is set aside, wherever its edge's span ends.** A spline edge crosses
/// the ruling's plane at a sine of `10⁻³`, `5e-7` on the mirror half of
/// the axis, its reach about `2e-5`; its span's end is scanned in 40
/// steps of `0.5e-9` from the parameter `0.35 + 10⁻⁵`.
///
/// - Steps 1 to 9 end the span in the band's gap of the crossing's
///   reach: the crossing reaches `landings` as the ring composite's
///   window at the edge's end, read at its middle with a reach that
///   covers it (`window_middle`), which straddles the axis. Mutant: the
///   middle read alone, red at those steps.
/// - The other steps reach `landings` as a crossing whose section side
///   `meet` reads with its reach, which straddles the axis
///   (`a_spline_crossings_reach_across_a_rulings_bound_is_in_band`).
///   Mutant: the section read at the candidate alone, red from step 10.
#[test]
fn a_windows_section_side_is_read_with_its_reach() {
    let mut skipped = Vec::new();
    for i in 0..40 {
        let t1 = 0.35 + 1.0e-5 + f64::from(i) * 0.5e-9;
        let mut spline = straight_spline(7, 0.0, -5e-7, 1e-3);
        spline.t1 = t1;
        spline.turn = crate::region::fixture_turn(0.0, t1);
        let region = cylinder(vec![spline.clone()]);
        let leg = region
            .ruling(foot(&region, wall(0.0, 0.3)), true, true)
            .expect("the leg builds");
        if matches!(crate::region::landings(&region, &spline, &leg, b()), Ok(l) if l.is_empty()) {
            skipped.push(t1);
        }
    }
    assert!(
        skipped.is_empty(),
        "a crossing whose reach straddles the axis read as no meeting, at span ends {skipped:?}"
    );
}

/// The straight spline over `[0, 1]` running nearly along the ruling at
/// azimuth 0, crossing its plane `y = 0` at height `0.8` at a sine of
/// `s`, `tail` metres (the edge's parameter is its length to within `s²`)
/// before its end.
fn along_ruling_spline(k: u64, s: f64, tail: f64) -> Edge<f64> {
    let c = wall(0.0, 0.8);
    let d = Vec3::new(0.0, s, 1.0);
    let kv = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let net =
        geom::NurbsCurve3::new(kv, vec![c - d * (1.0 - tail), c + d * tail], vec![1.0; 2]).unwrap();
    edge(
        k,
        geom::Curve3::Nurbs(std::sync::Arc::new(net)),
        (0.0, 1.0),
        true,
    )
}

/// **A crossing read as the edge's own end carries the reach it stands
/// for.** A spline edge running nearly along the ruling crosses its plane
/// at a sine of `10⁻³`, `10⁻⁴` or `10⁻⁵`, `tail` metres short of its own
/// end, which then stands within the band's zero of the plane: the
/// crossing reaches the leg as the edge's end, joined to it by its run.
/// Its reach covers the run back to the model's crossing, so a corner
/// half way between the two is not read past (the model's crossing
/// alone is short of it): the reading is in band. Mutant: the end's
/// reach handed on as zero, which reads the corner past.
#[test]
fn a_crossing_read_as_the_edges_end_carries_its_reach() {
    for (s, tail) in [(1e-3, 8e-7), (1e-4, 8e-6), (1e-5, 5e-5)] {
        let spline = || along_ruling_spline(7, s, tail);
        let (at, leg) = landed(spline(), 0.3, None);
        let (_, reach) = at.into_parts();
        let reach = reach
            .expect("an end joined to a crossing has a reach")
            .in_space();
        assert!(
            reach >= tail,
            "sine {s:e}: the reach {reach:e} covers the run {tail:e}"
        );
        assert!(
            matches!(placed(at, &leg), Ok(Some(_))),
            "sine {s:e}: on the leg"
        );
        let truth = landed(spline(), 0.3, Some((0.5 + 0.5 * tail, false))).1;
        assert_eq!(
            truth
                .place(wall(0.0, 0.8), None, RuledFaceRegion::<f64>::AT, b())
                .map(|s| s.map(|s| s.place))
                .map_err(|_| ()),
            Ok(Some(0.5)),
            "sine {s:e}: the model's crossing alone is short of the corner"
        );
        assert_eq!(
            placed(at, &truth),
            Err("in band"),
            "sine {s:e}: the end's reach reaches the corner"
        );
    }
}

/// **A parallel leg a point at this band, read with a reach, grazes**:
/// on the cone, the parallel through a point `5e-10` from the axis (the
/// band's zero) builds, and a crossing on it read with a reach of
/// `10⁻¹⁵` grazes as the leg's start does alone; it does not panic.
/// Mutant: the radius's reading declared positive.
#[test]
fn a_parallel_at_the_cones_apex_read_with_a_reach_grazes() {
    let v = 5e-10 / sin_cos(ALPHA).0;
    let region = cone(vec![cone_rim(1, 2.0, (0.0, TAU), true)], 2.0);
    let leg = region
        .parallel(foot(&region, on_cone(0.0, v)), true)
        .expect("the parallel builds");
    let got = leg.values().place(
        on_cone(1.0, v),
        Some(MeetingReach::Space(1e-15)),
        RuledFaceRegion::<f64>::AT,
        b(),
    );
    assert!(
        matches!(got, Err(crate::ray_walk::RayFault::Graze)),
        "{got:?}"
    );
}

/// A straight edge over `[at, at + 1]` running along `y` through
/// `(x0, ·, z)`, crossing the plane `y = 0` square at `at + 0.35`.
fn across_spline(k: u64, at: f64, x0: f64, z: f64) -> Edge<f64> {
    let kv = geom_core::spline::KnotVector::clamped(vec![at, at, at + 1.0, at + 1.0], 1).unwrap();
    let net = geom::NurbsCurve3::new(
        kv,
        vec![Point3::new(x0, -0.35, z), Point3::new(x0, 0.65, z)],
        vec![1.0; 2],
    )
    .unwrap();
    edge(
        k,
        geom::Curve3::Nurbs(std::sync::Arc::new(net)),
        (at, at + 1.0),
        true,
    )
}

/// **An unsided meeting is off the leg only where its reach is**: an
/// edge crossing the ruling's plane square on the axis, at a parameter
/// near `2²⁰` whose step is about `2.3e-10`, is unsided (its reach and its
/// point both in the band's zero of the axis). With the leg's end
/// `1.01e-8` before it, its place alone is decided past the end, and
/// with its reach the end's gap reaches it: it is not read off the leg,
/// and grazes. Mutant: `landings`' unsided arm drops the reach and skips
/// the meeting.
#[test]
fn an_unsided_meeting_is_off_the_leg_only_where_its_reach_is() {
    let at = 1_048_576.0;
    let spline = || across_spline(7, at, 0.0, 0.8);
    let region = cylinder(vec![spline()]);
    let mut leg = region
        .ruling(foot(&region, wall(0.0, 0.3)), true, true)
        .expect("the leg builds");
    let whole = crate::region::landings(&region, &spline(), &leg, b());
    assert!(
        matches!(whole, Err(crate::ray_walk::RayFault::Graze)),
        "{whole:?}"
    );
    leg.end = Some(crate::region::End {
        place: 0.5 - 1.01e-8,
        row: RuledFaceRegion::<f64>::AT.erased(),
        open: false,
    });
    let got = crate::region::landings(&region, &spline(), &leg, b());
    assert!(
        matches!(got, Err(crate::ray_walk::RayFault::Graze)),
        "{got:?}"
    );
}

/// **A meeting whose section reads in band is no meeting off the leg**:
/// the shallow crossing `3e-7` from the axis, whose reach of about `2e-5`
/// holds the axis and a side of it, `0.5` up the ruling. A leg that
/// starts past it, and one that ends well short of it, land nothing; one
/// that ends within its reach short of it does not decide it off, and the
/// path is set aside in band on the section's row. Every ruling of a
/// cone meets the apex's crossings so: only what stands off the leg is
/// dropped. Mutant: `landings` refuses on the section before the place.
#[test]
fn a_meeting_read_in_band_is_none_where_it_stands_off_the_leg() {
    let spline = straight_spline(7, 0.0, 3e-7, 1e-3);
    let region = cylinder(vec![spline.clone()]);
    let lands = |z: f64, end: Option<f64>| {
        let mut leg = region
            .ruling(foot(&region, wall(0.0, z)), true, true)
            .expect("the leg builds");
        leg.end = end.map(|place| crate::region::End {
            place,
            row: RuledFaceRegion::<f64>::AT.erased(),
            open: false,
        });
        crate::region::landings(&region, &spline, &leg, b())
    };
    for (z, end) in [(1.5, None), (0.3, Some(0.2)), (0.3, Some(0.5 - 1e-3))] {
        let got = lands(z, end);
        assert!(
            matches!(&got, Ok(l) if l.is_empty()),
            "from {z} to {end:?}: {got:?}"
        );
    }
    for end in [None, Some(0.5 - 5e-6)] {
        let got = lands(0.3, end);
        assert!(
            matches!(
                got,
                Err(crate::ray_walk::RayFault::InBand(RegionRefusal::Escalated(d)))
                    if d.predicate == RuledFaceRegion::<f64>::COMPONENT.erased()
            ),
            "to {end:?}: {got:?}"
        );
    }
}

/// **A window past the leg's end is off the leg only where its reach
/// is**: a shallow spline `0.3` clear of the axis whose span ends in the
/// band's gap of the ruling's plane, past it or short of it, reaches
/// `landings` as a window at that end, its cover microns from its middle. With the leg's end half a micron before the
/// window's place, the middle alone is decided past it, and the window's
/// reach is not: the path is set aside in band, never read as no
/// meeting. With the end a millimetre before it the whole window is off
/// the leg, and lands nothing. The span's end is scanned across each
/// slot. Mutants: the window's `off_leg` read at its middle alone, which
/// lands nothing at the near end; the ring composite's window set aside
/// whole, in band at the far one.
#[test]
fn a_window_past_the_legs_end_is_off_it_only_where_its_reach_is() {
    for from in [0.35 + 1.0e-5, 0.35 - 4.0e-6] {
        let mut windows = 0;
        for i in 0..40 {
            let t1 = from + f64::from(i) * 0.5e-9;
            let mut spline = straight_spline(7, 0.0, 0.3, 1e-3);
            spline.t1 = t1;
            spline.turn = crate::region::fixture_turn(0.0, t1);
            let region = cylinder(vec![spline.clone()]);
            let lands = |end: Option<f64>| {
                let mut leg = region
                    .ruling(foot(&region, wall(0.0, 0.3)), true, true)
                    .expect("the leg builds");
                leg.end = end.map(|place| crate::region::End {
                    place,
                    row: RuledFaceRegion::<f64>::AT.erased(),
                    open: false,
                });
                crate::region::landings(&region, &spline, &leg, b())
            };
            let in_band = |got: &Result<_, crate::region::Fault>| {
                matches!(got, Err(crate::ray_walk::RayFault::InBand(_)))
            };
            if !in_band(&lands(None)) {
                continue;
            }
            windows += 1;
            let near = lands(Some(0.5 - 5e-7));
            assert!(in_band(&near), "t1 {t1}, the end in the window: {near:?}");
            let clear = lands(Some(0.5 - 1e-3));
            assert!(
                matches!(&clear, Ok(l) if l.is_empty()),
                "t1 {t1}, the end clear of the window: {clear:?}"
            );
        }
        assert!(windows > 0, "the slot at {from} holds windows");
    }
}

/// The parabola over `[0, 1]` in the plane `z = 0.8` that turns back
/// `5e-9` short of the plane `y = 0`, at `x = 0.6`: a touch in the band's
/// gap.
fn touching_parabola(k: u64) -> Edge<f64> {
    let kv = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let net = [(0.1, 0.25), (0.6, -0.25), (1.1, 0.25)].map(|(x, y)| Point3::new(x, 5e-9 + y, 0.8));
    let net = geom::NurbsCurve3::new(kv, net.to_vec(), vec![1.0; 3]).unwrap();
    edge(
        k,
        geom::Curve3::Nurbs(std::sync::Arc::new(net)),
        (0.0, 1.0),
        true,
    )
}

/// **A touch read in band is no meeting where its window is off the
/// leg** ([`touching_parabola`], `MeetFault::Touch`). The
/// whole ruling is set aside in band; one that starts past it, or ends a
/// centimetre short of it, lands nothing. Mutant: a touch's window set
/// aside wherever it stands.
#[test]
fn a_touch_read_in_band_is_none_where_it_stands_off_the_leg() {
    let spline = touching_parabola(7);
    let region = cylinder(vec![spline.clone()]);
    let lands = |z: f64, end: Option<f64>| {
        let mut leg = region
            .ruling(foot(&region, wall(0.0, z)), true, true)
            .expect("the leg builds");
        leg.end = end.map(|place| crate::region::End {
            place,
            row: RuledFaceRegion::<f64>::AT.erased(),
            open: false,
        });
        crate::region::landings(&region, &spline, &leg, b())
    };
    let whole = lands(0.3, None);
    assert!(
        matches!(whole, Err(crate::ray_walk::RayFault::InBand(_))),
        "{whole:?}"
    );
    for (z, end) in [(1.5, None), (0.3, Some(0.49))] {
        let got = lands(z, end);
        assert!(
            matches!(&got, Ok(l) if l.is_empty()),
            "from {z} to {end:?}: {got:?}"
        );
    }
}

/// **An unread meeting farther than the closest crossing changes nothing
/// a path reads**: the shallow spline `3e-7` from the axis at `z = 0.8`,
/// whose section reads in band, and the parabola's touch there, each with
/// a rim. A ruling that meets the rim first, a millimetre or more before
/// it, reads the rim's side; one that meets the spline first is in band
/// on the spline's own row, the rim beyond it or not; and so is one whose
/// rim stands within the spline's reach of it, at its place or half the
/// reach short of it, and one that starts half the reach short of it, a rim
/// ahead of both. Two rims short of it that the path does not tell apart
/// are their own fault, not the spline's. Mutants: an unread meeting
/// refused before the closest is asked; an unread one dropped; one offered
/// at its place without its reach; one the start straddles passed over; an
/// unread one's fault given for whatever the closest reads.
#[test]
fn an_unread_meeting_past_the_closest_crossing_decides_nothing() {
    for (spline, row) in [
        (
            straight_spline(7, 0.0, 3e-7, 1e-3),
            RuledFaceRegion::<f64>::COMPONENT.erased(),
        ),
        (
            touching_parabola(7),
            geom_brep::CompositeRead::Turn.erased(),
        ),
    ] {
        // The curve stands off the wall, where its cover would clear it.
        let spline = crate::region::uncovered(&spline);
        let reads = |rims: &[(f64, bool)], z: f64| {
            let mut edges = vec![spline.clone()];
            edges.extend(
                rims.iter()
                    .zip(8..)
                    .map(|(&(z, forward), k)| rim(k, z, 1.0, (2.0, 2.0 + TAU), forward)),
            );
            let region = cylinder(edges);
            let leg = region
                .ruling(foot(&region, wall(0.0, z)), true, true)
                .expect("the leg builds");
            crate::region::read_leg(&region, &leg, b())
        };
        let in_band = |got: &Result<bool, crate::region::Fault>| {
            matches!(
                got,
                Err(crate::ray_walk::RayFault::InBand(RegionRefusal::Escalated(d)))
                    if d.predicate == row
            )
        };
        for z in [0.5, 0.799] {
            let (one, other) = (reads(&[(z, true)], 0.3), reads(&[(z, false)], 0.3));
            assert!(
                matches!((&one, &other), (Ok(a), Ok(c)) if a != c),
                "{row}, the rim at {z}: {one:?}, {other:?}"
            );
        }
        let alone = reads(&[], 0.3);
        assert!(in_band(&alone), "{row}, alone: {alone:?}");
        let beyond = reads(&[(1.0, true)], 0.3);
        assert!(in_band(&beyond), "{row}, the rim beyond: {beyond:?}");
        let half = {
            let region = cylinder(vec![spline.clone()]);
            let leg = region
                .ruling(foot(&region, wall(0.0, 0.3)), true, true)
                .expect("the leg builds");
            let (landings, unread) =
                crate::region::meetings_alone(&region, &spline, &leg, b()).expect("the edge reads");
            let ([], [meeting]) = (&landings[..], &unread[..]) else {
                panic!("{row}, one unread meeting: {landings:?} {unread:?}")
            };
            0.5 * meeting.at.1.expect("a reach").in_space()
        };
        assert!(half > 10.0 * b().zero(), "{row}, half the reach: {half:e}");
        for z in [0.8, 0.8 - half] {
            let within = reads(&[(z, true)], 0.3);
            assert!(in_band(&within), "{row}, the rim at {z}: {within:?}");
        }
        // Two rims the path does not tell apart, short of the unread one.
        let tied = reads(&[(0.5, true), (0.5, false)], 0.3);
        assert!(
            matches!(tied, Err(crate::ray_walk::RayFault::Graze)),
            "{row}, two rims at one place: {tied:?}"
        );
        let close = reads(&[(0.5, true), (0.5 + 5e-9, false)], 0.3);
        assert!(
            matches!(&close, Err(crate::ray_walk::RayFault::InBand(RegionRefusal::Escalated(d)))
                if d.predicate == RuledFaceRegion::<f64>::SIDE_ROWS.0.erased()),
            "{row}, two rims in band of each other: {close:?}"
        );
        let straddled = reads(&[(1.0, true)], 0.8 - half);
        assert!(in_band(&straddled), "{row}, the start: {straddled:?}");
    }
}

/// **Two crossings whose spans overlap on a path are in band; two that
/// clear are ordered.** Two shallow spline edges cross the ruling's
/// plane at a sine of `10⁻³`, each with a reach of about `2e-5`, at
/// heights `3e-5` apart: their gap is past one reach and short of both,
/// so the path's order of them straddles, in band on the order's row.
/// `10⁻⁴` apart they are ordered and the path reads a side. Mutants:
/// `offer` pushing the place alone, or the order taking one reach.
#[test]
fn two_crossings_whose_spans_overlap_on_a_path_are_in_band() {
    let read = |gap: f64| {
        let edges = vec![
            straight_spline_at(7, 0.0, 0.3, 1e-3, 0.8),
            straight_spline_at(8, 0.0, 0.3, 1e-3, 0.8 + gap),
        ];
        let region = cylinder(edges);
        let leg = region
            .ruling(foot(&region, wall(0.0, 0.3)), true, true)
            .expect("the leg builds");
        crate::region::read_leg(&region, &leg, b())
    };
    let overlap = read(3e-5);
    assert!(
        matches!(&overlap, Err(crate::ray_walk::RayFault::InBand(RegionRefusal::Escalated(d)))
            if d.predicate == RuledFaceRegion::<f64>::SIDE_ROWS.0.erased()),
        "{overlap:?}"
    );
    assert!(read(1e-4).is_ok(), "clear: {:?}", read(1e-4));
}

/// **Round a circle the image is `R·a/(R − a)`, and it wraps the start.**
/// A spline edge rising through the unit cylinder's parallel at a sine
/// of `10⁻⁵` has a reach `a` of about `2e-3`, whose image round the unit
/// circle is `a/(1 − a)`, about `a + 4e-6`. A corner `a + 2e-6` round past
/// the candidate is inside the image and in band, though past the bare
/// reach. A crossing at a sine of `10⁻³` `5e-6` behind the leg's start,
/// a whole turn ahead, has an image that wraps the start: in band.
/// Mutants: the image the bare reach (the corner read short); the start
/// read at the place alone (the wrap read a whole turn ahead).
#[test]
fn a_circles_image_is_past_its_reach_and_wraps_the_start() {
    let read = |slope: f64, from: f64, end: Option<f64>| {
        let spline = rising_spline(7, 1.0, slope);
        let region = cylinder(vec![spline.clone()]);
        let mut leg = region
            .parallel(foot(&region, wall(from, 0.5)), true)
            .expect("the leg builds");
        leg.end = end.map(|place| crate::region::End {
            place,
            row: RuledFaceRegion::<f64>::AT.erased(),
            open: false,
        });
        let got = crate::region::landings(&region, &spline, &leg, b()).expect("the edge lands");
        let [(at, _, _)] = &got[..] else {
            panic!("one landing: {got:?}")
        };
        (*at, placed(*at, &leg.values()))
    };
    let (at, s) = read(1e-5, 0.0, None);
    let s = s.unwrap().expect("ahead of the start");
    let a = at.into_parts().1.expect("a reach").in_space();
    assert!((1e-3..4e-3).contains(&a), "the reach: {a:e}");
    assert_eq!(
        read(1e-5, 0.0, Some(s + a + 2e-6)).1,
        Err("in band"),
        "inside the image"
    );
    assert_eq!(
        read(1e-5, 0.0, Some(s + a + 2e-5)).1,
        Ok(Some(s)),
        "past the image"
    );
    assert_eq!(
        read(1e-3, 1.0 + 5e-6, None).1,
        Err("in band"),
        "the image wraps the start"
    );
}

/// The straight spline as [`straight_spline`], crossing `y = 0` at the
/// parameter `at` of `[0, 1]`, at a slope of `s`.
fn crossing_at(k: u64, x0: f64, s: f64, at: f64) -> Edge<f64> {
    let kv = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let ends = vec![
        Point3::new(x0 - 2.0 * at, -2.0 * at * s, 0.8),
        Point3::new(x0 + 2.0 * (1.0 - at), 2.0 * (1.0 - at) * s, 0.8),
    ];
    let net = geom::NurbsCurve3::new(kv, ends, vec![1.0; 2]).unwrap();
    edge(
        k,
        geom::Curve3::Nurbs(std::sync::Arc::new(net)),
        (0.0, 1.0),
        true,
    )
}

/// A two-piece straight spline over `[0, 1]` with a crease at `0.5`,
/// `gap` along `x` past its crossing of `y = 0` at a slope of `s`, bent up
/// in `z` past the crease.
fn creased(k: u64, s: f64, gap: f64) -> Edge<f64> {
    let kv = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap();
    let crease = Point3::new(0.3 + gap, gap * s, 0.8);
    let net = geom::NurbsCurve3::new(
        kv,
        vec![
            Point3::new(crease.x - 1.0, crease.y - s, 0.8),
            crease,
            Point3::new(crease.x + 1.0, crease.y + s, 1.3),
        ],
        vec![1.0; 3],
    )
    .unwrap();
    edge(
        k,
        geom::Curve3::Nurbs(std::sync::Arc::new(net)),
        (0.0, 1.0),
        true,
    )
}

/// **A crossing the kernel could not place along its edge blocks the
/// path on the edge**, at each of the producers a built edge reaches:
/// - the end rule: a crossing at a sine of `10⁻³`, `10⁻⁵` m short of its
///   edge's end, its reach `2e-5` holding the end, reads apart from the
///   end at some candidates and at it at others;
/// - a crease: the same crossing `10⁻⁵` along `x` short of a crease of its
///   edge, its reach holding the crease.
///
/// Each is `RegionRefusal::CrossingUnread`, which the point-in-solid door
/// stands as `Refusal::Unsettled`, as `geom_brep::roots::Unsettled::Reach`
/// does. Mutant: `landings`' `Unsettled::Reach` arm removed.
#[test]
fn a_crossing_the_kernel_could_not_place_blocks_the_path_on_its_edge() {
    let read = |spline: Edge<f64>| {
        let region = cylinder(vec![spline.clone()]);
        let leg = region
            .ruling(foot(&region, wall(0.0, 0.3)), true, true)
            .expect("the leg builds");
        crate::region::landings(&region, &spline, &leg, b())
    };
    for (label, spline) in [
        ("the end rule", crossing_at(7, 0.3, 1e-3, 1.0 - 0.5e-5)),
        ("a crease", creased(7, 1e-3, 1e-5)),
    ] {
        let got = read(spline);
        let Err(crate::ray_walk::RayFault::Blocked(refusal @ RegionRefusal::CrossingUnread { .. })) =
            got
        else {
            panic!("{label}: {got:?}")
        };
        assert_eq!(
            refusal.of_face(crate::entity::FaceKey::default()).refusal(),
            Ok(geom_core::ladder::Refusal::Unsettled),
            "{label}"
        );
    }
}

/// **A crossing the ring composite reads as its edge's end carries the
/// arc it stands for**: a steep crossing `10⁻¹⁰` of the edge's parameter
/// short of the edge's end (bracketed within the band's zero of it), or
/// the same past it,
/// lands at the end with a reach that covers the model's crossing,
/// `2.83e-10` m from the end's point. Mutant: the walk's end handed on
/// with no arc.
#[test]
fn a_crossing_the_composite_reads_as_the_edges_end_carries_its_arc() {
    for tail in [1e-10, -1e-10] {
        let spline = crossing_at(7, 0.3, 1.0, 1.0 - tail);
        let region = cylinder(vec![spline.clone()]);
        let leg = region
            .ruling(foot(&region, wall(0.0, 0.3)), true, true)
            .expect("the leg builds");
        let got = crate::region::landings(&region, &spline, &leg, b()).expect("the edge lands");
        let [(at, t, true)] = &got[..] else {
            panic!("tail {tail:e}: one landing at the end: {got:?}")
        };
        assert_eq!(*t, 1.0, "tail {tail:e}: at the end");
        let reach = at.into_parts().1;
        assert!(
            reach.is_some_and(|r| r.in_space() >= 2.8e-10),
            "tail {tail:e}: the reach covers the model's crossing: {reach:?}"
        );
    }
}

/// **A crossing just past the edge's end is read with its reach too**:
/// the edge running along the ruling as
/// [`a_crossing_read_as_the_edges_end_carries_its_reach`]'s, ending
/// `5e-10` m short of its crossing of the plane at a sine of `10⁻³`,
/// `10⁻⁴` or `10⁻⁵`, lands at its end with a reach covering the model's
/// crossing past it. Ending `5e-7`,
/// `5e-6` or `5e-5` m short, its end stands `5e-10` m off the plane,
/// within the band, so the end and the crossing are one meeting (DL5.2):
/// it lands at the end too, with a reach covering the crossing `5e-10/s`
/// past it, never a landing read at the end alone. Mutant: the walk's
/// past-the-end arc dropped.
#[test]
fn a_crossing_just_past_the_edges_end_is_read_with_its_reach() {
    for s in [1e-3, 1e-4, 1e-5] {
        let read = |tail: f64| {
            let spline = along_ruling_spline(7, s, tail);
            let region = cylinder(vec![spline.clone()]);
            let leg = region
                .ruling(foot(&region, wall(0.0, 0.3)), true, true)
                .expect("the leg builds");
            crate::region::landings(&region, &spline, &leg, b())
        };
        for past in [5e-10, 5e-10 / s] {
            let got = read(-past);
            let Ok(landed) = &got else {
                panic!("sine {s:e}, {past:e} m past: {got:?}")
            };
            let [(at, t, true)] = &landed[..] else {
                panic!("sine {s:e}, {past:e} m past: one landing at the end: {got:?}")
            };
            assert_eq!(*t, 1.0, "sine {s:e}, {past:e} m past");
            let reach = at.into_parts().1;
            assert!(
                reach.is_some_and(|r| r.in_space() >= past),
                "sine {s:e}: the reach covers the crossing {past:e} m past the end: {reach:?}"
            );
        }
    }
}

/// **A steep crossing joined to the edge's end is reached from the end.**
/// A spline edge running along the ruling crosses its plane at a sine of
/// `10⁻²`, `8e-8` short of its own end, which stands within the band's
/// zero of the plane: the meeting is the end's, at the end's point, and
/// the model's crossing stands `8e-8` back along the edge. The crossing's
/// own bracket is two adjacent scalars, so its length is no reach from
/// the end: the reach is the edge's length over the run from the end to
/// the bracket. Mutant: a joined end handed its place's own reach
/// (`Place::reach`), which is `1e-16` here.
#[test]
fn a_steep_crossing_joined_to_the_edges_end_is_reached_from_the_end() {
    let tail = 8e-8;
    let (at, _) = landed(along_ruling_spline(7, 1e-2, tail), 0.3, None);
    let (point, reach) = at.into_parts();
    let reach = reach
        .expect("an end joined to a crossing has a reach")
        .in_space();
    let model = (point - wall(0.0, 0.8)).norm();
    assert!((model - tail).abs() < 1e-11, "the end's point: {model:e}");
    assert!(
        reach >= model,
        "the reach {reach:e} covers the model's crossing, {model:e} from the end"
    );
}

/// **No end-read crossing carries a reach short of the exact crossing**:
/// every landing of an edge running along the ruling, its model crossing
/// `tail` metres short of its end (negative: past it, on the
/// continuation), at two bands and five sines, the end from a hundredth
/// of the band's zero to a hundred escalations off the plane in steps of
/// five twelfths of a decade (a sample of the review's scan, which adds a
/// third band and every twelfth),
/// read against the exact crossing at height `0.8`, `0.5` along the leg:
/// the reach handed on covers the distance from the landing's point to
/// the model's crossing, and no corner is read on the side the model's
/// crossing contradicts. Mutant: a joined end handed its place's own
/// reach. The walk's within-band and past-the-end arcs are pinned by
/// their own rows (`a_crossing_the_composite_reads_as_the_edges_end_carries_its_arc`,
/// `a_crossing_just_past_the_edges_end_is_read_with_its_reach`): here
/// the end reaches the leg joined by its run, whose reach
/// (`on_surface::reach_of`) covers theirs, and zeroing either is green
/// over the review's whole scan as over this sample.
#[test]
fn no_end_read_crossing_carries_a_reach_short_of_the_exact_crossing() {
    let truth = wall(0.0, 0.8);
    let mut short = Vec::new();
    let mut wrong = Vec::new();
    let mut classes = std::collections::BTreeMap::<String, usize>::new();
    for band in [b(), Band::new(1e-12, 1e-11).unwrap()] {
        for s in [1e-3, 1e-4, 1e-5, 1e-2, 0.3] {
            for k in (-60..=60).step_by(5) {
                if k == 0 {
                    continue;
                }
                // The end's distance off the plane, from a hundredth of the
                // band's zero to a hundred escalations, either side.
                let off = band.zero() * 10f64.powf(f64::from(k).abs() / 12.0 - 2.0);
                let tail = f64::from(k).signum() * off / s;
                if tail.abs() > 0.4 {
                    continue;
                }
                let spline = along_ruling_spline(7, s, tail);
                let region = cylinder(vec![spline.clone()]);
                let leg = region
                    .ruling(foot(&region, wall(0.0, 0.3)), true, true)
                    .expect("the leg builds");
                let got = crate::region::landings(&region, &spline, &leg, band);
                let class = match &got {
                    Ok(l) => format!("{} landing(s)", l.len()),
                    Err(crate::ray_walk::RayFault::InBand(_)) => "in band".into(),
                    Err(crate::ray_walk::RayFault::Graze) => "graze".into(),
                    Err(crate::ray_walk::RayFault::Blocked(_)) => "blocked".into(),
                    Err(_) => "other".into(),
                };
                *classes
                    .entry(format!(
                        "{:e} {class} {}",
                        band.zero(),
                        if tail > 0.0 { "short" } else { "past" }
                    ))
                    .or_default() += 1;
                let Ok(got) = got else { continue };
                if got.is_empty() && tail > 0.0 && off > band.escalate() * 2.0 {
                    wrong.push(format!(
                        "band {:e} sine {s:e} tail {tail:e}: no landing, the model crosses",
                        band.zero()
                    ));
                }
                for (at, _, _) in &got {
                    let (y, reach) = at.into_parts();
                    let apart = (y - truth).norm();
                    if reach.map_or(0.0, MeetingReach::in_space) + band.zero() < apart {
                        short.push(format!(
                            "band {:e} sine {s:e} tail {tail:e}: reach {reach:?} short of {apart:e}",
                            band.zero()
                        ));
                    }
                    if tail <= 0.0 {
                        continue;
                    }
                    // Corners about the model's crossing: the model is
                    // short of one past it and past one before it.
                    for share in [0.1, 0.5, 0.9, -0.5, -2.0, 2.0] {
                        let corner = 0.5 + share * tail;
                        if (share * tail).abs() < 2.0 * band.escalate() {
                            continue;
                        }
                        let mut bounded = region
                            .ruling(foot(&region, wall(0.0, 0.3)), true, true)
                            .expect("the leg builds");
                        bounded.end = Some(crate::region::End {
                            place: corner,
                            row: RuledFaceRegion::<f64>::AT.erased(),
                            open: false,
                        });
                        let read =
                            bounded
                                .values()
                                .place(y, reach, RuledFaceRegion::<f64>::AT, band);
                        let model_short = share > 0.0;
                        match read {
                            Ok(Some(_)) if !model_short => wrong.push(format!(
                                "band {:e} sine {s:e} tail {tail:e} share {share}: read short, the model past",
                                band.zero()
                            )),
                            Ok(None) if model_short => wrong.push(format!(
                                "band {:e} sine {s:e} tail {tail:e} share {share}: read past, the model short",
                                band.zero()
                            )),
                            _ => {}
                        }
                    }
                }
            }
        }
    }
    assert!(
        short.is_empty() && wrong.is_empty(),
        "short reaches {short:#?}, wrong sides {wrong:#?}, over {classes:#?}"
    );
}

/// **A joined end's section side is read with its run's reach**: a
/// shallow crossing `10⁻⁶` on the mirror half of the ruling's plane, its
/// edge ending `8e-6` on, on the ruling's own half and within the band's
/// zero of the plane. The meeting is the end's, joined by its run; the
/// model's crossing is none of the ruling's. Read with the run's reach
/// the section straddles the axis, in band. Mutant: the joined end's
/// section read at its point alone, a sided landing.
#[test]
fn a_joined_ends_section_side_is_read_with_its_reach() {
    let spline = crossing_at(7, -1e-6, 1e-4, 1.0 - 4e-6);
    let region = cylinder(vec![spline.clone()]);
    let leg = region
        .ruling(foot(&region, wall(0.0, 0.3)), true, true)
        .expect("the leg builds");
    let got = crate::region::landings(&region, &spline, &leg, b());
    assert!(
        matches!(
            &got,
            Err(crate::ray_walk::RayFault::InBand(RegionRefusal::Escalated(d)))
                if d.predicate == RuledFaceRegion::<f64>::COMPONENT.erased()
        ),
        "{got:?}"
    );
}

/// The straight edge from `a` to `b` on a one-span spline of degree 1.
fn spline_segment(k: u64, a: Point3<f64>, b: Point3<f64>) -> Edge<f64> {
    let kv = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let net = geom::NurbsCurve3::new(kv, vec![a, b], vec![1.0; 2]).unwrap();
    edge(
        k,
        geom::Curve3::Nurbs(std::sync::Arc::new(net)),
        (0.0, 1.0),
        true,
    )
}

/// The cone window `us × vs`, `0 < vs.0 < vs.1`, on the opening nappe or
/// (`mirror`) carried through the apex onto the other, its two parallels
/// on splines ([`crate::region::fixture_spline_of_arc`]) and its two
/// generators on lines or on splines.
fn splined_window(
    us: (f64, f64),
    vs: (f64, f64),
    mirror: bool,
    generators: bool,
) -> Vec<Edge<f64>> {
    let side = if mirror { -1.0 } else { 1.0 };
    let run = |k, a, b| {
        if generators {
            spline_segment(k, a, b)
        } else {
            segment(k, a, b)
        }
    };
    let arc = |k, v: f64, forward: bool| {
        // The point reflection through the apex takes the parallel at `v`
        // to the one at `−v`, half a turn round.
        let turn = if mirror { PI } else { 0.0 };
        let (s, c) = sin_cos(ALPHA);
        let on = rim(k, side * v * c, v * s, (us.0 + turn, us.1 + turn), forward);
        crate::region::fixture_spline_of_arc(&on)
    };
    let at = |u, v: f64| on_cone(u, side * v);
    // The outward normal turns with the nappe: the reflection runs the
    // window's loop the other way seen from outside.
    if mirror {
        vec![
            arc(1, vs.0, false),
            run(2, at(us.0, vs.0), at(us.0, vs.1)),
            arc(3, vs.1, true),
            run(4, at(us.1, vs.1), at(us.1, vs.0)),
        ]
    } else {
        vec![
            arc(1, vs.0, true),
            run(2, at(us.1, vs.0), at(us.1, vs.1)),
            arc(3, vs.1, false),
            run(4, at(us.0, vs.1), at(us.0, vs.0)),
        ]
    }
}

/// The bands of the three ε rows.
fn bands() -> [Band; 3] {
    [1e-6, 1e-9, 1e-12].map(|eps| Band::new(eps, 10.0 * eps).unwrap())
}

/// **A cone face a spline edge bounds reads its region, on either nappe,
/// across the seam and past half a turn.** Windows of the cone whose
/// parallels are splines, their generators lines or splines: narrow,
/// across the azimuth `0` the chart's seam is at, and four radians wide;
/// each on the opening nappe and on the mirror one; one from `10⁻³` of
/// the apex. Read over a lattice of both nappes, each window at the next
/// of the three bands, the answer is the window's own inequality in
/// azimuth and slant, and the apex is outside.
#[test]
fn a_cone_window_between_splines_reads_its_region_on_either_nappe() {
    let vs_far = (1.0, 2.0);
    let mut turn = bands().into_iter().cycle();
    for (us, vs) in [
        ((0.3, 1.1), vs_far),
        ((-0.7, 0.9), vs_far),
        ((0.2, 4.2), vs_far),
        ((-0.7, 0.9), (1e-3, 2.0)),
    ] {
        for (mirror, generators) in [(false, false), (false, true), (true, false), (true, true)] {
            let region = cone(splined_window(us, vs, mirror, generators), vs.1);
            let side = if mirror { -1.0 } else { 1.0 };
            let band = turn.next().unwrap();
            let what = format!("{us:?} × {vs:?}, mirror {mirror}, splined {generators}, {band:?}");
            let mut right = 0;
            for (u, v) in cone_lattice().step_by(3).filter(|&(_, v)| v.abs() > 0.01) {
                let az = (u - us.0).rem_euclid(TAU);
                let Some(want) = both(
                    within(az, (0.0, us.1 - us.0), 0.01),
                    within(side * v, vs, 0.01),
                ) else {
                    continue;
                };
                assert_eq!(
                    region.contains(on_cone(u, v), band),
                    Ok(Some(want)),
                    "{what}: at ({u}, {v})"
                );
                right += usize::from(want);
            }
            assert!(right > 0, "{what}: a point of the window is read");
            assert_eq!(
                region.contains(Point3::origin(), band),
                Ok(Some(false)),
                "{what}: the apex"
            );
        }
    }
}

/// **A cone face closed over its apex by a tilted section on a spline
/// reads the section's side.** The plane `z = 1 + 0.3x` cuts the opening
/// nappe in an ellipse, carried on two rational quadratics that are its
/// arcs; the face below it holds the apex. The section's own side is
/// the truth, at every band, round the whole turn, down to a hundred
/// escalations from the apex, and nothing of the mirror nappe is in it.
#[test]
fn a_cone_closed_over_its_apex_by_a_splined_section_reads_its_side() {
    let (s, c) = sin_cos(ALPHA);
    // Where the generator at azimuth `u` meets the plane.
    let cut = |u: f64| 1.0 / (c - 0.3 * s * sin_cos(u).1);
    let region = cone(
        vec![
            splined_section(1, (2.5, TAU), cut),
            splined_section(2, (0.0, 2.5), cut),
        ],
        2.0,
    );
    for band in bands() {
        let near = 100.0 * band.escalate();
        for i in 0..24 {
            let u = f64::from(i) * TAU / 24.0 - PI + 0.07;
            for (v, want) in [
                (near, true),
                (0.5, true),
                (cut(u) - near, true),
                (cut(u) + near, false),
                (1.9, false),
                (-near, false),
                (-0.5, false),
            ] {
                assert_eq!(
                    region.contains(on_cone(u, v), band),
                    Ok(Some(want)),
                    "{band:?}: at ({u}, {v})"
                );
            }
        }
        assert_eq!(
            region.contains(Point3::origin(), band),
            Ok(Some(true)),
            "{band:?}: the apex"
        );
    }
}

/// The curve `u ↦ on_cone(u, cut(u))` over `us`, an arc of a plane's
/// section of the cone, run with the face below it to its left, on a
/// rational quadratic: the parallel's
/// ([`crate::region::fixture_spline_of_arc`]) carried onto the plane from
/// the apex, a projective map, so exactly the section.
fn splined_section(k: u64, us: (f64, f64), cut: impl Fn(f64) -> f64) -> Edge<f64> {
    let circle = crate::region::fixture_spline_of_arc(&cone_rim(k, 1.0, us, false));
    let geom::Curve3::Nurbs(ref net) = circle.carrier else {
        unreachable!("the fixture's carrier is a spline")
    };
    let s = sin_cos(ALPHA).0;
    // The perspectivity from the apex onto the plane divides a point by
    // `(z − 0.3x)` at slant 1, linear in the homogeneous point: read off
    // `cut` at the two azimuths that fix it.
    let (mean, slope) = {
        let (a, b) = (1.0 / cut(0.0), 1.0 / cut(PI));
        ((a + b) / 2.0, (a - b) / 2.0)
    };
    let (mut control, mut weights) = (Vec::new(), Vec::new());
    for (p, w) in net.control().iter().zip(net.weights()) {
        let scale = mean + slope * p.x / s;
        control.push(Point3::origin() + (*p - Point3::origin()) / scale);
        weights.push(w * scale);
    }
    // The fixture's knots: one double knot between each two segments.
    let segments = u32::try_from(control.len() / 2).unwrap();
    let inner = (1..segments).flat_map(|k| [f64::from(k) / f64::from(segments); 2]);
    let knots = [0.0; 3].into_iter().chain(inner).chain([1.0; 3]).collect();
    let knots = geom_core::spline::KnotVector::clamped(knots, 2).unwrap();
    let spline = geom::NurbsCurve3::new(knots, control, weights).unwrap();
    RegionEdge {
        carrier: geom::Curve3::Nurbs(std::sync::Arc::new(spline)),
        ..circle.clone()
    }
}

/// **A spline edge is placed on its nappe piece by piece.** Two splines
/// from the apex and a splined parallel bound a face of the opening nappe
/// alone: no edge of it runs on the mirror nappe, though two end at the
/// apex both nappes share, so every point there is outside, down to two
/// escalations from the apex; a mean of an edge's ends, or a height read
/// in band beside the apex, would not say so. A spline through the apex
/// runs on both nappes, whose middle lies on one of them.
#[test]
fn a_spline_ending_at_the_apex_keeps_its_nappe_and_one_through_it_does_not() {
    let (us, v) = ((0.2, 1.4), 2.0);
    let region = cone(
        vec![
            spline_segment(1, Point3::origin(), on_cone(us.1, v)),
            crate::region::fixture_spline_of_arc(&cone_rim(2, v, us, false)),
            spline_segment(3, on_cone(us.0, v), Point3::origin()),
        ],
        v,
    );
    let through = cone(
        vec![spline_segment(1, on_cone(0.8, -0.5), on_cone(0.8, 2.0))],
        v,
    );
    for band in bands() {
        for v in [2.0 * band.escalate(), 1e-3, 0.7, 1.9] {
            for u in [-2.0, 0.8, 0.8 + PI] {
                // The slant's height is `v·cos α`: past the escalation.
                assert_eq!(
                    region.contains(on_cone(u, -v), band),
                    Ok(Some(false)),
                    "{band:?}: ({u}, −{v}) on the mirror nappe"
                );
            }
        }
        assert_eq!(
            region.contains(on_cone(0.8, 1.0), band),
            Ok(Some(true)),
            "{band:?}: in the face"
        );
        for opening in [true, false] {
            assert_eq!(
                through.reaches_nappe(opening, band),
                Ok(true),
                "{band:?}: the opening nappe {opening}"
            );
        }
    }
}

/// **A splined ring read alone bounds the rest of the cone.** Tier 3
/// reads a face cut to one of its cycles
/// ([`crate::contain::CycleSides`]), which bounds no part of the surface
/// a face could be: a hole's cycle alone has every point of its nappe off
/// the hole on its side, past its height as well as short of it. An edge
/// short of the point still bounds it.
#[test]
fn a_splined_hole_read_alone_holds_the_points_past_it() {
    let mut hole = splined_window((0.3, 1.1), (1.0, 1.5), false, true);
    hole.reverse();
    for e in &mut hole {
        e.forward = !e.forward;
    }
    let region = cone(hole, 1.5);
    for band in bands() {
        for (u, v, want) in [
            (0.7, 1.2, false),
            (0.7, 0.5, true),
            (0.7, 1.9, true),
            (0.7, 40.0, true),
            (2.5, 1.2, true),
            (-2.0, 1.9, true),
        ] {
            assert_eq!(
                region.contains(on_cone(u, v), band),
                Ok(Some(want)),
                "{band:?}: ({u}, {v})"
            );
        }
    }
}

/// **A point near a cone's splined edge is read by its distance from
/// it**: within the band's zero on the boundary, in the band refused on
/// the spline's own rows, and past the escalation on its side.
#[test]
fn a_point_near_a_cones_splined_edge_is_read_by_its_distance_from_it() {
    let splined = [
        RuledRegionRead::SplineNappe,
        RuledRegionRead::SplineEnd,
        RuledRegionRead::SplineClear,
        RuledRegionRead::SplineOn,
        RuledRegionRead::SplineLeaf,
    ];
    let (us, vs) = ((-0.7, 0.9), (1.0, 2.0));
    for mirror in [false, true] {
        let region = cone(splined_window(us, vs, mirror, true), vs.1);
        let side = if mirror { -1.0 } else { 1.0 };
        for band in bands() {
            // Off the parallel `v = 1` along the generator, and off the
            // generator `u = 0.9` along the parallel at `v = 1.4`.
            let r = 1.4 * sin_cos(ALPHA).0;
            for i in 0..7 {
                let u = -0.6 + 0.2 * f64::from(i);
                for sign in [1.0, -1.0] {
                    let near = |off: f64| {
                        [
                            on_cone(u, side * (1.0 + sign * off)),
                            on_cone(0.9 - sign * off / r, side * 1.4),
                        ]
                    };
                    for p in near(0.5 * band.zero()) {
                        assert_eq!(region.contains(p, band), Ok(None), "{band:?}: on at {p:?}");
                    }
                    for p in near(4.0 * band.zero()) {
                        assert!(
                            matches!(
                                region.contains(p, band),
                                Err(RegionRefusal::Escalated(diag)) if splined
                                    .iter()
                                    .any(|r| r.erased() == diag.predicate)
                            ),
                            "{band:?}: in band at {p:?}: {:?}",
                            region.contains(p, band)
                        );
                    }
                    for p in near(3.0 * band.escalate()) {
                        assert_eq!(
                            region.contains(p, band),
                            Ok(Some(sign > 0.0)),
                            "{band:?}: past the band at {p:?}"
                        );
                    }
                }
            }
        }
    }
}

/// **An end read ON whose edge flattens toward it lands with a reach that
/// holds the crossing it stands for.** A quintic edge along the ruling,
/// flat `0.0125` m past its start, crosses the ruling's plane at height
/// `0.8`, its span starting `0.025` m past that, `0.95` of the band's zero
/// off the plane. Its run inward is half that long. The contract is
/// [`no_end_read_crossing_carries_a_reach_short_of_the_exact_crossing`]'s.
#[test]
fn an_end_on_a_flattening_edge_lands_with_a_reach_that_holds_its_crossing() {
    let truth = wall(0.0, 0.8);
    let (r0, t0, len) = (0.45, 0.5, 0.5);
    let net = geom_brep::curve_face::composite::test_support_end_window::power(
        5,
        (0.475, r0),
        (t0, 0.95 * b().zero()),
        |t, y| truth + Vec3::new(0.0, y, len * (t - r0)),
    );
    let spline = edge(
        7,
        geom::Curve3::Nurbs(std::sync::Arc::new(net)),
        (t0, 1.0),
        true,
    );
    let region = cylinder(vec![spline.clone()]);
    let leg = region
        .ruling(foot(&region, wall(0.0, 0.3)), true, true)
        .expect("the leg builds");
    let got = crate::region::landings(&region, &spline, &leg, b());
    let Ok([(at, _, true)]) = got.as_deref() else {
        panic!("one landing at the end: {got:?}")
    };
    let (y, reach) = at.into_parts();
    let apart = (y - truth).norm();
    assert!(
        reach.is_some_and(|reach| reach.in_space() >= apart),
        "the reach {reach:?} is short of the crossing, {apart:e} away"
    );
}

/// **A spline edge is called clear of a leg only past twice the band.** A
/// parallel on a spline `k` tops of the band over a round leg, past the end
/// of a ruling leg, and behind a ruling leg's start. Within the band the
/// crossing reading sets each path aside, and an edge between one band and
/// two is still that reading's.
///
/// Mutants: the clearance decided on the band itself (clear at `1.5`), or
/// by its sign (clear at `0.5`, and the graze lost).
#[test]
fn a_spline_edge_is_clear_of_a_leg_only_past_twice_the_band() {
    for band in bands() {
        let top = band.escalate();
        let at = |z: f64, k: f64, side: f64| {
            let rim = rim(1, z + side * k * top, 1.0, (-0.5, 0.5), true);
            crate::region::fixture_spline_of_arc(&rim)
        };
        let region = cylinder(vec![at(1.0, 0.0, 1.0)]);
        let start = foot(&region, wall(0.0, 0.0));
        let round = region.parallel(start, true).unwrap();
        let up = region.ruling(start, true, true).unwrap();
        let ended = Leg {
            end: Some(End {
                place: 0.7,
                row: RuledRegionRead::End.erased(),
                open: false,
            }),
            ..up
        };
        // The leg, the height the edge stands from, and which way off it.
        let legs = [
            ("over a parallel", round, 0.0, 1.0),
            ("under a parallel", round, 0.0, -1.0),
            ("behind a ruling's start", up, 0.0, -1.0),
            ("past a ruling's end", ended, 0.7, 1.0),
        ];
        for (what, leg, z, side) in legs {
            for (k, clear) in [
                (0.0, false),
                (0.05, false),
                (0.5, false),
                (0.95, false),
                (1.5, false),
                (1.95, false),
                (2.05, true),
                (4.0, true),
                (1e4, true),
            ] {
                let edge = at(z, k, side);
                let what = format!("{band:?}: {k} tops {what}");
                assert_eq!(
                    leg.clear_of(&edge, RuledRegionRead::Component, band),
                    clear,
                    "{what}"
                );
                if what.contains("parallel") && k < 1.0 {
                    let met = crate::region::landings(&region, &edge, &leg, band);
                    assert!(met.is_err(), "{what} the path is set aside: {met:?}");
                }
            }
        }
    }
}

/// **`region` answers `p` as `every`, the same region with no cover, does,
/// and on the same verdicts**, and its record beside the answer is a part of
/// `every`'s, but for what the path that answered itself read past: a path
/// that an edge off it set aside for `every` may answer first for `region`.
/// The side answered where `every` refuses.
fn cleared_as_crossed<T: geom_brep::ScalarLanes + geom::StoresFoot>(
    (region, every): (&RuledFaceRegion<T>, &RuledFaceRegion<T>),
    p: Point3<T>,
    here: &str,
) -> Option<bool> {
    let band = b();
    let read = |region: &RuledFaceRegion<T>| {
        let bracket = geom_core::k_stats::Bracket::open();
        (region.contains(p, band), bracket.finish())
    };
    let ((got, record), (plain, plainly)) = (read(region), read(every));
    let Ok(plain) = plain else {
        return got.ok().flatten();
    };
    assert_eq!(got.ok(), Some(plain), "{here}");
    assert_eq!(record.verdicts, plainly.verdicts, "{here}");
    let mut left = plainly.escalations.iter();
    let added: Vec<_> = record
        .escalations
        .iter()
        .filter(|e| !left.any(|plain| plain == *e))
        .collect();
    if !added.is_empty() {
        let start = QueryFoot::read(region.charted.surface(), p, band);
        let own = crate::region::schedule(region).find_map(|path| {
            let bracket = geom_core::k_stats::Bracket::open();
            let read = crate::region::read_path(region, start, path, band);
            let record = bracket.finish();
            read.is_ok().then_some(record.escalations)
        });
        let own = own.unwrap_or_default();
        assert!(
            added.iter().all(|e| own.contains(e)),
            "{here}: {added:?} is not the answering path's, {own:?}"
        );
    }
    None
}

/// **What a cover clears of a leg, the crossing reading meets nothing of,
/// and the door answers and records what it does with every edge crossed**:
/// a cylinder wall and a cone face, each with four holes bounded by splines, two of them
/// across the chart's seam and its antipode. Asked at a lattice, and at `k`
/// tops of the band from the height where a hole starts.
///
/// The legs of one point meet few of the holes, so most edges are cleared.
/// Crossing a cleared edge may still graze, where a knot of it lies on the
/// leg's plane off the leg: that sets a path aside for nothing on it, and
/// where it sets every path aside the door answers only with the covers.
///
/// Mutant: the edge's nearest place along a ruling read for its farthest
/// (an edge the leg's start stands among is cleared).
#[test]
fn an_edge_cleared_by_its_cover_is_one_the_leg_does_not_meet() {
    let band = b();
    let top = band.escalate();
    let hole = |k: u64, u: f64, z: f64| {
        let (us, zs) = ((u - 0.2, u + 0.2), (z, z + 0.3));
        let arc =
            |k, z, forward| crate::region::fixture_spline_of_arc(&rim(k, z, 1.0, us, forward));
        vec![
            arc(k, zs.0, false),
            spline_segment(k + 1, wall(us.0, zs.0), wall(us.0, zs.1)),
            arc(k + 2, zs.1, true),
            spline_segment(k + 3, wall(us.1, zs.1), wall(us.1, zs.0)),
        ]
    };
    let mut pierced = window(1, (-3.0, 3.0), (0.0, 4.0), false);
    for (k, u, z) in [
        (11, 0.0, 0.5),
        (21, 0.1, 1.5),
        (31, PI, 2.5),
        (41, 2.0, 0.5),
    ] {
        pierced.extend(hole(k, u, z));
    }
    let mut drilled = splined_window((-2.5, 2.5), (0.5, 4.0), false, false);
    let holes = [(0.0, 1.0), (0.1, 2.0), (2.0, 3.0), (-1.0, 1.0)];
    // Whether the chart's own rectangles hold a point of the drilled cone.
    let inside = |p: Point3<f64>| {
        let (u, v) = (p.y.atan2(p.x), p.z / sin_cos(ALPHA).1);
        let mut holes = holes.iter();
        u.abs() < 2.5
            && (0.5..4.0).contains(&v)
            && !holes.any(|(at, from)| (u - at).abs() < 0.2 && (*from..from + 0.5).contains(&v))
    };
    for (u, v) in holes {
        let mut hole = splined_window((u - 0.2, u + 0.2), (v, v + 0.5), false, true);
        hole.reverse();
        for e in &mut hole {
            e.forward = !e.forward;
        }
        drilled.extend(hole);
    }
    let near = [-3.0, -1.5, 0.0, 0.5, 3.0].map(|k| k * top);
    let across = [-2.9, 0.0, 0.1, 0.8, 1.9, PI];
    let ask = |rows: &[f64], at: fn(f64, f64) -> Point3<f64>, starts: [f64; 2]| {
        let on: Vec<f64> = rows
            .iter()
            .copied()
            .chain(starts.iter().flat_map(|s| near.map(|d| s + d)))
            .collect();
        across
            .iter()
            .flat_map(|&u| on.iter().map(move |&z| at(u, z)))
            .collect::<Vec<_>>()
    };
    for (what, region, points) in [
        (
            "wall",
            cylinder(pierced),
            ask(&[0.2, 0.6, 1.1, 1.6, 3.5], wall, [0.5, 1.8]),
        ),
        (
            "cone",
            cone(drilled, 4.0),
            ask(&[0.8, 1.2, 1.7, 2.2, 3.8], on_cone, [1.0, 2.5]),
        ),
    ] {
        let every = RuledFaceRegion {
            edges: region.edges.iter().map(crate::region::uncovered).collect(),
            ..region.clone()
        };
        let (mut cleared, mut crossed, mut grazed) = (0, 0, 0);
        for p in points {
            let here = format!("{what} at {p:?}");
            // Crossing every edge refuses where those grazes set aside
            // every path, and the cleared reading may answer there: with the
            // side the chart has.
            if let Some(side) = cleared_as_crossed((&region, &every), p, &here) {
                assert_eq!(side, inside(p), "{here}, which crossing every edge refuses");
            }
            let start = foot(&region, p);
            let legs = [true, false].into_iter().flat_map(|forward| {
                [
                    region.parallel(start, forward),
                    region.ruling(start, true, forward),
                ]
            });
            for leg in legs.flatten() {
                for (edge, plain) in region.edges.iter().zip(&every.edges) {
                    if !leg.clear_of(edge, RuledRegionRead::Component, band) {
                        crossed += 1;
                        continue;
                    }
                    cleared += 1;
                    let met = crate::region::landings(&every, plain, &leg, band);
                    let on = met.map(|met| {
                        met.into_iter()
                            .filter(|(at, ..)| {
                                let (y, reach) = at.into_parts();
                                !matches!(
                                    leg.values().place(y, reach, RuledRegionRead::At, band),
                                    Ok(None)
                                )
                            })
                            .count()
                    });
                    match on {
                        // A knot on the leg's plane grazes, wherever along
                        // the leg it stands.
                        Err(crate::ray_walk::RayFault::Graze) => grazed += 1,
                        on => assert_eq!(on.ok(), Some(0), "{here}: {:?}", edge.edge),
                    }
                }
            }
        }
        assert!(
            cleared > 4 * crossed && cleared > 10 * grazed,
            "{what}: {cleared} cleared, {crossed} crossed, {grazed} grazed"
        );
    }
}

/// **A point joined to one already placed reads its own side**
/// ([`crate::region::Path::Joined`]): a wall's splined hole read alone, one
/// on a cone's nappe, and that nappe's points placed beside a point of the
/// other nappe, where the face of the hole alone has none. Each point is
/// asked beside each other, and answers as it does alone.
///
/// Mutants: the legs' clearance not asked (a point in the hole takes a side
/// from past it), and the point not asked for on the parallel (a point of
/// the opening nappe takes the mirror's side).
#[test]
fn a_point_joined_to_a_placed_one_reads_its_own_side() {
    let mut hole = splined_window((0.3, 1.1), (1.0, 1.5), false, true);
    hole.reverse();
    for e in &mut hole {
        e.forward = !e.forward;
    }
    let (us, zs) = ((0.3, 1.1), (1.0, 1.5));
    let arc = |k, z, forward| crate::region::fixture_spline_of_arc(&rim(k, z, 1.0, us, forward));
    let pierced = vec![
        arc(1, zs.0, false),
        spline_segment(2, wall(us.0, zs.0), wall(us.0, zs.1)),
        arc(3, zs.1, true),
        spline_segment(4, wall(us.1, zs.1), wall(us.1, zs.0)),
    ];
    let around = [-2.0, 0.31, 0.7, 1.09];
    let points = |heights: &[f64], at: fn(f64, f64) -> Point3<f64>| {
        let row = |&z: &f64| around.map(|u| at(u, z));
        heights.iter().flat_map(row).collect::<Vec<_>>()
    };
    let past = [0.4, 1.01, 1.49, 1.9];
    let mirrored = [past.as_slice(), &[-1.95]].concat();
    for band in bands() {
        for (what, region, points) in [
            ("wall", cylinder(pierced.clone()), points(&past, wall)),
            ("cone", cone(hole.clone(), 1.5), points(&mirrored, on_cone)),
        ] {
            let joined = crate::region::joined_as_alone(
                &format!("{band:?}, {what}"),
                (&region, &points),
                |p, placed| region.contains_beside(p, placed, band),
                band,
            );
            assert!(
                joined > points.len(),
                "{band:?}, {what}: {joined} joined of {} points",
                points.len()
            );
        }
    }
}

/// **A point already placed leaves nothing of its own on the next one's
/// record**: a cone's splined hole, the placed point by the chart's cut or by
/// the apex, where its azimuth is in band, which a joined path does not use
/// ([`crate::region::level`]).
#[test]
fn a_placed_vertex_leaves_nothing_on_the_next_ones_record() {
    let mut edges = splined_window((2.0, 2.3), (1.0, 1.5), false, true);
    edges.reverse();
    for e in &mut edges {
        e.forward = !e.forward;
    }
    let region = cone(edges, 3.0);
    let boxed = lifted(&region, 3.0);
    fn read<T: geom_brep::ScalarLanes + geom::StoresFoot>(
        region: &RuledFaceRegion<T>,
        at: impl Fn(f64, f64) -> Point3<T>,
        (u, v): (f64, f64),
    ) -> [(Result<Option<bool>, RegionRefusal>, usize); 2] {
        assert!(
            matches!(region.contains(at(u, v), b()), Ok(Some(true))),
            "the first vertex is placed"
        );
        [
            vec![],
            vec![crate::region::Placed {
                at: at(u, v),
                side: crate::stands::Strict::In,
            }],
        ]
        .map(|placed| {
            let bracket = geom_core::k_stats::Bracket::open();
            let got = region.contains_beside(at(0.7, 1.6), &placed, b());
            (got, bracket.finish().escalations.len())
        })
    }
    use geom_core::Real as _;
    let i = geom_core::Interval::from_f64;
    let mut red = Vec::new();
    for (what, first) in [
        ("by the cut", (-1.0 + 4e-9 / (1.8 * ALPHA.sin()), 1.8)),
        ("by the apex", (0.7 + 0.5, 1.2e-8 / ALPHA.sin())),
    ] {
        for (scalar, [alone, beside]) in [
            ("f64", read(&region, on_cone, first)),
            (
                "Interval",
                read(
                    &boxed,
                    |u, v| boxed.charted.surface().eval(i(u), i(v)),
                    first,
                ),
            ),
        ] {
            if alone.0 != beside.0 || beside.1 > alone.1 {
                red.push((what, scalar));
            }
        }
    }
    assert!(
        red.is_empty(),
        "the placed vertex's azimuth is on the next one's record: {red:?}"
    );
}

/// `region` at `Interval`, every number of it a point, and a cone's reach
/// `scale`.
fn lifted(region: &RuledFaceRegion<f64>, scale: f64) -> RuledFaceRegion<geom_core::Interval> {
    use geom_core::Real as _;
    let (charted, edges) = crate::stand_rows::enclosed(&region.charted, &region.edges);
    let surface = Ruled::of(charted.surface()).unwrap();
    let reach = match surface {
        Ruled::Cylinder { radius, .. } => RuledReach::Radius(radius),
        Ruled::Cone { apex, .. } => RuledReach::Apex(geom_brep::ExtentBall::fixture(
            apex,
            geom_core::Interval::from_f64(scale),
        )),
    };
    RuledFaceRegion {
        charted,
        surface,
        sense: region.sense,
        reach,
        edges,
        stretched: None,
    }
}

/// **A box answers beside the covers what it answers with every edge
/// crossed, on the same verdicts** ([`cleared_as_crossed`]): a cone's splined
/// hole asked at a point and at boxes about it, in it and beside it.
#[test]
fn a_box_reads_beside_covers_what_it_does_with_every_edge_crossed() {
    let mut hole = splined_window((0.3, 1.1), (1.0, 1.5), false, true);
    hole.reverse();
    for e in &mut hole {
        e.forward = !e.forward;
    }
    let region = lifted(&cone(hole, 1.5), 1.5);
    let every = RuledFaceRegion {
        edges: region.edges.iter().map(crate::region::uncovered).collect(),
        ..region.clone()
    };
    let mut answered = 0;
    for (u, v, inside) in [(0.7, 1.2, false), (-2.0, 1.2, true), (0.7, 1.8, true)] {
        for half in [0.0, 1e-6, 1e-3] {
            let around = |x: f64| geom_core::Interval::from_bounds(x - half, x + half);
            let p = region.charted.surface().eval(around(u), around(v));
            let here = format!("{half} about ({u}, {v})");
            let gained = cleared_as_crossed((&region, &every), p, &here);
            assert!(gained.is_none_or(|side| side == inside), "{here}");
            if let Ok(got) = region.contains(p, b()) {
                assert_eq!(got, Some(inside), "{here}");
                answered += usize::from(half > 0.0);
            }
        }
    }
    assert!(answered > 0, "no box is answered");
}

/// **A face's region keeps the side it answered of each point, and no other**
/// ([`crate::contain::CycleSides`]): a splined hole's points asked in turn,
/// in the face and in the hole, each answered as it is alone, and some of
/// them by a path joined to one kept.
///
/// Mutant: the side kept turned over.
#[test]
fn a_faces_region_keeps_the_side_of_each_point_it_placed() {
    use crate::contain::{CurvedPlacement, CycleSides, FaceContainment};
    let mut hole = splined_window((0.3, 1.1), (1.0, 1.5), false, true);
    hole.reverse();
    for e in &mut hole {
        e.forward = !e.forward;
    }
    let region = cone(hole, 1.5);
    let mut sides = CycleSides::fixture(region.clone());
    let mut joined = 0;
    for (u, v, inside) in [
        (-2.0, 1.2, true),
        (-1.0, 1.8, true),
        (0.7, 1.2, false),
        (0.8, 1.3, false),
        (2.0, 0.6, true),
        (0.6, 1.4, false),
        (-2.5, 1.1, true),
    ] {
        let p = on_cone(u, v);
        joined += crate::region::joined(sides.placed())
            .filter(|&path| crate::region::read_path(&region, foot(&region, p), path, b()).is_ok())
            .count();
        let want = if inside {
            FaceContainment::In
        } else {
            FaceContainment::Out
        };
        let got = sides.side(p, b());
        assert!(
            matches!(got, Ok(CurvedPlacement::Trim(Some(side))) if side == want),
            "({u}, {v}): {got:?}"
        );
    }
    assert!(joined > 0, "no point is joined to one kept");
}

/// The patch over `(u0, u1)` of the elliptic cylinder of semi-axes `a` and
/// `b`, between two leaned rims: the wall and its region.
fn oval_patch(
    (a, b): (f64, f64),
    (u0, u1): (f64, f64),
    band: Band,
) -> (geom::Surface<f64>, RuledFaceRegion<f64>) {
    let wall = geom::Surface::EllipticCylinder {
        frame: geom::Frame::new(Point3::origin(), z_axis(), x_axis()),
        section: geom::SectionAxes::fixture(a, b, geom_core::Tol::witness()),
    };
    // The rim `v = h + lean·cos u`, whose semi-diameters are its
    // semi-axes.
    let rim = |k, h: f64, lean: f64, forward| {
        let long = Vec3::new(a, 0.0, lean);
        let (x, y) = (long.normalize(), Vec3::new(0.0, 1.0, 0.0));
        let ellipse = geom::Ellipse::new(
            geom::Frame::new(Point3::new(0.0, 0.0, h), x.cross(y), x),
            geom_core::Size::fixture(long.norm()),
            geom_core::Size::fixture(b),
        );
        edge(k, geom::Curve3::Ellipse(ellipse), (u0, u1), forward)
    };
    let end = |u: f64, v: f64| wall.eval(u, v);
    let low = |u: f64| 0.5 * u.cos();
    let mut edges = admitted(vec![
        rim(1, 0.0, 0.5, true),
        segment(2, end(u1, low(u1)), end(u1, 3.0 + low(u1))),
        rim(3, 3.0, 0.5, false),
        segment(4, end(u0, 3.0 + low(u0)), end(u0, low(u0))),
    ]);
    let round = geom_brep::RoundWall::of(&wall).unwrap();
    let (charted, surface) = on(&round.cylinder());
    let stretched = Stretched::of(round, &mut edges, band).expect("each edge has an image");
    let region = RuledFaceRegion {
        reach: reach_of(&surface, a.max(b)),
        stretched: Some(stretched),
        charted,
        surface,
        sense: geom_brep::FaceSense::ALONG,
        edges,
    };
    (wall, region)
}

/// **A point within the band of an elliptic wall's edge is on that edge,
/// read on the wall**, and one past the band is on its side of it: beside
/// each ruling and each leaned rim of a quarter patch, whichever semi-axis
/// is ten times the other. On the round image a step across the end of the
/// longer axis is ten times its length.
///
/// Mutants: the boundary read at the image point, or on the image edge.
#[test]
fn an_elliptic_walls_edge_is_read_on_the_wall() {
    let band = b;
    for (a, b) in [(2.0, 0.2), (0.2, 2.0)] {
        let (wall, region) = oval_patch((a, b), (0.0, 0.5 * PI), band());
        let end = |u: f64, v: f64| wall.eval(u, v);
        // Beside the two rulings, by a length along the section, and beside
        // the upper rim where it runs steepest, by one along the section too.
        let steep = 0.45 * PI;
        for (u0, v, into) in [
            (0.0, 1.5, 1.0),
            (0.5 * PI, 1.5, -1.0),
            (steep, 3.0 + 0.5 * steep.cos(), -1.0),
        ] {
            let rate = wall.deriv_u(u0, v).norm();
            let at = |d: f64| end(u0 + into * d / rate, v);
            for d in [0.0, 0.5e-9, -0.5e-9] {
                let got = region.contains(at(d), band());
                assert!(
                    matches!(got, Ok(None)),
                    "({a}, {b}) at {u0}, {d:e}: {got:?}"
                );
            }
            for d in [1e-3, -1e-3] {
                let got = region.contains(at(d), band());
                assert!(
                    matches!(got, Ok(Some(side)) if side == (d > 0.0)),
                    "({a}, {b}) at {u0}, {d:e}: {got:?}"
                );
            }
        }
    }
}

/// **A point beside one already placed on an elliptic wall is joined to it**:
/// the points placed are the wall's, and the path between two runs on the
/// round image. A point in a patch and the grid round it are asked beside each
/// other, whichever semi-axis is ten times the other; the ones above it have a
/// parallel clear of its edges, which a path runs. It answers its own
/// side; and beside a point placed on the wrong side it answers that side
/// where the path is taken, which is how this row sees that one is.
///
/// Mutant: a placed point read as one of the image, which is off the image's
/// leg, so no path is taken.
#[test]
fn a_point_is_joined_to_a_placed_one_on_an_oval() {
    use crate::region::Placed;
    use crate::stands::Strict;
    let band = b();
    for (a, b) in [(2.0, 0.2), (0.2, 2.0)] {
        let (wall, region) = oval_patch((a, b), (0.3, 1.2), band);
        let points = [0.1, 0.7, 1.35].map(|u| [1.5, 4.5].map(|v| wall.eval(u, v)));
        let sides = points.as_flattened().iter().map(|&at| {
            let got = region.contains(at, band);
            assert!(matches!(got, Ok(Some(_))), "({a}, {b}) {at:?}: {got:?}");
            (at, got == Ok(Some(true)))
        });
        let sides: Vec<_> = sides.collect();
        assert_eq!(sides.iter().filter(|(_, inside)| *inside).count(), 1);
        let mut joined = 0;
        for (i, &(p, inside)) in sides.iter().enumerate() {
            let beside = |at, told| {
                let side = Strict::of_inside(told);
                region.contains_beside(p, &[Placed { at, side }], band)
            };
            for &(at, placed) in sides[..i].iter().chain(&sides[i + 1..]) {
                let got = beside(at, placed);
                assert_eq!(got, Ok(Some(inside)), "({a}, {b}) {p:?} beside {at:?}");
                joined += usize::from(beside(at, !placed) != got);
            }
        }
        assert!(joined > 0, "({a}, {b}): {joined} joined");
    }
}
