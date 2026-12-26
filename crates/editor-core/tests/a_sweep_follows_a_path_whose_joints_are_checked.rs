//! **A sweep follows its path past a joint that a check accepted**
//! (DESIGN `[variables.kinds]`, a path sweep). A leg whose own data fix
//! its departure may leave a bound direction by up to the tolerance over
//! its arm, so a leg of a millimetre may tilt by a thousand times the
//! tolerance. Every row draws such legs and then ten metres of path: the
//! end cap stands on the path's own end, to a few tolerances, where a
//! tilt left out would carry it off by the tilt times the ten metres.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::FRAC_PI_2;

use editor_core::{
    Formula, LoopProgram, Node, ProfileDoc, ProfileProgram, ProgramArcData, ProgramStep,
    ProgramTarget, ValuePayload,
};
use geom_core::{Point2, Tol, Vec2};
use profile::{ArcSide, ArcSweep};

use crate::corpus;
use crate::fixture::{self, ang, insert, len, len2, scl};

type Steps = Vec<ProgramStep<Formula>>;

/// The length of the short legs, and the radius of the short arcs.
const SHORT: f64 = 1e-3;
/// The length of the last leg, which carries a heading's error.
const LONG: f64 = 10.0;

/// The slack each drawn joint uses: nine tenths of the tolerance.
fn slack() -> f64 {
    0.9 * Tol::witness().eps()
}

fn to(p: Point2<f64>) -> ProgramTarget<Formula> {
    ProgramTarget::Point(len2([p.x, p.y]))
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
            q: len2([q.x, q.y]),
            target: to(self.end()),
        })
    }

    fn center(self) -> ProgramStep<Formula> {
        let c = self.centre();
        ProgramStep::ArcTo(ProgramArcData::Center {
            c: len2([c.x, c.y]),
            winding: if self.sweep > 0.0 {
                ArcSweep::Ccw
            } else {
                ArcSweep::Cw
            },
            target: to(self.end()),
        })
    }
}

