//! REVIEW r2 PROBES (PR 7942 at 9ddf29ccd9), through `geom_brep`'s public
//! surface only (no `fixture`, no `of_chord`): what the arm type and the
//! reach type hold, and what they do not.

use geom_brep::sector_shape::CornerArm;
use geom_brep::{EdgeReach, LeverBounds};
use geom_core::{Band, Lever, Margin, Point3};
use std::cell::RefCell;

/// A reach minted through the one mint, `EdgeReach::of_edge`, for the
/// unit segment from `from` along x, with whatever lever the caller hands
/// in as "the region's far distance".
fn minted(from: Point3<f64>, above: Lever<f64>) -> EdgeReach<f64> {
    let (line, len) = geom::Line::chord(from, from + geom_core::Vec3::new(1.0, 0.0, 0.0));
    EdgeReach::of_edge(&geom::Curve3::Line(line), (0.0, len), from, above)
}

/// **C2, "no accessor".** The arm's both bounds leave through the door
/// the type is read by: `CornerArm::decide` hands its closure the
/// `Lever` at each bound. They are also `a.bounds().min(b.bounds())`,
/// every piece of which is public.
#[test]
fn probe_the_arms_lengths_leave_through_its_own_door() {
    let o = Point3::origin();
    let (a, b) = (
        minted(o, Lever::session_box()),
        minted(o, Lever::session_box()).read_from(o),
    );
    let arm = CornerArm::of(a, b);
    let seen = RefCell::new(Vec::new());
    let _ = arm.decide(
        ("review_r2_probe", "review_r2_probe_straddle"),
        |l| {
            seen.borrow_mut().push(l.length());
            Margin::levered(1.0, l)
        },
        Band::new(1e-9, 2e-9).unwrap(),
    );
    let outside = a.bounds().min(b.bounds());
    eprintln!(
        "R2PROBE arm lengths read out through decide: {:?}; rebuilt outside the type: below {} above {}",
        seen.borrow(),
        outside.below().length(),
        outside.above().length()
    );
    assert!(!seen.borrow().is_empty());
}

/// **C2, "one mint".** The mint takes the reach of a line or a circle arc
/// as its `above` argument and returns it `Exact`: a unit segment minted
/// with the session box's lever reaches the session box, exactly, as far
/// as the type knows.
#[test]
fn probe_the_one_mint_takes_a_line_reach_as_an_argument() {
    let r = minted(Point3::origin(), Lever::session_box());
    eprintln!("R2PROBE a unit segment's minted reach: {:?}", r.bounds());
    assert!(matches!(r.bounds(), LeverBounds::Exact(l) if l.length() > 1.0));
}

/// **C3.** Two reaches read one ulp apart, through the public mint and the
/// public constructor: what a production build does.
#[test]
fn probe_an_arm_from_points_one_ulp_apart() {
    let p = Point3::new(1.7144164703288824, 0.0, 0.0);
    let q = Point3::new(1.7144164703288827, 0.0, 0.0);
    let l = Lever::session_box;
    let got = std::panic::catch_unwind(|| CornerArm::of(minted(p, l()), minted(q, l())));
    eprintln!(
        "R2PROBE CornerArm::of on reaches one ulp apart: {}",
        if got.is_err() { "PANIC" } else { "an arm" }
    );
}

/// **C5.** `read_from` re-homes any reach to any point, however far: the
/// pivot check then passes, and the arm is `[max(below − d, 0), above + d]`.
/// Here the two reaches are read 1000 apart: nothing asks how far.
#[test]
fn probe_read_from_silences_the_pivot_check_at_any_distance() {
    let o = Point3::<f64>::origin();
    let far = Point3::new(1000.0, 0.0, 0.0);
    let unit = |from| minted(from, Lever::session_box());
    let (a, b) = (unit(o), unit(far));
    let arm = CornerArm::of(a, b.read_from(a.from()));
    let seen = RefCell::new(Vec::new());
    let got = arm.decide(
        ("review_r2_probe", "review_r2_probe_straddle"),
        |l| {
            seen.borrow_mut().push(l.length());
            Margin::levered(1e-3, l)
        },
        Band::new(1e-9, 2e-9).unwrap(),
    );
    eprintln!(
        "R2PROBE read_from 1000 away: arm bounds {:?}, verdict {:?}",
        seen.borrow(),
        got.as_ref().map(|d| d.sign)
    );
    // The bound from below falls to 0, so the door straddles: a refusal.
    assert!(got.is_err());
}
