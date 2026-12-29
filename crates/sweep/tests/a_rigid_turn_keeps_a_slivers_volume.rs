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

use geom_core::test_support::RawEnds as _;
use geom_core::{Affine3, Decide, Interval, Point2, Point3, Real, Tol, Vec3, lift::Stated};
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

/// The `ψ` of the pose whose turn reads its wall's pcurve in band at the
/// least ε (`2.87e-12` off its edge), and the margin range that refusal is
/// pinned in: undecided, so neither a valid body nor a wrong one.
const TURNED_IN_BAND: (f64, (f64, f64)) = (1e-4, (2.7e-12, 3.0e-12));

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
        let turned =
            topo::transform_rigid(&sliver, &geom_core::test_support::rigid(&turn, tol)).unwrap();
        let turned = match topo::finish(topo::Built::of(turned), tol) {
            Ok(turned) => turned,
            Err(refused) => {
                let undecided = matches!(
                    refused.as_slice(),
                    [topo::ValidationError::Pcurve { finding }]
                        if crate::common::frame_cost::pcurve_escalates(
                            finding,
                            geom_brep::EnvelopeRead::Envelope.erased(),
                            TURNED_IN_BAND.1,
                        )
                );
                assert!(
                    tol.eps() == test_utils::least_eps() && psi == TURNED_IN_BAND.0 && undecided,
                    "{pose}: the turned sliver is finished: {refused:?}"
                );
                seen.note("turned in band at the least ε");
                continue;
            }
        };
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
    seen.require(
        "turned",
        1,
        "every ε builds a sliver to turn: ψ = 1e-3 is far outside each band",
    );
}

/// The unit cylinder, one long.
fn cylinder<T: Decide + topo::AtRestPolicy<Finished = topo::AtRestBody<T>>>(
    tol: Tol,
) -> topo::AtRestBody<T> {
    let at = T::from_f64;
    let circle = [1.0, -1.0].map(|x| (Point2::new(at(x), at(0.0)), at(1.0)));
    let prism = sweep::test_support::prism(circle.to_vec(), at(1.0), tol);
    topo::finish(topo::Built::of(prism), tol).unwrap()
}

/// The sliver the plane at pose `(ψ, φ, L)` leaves of `cylinder`, or why
/// there is none.
fn sliver_of<T: Decide + topo::AtRestPolicy<Finished = topo::AtRestBody<T>>>(
    cylinder: &topo::AtRestBody<T>,
    (psi, phi, l): (f64, f64, f64),
    tol: Tol,
) -> Result<topo::Body<T>, &'static str> {
    let at = T::from_f64;
    let (c, s) = (phi.cos(), phi.sin());
    let normal = Vec3::new(at(c * psi.cos()), at(s * psi.cos()), at(psi.sin()));
    let origin = Point3::new(at(c - s * l), at(s + c * l), at(0.0));
    let plane = topo::test_support::split_plane(origin, normal, tol);
    let parts = split(cylinder, &plane, tol).map_err(|_| "split refused")?;
    let sliver = parts.above.body().ok_or("no sliver side")?;
    Ok((**sliver).clone())
}

