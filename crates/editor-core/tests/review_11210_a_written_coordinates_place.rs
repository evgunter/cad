//! **Where a leg run to a written coordinate ends**, against the corner
//! that the written numbers give, through the document and its sweep. A
//! leg to a trace's crossing keeps no coordinate, and is the ignored row.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{self, ang, len, len2, scl};
use editor_core::test_support::evaluate;
use editor_core::{
    CancelToken, EvalOptions, Formula, LoopProgram, Node, ProfileDoc, ProfileProgram, ProgramStep,
    ProgramTarget, ValuePayload,
};
use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, Tol};

type Steps = Vec<ProgramStep<Formula>>;

fn at(x: f64, y: f64) -> ProgramStep<Formula> {
    ProgramStep::Start(len2([x, y]).into())
}
fn toward(dx: f64, dy: f64) -> ProgramStep<Formula> {
    ProgramStep::Toward {
        dx: scl(dx),
        dy: scl(dy),
    }
}
fn to(x: f64, y: f64) -> ProgramStep<Formula> {
    ProgramStep::LineTo(ProgramTarget::Point(len2([x, y]).into()))
}
fn at_y(y: f64) -> ProgramStep<Formula> {
    ProgramStep::LineTo(ProgramTarget::AtY(len(y)))
}
fn home() -> ProgramStep<Formula> {
    ProgramStep::LineTo(ProgramTarget::Start)
}

/// The extruded profile's vertices at `T`, or the refusal's sentence.
fn swept<T: editor_core::OwnRecord + topo::AtRestPolicy>(
    steps: Steps,
) -> Result<Vec<[T; 3]>, String> {
    let doc = ProfileDoc::empty_derived("review_11210", Tol::witness());
    let (doc, profile) = fixture::insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::Chain(steps).into()],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, body) = fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    let ev = evaluate::<T>(
        &doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    );
    for node in [profile, body] {
        if let Some(e) = ev.node_error(node) {
            return Err(e.kind.to_string());
        }
    }
    let ValuePayload::Body(b) = &ev.value(body).expect("a value").payload else {
        panic!("a body")
    };
    let b = fixture::in_space(b);
    Ok(b.vertices()
        .map(|(v, _)| {
            let p = topo::readback::vertex_point(&b, v).expect("a live vertex");
            [p.x, p.y, p.z]
        })
        .collect())
}

/// The vertex nearest `(x, y)`: how far its `x` stands from `x`.
fn off(steps: Steps, x: f64, y: f64) -> Result<f64, String> {
    Ok(swept::<f64>(steps)?
        .into_iter()
        .map(|p| ((p[0] - x).hypot(p[1] - y), p[0] - x))
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .expect("vertices")
        .1)
}

/// Up a spike from the origin and back down to a written height, then a
/// nearly level leg to another.
fn spike(up: f64, slope: f64, run: f64) -> (Steps, f64, f64) {
    let (y1, rise) = (1.0e-3, slope * run);
    let steps = vec![
        at(0.0, 0.0),
        toward(0.6, 0.8),
        ProgramStep::Line(len(up)),
        toward(0.3, -1.0),
        at_y(y1),
        toward(1.0, slope),
        at_y(y1 + rise),
        to(0.6 * up + 0.3 * 0.8 * up + run, -1.0),
        to(0.0, -1.0),
        home(),
    ];
    // Down the second side from the written numbers.
    let x1 = 0.6 * up + 0.3 * (0.8 * up - y1);
    (steps, x1 + ((y1 + rise) - y1) / slope, y1 + rise)
}

/// How far a leg from `(x0, y0)` falling one in `fall` over `run` ends
/// from the corner that its written numbers give. The height at its end is
/// a number of its own, rounded where it is written, and the corner is read
/// off that one: at 600 m its last place is 0.5 nm along a 1:5000 fall.
fn fall(x0: f64, y0: f64, run: f64, fall: f64) -> Result<f64, String> {
    let rise = run / fall;
    let steps = vec![
        at(x0, y0),
        toward(fall, 1.0),
        at_y(y0 + rise),
        to(x0 + run, y0 - 2.0),
        to(x0, y0 - 2.0),
        home(),
    ];
    let x = x0 + ((y0 + rise) - y0) * fall;
    off(steps, x, y0 + rise)
}

