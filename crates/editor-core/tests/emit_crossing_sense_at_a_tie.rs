//! **A long edge that crosses a seam of two blocks is named by the same
//! senses whether their sides are flush or lie within the band** (N2), and a
//! part that is thin and no tie builds. The two sides are one sheet as far as
//! the blocks run, and a share of ε apart there is past the band at the far
//! end of an edge many times as long.
#![allow(clippy::unwrap_used, clippy::panic)]

use crate::blocks::{failure, run};
use crate::fixture::{self, against, band, desc, insert, len, len2, plane_on, scl, table};
use editor_core::{
    AuthoredNode, Bodies, BodyRead, Formula, LoopProgram, Node, Operand, ProfileDoc,
    ProfileProgram, ProgramArcData, ProgramStep, ProgramTarget, RecipeNodeId, RoleSeg, Sense,
};
use geom_core::Tol;

fn prism(doc: ProfileDoc, corners: Vec<(f64, f64)>, height: f64) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = insert(doc, Node::Profile(desc(vec![corners])));
    insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(height),
            slide: editor_core::straight(),
        },
    )
}

#[derive(Clone, Copy, Debug)]
enum Verb {
    Subtract,
    Intersect,
    Union,
}

/// Two blocks `height` tall side by side, assembled, `swapped` with the
/// second first; whole, or `split` across, by the side that keeps both; and
/// a prism one of whose edges crosses the seam at its middle at `bearing`
/// degrees, [`LONG`] either way, that `verb` takes with them.
#[derive(Clone, Copy, Debug)]
struct Pose {
    height: f64,
    bearing: f64,
    split: bool,
    swapped: bool,
    verb: Verb,
}

const LONG: f64 = 30.0;
/// How wide the blocks' touching sides are.
const WIDE: f64 = 0.5;

/// The senses at each vertex of the result named by a crossing, sorted, the
/// second block's side leaning `lean` into the first at its far end.
fn senses(pose: Pose, lean: f64) -> Vec<Vec<Sense>> {
    let (near, far) = (1.0, 1.0 + WIDE);
    let doc = ProfileDoc::empty_derived("crossing-sense-tie", Tol::witness());
    let first = vec![(1.5, far), (1.0, far), (1.0, near), (1.5, near)];
    let second = vec![(1.5 - lean, far), (1.5, near), (2.0, near), (2.0, far)];
    let (doc, a) = prism(doc, first, pose.height);
    let read = fixture::body_read(&doc, a.into());
    let (doc, a) = insert(doc, fixture::stood(BodyRead::plain(read)));
    let (doc, b) = prism(doc, second, pose.height);
    let (doc, b) = fixture::slid(doc, a, b, [0.0; 3]);
    let mut members = vec![a.into(), b.into()];
    if pose.swapped {
        members.reverse();
    }
    let (doc, both) = insert(
        doc,
        Node::Assemble {
            members: Bodies::spelled(members),
        },
    );
    let (doc, side) = if pose.split {
        let plane = plane_on(&doc, both, [0.0, 1.4, 0.0], [0.0, 1.0, 0.0]);
        let (doc, split) = insert(
            doc,
            Node::Split {
                target: both.into(),
                tool: plane,
            },
        );
        (
            doc,
            BodyRead::plain(Operand::Output {
                node: split,
                port: 1,
            }),
        )
    } else {
        (doc, BodyRead::plain(Operand::from(both)))
    };
    let (s, c) = pose.bearing.to_radians().sin_cos();
    let (c, s) = (c * LONG, s * LONG);
    let tool = vec![(1.5 - c, 1.0 - s), (1.5 + c, 1.0 + s), (1.5 - s, 1.0 + c)];
    let (doc, tool) = prism(doc, tool, pose.height);
    let (doc, tool) = fixture::slid(doc, a, tool, [0.0, 0.0, 0.5 * pose.height]);
    let (doc, out) = insert(doc, pose.verb.of(side, tool.into()));
    let ev = run(&doc);
    assert!(
        failure(&ev, out).is_none(),
        "{pose:?}: {:?}",
        failure(&ev, out)
    );
    crossing_senses(&ev, out)
}

