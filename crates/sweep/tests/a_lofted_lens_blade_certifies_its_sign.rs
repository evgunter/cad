//! **Check 7 decides a sign while the number is still open.** Tier 3's
//! +V check reads only the SIGN of a volume enclosure, so a body can be
//! admitted at a run's ε while a caller asking for its volume NUMBER is
//! refused: the faces' lanes stop (at their floor or their budget)
//! short of the reporting target `1024·ε`. That is this file's subject.
//!
//! The blade lofted through lens sections — two arcs on one chord,
//! along an arching spine, tapering and rolling, every lateral wall a
//! rational skin with cubic knots along the path — was its fixture
//! while its walls could not reach the target. They reach it now (the
//! rational quotient statement narrowed their hulls, and the measured
//! budget gives the knot-cut walls their round 7), so the blade is
//! the row that CERTIFIES, number and sign alike. The open number is
//! carried by [`round_tube`], which stops at the wall short of its
//! resolution at every ε row whose session box holds it (not 1e-6,
//! where its refusal is asserted).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::{PATH, PATH_DEGREE};
use geom_core::{Band, Point2, Point3, RigidMotion, Tol, Vec3};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, SketchPlane};
use sweep::loft_body;

/// The lens on chord `width`, rising `ridge` above it and dropping
/// `keel` below, run counterclockwise from the `+s` margin.
fn lens(width: f64, ridge: f64, keel: f64) -> Vec<ProfileLoop<f64>> {
    let half = 0.5 * width;
    vec![bulge_loop(vec![
        (Point2::new(half, 0.0), -ridge / half),
        (Point2::new(-half, 0.0), -keel / half),
    ])]
}

/// The blade: a spine of length 5.1 arching through −0.62 rad, nine
/// stations, the section widening from the base to a belly at 0.22 of
/// the way and narrowing to a small lens at the tip, rolled 160° eased
/// toward the tip — the lily tour's long basal leaf.
fn blade(tol: Tol) -> topo::Body<f64> {
    const STATIONS: usize = 9;
    let (len, curl) = (5.10, -0.62);
    let band = Band::linear(tol).expect("the run's tolerance forms a band");
    let (d, v) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
    let u = v.cross(d);
    let r = len / curl;
    let lerp = |a: [f64; 3], b: [f64; 3], s: f64| [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * s);
    let (base, belly, tip) = (
        [0.170, 0.028, 0.020],
        [0.420, 0.034, 0.016],
        [0.060, 0.010, 0.006],
    );
    let mut sections = Vec::with_capacity(STATIONS);
    let mut places = Vec::with_capacity(STATIONS);
    for k in 0..STATIONS {
        #[allow(clippy::cast_precision_loss)]
        let s = (k as f64) / ((STATIONS - 1) as f64);
        let a = curl * s;
        let (sa, ca) = a.sin_cos();
        let p = Point3::origin() + d * (r * sa) + v * (r * (1.0 - ca));
        let vk = v * ca - d * sa;
        let th = 160.0_f64.to_radians() * s.powf(2.6);
        let (st, ct) = th.sin_cos();
        let [w, ridge, keel] = if s < 0.22 {
            lerp(base, belly, s / 0.22)
        } else {
            lerp(belly, tip, (s - 0.22) / 0.78)
        };
        sections.push(lens(w, ridge, keel));
        places.push(SketchPlane::from_frame(
            RigidMotion::gram_schmidt(
                p,
                u * ct + vk * st,
                vk * ct - u * st,
                geom_core::test_support::StandIn::Reading,
                band,
            )
            .expect("the station's two directions span a plane"),
        ));
    }
    loft_body::<f64>(&sections, &places, &sweep::LoftMatch::InOrder, 3, tol)
        .expect("the lens blade lofts")
        .body
        .into_body()
}

