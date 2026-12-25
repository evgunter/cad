//! **A tilted rod entering the half donut's cap and poking a lens out
//! of the inner equator.** No event lies on the lens's rim, so the
//! crossings the rod makes through the cap are the only ones the join
//! sees, and the body it builds drops the lens. That body is valid at
//! tier 3, so the section certificate is what refuses it. The rod's axis turns in the torus's equatorial
//! plane, square to its axis at every tilt, so the certificate's
//! square-wall arm classifies each torus × rod-wall pair: it certifies
//! the lens's rim a loop interior to both faces (R-loop) where the rod
//! reaches past the inner equator, and clears every pair where it stops
//! short, so those poses answer.
//!
//! Where the rod's seam crosses the lens's rim, and at tilts whose rod
//! crosses the inner equator below the lens, the crossings see it all and
//! every op builds to its volume.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::donut_lines;
use crate::common::germ_pair;
use crate::common::oracles::volume_slack;
use crate::revolve_common::{self, axis_y, validated};

use core::f64::consts::FRAC_PI_2;
use geom::SurfaceKind;
use geom_core::{Point3, Tol, Vec3};
use sweep::test_support::finished;
use sweep::{Revolution, revolve};
use topo::{AtRestBody, Body, BooleanError, BooleanOp as Op, BooleanResult, FaceKey};

fn half_donut() -> AtRestBody<f64> {
    let vp = validated(vec![revolve_common::donut_profile()]);
    let half = revolve(
        &vp,
        axis_y(),
        Revolution::Partial(core::f64::consts::PI),
        Tol::witness(),
    )
    .expect("the half donut revolves")
    .body;
    finished("the half donut", half, Tol::witness())
}

/// The rod's axis direction at tilt `beta` about `y`.
fn dir(beta: f64) -> Vec3<f64> {
    Vec3::new(-beta.sin(), 0.0, -beta.cos())
}

/// The rod: radius 0.15, its axis from `(1.8, 0, 0)` along [`dir`] over
/// `t ∈ [−0.3, 1.4]`, spun `spin` about its own axis (which moves only
/// its seam).
fn rod(beta: f64, spin: f64) -> AtRestBody<f64> {
    let c = germ_pair::spin(&germ_pair::cyl(0.15, 0.85), Vec3::unit_z(), spin);
    let c = germ_pair::spin(&c, Vec3::unit_y(), beta);
    let centre = Vec3::new(1.8, 0.0, 0.0) + dir(beta) * 0.55;
    let moved = topo::transform_rigid(&c, &geom_core::RigidMotion::translation(centre).unwrap())
        .expect("the rod moves");
    finished("the rod", moved, Tol::witness())
}

fn in_solid(b: &Body<f64>, q: Point3<f64>) -> Option<bool> {
    let band = geom_core::Band::linear(Tol::witness()).expect("the run's band");
    match topo::point_in_solid(b, q, band, Tol::witness()) {
        Ok(topo::SolidContainment::In) => Some(true),
        Ok(topo::SolidContainment::Out) => Some(false),
        _ => None,
    }
}

fn kind_of(b: &Body<f64>, f: FaceKey) -> Option<SurfaceKind> {
    topo::query::face_surface_kind(b, f)
}

type Run = (
    Op,
    bool,
    &'static str,
    Result<BooleanResult<f64>, BooleanError>,
);

/// Every op, in both operand orders of ∖ and ∩; the flag says whether
/// the rod is operand A.
fn every_op(h: &AtRestBody<f64>, c: &AtRestBody<f64>) -> [Run; 5] {
    let t = Tol::witness();
    [
        (Op::Union, false, "h ∪ c", topo::union(h, c, t)),
        (Op::Intersect, false, "h ∩ c", topo::intersect(h, c, t)),
        (Op::Intersect, true, "c ∩ h", topo::intersect(c, h, t)),
        (Op::Subtract, false, "h ∖ c", topo::subtract(h, c, t)),
        (Op::Subtract, true, "c ∖ h", topo::subtract(c, h, t)),
    ]
}

fn outcome(r: &Result<BooleanResult<f64>, BooleanError>) -> String {
    match r {
        Err(e) => format!("{e:?}"),
        Ok(r) => format!("answered {:?}", r.body().map(|b| b.kind)),
    }
}

