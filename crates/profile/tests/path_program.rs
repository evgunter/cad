//! **LIB-SWITCH-P: profiles-as-programs v2, the profile half.**
//!
//! The mandated differential pin (spec §3d) rides on `common::pinned`,
//! which every closing verb in the corpus already funnels through — so
//! `path_differential.rs`, `path_property.rs` and this file together pin
//! record→replay bit-identity over the WHOLE typed-surface corpus, not a
//! sample. This suite adds what that blanket cannot express:
//!
//! - the ONE census smoke row (LIB-RESPELL item 2): the §2c re-spell
//!   made the typed surface and the replay driver call the SAME kernel
//!   binders, so the V2 drift-proofing census — the dedicated semantic
//!   rows, the tour shapes, the random-chain generator — became a
//!   tautology and RETIRED onto `the_fused_family_records_and_replays`
//!   below (the mapping: every retired row's (state, verb) pairs are a
//!   subset of the arms that composite chain plus the differential and
//!   property suites' blanket `pinned` exercise);
//! - the fused-family recording shapes: every §2c chain — entry fused
//!   verb, mid-chain `Radius` arc extension, the arc-arrival close —
//!   records the ONE fused vocabulary, and its steps keep authored data
//!   only;
//! - the driver's own refusal surface: the Transition class (a step
//!   that does not follow, which the typed surface cannot write)
//!   against the Path class (geometry refuses under this binding).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;

use common::{coverage_corpus, owned_spans, pinned, pinned_constructed};
use geom_core::Point2;
use geom_core::Tol;
use profile::{
    ArcMode, ArcSweep, ClosedLoop, End, Open, PathError, ProfileLoop, RadiusRole, ReplayError,
    ReplayErrorKind, Start, Step, Target, TipState, Verb, replay,
};

/// The recorded program of a chain, kept alongside its pinned loop.
fn program_of(closed: &ClosedLoop<f64>) -> Vec<Step<f64>> {
    closed.program.clone()
}

/// Each step as `Debug` renders it — the comparable form of a
/// recording, `Step` carrying no `PartialEq`.
fn rendered(program: &[Step<f64>]) -> Vec<String> {
    program.iter().map(|step| format!("{step:?}")).collect()
}

/// Every verb a program names, in order — the readable half of a step
/// inventory assertion.
fn verbs(program: &[Step<f64>]) -> Vec<Verb> {
    program.iter().map(Step::verb).collect()
}

/// Every arc mode a program names, in step order — the two fused
/// verbs' incoming and arrival specs counted separately.
///
/// Exhaustive on [`Step`], with the spec-free verbs named rather than
/// swept into a trailing arm: which verbs carry an arc spec is the one
/// thing this helper assumes, and a verb that GAINS one has to be
/// adjudicated here rather than silently falling out of reach.
fn arc_modes(program: &[Step<f64>]) -> Vec<ArcMode> {
    let mut out = Vec::new();
    for step in program {
        match step {
            Step::ArcTo(spec) | Step::FilletArc { spec, .. } | Step::ArcFillet { spec, .. } => {
                out.push(spec.mode());
            }
            Step::ArcFilletArc { spec, spec2, .. } => {
                out.push(spec.mode());
                out.push(spec2.mode());
            }
            Step::FilletOne {
                from: profile::FilletFrom::Arc(spec),
                ..
            } => out.push(spec.mode()),
            Step::FilletOne {
                from: profile::FilletFrom::Ahead,
                ..
            }
            | Step::At(_)
            | Step::Angle(_)
            | Step::Toward { .. }
            | Step::Tangent
            | Step::Cusp
            | Step::Turn(_)
            | Step::Line(_)
            | Step::LineTo(_)
            | Step::LineToCoordinate { .. }
            | Step::EllipseTo { .. }
            | Step::ArcOnto(_)
            | Step::Fillet { .. }
            | Step::FarEndTo(_)
            | Step::CloseTo
            | Step::Circle { .. }
            | Step::CircleSplit { .. }
            | Step::Ellipse { .. }
            | Step::Rectangle { .. } => {}
        }
    }
    out
}

// ------------------------------------------------------------------
// §3d — the four dedicated semantic rows
// ------------------------------------------------------------------

fn validate_ok(lp: &ProfileLoop<f64>) {
    use profile::{Profile, SketchPlane};
    Profile::new(SketchPlane::xy(), vec![lp.clone()])
        .validate(Tol::witness())
        .expect("the replayed loop validates");
}

/// **The census smoke row** — the one survivor of the V2 differential
/// census (LIB-RESPELL item 2). One composite chain exercises the §2c
/// family end to end: the fused ENTRY verb, an interior arc arrival
/// (a directed point at the hard anchor), the `Radius` arc extension
/// off it, straight arrivals via the uniform binders, a sharp `Sweep`
/// leg, ray extension off a leg end, and a straight close. Its recorded program must replay to the
/// SAME bits — which, now that both surfaces call one kernel, is the
/// tautology the census retired into; this row smokes the plumbing
/// (recording, driver arms, the state walk) rather than proving two
/// implementations equivalent.
/// A tip state's identifier, which the lattice refusal writes, is the
/// name its declaration gives it.
#[test]
fn every_tip_state_is_identified_by_its_declared_name() {
    for state in profile::test_support::every_state() {
        assert_eq!(state.identifier(), format!("{state:?}"));
    }
}

#[test]
fn the_fused_family_records_and_replays_bit_identically() {
    use profile::{ArcSide, Center, Radius, Sweep};
    let closed = Open
        .arc_fillet(
            Center {
                c: Point2::new(0.0, 0.0),
                winding: ArcSweep::Ccw,
                p: Point2::new(5.0, 0.0),
            },
            0.5,
            Tol::witness(),
        )
        .unwrap()
        .at(Point2::new(0.0, 3.0), Tol::witness())
        .unwrap()
        .toward(-1.0, 0.0, Tol::witness())
        .unwrap()
        .line(3.0, Tol::witness())
        .unwrap()
        .line_to(Start, Tol::witness())
        .unwrap();
    assert_eq!(
        verbs(&program_of(&closed)),
        vec![
            Verb::ArcFillet,
            Verb::At,
            Verb::Toward,
            Verb::Line,
            Verb::LineTo
        ]
    );
    // The steps kept authored data only: the fused step stores the
    // carrier spec verbatim, the binders their own arguments.
    match closed.program[0] {
        Step::ArcFillet {
            spec: profile::ArcData::Center { c, winding, target },
            radius,
        } => {
            assert_eq!(c.x.to_bits(), 0.0_f64.to_bits());
            assert_eq!(winding, ArcSweep::Ccw);
            assert!(matches!(target, Target::Point(p) if p.x.to_bits() == 5.0_f64.to_bits()));
            assert_eq!(radius.to_bits(), 0.5_f64.to_bits());
        }
        ref other => panic!("expected the fused ArcFillet step, got {other:?}"),
    }
    validate_ok(&pinned(closed));

    // The wider walk: a Sweep leg, ray extension off its end, an
    // interior Center arrival, and the Radius arc extension off its
    // directed point — recorded and replayed to the bit (`pinned` is
    // the assertion).
    let walk = Open
        .at(Point2::new(0.0, 0.0))
        .angle(0.0, Tol::witness())
        .unwrap()
        .arc_to(
            Sweep {
                r: 2.0,
                side: ArcSide::Left,
                angle: 0.6,
            },
            Tol::witness(),
        )
        .unwrap()
        .tangent()
        .fillet(0.2, Tol::witness())
        .unwrap()
        .at(Point2::new(4.0, 3.0), Tol::witness())
        .unwrap()
        .toward(0.0, 1.0, Tol::witness())
        .unwrap()
        .fillet_arc(
            0.25,
            Center {
                c: Point2::new(2.0, 6.0),
                winding: ArcSweep::Ccw,
                p: Point2::new(2.0, 9.0),
            },
            Tol::witness(),
        )
        .unwrap()
        .tangent()
        .arc_fillet(
            Radius {
                r: 3.0,
                side: ArcSide::Left,
            },
            0.25,
            Tol::witness(),
        )
        .unwrap()
        .at(Point2::new(1.0, 4.0), Tol::witness())
        .unwrap()
        .toward(0.0, -1.0, Tol::witness())
        .unwrap()
        .line(3.0, Tol::witness())
        .unwrap()
        .line_to(Start, Tol::witness())
        .unwrap();
    assert_eq!(
        verbs(&program_of(&walk)),
        vec![
            Verb::At,
            Verb::Angle,
            Verb::ArcTo,
            Verb::Tangent,
            Verb::Fillet,
            Verb::At,
            Verb::Toward,
            Verb::FilletArc,
            Verb::Tangent,
            Verb::ArcFillet,
            Verb::At,
            Verb::Toward,
            Verb::Line,
            Verb::LineTo
        ]
    );
    validate_ok(&pinned(walk));
}

/// **The MID-CHAIN Radius arc-extension row** (see
/// `path::DirectedIncoming`). An entry fused verb with an interior
/// `Center` arrival, continued off the resulting directed point by
/// `.tangent().arc_fillet(Radius { .. })` and its binders, comes out as
/// [`ArcFilletArc` (entry `Center`), `Tangent`, `ArcFillet` (`Radius`),
/// binders, legs]; the `Radius` names the carrier the tip already runs on
/// (`r = |anchor − centre| = 3`, centre right of Cw travel), so the
/// recorded program and the typed elaboration are the same geometry and
/// replay to the same bits (`pinned` asserts it).
#[test]
fn the_mid_chain_radius_row_records_and_replays() {
    use profile::{ArcSide, Center, Radius};
    let closed = Open
        .arc_fillet_arc(
            Center {
                c: Point2::new(0.0, 0.0),
                winding: ArcSweep::Ccw,
                p: Point2::new(5.0, 0.0),
            },
            0.5,
            Center {
                c: Point2::new(0.0, 7.0),
                winding: ArcSweep::Cw,
                p: Point2::new(0.0, 4.0),
            },
            Tol::witness(),
        )
        .unwrap()
        .tangent()
        .arc_fillet(
            Radius {
                r: 3.0,
                side: ArcSide::Right,
            },
            0.3,
            Tol::witness(),
        )
        .unwrap()
        .at(Point2::new(-2.0, 2.0), Tol::witness())
        .unwrap()
        .toward(0.0, -1.0, Tol::witness())
        .unwrap()
        .line(1.0, Tol::witness())
        .unwrap()
        .line_to(Start, Tol::witness())
        .unwrap();
    assert_eq!(
        verbs(&program_of(&closed)),
        vec![
            Verb::ArcFilletArc,
            Verb::Tangent,
            Verb::ArcFillet,
            Verb::At,
            Verb::Toward,
            Verb::Line,
            Verb::LineTo
        ]
    );
    match closed.program[2] {
        Step::ArcFillet {
            spec: profile::ArcData::Radius { r, side },
            radius,
        } => {
            assert_eq!(r.to_bits(), 3.0_f64.to_bits(), "|anchor − centre|");
            assert_eq!(side, profile::ArcSide::Right, "Cw travel = centre right");
            assert_eq!(radius.to_bits(), 0.3_f64.to_bits());
        }
        ref other => panic!("expected the Radius arc-extension fused step, got {other:?}"),
    }
    validate_ok(&pinned(closed));
}

