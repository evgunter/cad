//! **A sweep follows its path past a joint that a check accepted**
//! (DESIGN `[variables.kinds]`, a path sweep). A leg whose own data fix
//! its departure may leave a bound direction by up to the tolerance over
//! its arm, so a leg of a millimetre may tilt by a thousand times the
//! tolerance. Every row draws such legs and then ten metres of path: the
//! end cap stands on the path's own end, to a few tolerances, where a
//! tilt left out would carry it off by the tilt times the ten metres.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::FRAC_PI_2;

use editor_core::test_support::AnyEvaluate;
use editor_core::{
    Formula, LoopProgram, Node, ProfileDoc, ProfileProgram, ProgramArcData, ProgramDirectedTarget,
    ProgramDirection, ProgramStep, ProgramTarget, RecipeNodeId, SweepMotion, ValuePayload,
};
use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, Point2, Sym, Tol, Vec2};
use profile::{ArcSide, ArcSweep};

use crate::corpus;
use crate::fixture::{ang, insert, len, len2, scl};

type Steps = Vec<ProgramStep<Formula>>;

/// The length of the short legs, and the radius of the short arcs: a
/// millimetre, or a tenth of a metre near the least tolerance, where a
/// box's rounding over a shorter leg is an angle that carries the last
/// leg's end off by the tolerance, and the sweep refuses to say where it
/// is.
fn short() -> f64 {
    if fine() { 0.1 } else { 1e-3 }
}

/// Whether the run is near the least tolerance.
fn fine() -> bool {
    Tol::witness().eps() < 1e-10
}

/// The length of the last leg, which carries a heading's error.
const LONG: f64 = 10.0;

/// What the arithmetic over ten metres may add, at a box too.
const ROUNDING: f64 = 1e-12;

/// The slack each drawn joint uses: nine tenths of the tolerance.
fn slack() -> f64 {
    0.9 * Tol::witness().eps()
}

fn to(p: Point2<f64>) -> ProgramTarget<Formula> {
    ProgramTarget::Point(len2([p.x, p.y]).into())
}

fn unit(angle: f64) -> Vec2<f64> {
    Vec2::new(angle.cos(), angle.sin())
}

fn left(v: Vec2<f64>) -> Vec2<f64> {
    Vec2::new(-v.y, v.x)
}

/// An arc leaving `from` along the angle `start`, turning by `sweep`.
#[derive(Clone, Copy)]
struct Arc {
    from: Point2<f64>,
    radius: f64,
    start: f64,
    sweep: f64,
}

impl Arc {
    fn centre(self) -> Point2<f64> {
        self.from + left(unit(self.start)) * (self.radius * self.sweep.signum())
    }

    fn at(self, part: f64) -> Point2<f64> {
        let spoke = left(unit(self.start + part * self.sweep));
        self.centre() - spoke * (self.radius * self.sweep.signum())
    }

    fn end(self) -> Point2<f64> {
        self.at(1.0)
    }

    fn bulge(self) -> ProgramStep<Formula> {
        ProgramStep::ArcTo(ProgramArcData::Bulge {
            target: to(self.end()),
            b: scl((self.sweep / 4.0).tan()),
        })
    }

    fn via(self) -> ProgramStep<Formula> {
        let q = self.at(0.5);
        ProgramStep::ArcTo(ProgramArcData::Via {
            q: len2([q.x, q.y]).into(),
            target: to(self.end()),
        })
    }

    fn center(self) -> ProgramStep<Formula> {
        let c = self.centre();
        ProgramStep::ArcTo(ProgramArcData::Center {
            c: len2([c.x, c.y]).into(),
            winding: if self.sweep > 0.0 {
                ArcSweep::Ccw
            } else {
                ArcSweep::Cw
            },
            target: to(self.end()),
        })
    }
}