/// The torus × rod-wall verdicts of the section report at a pose.
fn torus_wall(h: &AtRestBody<f64>, c: &AtRestBody<f64>) -> Vec<String> {
    topo::test_support::section_report(Op::Union, h, c, Tol::witness())
        .expect("the reduction runs")
        .into_iter()
        .filter(|(fa, fb, _)| {
            kind_of(h, *fa) == Some(SurfaceKind::Torus)
                && kind_of(c, *fb) == Some(SurfaceKind::Cylinder)
        })
        .map(|(.., v)| v)
        .collect()
}

/// **The rod that pokes the lens refuses every op on the certified
/// loop**, in both operand orders of ∖ and ∩ (tilt 0.5, spin π/2): the
/// lens's rim is the one torus × rod-wall pair the certificate does not
/// clear, and it reads `Err(Loop)`, a loop certified inside both faces;
/// every other pair clears. Red against a lens pair cleared (its witness
/// read `Out`, or its loop flagged essential): every op then answers a
/// `Seamed` body valid at tier 3, and wrong (∪ drops the lens, `c ∖ h` keeps only the stub above the cap).
#[test]
fn the_rod_that_pokes_the_lens_refuses_every_op_on_its_certified_loop() {
    let h = half_donut();
    refuses_on_the_lens(&h, &rod(0.5, FRAC_PI_2), "Err(Loop)", &[]);
}

/// **The same lens on a wall whose seam passes beside it** (spin 2.5) is
/// refused under every op too, though no witness places the loop: its pair
/// reads undecided, and the two faces do not clear it.
#[test]
fn the_lens_beside_the_rods_seam_refuses_every_op() {
    refuses_on_the_lens(&half_donut(), &rod(0.5, 2.5), "Err(Undecided)", &["c ∖ h"]);
}

/// Every op refuses at the guard, on one torus × rod-wall pair that reads
/// `lens`, every other clearing; but `unsorted`, which the sort of the built
/// body's pieces stops first ([`finest`]).
fn refuses_on_the_lens(h: &AtRestBody<f64>, c: &AtRestBody<f64>, lens: &str, unsorted: &[&str]) {
    let mut stops = Vec::new();
    for (op, rod_first, what, r) in every_op(h, c) {
        let (kind, other) = if rod_first {
            (SurfaceKind::Cylinder, SurfaceKind::Torus)
        } else {
            (SurfaceKind::Torus, SurfaceKind::Cylinder)
        };
        match r {
            Err(BooleanError::CurvedPairUnsupported {
                op: Some(o),
                site,
                kind: k,
                other_kind: ok,
                ..
            }) => assert_eq!(
                (site, o, k, ok),
                (topo::PairRefusalSite::InteriorLoopGuard, op, kind, other),
                "{what}"
            ),
            // The guard's refusal is raised on the built body, so the sort
            // of that body's pieces can stop first.
            r if stops_at_a_spline_chord(&r) => stops.push(what),
            r => panic!("{what}: not refused at the certificate: {}", outcome(&r)),
        }
    }
    assert_eq!(stops, finest(unsorted), "the ops the piece sort stops");
    let verdicts = torus_wall(h, c);
    let loops = verdicts.iter().filter(|v| *v == lens).count();
    assert!(
        loops == 1 && verdicts.iter().all(|v| v == lens || v.starts_with("Ok(")),
        "the torus × rod-wall pairs: {verdicts:?}"
    );
}