/// **A whole loop in ONE fused step**: the eye — arc-carrier entry,
/// fillet, arc-arrival close — is authored by a single
/// `arc_fillet_arc(Center { .. }, r, Center { .., p: Start })` and so
/// records as exactly one `ArcFilletArc` step, whose payload is the two
/// authored carrier specs and the radius; that program replays to the
/// same bits.
#[test]
fn the_eye_is_one_fused_step() {
    use profile::Center;
    let tip = 0.75f64.sqrt();
    let closed = Open
        .arc_fillet_arc(
            Center {
                c: Point2::new(-0.5, 0.0),
                winding: ArcSweep::Ccw,
                p: Point2::new(0.0, -tip),
            },
            0.35,
            Center {
                c: Point2::new(0.5, 0.0),
                winding: ArcSweep::Ccw,
                p: Start,
            },
            Tol::witness(),
        )
        .unwrap();
    assert_eq!(verbs(&program_of(&closed)), vec![Verb::ArcFilletArc]);
    match closed.program[0] {
        Step::ArcFilletArc {
            spec,
            radius,
            spec2,
        } => {
            assert!(matches!(
                spec,
                profile::ArcData::Center { target: Target::Point(p), .. }
                    if p.y.to_bits() == (-tip).to_bits()
            ));
            assert_eq!(radius.to_bits(), 0.35_f64.to_bits());
            assert!(matches!(
                spec2,
                profile::ArcData::Center {
                    target: Target::Start,
                    ..
                }
            ));
        }
        ref other => panic!("expected the fused ArcFilletArc step, got {other:?}"),
    }
    validate_ok(&pinned(closed));
}

/// **A partial path reports the prefix of the program it publishes.**
///
/// `PartialPath::recorded` is what lets a caller writing a notation
/// beside a recording address the verb it has just called without
/// counting the ones before it, so the claim it has to carry is
/// exactly this: after every verb of a chain, the steps so far ARE the
/// finished program's prefix, one step per verb, binders included.
///
/// The chain mixes the shapes that could break the correspondence — a
/// leg, an arc, a `fillet` binder (a verb that records a step and
/// emits geometry only when the next one resolves it), a re-entry pair
/// and the closer. A `recorded` that omitted binder steps, or that
/// answered a step late, moves every prefix after the omission and
/// reds here.
///
/// Steps are compared through `Debug`, which renders every authored
/// field of a step and prints an `f64` as its shortest round-tripping
/// form — so two steps that render alike hold the same authored
/// numbers.
#[test]
fn a_partial_path_reports_the_prefix_of_the_program_it_publishes() {
    use profile::{ArcSide, Sweep};
    let t = Tol::witness();
    let mut prefixes: Vec<Vec<String>> = Vec::new();
    let path = Open.at(Point2::new(0.0, 0.0));
    prefixes.push(rendered(path.recorded()));
    let path = path.angle(0.0, t).unwrap();
    prefixes.push(rendered(path.recorded()));
    let path = path
        .arc_to(
            Sweep {
                r: 2.0,
                side: ArcSide::Left,
                angle: 0.6,
            },
            t,
        )
        .unwrap();
    prefixes.push(rendered(path.recorded()));
    let path = path.tangent();
    prefixes.push(rendered(path.recorded()));
    let path = path.fillet(0.2, t).unwrap();
    prefixes.push(rendered(path.recorded()));
    let path = path.at(Point2::new(4.0, 3.0), t).unwrap();
    prefixes.push(rendered(path.recorded()));
    let path = path.toward(0.0, 1.0, t).unwrap();
    prefixes.push(rendered(path.recorded()));
    let path = path.line(3.0, t).unwrap();
    prefixes.push(rendered(path.recorded()));
    let closed = path.line_to(Start, t).unwrap();

    let program = rendered(&program_of(&closed));
    assert_eq!(
        verbs(&program_of(&closed)),
        vec![
            Verb::At,
            Verb::Angle,
            Verb::ArcTo,
            Verb::Tangent,
            Verb::Fillet,
            Verb::At,
            Verb::Toward,
            Verb::Line,
            Verb::LineTo
        ],
        "the chain this row walks, binders and all"
    );
    assert_eq!(
        program.len(),
        prefixes.len() + 1,
        "one step per verb, and the closing verb records the last one"
    );
    for (i, prefix) in prefixes.iter().enumerate() {
        assert_eq!(
            prefix.len(),
            i + 1,
            "the path had recorded {} verbs, so it holds {} steps",
            i + 1,
            i + 1
        );
        assert_eq!(
            prefix.as_slice(),
            &program[..=i],
            "the prefix after verb {} is the published program's own prefix",
            i + 1
        );
    }
    validate_ok(&pinned(closed));
}

/// **`circle`'s two-pole lowering.** The primitive is a ONE-STEP
/// complete-loop program; the ±x poles and the unit bulges are its
/// private lowering, and the replay reproduces them from `(centre, r)`
/// alone.
#[test]
fn circle_is_a_one_step_program_that_replays_to_its_two_poles() {
    let closed = profile::circle(Point2::new(1.5, -2.25), 0.75, Tol::witness()).unwrap();
    assert_eq!(verbs(&program_of(&closed)), vec![Verb::Circle]);
    assert_eq!(
        closed.program.len(),
        1,
        "a circle program is exactly one step"
    );
    let lowered = pinned_constructed(closed);
    assert_eq!(lowered.vertices().len(), 2);
    assert_eq!(lowered.vertices()[0].x.to_bits(), 2.25_f64.to_bits());
    assert_eq!(lowered.vertices()[1].x.to_bits(), 0.75_f64.to_bits());
    assert_eq!(
        sweep_of(&lowered.clone().into_loop(), 0).to_bits(),
        (4.0 * geom_core::Real::atan(1.0_f64)).to_bits(),
        "a semicircle, lowered from the bulge 1"
    );
    assert_eq!(
        lowered.constructed_joints(),
        &[0, 1],
        "the form constructs its two joints: one carrier continuing through each"
    );
    validate_ok(&lowered.clone().into_loop());
}

/// **`circle_split`'s declared subdivision (LIB-SWITCH corpus ruling).**
/// One carrier, `n` structural vertices: the program is one step, the
/// replay reproduces the lowering from `(centre, r, n, phase)` alone,
/// every bulge is `tan(π/(2n))`, and every joint is constructed — one
/// carrier continuing through it, exactly `circle`'s posture.
#[test]
fn circle_split_is_a_one_step_program_with_structural_seams() {
    let closed =
        profile::circle_split(Point2::new(1.0, 0.5), 0.4, 3, 0.25, Tol::witness()).unwrap();
    assert_eq!(verbs(&program_of(&closed)), vec![Verb::CircleSplit]);
    let lowered = pinned_constructed(closed);
    assert_eq!(lowered.vertices().len(), 3, "n vertices, n arcs");
    // Expected values through the SAME libm-pure trig the lowering uses
    // (geom-core `Real`; std's tan/sin_cos may differ by an ulp).
    let expected_bulge = geom_core::Real::tan(std::f64::consts::PI / 6.0);
    for k in 0..lowered.segments().len() {
        assert_eq!(
            sweep_of(&lowered.clone().into_loop(), k).to_bits(),
            (4.0 * geom_core::Real::atan(expected_bulge)).to_bits()
        );
    }
    // Vertex k at centre + r·(cos θ_k, sin θ_k), θ_k = phase + k·2π/n.
    for (k, v) in lowered.vertices().iter().enumerate() {
        let theta = 0.25 + (k as f64) * std::f64::consts::TAU / 3.0;
        let (s, c) = geom_core::Real::sin_cos(theta);
        assert_eq!(v.x.to_bits(), (1.0 + 0.4 * c).to_bits());
        assert_eq!(v.y.to_bits(), (0.5 + 0.4 * s).to_bits());
    }
    assert_eq!(
        lowered.constructed_joints(),
        &[0, 1, 2],
        "every structural subdivision is a constructed joint of the one carrier"
    );
    validate_ok(&lowered.clone().into_loop());
}

/// `circle_split` refusals: the radius gate is `circle`'s own (funnel
/// row `profile::Gate::PathCircleRadius`), and n < 2 is the structural
/// [`PathError::CircleSplitCount`] class.
#[test]
fn circle_split_refuses_nonpositive_radius_and_tiny_counts() {
    let _tol = Tol::witness().get();
    match profile::circle_split(Point2::new(0.0, 0.0), 0.0, 4, 0.0, Tol::witness()) {
        Err(PathError::NonpositiveCircleRadius { .. }) => {}
        other => panic!("r = 0 must refuse as NonpositiveCircleRadius, got {other:?}"),
    }
    match profile::circle_split(Point2::new(0.0, 0.0), 1.0, 1, 0.0, Tol::witness()) {
        Err(PathError::CircleSplitCount { n: 1 }) => {}
        other => panic!("n = 1 must refuse as CircleSplitCount, got {other:?}"),
    }
    // n = 2 is legal — the smallest subdivision, circle's own count.
    let two = profile::circle_split(Point2::new(0.0, 0.0), 1.0, 2, 0.0, Tol::witness()).unwrap();
    assert_eq!(pinned(two).vertices().len(), 2);
}