/// **A leg from a height written after a long piece is placed within ε.**
/// The pen comes back to `y = 1 mm` from a spike hundreds of metres high, and
/// leaves from the written height, not from the spike's rounding of it,
/// which the leg's slope would magnify. *Breaks if* a leg's end does not
/// keep the coordinate it was written to.
#[test]
fn a_leg_from_a_computed_pen_is_placed() {
    let (eps, k) = (Tol::witness().eps(), Tol::witness().k());
    let mut slopes = vec![1e-4, 1e-5, 1e-6, 5e-7];
    slopes.retain(|&slope| slope > 2.0 * k * eps);
    assert!(slopes.contains(&1e-4), "a slope clears every band");
    let mut worst = (0.0_f64, 0.0, 0.0);
    for scale in [10.0, 100.0, 900.0] {
        // Over 1 m, each rises past the band at the run's own ε.
        for slope in slopes.iter().copied() {
            for k in 0..12 {
                let up = scale * (1.0 + 0.0137 * f64::from(k));
                let (steps, x, y) = spike(up, slope, 1.0);
                let d = off(steps, x, y).unwrap_or_else(|e| panic!("{up} m, {slope:e}: {e}"));
                if d.abs() > worst.0 {
                    worst = (d.abs(), up, slope);
                }
            }
        }
    }
    let (off, up, slope) = worst;
    assert!(
        off <= eps,
        "{off:e} m off, {} eps, after {up} m at slope {slope:e}",
        off / eps
    );
}

/// **A heading written near half a turn places its leg within ε**: the
/// angle's own rounding is absolute there, and counts whole.
/// Pinned red at ε 1e-6 since it came, the leg refused as starting where it ends: `work/lever/a-heading-near-half-a-turn-came-red-at-1e-6.md`.
#[test]
fn a_heading_near_half_a_turn_places_its_leg() {
    test_utils::pinned_red::row(
        Tol::witness().eps(),
        &[1e-6],
        "a_heading_near_half_a_turn_places_its_leg",
        &[
            "179.99999992460909 deg over 1 m",
            "and starts there already",
        ],
        a_heading_near_half_a_turn_places_its_leg_row,
    );
}

fn a_heading_near_half_a_turn_places_its_leg_row() {
    let eps = Tol::witness().eps();
    let reach = Tol::witness().rounding_reach().get();
    for run in [1.0_f64, 100.0] {
        for over in [0.3, 0.9] {
            for k in 0..12 {
                let slope = run / (over * reach) * (1.0 + 0.003 * f64::from(k));
                let degrees = 180.0 - slope.to_degrees();
                let rise = run * (180.0 - degrees).to_radians().tan();
                let steps = vec![
                    at(0.0, 0.0),
                    ProgramStep::Angle(ang(degrees.to_radians())),
                    at_y(rise),
                    to(-0.5 * run, -1.0),
                    home(),
                ];
                let what = format!("{degrees} deg over {run} m");
                let d = off(steps, -run, rise).unwrap_or_else(|e| panic!("{what}: {e}"));
                assert!(d.abs() <= eps, "{what}: {d:e} off");
            }
        }
    }
}

/// **The falls a person draws build**, and end at the typed corner: a
/// canal's bed, a sewer, a floor on a site plan, a long shaft's taper.
#[test]
fn the_falls_of_a_site_plan_build() {
    let eps = Tol::witness().eps();
    let refused: Vec<String> = [
        ("a canal, 1:5000 over 900 m", 0.0, 0.0, 900.0, 5.0e3),
        ("a canal, 1:10000 over 500 m", 0.0, 0.0, 500.0, 1.0e4),
        (
            "a canal, 1:5000 over 100 m at 600 m",
            0.0,
            600.0,
            100.0,
            5.0e3,
        ),
        ("a sewer, 1:1000 over 900 m", 0.0, 0.0, 900.0, 1.0e3),
        ("a floor, 1:100 at (900, 900)", 900.0, 900.0, 10.0, 100.0),
        ("a shaft, 10 um over 5 m", 0.0, 0.05, 5.0, 5.0e5),
    ]
    .into_iter()
    .filter_map(
        |(what, x0, y0, run, fallen)| match fall(x0, y0, run, fallen) {
            Ok(d) if d.abs() <= eps => None,
            other => Some(format!("{what}: {other:?}")),
        },
    )
    .collect();
    assert!(refused.is_empty(), "{refused:#?}");
}

