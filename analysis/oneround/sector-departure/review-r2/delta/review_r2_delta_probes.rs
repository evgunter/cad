//! REVIEW r2 DELTA PROBES (PR 7942 at 200d80338f): what the reach and the
//! arm let out after the fix pass. The reaches are minted with the
//! test-support `of_chord`; every reading below is of the public surface.

use geom_brep::sector_shape::CornerArm;
use geom_brep::{EdgeReach, decide_at_lever};
use geom_core::{Band, Margin, Point3, Sign, Vec3};

fn band() -> Band {
    Band::new(1e-9, 1e-8).unwrap()
}

/// **E4.** A placed reach's bounds leave through `outside_the_arm()` with
/// no gap, and the plain door decides them: a reading the gap refuses is
/// served definite.
#[test]
fn probe_a_placed_reach_is_read_without_its_gap() {
    let o = Point3::<f64>::origin();
    let at = Point3::new(0.0, 5e-9, 0.0);
    let placed = EdgeReach::of_chord(o, o + Vec3::new(1.0, 0.0, 0.0)).placed_at(at);
    let x = 1.2e-8;
    let with = placed.decide(("r2", "r2_straddle"), |l| Margin::levered(x, l), band());
    let without = decide_at_lever(
        ("r2", "r2_straddle"),
        placed.outside_the_arm(),
        |l| Margin::levered(x, l),
        band(),
    );
    eprintln!(
        "R2D placed reach: gap {:?}; with its gap {:?}; through outside_the_arm() {:?}",
        placed.gap(),
        with.as_ref().map(|d| d.sign).map_err(|e| e.predicate),
        without.as_ref().map(|d| d.sign).map_err(|e| e.predicate)
    );
    assert!(with.is_err());
    assert_eq!(without.map(|d| d.sign), Ok(Sign::Positive));
}

/// **E6.** The arm's two bounds leave through a named reading
/// (`decide_levered_reading` returns the margin it decided on: `1·l` at
/// the bound from below for a definite sign), through `EdgeReach::decide`
/// (public, a closure handed each bound), and as the lesser of the two
/// reaches' `outside_the_arm()`.
#[test]
fn probe_the_arms_length_still_leaves() {
    let o = Point3::<f64>::origin();
    let (a, b) = (
        EdgeReach::of_chord(o, o + Vec3::new(3.0, 0.0, 0.0)),
        EdgeReach::of_chord(o, o + Vec3::new(0.0, 2.0, 0.0)),
    );
    let arm = CornerArm::try_of(a, b).unwrap();
    let read = arm
        .decide_levered_reading(("r2", "r2_straddle"), 1.0, band())
        .unwrap();
    let seen = std::cell::Cell::new(0.0);
    let _ = b.decide(
        ("r2", "r2_straddle"),
        |l| {
            seen.set(l.length());
            Margin::levered(1.0, l)
        },
        band(),
    );
    let lesser = a.outside_the_arm().min(b.outside_the_arm());
    eprintln!(
        "R2D arm length: through decide_levered_reading {:?}; through EdgeReach::decide's closure {}; as the lesser outside_the_arm() {}",
        read.margin.diagnostic_f64_for_error_text(),
        seen.get(),
        lesser.below().length()
    );
    assert_eq!(seen.get(), 2.0);
    assert_eq!(lesser.below().length(), 2.0);
}
