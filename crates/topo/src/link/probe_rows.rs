#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::{Dir, Picture, Reading, Sector, Sign};
use geom_core::{Band, Point3, Vec3};

/// **A face hinged on a wedge's short ray, tilted `δ` off its plane,
/// reads a probe of the wedge as the base's point does.** The wedge's
/// rays run 1.6 along x and `h` along y; the face holds the short ray
/// and stands `1.6·δ` off the wedge at the long ray's far end. A probe
/// interpolated between the unit rays and read at the short arm would
/// see about `h·δ` and refuse; the base's probe is the point on the
/// chord between the two far points, `0.8·δ` off at the midpoint, and
/// the direction picture's probe is that point's direction at the
/// wedge's far side along it. Both pictures read every probe Negative,
/// at every `h` and `δ` here.
#[test]
fn a_face_hinged_on_a_short_ray_reads_a_probe_as_the_base_does() {
    let rd = Reading::plain(Band::new(1e-9, 1.5e-9).unwrap());
    let p = Point3::<f64>::origin();
    for h in [1e-1, 1e-2, 1e-3, 1e-4] {
        for delta in [1e-6, 1e-7] {
            let n = Vec3::new(-delta, 0.0, 1.0).normalize();
            let (la, lb) = (Vec3::new(1.6, 0.0, 0.0), Vec3::new(0.0, h, 0.0));
            let (a, b) = (Dir::row(la), Dir::row(lb));
            let (pa, pb) = (p + la, p + lb);
            for t in [0.25, 0.5, 0.75] {
                let (dir, point) = if t == 0.5 {
                    (a.mid(b), Some(Point3::mid(pa, pb)))
                } else {
                    (a.between(b, t), Picture::between(pa, pb, t))
                };
                let (dir, point) = (dir.expect("a probe of a wedge"), point.expect("a point"));
                let sd = Picture::side(
                    dir,
                    p,
                    &Sector {
                        outward: n,
                        apex: p,
                        wedges: vec![(b, b)],
                        closed: false,
                    },
                    rd.into(),
                )
                .ok();
                let sp = Picture::side(
                    point,
                    p,
                    &Sector {
                        outward: n,
                        apex: p,
                        wedges: vec![(pb, pb)],
                        closed: false,
                    },
                    rd,
                )
                .ok();
                assert_eq!(
                    sp,
                    Some(Sign::Negative),
                    "h {h:e} δ {delta:e} t {t}: the base"
                );
                assert_eq!(sd, sp, "h {h:e} δ {delta:e} t {t}: as the base");
            }
        }
    }
}

/// **A wedge's mid lies on the wedge's plane however wide the wedge**
/// (row R3). Two rays `π − δ` apart at arm 1e3: their unit sum has
/// length `δ`, so a reading that divides by it inflates the units'
/// rounding by `1/δ` (at `δ = 1e-6`, a decided side). The mid's side
/// is `Σwᵢ(ûᵢ·m) / Σ(wᵢ/lᵢ)`, no norm divided: the units' rounding at
/// the arm, Zero at every `δ` down to `1e-12`, where the form still
/// does not refuse.
#[test]
fn a_wedges_mid_lies_on_the_wedges_plane() {
    let rd = Reading::plain(Band::new(1e-9, 1.5e-9).unwrap());
    let p = Point3::<f64>::origin();
    let m = Vec3::new(1.0, 2.0, 3.0).normalize();
    let u0 = Vec3::new(2.0, -1.0, 0.0).normalize();
    let v = m.cross(u0);
    for delta in [1e-3f64, 1e-6, 1e-8, 1e-10, 1e-12] {
        let ang = core::f64::consts::PI - delta;
        let u1 = u0 * ang.cos() + v * ang.sin();
        let (a, b) = (Dir::row(u0 * 1e3), Dir::row(u1 * 1e3));
        let plane = Sector {
            outward: m,
            apex: p,
            wedges: vec![(a, b)],
            closed: false,
        };
        let side = Picture::side(a.mid(b).expect("a mid of a wedge"), p, &plane, rd.into());
        assert_eq!(side.ok(), Some(Sign::Zero), "δ {delta:e}");
    }
}

