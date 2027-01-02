//! **Third review of a ray's nearest place beside a curved edge**: a box's
//! seeds that reach a second place, and boxes at the sine where the two
//! places that a ray passes an arc at become one.
#![allow(clippy::unwrap_used, clippy::panic)]

use super::approach::approach;
use super::review_rows::{Pose, edge, posed};
use super::{Passes, passes};
use geom_core::k_stats::Bracket;
use geom_core::{Band, Interval, Point3, Real, Vec3};

const ZERO: f64 = 1e-9;

fn band() -> Band {
    Band::new(ZERO, 10.0 * ZERO).unwrap()
}

/// **A stretch of seeds whose middle settles at one place, and whose near end
/// settles at another, is at neither**: a chord of an arc met at both its ends,
/// the seeds from before the first to past the second. The middle seed
/// settles, so the box is refused for the two places alone. Red where the
/// places that the ends of the stretch settle at are not compared.
#[test]
fn a_box_of_seeds_whose_middle_settles_is_still_at_neither_of_two_places() {
    let (at, boxed) = (edge::<f64>(1), edge::<Interval>(1));
    let iv = <Interval as Real>::from_f64;
    let v = |v: Vec3<f64>| Vec3::new(iv(v.x), iv(v.y), iv(v.z));
    for half in [1e-3, 1e-2, 0.1] {
        let [a, b] = [-half, half].map(|by| at.carrier().eval(by));
        let (along, long) = ((b - a).normalize(), (b - a).norm());
        let line = geom::Ray::new(a, geom::stated_direction(along)).line();
        let place = |share: f64| {
            let seed = a + along * (share * long);
            approach(&at, &line, seed, band()).ok().unwrap().measured.0
        };
        let from = Point3::new(iv(a.x), iv(a.y), iv(a.z));
        let over = geom::Ray::new(from, geom::stated_direction(along).fixture_at(iv)).line();
        for (lo, hi) in [(0.0, 1.6), (0.1, 1.5), (-0.1, 1.8)] {
            assert!((place(lo) + half).abs() < 1e-3 * half, "{half} at {lo}");
            for share in [0.5 * (lo + hi), hi] {
                assert!(
                    (place(share) - half).abs() < 1e-3 * half,
                    "{half} at {share}"
                );
            }
            let seed = from + v(along) * Interval::from_bounds(lo * long, hi * long);
            let found = approach(&boxed, &over, seed, band());
            assert!(found.is_err(), "half {half}, seeds {lo} to {hi}");
        }
    }
}

/// What a pose reads, and what it leaves undecided.
fn said<T: geom::StoresFoot>(kind: usize, pose: &Pose, at: [T; 3]) -> (&'static str, usize) {
    let (ray, seed) = posed(pose, at);
    let open = Bracket::open();
    let says = match passes(&edge(kind), &ray, seed, band()) {
        Passes::Inside(_, Ok(_)) => "met",
        Passes::Inside(_, Err(_)) => "set aside",
        Passes::End(_) => "in band of an end",
        Passes::Unwalked => "unwalked",
        Passes::Clear => "clear",
    };
    (says, open.finish().escalations.len())
}

/// **A box that leaves nothing undecided holds no member that reads another
/// thing**, at a sine of about the root of the band over the edge's radius,
/// 1e-5 to 5e-5. There the slope that the search divides by passes nothing: on
/// one side of it a ray has one nearest place, on the other two and a farthest
/// between.
///
/// Each box's middle passes the arc exactly at the place where the search starts,
/// so nothing is left to go there, while every other member's search stops short
/// of settling and sets its ray aside. Red where a box is not asked whether its
/// members' steps shrink.
#[test]
fn a_box_where_an_arcs_two_places_become_one_holds_its_members() {
    let v = Vec3::new;
    let poses = [
        (
            1,
            0.0,
            v(0.371_342_892_256_393_5, 0.0, -0.928_495_803_098_030_5),
            v(
                -1.012_106_606_502_226_8e-5,
                0.999_999_999_940_589_5,
                -4.047_822_222_527_154e-6,
            ),
            [7.648_312_606_106_952, -1.072_732_438_316_307_3, 0.0],
            2.4608,
        ),
        (
            2,
            3.441_592_450_088_674_8,
            v(
                0.954_960_444_099_619_7,
                0.295_403_669_372_056_6,
                0.028_057_482_541_771_14,
            ),
            v(
                0.295_518_563_388_369,
                -0.955_336_995_920_896_2,
                5.401_585_368_384_338e-5,
            ),
            [-5.722_023_402_254_423, 0.0, -0.322_871_044_394_204_2],
            2.0004,
        ),
    ];
    let mut bad = Vec::new();
    for (kind, t, u, d, mid, half) in poses {
        let at = edge::<f64>(kind);
        let (base, tau) = (at.carrier().eval(t), at.carrier().deriv(t).normalize());
        // The aim moves across the ray, in the plane of both.
        let pose = Pose {
            base: base + u * (mid[0] * ZERO),
            u: d.cross(u).normalize(),
            d,
            tau,
        };
        let point = |x: f64| Interval::from_bounds(x, x);
        let (adv, along) = (mid[1] * ZERO, mid[2] * ZERO);
        let off = Interval::from_bounds(-half * ZERO, half * ZERO);
        let whole = said(kind, &pose, [off, point(adv), point(along)]);
        if whole.1 > 0 {
            continue;
        }
        for i in -8..=8 {
            let g = f64::from(i) / 8.0;
            let member = said(kind, &pose, [g * half * ZERO, adv, along]);
            if member.0 != whole.0 {
                bad.push(format!("kind {kind}: a box {whole:?} at {g}: {member:?}"));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}
