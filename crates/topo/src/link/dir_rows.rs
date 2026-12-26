#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::{Dir, Reading, Sign, metric};
use crate::link::LinkRead;
use geom_brep::LeverBounds;
use geom_core::test_support::fixture_lever;
use geom_core::{Band, UnitVec3, Vec3};

fn band() -> Band {
    Band::new(1e-9, 1.5e-9).unwrap()
}

fn between(below: f64, above: f64) -> LeverBounds<f64> {
    LeverBounds::Between {
        below: fixture_lever(below),
        above: fixture_lever(above),
    }
}

fn unit(x: f64, y: f64, z: f64) -> UnitVec3<f64> {
    UnitVec3::squared(Vec3::new(x, y, z))
}

/// **A direction's extent is its sum over its spread, at each bound**:
/// the far side [`Dir`] holds beside its spread agrees with `|v| /
/// Σ(wᵢ / lᵢ)` from below and from above, for a ray at its reach and for
/// directions drawn among rays of unequal reaches, with weights of either
/// sign. Red where a mint writes one of the two without the other.
#[test]
fn a_directions_extent_is_its_sum_over_its_spread_at_each_bound() {
    use geom_brep::LeverSide;
    let agree = |d: Dir<f64>, what: &str| {
        let arm = d.arm();
        for (side, bound) in [
            (LeverSide::Below, arm.below().length()),
            (LeverSide::Above, arm.above().length()),
        ] {
            let ratio = d.sum_norm() / d.spread(side);
            assert!(
                (ratio - bound).abs() <= 1e-12 * bound,
                "{what}, {side:?}: |v| / spread {ratio}, extent {bound}"
            );
        }
    };
    let a = Dir::at(unit(1.0, 0.0, 0.0), between(1.0, 2.0));
    let b = Dir::at(unit(0.0, 1.0, 0.0), between(3.0, 5.0));
    let c = Dir::at(unit(0.0, 0.0, 1.0), LeverBounds::Exact(fixture_lever(0.5)));
    agree(a, "a ray between two bounds");
    agree(c, "a ray at an exact reach");
    agree(
        Dir::drawn(a, 1.0, b, 1.0).unwrap(),
        "two rays drawn together",
    );
    agree(Dir::drawn(a, 2.0, c, 0.5).unwrap(), "unequal weights");
    let ab = Dir::drawn(a, 1.0, b, 1.0).unwrap();
    agree(
        Dir::drawn(ab, 1.0, c, 3.0).unwrap(),
        "a drawn direction drawn again",
    );
    agree(Dir::drawn(b, 2.0, a, -0.1).unwrap(), "a negative weight");
}

/// **A direction drawn with one ray's weight at zero is the other ray's**,
/// at the other's extent, whether the weight is the value zero or an
/// enclosure about it, and whether the ray that is left is known exactly or
/// between two bounds: a chord met at its end. Red where a weight about zero
/// has no extent, or where a zero weight makes its own ray's reach exact.
#[test]
fn a_direction_drawn_at_a_weight_about_zero_has_an_extent_in_both_lanes() {
    use geom_core::{Interval, test_support::RawEnds as _};
    fn drawn<T: geom_core::Decide>(w: T, exact: bool) -> Option<LeverBounds<T>> {
        let at = |x: f64, y: f64, reach| {
            Dir::at(
                UnitVec3::squared(Vec3::new(T::from_f64(x), T::from_f64(y), T::zero())),
                reach,
            )
        };
        let lever = |x: f64| fixture_lever(T::from_f64(x));
        let between = |below, above| LeverBounds::Between {
            below: lever(below),
            above: lever(above),
        };
        let left = if exact {
            LeverBounds::Exact(lever(3.0))
        } else {
            between(3.0, 5.0)
        };
        let (a, b) = (at(1.0, 0.0, left), at(0.0, 1.0, between(1.0, 2.0)));
        Dir::drawn(a, T::one(), b, w).map(Dir::arm)
    }
    for (exact, below, above) in [(true, 3.0, 3.0), (false, 3.0, 5.0)] {
        let value = drawn(0.0_f64, exact).expect("the first ray's extent");
        assert!(
            !value.is_exact() && value.below().length() == below && value.above().length() == above,
            "{value:?}"
        );
        let boxed =
            drawn(Interval::from_bounds(-1e-16, 1e-16), exact).expect("the same extent over a box");
        assert!(!boxed.is_exact(), "known as at the value: {boxed:?}");
        for (bound, at) in [
            (boxed.below().length(), below),
            (boxed.above().length(), above),
        ] {
            assert!(bound.lo() <= at && at <= bound.hi(), "{bound:?}");
        }
    }
}

