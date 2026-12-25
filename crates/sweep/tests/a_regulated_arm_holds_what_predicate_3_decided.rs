//! **What a regulated arm holds, read from outside the crate**
//! (`sweep::blend::arms::Regulated`): which decisions its two
//! constructors take, which they refuse, and what the post-battery mint
//! decides after them.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Surface;
use geom_core::k_stats::Bracket;
use geom_core::{Band, Point3, Size, Tol, UnitVec3, Vec3};
use sweep::blend::arms::{
    ArmRecord, BandRecord, Unregulated, chamfer_strip, plane_plane_blend, plane_sphere_blend,
};
use sweep::blend::{BlendKind, Convexity};

const P3: geom_core::Predicate = sweep::blend::BlendDecision::SpineRegularity.erased();
/// Predicate 3 on a straight spine: the band cylinder's radius decided
/// positive (`geom::RadiusMint::BlendCylinder`).
const CYLINDER: geom_core::Predicate = geom::RadiusMint::BlendCylinder.erased();

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// A pip rim's record: a torus band.
fn pip(r: f64) -> ArmRecord<f64> {
    plane_sphere_blend(
        Point3::new(0.0, 0.0, 0.0),
        UnitVec3::exact_z(),
        Vec3::new(1.0, 0.0, 0.0),
        Point3::new(0.3, -0.2, -0.05),
        0.09,
        Size::fixture(r),
        geom_brep::FaceSense::AGAINST,
        Convexity::Convex,
        band(),
    )
    .expect("the ball is a size")
}

/// A plane–plane edge's record: a cylinder band.
fn straight(r: f64) -> ArmRecord<f64> {
    plane_plane_blend(
        Point3::new(0.0, 0.0, 0.4),
        UnitVec3::exact_z(),
        Vec3::new(-1.0, 0.0, 0.0),
        Vec3::new(0.0, -1.0, 0.0),
        Size::fixture(r),
        Convexity::Convex,
        band(),
    )
    .expect("the ball is a size")
}

/// A plane–plane edge's chamfer: a strip.
fn strip() -> ArmRecord<f64> {
    chamfer_strip(
        Point3::new(0.0, 0.0, 0.4),
        UnitVec3::exact_z(),
        Vec3::new(-1.0, 0.0, 0.0),
        Vec3::new(0.0, -1.0, 0.0),
        0.05,
        band(),
    )
    .expect("the strip's frame mints")
}

/// **A torus's token is decided once, where the record is regulated,
/// and the mint spends it without a further decision.** Regulating a
/// torus record logs predicate 3's margin and the ring half, in that
/// order; minting it logs nothing.
///
/// Mutant: `Regulated::mint` making the ring from the record's spine
/// and tube through a ring mint of its own (`RingTorus::of_sizes` on the
/// record's numbers) leaves every bit as it was and logs a ring decision
/// at the mint: red here, green on the bits row
/// (`m5_pr12_blends::a_torus_mints_only_from_its_own_records_token`).
#[test]
fn a_torus_is_decided_where_it_is_regulated_and_the_mint_decides_nothing() {
    let record = pip(0.02);
    let frame = Bracket::open();
    let regulated = record
        .regulated(band())
        .expect("predicate 3 passes the spine");
    let decided = frame.finish();
    let names: Vec<_> = decided.verdicts.iter().map(|v| v.predicate).collect();
    assert_eq!(
        names,
        [P3, geom::RingConvention::Ring.erased()],
        "regulating a torus decides the margin, then the ring half"
    );
    assert!(decided.escalations.is_empty(), "and escalates nothing");

    let frame = Bracket::open();
    let minted = regulated.mint().expect("its token mints it");
    let at_mint = frame.finish();
    assert!(
        matches!(minted.surface, Surface::Torus { .. }),
        "a pip rim's band is a torus"
    );
    assert_eq!(
        at_mint.verdicts,
        [],
        "the mint spends the token without a further decision"
    );
    assert!(at_mint.escalations.is_empty());
}