/// **A plane a probe lies in band of, outside its sector, widens the
/// parity arc's stretch by the probe's offset and the slack** (the one
/// rule of both pictures, `Picture::off_reach`): a point `3e-10` off the
/// plane and its direction at extent 1 read `3e-10 + 2e-9` with a slack
/// of `2e-9`. Red under the mutant that drops the slack.
#[test]
fn a_probes_off_reach_is_its_offset_and_the_slack() {
    let p = Point3::<f64>::origin();
    let n = Vec3::new(0.0, 0.0, 1.0);
    let v = Vec3::new(1.0, 0.0, 3e-10);
    let want = 3e-10 + 2e-9;
    let by_point = Picture::off_reach(p + v, p, n, 2e-9);
    let by_dir = Picture::off_reach(Dir::row(v / v.norm()), p, n, 2e-9);
    assert!((by_point - want).abs() < 1e-18, "the point: {by_point:e}");
    assert!((by_dir - want).abs() < 1e-18, "the direction: {by_dir:e}");
}

/// **An extrapolated meet has an extent only where its sum `Σ(wᵢ / lᵢ)`
/// keeps one sign** (`Picture::meet_to_clear`): ends of exact reach 1 and
/// of reach known within `[1, 2]`. Past the second end (`t = 2, 4, 10`) the
/// first weight is negative and the sum with the second's reach from
/// above vanishes or goes negative, so there is no extent and no lever is
/// made; past the first (`t = −1`) the sum stays positive at both sides,
/// and the extent is a positive, finite length, its bound from below
/// short of its bound from above.
#[test]
fn an_extrapolated_meets_extent_is_a_length_bounded_from_both_sides_or_none() {
    use geom_brep::LeverBounds;
    use geom_core::UnitVec3;
    use geom_core::test_support::fixture_lever;
    let between = LeverBounds::Between {
        below: fixture_lever(1.0),
        above: fixture_lever(2.0),
    };
    let u0 = UnitVec3::squared(Vec3::new((1.0f64 - 0.09).sqrt(), 0.0, 0.3));
    let u1 = UnitVec3::squared(Vec3::new(0.0, (1.0f64 - 0.04).sqrt(), -0.2));
    let (a, b) = (
        Dir::at(u0, LeverBounds::Exact(fixture_lever(1.0))),
        Dir::at(u1, between),
    );
    for (ox, oy) in [(1.0, 0.5), (1.0, 0.75), (1.0, 0.9)] {
        let t = ox / (ox - oy);
        assert!(
            Picture::meet_to_clear(a, b, ox, oy).is_none(),
            "t = {t}: the sum can vanish or change sign"
        );
    }
    let arm = Picture::meet_to_clear(a, b, -0.5, -1.0)
        .expect("t = −1: the sum keeps its sign")
        .arm();
    let (lo, hi) = (arm.below().length(), arm.above().length());
    assert!(
        lo > 0.0 && hi.is_finite() && lo <= hi,
        "t = −1: [{lo}, {hi}]"
    );
}

/// **A direction's offset from a plane is its far point's from below**:
/// a ray of reach `[1, 2]` reads `n·û·1`, as the base's point at the
/// face's reach from below. Red where the offset is taken from above.
#[test]
fn a_directions_offset_is_its_far_point_from_below() {
    use geom_brep::LeverBounds;
    use geom_core::UnitVec3;
    use geom_core::test_support::fixture_lever;
    let between = LeverBounds::Between {
        below: fixture_lever(1.0),
        above: fixture_lever(2.0),
    };
    let d = Dir::at(UnitVec3::squared(Vec3::new(0.6, 0.0, 0.8)), between);
    let offset = Picture::offset(d, Point3::<f64>::origin(), Vec3::new(0.0, 0.0, 1.0));
    assert!(
        (offset - 0.8).abs() < 1e-12,
        "the far point from below: {offset}"
    );
}

