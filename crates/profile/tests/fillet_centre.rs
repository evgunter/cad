//! **A fillet against a circular leg is placed and decided by its
//! centre.** The centre stands on both offset circles to the rounding
//! of the scene, however short the offset radius ρ; a ρ within ε of
//! zero refuses in its own words on either leg; and the fit on a
//! circular leg is read at the centre, so a nested leg's run shorter
//! than `ε·R/ρ` is no run and the fillet ends at the authored anchor.
//! (`crates/profile/README.md`, "Enclosing tangency".)
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::{arc_arc, corners, line_arc, tol};
use geom_core::Point2;
use profile::{
    ArcSweep, Center, CornerReason, FilletLeg, Open, PathError, ProfileLoop, Recourse, Segment,
    Start,
};

fn on(o: Point2<f64>, r: f64, a: f64) -> Point2<f64> {
    Point2::new(o.x + r * a.cos(), o.y + r * a.sin())
}

fn dist(a: Point2<f64>, b: Point2<f64>) -> f64 {
    (a.x - b.x).hypot(a.y - b.y)
}

/// A nested arc × arc corner built about its fillet: the fillet of
/// radius `r` centred at `P = (0.3, −0.2)`, both legs counter-clockwise
/// with offset radii `rho_in` and `rho_out` (each carrier `ρ + r` about
/// a centre `ρ` from P), the incoming anchor well up its leg and the
/// outgoing anchor `run` along its leg past the outgoing joint.
struct Nested {
    built: Result<ProfileLoop<f64>, PathError<f64>>,
    /// The outgoing anchor.
    next: Point2<f64>,
    /// The carriers' centres, `[incoming, outgoing]`.
    centres: [Point2<f64>; 2],
}

fn nested(rho_in: f64, rho_out: f64, r: f64, run: f64) -> Nested {
    let p = Point2::new(0.3, -0.2);
    let (al, be) = (0.4_f64, 2.1_f64);
    let (o1, o2) = (on(p, -rho_in, al), on(p, -rho_out, be));
    let (r1, r2) = (rho_in + r, rho_out + r);
    // The corner on the incoming carrier past the joint (at `al`): the
    // carriers' crossing whose angle from the joint is largest.
    let d = dist(o1, o2);
    let a = (d * d + r1 * r1 - r2 * r2) / (2.0 * d);
    let h = (r1 * r1 - a * a).sqrt();
    let u = ((o2.x - o1.x) / d, (o2.y - o1.y) / d);
    let past = [1.0, -1.0]
        .map(|s| {
            let c = Point2::new(o1.x + u.0 * a - s * u.1 * h, o1.y + u.1 * a + s * u.0 * h);
            (al - (c.y - o1.y).atan2(c.x - o1.x) + core::f64::consts::PI)
                .rem_euclid(core::f64::consts::TAU)
                - core::f64::consts::PI
        })
        .into_iter()
        .fold(f64::MIN, f64::max);
    assert!(
        past > 0.0,
        "the fixture's carriers cross past the incoming joint"
    );
    let head = on(o1, r1, al - 0.5 * past);
    let next = on(o2, r2, be + run / r2);
    let w = tol();
    let built = (|| {
        Ok(Open
            .arc_fillet_arc(
                Center {
                    c: o1,
                    winding: ArcSweep::Ccw,
                    p: head,
                },
                r,
                Center {
                    c: o2,
                    winding: ArcSweep::Ccw,
                    p: next,
                },
                w,
            )?
            .line_to(Start, w)?
            .loop_
            .into_loop())
    })()
    .map_err(|e: PathError<f64>| e.refusal().clone());
    Nested {
        built,
        next,
        centres: [o1, o2],
    }
}

/// The stored fillet of radius `r` (its radius stored to the bit), and
/// the index of its start vertex.
fn fillet(lp: &ProfileLoop<f64>, r: f64) -> (usize, Point2<f64>) {
    lp.segments()
        .iter()
        .enumerate()
        .find_map(|(i, s)| match s {
            Segment::Arc(arc) if arc.radius.to_bits() == r.to_bits() => Some((i, arc.centre)),
            _ => None,
        })
        .expect("the fillet is stored with its own radius")
}