/// **A direction's side of a plane is read at both bounds of its arm,
/// and only where they agree.** A tilt `t` off the plane at an arm
/// known within `[1, 2]`: definite at both bounds reads its sign;
/// within the band's zero at both reads Zero; within the zero at the
/// bound from below and past the escalation at the bound from above
/// is no verdict (the straddle), where a reading at either bound alone
/// would have answered.
#[test]
fn a_directions_side_is_agreed_at_both_bounds_of_its_arm() {
    let n = Vec3::new(0.0, 0.0, 1.0);
    let rd = Reading::plain(band());
    let side = |t: f64| {
        Dir::at(unit(1.0, 0.0, t), between(1.0, 2.0)).side(
            (LinkRead::Plane, LinkRead::PlaneStraddle),
            n,
            rd,
        )
    };
    assert_eq!(
        side(1e-6).ok(),
        Some(Sign::Positive),
        "definite at both bounds"
    );
    assert_eq!(
        side(-1e-6).ok(),
        Some(Sign::Negative),
        "definite at both bounds"
    );
    assert_eq!(side(1e-10).ok(), Some(Sign::Zero), "Zero at both bounds");
    let straddle = side(8e-10);
    assert!(
        matches!(straddle, Err(metric::Refusal::InBand(_))),
        "Zero at 1, past the escalation at 2: the straddle, not a verdict: {straddle:?}"
    );
}

/// **A turn between two rays is levered at the lesser of their arms**:
/// a ray of arm 1e3 and one of arm 1, `5e-10` apart, read Zero, the
/// stretch both run; read at the greater arm (the mutant `self.arm`
/// in place of `self.arm.min(x.arm)` in [`Dir::turn`]) it would be a
/// definite turn of half a micron.
#[test]
fn a_turn_is_levered_at_the_lesser_of_its_two_arms() {
    let m = Vec3::new(0.0, 0.0, 1.0);
    let rd = Reading::plain(band());
    let long = Dir::at(unit(1.0, 0.0, 0.0), LeverBounds::Exact(fixture_lever(1e3)));
    let short = Dir::at(
        unit(1.0, 5e-10, 0.0),
        LeverBounds::Exact(fixture_lever(1.0)),
    );
    assert_eq!(
        long.turn((LinkRead::Plane, LinkRead::PlaneStraddle), m, short, rd)
            .ok(),
        Some(Sign::Zero)
    );
    assert_eq!(
        short
            .turn((LinkRead::Plane, LinkRead::PlaneStraddle), m, long, rd)
            .ok(),
        Some(Sign::Zero)
    );
    // Drawn between them, the direction reads the wedge's far side
    // along it, `|v| / (1/1e3 + 1/1)`: about 2, past the short arm,
    // short of the long one.
    let drawn = Dir::drawn(long, 1.0, short, 1.0).expect("a positive sum");
    let v = (unit(1.0, 0.0, 0.0).get() + unit(1.0, 5e-10, 0.0).get()).norm();
    let far = v / (1.0 / 1e3 + 1.0);
    assert!(
        matches!(drawn.arm(), LeverBounds::Exact(l) if (l.length() - far).abs() < 1e-12),
        "a drawn direction reads its wedge's far side, {far}: {:?}",
        drawn.arm()
    );
}

/// **A line cone's mirrored ray runs as far as the bound it mirrors, at
/// both bounds**: the opposite of a curved line's ray, known from below
/// and from above, is the reversed unit over the same bounds, so a line
/// cone's half-plane reads its far ray where it reads the line.
#[test]
fn a_rays_opposite_runs_as_far_as_it_does_at_both_bounds() {
    let reach = between(1.0, 2.5);
    let ray = Dir::at(unit(0.3, -1.0, 0.2), reach);
    let back = ray.opposite();
    let arm = back.arm();
    assert!(
        arm.below().length() == 1.0 && arm.above().length() == 2.5,
        "the same bounds from below and from above: {arm:?}"
    );
    assert!(
        (back.unit().get() + ray.unit().get()).norm() < 1e-15,
        "the reversed unit: {back:?}"
    );
}