/// **A parity arc's end is carried to the probe's extent, or out to the
/// greater of that and its own** ([`ArcReach::Near`](super::ArcReach),
/// [`ArcReach::Out`](super::ArcReach)), its direction kept: a ray of
/// reach 5 carried by a probe of reach 2 stands at 2 near and 5 out.
/// Red where the carry is the identity, or the far reach the near one.
#[test]
fn a_parity_arcs_end_is_carried_to_the_probe_or_out_to_its_own_reach() {
    use super::ArcReach;
    use geom_brep::LeverBounds;
    let p = Point3::<f64>::origin();
    let (q, w) = (
        Dir::row(Vec3::new(2.0, 0.0, 0.0)),
        Dir::row(Vec3::new(0.0, 5.0, 0.0)),
    );
    let near = Picture::carried(w, p, q, ArcReach::Near);
    assert!(
        matches!(near.arm(), LeverBounds::Exact(l) if (l.length() - 2.0).abs() < 1e-12),
        "near, at the probe's extent: {:?}",
        near.arm()
    );
    assert!((near.unit().get() - w.unit().get()).norm() < 1e-12);
    let out = Picture::carried(w, p, q, ArcReach::Out);
    assert!(
        matches!(out.arm(), LeverBounds::Exact(l) if (l.length() - 5.0).abs() < 1e-12),
        "out, at its own: {:?}",
        out.arm()
    );
}

/// **A cut stands at its wedge's far side along the cutting ray**,
/// whatever the cutting ray's own reach: the wedge of rays along `x` and
/// `y` at reach 2, cut along the bisector by a ray of reach 0.1, stands
/// at the segment between the far points, `√2` out. Red under a cut at
/// the lesser reach of its wedge's rays and the cutting ray.
#[test]
fn a_cut_stands_at_its_wedges_far_side_along_the_cutting_ray() {
    use geom_brep::LeverBounds;
    use geom_core::UnitVec3;
    use geom_core::test_support::fixture_lever;
    let (a, b) = (
        Dir::row(Vec3::new(2.0, 0.0, 0.0)),
        Dir::row(Vec3::new(0.0, 2.0, 0.0)),
    );
    let r = Dir::at(
        UnitVec3::squared(Vec3::new(1.0, 1.0, 0.0)),
        LeverBounds::Exact(fixture_lever(0.1)),
    );
    let cut = Picture::cut(r, Point3::origin(), Vec3::new(0.0, 0.0, 1.0), (a, b))
        .expect("a ray inside the wedge");
    assert!(
        matches!(cut.arm(), LeverBounds::Exact(l) if (l.length() - 2f64.sqrt()).abs() < 1e-12),
        "the wedge's far side: {:?}",
        cut.arm()
    );
}

/// **A wedge's two references are its far points' sum and its rays' unit
/// bisector**, apart where the rays' reaches differ: rays of reach 1 and
/// 4 a quarter turn apart. Red where the bisector is a second centroid.
#[test]
fn a_wedges_references_are_its_far_points_sum_and_its_rays_bisector() {
    use super::ArcReach;
    let p = Point3::<f64>::origin();
    let q = Dir::row(Vec3::new(2.0, 0.0, 0.0));
    let (a, b) = (
        Dir::row(Vec3::new(1.0, 0.0, 0.0)),
        Dir::row(Vec3::new(0.0, 4.0, 0.0)),
    );
    let [centroid, bisector] = Picture::references(a, b, p, q, ArcReach::Near);
    let (centroid, bisector) = (
        centroid.unwrap().unit().get(),
        bisector.unwrap().unit().get(),
    );
    assert!(
        (bisector - Vec3::new(1.0, 1.0, 0.0).normalize()).norm() < 1e-12,
        "the unit bisector"
    );
    assert!(
        (centroid - Vec3::new(1.0, 4.0, 0.0).normalize()).norm() < 1e-12,
        "the far points' sum"
    );
}