/// **At `Interval` the leg's end holds the typed corner**, in an enclosure
/// under ε wide.
#[test]
fn the_enclosure_holds_the_typed_corner() {
    let eps = Tol::witness().eps();
    for (run, slope) in [(0.1_f64, 1e-4), (1.0, 1e-3), (100.0, 1e-1)] {
        let rise = run * slope;
        let steps = vec![
            at(0.0, 0.0),
            toward(1.0, slope),
            at_y(rise),
            to(0.5 * run, run),
            home(),
        ];
        let (lo, hi) = swept::<Interval>(steps)
            .unwrap_or_else(|e| panic!("{run} at {slope:e}: {e}"))
            .iter()
            .map(|p| (p[0].lo(), p[0].hi()))
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .expect("vertices");
        assert!(
            lo <= run && run <= hi && hi - lo <= eps,
            "{run} at {slope:e}: [{lo}, {hi}]"
        );
    }
}

/// **A leg run onto a flat face's trace is placed within ε, or refused**,
/// as one run to the same written coordinate is. The face stands at
/// `y = 600`, and the leg meets it 1 m along.
#[test]
#[ignore = "red: 1136 eps off at slope 1e-7, eps 1e-9 (a-shallow-drawn-legs-end-is-fixed-only-as-well-as-its-pen)"]
fn a_leg_onto_a_flat_trace_is_placed_or_refused() {
    use editor_core::{
        DrawnOn, Operand, TraceCrossing, TracePassage, all_faces, face_carrier_kind,
    };
    let eps = Tol::witness().eps();
    let evaluated = |doc: &ProfileDoc| {
        evaluate::<f64>(
            doc,
            None,
            &CancelToken::new(),
            &EvalOptions::default(),
            Tol::witness(),
        )
    };
    let doc = ProfileDoc::empty_derived("review_11210_trace", Tol::witness());
    let (doc, block) = crate::blocks::block(doc, (-50.0, 50.0), (600.0, 610.0), 1.0);
    let ev = evaluated(&doc);
    let frame = editor_core::test_support::frame_on(
        &doc,
        &Operand::output(block, 0),
        &geom_core::RigidMotion::identity(),
        Tol::witness(),
    );
    let mut built = 0;
    for slope in [1e-2, 1e-4, 1e-5, 1e-6, 1e-7] {
        let y0 = 600.0 - slope;
        let x = (600.0 - y0) / slope;
        // The leg enters one of the planes, and is refused by the others.
        for wall in all_faces(&ev, block)
            .into_iter()
            .filter(|n| face_carrier_kind(&ev, block, n) == Ok(geom::SurfaceKind::Plane))
        {
            let (doc, profile) = fixture::insert(
                doc.clone(),
                Node::Profile(ProfileProgram {
                    loops: vec![
                        LoopProgram::Chain(vec![
                            at(0.0, y0),
                            toward(1.0, slope),
                            ProgramStep::LineTo(ProgramTarget::OnTrace {
                                face: 0,
                                crossing: TraceCrossing::first(TracePassage::Enter),
                            }),
                            to(0.5, 590.0),
                            home(),
                        ])
                        .into(),
                    ],
                    ids: Vec::new(),
                    on: Some(DrawnOn {
                        frame: frame.clone(),
                        faces: vec![Operand::select(Operand::output(block, 0), vec![wall])],
                    }),
                }),
            );
            let ev = evaluated(&doc);
            if ev.node_error(profile).is_some() {
                continue;
            }
            let ValuePayload::Profile(p) = &ev.value(profile).expect("a value").payload else {
                panic!("a profile")
            };
            let off = p
                .validated
                .loops()
                .next()
                .unwrap()
                .segments()
                .iter()
                .map(|s| (s.start.x - x).abs())
                .fold(f64::MAX, f64::min);
            built += 1;
            assert!(
                off <= eps,
                "slope {slope:e}: {off:e} m off, {} eps",
                off / eps
            );
        }
    }
    assert!(built > 0, "the steepest leg meets the face");
}