/// **The rod short of the inner equator answers every op in closed
/// form** (tilts 0.3 and 0.4, every spin): it comes no nearer the donut's
/// axis than `1.8 cos β − 0.15 > 1.5`, so it pokes out nowhere, and below
/// the cap (`z = 0`) it lies wholly inside the tube. The plane through
/// its axis point `t = 0` leaves `πr²·1.4` of it inside the half donut
/// (`π²/2`), of its `πr²·1.7`. Probes: on the axis above the cap (the
/// rod only), on it below the cap (both), and in the far half of the
/// tube (the half donut only), each answered. Each torus × rod-wall pair
/// clears.
/// Refused on reach before the square-wall arm.
#[test]
fn the_rod_short_of_the_inner_equator_answers_every_op() {
    use core::f64::consts::PI;
    let h = half_donut();
    let rod_area = PI * 0.15 * 0.15;
    let (vh, vc, vo) = (PI * PI / 2.0, rod_area * 1.7, rod_area * 1.4);
    for (beta, spin) in [0.0, 0.5, 1.0, FRAC_PI_2, 2.5]
        .iter()
        .flat_map(|&s| [(0.3, s), (0.4, s)])
    {
        let c = rod(beta, spin);
        let pose = format!("β {beta}, spin {spin:.4}");
        let axis = |t: f64| Point3::new(1.8, 0.0, 0.0) + dir(beta) * t;
        let probes = [axis(-0.15), axis(0.7), Point3::new(-2.0, 0.0, -0.1)];
        for (op, rod_first, what, r) in every_op(&h, &c) {
            let (want, inside) = match (op, rod_first) {
                (Op::Union, _) => (vh + vc - vo, [true, true, true]),
                (Op::Intersect, _) => (vo, [false, true, false]),
                (Op::Subtract, false) => (vh - vo, [false, false, true]),
                (Op::Subtract, true) => (vc - vo, [true, false, false]),
            };
            let probes: Vec<_> = probes.into_iter().zip(inside).collect();
            let unread = holds(&format!("{what} at {pose}"), r, (want, 0.0), &probes);
            assert_eq!(unread, None, "left unread");
        }
        let verdicts = torus_wall(&h, &c);
        assert!(
            !verdicts.is_empty() && verdicts.iter().all(|v| v.starts_with("Ok(")),
            "the torus × rod-wall pairs at {pose}: {verdicts:?}"
        );
    }
}

/// `r` answered a body valid at tier 3 whose volume is `want` to within the
/// lane's slack and `off`, and in which each of `probes` lies as it says;
/// and what of that point-in-solid left unread, a probe or the whole body.
fn holds(
    at: &str,
    r: Result<BooleanResult<f64>, BooleanError>,
    (want, off): (f64, f64),
    probes: &[(Point3<f64>, bool)],
) -> Option<String> {
    let tol = Tol::witness();
    if stops_at_a_spline_chord(&r) {
        return Some(at.to_string());
    }
    let mut unread = Vec::new();
    let r = r.unwrap_or_else(|e| panic!("{at}: {e:?}"));
    let b = r.body().unwrap_or_else(|| panic!("{at}: empty"));
    assert_eq!(
        topo::validate_geometric(&b.body, tol),
        Ok(()),
        "{at}: tier 3"
    );
    let m = topo::mass_properties(&b.body, tol, topo::test_support::pinned_resolution(tol))
        .expect("the volume integrates")
        .enclosure;
    assert!(
        (m.volume - want).abs() <= volume_slack(&m, want) + off,
        "{at}: volume {} against {want}",
        m.volume
    );
    for (i, &(q, inside)) in probes.iter().enumerate() {
        match in_solid(&b.body, q) {
            None => unread.push(i.to_string()),
            got => assert_eq!(got, Some(inside), "{at}, {q:?}"),
        }
    }
    if unread.is_empty() {
        return None;
    }
    Some(format!("{at}: probes {}", unread.join(" ")))
}

/// What point-in-solid leaves unread of a torus face that a spline chord
/// bounds, `at` the least ε and nothing at any wider: there the chord has
/// more spans than one walk of it may read
/// (`work/inside/a-marched-edge-of-more-spans-than-the-piece-budget-is-read-by-no-point-query.md`).
fn finest<'a>(at: &[&'a str]) -> Vec<&'a str> {
    if Tol::witness().eps() <= test_utils::least_eps() {
        at.to_vec()
    } else {
        Vec::new()
    }
}

/// Whether `r` is the piece sort's refusal of such a face, by name.
fn stops_at_a_spline_chord(r: &Result<BooleanResult<f64>, BooleanError>) -> bool {
    let Err(e @ BooleanError::Pieces(_)) = r else {
        return false;
    };
    let stop = format!("{e:?}");
    stop.contains("Uncrossable") && stop.contains("carrier: Spline")
}