/// **A round tube big enough, against its resolution, that its number
/// stays open**: a circle of radius `23.4·s`, as two arcs, and `125·s` above
/// it two flatter arcs on a chord of `23.4·s`, lofted over the stations of
/// [`PATH`]. The arcs' bulges differ, so the walls' weights move along
/// `v` and the walls take rounds: between two circles each is read once.
/// Here `s = 4.096e12` units (`common::box_unit`) measured at
/// `1024` units, so the tube stands `4e9` resolutions across. The width a wall
/// reaches in a round is a length that grows with the part, so that ratio
/// leaves the number open alike at every ε row. The question's budget is 4.5
/// readings, and round 1 costs four: so the door stops at its reading, and
/// the continuation runs round 1 and stops there.
///
/// The unit is ε where the tube, `125·s` high, fits the far end of the
/// session box (ε = 1e-12: 64 m), and less where it does not (1e-9: 900
/// m at `s = 7.2`). It is never under `ε/1024`, so the resolution is
/// never finer than ε, and at ε = 1e-6 that least tube is `s = 4000`,
/// 500 km high: its loft's refusal by the box is asserted, and the tube
/// is `None`. Its 64 km form at 1e-9 is `pncad-py`'s
/// `oversized_round_loft_refusal`, refused by the box.
fn round_tube(tol: Tol) -> Option<(topo::Body<f64>, topo::Question<f64>)> {
    let arcs = |r: f64, bulge: f64| {
        vec![bulge_loop(vec![
            (Point2::new(r, 0.0), bulge),
            (Point2::new(-r, 0.0), bulge),
        ])]
    };
    let reach = 125.0 * TUBE;
    let unit = crate::common::box_unit(reach, crate::common::FAR_END, tol.eps() / 1024.0);
    let s = TUBE * unit;
    let tube = loft_body::<f64>(
        &PATH.map(|h| arcs((23.4 - 11.7 * h) * s, 0.2 * h - 1.0)),
        &sweep::test_support::stacked_at(&PATH.map(|h| 125.0 * h * s)),
        &sweep::LoftMatch::InOrder,
        PATH_DEGREE,
        tol,
    );
    if !crate::common::in_the_box(reach, unit) {
        crate::common::refused_by_the_session_box(
            &format!("the tube {} m high at ε = {:e}", 125.0 * s, tol.eps()),
            125.0 * s,
            tube,
        );
        return None;
    }
    let body = tube.expect("the tube lofts").body.into_body();
    let mut resolution = crate::common::unit_resolution(unit);
    resolution.budget = topo::Budget::readings(4.5);
    Some((body, resolution))
}

/// The tube's scale, in [`crate::common::box_unit`]s: `4096` at ε = 1e-9.
///
/// The scale is a property of today's meter, not of the tube: it is a
/// scale at which the walls stop at the budget, measured, and it
/// moved from `512` to `4096` when the skin cut the walls into quarter
/// turns. A change to the quadrature schedule or to how a wall is cut
/// moves it again; re-measure it by raising `s` by powers of two at
/// ε = 1e-9 until every wall stops at the budget with the frustum in
/// its bracket, as [`round_tube`]'s note records.
const TUBE: f64 = 4.096e12;

