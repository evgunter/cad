//! **A rigid turn keeps a section-ellipse sliver's volume.** The unit
//! cylinder cut by a plane `ψ` off the wall's tangent plane at azimuth
//! `φ` leaves, on the plane's far side, a sliver about `tan ψ` deep at
//! the top, bounded by an arc of an ellipse of semi-major axis
//! `1/sin ψ` whose centre stands that far from the face. A rigid motion
//! preserves volume, so every turn of the sliver validates and measures
//! what the sliver does.
//!
//! The arc's vector area is where that distance enters: summed about
//! the ellipse's centre, its chord's rounding at the centre's magnitude
//! reaches the face's flux times the same distance, and a turn that
//! moves the rounding off the centre's direction read these poses
//! inside out (`NegativeVolume`) or a wrong-signed volume with no pad.
//! The poses are the probe's
//! (`crates/sweep/examples/turned_sliver_probe.rs`) that did, at 1e-9
//! (`ψ` = 1e-5 and 3e-6) and at 1e-12 (`ψ` = 1e-3), and one at
//! `ψ` = 1e-4 whose enclosure missed at 1e-9 without flipping a sign.
//!
//! The certificate is held to its own pad: the turned sliver's
//! `volume ± volume_pad` must hold the true volume. Only the
//! comparison with the unturned sliver adds the ε-scale slack, since the
//! turn may move each stored point by its own rounding.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use test_utils::vacuity::Exposure;
use topo::splitting::split;

use crate::common::oracles::volume_slack;

/// The sliver's volume `∫₀¹ S(z·tan ψ) dz` by `ψ`, with `S(h) =
/// acos(1 − h) − (1 − h)·√(2h − h²)` the unit disc's segment of depth
/// `h`: integrated at 40 digits (mpmath) for the `f64` values of `ψ`.
const SLIVER_VOLUME: [(f64, f64); 4] = [
    (1e-3, 2.384_884_799_981_565_3e-5),
    (1e-4, 7.542_391_557_603_427e-7),
    (1e-5, 2.385_136_620_610_998e-8),
    (3e-6, 3.919_182_328_732_877e-9),
];

fn sliver_volume(psi: f64) -> f64 {
    SLIVER_VOLUME
        .iter()
        .find(|(p, _)| p.to_bits() == psi.to_bits())
        .map(|&(_, v)| v)
        .unwrap_or_else(|| panic!("no oracle for ψ = {psi:e}"))
}

/// `(ψ, φ, L, axis, angle)`: the cutting plane through
/// `(cos φ, sin φ, 0) + L·t`, `t` the rim's tangent there, and the turn
/// about `axis` through `(0.3, −0.2, 0.5)`.
const POSES: [(f64, f64, f64, [f64; 3], f64); 8] = [
    (1e-5, 0.0, 0.0, [1.0, 0.0, 0.0], 0.7),
    (1e-5, 0.4, 0.3, [1.0, 2.0, 3.0], 3.0),
    (1e-5, 2.2, 0.1, [1.0, 0.0, 0.0], 1.3),
    (3e-6, 0.4, 0.3, [1.0, 2.0, 3.0], -1.1),
    (3e-6, 2.2, 0.1, [1.0, 0.0, 0.0], -1.1),
    (1e-4, 0.0, 0.0, [1.0, 0.0, 0.0], 0.7),
    (1e-3, 0.0, 0.0, [-0.3, 0.7, 0.2], 2.2),
    (1e-3, 0.4, 0.3, [1.0, 0.0, 0.0], 2.2),
];