/// **`rectangle`'s lowering (PATHS-DESIGN §1a).** One step keeps the
/// centre, width and height as written; the replay lowers them to four
/// legs counterclockwise from the lower-left corner, the seam at that
/// corner, and no joint is constructed tangent.
#[test]
fn rectangle_is_a_one_step_program_from_its_lower_left_corner() {
    let closed = profile::rectangle(Point2::new(1.0, -2.0), 3.0, 0.5, Tol::witness()).unwrap();
    assert_eq!(verbs(&program_of(&closed)), vec![Verb::Rectangle]);
    match closed.program.as_slice() {
        [
            Step::Rectangle {
                centre,
                width,
                height,
            },
        ] => assert_eq!(
            (centre.x, centre.y, *width, *height),
            (1.0, -2.0, 3.0, 0.5),
            "the step stores what was written"
        ),
        other => panic!("a rectangle program is one rectangle step, got {other:?}"),
    }
    let lowered = pinned_constructed(closed);
    let corners: Vec<(f64, f64)> = lowered.vertices().iter().map(|v| (v.x, v.y)).collect();
    assert_eq!(
        corners,
        vec![(-0.5, -2.25), (2.5, -2.25), (2.5, -1.75), (-0.5, -1.75)],
        "counterclockwise from the lower-left corner"
    );
    assert!(
        lowered
            .clone()
            .into_loop()
            .segments()
            .iter()
            .all(|s| matches!(s, profile::Segment::Line)),
        "four straight legs"
    );
    assert_eq!(
        lowered.constructed_joints(),
        &[] as &[usize],
        "every corner is a junction the form does not construct tangent"
    );
    validate_ok(&lowered.clone().into_loop());
}

/// `rectangle` refuses a width or height that is not definitely
/// positive, naming the side (funnel row `profile::Gate::PathRectangleSide`): zero
/// and negative are refusals, and a side the funnel cannot classify —
/// an `f64` inside the band, an interval straddling zero — escalates
/// on that row.
#[test]
fn rectangle_refuses_a_nonpositive_side() {
    use geom_core::Interval;
    let eps = Tol::witness().get().eps;
    let o = Point2::new(0.0, 0.0);
    for (w, h, which) in [
        (0.0, 1.0, "width"),
        (-1.0, 1.0, "width"),
        (1.0, -2.0, "height"),
        (1.0, 0.0, "height"),
    ] {
        match profile::rectangle(o, w, h, Tol::witness()) {
            Err(PathError::NonpositiveRectangleSide { side, .. }) => {
                assert_eq!(side, which, "w = {w}, h = {h} refuses on its {which}");
            }
            other => panic!("w = {w}, h = {h} must refuse NonpositiveRectangleSide, got {other:?}"),
        }
    }
    match profile::rectangle(o, 5.0 * eps, 1.0, Tol::witness()) {
        Err(PathError::Escalated { source, .. }) => assert_eq!(
            source.predicate,
            Some(profile::Gate::PathRectangleSide.erased()),
            "an f64 width inside the band escalates on the rectangle's row"
        ),
        other => panic!("an f64 width inside the band must escalate, got {other:?}"),
    }
    let at = Point2::new(
        Interval::from_bounds(0.0, 0.0),
        Interval::from_bounds(0.0, 0.0),
    );
    let straddle = Interval::from_bounds(-1e-3, 1e-3);
    match profile::rectangle(
        at,
        Interval::from_bounds(1.0, 1.0),
        straddle,
        Tol::witness(),
    ) {
        Err(PathError::Escalated { source, .. }) => assert_eq!(
            source.predicate,
            Some(profile::Gate::PathRectangleSide.erased()),
            "a height straddling zero escalates on the rectangle's row"
        ),
        other => panic!("a height straddling zero must escalate, got {other:?}"),
    }
}

/// **The half-disc equator through the lattice's own spelling** (the
/// need `arc_continue` served, re-authored — BOOL-10, Ev's ruling of
/// 2026-09-13: the sixth round already admits adjacent same-carrier
/// arcs as constructed tangent joints, so no second verb and no split form
/// is needed). Two quarter arcs on ONE carrier: the first authored
/// (`arc_to(Bulge { .. })`, bulge tan(π/8)), the second
/// `.tangent().arc_to(End { p })` — its joint DECLARED, its arc derived
/// from the inherited tangent and the authored target. The table is
/// the one the retired verb produced, bit for bit: the equator vertex
/// is the authored `(0.5, 0)` exactly, and the derived bulge is the
/// value `arc_continue` derived (measured before its removal:
/// `0x3fda827999fcef33`, one ulp above tan(π/8) — the tangent-chord
/// derivation's rounding, which both spellings share). The one
/// difference from the retired verb is the joint: DECLARED now.
#[test]
fn the_equator_through_arc_to_end_is_arc_continues_table_bit_for_bit() {
    use profile::Bulge;
    let q = std::f64::consts::FRAC_PI_8.tan();
    let closed = Open
        .at(Point2::new(0.0, -0.5))
        .arc_to(
            Bulge {
                p: Point2::new(0.5, 0.0),
                b: q,
            },
            Tol::witness(),
        )
        .unwrap()
        .tangent()
        .arc_to(
            End {
                p: Point2::new(0.0, 0.5),
            },
            Tol::witness(),
        )
        .unwrap()
        .line_to(Start, Tol::witness())
        .unwrap();
    assert_eq!(
        verbs(&program_of(&closed)),
        vec![
            Verb::At,
            Verb::ArcTo,
            Verb::Tangent,
            Verb::ArcTo,
            Verb::LineTo
        ],
    );
    let lowered = pinned_constructed(closed);
    assert_eq!(lowered.vertices().len(), 3);
    let v1 = lowered.vertices()[1];
    assert_eq!(
        (v1.x.to_bits(), v1.y.to_bits()),
        (0.5f64.to_bits(), 0.0f64.to_bits()),
        "the equator vertex is the authored point exactly"
    );
    let sweep_from = |b: f64| (4.0 * geom_core::Real::atan(b)).to_bits();
    assert_eq!(
        sweep_of(&lowered.clone().into_loop(), 0).to_bits(),
        sweep_from(q)
    );
    assert_eq!(
        sweep_of(&lowered.clone().into_loop(), 1).to_bits(),
        sweep_from(f64::from_bits(0x3fda827999fcef33)),
        "the arc is lowered from the retired verb's derived bulge, bit for bit (got {:#x})",
        sweep_of(&lowered.clone().into_loop(), 1).to_bits()
    );
    assert_eq!(lowered.constructed_joints(), &[1], "the joint is declared");
    validate_ok(&lowered.clone().into_loop());
}

// ------------------------------------------------------------------
// The replay-coverage census (LIB-RTABLE)
// ------------------------------------------------------------------

/// **Every verb the transition table declares is exercised by a
/// record→replay round-trip.** The failure class this pins is a row
/// whose DRIVER projection silently stops working: the four-projection
/// invariant makes a deleted ROW a compile error everywhere, but a row
/// that keeps its typed method while its arm goes missing or
/// over-strict still compiles, and the only thing standing behind that
/// direction is a test that actually replays the verb.
///
/// The census is anchored on [`Verb::ALL`], projected from the same
/// declaration as the rows, so it cannot fall behind a verb the table
/// gains — a new verb with no corpus chain fails HERE, by name, rather
/// than quietly acquiring an unpinned arm. (`.turn(δ)` is the standing
/// example: its round-trip rows were retired with the V2 census in
/// 68d80104 and nothing replaced them, leaving the (DirectedPoint,
/// Turn) arm pinned by nothing until this row.)
///
/// Granularity is honest: this is verb coverage, not per-arm coverage.
/// The arms of a multi-row verb are covered here only where the corpus
/// happens to reach both states; what is NOT possible is a verb with
/// no replayed arm at all.
#[test]
fn every_table_verb_is_replayed_by_the_corpus() {
    let mut seen: Vec<Verb> = Vec::new();
    for closed in coverage_corpus() {
        seen.extend(verbs(&closed.program));
        // The round-trip itself: replay the recording, bit-identical.
        pinned(closed);
    }
    let missing: Vec<&Verb> = Verb::ALL.iter().filter(|v| !seen.contains(v)).collect();
    assert!(
        missing.is_empty(),
        "these table verbs are declared but never replayed by the corpus: {missing:?} \
         — every row's driver arm must be exercised by a record->replay chain, \
         so add one to `coverage_corpus` (see this test's rustdoc)"
    );
}

/// **Every verb names itself in the authoring spelling, and no two
/// verbs name themselves the same.**
///
/// `Verb`'s `Display` is what a sentence about a step an API reader
/// authored renders it through (the kernel's own refusals that name a
/// step's verb; a GUI words a verb for a person itself), so the two
/// ways it can silently stop being that are the two
/// this row pins, both anchored on [`Verb::ALL`] so a verb the table
/// gains arrives pinned:
///
/// - a word that is the VARIANT IDENTIFIER — what a `stringify!` in
///   the macro, or a plain `Debug` forward, would give. The author
///   wrote `line_to`; a refusal naming `LineTo` is naming the table's
///   coordinate, which is [`ReplayError`]'s sentence and not this one;
/// - a word SHARED with another verb, which a copied literal on a new
///   row gives. Two rows rendering alike makes the refusal ambiguous
///   about which step it is refusing, and nothing else in the tree
///   would notice.
#[test]
fn every_verb_says_its_authoring_spelling_and_says_it_uniquely() {
    let mut said: Vec<(String, Verb)> = Vec::new();
    for verb in Verb::ALL {
        let word = verb.to_string();
        assert_ne!(
            word,
            format!("{verb:?}"),
            "`{verb:?}` renders as its own variant identifier — the authoring \
             spelling is the word a person wrote, and the identifier is what \
             `ReplayError` deliberately renders instead"
        );
        if let Some((_, other)) = said.iter().find(|(w, _)| *w == word) {
            panic!(
                "`{verb:?}` and `{other:?}` both say \"{word}\" — a refusal naming \
                 that word cannot say which step it refused"
            );
        }
        said.push((word, *verb));
    }
}

/// **Every verb says what it does in one sentence, and has a state it
/// follows.**
///
/// A reader hovering a verb is shown [`Verb::meaning`] and the tip
/// states [`Verb::states`] lists. The table's grammar makes a verb
/// without a `means` literal a compile error, but not an empty or
/// run-on one, and it admits a verb declared with no rows at all —
/// a verb the reader could pick and that follows nothing. Both are
/// held here, over [`Verb::ALL`], so a verb the table gains arrives
/// checked.
#[test]
fn every_verb_says_what_it_does_in_one_sentence_and_follows_some_state() {
    for verb in Verb::ALL {
        let meaning = verb.meaning();
        let body = meaning.strip_suffix('.').unwrap_or_else(|| {
            panic!("`{verb:?}`'s meaning {meaning:?} does not end as a sentence")
        });
        assert!(
            body.chars().next().is_some_and(char::is_uppercase),
            "`{verb:?}`'s meaning {meaning:?} does not start as a sentence"
        );
        assert!(
            !body.contains(". ") && !body.contains('\n'),
            "`{verb:?}`'s meaning {meaning:?} is more than one sentence"
        );
        assert!(
            !verb.states().is_empty(),
            "`{verb:?}` has no row at any tip state, so nothing it follows can be said"
        );
    }
}