/// **A ρ within ε of zero refuses in its own words, on whichever leg
/// carries it**: arc × arc on the incoming leg, on the outgoing leg and
/// on both, and line × arc. The payload names the side and carries ρ,
/// the margin decided; the recourse is the radius.
#[test]
fn a_zero_offset_radius_refuses_in_its_own_words_on_either_leg() {
    let incoming = arc_arc([0.0, 0.2, -1.0, 0.3, 0.4, 0.2, 1.0, 0.3], 0.2);
    let outgoing = arc_arc([0.0, 0.2, 1.0, 0.3, 0.4, 0.2, -1.0, 0.3], 0.2);
    let both = arc_arc([0.0, 0.2, 1.0, 0.3, 0.4, 0.2, 1.0, 0.3], 0.2);
    let line_then_arc = line_arc(1.0, 0.8, ArcSweep::Ccw, 1.0, 1.0);
    for (what, built, want) in [
        ("arc x arc, incoming", incoming, Some(FilletLeg::Incoming)),
        ("arc x arc, outgoing", outgoing, Some(FilletLeg::Outgoing)),
        ("arc x arc, both", both, None),
        ("line x arc", line_then_arc, Some(FilletLeg::Outgoing)),
    ] {
        let err = built.expect_err(what);
        let found = corners(&err).iter().find_map(|c| match &c.reason {
            CornerReason::CoincidesWithLegCarrier {
                side,
                offset_radius,
                ..
            } => Some((
                *side,
                crate::common::told(offset_radius),
                c.reason.recourse(),
            )),
            _ => None,
        });
        let Some((side, rho, recourse)) = found else {
            panic!("{what}: expected the coincident-carrier entry, got {err}")
        };
        assert_eq!(side, want, "{what}: the side whose ρ is zero");
        assert!(
            rho.abs() < tol().eps(),
            "{what}: ρ {rho:e} is the margin decided"
        );
        assert_eq!(recourse, Some(Recourse::Radius), "{what}");
    }
}

/// **A short offset radius places the centre on both offset circles.**
/// With ρ = 1e-3 on the outgoing leg the centre's distance from each
/// carrier's centre is that leg's ρ to a few roundings of the unit
/// scene; a centre placed by the difference of squares would miss the
/// short circle by about `u·d²/ρ`, which here is a hundred times more.
#[test]
fn a_short_offset_radius_places_the_centre_on_both_offset_circles() {
    let (rho_in, rho_out, r) = (0.5, 1e-3, 0.6);
    let fixture = nested(rho_in, rho_out, r, 0.1);
    let lp = fixture.built.expect("a decided ρ builds");
    let (_, centre) = fillet(&lp, r);
    let floor = 8.0 * f64::EPSILON;
    for (k, rho) in [rho_in, rho_out].into_iter().enumerate() {
        let miss = (dist(centre, fixture.centres[k]) - rho).abs();
        assert!(
            miss <= floor,
            "leg {k}: the centre misses its offset circle by {miss:e}, floor {floor:e}"
        );
    }
}

/// **A nested leg's fit is read at the centre.** On the outgoing leg of
/// offset radius ρ = 1e-4 inside a carrier of R ≈ 0.6, a run past the
/// joint of 100ε is no run: the margin decided is `ρ·Δθ = ρ·run/R`, a
/// hundredth of ε, so the fillet ends AT the authored anchor, to the
/// bit, and no leg piece follows it. A run of `3·10⁵·ε`, past
/// `K·ε·R/ρ`, leaves its piece; one of `2·10⁴·ε` is in the band.
#[test]
fn a_nested_run_shorter_than_its_window_ends_the_fillet_at_the_anchor() {
    let (rho_in, rho_out, r) = (0.5, 1e-4, 0.6);
    let eps = tol().eps();
    let short = nested(rho_in, rho_out, r, 100.0 * eps);
    let lp = short.built.expect("a run within the window builds");
    let (i, _) = fillet(&lp, r);
    let n = lp.vertices().len();
    let end = lp.vertices()[(i + 1) % n];
    assert_eq!(
        (end.x.to_bits(), end.y.to_bits()),
        (short.next.x.to_bits(), short.next.y.to_bits()),
        "the fillet ends at the authored anchor, not at its joint {end:?}"
    );
    assert_eq!(n, 3, "no leg piece follows the fillet");
    let long = nested(rho_in, rho_out, r, 3e5 * eps);
    let lp = long.built.expect("a run past the window builds");
    assert_eq!(
        lp.vertices().len(),
        4,
        "the run past the window is a leg piece"
    );
    match nested(rho_in, rho_out, r, 2e4 * eps).built {
        Err(PathError::Escalated { source, .. }) => {
            assert_eq!(source.predicate, Some("fillet_leg_fit"));
        }
        other => panic!("a run inside the window's band escalates at the fit, got {other:?}"),
    }
}