#[test]
fn a_turned_sliver_validates_and_measures_its_own_volume() {
    let tol = Tol::witness();
    let circle = vec![(Point2::new(1.0, 0.0), 1.0), (Point2::new(-1.0, 0.0), 1.0)];
    let cylinder = topo::finish(
        topo::Built::of(sweep::test_support::prism(circle, 1.0, tol)),
        tol,
    )
    .unwrap();
    let mut seen = Exposure::new("turned slivers");
    for (psi, phi, l, axis, angle) in POSES {
        let pose = format!("ψ {psi:e}, φ {phi}, L {l}, about {axis:?} by {angle}");
        let (c, s) = (phi.cos(), phi.sin());
        let normal = Vec3::new(c * psi.cos(), s * psi.cos(), psi.sin());
        let at = Point3::new(c, s, 0.0) + Vec3::new(-s, c, 0.0) * l;
        let plane = topo::test_support::split_plane(at, normal, tol);
        // A refused split or an invalid side is not a wrong answer, and
        // the floor below counts the poses that reach the turn.
        let Ok(parts) = split(&cylinder, &plane, tol) else {
            seen.note("split refused");
            continue;
        };
        let Some(sliver) = parts.above.body() else {
            seen.note("no sliver side");
            continue;
        };
        // The split's side is finished: its gate kept the verdict.
        let sliver = sliver.clone();
        seen.note("turned");
        let [x, y, z] = axis;
        let axis = Vec3::new(x, y, z);
        let turn =
            Affine3::rotation_about_axis(Point3::new(0.3, -0.2, 0.5), axis / axis.norm(), angle);
        let turned = topo::test_support::finished(
            "turned",
            topo::transform_rigid(&sliver, &geom_core::test_support::rigid(&turn, tol)).unwrap(),
            tol,
        );
        assert_eq!(
            topo::validate_geometric(&turned, tol),
            Ok(()),
            "{pose}: the turned sliver validates"
        );
        let truth = sliver_volume(psi);
        let before =
            topo::mass_properties(&sliver, tol, topo::test_support::pinned_resolution(tol))
                .unwrap();
        let after = topo::mass_properties(&turned, tol, topo::test_support::pinned_resolution(tol))
            .unwrap();
        assert!(
            (after.enclosure.volume - truth).abs() <= after.enclosure.volume_pad,
            "{pose}: the turned sliver's enclosure {:e} ± {:e} misses its volume {truth:e}",
            after.enclosure.volume,
            after.enclosure.volume_pad
        );
        let (slack_before, slack_after) = (
            volume_slack(&before.enclosure, truth),
            volume_slack(&after.enclosure, truth),
        );
        assert!(
            (after.enclosure.volume - before.enclosure.volume).abs() <= slack_after + slack_before,
            "{pose}: the turn moved the volume from {:e} to {:e}, past both pads ({:e}, {:e})",
            before.enclosure.volume,
            after.enclosure.volume,
            slack_before,
            slack_after
        );
    }
    seen.report();
    // Every pose's sliver is a body of creases at 1e-9: a refused split
    // there is a real crease read too short.
    let (floor, why) = if format!("{:e}", tol.eps()) == "1e-9" {
        (
            POSES.len(),
            "every pose's sliver stands clear of 1e-9's band",
        )
    } else {
        (
            1,
            "every ε builds a sliver to turn: ψ = 1e-3 is far outside each band",
        )
    };
    seen.require("turned", floor, why);
}

