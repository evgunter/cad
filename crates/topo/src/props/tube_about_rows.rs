//! **A torus face is read about a point of its shell with its record as
//! stored** ([`geom_brep::props::curved_face_about`]), at the walk's
//! scalar and at the interval scalar. Carrying the record to the point
//! rounds each of its circles' centres at the torus' own distance, 700 m
//! here, and a ribbon a micrometre high between two rims then has a height
//! of its own to seven digits. Another such ribbon, read as stored, is
//! held to 60 digits by `geom-brep`'s row
//! (`a_torus_face_reads_no_datum_at_a_lever`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::*;
use geom::Curve3;
use geom_brep::props::{curved_face_loops, state_vertex_points};
use geom_core::test_support::RawEnds as _;
use geom_core::{Tol, Vec3};

/// A metre by a micrometre of a torus of radii 700 m and 50 m, on a
/// tilted axis, its centre off the coordinate grid of the face's points.
fn ribbon() -> (Surface<f64>, Vec<Vec<LoopEdge<f64>>>) {
    let (major, minor) = (700.0, 50.0);
    let a = Vec3::new(0.36, 0.48, 0.8);
    let x = Vec3::new(0.8, -0.6, 0.0);
    let radial = |u: f64| x * u.cos() + a.cross(x) * u.sin();
    let c = Point3::new(600.0, 0.0, 0.0)
        - radial(0.4) * (major + minor * f64::cos(0.7))
        - a * (minor * f64::sin(0.7));
    let (u, v) = ((0.4 - 7e-4, 0.4 + 7e-4), (0.7, 0.7 + 2e-8));
    patch((c, a, x), (major, minor), u, v)
}

/// The torus of this centre, axis and seam, and these radii, between two
/// rims and two meridians.
fn patch(
    (c, a, x): (Point3<f64>, Vec3<f64>, Vec3<f64>),
    (major, minor): (f64, f64),
    u: (f64, f64),
    v: (f64, f64),
) -> (Surface<f64>, Vec<Vec<LoopEdge<f64>>>) {
    let radial = |u: f64| x * u.cos() + a.cross(x) * u.sin();
    let edge = |carrier, (from, to): (f64, f64), i: u32| {
        let (t0, t1) = (from.min(to), from.max(to));
        LoopEdge::hand_built(carrier, t0, t1, from < to, i, (i + 1) % 4)
    };
    let rim = |v: f64, u: (f64, f64), i| {
        let radius = geom_core::Size::fixture(major + minor * v.cos());
        edge(
            Curve3::circle(c + a * (minor * v.sin()), a, radius, x),
            u,
            i,
        )
    };
    let meridian = |u: f64, v: (f64, f64), i| {
        let e = radial(u);
        let minor = geom_core::Size::fixture(minor);
        edge(Curve3::circle(c + e * major, e.cross(a), minor, e), v, i)
    };
    let edges = vec![
        rim(v.0, u, 0),
        meridian(u.1, v, 1),
        rim(v.1, (u.1, u.0), 2),
        meridian(u.0, (v.1, v.0), 3),
    ];
    let points = edges.iter().map(LoopEdge::traversal_start).collect();
    let surface = Surface::Torus {
        frame: geom::Frame::new(c, a, x),
        ring: geom::RingTorus::fixture(major, minor, Tol::witness()),
    };
    (
        surface,
        vec![state_vertex_points(edges, points).expect("a point per tag")],
    )
}

fn band() -> Band {
    Band::linear_at(Tol::witness(), 1e-9).expect("the default ε's linear band")
}

/// The face's area and its height, read about its own vertex: at `f64` the
/// stored record's, and at the interval scalar no wider than its digits. The
/// face ends at the feet of its stored edges, whose two metre-long rims hold
/// their places to about `1e-13` m at these distances: a ten-millionth of its
/// micrometre.
#[test]
fn a_ribbon_far_from_its_torus_centre_is_read_about_its_vertex_as_stored() {
    let (surface, loops) = ribbon();
    let sense = geom_brep::FaceSense::ALONG;
    let slices: Vec<&[LoopEdge<f64>]> = loops.iter().map(Vec::as_slice).collect();
    let stored = curved_face_loops(&surface, &slices, sense, band()).unwrap();
    let about = loops[0][0].traversal_start();
    let off = |area: f64| (area / stored.area - 1.0).abs();

    let read = closed_form_about(&surface, &loops, &[], sense, band(), about).unwrap();
    assert!(off(read.area) <= 1e-15, "{:e}", off(read.area));

    let (moved, moved_loops) = quad_lane::moved_by(&surface, &loops, about).unwrap();
    let carried = closed_form_of(&moved, &moved_loops, &[], sense, band()).unwrap();
    assert!(
        off(carried.area) > 1e-9,
        "the ribbon must be one a carried record misses: {:e}",
        off(carried.area)
    );

    let point = |x: f64| Interval::from_f64(x);
    let centre = Point3::new(point(about.x), point(about.y), point(about.z));
    let (read, recentred) =
        quad_lane::closed_form(&surface, &loops, &[], sense, band(), centre, None).unwrap();
    let (lo, hi) = (read.area.lo(), read.area.hi());
    assert!(recentred, "the lane reads the ribbon at its own size");
    assert!(lo <= stored.area && stored.area <= hi);
    assert!(
        (hi - lo) <= 1e-6 * stored.area,
        "{:e}",
        (hi - lo) / stored.area
    );
}

/// **A torus face's claim is an enclosure at a scalar that rounds**: it has
/// width, and holds the area. The face is the quarter turn of the quarter tube
/// at a ring's outer top, over the parameters its edges store. Red where the
/// walk's own area, one number, is taken for the claim.
#[test]
fn a_torus_faces_claim_has_width_and_holds_its_area() {
    let (turn, quarter) = (
        core::f64::consts::FRAC_PI_2,
        (0.0, core::f64::consts::FRAC_PI_2),
    );
    let axes = (Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    let (surface, loops) = patch(axes, (2.0, 1.0), quarter, quarter);
    let loops: Vec<FlatLoop<f64>> = loops
        .into_iter()
        .map(|edges| (edges, vec![HalfEdgeKey::default(); 4]))
        .collect();
    let sense = geom_brep::FaceSense::ALONG;
    let claim = quad_lane::closed_claim(&surface, &loops, &[], sense, band());
    let Some(geom_brep::props::quad::RegionClaimQ::Measured { area, .. }) = claim else {
        panic!("a face of arcs is read by its closed form");
    };
    let (lo, hi) = (area.lo(), area.hi());
    // `r·Δu·(R·Δv + r·(sin v₁ − sin v₀))`.
    let known = turn * (2.0 * turn + 1.0);
    assert!(lo < hi && hi - lo <= 1e-12, "[{lo:e}, {hi:e}]");
    assert!(lo <= known && known <= hi, "{known:e} in [{lo:e}, {hi:e}]");
}