/// The unit square with its near side a quarter to the right of the
/// path, clear of the axis of every short turn to the left, swept along
/// `steps`; and how far the farthest corner of the end cap the path's own
/// end asks for is from the body's nearest vertex.
fn off(label: &str, steps: Steps) -> f64 {
    let doc = ProfileDoc::empty_derived(
        "a_sweep_follows_a_path_whose_joints_are_checked",
        Tol::witness(),
    );
    let program = |lp| {
        Node::Profile(ProfileProgram {
            loops: vec![lp],
            ids: Vec::new(),
            on: None,
        })
    };
    let (near, far) = (-0.25, -1.25);
    let square =
        LoopProgram::polygon([(far, -0.5), (near, -0.5), (near, 0.5), (far, 0.5)]).unwrap();
    let (doc, profile) = insert(doc, program(square));
    let (doc, path) = insert(
        doc,
        Node::Path(ProfileProgram {
            loops: vec![LoopProgram::Chain(steps)],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, sweep) = insert(
        doc,
        Node::Sweep {
            profile: profile.into(),
            path: path.into(),
            heading: ang(0.0),
        },
    );
    let ev = corpus::eval::<f64>(&doc);
    let drawn = match &ev.usable(path).map(|v| v.payload.clone()) {
        Ok(ValuePayload::Path(chain)) => chain.clone(),
        _ => panic!("{label}: the path draws: {:?}", ev.stand(path)),
    };
    assert!(
        ev.usable(sweep).is_ok(),
        "{label}: the sweep builds: {:?}",
        fixture::own_failure(&ev, sweep)
    );
    let body = corpus::body_of(&ev, sweep);
    // The path's start frame on the profile: its heading along +z and
    // its left along +x.
    let (origin, heading) = (drawn.start(), drawn.heading().get());
    let on_profile = |v: Vec2<f64>| (left(heading).dot(v), heading.dot(v));
    let last = drawn.legs().last().expect("a leg");
    let (x, z) = on_profile(last.to - origin);
    let chord = last.to - last.from;
    // The section's +x stands on the path's left.
    let (lx, lz) = on_profile(left(chord) * (1.0 / chord.norm()));
    let mut worst = 0.0_f64;
    for side in [near, far] {
        for y in [-0.5, 0.5] {
            let corner = geom_core::Point3::new(x + side * lx, y, z + side * lz);
            let nearest = body
                .vertex_points()
                .map(|(_, p)| (p - corner).norm())
                .fold(f64::INFINITY, f64::min);
            worst = worst.max(nearest);
        }
    }
    worst
}

/// `steps` after an entry at the origin along `+x` and a leg of two, and
/// before the long leg, tangent to what they end on.
fn between(steps: Steps) -> Steps {
    let mut all = vec![
        ProgramStep::At(len2([0.0, 0.0])),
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
        radius: SHORT,
        start: start + slack() / SHORT,
        sweep: FRAC_PI_2,
    }
}

/// The rows: a label, the program, and how many joints use the slack.
fn rows() -> Vec<(&'static str, Steps, u32)> {
    let base = Point2::new(2.0, 0.0);
    let end_at = |x: f64, y: f64| {
        ProgramStep::ArcTo(ProgramArcData::End {
            target: ProgramTarget::Point(len2([x, y])),
        })
    };
    let arc = tilted(base, 0.0);
    // Its sagitta is forty tolerances, so its radius is far more than
    // its length, and the tilt is a good part of its turn.
    let flat = {
        let radius = SHORT * SHORT / (320.0 * Tol::witness().eps());
        Arc {
            from: base,
            radius,
            start: slack() / SHORT,
            sweep: SHORT / radius,
        }
    };
    let mut rows = vec![
        (
            "a line to a point off the ray",
            between(vec![
                ProgramStep::Tangent,
                ProgramStep::LineTo(ProgramTarget::Point(len2([2.0 + SHORT, slack()]))),
            ]),
            1,
        ),
        (
            "a tangent arc whose target reads on the ray",
            between(vec![ProgramStep::Tangent, end_at(2.0 + SHORT, slack())]),
            1,
        ),
        (
            "a straight bulge",
            between(vec![
                ProgramStep::Tangent,
                ProgramStep::ArcTo(ProgramArcData::Bulge {
                    target: ProgramTarget::Point(len2([2.0 + SHORT, slack()])),
                    b: scl(0.0),
                }),
            ]),
            1,
        ),
        (
            "a bulge",
            between(vec![ProgramStep::Tangent, arc.bulge()]),
            1,
        ),
        ("a via", between(vec![ProgramStep::Tangent, arc.via()]), 1),
        (
            "a centre",
            between(vec![ProgramStep::Tangent, arc.center()]),
            1,
        ),
        (
            "a flat arc",
            between(vec![ProgramStep::Tangent, flat.bulge()]),
            1,
        ),
        (
            "a corner after a tilted arc",
            between(vec![
                ProgramStep::Tangent,
                arc.bulge(),
                ProgramStep::Turn(ang(0.5)),
                ProgramStep::Line(len(1.0)),
            ]),
            1,
        ),
        (
            "a tilted arc leaving a corner",
            between(vec![ProgramStep::Turn(ang(0.5)), tilted(base, 0.5).bulge()]),
            1,
        ),
        (
            "a tilted arc leaving the entry",
            vec![
                ProgramStep::At(len2([0.0, 0.0])),
                ProgramStep::Angle(ang(0.0)),
                tilted(Point2::origin(), 0.0).bulge(),
                ProgramStep::Tangent,
                ProgramStep::Line(len(LONG)),
            ],
            1,
        ),
        (
            "an arc onto a direction that its chord runs along",
            vec![
                ProgramStep::At(len2([0.0, 0.0])),
                ProgramStep::ArcOnto(ProgramTarget::Point(len2([SHORT, slack()]))),
                ProgramStep::Angle(ang(0.0)),
                ProgramStep::Tangent,
                ProgramStep::Line(len(LONG)),
            ],
            1,
        ),
    ];
    // Three short legs in a row, each off the one before it the same way.
    let mut straight = Vec::new();
    for k in 1..=3u32 {
        let k = f64::from(k);
        // Each is off the bearing the one before it hands on.
        straight.extend([ProgramStep::Tangent, end_at(2.0 + k * SHORT, k * slack())]);
    }
    rows.push(("three tangent arcs on the ray", between(straight), 3));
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
    rows.push(("three tilted arcs", between(arcs), 3));
    // A fillet whose two sides are each as long as the setback asks, to
    // within the tolerance: its arc runs from the one's end to the
    // other's, and the run after it leaves along the arrival's tangent.
    let (turn, onto) = (1.0, 0.5);
    let fillet = Arc {
        from: base,
        radius: SHORT,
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
                radius: len(SHORT),
                spec: ProgramArcData::Center {
                    c: len2([c.x, c.y]),
                    winding: ArcSweep::Ccw,
                    target: to(past.end()),
                },
            },
        ]),
        2,
    ));
    // Nothing here is checked: the control for the rows' own rounding.
    rows.push((
        "an arc built off the bound direction",
        between(vec![
            ProgramStep::Tangent,
            ProgramStep::ArcTo(ProgramArcData::Sweep {
                r: len(SHORT),
                side: ArcSide::Left,
                angle: ang(FRAC_PI_2),
            }),
        ]),
        0,
    ));
    rows
}

#[test]
fn the_end_cap_stands_on_the_paths_end() {
    let eps = Tol::witness().eps();
    let missed: Vec<String> = rows()
        .into_iter()
        .filter_map(|(label, steps, checked)| {
            let off = off(label, steps);
            let within = 2.0 * f64::from(checked) * eps + 1e-13;
            (off > within).then(|| format!("{label}: off by {off:e}, more than {within:e}"))
        })
        .collect();
    assert!(missed.is_empty(), "{}", missed.join("\n"));
}