/// **Every arc mode the vocabulary declares is exercised by a
/// record→replay round-trip.**
///
/// The mode travels INSIDE a verb, so the verb census above cannot see
/// it: `ArcTo` is replayed by one chain whatever the other modes
/// do, and a mode whose dispatcher arm goes missing or over-strict
/// takes nothing red with it. This row is that arm's only standing
/// pressure, anchored on [`ArcMode::ALL`] and therefore unable to fall
/// behind a mode the vocabulary gains.
///
/// Granularity is honest for the same reason the verb census's is:
/// this is mode coverage, not (state, mode) coverage — the pairs the
/// §2c matrix admits at more than one state are covered here only
/// where the corpus reaches them.
#[test]
fn every_arc_mode_is_replayed_by_the_corpus() {
    let mut seen: Vec<ArcMode> = Vec::new();
    for closed in coverage_corpus() {
        seen.extend(arc_modes(&closed.program));
        // The round-trip itself: replay the recording, bit-identical.
        pinned(closed);
    }
    let missing: Vec<&ArcMode> = ArcMode::ALL.iter().filter(|m| !seen.contains(m)).collect();
    assert!(
        missing.is_empty(),
        "these arc modes are declared but never replayed by the corpus: {missing:?} \
         — every mode's dispatcher arm must be exercised by a record->replay chain, \
         so add one to `coverage_corpus` (see this test's rustdoc)"
    );
}

fn assert_transition(program: &[Step<f64>], step: usize, state: TipState, verb: Option<Verb>) {
    match replay(program, Tol::witness()).map_err(|e| (e.step(), e.kind)) {
        Err((
            s,
            ReplayErrorKind::Transition {
                state: st,
                verb: vb,
            },
        )) => {
            assert_eq!((s, st, vb), (step, state, verb), "transition refusal");
        }
        other => panic!("expected a lattice violation, got {other:?}"),
    }
}

/// **The Transition class**: programs whose steps do not follow one
/// another, which the typed surface cannot write.
#[test]
fn lattice_violations_refuse_as_the_transition_class() {
    let a = Point2::new(0.0, 0.0);
    // A leading fillet: nothing is bound yet.
    assert_transition(
        &[Step::Fillet { radius: 0.5 }],
        0,
        TipState::Entry,
        Some(Verb::Fillet),
    );
    // A double director on a Directed tip.
    assert_transition(
        &[Step::At(a), Step::Angle(0.0), Step::Angle(1.0)],
        2,
        TipState::DirectedPlain,
        Some(Verb::Angle),
    );
    // A leg from a half-bound tip (position without direction).
    assert_transition(
        &[Step::At(a), Step::Line(1.0)],
        1,
        TipState::PlainPoint,
        Some(Verb::Line),
    );
    // `.tangent()` on a plain point: no incoming tangent to inherit.
    assert_transition(
        &[Step::At(a), Step::Tangent],
        1,
        TipState::PlainPoint,
        Some(Verb::Tangent),
    );
    // The seam close mid-chain, with no fillet open.
    assert_transition(
        &[Step::At(a), Step::Angle(0.0), Step::CloseTo],
        2,
        TipState::DirectedPlain,
        Some(Verb::CloseTo),
    );
    // The one-step complete-loop form is not a chain verb.
    assert_transition(
        &[
            Step::At(a),
            Step::Circle {
                centre: a,
                radius: 1.0,
            },
        ],
        1,
        TipState::PlainPoint,
        Some(Verb::Circle),
    );
    // §2c: an INADMISSIBLE (state, mode) pair is unrepresentable at the
    // typed surface (a missing trait impl), so at the wire it is this
    // same class. Sweep needs a tangent, which a bare Point lacks …
    assert_transition(
        &[
            Step::At(a),
            Step::ArcTo(profile::ArcData::Sweep {
                r: 1.0,
                side: profile::ArcSide::Left,
                angle: 0.5,
            }),
        ],
        1,
        TipState::PlainPoint,
        Some(Verb::ArcTo),
    );
    // … the entry fused verb admits Center alone (nothing else seeds) …
    assert_transition(
        &[Step::ArcFillet {
            spec: profile::ArcData::Radius {
                r: 1.0,
                side: profile::ArcSide::Left,
            },
            radius: 0.25,
        }],
        0,
        TipState::Entry,
        Some(Verb::ArcFillet),
    );
    // … and Bulge is never an arrival (no chord exists there).
    assert_transition(
        &[
            Step::At(a),
            Step::Angle(0.0),
            Step::FilletArc {
                radius: 0.25,
                spec: profile::ArcData::Bulge {
                    target: Target::Point(Point2::new(2.0, 2.0)),
                    b: 0.5,
                },
            },
        ],
        2,
        TipState::DirectedPlain,
        Some(Verb::FilletArc),
    );
}

/// **A verb refused on its arc spec names the specs its row admits**:
/// the state HAS a row for the verb, so the recourse is the spec, not
/// another verb, and a mode that takes a direction is told so. The
/// coordinate pin below covers the verb list.
#[test]
fn a_spec_refusal_names_the_specs_its_row_admits() {
    let a = Point2::new(0.0, 0.0);
    let said = |program: &[Step<f64>]| match replay(program, Tol::witness()) {
        Err(
            e @ ReplayError {
                kind: ReplayErrorKind::Transition { .. },
                ..
            },
        ) => e.to_string(),
        other => panic!("expected a lattice violation, got {other:?}"),
    };
    let sweep = said(&[
        Step::At(a),
        Step::ArcTo(profile::ArcData::Sweep {
            r: 1.0,
            side: profile::ArcSide::Left,
            angle: 0.5,
        }),
    ]);
    assert!(
        sweep.ends_with(
            "Recourse: for an arc by \"sweep\", \"arc length\" or \"end\", first give a direction \
             (`angle` or `toward`); otherwise write the ArcTo step's arc spec as Bulge(Point/Start/StartArriving), \
             Via(Point/Start/StartArriving) or Center(Point/Start/StartArriving)"
        ),
        "a verb the state has a row for was refused on its spec, and names what \
         Sweep needs first and then the specs its row admits: {sweep}"
    );
    assert_eq!(
        TipState::Closed
            .refused(Some(Verb::LineTo), profile::Vocabulary::Program)
            .recourse()
            .to_string(),
        "end the program at the step that closed the loop",
        "a closed loop takes no verb"
    );
}

/// A chain that never reaches `Start`, an empty program, and a step
/// AFTER the close are the same class, one step past where they stop.
#[test]
fn unclosed_trailing_and_empty_programs_are_the_transition_class() {
    let (a, b, c) = (
        Point2::new(0.0, 0.0),
        Point2::new(2.0, 0.0),
        Point2::new(2.0, 1.0),
    );
    assert_transition(&[], 0, TipState::Entry, None);
    assert_transition(
        &[Step::At(a), Step::LineTo(Target::Point(b))],
        2,
        TipState::DirectedPoint,
        None,
    );
    assert_transition(
        &[
            Step::At(a),
            Step::LineTo(Target::Point(b)),
            Step::LineTo(Target::Point(c)),
            Step::LineTo(Target::Start),
            Step::Tangent,
        ],
        4,
        TipState::Closed,
        Some(Verb::Tangent),
    );
    assert_transition(
        &[
            Step::Circle {
                centre: a,
                radius: 1.0,
            },
            Step::At(b),
        ],
        1,
        TipState::Closed,
        Some(Verb::At),
    );
}

/// A lattice refusal renders the (tip state, verb) pair as the
/// transition table's own spellings, each introduced by the noun it
/// is. The pair is a COORDINATE — the row a reader looks up next — so
/// a prose paraphrase of either half would name nothing findable; this
/// pin is what makes the `Debug` spelling a decision rather than an
/// oversight, and it fails if either half is worded away.
#[test]
fn a_lattice_refusal_names_the_table_coordinate_it_could_not_walk() {
    let unwalkable = replay(&[Step::Fillet { radius: 0.5 }], Tol::witness())
        .expect_err("a leading fillet binds nothing, so it is off the lattice");
    assert_eq!(
        unwalkable.to_string(),
        "step 0: the Fillet verb is not a legal continuation of tip state Entry. \
         Recourse: continue with At, Angle, Toward, ArcFillet, ArcFilletArc, Circle, CircleSplit, \
         Ellipse or Rectangle"
    );

    let unclosed = replay(
        &[
            Step::At(Point2::new(0.0, 0.0)),
            Step::LineTo(Target::Point(Point2::new(1.0, 0.0))),
        ],
        Tol::witness(),
    )
    .expect_err("a chain that never returns to Start does not close");
    assert_eq!(
        unclosed.to_string(),
        "step 2: the program ends at tip state DirectedPoint without closing the loop. \
         Recourse: continue with Angle, Toward, Tangent, Cusp, Turn, LineTo, ArcTo, EllipseTo, ArcOnto, \
         ArcFillet or ArcFilletArc"
    );
}

/// **The Path class**: well-typed programs the GEOMETRY refuses. These
/// can exist at rest — under another parameter binding the same program
/// elaborates cleanly (PROFILES-V2 §V1 class 2). The pair below is that
/// argument executed: one program shape, two radii, two outcomes.
#[test]
fn geometry_refusals_are_the_path_class_and_are_binding_dependent() {
    let square = |r: f64| {
        vec![
            Step::At(Point2::new(0.0, -1.0)),
            Step::Angle(0.0),
            Step::Fillet { radius: r },
            Step::At(Point2::new(1.0, 0.0)),
            Step::Angle(std::f64::consts::FRAC_PI_2),
            Step::Fillet { radius: r },
            Step::At(Point2::new(0.0, 1.0)),
            Step::Angle(std::f64::consts::PI),
            Step::Fillet { radius: r },
            Step::At(Point2::new(-1.0, 0.0)),
            Step::Angle(-std::f64::consts::FRAC_PI_2),
            Step::Fillet { radius: r },
            Step::CloseTo,
        ]
    };
    replay(&square(0.25), Tol::witness()).expect("r = 0.25 elaborates");
    let refused = replay(&square(5.0), Tol::witness());
    match refused {
        Err(ReplayError {
            kind: ReplayErrorKind::Path(_),
            ..
        }) => {}
        other => panic!("r = 5.0 must refuse in the PATH class, got {other:?}"),
    }

    // The sign gates are the same class, carried straight through.
    match replay(
        &[Step::Circle {
            centre: Point2::new(0.0, 0.0),
            radius: 0.0,
        }],
        Tol::witness(),
    ) {
        Err(
            e @ ReplayError {
                kind: ReplayErrorKind::Path(PathError::NonpositiveCircleRadius { .. }),
                ..
            },
        ) if e.step() == 0 => {}
        other => panic!("a zero radius must refuse NonpositiveCircleRadius, got {other:?}"),
    }
    match replay(
        &[
            Step::At(Point2::new(0.0, 0.0)),
            Step::Angle(0.0),
            Step::Fillet { radius: -1.0 },
        ],
        Tol::witness(),
    ) {
        Err(
            e @ ReplayError {
                kind: ReplayErrorKind::Path(PathError::NonpositiveFilletRadius { .. }),
                ..
            },
        ) if e.step() == 2 => {}
        other => panic!("a negative fillet radius must refuse typed, got {other:?}"),
    }
}

