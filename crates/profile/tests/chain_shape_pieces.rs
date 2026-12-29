//! **A chain's shape draws what its replay draws.** For every chain of
//! the census corpus and a set of fillet arrangements (every fillet verb
//! among the chains where every fit is `Positive`), the replay leaves
//! out of the schedule `chain_shape` walks exactly the pieces its fits
//! leave undrawn (`chain_shape_random::filled`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::coverage_corpus;
use geom_core::{Point2, Tol};
use profile::{
    ArcData, DirectedTarget, Direction, ReplayStructure, Step, Target, chain_shape,
    replay_recording,
};
use std::f64::consts::FRAC_PI_2;

fn arrangements() -> Vec<(&'static str, Vec<Step<f64>>)> {
    let p = Point2::new;
    let lt = |x, y| Step::LineTo(Target::Point(p(x, y)));
    let fillet = |r| Step::Fillet { radius: r };
    let up = Step::Toward { dx: 0.0, dy: 1.0 };
    let east = Step::Toward { dx: 1.0, dy: 0.0 };
    vec![
        // The far-end anchor's own segment is its leg.
        (
            "far end",
            vec![
                Step::Start(p(0.0, 0.0)),
                east,
                fillet(0.5),
                up,
                Step::FarEndTo(p(2.0, 2.0)),
                lt(0.0, 2.0),
                Step::LineTo(Target::Start),
            ],
        ),
        // Both runs fit Zero: neither is drawn, nor is the far end's leg.
        (
            "far end, exact fit",
            vec![
                Step::Start(p(0.0, 0.0)),
                east,
                fillet(2.0),
                up,
                Step::FarEndTo(p(2.0, 2.0)),
                lt(0.0, 2.0),
                Step::LineTo(Target::Start),
            ],
        ),
        // A riding arrival: the next straight leg draws the run out, as
        // its own leg.
        (
            "rides on",
            vec![
                Step::Start(p(0.0, 0.0)),
                Step::Angle(0.0),
                fillet(1.0),
                Step::At(p(10.0, 10.0)),
                Step::Angle(FRAC_PI_2),
                Step::Line(3.0),
                lt(0.0, 13.0),
                Step::LineTo(Target::Start),
            ],
        ),
        // The arrival bound by `line_to` from its anchor: that leg draws
        // the run out.
        (
            "line_to arrival",
            vec![
                Step::Start(p(0.0, 0.0)),
                Step::Angle(0.0),
                fillet(1.0),
                Step::At(p(10.0, 5.0)),
                lt(10.0, 10.0),
                lt(0.0, 10.0),
                Step::LineTo(Target::Start),
            ],
        ),
        // Two fillets in a row: the side between them is the second's
        // run in.
        (
            "two fillets",
            vec![
                Step::Start(p(0.0, 0.0)),
                Step::Angle(0.0),
                fillet(1.0),
                Step::At(p(10.0, 5.0)),
                Step::Angle(FRAC_PI_2),
                fillet(1.0),
                Step::At(p(0.0, 10.0)),
                Step::Angle(core::f64::consts::PI),
                Step::Line(1.0),
                Step::LineTo(Target::Start),
            ],
        ),
        // The second fillet's run in fits `Zero`, and the first's run
        // out trails the anchor: the run in is drawn to the anchor.
        (
            "two fillets, the second's run in zero",
            vec![
                Step::Start(p(0.0, 0.0)),
                east,
                fillet(0.5),
                Step::At(p(2.0, 1.0)),
                Step::Angle(FRAC_PI_2),
                fillet(2.0),
                Step::Toward { dx: -1.0, dy: 0.0 },
                Step::At(p(-1.0, 3.0)),
                Step::Line(1.0),
                Step::LineTo(Target::Start),
            ],
        ),
        (
            "arc onto",
            vec![
                Step::Start(p(0.0, 0.0)),
                east,
                Step::Line(5.0),
                Step::ArcOnto(DirectedTarget::Point {
                    p: p(10.0, 3.0),
                    dir: Direction::Toward { dx: 0.0, dy: 1.0 },
                }),
                lt(0.0, 10.0),
                Step::LineTo(Target::Start),
            ],
        ),
        // The fused verb's arrival arc is consumed whole by its fillet:
        // its run out fits `Zero` and is not drawn.
        (
            "fused arrival, exact fit",
            vec![
                Step::Start(p(0.0, 2.0)),
                lt(0.0, 0.0),
                Step::Toward { dx: 2.0, dy: 0.0 },
                Step::FilletArc {
                    radius: 1.0,
                    spec: ArcData::Center {
                        c: p(0.0, 0.0),
                        winding: profile::ArcSweep::Ccw,
                        target: Target::Start,
                    },
                },
            ],
        ),
        // A fillet on an arc leg's end runs in along its tangent ray.
        (
            "arc leg, fillet",
            vec![
                Step::Start(p(0.0, 0.0)),
                Step::ArcTo(ArcData::Bulge {
                    target: Target::Point(p(10.0, 0.0)),
                    b: 0.2,
                }),
                Step::Tangent,
                fillet(1.0),
                up,
                Step::FarEndTo(p(12.0, 10.0)),
                lt(0.0, 10.0),
                Step::LineTo(Target::Start),
            ],
        ),
        // A fillet at the seam is the closing segment.
        (
            "seam",
            vec![
                Step::Start(p(4.0, 0.0)),
                lt(10.0, 0.0),
                lt(10.0, 10.0),
                lt(5.0, 5.0),
                Step::Tangent,
                fillet(1.0),
                Step::CloseTo,
            ],
        ),
        (
            "continue",
            vec![
                Step::Start(p(0.0, 0.0)),
                lt(10.0, 0.0),
                Step::Tangent,
                Step::LineTo(Target::Point(p(20.0, 0.0))),
                lt(20.0, 10.0),
                Step::LineTo(Target::Start),
            ],
        ),
    ]
}