/// **A cylinder's radius is decided once, where the record is
/// regulated, and the mint states the radius that decision holds.**
/// Regulating a cylinder record logs its radius's row alone; minting it
/// logs nothing, and the minted cylinder's radius is the record's, bit
/// for bit.
///
/// Mutant: `Regulated::mint` stating the cylinder through a radius mint
/// of its own (`Radius::of_size` on the held size, under the
/// convention's row on the run's band) logs that decision at the mint:
/// red here.
#[test]
fn a_cylinder_is_decided_where_it_is_regulated_and_the_mint_decides_nothing() {
    let record = straight(0.05);
    let BandRecord::Cylinder { radius: ball, .. } = record.band else {
        panic!("a plane–plane edge's band is a cylinder");
    };
    let frame = Bracket::open();
    let regulated = record
        .regulated(band())
        .expect("a ball past the band regulates");
    let decided = frame.finish();
    assert_eq!(
        decided
            .verdicts
            .iter()
            .map(|v| v.predicate)
            .collect::<Vec<_>>(),
        [CYLINDER],
        "regulating a cylinder decides its radius, once"
    );

    let frame = Bracket::open();
    let minted = regulated.mint().expect("its radius mints it");
    let at_mint = frame.finish();
    let Surface::Cylinder { radius, .. } = minted.surface else {
        panic!("a straight link's band is a cylinder");
    };
    assert_eq!(
        radius.get().to_bits(),
        ball.get().to_bits(),
        "the minted radius is the record's"
    );
    assert_eq!(
        at_mint.verdicts,
        [],
        "the mint states the decided radius without a further decision"
    );
    assert!(at_mint.escalations.is_empty());
}

/// **Each constructor takes its own bands and no others.** A rolling
/// ball's band is not ruled, and a chamfer's request on one refuses
/// ([`Unregulated::RollingBall`]); a chamfer's band is asked no predicate
/// 3 ([`Unregulated::NoBall`], with nothing decided).
///
/// Mutant: `ArmRecord::ruled` taking a torus (stating it as
/// `RegularBand::Strip` on its frame) reds the first assertion: a
/// fillet's circular link then passes with predicate 3 never asked.
#[test]
fn a_ruled_band_has_no_ball_and_a_balls_band_is_not_ruled() {
    assert!(pip(0.02).ruled().is_none(), "a torus is not ruled");
    assert!(straight(0.05).ruled().is_none(), "a cylinder is not ruled");
    assert!(
        matches!(
            straight(0.05).regulated_as(BlendKind::Chamfer, band()),
            Err(Unregulated::RollingBall)
        ),
        "a chamfer's request on a ball's band refuses"
    );
    let record = strip();
    let frame = Bracket::open();
    let chamfer = record.regulated(band());
    let decided = frame.finish();
    assert!(
        matches!(chamfer, Err(Unregulated::NoBall)),
        "a strip is asked no predicate 3"
    );
    assert!(
        decided.verdicts.is_empty() && decided.escalations.is_empty(),
        "and nothing is decided on it"
    );
    assert!(strip().ruled().is_some(), "a strip is ruled");
}

/// **A straight spine's predicate 3 is decided once, on the record's own
/// radius, by the constructor.** Regulating a cylinder record logs one
/// verdict, its radius's (`geom::RadiusMint::BlendCylinder`); a radius inside the
/// band escalates there, so the decision read the record's radius; a
/// torus record logs no straight decision (its two are the token
/// mint's).
///
/// Mutant: `ArmRecord::regulated` stating a cylinder without deciding
/// its margin, or deciding it on another size, reds the first or the
/// second block.
#[test]
fn a_straight_spine_is_asked_once_of_the_records_own_radius() {
    let record = straight(0.05);
    let frame = Bracket::open();
    record
        .regulated(band())
        .expect("a ball past the band regulates");
    let decided = frame.finish();
    assert_eq!(
        decided
            .verdicts
            .iter()
            .map(|v| v.predicate)
            .collect::<Vec<_>>(),
        [CYLINDER],
        "decided once, as the band cylinder's radius"
    );

    let in_band = 0.5 * (band().zero() + band().escalate());
    assert!(
        matches!(
            straight(in_band).regulated(band()),
            Err(Unregulated::Escalated(source)) if source.predicate == Some(CYLINDER)
        ),
        "a radius in the band escalates predicate 3: the record's own radius was read"
    );

    let record = pip(0.02);
    let frame = Bracket::open();
    record
        .regulated(band())
        .expect("predicate 3 passes the spine");
    let decided = frame.finish();
    assert_eq!(
        decided
            .verdicts
            .iter()
            .map(|v| v.predicate)
            .collect::<Vec<_>>(),
        [P3, geom::RingConvention::Ring.erased()],
        "a circular spine is decided by the token's mint alone"
    );
}