/// **A line edge's bound holds its far vertex**: the gathered cone's
/// readings of a direction drawn among line bounds read the segment
/// joining their far points, so a line edge's bound keeps the far vertex
/// and is read at the edge's exact length. The corner of a box at the
/// origin leaves along edges of lengths 1, 3 and 2.
#[test]
fn a_chords_bound_holds_its_far_vertex() {
    let profile = [(0.0, 0.0), (1.0, 0.0), (1.0, 3.0), (0.0, 3.0)];
    let prism =
        crate::test_support_fixtures::prism::<f64>(&profile, 2.0, geom_core::Tol::witness());
    let vertex = prism.bottom[0];
    let mut lengths = Vec::new();
    for he in prism.body.vertex_orbit_linked(vertex) {
        let departure = crate::star::Departure::of(
            &prism.body,
            vertex,
            he,
            geom_core::Band::linear(geom_core::Tol::witness()).unwrap(),
        )
        .unwrap();
        let crate::star::Behind::LineEdge { base, far } = departure.behind() else {
            panic!("a box's edge is a line: {departure:?}")
        };
        let bound = Dir::of_bound(departure.dir().get(), departure.support())
            .expect("a line edge has a reach");
        assert!(
            bound.far().is_some_and(|f| f.equals_exactly(far)),
            "the far vertex held: {bound:?}"
        );
        let LeverBounds::Exact(l) = bound.arm() else {
            panic!("a line edge's reach is exact: {bound:?}")
        };
        assert!(
            (l.length() - (far - base).norm()).abs() < 1e-12,
            "the edge's length: {l:?}"
        );
        lengths.push(l.length());
    }
    lengths.sort_by(f64::total_cmp);
    assert_eq!(lengths, [1.0, 2.0, 3.0], "the box's three edges");
}

/// **A curved bound and a divider are handed to the cone over their reach
/// at both bounds**: a curved edge of extent 20 whose reach from the
/// vertex is known between 10.05 and 11 is read between those two, not at
/// its extent nor at one bound; a divider levered at an arm of 5 for the
/// bound-side reading is read over the reach the walk drew it in, between
/// 1 and 2.5; a divider with no reach refuses with why.
#[test]
fn a_curved_bound_and_a_divider_are_read_over_their_reach_at_both_bounds() {
    use crate::bound_side::{BoundSupport, DividerReach, NoReach};
    let reads = |d: Dir<f64>, below: f64, above: f64, what: &str| {
        let arm = d.arm();
        assert!(
            arm.below().length() == below && arm.above().length() == above,
            "{what}: read over [{below}, {above}], not {arm:?}"
        );
    };
    let conic = BoundSupport::Conic {
        error: None,
        extent: fixture_lever(20.0),
        reach: between(10.05, 11.0),
        bend: geom_brep::ConicBend {
            curvature: Vec3::new(0.0, 0.0, 0.0),
            bounds: geom_brep::BendBounds::Unbounded,
        },
        arc: None,
    };
    reads(
        Dir::of_bound(Vec3::new(0.0, 1.0, 0.0), conic).unwrap(),
        10.05,
        11.0,
        "a curved edge",
    );
    let divider = |reach| BoundSupport::Bisector {
        arm: fixture_lever(5.0),
        bend: Some(Vec3::new(0.0, 0.0, 0.0)),
        reach,
        run: None,
    };
    reads(
        Dir::of_bound(
            Vec3::new(1.0, 0.0, 0.0),
            divider(DividerReach::Over(between(1.0, 2.5))),
        )
        .unwrap(),
        1.0,
        2.5,
        "a divider",
    );
    for why in [NoReach::ApexRuling, NoReach::CutWithoutFarSide] {
        assert!(
            matches!(
                Dir::of_bound(Vec3::new(1.0, 0.0, 0.0), divider(DividerReach::Without(why))),
                Err(got) if got == why
            ),
            "a divider with no reach refuses with why"
        );
    }
}