/// The senses at each vertex of `out` named by a crossing, sorted.
fn crossing_senses(ev: &editor_core::Evaluation<f64>, out: RecipeNodeId) -> Vec<Vec<Sense>> {
    let mut senses: Vec<Vec<Sense>> = table(ev, out)
        .iter()
        .filter_map(|(name, _)| match name.path.as_slice() {
            [RoleSeg::EdgeCrossing(run)] => Some(run.iter().map(|l| l.sense.clone()).collect()),
            [RoleSeg::Crossing { sense, .. }] => Some(vec![sense.clone()]),
            _ => None,
        })
        .collect();
    senses.sort();
    senses
}

impl Verb {
    fn of(self, target: BodyRead<Formula>, tool: BodyRead<Formula>) -> AuthoredNode {
        match self {
            Self::Subtract => Node::Subtract {
                from: target,
                tool: Bodies::spelled(vec![tool]),
            },
            Self::Intersect => Node::Intersect {
                members: Bodies::spelled(vec![target, tool]),
            },
            Self::Union => Node::Union {
                members: Bodies::spelled(vec![target, tool]),
            },
        }
    }
}

/// Red where a reading at the long edge's distance finds a wedge of material
/// between the two sides: the edge's sense at the seam is then `Inside`. The
/// tall blocks are red where the side is read over the reach of the edges it
/// lies between, which run up the seam and not across it. In the swapped
/// order alone no such reading was seen to go wrong.
#[test]
fn a_long_edge_over_a_seam_within_the_band_is_named_as_over_a_flush_one() {
    let zero = Tol::witness().eps();
    let pose = Pose {
        height: 0.5,
        bearing: 255.0,
        split: true,
        swapped: false,
        verb: Verb::Intersect,
    };
    for (pose, leans) in [
        (pose, &[0.9, -0.9][..]),
        (
            Pose {
                height: 20.0,
                ..pose
            },
            &[0.9],
        ),
        (
            Pose {
                bearing: 340.0,
                verb: Verb::Subtract,
                ..pose
            },
            &[0.9],
        ),
        (
            Pose {
                split: false,
                verb: Verb::Union,
                ..pose
            },
            &[0.3],
        ),
        (
            Pose {
                swapped: true,
                ..pose
            },
            &[0.9],
        ),
    ] {
        let flush = senses(pose, 0.0);
        assert!(
            flush.iter().flatten().any(|s| *s == Sense::Leaves),
            "{pose:?}: {flush:?}"
        );
        for lean in leans {
            assert!(
                (lean * LONG / WIDE).abs() > 10.0,
                "the premise: past the band at the edge's end"
            );
            assert_eq!(senses(pose, lean * zero), flush, "{pose:?}, {lean} ε");
        }
    }
}

/// A half-round bar's outline, `(x, y, bulge)`, its flat on `y = 0`, whole or
/// with its far end cut square.
const HALF_ROUND: &[(f64, f64, f64)] = &[(0.4972, 0.0, 1.0), (-0.1778, 0.0, 0.0)];
const ENDED: &[(f64, f64, f64)] = &[(-0.15, 0.0, 0.0), (0.5, 0.0, 0.6), (-0.15, 0.3, 0.0)];

fn extruded(
    doc: ProfileDoc,
    outline: &[(f64, f64, f64)],
    height: f64,
) -> (ProfileDoc, RecipeNodeId) {
    let at = |k: usize| len2([outline[k].0, outline[k].1]);
    let last = outline.len() - 1;
    let sides = outline.iter().enumerate().map(|(k, &(.., bulge))| {
        let target = if k == last {
            ProgramTarget::Start
        } else {
            ProgramTarget::Point(at(k + 1))
        };
        if bulge == 0.0 {
            ProgramStep::LineTo(target)
        } else {
            let b = scl(bulge);
            ProgramStep::ArcTo(ProgramArcData::Bulge { target, b })
        }
    });
    let chain = core::iter::once(ProgramStep::Start(at(0))).chain(sides);
    let profile = ProfileProgram {
        loops: vec![LoopProgram::Chain(chain.collect()).into()],
        ids: Vec::new(),
        on: None,
    };
    let (doc, profile) = insert(doc, Node::Profile(profile));
    let side = Node::Extrude {
        profile: profile.into(),
        distance: len(height),
        slide: editor_core::straight(),
    };
    insert(doc, side)
}