/// Whether every fillet the record resolved fits with length to spare
/// on both sides.
fn generic(record: &ReplayStructure) -> bool {
    record
        .fillets
        .iter()
        .all(|f| f.fit_in == geom_core::Sign::Positive && f.fit_out == geom_core::Sign::Positive)
}

#[test]
fn a_chains_shape_draws_what_its_replay_draws() {
    let mut chains: Vec<(String, Vec<Step<f64>>)> = coverage_corpus()
        .into_iter()
        .enumerate()
        .map(|(i, closed)| (format!("corpus {i}"), closed.program))
        .collect();
    chains.extend(arrangements().into_iter().map(|(n, s)| (n.to_owned(), s)));
    let (mut compared, mut undrawn) = (0, 0);
    let mut whole: Vec<profile::Verb> = Vec::new();
    for (name, steps) in &chains {
        let forms: Vec<profile::StepForm> = steps.iter().map(Step::form).collect();
        let shape =
            chain_shape(&forms).unwrap_or_else(|f| panic!("{name}: the shape refuses {f:?}"));
        let (_, record) = replay_recording(steps, Tol::witness())
            .unwrap_or_else(|e| panic!("{name} does not replay: {e}"));
        let left = crate::chain_shape_random::filled(steps, &shape, &record)
            .unwrap_or_else(|what| panic!("{name}: {what}"));
        undrawn += left;
        if generic(&record) {
            compared += 1;
            whole.extend(steps.iter().map(Step::verb));
        }
    }
    assert!(
        compared >= 10 && undrawn >= 4,
        "{compared} compared whole, {undrawn} pieces a fit left undrawn"
    );
    for verb in [
        profile::Verb::Fillet,
        profile::Verb::FilletArc,
        profile::Verb::ArcFillet,
        profile::Verb::ArcFilletArc,
    ] {
        assert!(
            whole.contains(&verb),
            "a chain compared whole holds {verb:?}"
        );
    }
}