/// **A rod past the inner equator builds under every op** at `spins`: each
/// volume is the closed forms' and the rod's part outside the half donut,
/// read line by line ([`donut_lines`], which reads no body), and each probe
/// lies as the two operands hold it, but for `unread`, the bodies and the
/// probes that point-in-solid leaves unread ([`finest`]). No loop of the torus wall and the
/// rod's lies inside both, which the interior-loop guard reads on the two
/// faces, whose surfaces' section it refuses to read.
fn past_the_inner_equator(beta: f64, spins: &[f64], unread: &[&str]) {
    use core::f64::consts::PI;
    let h = half_donut();
    let axis = |t: f64| Point3::new(1.8, 0.0, 0.0) + dir(beta) * t;
    let donut = donut_lines::Donut {
        major: 2.0,
        minor: 0.5,
        half: true,
    };
    let (vh, vc) = (PI * PI / 2.0, PI * 0.15 * 0.15 * 1.7);
    let out = donut.rod_outside((axis(0.0), dir(beta), (-0.3, 1.4)), 0.15);
    let probes = [
        axis(-0.15),
        axis(0.3),
        axis(1.3),
        Point3::new(-2.0, 0.0, -0.1),
        Point3::new(1.3, 0.0, -0.3),
    ];
    let mut stops = Vec::new();
    for &spin in spins {
        let c = rod(beta, spin);
        let held = probes.map(|q| {
            let of = |b| in_solid(b, q).expect("an operand answers");
            (of(&h), of(&c))
        });
        for (op, rod_first, what, r) in every_op(&h, &c) {
            let want = match (op, rod_first) {
                (Op::Union, _) => vh + out,
                (Op::Intersect, _) => vc - out,
                (Op::Subtract, false) => vh - (vc - out),
                (Op::Subtract, true) => out,
            };
            let inside = held.map(|(h, c)| match (op, rod_first) {
                (Op::Union, _) => h || c,
                (Op::Intersect, _) => h && c,
                (Op::Subtract, false) => h && !c,
                (Op::Subtract, true) => c && !h,
            });
            let probes: Vec<_> = probes.into_iter().zip(inside).collect();
            let at = format!("{what} at spin {spin:.2}");
            stops.extend(holds(&at, r, (want, donut_lines::OFF), &probes));
        }
    }
    assert_eq!(stops, finest(unread), "what is left unread");
}

#[test]
fn a_rod_whose_seam_crosses_the_lens_builds_under_every_op() {
    past_the_inner_equator(
        0.5,
        &[0.0, 0.5, 1.0],
        &[
            "h ∪ c at spin 0.00: probes 0 1 2",
            "c ∖ h at spin 0.00",
            "h ∪ c at spin 0.50: probes 0 1 2",
            "c ∖ h at spin 0.50",
            "h ∪ c at spin 1.00: probes 0 1 2",
            "h ∩ c at spin 1.00: probes 0 1 2 3",
            "c ∩ h at spin 1.00: probes 0 1 2 3",
            "h ∖ c at spin 1.00: probes 0 1 2",
            "c ∖ h at spin 1.00",
        ],
    );
}

#[test]
fn a_steeper_rod_builds_under_every_op() {
    past_the_inner_equator(0.6, &[0.0, FRAC_PI_2], &[]);
}

#[test]
fn the_steepest_rod_builds_under_every_op() {
    past_the_inner_equator(
        0.7,
        &[0.0, FRAC_PI_2],
        &[
            "h ∪ c at spin 0.00: probes 0 1 2",
            "c ∖ h at spin 0.00",
            "h ∪ c at spin 1.57: probes 0 1 2",
            "c ∖ h at spin 1.57",
        ],
    );
}

/// **The lens is real.** At the rod axis's closest approach to the
/// donut's axis (`t = 1.8 sin β`, radius `1.8 cos β ≈ 1.5796`), the
/// axis point lies in both operands, and a point `0.11` toward the hole
/// (radius `≈ 1.4696`, inside the rod, short of the inner equator at
/// 1.5) lies in the rod and outside the half donut: the region the
/// join's body drops from ∪.
#[test]
fn the_rod_pokes_a_lens_out_of_the_inner_equator() {
    let (h, c) = (half_donut(), rod(0.5, FRAC_PI_2));
    let axis = Point3::new(1.8, 0.0, 0.0) + dir(0.5) * (1.8 * 0.5_f64.sin());
    let lens = axis + Vec3::new(-axis.x, 0.0, -axis.z).normalize() * 0.11;
    assert_eq!(
        (in_solid(&h, axis), in_solid(&c, axis)),
        (Some(true), Some(true)),
        "the closest-approach axis point {axis:?}"
    );
    assert_eq!(
        (in_solid(&h, lens), in_solid(&c, lens)),
        (Some(false), Some(true)),
        "the lens point {lens:?}"
    );
}