/// The senses where a long edge, `turns` its bearing, its tilt and its
/// prism's spin about it, crosses the seam of two bars end to end, the upper
/// leaning by `lean` about the axis at `about`. The bars are taken whole, the
/// upper first, or, `split`, by the side of a plane across them that keeps
/// both.
fn over_two_bars(
    outline: &[(f64, f64, f64)],
    (about, lean): (f64, f64),
    turns: [f64; 3],
    split: bool,
    verb: Verb,
) -> Vec<Vec<Sense>> {
    let turned = |axis, by, to| editor_core::rotate_then_translate(axis, by, to, band()).unwrap();
    let doc = ProfileDoc::empty_derived("crossing-sense-bars", Tol::witness());
    let (doc, lower) = extruded(doc, outline, 0.5);
    let read = fixture::body_read(&doc, lower.into());
    let (doc, lower) = insert(doc, fixture::stood(BodyRead::plain(read)));
    let (doc, upper) = extruded(doc, outline, 0.5);
    let axis = [about.cos(), about.sin(), 0.0];
    let (doc, upper) = against(doc, lower, upper, &turned(axis, lean, [0.0, 0.0, 0.5]));
    let bars = Node::Assemble {
        members: Bodies::spelled(vec![upper.into(), lower.into()]),
    };
    let (doc, bars) = insert(doc, bars);
    let (doc, bars) = if split {
        let tool = plane_on(&doc, bars, [-0.1, 0.0, 0.0], [1.0, 0.0, 0.0]);
        let target = bars.into();
        let (doc, node) = insert(doc, Node::Split { target, tool });
        let kept = Operand::Output { node, port: 0 };
        (doc, BodyRead::plain(kept))
    } else {
        (doc, bars.into())
    };
    let tool = [(-LONG, 0.0, 0.0), (LONG, 0.0, 0.0), (0.0, LONG, 0.0)];
    let (doc, tool) = extruded(doc, &tool, 20.0);
    let [bearing, tilt, spin] = turns;
    let at = [
        turned([0.0, 1.0, 0.0], -tilt, [0.0; 3]),
        turned([0.0, 0.0, 1.0], bearing, [0.0, 0.0, 0.5]),
    ]
    .into_iter()
    .fold(turned([1.0, 0.0, 0.0], spin, [0.0; 3]), |at, by| {
        by.compose(at).unwrap()
    });
    let (doc, tool) = against(doc, lower, tool, &at);
    let (doc, out) = insert(doc, verb.of(bars, tool.into()));
    let ev = run(&doc);
    let failed = failure(&ev, out);
    assert!(failed.is_none(), "{verb:?}, split {split}: {failed:?}");
    crossing_senses(&ev, out)
}

/// **A long edge over the seam of two round bars end to end is named as over
/// flush ones**, joined to the two whole and cut from a split half of them. A
/// cut or a meet of the whole assembly takes each bar by itself, so the two
/// meet in no one reading there. Red where the bars' rim, which runs round to
/// either side of the crossing, leaves their flats' run unknown: the edge's
/// sense is then `Inside`.
#[test]
fn a_long_edge_over_two_round_bars_end_to_end_is_named_as_over_flush_ones() {
    let lean = 0.3 * Tol::witness().eps() / 0.6;
    for (outline, about, turns, split, verb) in [
        (
            HALF_ROUND,
            3.716467,
            [4.450677, -0.027625, 0.678],
            false,
            Verb::Union,
        ),
        (
            ENDED,
            3.468669,
            [6.009541, 0.287378, 2.180352],
            true,
            Verb::Subtract,
        ),
    ] {
        let flush = over_two_bars(outline, (about, 0.0), turns, split, verb);
        assert!(
            flush.iter().any(|run| run.len() > 1),
            "the seam is crossed: {flush:?}"
        );
        let leant = over_two_bars(outline, (about, lean), turns, split, verb);
        assert_eq!(leant, flush, "{verb:?}, split {split}");
    }
}

