//! [`meet`] read in either order: `meet(a, b)` and `meet(b, a)` give one
//! answer with the roles swapped, and the two-conic pairs whose answer
//! the conic read across the other's plane decided
//! ([`super::pose()`]'s docs, "Two conics").

#![allow(clippy::unwrap_used, clippy::panic)]

test_utils::gated_to![
    "crates/geom-brep/src/curve_pair.rs",
    "crates/geom-brep/src/curve_pair/",
    "crates/geom/src/carrier_speed.rs",
];

use crate::curve_pair::pose::EdgePairPose;
use core::f64::consts::{PI, TAU};

use geom::Curve3;
use geom_core::{Band, Point3, Vec3};
use test_utils::fuzz;

use super::meet_rows::{band, circle, ellipse, line, shallow_circles, touching_circles, u_for};
use super::spans_apart_rows::left_by_the_stage;
use super::{Hit, MeetFault, MeetRefusal, Meeting, Meetings, Pose, Span, meet, pose};

type Read = Result<Meetings<f64>, MeetRefusal<f64>>;

/// Two spans, each a carrier over its parameters.
type Pair = [(Curve3<f64>, (f64, f64)); 2];

/// A span as [`read`] takes one.
type Spanned<'c> = (&'c Curve3<f64>, (f64, f64));

fn read(a: (&Curve3<f64>, (f64, f64)), b: (&Curve3<f64>, (f64, f64)), band: Band) -> Read {
    meet(&Span::new(a.0, a.1), &Span::new(b.0, b.1), band)
}

/// Whether two hits on one span are one place: the same end, or
/// parameters within `slack`, modulo a turn on a closed carrier.
fn same_hit(
    x: &Hit<f64>,
    y: &Hit<f64>,
    period: Option<geom_core::period::Period<f64>>,
    slack: f64,
) -> bool {
    match (x, y) {
        (Hit::On { t: s, .. }, Hit::On { t, .. }) => {
            let d = s - t;
            let d = period.map_or(d.abs(), |p| {
                let p = p.length();
                d.rem_euclid(p).min(p - d.rem_euclid(p))
            });
            d <= slack
        }
        (Hit::End(p), Hit::End(q)) => p == q,
        _ => false,
    }
}

/// **One answer read in two orders**, `a` and `b` `got`'s first and
/// second spans. Both orders may refuse: two
/// refusals agree whatever they name, since neither is an answer
/// (D4). One order deciding where the other refuses is a disagreement,
/// as is any difference in the shared run or the meetings: each of
/// `got`'s meetings must have a partner in `back` within the band's
/// escalation, sitting at the same place on each span, its parameter
/// within a thousand escalations (a turn's worth on a closed carrier).
/// Along a shared run the point is a witness the reader picked, the first
/// span's before the second's: the two orders may name the run at two places,
/// each held to lie inside both spans.
fn agree(
    label: &str,
    ((a, sa), (b, sb)): (Spanned<'_>, Spanned<'_>),
    got: &Read,
    back: &Read,
    band: Band,
) -> Option<String> {
    let (got, back) = match (got, back) {
        (Err(_), Err(_)) => return None,
        (Ok(g), Ok(b)) => (g, b),
        _ => return Some(format!("{label}: one order decides\n  {got:?}\n  {back:?}")),
    };
    if got.shared != back.shared
        || got.shares_a_run() != back.shares_a_run()
        || got.points.len() != back.points.len()
    {
        return Some(format!("{label}: answers differ\n  {got:?}\n  {back:?}"));
    }
    let e = band.escalate();
    let slack = 1e3 * e;
    let runs = got.shares_a_run();
    let is_the_witness = |m: &Meeting<f64>| runs && m.inside_both();
    let inside = |(c, (t0, t1)): Spanned<'_>, hit: &Hit<f64>, m: &Meeting<f64>| match hit {
        Hit::On { t, .. } => {
            let at = c.period().map_or(*t, |p| p.at_or_above(*t, t0 - slack));
            t0 - slack <= at && at <= t1 + slack && (c.eval(*t) - m.point).norm() <= e
        }
        Hit::End(_) => false,
    };
    for (m, on_a, on_b) in (got.points.iter().map(|m| (m, m.on_a, m.on_b)))
        .chain(back.points.iter().map(|m| (m, m.on_b, m.on_a)))
        .filter(|(m, ..)| is_the_witness(m))
    {
        if !(inside((a, sa), &on_a, m) && inside((b, sb), &on_b, m)) {
            return Some(format!("{label}: the run's witness is off a span: {m:?}"));
        }
    }
    for p in got.points.iter().filter(|p| !is_the_witness(p)) {
        let partner = back.points.iter().any(|q| {
            (p.point - q.point).norm() <= e
                && same_hit(&p.on_a, &q.on_b, a.period(), slack)
                && same_hit(&p.on_b, &q.on_a, b.period(), slack)
        });
        if !partner {
            return Some(format!("{label}: {p:?} has no swapped partner in {back:?}"));
        }
    }
    None
}

/// Each pair read in both orders, the failures collected.
fn every(pairs: &[(String, Pair)], band: Band) -> Vec<String> {
    pairs
        .iter()
        .filter_map(|(label, [(a, sa), (b, sb)])| {
            agree(
                label,
                ((a, *sa), (b, *sb)),
                &read((a, *sa), (b, *sb), band),
                &read((b, *sb), (a, *sa), band),
                band,
            )
        })
        .collect()
}