/// **Each face beside the section ellipse runs from it as far as the
/// sliver is wide**: the sliver's two faces there stand between the
/// ellipse's flanks, `√(2ψ)` apart to either side at the rim, and the
/// rim's middle is about that far from the ellipse, a thousand times its
/// depth. At every pose, before and after the turn, at `f64` and at
/// `Interval`, against the distance searched on the unit cylinder's own
/// parameter.
#[test]
fn the_faces_beside_a_slivers_ellipse_run_its_width() {
    use geom_core::{Bounds, Interval, Real, lift::Stated};
    let tol = Tol::witness();
    let circle = vec![(Point2::new(1.0, 0.0), 1.0), (Point2::new(-1.0, 0.0), 1.0)];
    let cylinder = topo::finish(
        topo::Built::of(sweep::test_support::prism(circle, 1.0, tol)),
        tol,
    )
    .unwrap();
    // The distance of `(x, 0, 1)` from `(cos t, sin t, (1 − cos t)/tan ψ)`,
    // scanned over the arc twice past the station and then, twice, over
    // the steps either side of the least sample.
    let searched = |psi: f64, x: f64| {
        let at = |t: f64| {
            let drop = 2.0 * (t / 2.0).sin().powi(2);
            let along = 1.0 - drop / psi.tan();
            ((1.0 - drop - x).powi(2) + t.sin().powi(2) + along.powi(2)).sqrt()
        };
        let mut middle = (2.0 * psi.tan()).sqrt();
        let mut half = middle;
        for _ in 0..3 {
            let sample = |k: i32| middle + half * f64::from(k) / 500.0;
            middle = (-500..=500)
                .map(sample)
                .min_by(|a, b| at(*a).total_cmp(&at(*b)))
                .unwrap();
            half /= 500.0;
        }
        at(middle)
    };
    let mut seen = Exposure::new("runs beside a section ellipse");
    for (psi, phi, l, axis, angle) in POSES {
        let (c, s) = (phi.cos(), phi.sin());
        let normal = Vec3::new(c * psi.cos(), s * psi.cos(), psi.sin());
        let at = Point3::new(c, s, 0.0) + Vec3::new(-s, c, 0.0) * l;
        let plane = topo::test_support::split_plane(at, normal, tol);
        let Ok(parts) = split(&cylinder, &plane, tol) else {
            seen.note("split refused");
            continue;
        };
        let Some(sliver) = parts.above.body() else {
            seen.note("no sliver side");
            continue;
        };
        let [x, y, z] = axis;
        let axis = Vec3::new(x, y, z);
        let turn =
            Affine3::rotation_about_axis(Point3::new(0.3, -0.2, 0.5), axis / axis.norm(), angle);
        let turned =
            topo::transform_rigid(sliver, &geom_core::test_support::rigid(&turn, tol)).unwrap();
        // The wall's middle is on the cylinder, the cut's on its chord.
        let (wall, cut) = (searched(psi, 1.0), searched(psi, 1.0 - psi.tan()));
        let (least, most) = (wall.min(cut), wall.max(cut));
        let still: &topo::Body<f64> = sliver;
        for (which, body) in [("still", still), ("turned", &turned)] {
            let wedges = topo::WedgeReach::for_runs(body);
            for (edge, record) in body.edges() {
                let curve = body.get_curve_geom(record.curve).unwrap();
                let curve = curve.certified().unwrap();
                if curve.carrier().kind() != geom::CurveKind::Ellipse {
                    continue;
                }
                let lifted = curve.carrier().fixture_at(Stated(Interval::from_f64));
                let whole = (Interval::zero(), Interval::tau());
                for face in topo::edge_faces(body, edge) {
                    let run = wedges
                        .run_from_edge(face, curve.carrier(), curve.params())
                        .length();
                    let what = format!("ψ {psi:e}, φ {phi}, L {l}, {which}: {run:e}");
                    assert!(
                        run >= least * (1.0 - 1e-5) && run <= most * (1.0 + 1e-5),
                        "{what} against {least:e} to {most:e}"
                    );
                    let points: Vec<_> = wedges
                        .stations_of(face)
                        .into_iter()
                        .map(|p| {
                            let at = Interval::from_f64;
                            Point3::new(at(p.x), at(p.y), at(p.z))
                        })
                        .collect();
                    let boxed = geom_brep::BoundaryStations::of_boundary([], points)
                        .run_from_edge(&lifted, whole)
                        .length();
                    assert!(
                        boxed.lo() >= least * (1.0 - 1e-5) && boxed.hi() <= most * (1.0 + 1e-5),
                        "{what}, at Interval {boxed:?} against {least:e} to {most:e}"
                    );
                    seen.note("read");
                }
            }
        }
    }
    seen.report();
    seen.require("read", 8, "ψ = 1e-3 builds a sliver at every ε");
}