/// The least and the greatest of how far the rim's middle stands from the
/// section ellipse at `ψ`, on the wall and on the cut's chord: the
/// distance of `(x, 0, 1)` from `(cos t, sin t, (1 − cos t)/tan ψ)`,
/// scanned over the arc twice past the station and then, twice, over the
/// steps either side of the least sample.
fn width(psi: f64) -> (f64, f64) {
    let searched = |x: f64| {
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
    let (wall, cut) = (searched(1.0), searched(1.0 - psi.tan()));
    (wall.min(cut), wall.max(cut))
}

/// Every face of `body` beside an edge on an ellipse, with its run from
/// that edge, the edge's carrier and the face's stations.
fn runs_beside_an_ellipse<T: Decide>(
    body: &topo::Body<T>,
) -> Vec<(T, geom::Curve3<T>, Vec<Point3<T>>)> {
    let wedges = topo::WedgeReach::for_runs(body);
    let mut runs = Vec::new();
    for (edge, record) in body.edges() {
        let curve = body.get_curve_geom(record.curve).unwrap();
        let curve = curve.certified().unwrap();
        let carrier = curve.carrier();
        if carrier.kind() == geom::CurveKind::Ellipse {
            runs.extend(topo::edge_faces(body, edge).into_iter().map(|face| {
                let run = wedges.run_from_edge(face, carrier, curve.params());
                (run.length(), carrier.clone(), wedges.stations_of(face))
            }));
        }
    }
    runs
}

/// **Each face beside the section ellipse runs from it as far as the
/// sliver is wide**: the sliver's two faces there stand between the
/// ellipse's flanks, `√(2ψ)` apart to either side at the rim, and the
/// rim's middle is about that far from the ellipse, a thousand times its
/// depth. At every pose, before and after the turn, at `f64` and with the
/// same stations at `Interval`, against the distance searched on the unit
/// cylinder's own parameter.
#[test]
fn the_faces_beside_a_slivers_ellipse_run_its_width() {
    let tol = Tol::witness();
    let drum = cylinder::<f64>(tol);
    let mut seen = Exposure::new("runs beside a section ellipse");
    for (psi, phi, l, axis, angle) in POSES {
        let sliver = match sliver_of(&drum, (psi, phi, l), tol) {
            Ok(sliver) => sliver,
            Err(why) => {
                seen.note(why);
                continue;
            }
        };
        let [x, y, z] = axis;
        let axis = Vec3::new(x, y, z);
        let turn =
            Affine3::rotation_about_axis(Point3::new(0.3, -0.2, 0.5), axis / axis.norm(), angle);
        let turned =
            topo::transform_rigid(&sliver, &geom_core::test_support::rigid(&turn, tol)).unwrap();
        let (least, most) = width(psi);
        for (which, body) in [("still", &sliver), ("turned", &turned)] {
            for (run, carrier, stations) in runs_beside_an_ellipse(body) {
                let what = format!("ψ {psi:e}, φ {phi}, L {l}, {which}: {run:e}");
                assert!(
                    run >= least * (1.0 - 1e-5) && run <= most * (1.0 + 1e-5),
                    "{what} against {least:e} to {most:e}"
                );
                let points = stations.into_iter().map(|p| p.map(Interval::from_f64));
                let lifted = carrier.fixture_at(Stated(Interval::from_f64));
                let boxed = geom_brep::BoundaryStations::of_boundary([], points)
                    .run_from_edge(&lifted, (Interval::zero(), Interval::tau()))
                    .length();
                assert!(
                    boxed.lo() >= least * (1.0 - 1e-5) && boxed.hi() <= most * (1.0 + 1e-5),
                    "{what}, at Interval {boxed:?} against {least:e} to {most:e}"
                );
                seen.note("read");
            }
        }
    }
    seen.report();
    // Two faces of two bodies a pose. The split cuts all eight poses at the
    // default ε, and the two at `ψ = 1e-3` at every ε.
    let poses = if tol.eps() == 1e-9 { 8 } else { 2 };
    seen.require(
        "read",
        4 * poses,
        "no pose the split cuts at this ε is lost",
    );
}

/// **A sliver built at `Interval` runs its width from its own boxed
/// stations**, beside the ellipse its own split placed.
#[test]
fn a_sliver_built_at_interval_runs_its_width() {
    let tol = Tol::witness();
    let psi = 1e-3;
    let sliver = match sliver_of(&cylinder::<Interval>(tol), (psi, 0.0, 0.0), tol) {
        Ok(sliver) => sliver,
        Err(why) => {
            assert!(
                tol.eps() <= test_utils::least_eps(),
                "ψ {psi:e} at ε {:e}: {why}",
                tol.eps()
            );
            test_utils::vacuity::stood_down("a sliver at Interval", why);
            return;
        }
    };
    let (least, most) = width(psi);
    let runs = runs_beside_an_ellipse(&sliver);
    assert_eq!(runs.len(), 2, "the wall and the cut are beside the ellipse");
    for (run, ..) in runs {
        assert!(
            run.is_certified()
                && run.lo() >= least * (1.0 - 1e-5)
                && run.hi() <= most * (1.0 + 1e-5),
            "ψ {psi:e}: {run:?} against {least:e} to {most:e}"
        );
    }
}

/// **The drum's flat ends stand apart from its wall beside the cut**, at every
/// pose, on both sides of it, at rest and turned as the pose says, in a hundred
/// splits. The cut's ellipse is `1/sin ψ` long, and at `L = 0` its tip is on the
/// lower rim: there it leaves the end by `t²/(2ψ)`, so it is followed off its
/// vertex before it is asked its distance (`topo::clearance`'s heads).
///
/// Red at ε `1e-9` alone, at `ψ` of `1e-5` and `3e-6`: `Floor` at the head of the
/// ellipse, where a piece of it is read by its form's box alone. At `1e-6` and at
/// the least ε the row says that the ends are apart, and guards no reading.
#[test]
fn a_drums_ends_are_apart_from_its_wall_beside_a_cut_a_hair_off_it() {
    let tol = Tol::witness();
    let drum = cylinder::<f64>(tol);
    let mut seen = Exposure::new("ends beside a cut");
    for (psi, phi, l, axis, angle) in POSES {
        let (c, s) = (phi.cos(), phi.sin());
        let normal = Vec3::new(c * psi.cos(), s * psi.cos(), psi.sin());
        let origin = Point3::new(c - s * l, s + c * l, 0.0);
        let plane = topo::test_support::split_plane(origin, normal, tol);
        let Ok(parts) = split(&drum, &plane, tol) else {
            seen.note("split refused");
            continue;
        };
        for (side, part) in [("sliver", &parts.above), ("rest", &parts.below)] {
            let Some(body) = part.body() else { continue };
            let body = topo::finish(topo::Built::of((**body).clone()), tol).unwrap();
            let of = |f: fn(&geom::Surface<f64>) -> bool| {
                let faces = body.faces().map(|(k, _)| k);
                faces
                    .filter(|&k| f(body.face_surface(k).unwrap()))
                    .collect::<Vec<_>>()
            };
            let ends =
                of(|s| matches!(s, geom::Surface::Plane { frame } if frame.axis().z.abs() == 1.0));
            let walls = of(|s| matches!(s, geom::Surface::Cylinder { .. }));
            let axis = Vec3::from_array(axis);
            let about = Point3::new(0.3, -0.2, 0.5);
            let turn = Affine3::rotation_about_axis(about, axis / axis.norm(), angle);
            let turn = geom_core::test_support::rigid(&turn, tol);
            let turned = topo::transform_rigid(&body, &turn).unwrap();
            let turned = topo::finish(topo::Built::of(turned), tol).ok();
            // The turn keeps the keys.
            for (how, body) in [("read", Some(&body)), ("read turned", turned.as_ref())] {
                let Some(body) = body else {
                    seen.note("turn refused");
                    continue;
                };
                for (&end, &wall) in ends.iter().flat_map(|e| walls.iter().map(move |w| (e, w))) {
                    let report = topo::clearance::embedded(
                        &body.geometric(),
                        vec![end, wall],
                        geom_core::Band::linear(tol).unwrap(),
                        topo::clearance::Budgets {
                            max_cell_depth: topo::clearance::DEFAULT_MAX_CELL_DEPTH,
                            max_cell_pairs: 65_536,
                        },
                    );
                    assert!(
                        matches!(report.verdict, topo::clearance::Embedding::Embedded)
                            && report.receipt.splits < 100,
                        "ψ {psi:e}, φ {phi}, L {l}, the {side}, {how}: {report:?}"
                    );
                    seen.note(how);
                }
            }
        }
    }
    seen.report();
    seen.require("read", 1, "some pose is cut at this ε");
    seen.require("read turned", 1, "some cut drum is turned at this ε");
}