/// **`meet` reads one answer in either order** over the meeting rows'
/// fixtures: two circles on one sphere at every tilt, circles crossing
/// across nearly parallel planes and touching the other's plane, a
/// thin ellipse in a circle's plane, near-concentric circles and their
/// ellipse twins, and a line against each. Red where the two-conic arm
/// parametrizes whichever conic comes first.
#[test]
fn meet_reads_one_answer_in_either_order() {
    let mut pairs = Vec::new();
    let centre = Point3::new(3.7, -2.1, 0.4);
    let radius = 1.3;
    for theta in [1e-2_f64, 1e-3, 3e-4, 1e-4, 1e-5, 1e-7, 1e-11] {
        let h = 0.5;
        let (s, c) = theta.sin_cos();
        let foot = |n: Vec3<f64>| {
            let d = Vec3::new(0.0, h, 0.0).dot(n);
            (centre + n * d, (radius * radius - d * d).sqrt())
        };
        let (n1, n2) = (Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, c, s));
        let ((c1, r1), (c2, r2)) = (foot(n1), foot(n2));
        let span = (0.05, TAU - 0.05);
        pairs.push((
            format!("one sphere, tilt {theta:e}"),
            [
                (circle(c1.to_array(), n1.to_array(), r1), span),
                (circle(c2.to_array(), n2.to_array(), r2), span),
            ],
        ));
    }
    for tilt in [2e-8, 1e-7, 1e-5, 1e-3] {
        for h in [0.5e-9, 3e-8, 1e-3] {
            pairs.push((
                format!("shallow, tilt {tilt:e}, h {h:e}"),
                shallow_circles(tilt, h),
            ));
        }
        let [_, b] = shallow_circles(tilt, 0.5e-9);
        pairs.push((
            format!("line × shallow, tilt {tilt:e}"),
            [(line([0.0, 0.0, 0.0], [1.0, 0.0, 0.0]), (-1.0, 1.0)), b],
        ));
    }
    for tilt in [1.2e-8_f64, 1e-6, 1e-4] {
        for angle in [2.0_f64, 20.0, 90.0] {
            let along: f64 = 1e-3;
            let lift = tilt.sin() * (1.0 - along.cos());
            pairs.push((
                format!("touching, tilt {tilt:e}, crossing {angle}°"),
                touching_circles(tilt, 6.5e-10 - lift, along, angle.to_radians()),
            ));
        }
    }
    for (b_over_a, tilt) in [(1e-3, 5e-7), (1e-2, 5e-8), (0.5, 0.3)] {
        let (s, c) = f64::sin_cos(tilt);
        pairs.push((
            format!("thin ellipse, b/a {b_over_a:e}, tilt {tilt:e}"),
            [
                (
                    ellipse(
                        [0.0, 0.0, 0.0],
                        [0.0, -s, c],
                        [1.0, 0.0, 0.0],
                        1.0,
                        b_over_a,
                    ),
                    (-PI, PI),
                ),
                (
                    circle([1.0, 0.0, 0.0], [0.0, 0.0, 1.0], 0.5),
                    (0.1, TAU - 0.1),
                ),
            ],
        ));
    }
    let unit = circle([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 1.0);
    for (gap, tilt) in [(2e-10, 1e-10), (7e-10, 5e-10), (3e-10, 6e-10)] {
        let (s, c) = f64::sin_cos(tilt);
        let r = 1.0 + gap;
        pairs.push((
            format!("near-concentric, gap {gap:e}, tilt {tilt:e}"),
            [
                (unit.clone(), (0.3, 2.9)),
                (circle([0.0, 0.0, 0.0], [0.0, -s, c], r), (0.5, 3.1)),
            ],
        ));
        pairs.push((
            format!("near-concentric ellipse, gap {gap:e}, tilt {tilt:e}"),
            [
                (unit.clone(), (0.3, 2.9)),
                (
                    ellipse([0.0, 0.0, 0.0], [0.0, -s, c], [1.0, 0.0, 0.0], r, r),
                    (0.5, 3.1),
                ),
            ],
        ));
    }
    let bad = every(&pairs, band());
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

fn sph(polar: f64, az: f64) -> Vec3<f64> {
    Vec3::new(polar.sin() * az.cos(), polar.sin() * az.sin(), polar.cos())
}

/// **A parallel tilted off the equator, clear of the equator's plane,
/// reads apart whatever its tilt reads** (the slim lune's second leg
/// against its equatorial arc). On a sphere of radius `8.7·10⁻⁴`, the
/// parallel about `p`, `off` from the pole, through a corner at polar
/// `0.75π`, lies about `6·10⁻⁴` below the equator's plane, a plain miss,
/// while its swing above that plane, `r·sin(off)`, is in the band's gap
/// at `off = 3·10⁻³` and `10⁻²`. Red where the swing routes before the
/// offset is read.
#[test]
fn a_parallel_clear_of_the_equators_plane_reads_apart() {
    let band = Band::new(1e-6, 1e-5).unwrap();
    let c = Point3::new(3.0, -2.0, 5.0);
    let r = 8.726e-4;
    let z = Vec3::new(0.0, 0.0, 1.0);
    let edge = Curve3::circle(c, z, geom_core::Size::fixture(r), Vec3::new(1.0, 0.0, 0.0));
    let edge_span = (1.0, 1.0 + 1f64.to_radians());
    let target = sph(0.75 * PI, 1.0);
    for off in [0.0, 1e-3, 3e-3, 1e-2] {
        let p = sph(off, 3.0);
        let (cos, sin) = (p.dot(target), p.cross(target).norm());
        let leg = Curve3::circle(
            c + p * (r * cos),
            p,
            geom_core::Size::fixture(r * sin),
            u_for(p),
        );
        let label = format!("off {off:e}");
        for (got, order) in [
            (
                pose(
                    &Span::new(&leg, (0.0, TAU)),
                    &Span::new(&edge, edge_span),
                    band,
                ),
                "leg first",
            ),
            (
                pose(
                    &Span::new(&edge, edge_span),
                    &Span::new(&leg, (0.0, TAU)),
                    band,
                ),
                "arc first",
            ),
        ] {
            assert!(matches!(got, Ok(Pose::Apart)), "{label}, {order}: {got:?}");
        }
        let m = read((&leg, (0.0, TAU)), (&edge, edge_span), band).unwrap();
        assert!(m.points.is_empty(), "{label}: {m:?}");
    }
}

/// **A great circle through a tiny cap crosses its rim twice, read in
/// either order** (the tiny cap's ray against its rim). The unit sphere's
/// rim at polar `10⁻⁴`, and a great circle through `p`, `off` from the
/// pole, along a tangent at `az`: its height above the rim's plane peaks
/// at about `4·10⁻⁹`, in the band's gap, while the rim crosses the great
/// circle's plane square to it. Red where the great circle, the conic
/// that comes first, is the one read across the other's plane.
#[test]
fn a_great_circle_crosses_a_tiny_rim_in_either_order() {
    let band = Band::new(1e-9, 1e-8).unwrap();
    let o = Point3::origin();
    let z = Vec3::new(0.0, 0.0, 1.0);
    let polar = 1e-4f64;
    let rim = Curve3::circle(
        o + z * polar.cos(),
        z,
        geom_core::Size::fixture(polar.sin()),
        Vec3::new(1.0, 0.0, 0.0),
    );
    for off in [5e-5, 2e-5] {
        let p = sph(off, 0.3);
        for az in [0.0f64, 1.0, 2.0] {
            let e1 = u_for(p);
            let t = e1 * az.cos() + p.cross(e1) * az.sin();
            let ray = Curve3::circle(o, p.cross(t).normalize(), geom_core::Size::fixture(1.0), p);
            let label = format!("off {off:e}, az {az}");
            let got = read((&ray, (0.0, TAU)), (&rim, (0.0, TAU)), band);
            let back = read((&rim, (0.0, TAU)), (&ray, (0.0, TAU)), band);
            for (m, order) in [(&got, "ray first"), (&back, "rim first")] {
                let m = m
                    .as_ref()
                    .unwrap_or_else(|e| panic!("{label}, {order}: {e:?}"));
                assert_eq!(m.points.len(), 2, "{label}, {order}: {m:?}");
                for q in &m.points {
                    let height = (q.point - o).norm() - 1.0;
                    let off_rim = (q.point.z - polar.cos()).abs();
                    assert!(
                        height.abs() <= 1e-9 && off_rim <= 1e-9,
                        "{label}, {order}: {q:?} lies off the sphere or the rim's plane"
                    );
                }
            }
            assert!(
                agree(
                    &label,
                    ((&ray, (0.0, TAU)), (&rim, (0.0, TAU))),
                    &got,
                    &back,
                    band
                )
                .is_none(),
                "{label}: orders differ"
            );
        }
    }
}

/// **A torus meridian meets a parallel near the tube's top circle once,
/// read in either order.** On the torus `R = 3`, `r = 1` about `ẑ`, the
/// meridian in `y = 0` and the parallel at `v = π/2 − δ`: the parallel's
/// plane is tangent to the meridian near its top, so the meridian's
/// height above it has a near-double root, while the parallel crosses
/// the meridian's plane square to it. Both orders read the parallel
/// across the meridian's plane and meet at `(R + r·cos v, 0, r·sin v)`.
#[test]
fn a_meridian_meets_a_parallel_by_the_tubes_top_once() {
    let (major, minor) = (3.0, 1.0);
    let meridian = circle([major, 0.0, 0.0], [0.0, 1.0, 0.0], minor);
    for delta in [1e-2, 1e-4, 1e-6, 0.0] {
        let v = PI / 2.0 - delta;
        let parallel = circle(
            [0.0, 0.0, minor * v.sin()],
            [0.0, 0.0, 1.0],
            major + minor * v.cos(),
        );
        let at = Point3::new(major + minor * v.cos(), 0.0, minor * v.sin());
        let label = format!("δ {delta:e}");
        let got = read((&meridian, (0.0, TAU)), (&parallel, (0.0, TAU)), band());
        let back = read((&parallel, (0.0, TAU)), (&meridian, (0.0, TAU)), band());
        for (m, order) in [(&got, "meridian first"), (&back, "parallel first")] {
            let m = m
                .as_ref()
                .unwrap_or_else(|e| panic!("{label}, {order}: {e:?}"));
            assert!(
                m.points.len() == 1 && (m.points[0].point - at).norm() <= 1e-9,
                "{label}, {order}: one meeting at {at:?}: {m:?}"
            );
        }
        assert!(
            agree(
                &label,
                ((&meridian, (0.0, TAU)), (&parallel, (0.0, TAU))),
                &got,
                &back,
                band()
            )
            .is_none(),
            "{label}: orders differ"
        );
    }
}

/// **A conic whose swing is in the gap beside a level conic reads one
/// answer in either order** (the review of PR 6492). A circle of radius
/// 0.4 in `z = 0`, and one of radius 0.02 tilted `7·10⁻⁹`, `6·10⁻¹⁰`
/// above it, `dx` along: the small circle's swing above the large one's
/// plane is `1.4·10⁻¹⁰`, zero; the large one's above the small one's is
/// `2.8·10⁻⁹`, in the gap. At `dx` 0.1 and 0.3 they miss by centimetres;
/// at 0.39 their least distance is `4.8·10⁻¹⁰`. Red where the first
/// conic's gap swing escalates before the second's zero swing is read.
#[test]
fn a_gap_swing_beside_a_level_conic_reads_one_answer_in_either_order() {
    for dx in [0.1, 0.3, 0.39] {
        let a = circle([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 0.4);
        let b = circle([dx, 0.0, 6e-10], [0.0, 7e-9f64.sin(), 7e-9f64.cos()], 0.02);
        let s = (0.0, TAU);
        let got = read((&a, s), (&b, s), band());
        let back = read((&b, s), (&a, s), band());
        assert!(
            got.is_ok(),
            "dx {dx}: a level conic beside a gap swing decides: {got:?}"
        );
        assert!(
            agree(&format!("dx {dx}"), ((&a, s), (&b, s)), &got, &back, band()).is_none(),
            "{got:?}\n{back:?}"
        );
    }
}

/// **A tied choice of the conic read across records no escalation**
/// (the review of PR 6492). Two equal great circles crossing
/// symmetrically, at `Interval`: the two `(A² − c₀²)/r²` tie, so their
/// difference straddles zero. The choice is between two sound readings,
/// taken off the log (ledger row F33); logged, it put
/// `EdgePairPose::Across` in the escalation record on every run.
#[test]
fn a_tied_across_choice_records_no_escalation() {
    use geom_core::{Interval, k_stats::Bracket};
    let i = |x: f64| Interval::from_bounds(x - 1e-15, x + 1e-15);
    let (s, c) = (0.25f64.sin(), 0.25f64.cos());
    let mk = |y: f64| {
        let n = Vec3::new(0.0, y, c);
        let u = u_for(n);
        Curve3::circle(
            Point3::new(i(0.3), i(-0.2), i(0.1)),
            Vec3::new(i(n.x), i(n.y), i(n.z)),
            geom_core::Size::fixture(i(1.0)),
            Vec3::new(i(u.x), i(u.y), i(u.z)),
        )
    };
    let (a, b) = (mk(s), mk(-s));
    let br = Bracket::open();
    let got = meet(
        &Span::new(&a, (i(0.1), i(6.0))),
        &Span::new(&b, (i(0.1), i(6.0))),
        band(),
    );
    let rec = br.finish();
    assert!(
        rec.escalations
            .iter()
            .all(|e| e.predicate() != EdgePairPose::Across.erased()),
        "the across choice recorded an escalation: {got:?}"
    );
}

/// A near-parallel, near-coplanar or near-tangent conic pair (the review
/// of PR 6492): a circle, and a circle or an ellipse whose plane is
/// tilted from 0 to `10⁻²` off the first's, set a zero, an escalation,
/// its swing or its swing and an escalation off the first's plane.
fn near_pair(rng: &mut fuzz::Rng, k: usize) -> (Curve3<f64>, Curve3<f64>, String) {
    let bd = band();
    let n = Vec3::new(
        rng.range(-1.0, 1.0),
        rng.range(-1.0, 1.0),
        rng.range(-1.0, 1.0),
    )
    .normalize();
    let ca = Point3::new(
        rng.range(-5.0, 5.0),
        rng.range(-5.0, 5.0),
        rng.range(-5.0, 5.0),
    );
    let ra = rng.log_uniform(1e-4, 3.0);
    let tilt = if k.is_multiple_of(3) {
        0.0
    } else {
        rng.log_uniform(1e-13, 1e-2)
    };
    let az = rng.range(0.0, TAU);
    let nb = {
        let (u, w) = (u_for(n), n.cross(u_for(n)));
        (n * tilt.cos() + (u * az.cos() + w * az.sin()) * tilt.sin()).normalize()
    };
    let scale = [
        bd.zero(),
        bd.escalate(),
        ra * tilt.sin(),
        ra * tilt.sin() + bd.escalate(),
    ][k % 4];
    let side = if rng.unit() < 0.5 { -1.0 } else { 1.0 };
    let h = scale * rng.range(0.5, 2.0) * side;
    let inplane =
        u_for(n) * rng.range(-2.0, 2.0) * ra + n.cross(u_for(n)) * rng.range(-2.0, 2.0) * ra;
    let cb = ca + n * h + inplane;
    let rb = rng.log_uniform(1e-4, 3.0);
    let a = circle(ca.to_array(), n.to_array(), ra);
    let b = if k % 5 == 1 {
        let minor = rb * rng.range(0.05, 0.95);
        ellipse(
            cb.to_array(),
            nb.to_array(),
            u_for(nb).to_array(),
            rb,
            minor,
        )
    } else {
        circle(cb.to_array(), nb.to_array(), rb)
    };
    (
        a,
        b,
        format!("draw {k}: ra {ra:e} rb {rb:e} tilt {tilt:e} h {h:e}"),
    )
}

/// **`meet` reads one answer in either order, over random near-parallel
/// conic pairs** (the review of PR 6492's fuzz): every draw read
/// `meet(a, b)` and `meet(b, a)` agrees ([`agree`]: both refuse, or one
/// answer with the roles swapped, parameters per side). A counterexample
/// search: the seed varies, `CAD_FUZZ_SEED` replays it, and the count
/// scales with `CAD_FUZZ_EFFORT`. It found 26 asymmetric draws of 600 on
/// the parent of PR 6492 and 3 on its first head, the swing read in
/// order.
#[test]
fn meet_reads_one_answer_in_either_order_over_random_near_parallel_pairs() {
    let mut rng = fuzz::start("curve_pair order symmetry");
    let bd = band();
    let (sa, sb) = ((0.2, 5.9), (0.4, 6.1));
    let mut bad = Vec::new();
    for k in 0..fuzz::scaled(600) {
        let (a, b, label) = near_pair(&mut rng, k);
        let got = read((&a, sa), (&b, sb), bd);
        let back = read((&b, sb), (&a, sa), bd);
        if let Some(why) = agree(&label, ((&a, sa), (&b, sb)), &got, &back, bd) {
            bad.push(why);
        }
    }
    assert!(
        bad.is_empty(),
        "{} asymmetric draws ({}):\n{}",
        bad.len(),
        fuzz::replay(),
        bad.iter().take(6).cloned().collect::<Vec<_>>().join("\n")
    );
}

/// **A level conic's offset at the screen's flip is no contradiction**
/// (the delta review of PR 6492). A circle 250 m out and a small circle
/// tilted `2·10⁻⁸` beside it, its centre a few ulps either side of the
/// height where the parallel screen's margin flips: the screen and the
/// level conic's offset read one margin, so neither can read clear where
/// the other did not. Red where the two were spelled apart and their
/// rounding disagreement was raised as `MeetFault::Contradiction`.
#[test]
fn a_level_conics_offset_at_the_screens_flip_is_no_contradiction() {
    let t = 2e-8f64;
    let a = circle([-250.0, 0.0, 0.0], [0.0, 0.0, 1.0], 0.4);
    let h0 = 1.0400888888962435e-8f64;
    for d in -2i64..=2 {
        let h = f64::from_bits(h0.to_bits().wrapping_add_signed(d));
        let b = circle([-249.6, 0.0, h], [0.0, t.sin(), t.cos()], 0.02);
        let s = (0.0, TAU);
        for got in [
            read((&a, s), (&b, s), band()),
            read((&b, s), (&a, s), band()),
        ] {
            assert!(
                !matches!(&got, Err(e) if matches!(e.fault, MeetFault::Contradiction { .. })),
                "h {h:e}: {got:?}"
            );
        }
    }
}

/// The band-turn needle's two rim edges at 3° (`sweep`'s
/// `the_needle_builds_then_refuses_at_the_turn_as_it_flattens`), at
/// their exact bits: a long thin ellipse and a near-circle meeting at a
/// shared end with one tangent, each span with its carrier.
fn needle_pair() -> Pair {
    let conic = |o: [f64; 3], n: [f64; 3], u: [f64; 3], a: f64, b: f64| {
        Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(
                Point3::from_array(o),
                Vec3::from_array(n),
                Vec3::from_array(u),
            ),
            geom_core::Size::fixture(a),
            geom_core::Size::fixture(b),
        ))
    };
    let long = conic(
        [-2.133_335_936_086_264_3, 0.161_803_398_874_989_5, 0.1],
        [
            0.046_823_529_297_233_94,
            0.893_446_162_722_366_2,
            -0.446_723_081_361_183_16,
        ],
        [
            -0.998_903_177_041_774_8,
            0.041_880_237_782_027_22,
            -0.020_940_118_891_013_61,
        ],
        2.135_678_397_183_687_2,
        0.1,
    );
    let round = conic(
        [0.002_342_461_097_416_876_3, 0.161_803_398_874_989_5, 0.1],
        [
            -0.999_657_324_975_557_4,
            0.026_176_948_307_873_26,
            8.882_394_871_458_447e-17,
        ],
        [
            -0.026_176_948_307_873_26,
            -0.999_657_324_975_557_4,
            -3.392_049_750_087_985_2e-15,
        ],
        0.100_034_279_249_086_81,
        0.1,
    );
    [
        (long, (-PI, -3.141_044_317_251_385)),
        (round, (-1.570_796_326_794_893, 0.463_099_272_662_401_64)),
    ]
}