/// **A regulated arm is minted from what was decided on its band.** The
/// mint takes no band (the `compile_fail` example on
/// `sweep::blend::arms::Regulated`): it states what the constructor
/// decided. A torus record whose ring half `s − r` lies inside the run's
/// band is refused there; regulated on the least band it is decided
/// regular and minted. A cylinder whose radius lies inside the run's
/// band, regulated on the least band, is minted too: on the run's band
/// its radius would not be decided positive.
///
/// Mutant: `Regulated::mint` deciding a cylinder's radius again on the
/// run's band (`Radius::of_size` under the convention's row on
/// `Band::linear(Tol::witness())`) reds the cylinder's mint.
#[test]
fn a_regulated_arm_is_minted_from_what_was_decided_on_its_band() {
    let run = band();
    let in_band = 0.5 * (run.zero() + run.escalate());
    let mut record = pip(0.02);
    let BandRecord::Torus { frame, tube, .. } = record.band else {
        panic!("a pip rim's band is a torus");
    };
    let spine = tube.get() + in_band;
    record.band = BandRecord::Torus { frame, spine, tube };
    assert!(
        matches!(record.regulated(run), Err(Unregulated::Spine { .. })),
        "the run's band does not decide this spine regular"
    );
    let minted = record
        .regulated(Band::least())
        .expect("the least band decides it regular")
        .mint()
        .expect("and mints it on that band");
    let Surface::Torus { ring, .. } = minted.surface else {
        panic!("a torus");
    };
    assert_eq!(ring.major_radius().to_bits(), spine.to_bits());

    let cylinder = straight(in_band)
        .regulated(Band::least())
        .expect("the least band decides the ball past it")
        .mint()
        .expect("and the mint states the radius decided there");
    assert!(matches!(cylinder.surface, Surface::Cylinder { .. }));
}

/// **A fillet's battery decides predicate 3 once on every straight
/// link.** A box filleted on its twelve edges walks twelve one-link
/// chains, each a cylinder about a straight spine, and the battery's
/// trail holds the band cylinder's radius row twelve times and the
/// circular spine's row never.
///
/// Mutant: predicate 3's straight arm (`regular_spine`) minting the
/// radius under the convention's row (`RadiusMint::Convention`) builds
/// the same body: only this trail tells.
#[test]
fn the_battery_decides_predicate_3_once_on_each_straight_link() {
    let body: topo::Body<f64> = sweep::test_support::block(1.0, 1.0, 1.0, Tol::witness());
    let req = sweep::blend::BlendRequest {
        body: &body,
        records: &topo::ContactRecords::default(),
        meets: sweep::blend::Meet::edges(topo::query::all_edges(&body)),
        size: Size::fixture(0.2),
    };
    let frame = Bracket::open();
    let verdict = sweep::blend::run_battery(&req, band())
        .expect("the box at r = 0.2 is a valid fillet request");
    let trail = frame.finish();
    assert_eq!(verdict.chains.len(), 12, "twelve one-link chains");
    assert_eq!(
        trail
            .verdicts
            .iter()
            .filter(|v| v.predicate == CYLINDER)
            .count(),
        12,
        "predicate 3 decided once on each straight link"
    );
    assert!(
        trail.verdicts.iter().all(|v| v.predicate != P3),
        "no straight link is decided under the circular spine's row"
    );
}

/// **A straight spine past the square root of the float range regulates
/// at every scalar.** At the bare door (`battery::spine_regularity`) a
/// straight spine's ball radius `r` is its margin, so `r ∈ {1e200,
/// 1.7e308}` decides `Positive` at `f64`, `Interval`, `Dual64` and
/// `Sym<Interval>` alike, and no token is handed back. Not reachable
/// through a body: a box that large fails its planes' residual first.
///
/// Mutant: predicate 3's straight arm deciding the margin as `r − r²·0`
/// (as `k_stats::decide` on that expression, before the radius mint):
/// `r²` overflows, `∞·0` is NaN, and `f64`, `Dual64` and `Sym` escalate
/// where `Interval` passes. Red here.
#[test]
fn a_straight_spine_past_the_square_root_of_the_float_range_regulates_at_every_scalar() {
    fn door<T: geom_core::Decide + geom_core::Bounds>(r: T) -> bool {
        matches!(
            sweep::blend::spine_regularity(
                sweep::blend::arms::Spine::Straight,
                Size::new(r).expect("a finite length"),
                (sweep::blend::Meet::Edge(topo::EdgeKey::default()), band()),
            ),
            Ok(None)
        )
    }
    use geom_core::Real as _;
    for r in [1e200, 1.7e308] {
        let at = [
            door(r),
            door(geom_core::Interval::from_f64(r)),
            door(geom_core::Dual64::from_f64(r)),
            door(geom_core::Sym::<geom_core::Interval>::from_f64(r)),
        ];
        assert_eq!(
            at, [true; 4],
            "r = {r:e} regulates at f64, Interval, Dual64 and Sym<Interval>"
        );
    }
}