/// **A shim eleven hundred ε thick at its back, its thin edge a hundredth of its
/// length either way of the tool, is cut, met, united and taken away.** Its
/// two faces lie past the band of each other over most of their length, and
/// within it as far out as the thin edge runs. Red where a face is read no
/// farther than that.
#[test]
fn a_shim_with_a_short_thin_edge_builds() {
    let thick = 1100.0 * Tol::witness().eps();
    let wide = 0.02;
    let doc = ProfileDoc::empty_derived("crossing-sense-shim", Tol::witness());
    let back = 2.0;
    let corners = vec![
        (1.0, 1.0),
        (back, 1.0 - 0.5 * thick),
        (back, 1.0 + 0.5 * thick),
    ];
    let (doc, shim) = prism(doc, corners, wide);
    let read = fixture::body_read(&doc, shim.into());
    let (doc, shim) = insert(doc, fixture::stood(BodyRead::plain(read)));
    let (s, c) = 240.0_f64.to_radians().sin_cos();
    let tool = vec![(1.0 - c, 1.0 - s), (1.0 + c, 1.0 + s), (1.0 - s, 1.0 + c)];
    let (doc, tool) = prism(doc, tool, 1.0);
    let (doc, tool) = fixture::slid(doc, shim, tool, [0.0, 0.0, 0.5 * wide]);
    for (verb, target, by) in [
        (Verb::Subtract, shim, tool),
        (Verb::Intersect, shim, tool),
        (Verb::Union, shim, tool),
        (Verb::Subtract, tool, shim),
    ] {
        let (doc, out) = insert(doc.clone(), verb.of(target.into(), by.into()));
        let ev = run(&doc);
        assert!(
            failure(&ev, out).is_none(),
            "{verb:?}: {:?}",
            failure(&ev, out)
        );
    }
}

fn probe_doc(pose: Pose, lean: f64) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let (near, far) = (1.0, 1.0 + WIDE);
    let doc = ProfileDoc::empty_derived("crossing-sense-tie", Tol::witness());
    let first = vec![(1.5, far), (1.0, far), (1.0, near), (1.5, near)];
    let second = vec![(1.5 - lean, far), (1.5, near), (2.0, near), (2.0, far)];
    let (doc, a) = prism(doc, first, pose.height);
    let read = fixture::body_read(&doc, a.into());
    let (doc, a) = insert(doc, fixture::stood(BodyRead::plain(read)));
    let (doc, b) = prism(doc, second, pose.height);
    let (doc, b) = fixture::slid(doc, a, b, [0.0; 3]);
    let mut members = vec![a.into(), b.into()];
    if pose.swapped {
        members.reverse();
    }
    let (doc, both) = insert(
        doc,
        Node::Assemble {
            members: Bodies::spelled(members),
        },
    );
    let (doc, side) = if pose.split {
        let plane = plane_on(&doc, both, [0.0, 1.4, 0.0], [0.0, 1.0, 0.0]);
        let (doc, split) = insert(
            doc,
            Node::Split {
                target: both.into(),
                tool: plane,
            },
        );
        (
            doc,
            BodyRead::plain(Operand::Output {
                node: split,
                port: 1,
            }),
        )
    } else {
        (doc, BodyRead::plain(Operand::from(both)))
    };
    let (s, c) = pose.bearing.to_radians().sin_cos();
    let (c, s) = (c * LONG, s * LONG);
    let tool = vec![(1.5 - c, 1.0 - s), (1.5 + c, 1.0 + s), (1.5 - s, 1.0 + c)];
    let (doc, tool) = prism(doc, tool, pose.height);
    let (doc, tool) = fixture::slid(doc, a, tool, [0.0, 0.0, 0.5 * pose.height]);
    let (doc, out) = insert(doc, pose.verb.of(side, tool.into()));
    (doc, both, out)
}