/// The band the needle refused at: `ε = 10⁻¹²`.
fn needle_band() -> Band {
    Band::new(1e-12, 1e-11).unwrap()
}

/// **Two conics tangent at a shared end meet once, in either order**: the
/// needle's pair. Each lies tangent to the other's plane at the shared
/// vertex, so both across scores are zero but for rounding and either
/// conic may be read across. Read across the long ellipse's plane, the
/// near-circle's height stays under the zero band while the two separate
/// in that plane, so the window certifies the touch only on the level
/// read locally: red where the level is read from its global harmonics,
/// whose rounding charge there is about the band's zero, and the root goes
/// to a polish against parallel tangents (`Unsettled::Meter`).
#[test]
fn conics_tangent_at_a_shared_end_meet_once_in_either_order() {
    let [(a, sa), (b, sb)] = needle_pair();
    let at = needle_band();
    let (got, back) = (read((&a, sa), (&b, sb), at), read((&b, sb), (&a, sa), at));
    for (order, r) in [("long first", &got), ("round first", &back)] {
        let met = r
            .as_ref()
            .unwrap_or_else(|e| panic!("{order}: the tangent pair refused: {e:?}"));
        assert!(
            met.shared.is_none() && met.points.len() == 1,
            "{order}: one meeting, at the shared vertex: {met:?}"
        );
        let m = &met.points[0];
        assert!(
            matches!(m.on_a, Hit::End(_)) && matches!(m.on_b, Hit::End(_)),
            "{order}: the meeting is both spans' end: {m:?}"
        );
    }
    assert_eq!(agree("needle", ((&a, sa), (&b, sb)), &got, &back, at), None);
}

/// `v` turned by `t` about the unit `k`.
fn turned(v: Vec3<f64>, k: Vec3<f64>, t: f64) -> Vec3<f64> {
    let (s, c) = t.sin_cos();
    v * c + k.cross(v) * s + k * (k.dot(v) * (1.0 - c))
}

/// `c`, a circle or an ellipse, turned by `t` about the line through `at`
/// along the unit `k`; its parameters keep their points.
fn spun(c: &Curve3<f64>, at: Point3<f64>, k: Vec3<f64>, t: f64) -> Curve3<f64> {
    let k_ = c.conic().unwrap();
    let f = k_.frame();
    let origin = at + turned(f.origin() - at, k, t);
    let (axis, u) = (turned(f.axis(), k, t), turned(f.u_ref(), k, t));
    match c {
        Curve3::Circle(_) => {
            Curve3::circle(origin, axis, geom_core::Size::fixture(k_.semi_axes().0), u)
        }
        _ => {
            let (a, b) = k_.semi_axes();
            Curve3::Ellipse(geom::Ellipse::new(
                geom::Frame::new(origin, axis, u),
                geom_core::Size::fixture(a),
                geom_core::Size::fixture(b),
            ))
        }
    }
}