// ------------------------------------------------------------------
// The per-radius emission record
//
// A span says which segments a step produced; it cannot say which of
// that step's radii drew which of them, and for a BINDER it cannot say
// anything at all — the radius is on one step and the arc it opens is
// emitted by another. `ReplayStructure::radii` is that fact, and the
// rows below are what pin it: the address is the step whose RADIUS
// ARGUMENT drew the arc, whichever step emitted it.
// ------------------------------------------------------------------

/// The emission record of a chain, in emission order.
fn radii(closed: &ClosedLoop<f64>) -> Vec<(usize, RadiusRole, usize)> {
    closed
        .structure
        .radii
        .iter()
        .map(|e| (e.step, e.role, e.segment))
        .collect()
}

/// **A fillet arc is credited to the step that BINDS its radius**, not
/// to the step that fills it.
///
/// The composite §2c walk is the fixture because it holds three binder
/// shapes at once: a `fillet(r)` whose arc a later arrival fills, a
/// `fillet_arc(r, spec)` that fills its own, and an
/// `arc_fillet(spec, r)` whose arc a later straight arrival fills. Each
/// records at the step holding the radius a reader would edit, which
/// owns the arc: its span holds the segment, and the span of the
/// binder that filled it holds nothing.
///
/// The `Sweep` leg records its carrier radius on its own step, and the
/// `arc_fillet(Radius { .. })` extension records its incoming carrier on
/// its own step too: its run from the tip (2, 9) is a segment of its
/// own, on the same circle as the arrival run before it.
#[test]
fn a_fillet_arc_is_credited_to_the_step_that_binds_its_radius() {
    use profile::{ArcSide, Center, Radius, Sweep};
    let walk = Open
        .at(Point2::new(0.0, 0.0))
        .angle(0.0, Tol::witness())
        .unwrap()
        .arc_to(
            Sweep {
                r: 2.0,
                side: ArcSide::Left,
                angle: 0.6,
            },
            Tol::witness(),
        )
        .unwrap()
        .tangent()
        .fillet(0.2, Tol::witness())
        .unwrap()
        .at(Point2::new(4.0, 3.0), Tol::witness())
        .unwrap()
        .toward(0.0, 1.0, Tol::witness())
        .unwrap()
        .fillet_arc(
            0.25,
            Center {
                c: Point2::new(2.0, 6.0),
                winding: ArcSweep::Ccw,
                p: Point2::new(2.0, 9.0),
            },
            Tol::witness(),
        )
        .unwrap()
        .tangent()
        .arc_fillet(
            Radius {
                r: 3.0,
                side: ArcSide::Left,
            },
            0.25,
            Tol::witness(),
        )
        .unwrap()
        .at(Point2::new(1.0, 4.0), Tol::witness())
        .unwrap()
        .toward(0.0, -1.0, Tol::witness())
        .unwrap()
        .line(3.0, Tol::witness())
        .unwrap()
        .line_to(Start, Tol::witness())
        .unwrap();
    assert_eq!(
        radii(&walk),
        vec![
            (2, RadiusRole::Carrier, 0),
            (4, RadiusRole::Fillet, 2),
            (7, RadiusRole::Fillet, 4),
            (9, RadiusRole::Carrier, 6),
            (9, RadiusRole::Fillet, 7),
        ],
        "each radius names the segment its own arc drew"
    );
    for (step, arc) in [(4, 2), (9, 7)] {
        let span = owned_spans(&walk)[step];
        assert!(
            span.start() <= arc && arc < span.end(),
            "step {step} owns the arc its radius drew, segment {arc}: its span is {span}"
        );
    }
    assert!(
        owned_spans(&walk)[6].is_empty(),
        "and the binder step 6 that filled segment 2 owns none of it: {}",
        owned_spans(&walk)[6]
    );
}

/// **A fused step records one emission per radius ROLE**: three radii,
/// three segments, three addresses on one step.
///
/// `arc_fillet_arc(Sweep, r, Radius)` is the whole shape — the incoming
/// carrier the verb authors, the fillet it opens, the arrival carrier
/// it lands on — and each is a different argument of one step. A
/// recording that swapped the incoming and arrival roles, or that
/// shifted a segment by one, would name a different wall for two of
/// the three and reds here.
#[test]
fn a_fused_step_records_one_emission_per_radius_role() {
    use profile::{ArcSide, Radius, Sweep};
    let three = Open
        .at(Point2::new(0.0, 0.0))
        .angle(0.0, Tol::witness())
        .unwrap()
        .line(4.0, Tol::witness())
        .unwrap()
        .tangent()
        .arc_fillet_arc(
            Sweep {
                r: 2.0,
                side: ArcSide::Left,
                angle: 0.6,
            },
            0.25,
            Radius {
                r: 3.0,
                side: ArcSide::Left,
            },
            Tol::witness(),
        )
        .unwrap()
        .at(Point2::new(2.0, 6.0))
        .toward(-1.0, 0.0, Tol::witness())
        .unwrap()
        .tangent()
        .line(2.0, Tol::witness())
        .unwrap()
        .line_to(Start, Tol::witness())
        .unwrap();
    assert_eq!(
        verbs(&program_of(&three))[4],
        Verb::ArcFilletArc,
        "step 4 is the fused verb the addresses below name"
    );
    assert_eq!(
        radii(&three),
        vec![
            (4, RadiusRole::Carrier, 1),
            (4, RadiusRole::Fillet, 2),
            (4, RadiusRole::Carrier2, 3),
        ],
        "one step, three radius arguments, three segments — each on its own"
    );
    let owner = owned_spans(&three)[4];
    assert_eq!(
        (owner.start(), owner.end()),
        (1, 4),
        "the fused step owns all three arcs, so its SPAN alone cannot say which \
         radius drew which"
    );
    assert!(
        owned_spans(&three)[6].is_empty(),
        "and the director binding step 6, which filled them (a `Radius` arrival binds \
         its anchor and its director on later steps), owns none: {}",
        owned_spans(&three)[6]
    );
}

/// **An arc no radius argument authored records nothing.**
///
/// A `Bulge`, `Via` or `Center` spec authors a carrier from a bulge, a
/// through-point or a centre, so its arc has no radius address to name
/// and the record says so by omission rather than by naming an
/// argument the step does not hold. The fused step's own fillet radius
/// is still recorded: the two halves of `arc_fillet(Bulge { .. }, r)`
/// are answered separately.
#[test]
fn an_arc_no_radius_drew_records_no_emission() {
    use profile::{Bulge, Center};
    let bulged = Open
        .at(Point2::new(0.0, 0.0))
        .arc_fillet(
            Bulge {
                p: Point2::new(3.0, 0.0),
                b: 0.2,
            },
            0.2,
            Tol::witness(),
        )
        .unwrap()
        .toward(0.0, 1.0, Tol::witness())
        .unwrap()
        .to(Point2::new(3.3, 4.0), Tol::witness())
        .unwrap()
        .line_to(Point2::new(0.0, 4.0), Tol::witness())
        .unwrap()
        .line_to(Start, Tol::witness())
        .unwrap();
    assert_eq!(
        radii(&bulged)
            .iter()
            .map(|(step, role, _)| (*step, *role))
            .collect::<Vec<_>>(),
        vec![(1, RadiusRole::Fillet)],
        "the bulge spec's arc names no radius; the fillet's own still does"
    );
    let centred = Open
        .at(Point2::new(0.0, 2.0))
        .line_to(Point2::new(0.0, 0.0), Tol::witness())
        .unwrap()
        .toward(2.0, 0.0, Tol::witness())
        .unwrap()
        .fillet_arc(
            0.5,
            Center {
                c: Point2::new(0.0, 0.0),
                winding: ArcSweep::Ccw,
                p: Start,
            },
            Tol::witness(),
        )
        .unwrap();
    assert_eq!(
        radii(&centred)
            .iter()
            .map(|(step, role, _)| (*step, *role))
            .collect::<Vec<_>>(),
        vec![(3, RadiusRole::Fillet)],
        "nor does a Center arrival's closing carrier run"
    );
}

/// The carrier radius of the segment LEAVING vertex `i`, as stored.
/// `None` where the stored segment is straight, or an ellipse arc.
///
/// The emission record names a segment; this is what says the segment
/// it names is the arc the authored radius drew, rather than a
/// neighbour that happens to be an arc too.
fn stored_radius(closed: &ClosedLoop<f64>, i: usize) -> Option<f64> {
    match closed.loop_.clone().into_loop().segments()[i] {
        profile::Segment::Line | profile::Segment::Ellipse(_) => None,
        profile::Segment::Arc(arc) => Some(arc.radius),
    }
}

/// The sweep segment `k` stores; a line has none, and asking for one
/// is the row's own mistake.
fn sweep_of(lp: &ProfileLoop<f64>, k: usize) -> f64 {
    match lp.segments()[k] {
        profile::Segment::Arc(arc) => arc.sweep,
        profile::Segment::Line => panic!("segment {k} is a line"),
        profile::Segment::Ellipse(_) => profile::test_support::no_ellipse_arc(),
    }
}