#[test]
#[allow(clippy::print_stdout)]
fn zz_probe_table() {
    let zero = Tol::witness().eps();
    for lean in [0.0, 0.9, -0.9] {
        for height in [0.5, 2.0, 4.0, 6.0, 8.0, 20.0] {
            for split in [false, true] {
                for bearing in [255.0, 285.0] {
                    let mut line = String::new();
                    for verb in [Verb::Subtract, Verb::Intersect, Verb::Union] {
                        let pose = Pose {
                            height,
                            bearing,
                            split,
                            swapped: false,
                            verb,
                        };
                        let (doc, both, out) = probe_doc(pose, lean * zero);
                        let ev = run(&doc);
                        if line.is_empty() {
                            line = match ev.value(both) {
                                Some(v) => format!(
                                    "rec ff={} ee={} vf={} ef={} |",
                                    v.contacts().face_face().count(),
                                    v.contacts().edge_edge().count(),
                                    v.contacts().vertex_face().count(),
                                    v.contacts().edge_face().count()
                                ),
                                None => format!("asm {:?} |", failure(&ev, both))
                                    .chars()
                                    .take(200)
                                    .collect(),
                            };
                        }
                        let f = match failure(&ev, out) {
                            None => zz_desc(&ev, out),
                            Some(e) => {
                                let s = format!("{e:?}");
                                let pick: Vec<&str> = [
                                    "ResultInvalid",
                                    "CoincidentWedgesOverlap",
                                    "LineWedges",
                                    "Overlap",
                                    "Coincidence(",
                                    "Sectors",
                                    "CornerBound",
                                    "ResultNotAtRest",
                                ]
                                .into_iter()
                                .filter(|k| s.contains(k))
                                .collect();
                                format!("{pick:?} {}", s.chars().take(90).collect::<String>())
                            }
                        };
                        line += &format!(" {verb:?}: {f} ;");
                    }
                    println!("PROBE lean={lean} h={height} split={split} b={bearing} | {line}");
                }
            }
        }
    }
}