/// The blade certifies: tier 3 admits it on a positive enclosure, the
/// reporting door measures it at the default ε and looser, and the
/// number sits in the gate's bracket. At ε = 1e-9:
/// `0.03460595556862922 ± 9.93e-7` m³, which holds the body's volume
/// as an independent quadrature of its two walls measures it (its own
/// rational de Boor and Gauss–Legendre per knot span, about a point on
/// both caps' planes), `0.0346059453481`.
///
/// The bits at the default ε are pinned. Since PR 9719 (BOXFINISH, its
/// item 1: `quad_lane::mid_pad` rounds the quadrature pad outward, and
/// `carried` adds a face's carry pad with `add_up`) the pad reads
/// `9.929642551531614e-7`, `1.85e-17` above (about 2.7 of the volume's ulps) the
/// `9.92964255134658e-7` it read before; the volume did not move.
#[test]
fn a_lofted_lens_blade_certifies_its_sign_and_its_number() {
    let tol = Tol::witness();
    let body = topo::test_support::finished("the lens blade", blade(tol), tol);
    let certificate = topo::validate_geometric_certificate(&body, tol).unwrap_or_else(|e| {
        panic!(
            "check 7 refuses the lens blade at ε = {:e}: {e:?}",
            tol.eps()
        )
    });
    let enclosure = certificate.enclosure();
    let enclosure_volume = enclosure.volume.expect("a certified volume");
    assert!(
        enclosure_volume.lo() > 0.0,
        "the admitted blade's volume enclosure is positive: {enclosure:?}"
    );
    // At ε = 1e-12 the resolution is a thousand times tighter and the
    // blade's number may stay open; the sign is the claim there.
    let measured = topo::mass_properties(&body, tol, topo::test_support::pinned_resolution(tol))
        .unwrap_or_else(|e| panic!("the door measures the blade at ε = {:e}: {e:?}", tol.eps()));
    match measured.stop {
        topo::Stop::Met => {
            assert!(
                enclosure_volume.lo() <= measured.enclosure.volume
                    && measured.enclosure.volume <= enclosure_volume.hi(),
                "the blade's number {} sits in the gate's bracket {enclosure:?}",
                measured.enclosure.volume
            );
            if tol.eps() == geom_core::tolerance::DEFAULT_EPS {
                assert_eq!(
                    (
                        measured.enclosure.volume.to_bits(),
                        measured.enclosure.volume_pad.to_bits()
                    ),
                    (
                        0.034_605_945_366_434_8_f64.to_bits(),
                        5.702_475_554_721_550_5e-8_f64.to_bits()
                    ),
                    "the blade's bits at the default ε: {measured:?}"
                );
            }
        }
        topo::Stop::Floor | topo::Stop::Wall if tol.eps() < geom_core::tolerance::DEFAULT_EPS => {}
        stop => panic!(
            "the door meets the resolution on the blade at ε = {:e}: {stop:?}",
            tol.eps()
        ),
    }
}

/// **The sign settles while the number is open.** The gate admits the
/// tube on a positive enclosure; the door answers its bracket, stopped
/// at the wall short of the resolution; and the certificate's
/// continuation stops there too, with a positive bracket narrower than
/// the gate's.
#[test]
fn a_round_tube_certifies_its_sign_while_its_number_is_open() {
    let tol = Tol::witness();
    let Some((tube, resolution)) = round_tube(tol) else {
        test_utils::vacuity::stood_down(
            &format!("the open-number tube at ε = {:e}", tol.eps()),
            "past the session box; its refusal by the box is asserted instead",
        );
        return;
    };
    let body = topo::test_support::finished("the round tube", tube, tol);
    let certificate = topo::validate_geometric_certificate(&body, tol)
        .unwrap_or_else(|e| panic!("check 7 refuses the tube at ε = {:e}: {e:?}", tol.eps()));
    let enclosure = certificate.enclosure();
    let enclosure_volume = enclosure.volume.expect("a certified volume");
    assert!(
        enclosure_volume.lo() > 0.0,
        "the admitted tube's volume enclosure is positive: {enclosure:?}"
    );
    let door = topo::mass_properties(&body, tol, resolution)
        .unwrap_or_else(|e| panic!("the door measures the tube at ε = {:e}: {e:?}", tol.eps()));
    assert_eq!(
        door.stop,
        topo::Stop::Wall,
        "the door stops the tube's number at the wall at ε = {:e}: {door:?}",
        tol.eps()
    );
    // The gate stopped each wall where the sign settled, long before any
    // reached its wall; its continuation runs the walls on to the same
    // stop as the door.
    let continued = certificate
        .measure(resolution)
        .unwrap_or_else(|e| panic!("the continuation measures the tube: {e:?}"));
    assert_eq!(
        continued.stop, door.stop,
        "the continuation stops as the door does"
    );
    // Its bracket is the walls' narrowest rounds, run on past where the
    // sign settled: strictly narrower than the gate's, so a tighter ε
    // never reads a wider answer.
    let b = continued.enclosure.enclosure();
    let b_volume = b.volume.expect("a certified volume");
    assert!(
        b_volume.lo() > 0.0
            && b_volume.hi() - b_volume.lo() < enclosure_volume.hi() - enclosure_volume.lo(),
        "the continuation's bracket [{}, {}] is narrower than the gate's [{}, {}]",
        b_volume.lo(),
        b_volume.hi(),
        enclosure_volume.lo(),
        enclosure_volume.hi()
    );
}
