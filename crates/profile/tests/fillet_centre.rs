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
/// a centre `ρ` from P). Where `run_in` is `None` the incoming anchor is
/// well up its leg and the outgoing one `run_out` past its joint; where
/// it is `Some`, the incoming anchor is that far before its joint and
/// the outgoing one well up its leg (`run_out` unread). The whole
/// design is authored rotated by `turn` and moved by `shift`.
struct Nested {
    built: Result<ProfileLoop<f64>, PathError<f64>>,
    /// The `[incoming, outgoing]` anchors.
    anchors: [Point2<f64>; 2],
    /// The carriers' centres, `[incoming, outgoing]`.
    centres: [Point2<f64>; 2],
}

/// Where a [`Nested`] design is authored: rotated by `turn` about the
/// origin, then moved by `shift`.
#[derive(Clone, Copy)]
struct Frame {
    turn: f64,
    shift: (f64, f64),
}

const HERE: Frame = Frame {
    turn: 0.0,
    shift: (0.0, 0.0),
};

fn nested(rho_in: f64, rho_out: f64, r: f64, run: f64) -> Nested {
    nested_at(rho_in, rho_out, r, None, run, HERE)
}

fn nested_at(
    rho_in: f64,
    rho_out: f64,
    r: f64,
    run_in: Option<f64>,
    run_out: f64,
    frame: Frame,
) -> Nested {
    nested_sweeping(rho_in, rho_out, r, 1.7, run_in, run_out, frame)
}

/// [`nested_at`] with the fillet sweeping `sweep` (1.7 rad there).
fn nested_sweeping(
    rho_in: f64,
    rho_out: f64,
    r: f64,
    sweep: f64,
    run_in: Option<f64>,
    run_out: f64,
    frame: Frame,
) -> Nested {
    let (sin, cos) = frame.turn.sin_cos();
    let place = |q: Point2<f64>| {
        Point2::new(
            cos * q.x - sin * q.y + frame.shift.0,
            sin * q.x + cos * q.y + frame.shift.1,
        )
    };
    let p = Point2::new(0.3, -0.2);
    let (al, be) = (0.4_f64, 0.4 + sweep);
    let (o1, o2) = (on(p, -rho_in, al), on(p, -rho_out, be));
    let (r1, r2) = (rho_in + r, rho_out + r);
    // The corner: the carriers' crossing farthest from the joint on the
    // leg whose anchor is placed well up it, measured along that leg.
    let crossings = geom_core::Circles2::new((o1, r1), (o2, r2)).crossings();
    let wrap = |x: f64| {
        (x + core::f64::consts::PI).rem_euclid(core::f64::consts::TAU) - core::f64::consts::PI
    };
    let farthest = |o: Point2<f64>, joint: f64, sense: f64| {
        crossings
            .map(|c| wrap(sense * ((c.y - o.y).atan2(c.x - o.x) - joint)))
            .into_iter()
            .fold(f64::MIN, f64::max)
    };
    let (head, next) = match run_in {
        None => {
            let past = farthest(o1, al, -1.0);
            assert!(past > 0.0, "the carriers cross past the incoming joint");
            (on(o1, r1, al - 0.5 * past), on(o2, r2, be + run_out / r2))
        }
        Some(run) => {
            let past = farthest(o2, be, 1.0);
            assert!(past > 0.0, "the carriers cross before the outgoing joint");
            (on(o1, r1, al - run / r1), on(o2, r2, be + 0.5 * past))
        }
    };
    let (o1, o2, head, next) = (place(o1), place(o2), place(head), place(next));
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
        anchors: [head, next],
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
    let (i, centre) = fillet(&lp, r);
    let n = lp.vertices().len();
    let end = lp.vertices()[(i + 1) % n];
    assert_eq!(
        (end.x.to_bits(), end.y.to_bits()),
        (short.anchors[1].x.to_bits(), short.anchors[1].y.to_bits()),
        "the fillet ends at the authored anchor, not at its joint {end:?}"
    );
    assert_eq!(n, 3, "no leg piece follows the fillet");
    // The fillet emitted is the one tangent at the anchor: its centre is
    // the anchor pushed in along its spoke to the offset circle, not the
    // offset circles' crossing a run away.
    let (o, a) = (short.centres[1], short.anchors[1]);
    let landed = Point2::new(
        o.x + (a.x - o.x) * rho_out / (rho_out + r),
        o.y + (a.y - o.y) * rho_out / (rho_out + r),
    );
    assert!(
        dist(centre, landed) <= 8.0 * f64::EPSILON,
        "the centre is the anchor's landed centre: {centre:?} against {landed:?}"
    );
    let long = nested(rho_in, rho_out, r, 3e5 * eps);
    let lp = long.built.expect("a run past the window builds");
    assert_eq!(
        lp.vertices().len(),
        4,
        "the run past the window is a leg piece"
    );
    match nested(rho_in, rho_out, r, 2e4 * eps).built {
        Err(PathError::Escalated { source, .. }) => {
            assert_eq!(source.predicate, Some(profile::Gate::FilletLegFit.erased()));
        }
        other => panic!("a run inside the window's band escalates at the fit, got {other:?}"),
    }
}