/// **The EXACT-FIT close records its fillet on the closing segment,
/// and the segment it names is stored at the authored radius.**
///
/// `family::resolve_arc_close`'s `else` arm is the branch where the
/// fillet arc consumes the whole arrival side and IS the closing
/// segment. `r = 1.0` is the radius that consumes the line × arc
/// corner's outgoing side exactly
/// (`fillet_stored_tangency::an_exact_outgoing_fit_leaves_its_joint_undeclared_and_still_validates`
/// is the fixture); the same chain at `r = 0.5` leaves carrier run
/// behind and takes the OTHER arm, and the two arms must agree about
/// what a fillet emission looks like.
#[test]
fn the_exact_fit_close_records_its_fillet_on_the_closing_segment() {
    use profile::Center;
    let exact = Open
        .at(Point2::new(0.0, 2.0))
        .line_to(Point2::new(0.0, 0.0), Tol::witness())
        .unwrap()
        .toward(2.0, 0.0, Tol::witness())
        .unwrap()
        .fillet_arc(
            1.0,
            Center {
                c: Point2::new(0.0, 0.0),
                winding: ArcSweep::Ccw,
                p: Start,
            },
            Tol::witness(),
        )
        .unwrap();
    let last = exact.loop_.vertices().len() - 1;
    assert_eq!(
        radii(&exact),
        vec![(3, RadiusRole::Fillet, last)],
        "the exact fit's one emission is the fillet's, on the CLOSING segment"
    );
    assert_eq!(
        (owned_spans(&exact)[3].start(), owned_spans(&exact)[3].end()),
        (1, last + 1),
        "the fused step owns the trimmed incoming run and the closing arc"
    );
    let got = stored_radius(&exact, last).expect("the closing segment is an arc");
    assert!(
        (got - 1.0).abs() < 1e-9,
        "and the segment it names is stored at the authored radius, not {got}"
    );
    let inexact = Open
        .at(Point2::new(0.0, 2.0))
        .line_to(Point2::new(0.0, 0.0), Tol::witness())
        .unwrap()
        .toward(2.0, 0.0, Tol::witness())
        .unwrap()
        .fillet_arc(
            0.5,
            Center {
                c: Point2::new(0.0, 0.0),
                winding: ArcSweep::Ccw,
                p: Start,
            },
            Tol::witness(),
        )
        .unwrap();
    let [(step, role, segment)] = radii(&inexact)[..] else {
        panic!(
            "the inexact fit records one emission too: {:?}",
            radii(&inexact)
        );
    };
    assert_eq!((step, role), (3, RadiusRole::Fillet));
    let got = stored_radius(&inexact, segment).expect("and it is an arc as well");
    assert!((got - 0.5).abs() < 1e-9, "at its own radius, not {got}");
}

/// **A VIA close credits its fillet to the step that BOUND the
/// radius, not to the step that closes the loop.**
///
/// `Via { q, p: Start }` leaves the seam director free, so the close
/// runs from `ViaArrivalStart::toward_kernel` — which has already
/// RECORDED the director's own step. There `current_step()` and the
/// binder's `bound_at` are two different steps, and the director's
/// holds no radius at all. Every other close in this crate authors
/// `Center { p: Start }`, where the two coincide and an address read
/// off `current_step()` passes.
#[test]
fn a_via_close_credits_its_fillet_to_the_binder_not_the_closing_step() {
    use profile::Via;
    let h = 2.0_f64.sqrt();
    let closed = Open
        .at(Point2::new(0.0, 2.0))
        .line_to(Point2::new(0.0, 0.0), Tol::witness())
        .unwrap()
        .toward(2.0, 0.0, Tol::witness())
        .unwrap()
        .fillet_arc(
            0.5,
            Via {
                q: Point2::new(h, h),
                p: Start,
            },
            Tol::witness(),
        )
        .unwrap()
        .toward(-1.0, 0.0, Tol::witness())
        .unwrap();
    assert_eq!(
        closed.structure.step_count, 5,
        "the director binding is a step of its own"
    );
    let [(step, role, segment)] = radii(&closed)[..] else {
        panic!("one radius argument, one arc: {:?}", radii(&closed));
    };
    assert_eq!(
        (step, role),
        (3, RadiusRole::Fillet),
        "step 3 is the `fillet_arc` that authored the radius; step 4 is the \
         director binding that emitted the arcs and holds none"
    );
    assert!(
        owned_spans(&closed)[3].len() > 1 && owned_spans(&closed)[4].is_empty(),
        "step 3 owns the fillet arc AND the Via arc ({}), and step 4, which filled \
         them, owns none ({})",
        owned_spans(&closed)[3],
        owned_spans(&closed)[4]
    );
    let got = stored_radius(&closed, segment).expect("the named segment is an arc");
    assert!(
        (got - 0.5).abs() < 1e-9,
        "and it is the FILLET arc, not the Via carrier's: {got}"
    );
}

/// **A radius-bearing LEG records its carrier on its own step,
/// wherever the leg sits** — first emitting step, middle, or last
/// before the closer.
///
/// `family::arc_to_kernel` is the one emission site that addresses
/// `current_step()` rather than a binder's `bound_at`, and it is
/// correct exactly because the two coincide for a plain leg. A leg at
/// three positions of one chain is what measures that: each `Sweep`
/// and `ArcLen` leg's emission names the step that authored it, and
/// the straight legs between them contribute nothing.
#[test]
fn a_radius_bearing_leg_records_its_own_step_at_every_position() {
    use profile::{ArcLen, ArcSide, Sweep};
    let walk = Open
        .at(Point2::new(0.0, 0.0))
        .angle(0.0, Tol::witness())
        .unwrap()
        .arc_to(
            Sweep {
                r: 2.0,
                side: ArcSide::Left,
                angle: 0.5,
            },
            Tol::witness(),
        )
        .unwrap()
        .tangent()
        .line(1.0, Tol::witness())
        .unwrap()
        .tangent()
        .arc_to(
            ArcLen {
                r: 3.0,
                side: ArcSide::Left,
                len: 1.5,
            },
            Tol::witness(),
        )
        .unwrap()
        .tangent()
        .line(1.0, Tol::witness())
        .unwrap()
        .tangent()
        .arc_to(
            Sweep {
                r: 1.5,
                side: ArcSide::Left,
                angle: 0.7,
            },
            Tol::witness(),
        )
        .unwrap()
        .line_to(Start, Tol::witness())
        .unwrap();
    assert_eq!(
        radii(&walk),
        vec![
            (2, RadiusRole::Carrier, 0),
            (6, RadiusRole::Carrier, 2),
            (10, RadiusRole::Carrier, 4),
        ],
        "each leg's carrier radius names its own step and its own segment"
    );
    for (want, (_, _, segment)) in [2.0, 3.0, 1.5].into_iter().zip(radii(&walk)) {
        let got = stored_radius(&walk, segment).expect("the named segment is an arc");
        assert!(
            (got - want).abs() < 1e-6,
            "segment {segment} is stored at {got}, not the {want} its address names"
        );
    }
    let program: Vec<_> = walk.program.clone();
    let (_, recorded) =
        profile::replay_recording(&program, Tol::witness()).expect("the walk replays recording");
    assert_eq!(recorded.radii, walk.structure.radii);
    profile::replay_guided(&program, &recorded, Tol::witness())
        .expect("and replays guided against its own record");
}

/// **No two emissions of one loop name the same segment.**
///
/// `editor-core`'s `eval::wire::edge_radii` reads the per-edge door's
/// answer with `.find(|(e, _)| *e == want)` — the FIRST pair naming a
/// canonical segment wins and any second is dropped without a word.
/// That is sound only while one segment carries at most one emission,
/// and nothing in the types says so, so it is measured here over
/// every chain the coverage corpus holds.
#[test]
fn no_two_emissions_of_one_loop_name_the_same_segment() {
    for (i, closed) in coverage_corpus().iter().enumerate() {
        let mut seen: Vec<usize> = closed.structure.radii.iter().map(|e| e.segment).collect();
        let n = seen.len();
        seen.sort_unstable();
        seen.dedup();
        assert_eq!(
            seen.len(),
            n,
            "chain {i} records two radii on one segment, which `edge_radii`'s \
             first-match read would silently drop one of: {:?}",
            closed.structure.radii
        );
        for e in &closed.structure.radii {
            assert!(
                e.segment < closed.loop_.vertices().len(),
                "chain {i}: {e} names a segment the loop does not have"
            );
        }
    }
}

/// **Every radius ROLE the record vocabulary declares is reached by
/// the corpus**, so the guided fence's positive half — every corpus
/// program replayed guided against its own record
/// (`guided_replay::guided_replay_at_f64_reproduces_plain_replay_bitwise`)
/// — reproduces each of them.
///
/// The role travels inside an emission, so the verb and arc-mode
/// censuses above cannot see it: `Carrier2` is recorded only where a
/// radius-bearing ARRIVAL spec resolves, and `ArrivalSpec` is
/// implemented for `Radius`, `Via` and `Center` alone — so exactly one
/// shape in the language reaches it, and a corpus without that shape
/// leaves the guided arm's `Carrier2` comparison unexercised while
/// every row still passes. Anchored on [`RadiusRole::ALL`], so a role
/// the vocabulary gains cannot fall behind it.
#[test]
fn every_radius_role_is_reached_by_the_corpus() {
    let seen: Vec<RadiusRole> = coverage_corpus()
        .iter()
        .flat_map(|c| c.structure.radii.iter().map(|e| e.role))
        .collect();
    let missing: Vec<&RadiusRole> = RadiusRole::ALL
        .iter()
        .filter(|r| !seen.contains(r))
        .collect();
    assert!(
        missing.is_empty(),
        "these radius roles are declared but never recorded by the corpus: \
         {missing:?} — the guided fence reproduces only the roles it reaches, \
         so add a chain to `coverage_corpus` that authors them"
    );
}

/// The radius `owner` authored for `role`: a fillet's own, or its
/// carrier spec's where that spec is in a radius mode. Read off the
/// step's fields by value, apart from the replay's `radius_role`.
fn authored(owner: &profile::Step<f64>, role: RadiusRole) -> Option<f64> {
    use profile::{ArcData as A, Step as S};
    let r = |spec: &A<f64>| match spec {
        A::Radius { r, .. } | A::Sweep { r, .. } | A::ArcLen { r, .. } => Some(*r),
        A::Bulge { .. } | A::Via { .. } | A::Center { .. } | A::End { .. } => None,
    };
    match (owner, role) {
        (
            S::Fillet { radius }
            | S::FilletArc { radius, .. }
            | S::ArcFillet { radius, .. }
            | S::ArcFilletArc { radius, .. }
            | S::FilletOne { radius, .. },
            RadiusRole::Fillet,
        ) => Some(*radius),
        (
            S::ArcTo(spec)
            | S::ArcFillet { spec, .. }
            | S::ArcFilletArc { spec, .. }
            | S::FilletOne {
                from: profile::FilletFrom::Arc(spec),
                ..
            },
            RadiusRole::Carrier,
        )
        | (S::FilletArc { spec, .. } | S::ArcFilletArc { spec2: spec, .. }, RadiusRole::Carrier2) => {
            r(spec)
        }
        (
            S::FilletOne {
                to: profile::FilletTo::Radius { r, .. },
                ..
            },
            RadiusRole::Carrier2,
        ) => Some(*r),
        _ => None,
    }
}