/// **A seam fillet's close fills its run in and arc, settles the seam
/// and retrims the first piece's start**, each item's window the steps
/// since the last fill, the seam's and the retrim's the first piece's
/// too; an `arc_onto`'s leg is filled at its own step, its window that
/// step; and the fill after a binder resolved a fillet trails its arrival.
#[test]
fn the_close_settles_the_seam_and_retrims_the_first_piece() {
    use profile::{Piece, PieceRole as R, Scheduled, Settles};
    let p = Point2::new;
    let lt = |x, y| Step::LineTo(Target::Point(p(x, y)));
    let piece = |step, role| Piece { step, role };
    let item = |settles, window: &[usize]| Scheduled {
        settles,
        window: window.to_vec(),
        trails: false,
    };
    let seam: Vec<Step<f64>> = vec![
        Step::Start(p(4.0, 0.0)),
        lt(10.0, 0.0),
        lt(10.0, 10.0),
        lt(5.0, 5.0),
        Step::Tangent,
        Step::Fillet { radius: 1.0 },
        Step::CloseTo,
    ];
    let forms: Vec<_> = seam.iter().map(Step::form).collect();
    let shape = chain_shape(&forms).expect("the seam chain walks");
    let (first, run_in, arc) = (piece(1, R::Leg), piece(5, R::RunIn), piece(5, R::Arc));
    assert_eq!(
        shape.schedule.step(6),
        [
            item(Settles::Fill(run_in), &[4, 5, 6]),
            item(
                Settles::Joint {
                    at: run_in,
                    continues: true
                },
                &[4, 5, 6]
            ),
            item(Settles::Fill(arc), &[4, 5, 6]),
            item(
                Settles::Joint {
                    at: arc,
                    continues: false
                },
                &[4, 5, 6]
            ),
            item(
                Settles::Joint {
                    at: first,
                    continues: false
                },
                &[0, 1, 4, 5, 6]
            ),
            item(Settles::Retrim(first), &[0, 1, 4, 5, 6]),
        ],
        "the close's schedule"
    );
    assert!(
        shape.schedule.step(5).is_empty(),
        "the fillet fills nothing"
    );
    let onto: Vec<Step<f64>> = vec![
        Step::Start(p(0.0, 0.0)),
        Step::Toward { dx: 1.0, dy: 0.0 },
        Step::Line(5.0),
        Step::ArcOnto(DirectedTarget::Point {
            p: p(10.0, 3.0),
            dir: Direction::Toward { dx: 0.0, dy: 1.0 },
        }),
        lt(0.0, 10.0),
        Step::LineTo(Target::Start),
    ];
    let forms: Vec<_> = onto.iter().map(Step::form).collect();
    let shape = chain_shape(&forms).expect("the arc_onto chain walks");
    let (_, record) = replay_recording(&onto, Tol::witness()).expect("the arc_onto chain replays");
    let owned: Vec<Vec<usize>> = (0..onto.len()).map(|k| record.owned(k).collect()).collect();
    assert_eq!(
        owned,
        [vec![], vec![], vec![0], vec![1], vec![2], vec![3]],
        "the arc_onto owns its leg"
    );
    assert_eq!(
        shape.schedule.step(3)[0],
        item(Settles::Fill(piece(3, R::Leg)), &[3]),
        "the arc_onto fills its leg"
    );
    let bound: Vec<Step<f64>> = vec![
        Step::Start(p(0.0, 0.0)),
        Step::Toward { dx: 1.0, dy: 0.0 },
        Step::Fillet { radius: 1.0 },
        Step::At(p(5.0, 5.0)),
        Step::Toward { dx: 0.0, dy: 1.0 },
        Step::Fillet { radius: 1.0 },
        Step::At(p(0.0, 10.0)),
        Step::Toward { dx: -1.0, dy: 0.0 },
        Step::Line(1.0),
    ];
    let forms: Vec<_> = bound.iter().map(Step::form).collect();
    let shape = profile::path_shape(&forms).expect("the bound chain walks");
    let trails: Vec<(usize, Piece, bool)> = shape
        .schedule
        .items()
        .filter_map(|(at, item)| match item.settles {
            Settles::Fill(piece) => Some((at, piece, item.trails)),
            _ => None,
        })
        .collect();
    assert_eq!(
        trails,
        [
            (4, piece(2, R::RunIn), false),
            (4, piece(2, R::Arc), false),
            (7, piece(5, R::RunIn), true),
            (7, piece(5, R::Arc), false),
            (8, piece(8, R::Leg), true),
        ],
        "a fill trails the arrival a binder bound, until a piece is filled"
    );
}