/// **A candidate that rounds nothing does not decide the fillet.** Two
/// arc × arc corners (r = 0.001, both legs clockwise and nested) whose
/// offset pair's other centre stands past the corner on one leg (its
/// reach decided Negative) with its fit in the band, while the fillet's
/// own runs are decided: B1's are 733ε and 727ε at ε = 1e-6, B2 lands
/// on one anchor and runs 206ε on the other at ε = 1e-9. Both build;
/// read the rival's fit and they escalate `fillet_leg_fit`.
#[test]
fn a_candidate_past_the_corner_does_not_decide_the_fillet() {
    let p = Point2::new;
    let bodies = [
        (
            "B1",
            1e-6_f64,
            (
                p(1.754697229249029, 0.7254182426348718),
                p(1.7539796718192038, 0.7264520111041111),
            ),
            (
                p(1.7546213527906935, 0.7256409457375187),
                p(1.7556777937596943, 0.7254255657440445),
            ),
        ),
        (
            "B2",
            1e-9_f64,
            (
                p(-0.5217524746829308, -1.5961503425510928),
                p(-0.5213754267800488, -1.5952240186932736),
            ),
            (
                p(-0.5217580462285307, -1.5961515554697876),
                p(-0.520771522392176, -1.5959557338211403),
            ),
        ),
    ];
    for (what, eps, (c1, head), (c2, next)) in bodies {
        if tol().eps().to_bits() != eps.to_bits() {
            test_utils::vacuity::stood_down(
                what,
                "the body is built about its own ε; other rows read other gates on it",
            );
            continue;
        }
        let built = Open
            .arc_fillet_arc(
                Center {
                    c: c1,
                    winding: ArcSweep::Cw,
                    p: head,
                },
                0.001,
                Center {
                    c: c2,
                    winding: ArcSweep::Cw,
                    p: next,
                },
                tol(),
            )
            .map_err(|e| e.refusal().clone());
        let lp = built
            .and_then(|path| Ok(path.line_to(Start, tol())?.loop_.into_loop()))
            .unwrap_or_else(|e| panic!("{what}: the fillet's own runs are decided, got {e}"));
        fillet(&lp, 0.001);
    }
}

/// **A short straight leg runs along its authored direction.** Line ×
/// nested arc at ε = 1e-12 (r = 0.1, ρ = 3e-10), the line's run past its
/// joint 20ε: the corner and the line's anchor are 8.2 µm apart, so a
/// direction re-derived from them 500 m out carries 7e-9 rad and moves
/// the centre `r` times that along the line. Read along the authored
/// direction, the design builds where it is authored and moved 500 m.
#[test]
fn a_short_straight_leg_reads_the_same_fit_in_any_frame() {
    if tol().eps().to_bits() != 1e-12_f64.to_bits() {
        test_utils::vacuity::stood_down(
            "short straight leg",
            "the design's run is 20ε at ε = 1e-12 and is read only there",
        );
        return;
    }
    let p = Point2::new;
    for shift in [p(0.0, 0.0), p(500.0, -300.0)] {
        let at = |x: f64, y: f64| p(x + shift.x, y + shift.y);
        let built = (|| {
            Ok(Open
                .at(at(0.12210609939250015, 0.018941834249286273))
                .toward(0.3894183423086505, -0.9210609940028851, tol())?
                .fillet_arc(
                    0.1,
                    Center {
                        c: at(0.02999999991975035, -0.019999999710932546),
                        winding: ArcSweep::Cw,
                        p: at(0.027080047680861634, -0.11995736031495514),
                    },
                    tol(),
                )?
                .line_to(Start, tol())?
                .loop_
                .into_loop())
        })()
        .map_err(|e: PathError<f64>| e.refusal().clone());
        let lp = built.unwrap_or_else(|e| panic!("moved by {shift:?}: the design builds, got {e}"));
        fillet(&lp, 0.1);
    }
}