/// **A candidate that is never emitted does not decide the fillet.**
/// Arc × arc corners (r = 0.001, both legs nested) where the offset
/// pair's other centre has a fit in the band while the fillet's own
/// runs are decided. In B1 (733ε and 727ε at ε = 1e-6, the review's
/// body as authored) and B2 (a landing and 206ε at ε = 1e-9, both legs
/// clockwise) the rival
/// stands past the corner on one leg; in B3 (71ε and a landing at ε = 1e-6, both legs
/// counter-clockwise) it stands on the corner's side but overruns the
/// outgoing leg by 71ε. All three build; read the rival's fit and they
/// escalate `profile::Gate::FilletLegFit`.
#[test]
fn a_candidate_past_the_corner_does_not_decide_the_fillet() {
    let p = Point2::new;
    let bodies = [
        (
            "B1",
            1e-6_f64,
            ArcSweep::Cw,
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
            ArcSweep::Cw,
            (
                p(-0.5217524746829308, -1.5961503425510928),
                p(-0.5213754267800488, -1.5952240186932736),
            ),
            (
                p(-0.5217580462285307, -1.5961515554697876),
                p(-0.520771522392176, -1.5959557338211403),
            ),
        ),
        (
            "B3",
            1e-6_f64,
            ArcSweep::Ccw,
            (
                p(-0.23214281786419108, 0.6437609533145635),
                p(-0.23167336678949926, 0.6427151445059139),
            ),
            (
                p(-0.2320349419676984, 0.6436312871484048),
                p(-0.23185608931454457, 0.6446562641454875),
            ),
        ),
    ];
    for (what, eps, winding, (c1, head), (c2, next)) in bodies {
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
                    winding,
                    p: head,
                },
                0.001,
                Center {
                    c: c2,
                    winding,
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
    if tol().eps().to_bits() != test_utils::least_eps().to_bits() {
        test_utils::vacuity::stood_down(
            "short straight leg",
            "the design's run is 20ε at the least ε and is read only there",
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

/// **The coincident-carrier refusal's recourse, followed, builds.** On
/// the three arc × arc fixtures whose ρ is Zero, the sentence says the
/// radius equals the carrier's and names a smaller radius. Each step
/// below takes the refusal's own lever: an unvalued smaller radius is
/// halved, a valued one (an anchor fit's `radius_at_anchor`) is taken
/// as told; the chain ends in a build.
#[test]
fn the_coincident_carrier_recourse_is_followed_to_a_build() {
    for case in [
        [0.0, 0.2, -1.0, 0.3, 0.4, 0.2, 1.0, 0.3],
        [0.0, 0.2, 1.0, 0.3, 0.4, 0.2, -1.0, 0.3],
        [0.0, 0.2, 1.0, 0.3, 0.4, 0.2, 1.0, 0.3],
    ] {
        let err = arc_arc(case, 0.2).expect_err("a Zero ρ refuses");
        let said = err.to_string();
        assert!(
            said.contains("the radius equals the radius of") && said.contains("(0.2 m)"),
            "{case:?}: the sentence names the carrier's radius, got {said}"
        );
        let mut r = 0.2;
        let mut steps = Vec::new();
        let mut last = String::new();
        let built = (0..24).any(|_| match arc_arc(case, r) {
            Ok(_) => true,
            Err(e) => {
                last = format!("{e:?}");
                let levers: Vec<Option<Recourse>> =
                    corners(&e).iter().map(|c| c.reason.recourse()).collect();
                let valued = levers.iter().flatten().find_map(|l| match l {
                    Recourse::AnchorOrRadius {
                        radius: Some(x), ..
                    } => Some(crate::common::told(x)),
                    _ => None,
                });
                assert!(
                    valued.is_some() || levers.iter().flatten().any(|l| *l == Recourse::Radius),
                    "{case:?}: at r = {r} the refusal names no radius lever: {e}"
                );
                steps.push(r);
                r = valued.unwrap_or(r / 2.0);
                false
            }
        });
        if !built && test_utils::eps_row(tol().eps()) == "least" {
            // At the least ε the chain ends near a half turn: the run's
            // rounding reach (the admission floor's, half main's) does not
            // place the turn at any radius it reaches, a typed refusal.
            assert!(
                last.contains("NearHalfTurn"),
                "{case:?}: at the least ε the chain ends near a half turn: {last}"
            );
            test_utils::vacuity::stood_down(
                "the coincident carrier's recourse chain",
                "it ends near a half turn at the least ε",
            );
            continue;
        }
        assert!(
            built,
            "{case:?}: the radius levers, followed, build ({steps:?})"
        );
    }
}

/// **A Zero fit lands on the anchor on the incoming side too.** The
/// incoming leg nested at ρ = 1e-4 (R ≈ 0.6), its anchor 100ε before
/// the joint: the fillet starts AT the anchor and its stored sweep is
/// taken from there, so the stored arc reaches its end vertex; taken
/// from the joint, it would miss by about the run's `R/ρ` times ε.
#[test]
fn a_zero_fit_lands_on_the_incoming_anchor_too() {
    let eps = tol().eps();
    let design = nested_at(1e-4, 0.5, 0.6, Some(100.0 * eps), 0.1, HERE);
    let lp = design.built.expect("a run within the window builds");
    let (i, centre) = fillet(&lp, 0.6);
    let n = lp.vertices().len();
    let (start, end) = (lp.vertices()[i], lp.vertices()[(i + 1) % n]);
    assert_eq!(
        (start.x.to_bits(), start.y.to_bits()),
        (design.anchors[0].x.to_bits(), design.anchors[0].y.to_bits()),
        "the fillet starts at the incoming anchor"
    );
    // It is the fillet tangent at that anchor: its centre is the anchor
    // pushed in along its spoke to the offset circle.
    let (o, a) = (design.centres[0], design.anchors[0]);
    let landed = Point2::new(
        o.x + (a.x - o.x) * 1e-4 / (1e-4 + 0.6),
        o.y + (a.y - o.y) * 1e-4 / (1e-4 + 0.6),
    );
    assert!(
        dist(centre, landed) <= 8.0 * f64::EPSILON,
        "the centre is the incoming anchor's landed centre: {centre:?} against {landed:?}"
    );
    let Segment::Arc(arc) = lp.segments()[i] else {
        panic!("the fillet is an arc")
    };
    let (s, c) = arc.sweep.sin_cos();
    let (dx, dy) = (start.x - arc.centre.x, start.y - arc.centre.y);
    let reached = Point2::new(
        arc.centre.x + c * dx - s * dy,
        arc.centre.y + s * dx + c * dy,
    );
    let miss = dist(reached, end);
    assert!(
        miss < eps,
        "the stored arc from the anchor misses its end by {miss:e}"
    );
}

/// A [`nested`] corner whose two anchors both stand a short run past
/// their joints: `run_in` before the incoming joint and `run_out` after
/// the outgoing one.
fn nested_both(rho_in: f64, rho_out: f64, r: f64, run_in: f64, run_out: f64) -> Nested {
    let p = Point2::new(0.3, -0.2);
    let (al, be) = (0.4_f64, 2.1_f64);
    let (o1, o2) = (on(p, -rho_in, al), on(p, -rho_out, be));
    let (r1, r2) = (rho_in + r, rho_out + r);
    let (head, next) = (on(o1, r1, al - run_in / r1), on(o2, r2, be + run_out / r2));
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
        anchors: [head, next],
        centres: [o1, o2],
    }
}

/// **Where both legs fit Zero the fillet runs anchor to anchor.** Both
/// legs nested at ρ = 1e-4 (R ≈ 0.6), each anchor 100ε past its joint,
/// inside both windows: the fillet starts and ends at the authored
/// anchors, and it is the one tangent at the incoming anchor, its centre
/// that anchor's landed centre rather than the crossing a run away.
#[test]
fn where_both_legs_fit_zero_the_fillet_runs_anchor_to_anchor() {
    let (rho, r) = (1e-4, 0.6);
    let eps = tol().eps();
    let design = nested_both(rho, rho, r, 100.0 * eps, 100.0 * eps);
    let lp = design.built.expect("runs within both windows build");
    let (i, centre) = fillet(&lp, r);
    let n = lp.vertices().len();
    let (start, end) = (lp.vertices()[i], lp.vertices()[(i + 1) % n]);
    for (got, want, side) in [
        (start, design.anchors[0], "starts"),
        (end, design.anchors[1], "ends"),
    ] {
        assert_eq!(
            (got.x.to_bits(), got.y.to_bits()),
            (want.x.to_bits(), want.y.to_bits()),
            "the fillet {side} at its authored anchor"
        );
    }
    let (o, a) = (design.centres[0], design.anchors[0]);
    let landed = Point2::new(
        o.x + (a.x - o.x) * rho / (rho + r),
        o.y + (a.y - o.y) * rho / (rho + r),
    );
    assert!(
        dist(centre, landed) <= 8.0 * f64::EPSILON,
        "the centre is the incoming anchor's landed centre: {centre:?} against {landed:?}"
    );
}

/// **ρ in its band escalates; just past Kε it is decided.** On the
/// incoming fixture of the Zero row, r = R − 5ε puts ρ in the band
/// (`profile::Gate::FilletEnclosingCarrier` escalates) and r = R − 2Kε decides it
/// positive, so the corner answers in some other words.
#[test]
fn an_offset_radius_in_its_band_escalates_and_past_it_is_decided() {
    let case = [0.0, 0.2, -1.0, 0.3, 0.4, 0.2, 1.0, 0.3];
    let eps = tol().eps();
    match arc_arc(case, 0.2 - 5.0 * eps) {
        Err(PathError::Escalated { source, .. }) => {
            assert_eq!(
                source.predicate,
                Some(profile::Gate::FilletEnclosingCarrier.erased())
            );
        }
        other => panic!("ρ = 5ε escalates its classification, got {other:?}"),
    }
    let past = arc_arc(case, 0.2 - 2.0 * tol().k() * eps);
    if let Err(e) = &past {
        assert!(
            !matches!(e, PathError::Escalated { source, .. } if source.predicate == Some(profile::Gate::FilletEnclosingCarrier.erased()))
                && !crate::common::any_reason(e, |r| matches!(
                    r,
                    CornerReason::CoincidesWithLegCarrier { .. }
                )),
            "ρ = 2Kε is decided positive, got {e}"
        );
    }
}

/// **A design reads the same verdict wherever it is authored.** The
/// outgoing leg nested at ρ = 100Kε with a run of 1.5Kε past its joint:
/// the margin read at the centre is a hundredth of that, a Zero fit,
/// and the fillet lands on the anchor here, moved 500 m and rotated. A
/// fit read in metres along the leg would build a leg piece wherever
/// the joint's slide (about `u·s·R/ρ`) leaves the run past Kε.
#[test]
fn a_design_reads_the_same_verdict_moved_and_rotated() {
    let (eps, k) = (tol().eps(), tol().k());
    for frame in [
        HERE,
        Frame {
            turn: 0.0,
            shift: (500.0, -300.0),
        },
        Frame {
            turn: 0.7,
            shift: (0.0, 0.0),
        },
        Frame {
            turn: 2.3,
            shift: (-640.0, 410.0),
        },
    ] {
        let design = nested_at(0.5, 100.0 * k * eps, 0.6, None, 1.5 * k * eps, frame);
        let lp = design.built.unwrap_or_else(|e| {
            panic!(
                "turned {} moved {:?}: builds, got {e}",
                frame.turn, frame.shift
            )
        });
        assert_eq!(
            lp.vertices().len(),
            3,
            "turned {} moved {:?}: the fillet lands on the anchor",
            frame.turn,
            frame.shift
        );
    }
}

/// **The centre stands on both offset circles over the range.** Nested
/// arc × arc designs with R from 1e-2 to 1e2 and the outgoing ρ from
/// 0.1·R down to its band, authored here and moved 500 m and rotated:
/// every built fillet's centre is each leg's ρ from that leg's centre to
/// 16 roundings of the scene's magnitude. The offset circles cross well
/// apart in these designs; where they are decided tangent or cross near
/// tangency the centre is coarser
/// (`work/profile/two-offset-circles-crossing-near-tangency-place-a-fillet-centre-unread-by-any-gate.md`).
#[test]
fn the_centre_stands_on_both_offset_circles_over_the_range() {
    let (eps, k) = (tol().eps(), tol().k());
    let mut built = 0usize;
    for big in [1e-2, 1e-1, 1.0, 10.0, 100.0] {
        let mut rho = 0.1 * big;
        while rho >= 10.0 * k * eps {
            for frame in [
                HERE,
                Frame {
                    turn: 1.9,
                    shift: (400.0, -300.0),
                },
            ] {
                let rho_in = 0.5 * big;
                let design = nested_at(rho_in, rho, big - rho, None, 0.3 * big, frame);
                let Ok(lp) = design.built else { continue };
                built += 1;
                let (_, centre) = fillet(&lp, big - rho);
                // The design stands about P = (0.3, −0.2), so the scene's
                // magnitude is P's distance, the carriers' size and the move.
                let scale = 0.37 + 2.0 * big + frame.shift.0.hypot(frame.shift.1);
                for (leg, want) in [rho_in, rho].into_iter().enumerate() {
                    let miss = (dist(centre, design.centres[leg]) - want).abs();
                    assert!(
                        miss <= 16.0 * f64::EPSILON * scale,
                        "R = {big}, ρ = {rho:e}, frame {:?}: leg {leg}'s offset circle missed by \
                         {:.1} roundings of the scene",
                        frame.shift,
                        miss / (f64::EPSILON * scale)
                    );
                }
            }
            rho /= 10.0;
        }
    }
    assert!(built > 20, "the range builds ({built} designs)");
}

/// The review's six frames: here; moved 0.39 m; moved 500 m; rotated
/// 0.7; rotated 2.3 and moved to (900, −900); rotated −1.1 and moved 3 m.
const SIX: [Frame; 6] = [
    HERE,
    Frame {
        turn: 0.0,
        shift: (0.39, 0.0),
    },
    Frame {
        turn: 0.0,
        shift: (500.0, -300.0),
    },
    Frame {
        turn: 0.7,
        shift: (0.0, 0.0),
    },
    Frame {
        turn: 2.3,
        shift: (900.0, -900.0),
    },
    Frame {
        turn: -1.1,
        shift: (3.0, 0.0),
    },
];

/// What a door said: built (its loop's vertex count tells a leg piece
/// after the fillet from a landing on the anchor), or refused naming
/// its kind.
fn verdict(built: &Result<ProfileLoop<f64>, PathError<f64>>) -> String {
    match built {
        Ok(lp) => format!("built, {} vertices", lp.vertices().len()),
        Err(e) => match e {
            PathError::Escalated { source, .. } => format!("escalated {:?}", source.predicate),
            other => format!("refused {:?}", other.kind()),
        },
    }
}

/// **A fillet that turns a little reads one verdict in every frame.**
/// Two nested arc legs (ρ 0.5 and 0.3, r = 0.6) whose fillet sweeps
/// s = 3e-5 rad at ε = 1e-12, the outgoing run past the joint from 0 to
/// 30 W, W = K·ε·R/(ρ·s) the fit's window in run, in the review's six
/// frames. The centre slides along the thin lens between the offset
/// circles by its lever 1/s, and the joints with it; the fit reads the
/// landed fillet's clearance from the other leg, which carries neither,
/// so the six frames agree on every run: a landing below ε·R/(ρ·s), an
/// escalation in the band, a leg piece past it.
#[test]
fn a_fillet_that_turns_a_little_reads_one_verdict_in_every_frame() {
    if tol().eps().to_bits() != test_utils::least_eps().to_bits() {
        test_utils::vacuity::stood_down(
            "six frames",
            "the corner's turn of 3e-5 rad is decided at the least ε only",
        );
        return;
    }
    let (eps, k) = (tol().eps(), tol().k());
    let (rho, sweep, r) = (0.3, 3e-5, 0.6);
    let window = k * eps * (rho + r) / (rho * sweep);
    let mut verdicts = Vec::new();
    for run in [0.0, 0.03, 0.3, 3.0, 30.0] {
        let seen: Vec<String> = SIX
            .iter()
            .map(|&frame| {
                verdict(&nested_sweeping(0.5, rho, r, sweep, None, run * window, frame).built)
            })
            .collect();
        assert!(
            seen.iter().all(|v| *v == seen[0]),
            "run {run} W: the six frames differ: {seen:?}"
        );
        verdicts.push(seen[0].clone());
    }
    assert_eq!(
        verdicts,
        [
            "built, 3 vertices",
            "built, 3 vertices",
            "escalated Some(\"profile::Gate::FilletLegFit\")",
            "built, 4 vertices",
            "built, 4 vertices",
        ],
        "a landing, then the band, then a leg piece"
    );
}

/// **A fillet under a quarter turn reads its run by the sine of its
/// sweep.** A ray into a clockwise unit circle, the fillet of radius 0.5
/// outside it (ρ = R + r), turning about 6°: the fit on the ray is the
/// landed fillet's clearance from the circle's offset, which grows by
/// s = sin(sweep) per unit of run, so the window in run is K·ε/s, ten
/// times main's K·ε here. A run of 2Kε, which main kept as a leg piece,
/// escalates; ε/(2s) lands on the anchor; 2Kε/s is a leg piece.
#[test]
fn a_fillet_under_a_quarter_turn_reads_its_run_by_the_sine_of_its_sweep() {
    let (eps, k) = (tol().eps(), tol().k());
    let (big, r, a) = (1.0_f64, 0.5_f64, 6_f64.to_radians());
    let corner = Point2::new(big, 0.0);
    let dir = (-a.sin(), -a.cos());
    // The centre on the ray's offset and on the circle of radius R + r:
    // t, its foot's distance past the corner along the ray, is negative.
    let t =
        big * a.sin() - (big.powi(2) * a.sin().powi(2) + 2.0 * big * r * (1.0 - a.cos())).sqrt();
    let joint = Point2::new(corner.x + dir.0 * t, corner.y + dir.1 * t);
    let centre = Point2::new(joint.x + r * a.cos(), joint.y - r * a.sin());
    let foot = Point2::new(centre.x * big / (big + r), centre.y * big / (big + r));
    let s = ((joint.x - centre.x) * (foot.y - centre.y)
        - (joint.y - centre.y) * (foot.x - centre.x))
        .abs()
        / r.powi(2);
    assert!((s - 0.1).abs() < 0.02, "the fillet turns about 6°: s = {s}");
    let build = |run: f64| {
        let start = Point2::new(joint.x - dir.0 * run, joint.y - dir.1 * run);
        let w = tol();
        (|| {
            Ok(Open
                .at(start)
                .toward(dir.0, dir.1, w)?
                .fillet_arc(
                    r,
                    Center {
                        c: Point2::new(0.0, 0.0),
                        winding: ArcSweep::Cw,
                        p: on(Point2::new(0.0, 0.0), big, -1.0),
                    },
                    w,
                )?
                .line_to(Start, w)?
                .loop_
                .into_loop())
        })()
        .map_err(|e: PathError<f64>| e.refusal().clone())
    };
    let say = |run: f64| verdict(&build(run));
    assert_eq!(say(0.5 * eps / s), "built, 3 vertices", "ε/(2s) lands");
    assert_eq!(
        say(2.0 * k * eps),
        "escalated Some(\"profile::Gate::FilletLegFit\")",
        "2Kε is inside the window K·ε/s"
    );
    assert_eq!(
        say(2.0 * k * eps / s),
        "built, 4 vertices",
        "2Kε/s is a leg piece"
    );
}

/// The battery M body of the review's delta read (ε = 1e-9, r = 1, both
/// legs nested, a sweep of 1 rad): its incoming leg ends where the
/// landed centre stands 3ε of clearance short of the offset curves'
/// other crossing P′, 1.7468 m past its joint (`run_in` the incoming
/// anchor), and the fillet asked for is centred at (0.3, −0.2).
fn by_the_other_crossing(head: Point2<f64>) -> Result<ProfileLoop<f64>, PathError<f64>> {
    let w = tol();
    (|| {
        Ok(Open
            .arc_fillet_arc(
                Center {
                    c: Point2::new(-0.16053049700144253, -0.39470917115432524),
                    winding: ArcSweep::Ccw,
                    p: head,
                },
                1.0,
                Center {
                    c: Point2::new(0.36816062840792607, -0.49215428926345856),
                    winding: ArcSweep::Ccw,
                    p: Point2::new(-0.28813930757188855, 0.6300178873800774),
                },
                w,
            )?
            .line_to(Start, w)?
            .loop_
            .into_loop())
    })()
    .map_err(|e: PathError<f64>| e.refusal().clone())
}

/// **A leg that ends by the other crossing reads the distance between
/// the centres.** The landed fillet's clearance from the other leg is
/// zero at the asked centre P and again at the other crossing P′, so it
/// reads only where the landed centre is nearer P. The review's body
/// whose incoming leg ends 3ε of clearance short of P′ (a run of
/// 1.7468 m) builds the asked fillet with its run, and so does the same
/// body 0.3ε short, where a reading by the clearance landed the fillet
/// about P′, 0.55 m off. Read to the far crossing, the first refuses
/// and the second builds the other fillet.
#[test]
fn a_leg_that_ends_by_the_other_crossing_reads_the_distance_between_the_centres() {
    for (what, head) in [
        (
            "3ε short",
            Point2::new(0.9220243527353614, -1.433013075274562),
        ),
        (
            "0.3ε short",
            Point2::new(0.9220243470457347, -1.433013081206672),
        ),
    ] {
        let lp = by_the_other_crossing(head)
            .unwrap_or_else(|e| panic!("{what}: the asked fillet builds, got {e}"));
        let (_, centre) = fillet(&lp, 1.0);
        assert!(
            dist(centre, Point2::new(0.3, -0.2)) < 1e-9,
            "{what}: the fillet is the one asked for, centred at (0.3, −0.2), not {centre:?}"
        );
        assert_eq!(
            lp.vertices().len(),
            4,
            "{what}: the incoming leg's run stays"
        );
    }
}

/// **By the other crossing a design reads one verdict in every frame.**
/// The review's group 2520: a ray into a clockwise circle of radius
/// 0.6684, the fillet of radius 1 outside it turning 0.1 rad, the arc
/// leg ending 0.14 m past its joint, at the other crossing's joint to
/// rounding, the ray's run 3.005 µm. In the review's six frames it
/// builds the asked fillet, centred at (0.3, −0.2) moved with the frame,
/// with both runs.
#[test]
fn by_the_other_crossing_a_design_reads_one_verdict_in_every_frame() {
    let frames = [
        (0.0, (0.0, 0.0)),
        (0.0, (0.39, 0.11)),
        (0.0, (500.0, -300.0)),
        (0.7, (0.0, 0.0)),
        (2.3, (900.0, -900.0)),
        (-1.1, (0.02, 3.0)),
    ];
    let mut seen = Vec::new();
    for (turn, (tx, ty)) in frames {
        let (sin, cos) = f64::sin_cos(turn);
        let point = |x: f64, y: f64| Point2::new(cos * x - sin * y + tx, sin * x + cos * y + ty);
        let w = tol();
        let built = (|| {
            Ok(Open
                .at(point(1.2210621642072776, 0.189415574514985))
                .toward(
                    cos * -0.3894183423086505 - sin * 0.9210609940028851,
                    sin * -0.3894183423086505 + cos * 0.9210609940028851,
                    w,
                )?
                .fillet_arc(
                    1.0,
                    Center {
                        c: point(1.7918903552136336, 0.6150234156271451),
                        winding: ArcSweep::Cw,
                        p: point(1.1231548128257094, 0.4081592709642074),
                    },
                    w,
                )?
                .line_to(Start, w)?
                .loop_
                .into_loop())
        })()
        .map_err(|e: PathError<f64>| e.refusal().clone());
        let lp =
            built.unwrap_or_else(|e| panic!("turned {turn} moved ({tx}, {ty}): builds, got {e}"));
        let (_, centre) = fillet(&lp, 1.0);
        assert!(
            dist(centre, point(0.3, -0.2)) < 1e3 * tol().eps(),
            "turned {turn} moved ({tx}, {ty}): the asked fillet, not one centred at {centre:?}"
        );
        seen.push(lp.vertices().len());
    }
    assert!(
        seen.iter().all(|&n| n == seen[0]),
        "one verdict in all six frames: {seen:?}"
    );
}

/// **An undecided candidate the selection ranks first refuses.** The
/// review's body 536 at ε = 1e-6: the asked fillet fits (a landing and
/// 747ε), and the pair's other corner holds a candidate on its own
/// corner's side whose fit is in band (−8.087ε on its outgoing leg) and
/// whose total setback is the smaller. The S8 ladder ranks every
/// candidate whose fit was read and not decided Negative, so that one
/// ranks first: decided positive it would be the fillet built, so
/// whether the asked fillet is the answer is itself undecided, and the
/// door refuses on its fit. (Main decided it Negative in its old
/// currency and built the asked fillet.)
#[test]
fn an_undecided_candidate_the_selection_ranks_first_refuses() {
    if tol().eps().to_bits() != 1e-6_f64.to_bits() {
        test_utils::vacuity::stood_down("body 536", "the body is built about ε = 1e-6");
        return;
    }
    let w = tol();
    let built = (|| {
        Ok(Open
            .arc_fillet_arc(
                Center {
                    c: Point2::new(0.00027236817017991345, -0.00021168255026925953),
                    winding: ArcSweep::Ccw,
                    p: Point2::new(0.0012276139395498936, 0.00017355182008306846),
                },
                0.001,
                Center {
                    c: Point2::new(-0.0009621152614996436, 0.0019580234166221844),
                    winding: ArcSweep::Cw,
                    p: Point2::new(-0.000621312119460013, 0.0004972519703048917),
                },
                w,
            )?
            .line_to(Start, w)?
            .loop_
            .into_loop())
    })()
    .map_err(|e: PathError<f64>| e.refusal().clone());
    match built {
        Err(PathError::Escalated { source, .. }) => {
            assert_eq!(source.predicate, Some(profile::Gate::FilletLegFit.erased()));
            let shown = format!("{source:?}");
            assert!(
                shown.contains("-8.0867"),
                "the margin is the rival corner's, −8.087ε: {shown}"
            );
        }
        other => panic!("the rival ranked first refuses on its fit, got {other:?}"),
    }
}

/// Behind a built fillet an undecided candidate decides nothing: the
/// ladder ranks the fillet that fits ahead of it, and the corner builds.
/// One body of the review's structured battery per ε (family
/// `small-out/N`, frame A), each with an undecided corner-side
/// candidate ranked behind the asked fillet.
#[test]
fn behind_a_built_fillet_an_undecided_candidate_decides_nothing() {
    let eps = tol().eps();
    let line = if eps.to_bits() == 1e-6_f64.to_bits() {
        "AA bf907035edda4c6e bfa43588344ecd35 1 3fc10c9e3e765e4c bf99157454e353b6 3fb999999999999a 3f9f3ca9918e1990 bf955d2a47ad6c21 1 bf956c063005c05e 3fb0e9a11baecfa5"
    } else if eps.to_bits() == 1e-9_f64.to_bits() {
        "AA bf250a827821a982 bf39de1efb462563 1 3f55d2b612830810 bf300dbb179bbab1 3f50624dd2f1a9fc 3f33fddd29f48b3d bf2b588809d3bd9b 1 bf2ae81e9f72e669 3f45b9438a7b8a7f"
    } else if eps.to_bits() == test_utils::least_eps().to_bits() {
        "AA bf250a827821a982 bf39de1efb462563 1 3f55d2b612830810 bf300dbb179bbab1 3f50624dd2f1a9fc 3f33fddd29f48b3d bf2b588809d3bd9b 1 bf2ad982626c8bba 3f45bb66b8fb3c18"
    } else {
        test_utils::vacuity::stood_down("battery A", "a body is built about each pinned ε");
        return;
    };
    let lp = arc_arc_hex(line)
        .unwrap_or_else(|e| panic!("the asked fillet ranks first and builds: got {e}"));
    assert_eq!(
        lp.vertices().len(),
        4,
        "two arcs, the fillet, the closing line"
    );
}

/// A body of the review's random battery, `AA` form: hex `f64`s for
/// the incoming carrier's centre, its winding (`1` counter-clockwise),
/// its anchor, the radius, then the arrival carrier's centre, winding
/// and anchor.
fn arc_arc_hex(line: &str) -> Result<ProfileLoop<f64>, PathError<f64>> {
    let t: Vec<&str> = line.split_whitespace().collect();
    let f = |i: usize| f64::from_bits(u64::from_str_radix(t[i], 16).expect("hex"));
    let p = |i: usize| Point2::new(f(i), f(i + 1));
    let w = |i: usize| {
        if t[i] == "1" {
            ArcSweep::Ccw
        } else {
            ArcSweep::Cw
        }
    };
    let tol = tol();
    (|| {
        Ok(Open
            .arc_fillet_arc(
                Center {
                    c: p(1),
                    winding: w(3),
                    p: p(4),
                },
                f(6),
                Center {
                    c: p(7),
                    winding: w(9),
                    p: p(10),
                },
                tol,
            )?
            .line_to(Start, tol)?
            .loop_
            .into_loop())
    })()
    .map_err(|e: PathError<f64>| e.refusal().clone())
}

/// **Between two decided fillets the selection reads setbacks only.**
/// The review's random body 1097 at ε = 1e-6, about (853, −515): the
/// asked corner's fillet fits with a run, and the pair's other corner
/// holds a 0.01 rad sliver whose incoming leg ends where ending the
/// fillet would move its arc by 0.97ε. Pointwise it fits, a landing on
/// the incoming anchor, and the S8 ladder ranks it first by total
/// setback, so the door builds the sliver. Both are fillets of the
/// authored legs; the author reaches the other by authoring its corner.
/// (Main read the sliver's run along the leg, an overrun by 102ε, and
/// built the asked corner's fillet.)
#[test]
fn between_two_decided_fillets_the_selection_reads_setbacks_only() {
    if tol().eps().to_bits() != 1e-6_f64.to_bits() {
        test_utils::vacuity::stood_down("body 1097", "the body is built about ε = 1e-6");
        return;
    }
    let lp = arc_arc_hex(
        "AA 408a7d5efd79ab06 c07f5d62ec82c445 0 408aa93d6a8cccc2 c0801833263b1326 \
         3ff0000000000000 408aac297c278c43 c0801fa72444c781 1 408aa494adc837cc c0801d1588a0e783",
    )
    .unwrap_or_else(|e| panic!("builds, got {e}"));
    assert_eq!(
        lp.vertices().len(),
        3,
        "the sliver lands on the incoming anchor"
    );
    let (i, centre) = fillet(&lp, 1.0);
    let start = lp.vertices()[i];
    assert_eq!(
        (start.x.to_bits(), start.y.to_bits()),
        (0x408a_a93d_6a8c_ccc2, 0xc080_1833_263b_1326),
        "the fillet starts at the incoming anchor"
    );
    let sliver_centre = Point2::new(
        f64::from_bits(0x408a_a62b_21f4_6892),
        f64::from_bits(0xc080_10d0_19f8_432e),
    );
    assert!(
        dist(centre, sliver_centre) < 1e-6,
        "the sliver about the other corner, centred at {centre:?}"
    );
}

/// A lens of two circles of radius 60 whose fillet at its top corner is
/// the largest inscribed circle less `g/2`, so its offset circles cross
/// with external clearance `g` and the fillet turns nearly a half turn
/// (the review's body, r = ρ = 30). Both legs counter-clockwise, their
/// anchors 0.3 rad past the joints.
fn lens(r_less: f64, g: f64) -> Result<ProfileLoop<f64>, PathError<f64>> {
    let (big, r) = (60.0_f64, 30.0 - r_less);
    let d = 2.0 * (big - 30.0) - g;
    let (c1, c2) = (Point2::new(-d / 2.0, 0.0), Point2::new(d / 2.0, 0.0));
    let w = tol();
    (|| {
        Ok(Open
            .arc_fillet_arc(
                Center {
                    c: c1,
                    winding: ArcSweep::Ccw,
                    p: on(c1, big, -0.3),
                },
                r,
                Center {
                    c: c2,
                    winding: ArcSweep::Ccw,
                    p: on(c2, big, core::f64::consts::PI + 0.3),
                },
                w,
            )?
            .line_to(Start, w)?
            .loop_
            .into_loop())
    })()
    .map_err(|e: PathError<f64>| e.refusal().clone())
}

/// A cap of the circle of radius 60 cut by the chord `y = 20`, its
/// fillet at the chord's east end the largest inscribed circle (radius
/// 20) less `r_less`: the ray east along the chord, the arc
/// counter-clockwise over the top, its anchor 0.3 rad past the top.
fn cap(r_less: f64) -> Result<ProfileLoop<f64>, PathError<f64>> {
    let (big, h) = (60.0_f64, 20.0_f64);
    let r = (big - h) / 2.0 - r_less;
    let w = tol();
    (|| {
        Ok(Open
            .at(Point2::new(-10.0, h))
            .toward(1.0, 0.0, w)?
            .fillet_arc(
                r,
                Center {
                    c: Point2::new(0.0, 0.0),
                    winding: ArcSweep::Ccw,
                    p: on(
                        Point2::new(0.0, 0.0),
                        big,
                        core::f64::consts::FRAC_PI_2 + 0.3,
                    ),
                },
                w,
            )?
            .line_to(Start, w)?
            .loop_
            .into_loop())
    })()
    .map_err(|e: PathError<f64>| e.refusal().clone())
}

/// The largest radius a half-turn refusal names, where it is one.
fn half_turn(built: &Result<ProfileLoop<f64>, PathError<f64>>) -> Option<Option<f64>> {
    crate::common::half_turn_radius(built.as_ref().err()?)
}

/// **A fillet that turns nearly a half turn refuses in its own words,
/// on both doors.** The lens's fillet (arc × arc) and the cap's (line ×
/// arc) just under their largest inscribed circles: the offset curves
/// cross nearly tangentially, a rounding of either leg moves the arc's
/// middle along its normal by that rounding over 2·cos(sweep/2), past
/// the run's rounding reach at ε = 1e-12 and 1e-9, and each refuses
/// naming the largest radius that fits. A radius a third smaller turns
/// clear of the half turn and builds. A cap fillet whose cos(sweep/2) is
/// 0.15 refuses at 1e-12, which pins the factor: both legs' roundings
/// summed, not one leg's, and the session box for the arm.
#[test]
fn a_fillet_that_turns_nearly_a_half_turn_refuses_on_both_doors() {
    let eps = tol().eps();
    if eps > 1e-9 {
        test_utils::vacuity::stood_down(
            "half turn",
            "at ε = 1e-6 the rounding reach covers these fillets' lever",
        );
        return;
    }
    let k = tol().k();
    let lens_near = lens(0.0, 3.0 * k * eps);
    assert!(
        matches!(half_turn(&lens_near), Some(Some(r)) if (r - 30.0).abs() < 1e-6),
        "the lens refuses near the half turn naming about 30 m: {lens_near:?}"
    );
    let cap_near = cap(1e3 * eps);
    assert!(
        matches!(half_turn(&cap_near), Some(Some(r)) if (r - 20.0).abs() < 1e-9),
        "the cap refuses near the half turn naming 20 m: {cap_near:?}"
    );
    assert!(
        lens(10.0, 3.0 * k * eps).is_ok(),
        "a lens fillet of 20 m builds"
    );
    assert!(cap(7.0).is_ok(), "a cap fillet of 13 m builds");
    // The cap's fillet of 19.08 m has cos(sweep/2) = √((40 − 2r)/(120 − 2r))
    // = 0.15. At 1e-12 box/R is 0.197: the two legs' roundings summed
    // (`2·arm`) refuse it, and one leg's would build it.
    let between = cap(0.92);
    if eps <= test_utils::least_eps() {
        assert!(
            half_turn(&between).is_some(),
            "cos(sweep/2) = 0.15 refuses at the least ε: {between:?}"
        );
    } else {
        assert!(between.is_ok(), "cos(sweep/2) = 0.15 builds: {between:?}");
    }
}

/// **The half-turn refusal's largest radius builds.** Followed, the
/// radius the lens's and the cap's refusals name makes their offset
/// curves touch: the decided-tangent arm places one centre, reads no
/// crossing, and the fillet builds.
#[test]
fn the_half_turn_refusals_largest_radius_builds() {
    let eps = tol().eps();
    if eps > 1e-9 {
        test_utils::vacuity::stood_down("half turn", "no half-turn refusal at ε = 1e-6");
        return;
    }
    let k = tol().k();
    let g = 3.0 * k * eps;
    let Some(Some(largest)) = half_turn(&lens(0.0, g)) else {
        panic!("the lens refuses near the half turn")
    };
    let followed = lens(30.0 - largest, g);
    assert!(
        followed.is_ok(),
        "the lens at {largest} m builds: {followed:?}"
    );
    let Some(Some(largest)) = half_turn(&cap(1e3 * eps)) else {
        panic!("the cap refuses near the half turn")
    };
    let followed = cap(20.0 - largest);
    assert!(
        followed.is_ok(),
        "the cap at {largest} m builds: {followed:?}"
    );
}

/// A body of the review's batteries in its hex form: `AA` (arc × arc),
/// `LA` (a ray into an arc) or `AL` (an arc onto a ray), with the
/// radius replaced by `radius` where one is given.
fn body_hex(line: &str, radius: Option<f64>) -> Result<ProfileLoop<f64>, PathError<f64>> {
    let t: Vec<&str> = line.split_whitespace().collect();
    let f = |i: usize| f64::from_bits(u64::from_str_radix(t[i], 16).expect("hex"));
    let p = |i: usize| Point2::new(f(i), f(i + 1));
    let w = |i: usize| {
        if t[i] == "1" {
            ArcSweep::Ccw
        } else {
            ArcSweep::Cw
        }
    };
    let tol = tol();
    (|| {
        let lp = match t[0] {
            "AA" => Open
                .arc_fillet_arc(
                    Center {
                        c: p(1),
                        winding: w(3),
                        p: p(4),
                    },
                    radius.unwrap_or(f(6)),
                    Center {
                        c: p(7),
                        winding: w(9),
                        p: p(10),
                    },
                    tol,
                )?
                .line_to(Start, tol)?,
            "LA" => Open
                .at(p(1))
                .toward(f(3), f(4), tol)?
                .fillet_arc(
                    radius.unwrap_or(f(5)),
                    Center {
                        c: p(6),
                        winding: w(8),
                        p: p(9),
                    },
                    tol,
                )?
                .line_to(Start, tol)?,
            "AL" => Open
                .arc_fillet(
                    Center {
                        c: p(1),
                        winding: w(3),
                        p: p(4),
                    },
                    radius.unwrap_or(f(6)),
                    tol,
                )?
                .toward(f(7), f(8), tol)?
                .to(p(9), tol)?
                .line_to(Start, tol)?,
            other => panic!("no body form {other}"),
        };
        Ok(lp.loop_.into_loop())
    })()
    .map_err(|e: PathError<f64>| e.refusal().clone())
}

/// **The half-turn refusal's radius builds when followed.** Ten of the
/// review's battery S bodies at ε = 1e-12 (sweeps from π − 0.38 to
/// π − 0.001, arc × arc and arc onto a ray, legs nested or outside),
/// each refusing near a half turn: the radius each sentence prints, typed
/// back, builds. On these the touching radius's fillet overruns the
/// legs, so the sentence names the clearing radius.
#[test]
fn the_half_turn_radius_builds_when_followed_on_the_reviews_bodies() {
    if tol().eps().to_bits() != test_utils::least_eps().to_bits() {
        test_utils::vacuity::stood_down(
            "battery S",
            "the bodies refuse near a half turn at the least ε",
        );
        return;
    }
    for line in [
        "AA bfc48c436950df89 bfd942ea41628082 1 3ff3897740d2b3ef 3fc83edc36f57c34 3ff0000000000000 3fe332b56004ddad bfc8d5014eb03316 1 bfe566357fb6b973 bfde929e72f170ff",
        "AA bfc48c436950df89 bfd942ea41628082 1 3ff3897740d2b3ef 3fc83edc36f57c34 3ff0000000000000 3fe326ec17b26d86 bfc5c43294ab07ec 1 bfe497077c245252 bfe1bc38ace4216a",
        "AA bfc48c436950df89 bfd942ea41628082 1 3ff3897740d2b3ef 3fc83edc36f57c34 3ff0000000000000 3fe2c56f59414fb8 bfbc81094c532093 1 bfe1bc77e2359ffd bfe781d1db87f4b9",
        "AA bfc48c436950df89 bfd942ea41628082 1 3ff3897740d2b3ef 3fc83edc36f57c34 3ff0000000000000 3fe27aa810beab0c bfb60064406b1b45 1 bfe01687838605ec bfe9e51240c1a7f4",
        "AA bfc48c436950df89 bfd942ea41628082 1 3ff3897740d2b3ef 3fc83edc36f57c34 3ff0000000000000 3fe27227c8633251 bfb55d0956889ccb 1 bfdfd2b1f682e8eb bfea200db51f0b6d",
        "AL bfc48c436950df89 bfd942ea41628082 1 3ff3897740d2b3ef 3fc83edc36f57c34 3ff0000000000000 3f947a87cda55869 bfeffe5c95658d96 bfe643feef4fb83c bfdae09a523627c3",
        "AL bfc48c436950df89 bfd942ea41628082 1 3ff3897740d2b3ef 3fc83edc36f57c34 3ff0000000000000 3fd2e9cd95baba30 bfee921dd42f09bb bfe314561202c3e9 bfe5f8865bb3923e",
        "AL bfc48c436950df89 bfd942ea41628082 1 3ff3897740d2b3ef 3fc83edc36f57c34 3ff0000000000000 3fd85501ca516947 bfed98dae27b8f7d bfe1905ab4a69e90 bfe87c4645a7d156",
        "AL bfc48c436950df89 bfd942ea41628082 1 3ff3897740d2b3ef 3fc83edc36f57c34 3ff0000000000000 3fd8dd22e28e2802 bfed7c849bf55262 bfe16667854d8195 bfe8baabf6de8ae1",
        "AA 4004d23b774fac41 3fe8c0e33d0fdadf 0 3ff3897740bf6f6a 3fc83edc3862103b 3ff0000000000000 3fe27aa810beab0c bfb60064406b1b45 1 bfe01687838605ec bfe9e51240c1a7f4",
    ] {
        let refused = body_hex(line, None).expect_err("refuses near a half turn");
        let Some(Some(named)) = crate::common::half_turn_radius(&refused) else {
            panic!("a half-turn refusal naming a radius: {refused}")
        };
        body_hex(line, Some(named))
            .unwrap_or_else(|e| panic!("the radius named, {named}, builds: got {e}"));
    }
}