/// **The needle spun about its shared end reads one answer in either
/// order** (the review of PR 6525). The pair turned whole about the end,
/// about each axis and the shared tangent, at three angles: each pose
/// stays tangent but for rounding, and decides one meeting, the same in
/// both orders. And the near-circle alone turned about the tangent, the
/// long ellipse's normal and their cross, by up to `10⁻⁴` either way: the
/// end stays shared ([`span_gap`] in the zero band), and each pose reads
/// one meeting in both orders. Turned about the cross by `±10⁻⁵`, the
/// near-circle's height above the long ellipse's plane dips into the
/// band's gap: red where an extreme of a height in the gap escalates
/// rather than placing a touch for its window. Turned about the normal by
/// `−10⁻⁴`, the long ellipse's plane root lies beside the near-circle's
/// carrier past its span, within the band's gap of it: red where an arc
/// no ring bounds is read off the other carrier only, not its span.
#[test]
fn the_needle_spun_about_its_shared_end_reads_one_answer_in_either_order() {
    let [(a, sa), (b, sb)] = needle_pair();
    let at = needle_band();
    let vertex = a.eval(sa.1);
    let (_, tangent) = a.conic().unwrap().jet_at(sa.1);
    let tangent = tangent.normalize();
    let normal = a.conic().unwrap().frame().axis();
    let mut bad = Vec::new();
    let whole = [
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
        tangent,
    ];
    for (n, k) in whole.iter().enumerate() {
        for t in [0.3, 1.1, 2.5] {
            let (a, b) = (spun(&a, vertex, *k, t), spun(&b, vertex, *k, t));
            let (got, back) = (read((&a, sa), (&b, sb), at), read((&b, sb), (&a, sa), at));
            let label = format!("whole about axis {n} by {t}");
            if !matches!(&got, Ok(m) if m.points.len() == 1) {
                bad.push(format!("{label}: not one meeting: {got:?}"));
            }
            bad.extend(agree(&label, ((&a, sa), (&b, sb)), &got, &back, at));
        }
    }
    for (n, k) in [tangent, normal, tangent.cross(normal).normalize()]
        .iter()
        .enumerate()
    {
        for t in [
            1e-12, -1e-12, 1e-10, -1e-10, 1e-8, -1e-8, 1e-7, -1e-7, 1e-6, -1e-6, 1e-5, -1e-5, 1e-4,
            -1e-4,
        ] {
            let b = spun(&b, vertex, *k, t);
            let label = format!("round about axis {n} by {t:e}");
            let gap = span_gap(&a, sa, &b, sb);
            if gap > at.zero() {
                bad.push(format!("{label}: the end parts by {gap:e}"));
            }
            let (got, back) = (read((&a, sa), (&b, sb), at), read((&b, sb), (&a, sa), at));
            for (order, r) in [("first first", &got), ("second first", &back)] {
                if !matches!(r, Ok(m) if m.points.len() == 1) {
                    bad.push(format!("{label}, {order}: not one meeting: {r:?}"));
                }
            }
            bad.extend(agree(&label, ((&a, sa), (&b, sb)), &got, &back, at));
        }
    }
    assert!(bad.is_empty(), "{} poses:\n{}", bad.len(), bad.join("\n"));
}

/// The needle with its near-circle turned about the long ellipse's far
/// vertex, `3.2·10⁻⁷` off the shared end, by `t` about the vertex's
/// `(tangent, cross, normal)` axis that `about` names: past the band's
/// escalation apart by the oracle ([`span_gap`]), it reads no meeting in
/// both orders. `on` has each arc run on for 5 rad from the shared end, so
/// that neither span's cover parts the two and the pose's window reads
/// them.
fn the_tilted_needle_reads_no_meeting(about: usize, t: f64, on: bool) {
    let [(a, mut sa), (b, mut sb)] = needle_pair();
    let at = needle_band();
    let vertex = a.eval(sa.0);
    let (_, tangent) = a.conic().unwrap().jet_at(sa.0);
    let tangent = tangent.normalize();
    let normal = a.conic().unwrap().frame().axis();
    let cross = tangent.cross(normal).normalize();
    let b = spun(&b, vertex, [tangent, cross, normal][about], t);
    if on {
        (sa.1, sb.1) = (sa.0 + 5.0, sb.0 + 5.0);
    }
    assert_eq!(
        left_by_the_stage((&a, sa), (&b, sb), at),
        on,
        "whether the window reads them"
    );
    let gap = span_gap(&a, sa, &b, sb);
    assert!(
        gap > at.escalate(),
        "the oracle's gap {gap:e} is not past the band"
    );
    for (order, r) in [
        ("first first", read((&a, sa), (&b, sb), at)),
        ("second first", read((&b, sb), (&a, sa), at)),
    ] {
        assert!(
            matches!(&r, Ok(m) if m.points.is_empty()),
            "{order}: not apart: {r:?}"
        );
    }
}

/// **A plane root with no meeting found is read through its window**
/// (`pose`'s module docs, "A crossing of the other's plane"). The tilted
/// needle ([`the_tilted_needle_reads_no_meeting`]) parts its shared end by
/// about `5.5·10⁻⁵` per radian, and the near-circle's plane root, beside
/// no found meeting, reads off past the escalation throughout its window.
/// Red where a window with no ring is not read, and the root goes to a
/// polish whose basin the near-parallel tangents leave unproved.
#[test]
fn the_needle_tilted_about_its_tangent_reads_no_meeting_where_the_window_is_off() {
    the_tilted_needle_reads_no_meeting(0, -1e-4, true);
}

/// The same, turned about the cross direction by `10⁻⁶`.
#[test]
fn the_needle_tilted_about_its_cross_reads_no_meeting_where_the_window_is_off() {
    the_tilted_needle_reads_no_meeting(1, -1e-6, true);
}

/// The same, turned about the cross direction by `10⁻⁵`.
#[test]
fn the_needle_tilted_further_about_its_cross_reads_no_meeting_where_the_window_is_off() {
    the_tilted_needle_reads_no_meeting(1, -1e-5, true);
}

/// **The needle turned about its normal is apart on its spans alone**: by
/// `10⁻⁶`, the long ellipse's arc passes within the band's gap of the
/// near-circle's carrier past its span ([`span_gap`] against the whole
/// carrier, `2.5·10⁻¹²`), and the spans' covers part.
#[test]
fn the_needle_turned_about_its_normal_reads_no_meeting_on_its_spans() {
    the_tilted_needle_reads_no_meeting(2, 1e-6, false);
}

