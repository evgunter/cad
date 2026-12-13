//! **What a regulated arm holds, read from outside the crate**
//! (`sweep::blend::arms::Regulated`): which decisions its two
//! constructors take, which they refuse, and what the post-battery mint
//! decides after them.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::cell::Cell;

use geom::Surface;
use geom_core::k_stats::Bracket;
use geom_core::{Band, Point3, Size, Tol, UnitVec3, Vec3};
use sweep::blend::Convexity;
use sweep::blend::arms::{
    ArmRecord, BandRecord, Unregulated, chamfer_strip, plane_plane_blend, plane_sphere_blend,
};

const P3: &str = "fillet3_spine_regularity";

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
        false,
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
        .regulated(P3, band(), |_| Ok::<(), ()>(()))
        .expect("predicate 3 passes the spine");
    let decided = frame.finish();
    let names: Vec<_> = decided.verdicts.iter().map(|v| v.predicate).collect();
    assert_eq!(
        names,
        [P3, geom::RING_ROW],
        "regulating a torus decides the margin, then the ring half"
    );
    assert!(decided.escalations.is_empty(), "and escalates nothing");

    let frame = Bracket::open();
    let minted = regulated.mint(band()).expect("its token mints it");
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

/// **Each constructor takes its own bands and no others.** A rolling
/// ball's band is not ruled, and a chamfer's band is asked no predicate
/// 3: both are `Unregulated::Defect`, and the straight decision is not
/// asked of a band with no ball.
///
/// Mutant: `ArmRecord::ruled` taking a cylinder (stating it as
/// `RegularBand::Cylinder`) reds the second assertion: a fillet's
/// straight link then regulates with predicate 3 never asked.
#[test]
fn a_ruled_band_has_no_ball_and_a_balls_band_is_not_ruled() {
    assert!(
        matches!(pip(0.02).ruled::<()>(), Err(Unregulated::Defect(_))),
        "a torus is not ruled"
    );
    assert!(
        matches!(straight(0.05).ruled::<()>(), Err(Unregulated::Defect(_))),
        "a cylinder is not ruled"
    );
    let asked = Cell::new(0_u32);
    let chamfer = strip().regulated(P3, band(), |_| {
        asked.set(asked.get() + 1);
        Ok::<(), ()>(())
    });
    assert!(
        matches!(chamfer, Err(Unregulated::Defect(_))),
        "a strip is asked no predicate 3"
    );
    assert_eq!(asked.get(), 0, "and the straight decision is not run on it");
    assert!(strip().ruled::<()>().is_ok(), "a strip is ruled");
}

/// **A straight spine's decision is the caller's, asked once of the
/// record's own radius, and its refusal is the constructor's.** A torus
/// record never asks it.
///
/// Mutant: `ArmRecord::regulated` stating a cylinder without calling
/// `straight`, or calling it on another size, reds the first block.
#[test]
fn a_straight_spine_is_asked_once_of_the_records_own_radius() {
    let record = straight(0.05);
    let BandRecord::Cylinder { radius, .. } = record.band else {
        panic!("a plane–plane blend is a cylinder");
    };
    let seen = Cell::new(Vec::new());
    let regulated = record.regulated(P3, band(), |r| {
        let mut all = seen.take();
        all.push(r.get().to_bits());
        seen.set(all);
        Ok::<(), ()>(())
    });
    assert!(regulated.is_ok(), "a decision that passes regulates");
    assert_eq!(
        seen.take(),
        [radius.get().to_bits()],
        "asked once, of the record's radius"
    );

    assert!(
        matches!(
            straight(0.05).regulated(P3, band(), |_| Err("refused")),
            Err(Unregulated::Refused("refused"))
        ),
        "the caller's refusal is the constructor's"
    );

    let asked = Cell::new(false);
    pip(0.02)
        .regulated(P3, band(), |_| {
            asked.set(true);
            Ok::<(), ()>(())
        })
        .expect("predicate 3 passes the spine");
    assert!(
        !asked.get(),
        "a circular spine is decided by the token's mint"
    );
}

/// **A token is decided on the band its constructor is handed, and the
/// mint does not ask which.** A torus record whose ring half `s − r`
/// lies inside the run's band is refused by predicate 3 on that band;
/// regulated on the least band it is decided regular, and the mint,
/// handed the run's band, states its torus all the same. Nothing ties
/// the band a token was decided on to the band the mint is run on but
/// the two call sites passing one value.
///
/// This row pins that reading as it stands. It goes red when a
/// regulated arm keeps the band it was decided on (or the mint takes
/// none).
#[test]
fn a_token_decided_on_another_band_is_minted_on_this_one() {
    let run = band();
    let in_band = 0.5 * (run.zero() + run.escalate());
    let mut record = pip(0.02);
    let BandRecord::Torus { frame, tube, .. } = record.band else {
        panic!("a pip rim's band is a torus");
    };
    // The spine one in-band length past the tube: `s − r` undecided on
    // the run's band, definitely positive on the least.
    let spine = tube.get() + in_band;
    record.band = BandRecord::Torus { frame, spine, tube };

    assert!(
        matches!(
            record.regulated(P3, run, |_| Ok::<(), ()>(())),
            Err(Unregulated::Spine(_))
        ),
        "the run's band does not decide this spine regular"
    );
    let crossed = record
        .regulated(P3, Band::least(), |_| Ok::<(), ()>(()))
        .expect("the least band decides it regular")
        .mint(run)
        .expect("and the mint on the run's band states it");
    let Surface::Torus { ring, .. } = crossed.surface else {
        panic!("a torus");
    };
    assert_eq!(ring.major_radius().to_bits(), spine.to_bits());
    assert!(
        ring.major_radius() - ring.minor_radius() < run.escalate(),
        "a ring whose half the run's band does not decide positive"
    );
}

/// **A fillet's battery decides predicate 3 once on every straight
/// link.** A box filleted on its twelve edges walks twelve one-link
/// chains, each a cylinder about a straight spine, and the battery's
/// trail holds the predicate's row twelve times.
///
/// Mutant: the battery handing `regulate` a `straight` that decides
/// nothing (`|_| Ok(())`) leaves every other row of the blend suites
/// green: the cylinder's own mint decides the same radius under its own
/// row, so the body is the same and only this trail tells.
#[test]
fn the_battery_decides_predicate_3_once_on_each_straight_link() {
    let body: topo::Body<f64> = sweep::test_support::block(1.0, 1.0, 1.0, Tol::witness());
    let req = sweep::blend::battery::BlendRequest {
        body: &body,
        edges: topo::query::all_edges(&body),
        size: Size::fixture(0.2),
    };
    let frame = Bracket::open();
    let verdict = sweep::blend::battery::run_battery(&req, band())
        .expect("the box at r = 0.2 is a valid fillet request");
    let trail = frame.finish();
    assert_eq!(verdict.chains.len(), 12, "twelve one-link chains");
    assert_eq!(
        trail.verdicts.iter().filter(|v| v.predicate == P3).count(),
        12,
        "predicate 3 decided once on each straight link"
    );
}