fn zz_desc(ev: &editor_core::Evaluation<f64>, node: RecipeNodeId) -> String {
    if std::env::var_os("ZZESC").is_some() {
        return "ok".into();
    }
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        format!(
            "OK v={:.7} f={}",
            zz_vol(ev, node),
            crate::corpus::finished_of(ev, node).faces().count()
        )
    }))
    .unwrap_or_else(|_| "OK(nobody)".into())
}
#[test]
#[allow(clippy::print_stdout)]
fn zz_probe_esc() {
    for h in [2.0, 6.0] {
        for (split, verb) in [(false, Verb::Union), (true, Verb::Subtract)] {
            let pose = Pose {
                height: h,
                bearing: 255.0,
                split,
                swapped: false,
                verb,
            };
            let (doc, both, out) = probe_doc(pose, 0.9 * Tol::witness().eps());
            println!("ESC h={h} split={split}");
            let ev = run(&doc);
            if let Some(v) = ev.value(both) {
                for e in v.escalations.iter() {
                    println!("ESC   asm {e:?}");
                }
            }
            println!("ESC   out {:?}", failure(&ev, out));
        }
    }
}
fn zz_vol(ev: &editor_core::Evaluation<f64>, node: RecipeNodeId) -> f64 {
    let body = crate::corpus::finished_of(ev, node);
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        topo::test_support::pinned_volume("r", &body, Tol::witness()).volume
    }))
    .unwrap_or(f64::NAN)
}
fn zz_say(name: &str, ev: &editor_core::Evaluation<f64>, out: RecipeNodeId) {
    let s = match failure(ev, out) {
        None => zz_desc(ev, out),
        Some(e) => format!("{e:?}").chars().take(230).collect(),
    };
    println!("RIDGE {name} | {s}");
}
#[test]
#[allow(clippy::print_stdout)]
fn zz_probe_ridge() {
    let e = Tol::witness().eps();
    for d in [0.05, 0.2, 0.4, 0.6, 1.0, 2.0, 3.0, 5.0, 9.0, 20.0] {
        for (w, l) in [(1.0, 100.0), (1.0, 1.0), (0.01, 100.0), (100.0, 1.0)] {
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let doc = ProfileDoc::empty_derived("ridge", Tol::witness());
                let c = vec![
                    (0.0, 0.0),
                    (2.0 * w, 0.0),
                    (2.0 * w, 1.0),
                    (w, 1.0 + d * e),
                    (0.0, 1.0),
                ];
                let (doc, a) = prism(doc, c, l);
                let ev = run(&doc);
                zz_say(&format!("extrude d={d} w={w} l={l}"), &ev, a);
            }));
            // a roof: a block cut twice by planes that meet along its top's middle
            for (what, dir) in [("roof", [0.0, 1.0]), ("taper", [0.01, 1.0])] {
                let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    let doc = ProfileDoc::empty_derived("roof", Tol::witness());
                    let (doc, a) = prism(
                        doc,
                        vec![(0.0, 0.0), (2.0 * w, 0.0), (2.0 * w, l), (0.0, l)],
                        1.0,
                    );
                    let mut body = Operand::from(a);
                    let mut doc = doc;
                    let mut last = a;
                    let t = d * e / w;
                    let n = f64::hypot(dir[1], dir[0]);
                    let (dx, dy) = (dir[1] / n, -dir[0] / n);
                    for s in [1.0, -1.0] {
                        let plane = plane_on(
                            &doc,
                            body.clone(),
                            [w, 0.5 * l, 1.0],
                            [s * t * dx, s * t * dy, 1.0],
                        );
                        let (d2, split) = insert(
                            doc,
                            Node::Split {
                                target: BodyRead::plain(body),
                                tool: plane,
                            },
                        );
                        doc = d2;
                        body = Operand::Output {
                            node: split,
                            port: 1,
                        };
                        last = split;
                    }
                    let ev = run(&doc);
                    let s = match failure(&ev, last) {
                        None => format!("OK {:?}", crate::blocks::zz_ports(&ev, last)),
                        Some(x) => format!("{x:?}").chars().take(230).collect::<String>(),
                    };
                    println!("RIDGE {what} d={d} w={w} l={l} | {s}");
                }));
                if r.is_err() {
                    println!("RIDGE {what} d={d} w={w} l={l} | FIXTURE");
                }
            }
        }
        // two long blocks side by side, the second's top falling away by d eps
        for l in [1.0, 100.0] {
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let doc = ProfileDoc::empty_derived("beside", Tol::witness());
                let (doc, a) = prism(doc, vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)], l);
                let (doc, b) = prism(
                    doc,
                    vec![(1.0, 0.0), (2.0, 0.0), (2.0, 1.0 - d * e), (1.0, 1.0)],
                    l,
                );
                let read = fixture::body_read(&doc, a.into());
                let (doc, a) = insert(doc, fixture::stood(BodyRead::plain(read)));
                let (doc, b) = fixture::slid(doc, a, b, [0.0; 3]);
                let (doc, u) = insert(
                    doc,
                    Verb::Union.of(BodyRead::plain(Operand::from(a)), b.into()),
                );
                let ev = run(&doc);
                zz_say(&format!("beside d={d} l={l}"), &ev, u);
                let (doc, t) = prism(
                    doc,
                    vec![(0.7, -1.0), (1.3, -1.0), (1.3, 0.5), (0.7, 0.5)],
                    l,
                );
                let (doc, t) = fixture::slid(doc, a, t, [0.0; 3]);
                let (doc, c) = insert(
                    doc,
                    Verb::Subtract.of(BodyRead::plain(Operand::from(u)), t.into()),
                );
                let ev = run(&doc);
                zz_say(&format!("beside-then-cut d={d} l={l}"), &ev, c);
            }));
        }
    }
}