/// **Every arc a radius drew is in the record, at that radius**, over
/// the coverage corpus: each emission names an arc its step authored
/// the radius of in that role, and each arc stored at a radius its
/// owner authored has an emission. The record reads which piece a
/// radius drew off the program (`structure::radius_role`), not off the
/// kernels that drew it, so this ties that reading to what was drawn.
#[test]
fn every_arc_a_radius_drew_is_in_the_record_at_that_radius() {
    let near = |a: f64, b: f64| (a - b).abs() <= 1e-9 * (1.0 + b.abs());
    for (i, closed) in coverage_corpus().iter().enumerate() {
        let record = &closed.structure;
        for e in &record.radii {
            let want = authored(&closed.program[e.step], e.role);
            let got = stored_radius(closed, e.segment);
            assert!(
                want.zip(got).is_some_and(|(w, g)| near(g, w)),
                "chain {i}: {e} names an arc stored at {got:?}, and its step authored {want:?} \
                 in that role"
            );
        }
        for (k, piece) in record.pieces.iter().enumerate() {
            let Some(got) = stored_radius(closed, k) else {
                continue;
            };
            let owner = &closed.program[piece.step];
            let drew = RadiusRole::ALL
                .iter()
                .any(|&role| authored(owner, role).is_some_and(|w| near(got, w)));
            assert!(
                !drew
                    || record
                        .radii
                        .iter()
                        .any(|e| e.segment == k && e.step == piece.step),
                "chain {i}: segment {k}, {piece}, is an arc at {got}, a radius its step \
                 authored, and the record has no emission for it: {:?}",
                record.radii
            );
        }
    }
}

// ------------------------------------------------------------------
// Pieces: which step and role each segment is.
// ------------------------------------------------------------------

/// The pieces a closed chain's segments are, as `(step, role)`.
fn pieces_of(closed: &ClosedLoop<f64>) -> Vec<(usize, profile::PieceRole)> {
    closed
        .structure
        .pieces
        .iter()
        .map(|p| (p.step, p.role))
        .collect()
}

/// EDIT's zero-fit chain: `at`, `toward(+x)`, `fillet(r)`,
/// `toward(+y)`, `to (2, 2)`, `line_to(0, 2)`, `line_to(Start)`.
fn zero_fit_chain(r: f64) -> ClosedLoop<f64> {
    let t = Tol::witness();
    Open.at(Point2::new(0.0, 0.0))
        .toward(1.0, 0.0, t)
        .unwrap()
        .fillet(r, t)
        .unwrap()
        .toward(0.0, 1.0, t)
        .unwrap()
        .to(Point2::new(2.0, 2.0), t)
        .unwrap()
        .line_to(Point2::new(0.0, 2.0), t)
        .unwrap()
        .line_to(Start, t)
        .unwrap()
}

/// **A fillet draws its run in and its arc, both credited to the step
/// its radius is authored on, and the segment after its arc is the
/// step's that draws it**: here the far end's own leg (N1, "a segment
/// is named by the step that draws it").
#[test]
fn a_fillet_draws_its_run_in_and_its_arc_and_the_far_end_its_leg() {
    use profile::PieceRole::{Arc, Leg, RunIn};
    let closed = zero_fit_chain(0.3);
    assert_eq!(
        pieces_of(&closed),
        vec![(2, RunIn), (2, Arc), (4, Leg), (5, Leg), (6, Leg)]
    );
    pinned(closed);
}

/// **A run a `Zero` fit suppresses is no piece, and nothing else moves**:
/// at `r = 2` both runs have no length, the arc spans the whole corner,
/// the far end's leg is not drawn, and every other segment keeps the
/// piece it was.
#[test]
fn a_zero_fit_run_is_no_piece_and_every_other_keeps_its_own() {
    use profile::PieceRole::{Arc, Leg};
    let closed = zero_fit_chain(2.0);
    assert_eq!(pieces_of(&closed), vec![(2, Arc), (5, Leg), (6, Leg)]);
    pinned(closed);
}

/// **A leg a fillet's run continues keeps its own segment**: the
/// `line` ends at its authored end, and the fillet's run in is a
/// segment of its own after it, credited to the fillet.
#[test]
fn a_leg_a_run_continues_keeps_its_own_segment() {
    use profile::PieceRole::{Arc, Leg, RunIn};
    let t = Tol::witness();
    let closed = Open
        .at(Point2::new(0.0, 0.0))
        .toward(1.0, 0.0, t)
        .unwrap()
        .line(1.0, t)
        .unwrap()
        .tangent()
        .fillet(0.3, t)
        .unwrap()
        .toward(0.0, 1.0, t)
        .unwrap()
        .to(Point2::new(2.0, 2.0), t)
        .unwrap()
        .line_to(Point2::new(0.0, 2.0), t)
        .unwrap()
        .line_to(Start, t)
        .unwrap();
    assert_eq!(
        pieces_of(&closed),
        vec![(2, Leg), (4, RunIn), (4, Arc), (6, Leg), (7, Leg), (8, Leg)]
    );
    pinned(closed);
}

/// `at`, `toward(+x)`, `fillet(1)`, `toward(+y)`, `at(2, y)`: a corner
/// fillet at (2, 0) whose arrival a binder resolves, its tangent point
/// at (2, 1), so the arrival's straight run goes on from there to the
/// bound point.
fn corner_then(
    y: f64,
) -> profile::PartialPath<f64, profile::path::HasPos<profile::path::Plain>, profile::path::HasAng> {
    let t = Tol::witness();
    Open.at(Point2::new(0.0, 0.0))
        .toward(1.0, 0.0, t)
        .unwrap()
        .fillet(1.0, t)
        .unwrap()
        .toward(0.0, 1.0, t)
        .unwrap()
        .at(Point2::new(2.0, y), t)
        .unwrap()
}

/// Whether two vertices agree to the rounding of their construction.
fn near(a: Point2<f64>, b: Point2<f64>) -> bool {
    a.distance(b) <= 1e-12
}

/// **The straight leg after a bound arrival is its own step's, and
/// draws the arrival's run with it.** From the fillet arc's end, the
/// `line` is one segment through the bound point to its own end, named
/// the `line` step's `Leg` wherever the point sits on the ray: at the
/// tangent point, or past it.
#[test]
fn the_leg_after_a_bound_arrival_is_its_own_step_s() {
    use profile::PieceRole::{Arc, Leg, RunIn};
    let t = Tol::witness();
    for y in [1.0, 1.5] {
        let closed = corner_then(y)
            .line(1.0, t)
            .unwrap()
            .line_to(Point2::new(0.0, 2.0 + y), t)
            .unwrap()
            .line_to(Start, t)
            .unwrap();
        assert_eq!(
            pieces_of(&closed),
            vec![(2, RunIn), (2, Arc), (5, Leg), (6, Leg), (7, Leg)],
            "the point at y = {y}"
        );
        let v = closed.loop_.vertices();
        assert!(
            near(v[2], Point2::new(2.0, 1.0)) && near(v[3], Point2::new(2.0, 1.0 + y)),
            "the point at y = {y}: the leg leaves the arc's end and ends a length past the \
             point, {v:?}"
        );
        pinned(closed);
    }
}

/// **An arc leg cannot leave a bound arrival** (interim, until the
/// lattice states the line arrival): after `fillet, …, at(p)` with the
/// direction bound, the chain's head is the fillet's tangent point, and
/// the straight run from there to `p` would be no piece of any step. So
/// `arc_to` and a fused incoming arc refuse there,
/// at the replay and in the shape alike, as
/// [`PathError::ArcLegOnBoundArrival`], at every value, the point on the
/// tangent point included. The recourse the refusal names, the far-end
/// anchor departing tangent, `.angle(θ).to(p).tangent()` before the arc,
/// builds the same chain with that run drawn.
#[test]
fn an_arc_leg_cannot_leave_a_bound_arrival() {
    use profile::{ArcData, ArcSide, Target};
    let at = |y| {
        vec![
            Step::At(Point2::new(0.0, 0.0)),
            Step::Toward { dx: 1.0, dy: 0.0 },
            Step::Fillet { radius: 1.0 },
            Step::At(Point2::new(2.0, y)),
            Step::Angle(core::f64::consts::FRAC_PI_2),
        ]
    };
    let sweep = ArcData::Sweep {
        r: 1.0,
        side: ArcSide::Left,
        angle: 1.0,
    };
    let arcs = [
        Step::ArcTo(sweep),
        Step::ArcTo(ArcData::End {
            target: Target::Point(Point2::new(0.0, 3.0)),
        }),
        Step::ArcFillet {
            spec: sweep,
            radius: 0.2,
        },
        Step::ArcFillet {
            spec: ArcData::End {
                target: Target::Point(Point2::new(0.0, 3.0)),
            },
            radius: 0.2,
        },
        Step::ArcFillet {
            spec: ArcData::Radius {
                r: 0.8,
                side: ArcSide::Left,
            },
            radius: 0.2,
        },
    ];
    for y in [1.0, 1.5] {
        for arc in arcs {
            let mut steps = at(y);
            steps.push(arc);
            steps.push(Step::LineTo(Target::Start));
            let refused = replay(&steps, Tol::witness()).expect_err("the arc leg refuses");
            assert!(
                refused.raised_at() == 5
                    && matches!(
                        refused.kind,
                        ReplayErrorKind::Path(PathError::ArcLegOnBoundArrival)
                    ),
                "y = {y}, {arc:?}: {refused:?}"
            );
            let forms: Vec<profile::StepForm> = steps.iter().map(Step::form).collect();
            let shape = profile::chain_shape(&forms).expect_err("the shape refuses the order");
            assert!(
                shape.step == 5 && matches!(shape.kind, profile::ShapeFaultKind::Order(_)),
                "y = {y}, {arc:?}: {shape:?}"
            );
        }
    }
    for arc in &arcs[..2] {
        let steps = vec![
            Step::At(Point2::new(0.0, 0.0)),
            Step::Toward { dx: 1.0, dy: 0.0 },
            Step::Fillet { radius: 1.0 },
            Step::Angle(core::f64::consts::FRAC_PI_2),
            Step::FarEndTo(Point2::new(2.0, 1.5)),
            Step::Tangent,
            *arc,
            Step::LineTo(Target::Start),
        ];
        let lp = replay(&steps, Tol::witness()).expect("the far-end anchor recourse builds");
        let v = lp.vertices();
        assert!(
            near(v[2], Point2::new(2.0, 1.0)) && near(v[3], Point2::new(2.0, 1.5)),
            "{arc:?}: the run to the point is drawn: {v:?}"
        );
    }
}