/// **A near-miss in the band's gap, beside no found meeting, escalates**
/// (`pose`'s module docs, "A crossing of the other's plane"). Two unit
/// circles cross each other's planes square on, `d` apart where each
/// passes the other ([`span_gap`]). No meeting is found, so each plane
/// root's window has no ring, and it reads off only past the band's
/// escalation: within the zero band one meeting, in the gap an
/// escalation, past it none, in both orders and over arcs and whole
/// turns. Red where a window with no ring reads off past the zero band,
/// which decides the gap's poses apart.
#[test]
fn a_near_miss_in_the_gap_beside_no_meeting_escalates() {
    let at = needle_band();
    let mut bad = Vec::new();
    for d in [0.0, 5e-13, 3e-12, 5e-12, 8e-12, 2e-11, 1e-10] {
        let a = Curve3::circle(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            geom_core::Size::fixture(1.0),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let b = Curve3::circle(
            Point3::new(2.0 + d, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            geom_core::Size::fixture(1.0),
            Vec3::new(-1.0, 0.0, 0.0),
        );
        for (sa, sb) in [((-0.5, 0.5), (-0.5, 0.5)), ((-PI, PI), (-PI, PI))] {
            let gap = span_gap(&a, sa, &b, sb);
            let label = format!("d {d:e} over {sa:?}, gap {gap:e}");
            for (order, r) in [
                ("first first", read((&a, sa), (&b, sb), at)),
                ("second first", read((&b, sb), (&a, sa), at)),
            ] {
                let ok = if gap <= at.zero() {
                    matches!(&r, Ok(m) if m.points.len() == 1)
                } else if gap <= at.escalate() {
                    matches!(&r, Err(e) if matches!(e.fault, MeetFault::Escalated(_)))
                } else {
                    matches!(&r, Ok(m) if m.points.is_empty())
                };
                if !ok {
                    bad.push(format!("{label}, {order}: {r:?}"));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{} poses:\n{}", bad.len(), bad.join("\n"));
}

/// **The least of `f` over `(lo, hi)`**, by an oracle that shares no
/// code with the reader: a grid of 400 pieces, then 90 golden-section
/// steps about the grid's least. On the poses read here the least lies in
/// one valley of each grid piece, and it is read to far below the band.
/// Over a whole turn the domain's ends name one point, so the least's
/// bracket runs a piece either side of it across the seam.
fn oracle_least(f: &dyn Fn(f64) -> f64, (lo, hi): (f64, f64)) -> f64 {
    let n = 400;
    let step = (hi - lo) / f64::from(n);
    let at = |i: u32| lo + step * f64::from(i);
    let best = (0..=n)
        .min_by(|&i, &j| f(at(i)).total_cmp(&f(at(j))))
        .unwrap();
    let (mut l, mut h) = if (hi - lo - TAU).abs() < 1e-12 {
        (at(best) - step, at(best) + step)
    } else {
        (
            at(best.saturating_sub(1)).max(lo),
            (at(best) + step).min(hi),
        )
    };
    let g = 0.5 * (5f64.sqrt() - 1.0);
    for _ in 0..90 {
        let (x1, x2) = (h - g * (h - l), l + g * (h - l));
        if f(x1) <= f(x2) {
            h = x2;
        } else {
            l = x1;
        }
    }
    f(0.5 * (l + h)).min(f(at(best)))
}

/// **The oracle reads a least at a whole turn's seam.** Points of the
/// unit circle at angles within a grid piece of `±π` (the domain's two
/// ends, one point): each is on the circle, and the oracle reads it so.
/// Red where the least's bracket is clamped at the seam, which reads such
/// a point up to `8·10⁻³` off.
#[test]
fn the_oracle_reads_a_least_across_a_whole_turns_seam() {
    let c = Curve3::circle(
        Point3::origin(),
        Vec3::unit_z(),
        geom_core::Size::fixture(1.0),
        Vec3::unit_x(),
    );
    for theta in [4.6e-3 - PI, 1.6e-3 - PI, PI - 1e-3, PI, -PI, PI - 1.16e-2] {
        let gap = point_gap(c.eval(theta), &c, (-PI, PI));
        assert!(gap < 1e-12, "angle {theta}: read {gap:e} off the circle");
    }
}

/// **`p`'s least distance from the span `sb` of `b`** ([`oracle_least`]).
pub(super) fn point_gap(p: Point3<f64>, b: &Curve3<f64>, sb: (f64, f64)) -> f64 {
    oracle_least(&|t: f64| (p - b.eval(t)).norm(), sb)
}

/// **The least distance between two spans** ([`oracle_least`], inner and
/// outer).
pub(super) fn span_gap(a: &Curve3<f64>, sa: (f64, f64), b: &Curve3<f64>, sb: (f64, f64)) -> f64 {
    oracle_least(&|s: f64| point_gap(a.eval(s), b, sb), sa)
}

/// A conic through `at` with unit tangent `t` there at its parameter
/// `theta`, in the plane through `t` with unit normal `n` (square to
/// `t`), semi-axes `(a, b)`, a circle where they are equal.
fn through(
    at: Point3<f64>,
    t: Vec3<f64>,
    n: Vec3<f64>,
    (a, b): (f64, f64),
    theta: f64,
) -> Curve3<f64> {
    // The tangent's direction in the frame `(û, v̂)`, `(−a·sin θ, b·cos θ)`,
    // turned onto `t`: `û = cos φ·t + sin φ·(n̂ × t)`, `φ = −atan2(τ_y, τ_x)`.
    let phi = -(b * theta.cos()).atan2(-a * theta.sin());
    let e2 = n.cross(t);
    let u = t * phi.cos() + e2 * phi.sin();
    let v = n.cross(u);
    let origin = at - (u * (a * theta.cos()) + v * (b * theta.sin()));
    if a == b {
        Curve3::circle(origin, n, geom_core::Size::fixture(a), u)
    } else {
        Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(origin, n, u),
            geom_core::Size::fixture(a),
            geom_core::Size::fixture(b),
        ))
    }
}

/// **Two conics tangent at a shared end read one answer in either order,
/// over random draws** (the delta review of PR 6525): a point and a
/// tangent, and two conics through it with that tangent, mostly thin
/// ellipses (aspect `10⁻²` to `0.3`), where the global forms condition
/// worst, each at a vertex there, the second's plane turned from the first's by
/// a dihedral of `0.02` to `1.5` rad either way about the tangent, each
/// span ending at the point and running `0.2` to `2` rad on either side.
/// Every draw agrees in both orders ([`agree`]). A counterexample search:
/// the seed varies, `CAD_FUZZ_SEED` replays it, the count scales with
/// `CAD_FUZZ_EFFORT`. Red on main, whose window reads the height and the
/// level from charged global harmonics.
#[test]
fn conics_tangent_at_a_shared_end_read_one_answer_in_either_order() {
    let mut rng = fuzz::start("curve_pair tangent-end order symmetry");
    let at = needle_band();
    let mut bad = Vec::new();
    for k in 0..fuzz::scaled(600) {
        let p = Point3::new(
            rng.range(-5.0, 5.0),
            rng.range(-5.0, 5.0),
            rng.range(-5.0, 5.0),
        );
        let t = Vec3::new(
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
        )
        .normalize();
        let first = turned(u_for(t), t, rng.range(0.0, TAU));
        let side = |rng: &mut fuzz::Rng, n: Vec3<f64>| {
            let a = rng.log_uniform(1e-2, 5.0);
            let b = if rng.unit() < 0.15 {
                a
            } else {
                a * rng.log_uniform(1e-2, 0.3)
            };
            let theta = core::f64::consts::FRAC_PI_2 * [0.0, 1.0, 2.0, 3.0][rng.below(4)];
            let run = rng.range(0.2, 2.0);
            let span = if rng.unit() < 0.5 {
                (theta, theta + run)
            } else {
                (theta - run, theta)
            };
            (through(p, t, n, (a, b), theta), span)
        };
        let sign = if rng.unit() < 0.5 { -1.0 } else { 1.0 };
        let second = turned(first, t, sign * rng.range(0.02, 1.5));
        let ((a, sa), (b, sb)) = (side(&mut rng, first), side(&mut rng, second));
        let (got, back) = (read((&a, sa), (&b, sb), at), read((&b, sb), (&a, sa), at));
        bad.extend(agree(
            &format!("draw {k}: {a:?} {sa:?} / {b:?} {sb:?}"),
            ((&a, sa), (&b, sb)),
            &got,
            &back,
            at,
        ));
    }
    assert!(
        bad.is_empty(),
        "{} asymmetric draws ({}):\n{}",
        bad.len(),
        fuzz::replay(),
        bad.iter().take(4).cloned().collect::<Vec<_>>().join("\n")
    );
}

/// **The leaning prism's rim pair meets once, in either order** (`sweep`'s
/// `leaning_prisms_build_at_the_oracle_over_leans_radii_and_scales`, lean
/// `−2`, scale `100`, `r = 0.05`): an ellipse `7.07 × 5` and a circle of
/// radius 5, about 180 m out, tangent at a shared end. The height's split
/// double root sits beside the joint, where the curves lie about `10⁻¹²`
/// apart. Red where the height is read from its global harmonic with its
/// rounding charged, about `7.5·10⁻¹³` at that size: no piece there reads.
#[test]
fn the_leaning_rims_tangent_at_a_shared_end_meet_once_in_either_order() {
    let a = Curve3::Ellipse(geom::Ellipse::new(
        geom::Frame::new(
            Point3::new(-178.819_660_112_501_03, -5.0, 95.0),
            Vec3::new(0.707_106_781_186_547_5, 0.707_106_781_186_547_5, 0.0),
            Vec3::new(-0.707_106_781_186_547_5, 0.707_106_781_186_547_5, 0.0),
        ),
        geom_core::Size::fixture(7.071_067_811_865_475),
        geom_core::Size::fixture(5.0),
    ));
    let b = Curve3::circle(
        Point3::new(-178.819_660_112_501_03, 0.0, 95.0),
        Vec3::new(0.0, 1.0, 0.0),
        geom_core::Size::fixture(5.0),
        Vec3::new(0.0, 0.0, 1.0),
    );
    let (sa, sb) = (
        (0.0, core::f64::consts::FRAC_PI_2),
        (-2.677_945_044_588_985_6, -core::f64::consts::FRAC_PI_2),
    );
    let at = needle_band();
    let (got, back) = (read((&a, sa), (&b, sb), at), read((&b, sb), (&a, sa), at));
    for (order, r) in [("ellipse first", &got), ("circle first", &back)] {
        let met = r
            .as_ref()
            .unwrap_or_else(|e| panic!("{order}: refused: {e:?}"));
        assert!(
            met.points.len() == 1
                && matches!(met.points[0].on_a, Hit::End(_))
                && matches!(met.points[0].on_b, Hit::End(_)),
            "{order}: one meeting, at both ends: {met:?}"
        );
    }
    assert_eq!(agree("lean", ((&a, sa), (&b, sb)), &got, &back, at), None);
}

/// **Two thin ellipses tangent at a shared vertex meet once, in either
/// order, on the level's local distance bounds** (the delta review of PR
/// 6525): a `0.076 × 0.00084` ellipse and a `4.3 × 0.044` one, tangent at
/// a vertex of each, their planes `0.6` rad apart, drawn by
/// `conics_tangent_at_a_shared_end_read_one_answer_in_either_order`'s
/// distribution. The window certifies the touch only on the distance
/// read from the level about the piece (`pose/window.rs`'s module docs,
/// (ii)): red where it is read from the aspect-loose `min(s/4, |F|·s/4)`,
/// `L·|F|` and `2/s`, under which both orders refuse.
#[test]
fn thin_ellipses_tangent_at_a_vertex_meet_once_on_the_local_distance() {
    let conic = |o: [f64; 3], n: [f64; 3], u: [f64; 3], a: f64, b: f64| {
        Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(
                Point3::from_array(o),
                Vec3::from_array(n),
                Vec3::from_array(u),
            ),
            geom_core::Size::fixture(a),
            geom_core::Size::fixture(b),
        ))
    };
    let small = conic(
        [
            4.717_912_550_991_345,
            -2.907_960_429_714_728_3,
            0.455_041_441_764_935_33,
        ],
        [
            -0.082_781_960_611_789_29,
            0.358_688_400_469_050_1,
            0.929_779_424_576_723_2,
        ],
        [
            0.377_111_084_287_549_4,
            -0.852_328_648_659_503_8,
            0.362_385_298_793_608_8,
        ],
        0.075_900_634_221_288_83,
        0.000_843_975_271_177_740_3,
    );
    let long = conic(
        [
            4.679_073_533_594_219,
            -2.919_151_304_306_684,
            0.469_137_821_949_282,
        ],
        [
            0.180_886_085_800_300_24,
            0.451_518_871_247_417_1,
            0.873_733_902_782_366,
        ],
        [
            -0.377_111_084_287_549_3,
            0.852_328_648_659_503_8,
            -0.362_385_298_793_608_8,
        ],
        4.298_730_346_566_598_5,
        0.043_615_705_863_640_66,
    );
    let (sa, sb) = (
        (core::f64::consts::FRAC_PI_2, 2.684_359_882_752_261),
        (4.712_388_980_384_69, 6.042_335_173_435_584),
    );
    let at = needle_band();
    let (got, back) = (
        read((&small, sa), (&long, sb), at),
        read((&long, sb), (&small, sa), at),
    );
    for (order, r) in [("small first", &got), ("long first", &back)] {
        let met = r
            .as_ref()
            .unwrap_or_else(|e| panic!("{order}: refused: {e:?}"));
        assert!(
            met.points.len() == 1
                && matches!(met.points[0].on_a, Hit::End(_))
                && matches!(met.points[0].on_b, Hit::End(_)),
            "{order}: one meeting, at both ends: {met:?}"
        );
    }
    assert_eq!(
        agree("thin", ((&small, sa), (&long, sb)), &got, &back, at),
        None
    );
}

/// **A height's extreme in the band's gap, beside no meeting, reads
/// apart.** The near-circle turned about the cross by `±10⁻⁵`, its height
/// above the long ellipse's plane dipping into the band's gap, then moved
/// along the line the two planes share by `10⁻⁶` to `10⁻³` either way,
/// wherever the spans part past the band ([`span_gap`]): each height above
/// the other's plane is unchanged, so the near-circle is still the one
/// read across. The touch it places reads off throughout its window: no
/// meeting, in both orders. Red where an extreme of a height in the gap
/// escalates, or where a piece of the window whose distance grows away
/// from its near end is not read off by that end: turned `10⁻⁵` and moved
/// `10⁻⁶` (`1.9·10⁻¹²` past the escalation), or moved `10⁻⁵` with the
/// foot inside the long ellipse's span. Moved less, at turned `−10⁻⁵` by
/// `10⁻⁶` or at either tilt by `3·10⁻⁷`, the spans part within the band's
/// gap, and each pose escalates in both orders: the near-miss is the band's
/// question, which no reading of the window may decide apart. Its window
/// holds a piece about the near-miss that neither recedes nor reads off,
/// so the pin holds the outcome, not a particular reading.
#[test]
fn a_heights_extreme_in_the_gap_beside_no_meeting_reads_apart() {
    let [(a, sa), (b0, sb)] = needle_pair();
    let at = needle_band();
    let vertex = a.eval(sa.1);
    let (_, tangent) = a.conic().unwrap().jet_at(sa.1);
    let tangent = tangent.normalize();
    let normal = a.conic().unwrap().frame().axis();
    let cross = tangent.cross(normal).normalize();
    let posed = |t: f64, d: f64| {
        let turned = spun(&b0, vertex, cross, t);
        let shared = normal
            .cross(turned.conic().unwrap().frame().axis())
            .normalize();
        let b = turned.translated(shared * d).unwrap();
        let gap = span_gap(&a, sa, &b, sb);
        (b, gap, format!("turned {t:e}, moved {d:e}, gap {gap:e}"))
    };
    let both = |b: &Curve3<f64>| {
        [
            ("first first", read((&a, sa), (b, sb), at)),
            ("second first", read((b, sb), (&a, sa), at)),
        ]
    };
    let mut bad = Vec::new();
    let far = [-1e-6, 3e-6, 1e-5, -1e-5, 1e-4, -1e-4, 1e-3, -1e-3];
    for (t, near) in [(1e-5, &[1e-6][..]), (-1e-5, &[][..])] {
        for &d in near.iter().chain(&far) {
            let (b, gap, label) = posed(t, d);
            if gap <= at.escalate() {
                bad.push(format!("{label}: the oracle's gap is not past the band"));
            }
            for (order, r) in both(&b) {
                if !matches!(&r, Ok(m) if m.points.is_empty()) {
                    bad.push(format!("{label}, {order}: not apart: {r:?}"));
                }
            }
        }
    }
    // In the band's gap the near-miss is the band's question: it
    // escalates, in both orders, rather than reading apart.
    for (t, d) in [(-1e-5, 1e-6), (1e-5, 3e-7), (-1e-5, 3e-7)] {
        let (b, gap, label) = posed(t, d);
        if gap <= at.zero() || gap > at.escalate() {
            bad.push(format!(
                "{label}: the oracle's gap is not in the band's gap"
            ));
        }
        for (order, r) in both(&b) {
            if !matches!(&r, Err(e) if matches!(e.fault, MeetFault::Escalated(_))) {
                bad.push(format!("{label}, {order}: not escalated: {r:?}"));
            }
        }
    }
    assert!(bad.is_empty(), "{} poses:\n{}", bad.len(), bad.join("\n"));
}

/// **The needle tilted on a half-decade grid reads its oracle's answer in
/// either order.** The near-circle turned about the shared end and about
/// the long ellipse's far vertex, about the tangent there, the long
/// ellipse's normal and their cross, by `±10⁻⁸` to `±3.2·10⁻⁴` at
/// half-decade steps: where [`span_gap`] is in the zero band the pose
/// reads one meeting, past the escalation none, in both orders; in the
/// band's gap either a refusal or an answer is the band's. Red where the
/// window reads an arc against the other carrier past its span, or a
/// height's extreme in the gap escalates.
#[test]
fn the_needle_tilted_on_a_half_decade_grid_reads_its_oracle_in_either_order() {
    let [(a, sa), (b0, sb)] = needle_pair();
    let at = needle_band();
    let tilts: Vec<f64> = (0..10)
        .flat_map(|i| {
            let m = 1e-8 * 10f64.powf(f64::from(i) / 2.0);
            [m, -m]
        })
        .collect();
    let mut bad = Vec::new();
    for (end, pivot) in [("shared end", sa.1), ("far vertex", sa.0)] {
        let vertex = a.eval(pivot);
        let (_, tangent) = a.conic().unwrap().jet_at(pivot);
        let tangent = tangent.normalize();
        let normal = a.conic().unwrap().frame().axis();
        for (n, k) in [tangent, normal, tangent.cross(normal).normalize()]
            .iter()
            .enumerate()
        {
            for &t in &tilts {
                let b = spun(&b0, vertex, *k, t);
                let gap = span_gap(&a, sa, &b, sb);
                let want = if gap <= at.zero() {
                    Some(1)
                } else if gap > at.escalate() {
                    Some(0)
                } else {
                    None
                };
                let Some(want) = want else { continue };
                for (order, r) in [
                    ("first first", read((&a, sa), (&b, sb), at)),
                    ("second first", read((&b, sb), (&a, sa), at)),
                ] {
                    if r.as_ref().ok().map(|m| m.points.len()) != Some(want) {
                        bad.push(format!(
                            "{end}, axis {n} by {t:e}, gap {gap:e}, {order}: want {want}: {r:?}"
                        ));
                    }
                }
            }
        }
    }
    assert!(bad.is_empty(), "{} poses:\n{}", bad.len(), bad.join("\n"));
}

/// **A long thin ellipse and a small circle touching at its major vertex
/// meet once, in either order, read on the level about the piece**: a
/// `100 × 1` ellipse and a unit circle outside its vertex, at the origin
/// and moved `10²` along `(1, −0.7, 0.3)`, at the needle band. Red where the
/// circle's distance is read from the ellipse's harmonics posed about the
/// circle's centre: their rounding charge, `ε·((|w| + a + b)² + r²)` with
/// `|w| ≈ 10²`, is past the zero band per metre of the unit radius, and
/// every piece about the touch refuses (`EdgePairPose::CoplanarSubSide`).
#[test]
fn a_thin_ellipse_and_a_small_circle_touching_at_its_vertex_meet_once() {
    let at = needle_band();
    let (a, b) = (100.0, 1.0);
    for off in [0.0, 1e2] {
        let o = Point3::new(off, -0.7 * off, 0.3 * off);
        let normal = Vec3::new(0.0, 0.0, 1.0);
        let e = Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(o, normal, Vec3::new(1.0, 0.0, 0.0)),
            geom_core::Size::fixture(a),
            geom_core::Size::fixture(b),
        ));
        let c = Curve3::circle(
            o + Vec3::new(a + 1.0, 0.0, 0.0),
            normal,
            geom_core::Size::fixture(1.0),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let (se, sc) = ((-0.5, 0.5), (PI - 1.0, PI + 1.0));
        let (got, back) = (read((&e, se), (&c, sc), at), read((&c, sc), (&e, se), at));
        for (order, r) in [("ellipse first", &got), ("circle first", &back)] {
            let met = r
                .as_ref()
                .unwrap_or_else(|e| panic!("moved {off}, {order}: refused: {e:?}"));
            assert!(
                met.shared.is_none()
                    && met.points.len() == 1
                    && (met.points[0].point - (o + Vec3::new(a, 0.0, 0.0))).norm() < 1e-6,
                "moved {off}, {order}: one meeting, at the vertex: {met:?}"
            );
        }
        assert_eq!(
            agree(
                &format!("moved {off}"),
                ((&e, se), (&c, sc)),
                &got,
                &back,
                at
            ),
            None
        );
    }
}

/// **The needle read far from the origin reads as at it.** The near-circle
/// turned about the shared end, about the tangent, the long ellipse's
/// normal and their cross, by up to `10⁻⁴` either way, and about the far
/// vertex's tangent by `3.2·10⁻⁵`, the pair then moved by `10²` and `10³`
/// along `(1, −0.7, 0.3)`: each pose reads what it reads at the origin, in
/// both orders. Red where the pose's readings are charged with a rounding
/// that grows with distance from the origin: the far vertex's pose, apart
/// at the origin, then refuses at both distances.
#[test]
fn the_needle_far_from_the_origin_reads_as_at_it() {
    let [(a0, sa), (b0, sb)] = needle_pair();
    let at = needle_band();
    let vertex = a0.eval(sa.1);
    let (_, tangent) = a0.conic().unwrap().jet_at(sa.1);
    let tangent = tangent.normalize();
    let normal = a0.conic().unwrap().frame().axis();
    let count = |r: &Read| r.as_ref().map(|m| m.points.len()).ok();
    let far = a0.eval(sa.0);
    let (_, far_tangent) = a0.conic().unwrap().jet_at(sa.0);
    let mut poses = vec![(
        String::from("far vertex, tangent"),
        far,
        far_tangent.normalize(),
        3.162_277_660_168_379_5e-5,
    )];
    for (n, k) in [tangent, normal, tangent.cross(normal).normalize()]
        .iter()
        .enumerate()
    {
        for t in [0.0, 1e-8, -1e-8, 1e-6, -1e-6, 1e-5, -1e-5, 1e-4, -1e-4] {
            poses.push((format!("shared end, axis {n}"), vertex, *k, t));
        }
    }
    let mut bad = Vec::new();
    for (label, pivot, k, t) in poses {
        let b1 = spun(&b0, pivot, k, t);
        let home = read((&a0, sa), (&b1, sb), at);
        for off in [1e2, 1e3] {
            let v = Vec3::new(off, -0.7 * off, 0.3 * off);
            let (a, b) = (a0.translated(v).unwrap(), b1.translated(v).unwrap());
            for (order, r) in [
                ("first first", read((&a, sa), (&b, sb), at)),
                ("second first", read((&b, sb), (&a, sa), at)),
            ] {
                if count(&r).is_none() || count(&r) != count(&home) {
                    bad.push(format!(
                        "{label} by {t:e}, moved {off:e}, {order}: {r:?}, at the origin {home:?}"
                    ));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{} poses:\n{}", bad.len(), bad.join("\n"));
}

/// **A line beside a circle, and two lines, read far from the origin read
/// as at it.** A line tangent to the unit circle in its plane, on it and
/// `5·10⁻¹³` off it, and two parallel lines `2·10⁻¹¹` apart, each pair
/// moved by `10²` and `10³` along `(1, −0.7, 0.3)`: each reads what it
/// reads at the origin, in both orders. Red where the router charges its
/// screens with a rounding that grows with distance from the origin: at
/// `10³` the tangent lines escalate and the parallel lines refuse.
#[test]
fn a_line_beside_a_circle_or_a_line_far_from_the_origin_reads_as_at_it() {
    let at = needle_band();
    let c = circle([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 1.0);
    let x = line([0.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
    let pairs = [
        (
            "tangent",
            line([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
            (-0.5, 0.5),
            &c,
            (-PI, PI),
        ),
        (
            "tangent 5e-13 off",
            line([1.0 + 5e-13, 0.0, 0.0], [0.0, 1.0, 0.0]),
            (-0.5, 0.5),
            &c,
            (-PI, PI),
        ),
        (
            "parallel lines 2e-11 apart",
            line([0.0, 2e-11, 0.0], [1.0, 0.0, 0.0]),
            (-1.0, 1.0),
            &x,
            (-1.0, 1.0),
        ),
    ];
    let count = |r: &Read| r.as_ref().map(|m| m.points.len()).ok();
    let mut bad = Vec::new();
    for (label, a0, sa, b0, sb) in pairs {
        let home = read((&a0, sa), (b0, sb), at);
        if count(&home).is_none() {
            bad.push(format!("{label}: refused at the origin: {home:?}"));
        }
        for off in [1e2, 1e3] {
            let v = Vec3::new(off, -0.7 * off, 0.3 * off);
            let (a, b) = (a0.translated(v).unwrap(), b0.translated(v).unwrap());
            for (order, r) in [
                ("first first", read((&a, sa), (&b, sb), at)),
                ("second first", read((&b, sb), (&a, sa), at)),
            ] {
                if count(&r) != count(&home) {
                    bad.push(format!(
                        "{label}, moved {off:e}, {order}: {r:?}, at the origin {home:?}"
                    ));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{} pairs:\n{}", bad.len(), bad.join("\n"));
}

/// **A height in the band's gap beside a definite gap in the plane reads
/// apart** (`pose`'s module docs, "Two conics" and "The router"). A
/// circle in a plane parallel to the unit circle's, tilted by `10⁻¹⁴`, at
/// heights of 3 to 8 zero widths, and a line parallel to the plane at
/// those heights: where the pair is apart in the plane (centres 2.5 and
/// 3 m apart, the line 4 m from the centre) it reads apart; where it
/// touches in the plane (centres 2 m apart, the line over the rim) the
/// height is the pair's gap and it escalates; at half a zero width it
/// meets once. Inside an ellipse of `(2, 1)`, where neither span's cover
/// parts the two, a smaller ellipse and a segment off its rim read apart.
/// In both orders. Red where a height in the gap escalates on
/// its own, the swing-zero arm's and the router's level offset.
#[test]
fn a_height_in_the_gap_beside_a_definite_gap_in_the_plane_reads_apart() {
    let at = needle_band();
    let z = at.zero();
    let c = circle([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 1.0);
    let thin = ellipse([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], 2.0, 1.0);
    let axis = Vec3::new(1e-14, 0.0, 1.0).normalize();
    let whole = (-PI, PI);
    let mut bad = Vec::new();
    for k in [0.5, 3.0, 5.0, 8.0] {
        let mut pairs: Vec<(String, Curve3<f64>, (f64, f64))> = Vec::new();
        for d in [2.0, 2.5, 3.0] {
            let b = Curve3::circle(
                Point3::new(d, 0.0, k * z),
                axis,
                geom_core::Size::fixture(1.0),
                u_for(axis),
            );
            pairs.push((format!("circle {d} m off"), b, whole));
        }
        for x in [1.0, 4.0] {
            let l = line([x, 0.0, k * z], [0.0, 1.0, 0.0]);
            pairs.push((format!("line {x} m off"), l, (-2.0, 2.0)));
        }
        let small = ellipse(
            [0.2, 0.0, k * z],
            [1e-14, 0.0, 1.0],
            [1.0, 0.0, 0.0],
            0.5,
            0.25,
        );
        let short = line([0.3, 0.0, k * z], [0.0, 1.0, 0.0]);
        for (label, b, sb) in [
            ("an ellipse", small, whole),
            ("a segment", short, (-0.3, 0.3)),
        ] {
            assert!(
                left_by_the_stage((&thin, whole), (&b, sb), at),
                "{label} inside at {k} zero widths is the arms' to read"
            );
            for (order, r) in [
                ("first first", read((&thin, whole), (&b, sb), at)),
                ("second first", read((&b, sb), (&thin, whole), at)),
            ] {
                if !matches!(&r, Ok(m) if m.points.is_empty()) {
                    bad.push(format!("{label} inside at {k} zero widths, {order}: {r:?}"));
                }
            }
        }
        for (label, b, sb) in pairs {
            let touches = label.starts_with("circle 2 ") || label.starts_with("line 1 ");
            for (order, r) in [
                ("first first", read((&c, whole), (&b, sb), at)),
                ("second first", read((&b, sb), (&c, whole), at)),
            ] {
                let ok = match (touches, k < 1.0) {
                    (true, true) => matches!(&r, Ok(m) if m.points.len() == 1),
                    (true, false) => {
                        matches!(&r, Err(e) if matches!(e.fault, MeetFault::Escalated(_)))
                    }
                    (false, _) => matches!(&r, Ok(m) if m.points.is_empty()),
                };
                if !ok {
                    bad.push(format!("{label} at {k} zero widths, {order}: {r:?}"));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{} pairs:\n{}", bad.len(), bad.join("\n"));
}

/// **Two circles in one plane overlapping by a lens read it by its depth**
/// (`pose`'s module docs, "A first harmonic's roots"). Unit circles whose
/// centres are `2 − depth` apart: a lens shallower than the zero is one
/// touch (C5), one in the band's gap escalates, and one past the
/// escalation is two crossings, in both orders. Red where two definite
/// crossings are merged whatever their gap. A distance's extreme in the
/// gap read as a touch escalates too, where its point is read on both
/// spans.
#[test]
fn two_circles_overlapping_by_a_lens_read_it_by_its_depth() {
    let at = needle_band();
    let z = at.zero();
    let a = circle([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 1.0);
    let whole = (-PI, PI);
    let mut bad = Vec::new();
    for k in [0.5, 3.0, 8.0, 50.0, 1e4] {
        let b = circle([2.0 - k * z, 0.0, 0.0], [0.0, 0.0, 1.0], 1.0);
        for (order, r) in [
            ("first first", read((&a, whole), (&b, whole), at)),
            ("second first", read((&b, whole), (&a, whole), at)),
        ] {
            let ok = if k * z < at.zero() {
                matches!(&r, Ok(m) if m.points.len() == 1)
            } else if k * z <= at.escalate() {
                matches!(&r, Err(e) if matches!(e.fault, MeetFault::Escalated(_)))
            } else {
                matches!(&r, Ok(m) if m.points.len() == 2)
            };
            if !ok {
                bad.push(format!("a lens {k}·zero deep, {order}: {r:?}"));
            }
        }
    }
    assert!(bad.is_empty(), "{} lenses:\n{}", bad.len(), bad.join("\n"));
}

/// **[`agree`] is red on a run read one way round only, and on a witness
/// past a span**: two arcs of one circle whose run one order reads, handed
/// back with the run's witness said to be an end, and with it moved along
/// the circle past both arcs.
#[test]
fn two_orders_that_part_on_a_run_do_not_agree() {
    let c = circle([0.0; 3], [0.0, 0.0, 1.0], 1.0);
    let (a, b) = ((&c, (0.0, 1.0)), (&c, (0.4, 0.8)));
    let got = read(a, b, band());
    let back = read(b, a, band());
    assert_eq!(agree("the run", (a, b), &got, &back, band()), None);
    let moved = |to: &dyn Fn(&mut Meeting<f64>)| {
        let mut met = back.clone().unwrap();
        met.points
            .iter_mut()
            .filter(|m| m.inside_both())
            .for_each(to);
        Ok(met)
    };
    let no_run = moved(&|m| m.on_a = Hit::End(super::SpanEnd::Start));
    let past = moved(&|m| {
        m.point = c.eval(3.0);
        for hit in [&mut m.on_a, &mut m.on_b] {
            if let Hit::On { t, .. } = hit {
                *t = 3.0;
            }
        }
    });
    for (what, back) in [("no run", no_run), ("past both", past)] {
        assert!(agree(what, (a, b), &got, &back, band()).is_some(), "{what}");
    }
}

/// **Two conics' crossings are listed in one order, whichever is read
/// across the other's plane** (ledger row F33): the one toward
/// `n_a × n_b` along the planes' common line first.
///
/// Each conic is an ellipse through two points `±h` of that line, its
/// centre a drawn way off it in its own plane, so the pair meets at both
/// whatever the offsets are and the offsets alone say which is the
/// steeper. Drawn on both sides of that tie, planes, normals' ways round
/// and frame alike. Red where the second conic's reading keeps its own
/// order: its draws list the two the other way round.
#[test]
fn two_conics_crossings_come_in_one_order_on_either_side_of_the_tie() {
    let mut rng = fuzz::start("curve_pair conic-conic order across the tie");
    let mut sides = [0usize; 2];
    for k in 0..fuzz::scaled(200) {
        let draw = |rng: &mut fuzz::Rng| {
            Vec3::new(
                rng.range(-1.0, 1.0),
                rng.range(-1.0, 1.0),
                rng.range(-1.0, 1.0),
            )
        };
        let (m, along) = (
            Point3::origin() + draw(&mut rng) * 3.0,
            draw(&mut rng).normalize(),
        );
        let h = rng.range(0.3, 2.0);
        let first = turned(u_for(along), along, rng.range(0.0, TAU));
        let conic = |rng: &mut fuzz::Rng, off: Vec3<f64>| {
            // Across the line `b`, along it as long as the two points ask.
            let b = h * rng.range(1.0, 2.0);
            let d = b * rng.range(0.0, 0.7);
            let a = h / (1.0 - (d / b).powi(2)).sqrt();
            let n = along.cross(off) * if rng.unit() < 0.5 { -1.0 } else { 1.0 };
            let c = Curve3::Ellipse(geom::Ellipse::new(
                geom::Frame::new(m + off * d, n, off),
                geom_core::Size::fixture(b),
                geom_core::Size::fixture(a),
            ));
            // The gap of the span is the far side of the centre.
            ((c, (0.1, TAU - 0.1)), n, 1.0 - (d / b).powi(2))
        };
        let second = turned(first, along, rng.range(0.3, PI - 0.3));
        let ((a, sa), na, flat_a) = conic(&mut rng, first);
        let ((b, sb), nb, flat_b) = conic(&mut rng, second);
        // The steepness of each over the other's plane, but for the size
        // it is taken over.
        let over = |flat: f64, c: &Curve3<f64>| {
            let (p, q) = c.conic().unwrap().semi_axes();
            flat * (q.min(p) / p.max(q)).powi(2).max(0.0)
        };
        sides[usize::from(over(flat_b, &b) > over(flat_a, &a))] += 1;
        let met = read((&a, sa), (&b, sb), band())
            .unwrap_or_else(|e| panic!("draw {k} ({}): refused {e:?}", fuzz::replay()));
        let way = na.cross(nb).normalize();
        let want = [m + way * h, m - way * h];
        assert_eq!(
            met.points.len(),
            2,
            "draw {k} ({}): {met:?}",
            fuzz::replay()
        );
        for (got, want) in met.points.iter().zip(want) {
            let miss = got.point.distance(want);
            assert!(
                miss < 1e-12,
                "draw {k} ({}): {:?} where {want:?} is listed, {miss:e} off",
                fuzz::replay(),
                got.point
            );
        }
    }
    println!("which is the steeper, by draw: {sides:?}");
}

/// Review probe (F33): one line for each draw of two conics through two
/// points, circles and ellipses, near tangent and steep, spans cut to hold
/// one crossing, both, or an end at one; run with `CAD_FORCE=F33:pos` and
/// `F33:neg` and compared line by line.
#[test]
fn review_f33_dump() {
    let mut rng = fuzz::start("review f33");
    for k in 0..6000 {
        let v = |rng: &mut fuzz::Rng| {
            Vec3::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(-1.0, 1.0))
        };
        let (m, along) = (Point3::origin() + v(&mut rng) * 3.0, v(&mut rng).normalize());
        // Half the chord: down to near tangent.
        let h = 10f64.powf(rng.range(-6.0, 0.3));
        let first = turned(u_for(along), along, rng.range(0.0, TAU));
        let second = turned(first, along, rng.range(0.05, PI - 0.05));
        let hits = [m + along * h, m - along * h];
        let conic = |rng: &mut fuzz::Rng, off: Vec3<f64>| {
            let round = rng.unit() < 0.5;
            let r = h * 10f64.powf(rng.range(0.001, 3.0));
            let flip = if rng.unit() < 0.5 { -1.0 } else { 1.0 };
            let n = along.cross(off) * flip;
            let (c, d, a, b) = if round {
                let d = (r * r - h * h).sqrt();
                (Curve3::circle(m + off * d, n, geom_core::Size::fixture(r), off), d, r, r)
            } else {
                let b = r;
                let d = b * rng.range(0.0, 0.95);
                let a = h / (1.0 - (d / b).powi(2)).sqrt();
                let c = Curve3::Ellipse(geom::Ellipse::new(
                    geom::Frame::new(m + off * d, n, off),
                    geom_core::Size::fixture(b),
                    geom_core::Size::fixture(a),
                ));
                (c, d, a, b)
            };
            let up = along.dot(n.cross(off)) * h / a;
            let at = [up, -up].map(|y| y.atan2(-d / b).rem_euclid(TAU));
            for (t, q) in at.into_iter().zip(hits) {
                assert!((c.eval(t) - q).norm() < 1e-6 * r.max(1.0), "the crossing's parameter");
            }
            let far = 0.5 * (at[0] + at[1]);
            let span = match rng.below(5) {
                // One end at a crossing, holding or not the other.
                0 => (at[0], at[0] + rng.range(0.3, 6.0)),
                1 => (at[1] - rng.range(0.3, 6.0), at[1]),
                // One crossing between.
                2 => (far, far + rng.range(1.0, 3.1)),
                _ => {
                    let s = rng.range(0.0, TAU);
                    (s, s + rng.range(0.5, 6.2))
                }
            };
            (c, span)
        };
        let (a, sa) = conic(&mut rng, first);
        let (b, sb) = conic(&mut rng, second);
        let hit = |h: &Hit<f64>| match h {
            Hit::On { t, .. } => format!("{:.4}", t.rem_euclid(TAU)),
            Hit::End(e) => format!("{e:?}"),
        };
        let line = match read((&a, sa), (&b, sb), band()) {
            Err(e) => format!("refused {:.0}", format!("{e:?}")),
            Ok(met) => met
                .points
                .iter()
                .map(|p| {
                    let which = usize::from((p.point - hits[1]).norm() < (p.point - hits[0]).norm());
                    format!("#{which} {} {} {}", hit(&p.on_a), hit(&p.on_b),
                        format!("{:?}", p.kind).split([' ', '(', '{']).next().unwrap())
                })
                .collect::<Vec<_>>()
                .join(" | "),
        };
        println!("[f33] {k} h={h:.1e} {line}");
    }
}

/// Review probe (F33, at its tie): two circles through one point `P` of
/// their planes' line, each cutting that line as obliquely as the other
/// (`h/r` alike, so the pick between them ties to rounding), one up to ten
/// million times the other's size. The two meet at `P`, inside both spans.
#[test]
fn review_f33_tied() {
    let mut rng = fuzz::start("review f33 tied");
    for k in 0..20_000 {
        let v = |rng: &mut fuzz::Rng| {
            Vec3::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(-1.0, 1.0))
        };
        let along = v(&mut rng).normalize();
        let p = Point3::origin() + v(&mut rng);
        let first = turned(u_for(along), along, rng.range(0.0, TAU));
        let second = turned(first, along, 10f64.powf(rng.range(-3.0, 0.4)));
        let s = 10f64.powf(rng.range(-4.0, -0.01));
        let big = 10f64.powf(rng.range(0.0, 7.0));
        let circle = |rng: &mut fuzz::Rng, r: f64, off: Vec3<f64>| {
            let side = |rng: &mut fuzz::Rng| if rng.unit() < 0.5 { -1.0 } else { 1.0 };
            let (h, d) = (s * r, (1.0 - s * s).sqrt() * r * side(rng));
            let c = p + along * (h * side(rng)) + off * d;
            let out = (p - c).normalize();
            let n = along.cross(off).normalize() * side(rng);
            // `P` stands at the parameter one radian.
            let u = turned(out, n, -1.0);
            (Curve3::circle(c, n, geom_core::Size::fixture(r), u), (0.0, 2.0))
        };
        let (a, sa) = circle(&mut rng, big, first);
        let (b, sb) = circle(&mut rng, 1.0, second);
        let off = [&a, &b].map(|c| (c.eval(1.0) - p).norm()).into_iter().fold(0.0, f64::max);
        let (x, y) = if rng.unit() < 0.5 { ((&a, sa), (&b, sb)) } else { ((&b, sb), (&a, sa)) };
        let said = match read(x, y, band()) {
            Err(_) => "refused".to_owned(),
            Ok(m) => {
                let at = m.points.iter().filter(|q| (q.point - p).norm() < 1e-7 / s).count();
                format!("{} points, {at} at P", m.points.len())
            }
        };
        println!("[tied] {k} big={big:.1e} s={s:.1e} off={off:.1e} : {said}");
    }
}