/// A section a metre square, `across` the path to its left, and `steps`,
/// with the sweep of the one along the other: the document, the path and
/// the sweep.
fn drawn((far, near): (f64, f64), steps: Steps) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived(
        "a_sweep_follows_a_path_whose_joints_are_checked",
        Tol::witness(),
    );
    let program = |lp: LoopProgram<Formula>| {
        Node::Profile(ProfileProgram {
            loops: vec![lp.into()],
            ids: Vec::new(),
            on: None,
        })
    };
    let square =
        LoopProgram::polygon([(far, -0.5), (near, -0.5), (near, 0.5), (far, 0.5)]).unwrap();
    let (doc, profile) = insert(doc, program(square));
    let (doc, path) = insert(
        doc,
        Node::Path(ProfileProgram {
            loops: vec![LoopProgram::Chain(steps).into()],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, sweep) = insert(
        doc,
        Node::Sweep {
            section: profile.into(),
            motion: SweepMotion::Path {
                path: path.into(),
                heading: ang(0.0),
            },
        },
    );
    (doc, path, sweep)
}

/// The unit square with its near side a quarter to the right of the
/// path, clear of the axis of every short turn to the left, swept along
/// `steps` at the scalar `T`; and how far the farthest corner of the end
/// cap the path's own end asks for is from the body's nearest vertex, read
/// at the far end of its box. `Err` where the sweep does not build.
fn off<T: AnyEvaluate>(steps: Steps) -> Result<f64, String> {
    let (far, near) = (-1.25, -0.25);
    let (doc, path, sweep) = drawn((far, near), steps);
    let at_f64 = corpus::eval::<f64>(&doc);
    let chain = match at_f64.usable(path).map(|v| v.payload.clone()) {
        Ok(ValuePayload::Path(path)) => path.chain.clone(),
        _ => return Err(format!("the path refuses: {:?}", at_f64.stand(path))),
    };
    let ev = corpus::eval::<T>(&doc);
    if ev.usable(sweep).is_err() {
        return Err(format!("the sweep refuses: {:?}", corpus::failures(&ev)));
    }
    let body = corpus::body_of(&ev, sweep);
    // The path's start frame on the profile: its heading along +z and
    // its left along +x.
    let (origin, heading) = (chain.start(), chain.heading().get());
    let on_profile = |v: Vec2<f64>| (left(heading).dot(v), heading.dot(v));
    let last = chain.legs().last().expect("a leg");
    let (x, z) = on_profile(last.to - origin);
    let chord = last.to - last.from;
    // The section's +x stands on the path's left.
    let (lx, lz) = on_profile(left(chord) * (1.0 / chord.norm()));
    let mut worst = 0.0_f64;
    for side in [near, far] {
        for y in [-0.5, 0.5] {
            let corner = [x + side * lx, y, z + side * lz];
            let far = |x: T, at: f64| (x.lo() - at).abs().max((x.hi() - at).abs());
            let nearest = body
                .vertex_points()
                .map(|(_, p)| [p.x, p.y, p.z])
                .map(|p| core::array::from_fn(|k| far(p[k], corner[k])))
                .map(|[x, y, z]: [f64; 3]| x.hypot(y).hypot(z))
                .fold(f64::INFINITY, f64::min);
            worst = worst.max(nearest);
        }
    }
    Ok(worst)
}

/// `steps` after an entry at the origin along `+x` and a leg of two, and
/// before the long leg, tangent to what they end on.
fn between(steps: Steps) -> Steps {
    let mut all = vec![
        ProgramStep::Start(len2([0.0, 0.0]).into()),
        ProgramStep::Angle(ang(0.0)),
        ProgramStep::Line(len(2.0)),
    ];
    all.extend(steps);
    all.extend([ProgramStep::Tangent, ProgramStep::Line(len(LONG))]);
    all
}

/// A short left quarter turn from `from`, tilted off `start` by all the
/// slack its arm leaves it.
fn tilted(from: Point2<f64>, start: f64) -> Arc {
    Arc {
        from,
        radius: short(),
        start: start + slack() / short(),
        sweep: FRAC_PI_2,
    }
}

/// Two left arcs in a row on one circle of radius one, the first tilted by
/// `part` of the tolerance over its chord, each written by `step`.
fn on_one_circle(
    [first, second]: [f64; 2],
    part: f64,
    step: fn(Arc) -> ProgramStep<Formula>,
) -> Steps {
    let chord = 2.0 * (first / 2.0).sin();
    let first = Arc {
        from: Point2::new(2.0, 0.0),
        radius: 1.0,
        start: part * Tol::witness().eps() / chord.min(1.0),
        sweep: first,
    };
    let second = Arc {
        from: first.end(),
        start: first.start + first.sweep,
        sweep: second,
        ..first
    };
    between(vec![
        ProgramStep::Tangent,
        step(first),
        ProgramStep::Tangent,
        step(second),
    ])
}

/// The rows: a label, the program, and how far off the end cap may stand,
/// in tolerances: two for each joint that uses the slack, and more where
/// it leads into an arc of a small turn, whose length changes by the slack
/// over the turn.
fn rows() -> Vec<(&'static str, Steps, f64)> {
    let base = Point2::new(2.0, 0.0);
    let end_at = |x: f64, y: f64| {
        ProgramStep::ArcTo(ProgramArcData::End {
            target: ProgramTarget::Point(len2([x, y]).into()),
        })
    };
    let arc = tilted(base, 0.0);
    // Its radius is far more than its length, up to where its sagitta is
    // forty tolerances and the tilt is a good part of its turn.
    let flat = {
        let radius = (short() * short() / (320.0 * Tol::witness().eps())).min(100.0);
        Arc {
            from: base,
            radius,
            start: slack() / short(),
            sweep: short() / radius,
        }
    };
    // At a coarse tolerance its turn is no small one, and it runs on its own
    // circle.
    let flat_allowed = match 1.0 / flat.sweep {
        over if over < 20.0 => 2.0 + over,
        _ => 2.0,
    };
    let mut rows = vec![
        (
            "a line to a point off the ray",
            between(vec![
                ProgramStep::Tangent,
                ProgramStep::LineTo(ProgramTarget::Point(len2([2.0 + short(), slack()]).into())),
            ]),
            2.0,
        ),
        (
            "a tangent arc whose target reads on the ray",
            between(vec![ProgramStep::Tangent, end_at(2.0 + short(), slack())]),
            2.0,
        ),
        (
            "a straight bulge",
            between(vec![
                ProgramStep::Tangent,
                ProgramStep::ArcTo(ProgramArcData::Bulge {
                    target: ProgramTarget::Point(len2([2.0 + short(), slack()]).into()),
                    b: scl(0.0),
                }),
            ]),
            2.0,
        ),
        (
            "a bulge",
            between(vec![ProgramStep::Tangent, arc.bulge()]),
            2.0,
        ),
        ("a via", between(vec![ProgramStep::Tangent, arc.via()]), 2.0),
        (
            "a centre",
            between(vec![ProgramStep::Tangent, arc.center()]),
            2.0,
        ),
        (
            "a flat arc",
            between(vec![ProgramStep::Tangent, flat.bulge()]),
            flat_allowed,
        ),
        (
            "a corner after a tilted arc",
            between(vec![
                ProgramStep::Tangent,
                arc.bulge(),
                ProgramStep::Turn(ang(0.5)),
                ProgramStep::Line(len(1.0)),
            ]),
            2.0,
        ),
        (
            "a tilted arc leaving a corner",
            between(vec![ProgramStep::Turn(ang(0.5)), tilted(base, 0.5).bulge()]),
            2.0,
        ),
        (
            "a tilted arc leaving the entry",
            vec![
                ProgramStep::Start(len2([0.0, 0.0]).into()),
                ProgramStep::Angle(ang(0.0)),
                tilted(Point2::origin(), 0.0).bulge(),
                ProgramStep::Tangent,
                ProgramStep::Line(len(LONG)),
            ],
            2.0,
        ),
        (
            "an arc onto a direction that its chord runs along",
            vec![
                ProgramStep::Start(len2([0.0, 0.0]).into()),
                ProgramStep::ArcOnto(ProgramDirectedTarget::Point {
                    p: len2([short(), slack()]).into(),
                    dir: ProgramDirection::Angle(ang(0.0)),
                }),
                ProgramStep::Tangent,
                ProgramStep::Line(len(LONG)),
            ],
            2.0,
        ),
    ];
    // Three short legs in a row, each off the one before it the same way.
    let mut straight = Vec::new();
    for k in 1..=3u32 {
        let k = f64::from(k);
        // Each is off the bearing the one before it hands on.
        straight.extend([ProgramStep::Tangent, end_at(2.0 + k * short(), k * slack())]);
    }
    rows.push(("three tangent arcs on the ray", between(straight), 6.0));
    let mut arcs = Vec::new();
    let mut from = (base, 0.0);
    for _ in 0..3 {
        let next = Arc {
            sweep: 0.4,
            ..tilted(from.0, from.1)
        };
        arcs.extend([ProgramStep::Tangent, next.bulge()]);
        from = (next.end(), next.start + next.sweep);
    }
    rows.push(("three tilted arcs", between(arcs), 8.0));
    // A fillet whose two sides are each as long as the setback asks, to
    // within the tolerance: its arc runs from the one's end to the
    // other's, and the run after it leaves along the arrival's tangent.
    let (turn, onto) = (1.0, 0.5);
    let fillet = Arc {
        from: base,
        radius: short(),
        start: 0.0,
        sweep: turn,
    };
    let foot = fillet.end();
    let c = foot + left(unit(turn)) * onto + Vec2::new(slack() * 0.5, 0.0);
    let past = Arc {
        from: foot,
        radius: onto,
        start: turn,
        sweep: slack() * 0.5 / onto,
    };
    rows.push((
        "a fillet that fills both its sides",
        between(vec![
            ProgramStep::Tangent,
            ProgramStep::FilletArc {
                radius: len(short()),
                spec: ProgramArcData::Center {
                    c: len2([c.x, c.y]).into(),
                    winding: ArcSweep::Ccw,
                    target: to(past.end()),
                },
            },
        ]),
        4.0,
    ));
    // Nothing here is checked: the control for the rows' own rounding.
    rows.push((
        "an arc built off the bound direction",
        between(vec![
            ProgramStep::Tangent,
            ProgramStep::ArcTo(ProgramArcData::Sweep {
                r: len(short()),
                side: ArcSide::Left,
                angle: ang(FRAC_PI_2),
            }),
        ]),
        0.0,
    ));
    // Two arcs drawn on one circle turn about one axis, whatever the
    // joints let through.
    rows.extend([
        (
            "two arcs on one circle",
            on_one_circle([0.8, 0.8], 0.5, Arc::center),
            2.0,
        ),
        (
            "a short arc and a long one on one circle",
            on_one_circle([0.1, 0.8], 0.9, Arc::center),
            11.0,
        ),
        (
            "two bulges on one circle",
            on_one_circle([0.8, 0.8], 0.5, Arc::bulge),
            2.0,
        ),
        (
            "two arcs on one circle, tangent as drawn",
            on_one_circle([0.8, 0.8], 0.0, Arc::center),
            0.0,
        ),
        (
            "two bulges on one circle, tangent as drawn",
            on_one_circle([0.8, 0.8], 0.0, Arc::bulge),
            0.0,
        ),
    ]);
    rows
}

/// Whether a box leaves the sweep undecided for its width: an edge's
/// description, or the section's clearance of an axis far off. Whether two
/// arcs turn about one axis is not among them.
fn too_wide(refused: &str) -> bool {
    refused.contains("Indeterminate")
        && (refused.contains("DescriptionUncertified") || refused.contains("SliverAxisClearance"))
}

/// Every row at `T`, its end cap as near the path's end as the row allows.
/// A box `lane` near the least tolerance may leave a row's sweep undecided
/// ([`too_wide`]); a sweep that it builds stands where the others do.
fn stands_on_the_paths_end<T: AnyEvaluate>(lane: bool) {
    let eps = Tol::witness().eps();
    let missed: Vec<String> = rows()
        .into_iter()
        .filter_map(|(label, steps, allowed)| {
            let within = allowed * eps + ROUNDING;
            match off::<T>(steps) {
                Ok(off) if off <= within => None,
                Ok(off) => Some(format!("{label}: off by {off:e}, more than {within:e}")),
                Err(refused) if lane && fine() && too_wide(&refused) => {
                    test_utils::vacuity::clause_not_asked(
                        "a sweep follows its path, in a lane",
                        label,
                        "the box leaves the sweep undecided at this tolerance",
                    );
                    None
                }
                Err(refused) => Some(format!("{label}: {refused}")),
            }
        })
        .collect();
    assert!(missed.is_empty(), "{}", missed.join("\n"));
}

#[test]
fn the_end_cap_stands_on_the_paths_end() {
    stands_on_the_paths_end::<f64>(false);
}

#[test]
fn the_end_cap_stands_on_the_paths_end_at_interval() {
    stands_on_the_paths_end::<Interval>(true);
}

#[test]
fn the_end_cap_stands_on_the_paths_end_at_sym() {
    stands_on_the_paths_end::<Sym<Interval>>(true);
}

/// **An arc so short that its own box is wide refuses at a box, tangent or
/// not**: it starts at a computed point, whose box over the arc's chord is
/// an angle that carries the far end off by about the tolerance. A point
/// builds it.
#[test]
fn a_short_arcs_box_leaves_the_sweep_undecided() {
    let eps = Tol::witness().eps();
    if eps > 1e-8 {
        test_utils::vacuity::clause_not_asked(
            "a sweep past a short arc, in a lane",
            "a short arc",
            "an arc this short is no longer than the tolerance",
        );
        return;
    }
    let arc = Arc {
        from: Point2::new(2.0, 0.0),
        radius: 1e-14 / eps,
        start: 0.0,
        sweep: FRAC_PI_2,
    };
    let steps = || between(vec![ProgramStep::Tangent, arc.bulge()]);
    assert!(off::<f64>(steps()).unwrap() < eps);
    let refused = off::<Interval>(steps()).unwrap_err();
    assert!(too_wide(&refused), "{refused}");
}

/// **A section too near the axis of an arc that the sweep turns at another
/// radius is told both**: the drawn radius clears the section, so asking
/// for a greater one would be no help.
#[test]
fn a_bend_at_another_radius_than_drawn_says_so() {
    let eps = Tol::witness().eps();
    let chord = (10.0 * eps).sqrt();
    let arc = Arc {
        from: Point2::new(2.0, 0.0),
        radius: 1.0,
        start: slack() / chord,
        sweep: chord,
    };
    let steps = between(vec![ProgramStep::Tangent, arc.bulge()]);
    let (doc, _, sweep) = drawn((-0.05, 0.95), steps);
    let ev = corpus::eval::<f64>(&doc);
    let said = ev.node_error(sweep).expect("refuses").kind.to_string();
    assert!(
        said.contains("drawn with a radius of 1 m")
            && said.contains("turns at a radius of 0.917 m")
            && said.contains("reaches 0.95 m"),
        "{said}"
    );
}