/// **The side between two fillets is the second's run in, drawn from
/// the first's arc**, whichever of the two fits leaves it its length.
/// The first fillet's arc ends at (2, 0.5); the side runs up `x = 2`
/// through the bound point (2, 1) to the second fillet's tangent point.
/// Where the second's run in fits `Zero` (radius 2, its tangent point
/// on the bound point) the first's run out still has length, so the
/// side is drawn, as the second fillet's `RunIn`.
#[test]
fn the_side_between_two_fillets_is_the_seconds_run_in() {
    use profile::PieceRole::{Arc, Leg, RunIn};
    let t = Tol::witness();
    for r2 in [1.0, 2.0] {
        let closed = Open
            .at(Point2::new(0.0, 0.0))
            .toward(1.0, 0.0, t)
            .unwrap()
            .fillet(0.5, t)
            .unwrap()
            .at(Point2::new(2.0, 1.0), t)
            .unwrap()
            .angle(core::f64::consts::FRAC_PI_2, t)
            .unwrap()
            .fillet(r2, t)
            .unwrap()
            .toward(-1.0, 0.0, t)
            .unwrap()
            .at(Point2::new(-1.0, 3.0), t)
            .unwrap()
            .line(1.0, t)
            .unwrap()
            .line_to(Start, t)
            .unwrap_or_else(|e| panic!("r2 = {r2}: {e:?}"));
        assert_eq!(
            pieces_of(&closed),
            vec![
                (2, RunIn),
                (2, Arc),
                (5, RunIn),
                (5, Arc),
                (8, Leg),
                (9, Leg)
            ],
            "r2 = {r2}"
        );
        let v = closed.loop_.vertices();
        assert!(
            near(v[2], Point2::new(2.0, 0.5)) && near(v[3], Point2::new(2.0, 3.0 - r2)),
            "r2 = {r2}: the run in leaves the first arc's end for the second's tangent \
             point, {v:?}"
        );
        pinned(closed);
    }
}

/// **A fused verb's authored arc carrier is its run**: `arc_fillet`'s
/// incoming arc is its run in, drawn by the fused step itself, and its
/// straight arrival's run is the far end's leg.
#[test]
fn a_fused_verbs_incoming_arc_is_its_run_in() {
    use profile::Bulge;
    use profile::PieceRole::{Arc, Leg, RunIn};
    let t = Tol::witness();
    let closed = Open
        .at(Point2::new(0.0, 0.0))
        .arc_fillet(
            Bulge {
                p: Point2::new(3.0, 0.0),
                b: 0.2,
            },
            0.2,
            t,
        )
        .unwrap()
        .toward(0.0, 1.0, t)
        .unwrap()
        .to(Point2::new(3.3, 4.0), t)
        .unwrap()
        .line_to(Point2::new(0.0, 4.0), t)
        .unwrap()
        .line_to(Start, t)
        .unwrap();
    assert_eq!(
        pieces_of(&closed),
        vec![(1, RunIn), (1, Arc), (3, Leg), (4, Leg), (5, Leg)]
    );
    pinned(closed);
}

/// **A circle is two pieces, a `circle_split` is `n`, a rectangle
/// four**: the one step's `Piece(k)` for its segment `k`.
#[test]
fn a_carrier_form_draws_piece_k_for_its_segment_k() {
    use profile::PieceRole::Piece;
    let t = Tol::witness();
    let circle = profile::circle(Point2::new(0.0, 0.0), 1.0, t).unwrap();
    assert_eq!(pieces_of(&circle), vec![(0, Piece(0)), (0, Piece(1))]);
    let split = profile::circle_split(Point2::new(0.0, 0.0), 1.0, 3, 0.0, t).unwrap();
    assert_eq!(
        pieces_of(&split),
        vec![(0, Piece(0)), (0, Piece(1)), (0, Piece(2))]
    );
    let rectangle = profile::rectangle(Point2::new(0.0, 0.0), 2.0, 1.0, t).unwrap();
    assert_eq!(
        pieces_of(&rectangle),
        (0..4).map(|k| (0, Piece(k))).collect::<Vec<_>>()
    );
    pinned(circle);
    pinned(split);
    pinned(rectangle);
}

/// **The role lists admit what their verbs draw and nothing else**: a
/// fillet's run in and arc, and a run out only where its step authors
/// the arrival arc; a leg's one; a carrier's `Piece(k)` below its
/// count; and nothing on a binder.
#[test]
fn a_role_list_admits_its_verbs_roles_only() {
    use profile::PieceRole::{Arc, Leg, Piece, RunIn, RunOut};
    use profile::{RoleList, Verb};
    assert_eq!(RoleList::of(Verb::At).named(), &[] as &[profile::PieceRole]);
    assert_eq!(RoleList::of(Verb::LineTo).named(), &[Leg]);
    assert_eq!(
        RoleList::of(Verb::ArcFilletArc).named(),
        &[RunIn, Arc, RunOut]
    );
    assert_eq!(RoleList::of(Verb::FilletArc).named(), &[RunIn, Arc, RunOut]);
    assert_eq!(RoleList::of(Verb::Fillet).named(), &[RunIn, Arc]);
    assert_eq!(RoleList::of(Verb::ArcFillet).named(), &[RunIn, Arc]);
    assert!(
        !RoleList::of(Verb::Line).admits(Arc, 0),
        "a leg verb draws no arc"
    );
    assert!(
        !RoleList::of(Verb::Fillet).admits(Leg, 0),
        "a fillet draws no leg"
    );
    assert!(
        RoleList::of(Verb::CircleSplit).admits(Piece(2), 3),
        "piece 2 of 3"
    );
    assert!(
        !RoleList::of(Verb::CircleSplit).admits(Piece(3), 3),
        "piece 3 of 3"
    );
    assert!(
        !RoleList::of(Verb::Circle).admits(Leg, 2),
        "a carrier draws no leg"
    );
    let answered: Vec<RoleList> = Verb::ALL.iter().map(|v| RoleList::of(*v)).collect();
    for list in RoleList::ALL {
        assert!(answered.contains(&list), "{list:?} is no verb's list");
    }
    for list in &answered {
        assert!(
            RoleList::ALL.contains(list),
            "{list:?} is missing from RoleList::ALL"
        );
    }
}

/// **A record naming a role its verb's list lacks is a kernel bug**,
/// and the check every closing verb runs says so.
#[test]
#[should_panic(expected = "does not hold")]
fn a_record_off_its_role_list_fails_loud() {
    let t = Tol::witness();
    let mut circle = profile::circle(Point2::new(0.0, 0.0), 1.0, t).unwrap();
    circle.structure.pieces[1].role = profile::PieceRole::Piece(2);
    circle.structure.check_role_lists(&circle.program);
}

/// **A fused verb's authored arrival arc is its fillet's `RunOut`,
/// wherever it is drawn.** A `Via` or `Radius` arrival is emitted by a
/// LATER binder step, and the emission site claims the arc as the run
/// out; no geometric reading stands between the arc and its name. Far
/// from the origin at a tight ε the arc's radial misses round past the
/// band, and a reading refused the chain as a near-coincidence on the
/// arrival carrier or named the arc the binder's `Leg`, a role no fused
/// list holds.
///
/// Each scene is translated to two far corners. At every ε row it
/// either builds and names its arrival arc the fused step's `RunOut`,
/// or refuses with the geometry's own refusal — never on the naming
/// decision. Where the geometry decides, it builds: at every ε of 1e-6
/// and wider everywhere, and the `Via` close at (−1.35e6, 819) at
/// 1e-11 too, which the carrier reading refused. At 1e-12 every scene
/// at these corners refuses on the fillet arc's own storage decision,
/// which rounds at ε·|coordinate| as the carrier reading did.
#[test]
fn a_fused_arrival_arc_far_from_the_origin_is_its_run_out() {
    use profile::PieceRole::RunOut;
    use profile::{ArcSide, Radius, Sweep, Via};
    let t = Tol::witness();
    let eps = t.eps();
    let s2 = core::f64::consts::SQRT_2;
    // `(scene, corner, the fused step, whether this ε must build it)`.
    let far = (-1.35e6, 819.0);
    let other = (85000.0, 40000.0);
    let rows = [
        ("via", far, 3, eps >= 1e-11),
        ("via", other, 3, eps >= 1e-6),
        ("radius", far, 4, eps >= 1e-6),
        ("radius", other, 4, eps >= 1e-6),
    ];
    for (scene, (ox, oy), fused, must_build) in rows {
        let p = |x: f64, y: f64| Point2::new(x + ox, y + oy);
        let built = if scene == "via" {
            Open.at(p(0.0, 2.0))
                .line_to(p(0.0, 0.0), t)
                .unwrap()
                .toward(2.0, 0.0, t)
                .unwrap()
                .fillet_arc(
                    0.5,
                    Via {
                        q: p(s2, s2),
                        p: Start,
                    },
                    t,
                )
                .and_then(|a| a.toward(-1.0, 0.0, t))
        } else {
            Open.at(p(0.0, 0.0))
                .angle(0.0, t)
                .unwrap()
                .line(4.0, t)
                .unwrap()
                .tangent()
                .arc_fillet_arc(
                    Sweep {
                        r: 2.0,
                        side: ArcSide::Left,
                        angle: 0.6,
                    },
                    0.25,
                    Radius {
                        r: 3.0,
                        side: ArcSide::Left,
                    },
                    t,
                )
                .and_then(|a| a.at(p(2.0, 6.0)).toward(-1.0, 0.0, t))
                .and_then(|a| a.tangent().line(2.0, t))
                .and_then(|a| a.line_to(Start, t))
        };
        let label = format!("{scene} at ({ox}, {oy}), eps {eps:e}");
        match built {
            Ok(closed) => assert!(
                pieces_of(&closed).contains(&(fused, RunOut)),
                "{label}: {:?}",
                pieces_of(&closed)
            ),
            Err(e) => {
                assert!(!must_build, "{label} refused: {e}");
                assert!(
                    !e.to_string().contains("arrival carrier"),
                    "{label} refused on the naming decision: {e}"
                );
            }
        }
    }
}
