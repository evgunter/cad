//! **A stated range is a range that builds, and a stated point builds
//! as told** (PR 9168, delta review 3). The door states "under X" only
//! on a body with no ring; these rows hunt ring-free bodies where a size
//! under a stated X is refused, down to a quarter of it, and hold every
//! "X builds" to building at the number as told.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use editor_core::{
    AuthoredNode, CancelToken, DocEdit, DocumentId, EvalOptions, Evaluation, FailureLever, Formula,
    LoopProgram, Node, NodeError, NodeResult, ProfileDoc, ProfileProgram, ProgramStep,
    ProgramTarget, RecipeNodeId, Speaker, StableName, apply, evaluate,
};
use geom_core::{Notation, Tol};
use sweep::blend::SizeShown;

fn eval(doc: &ProfileDoc) -> Evaluation<f64> {
    evaluate::<f64>(
        doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    )
}

fn mint(doc: &ProfileDoc, node: AuthoredNode) -> (ProfileDoc, RecipeNodeId) {
    let applied = apply(
        doc,
        &DocEdit::InsertNode {
            node: Box::new(node),
            fresh: Vec::new(),
        },
        Tol::witness(),
    )
    .unwrap_or_else(|e| panic!("edit refused: {e}"));
    let id = applied.record.minted.expect("an insert mints an id");
    (applied.doc, id)
}

fn mm(x: f64) -> Formula {
    Formula::length_in(x, quantity::MM).unwrap()
}

fn chain(points: &[[f64; 2]]) -> LoopProgram<Formula> {
    let mut steps = vec![ProgramStep::At([mm(points[0][0]), mm(points[0][1])])];
    for p in &points[1..] {
        steps.push(ProgramStep::LineTo(ProgramTarget::Point([
            mm(p[0]),
            mm(p[1]),
        ])));
    }
    steps.push(ProgramStep::LineTo(ProgramTarget::Start));
    LoopProgram::Chain(steps)
}

fn rect(w: f64, h: f64) -> LoopProgram<Formula> {
    LoopProgram::Rectangle {
        centre: [mm(w / 2.0), mm(h / 2.0)],
        width: mm(w),
        height: mm(h),
    }
}

fn circle(x: f64, y: f64, r: f64) -> LoopProgram<Formula> {
    LoopProgram::Circle {
        centre: [mm(x), mm(y)],
        radius: mm(r),
    }
}

/// A body to blend: the document, the node whose body is blended, and
/// that body's edges.
struct Solid {
    doc: ProfileDoc,
    target: RecipeNodeId,
    edges: Vec<StableName>,
}

fn solid(tag: &str, loops: Vec<LoopProgram<Formula>>, height: f64) -> Solid {
    let (doc, profile) = mint(
        &ProfileDoc::empty(DocumentId::derive(tag), Tol::witness()),
        Node::Profile(ProfileProgram {
            loops,
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, target) = mint(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            distance: mm(height),
        },
    );
    let edges = editor_core::all_edges(&eval(&doc), target);
    assert!(!edges.is_empty(), "{tag}: the body has edges");
    Solid { doc, target, edges }
}

/// `s` with a blend of `size` mm already on its `edge`th edge: a
/// ring-free body with a neighbouring blend on it. `None` where that
/// blend does not build.
fn blended_first(s: &Solid, edge: usize, size: f64, chamfer: bool) -> Option<Solid> {
    let pick = vec![s.edges[edge % s.edges.len()].clone()];
    let node = if chamfer {
        Node::chamfer(s.target, mm(size), pick)
    } else {
        Node::fillet(s.target, mm(size), pick)
    };
    let (doc, target) = mint(&s.doc, node);
    let ev = eval(&doc);
    match ev.nodes.get(&target) {
        Some(NodeResult::Ok(_)) => {}
        _ => return None,
    }
    let edges = editor_core::all_edges(&ev, target);
    Some(Solid { doc, target, edges })
}

/// The blend of `size` mm over `edges`: `None` where it builds, its
/// failure where it does not.
fn refused(
    s: &Solid,
    edges: &[StableName],
    size: f64,
    chamfer: bool,
) -> Option<(ProfileDoc, NodeError)> {
    let node = if chamfer {
        Node::chamfer(s.target, mm(size), edges.to_vec())
    } else {
        Node::fillet(s.target, mm(size), edges.to_vec())
    };
    let (doc, node) = mint(&s.doc, node);
    match eval(&doc).nodes.get(&node) {
        Some(NodeResult::Failed(error)) => Some((doc.clone(), error.clone())),
        Some(NodeResult::Ok(_)) => None,
        other => panic!("neither built nor failed: {other:?}"),
    }
}

/// What a failure states of a size that passes, in mm as told: whether
/// it is a range, and the number.
fn shown(doc: &ProfileDoc, e: &NodeError) -> Option<(bool, f64)> {
    let failure = e.failure(doc, Speaker::of(doc));
    let n = failure.notation(Notation::DEFAULT);
    failure.levers.iter().find_map(|l| {
        let FailureLever::Slot {
            shown: Some(shown), ..
        } = l
        else {
            return None;
        };
        let (range, told) = match shown {
            SizeShown::Under(t) => (true, t),
            SizeShown::Builds(t) => (false, t),
        };
        let said = geom_core::Tell::told_in(told, n).to_string();
        let number = said
            .trim_end_matches(" mm")
            .parse()
            .unwrap_or_else(|_| panic!("the size reads in mm: {said}"));
        Some((range, number))
    })
}

fn line_of(doc: &ProfileDoc, e: &NodeError) -> String {
    e.failure(doc, Speaker::of(doc))
        .line(Notation::DEFAULT)
        .to_string()
}

/// The fractions of a told bound tried under it, down to a quarter.
const UNDER: [f64; 14] = [
    1.0, 0.999, 0.99, 0.97, 0.95, 0.9, 0.85, 0.8, 0.7, 0.6, 0.5, 0.4, 0.3, 0.25,
];

/// The sizes requested, mm.
const SIZES: [f64; 9] = [0.7, 1.6, 3.1, 6.0, 11.0, 24.0, 45.0, 90.0, 180.0];

#[derive(Default)]
struct Tally {
    ranges: usize,
    points: usize,
    none: usize,
    broken: Vec<String>,
}

impl Tally {
    fn hold(&self, what: &str) {
        println!(
            "{what}: ranges={} points={} no-number={} broken={}",
            self.ranges,
            self.points,
            self.none,
            self.broken.len()
        );
        assert!(
            self.ranges + self.points > 0,
            "{what}: the premise, some refusal states a size"
        );
        assert!(
            self.broken.is_empty(),
            "{what}: {} stated sizes do not hold ({} ranges, {} points stated):\n{}",
            self.broken.len(),
            self.ranges,
            self.points,
            self.broken.join("\n")
        );
    }
}

/// Every request at every size, as a fillet and as a chamfer. A range
/// is held at every fraction of [`UNDER`]; a point at itself. On a body
/// with a ring (`ringed`) a range is itself a break.
fn sweep(label: &str, s: &Solid, requests: &[Vec<StableName>], ringed: bool, t: &mut Tally) {
    for (i, request) in requests.iter().enumerate() {
        for size in SIZES {
            for chamfer in [false, true] {
                let what = if chamfer { "chamfer" } else { "fillet" };
                let Some((d, e)) = refused(s, request, size, chamfer) else {
                    continue;
                };
                match shown(&d, &e) {
                    None => t.none += 1,
                    Some((false, point)) => {
                        t.points += 1;
                        if let Some((d2, e2)) = refused(s, request, point, chamfer) {
                            t.broken.push(format!(
                                "{label}#{i} {what} {size} mm: said {point} mm builds; refused: {}",
                                line_of(&d2, &e2)
                            ));
                        }
                    }
                    Some((true, bound)) => {
                        t.ranges += 1;
                        if ringed {
                            t.broken.push(format!(
                                "{label}#{i} {what} {size} mm: a range (under {bound} mm) on a \
                                 body with a ring"
                            ));
                        }
                        if bound >= size {
                            t.broken.push(format!(
                                "{label}#{i} {what} {size} mm: the bound {bound} mm is not under \
                                 the size refused"
                            ));
                        }
                        for k in UNDER {
                            if let Some((d2, e2)) = refused(s, request, bound * k, chamfer) {
                                t.broken.push(format!(
                                    "{label}#{i} {what} {size} mm: said under {bound} mm; {k} x \
                                     it ({} mm) is refused: {}",
                                    bound * k,
                                    line_of(&d2, &e2)
                                ));
                            }
                        }
                    }
                }
            }
        }
    }
}

fn singles(s: &Solid) -> Vec<Vec<StableName>> {
    s.edges.iter().map(|e| vec![e.clone()]).collect()
}

/// Pairs of edges, each edge with the `reach` after it in name order,
/// and the whole edge set.
fn sets(s: &Solid, reach: usize) -> Vec<Vec<StableName>> {
    let mut out = Vec::new();
    for i in 0..s.edges.len() {
        for j in (i + 1)..(i + 1 + reach).min(s.edges.len()) {
            out.push(vec![s.edges[i].clone(), s.edges[j].clone()]);
        }
    }
    out.push(s.edges.clone());
    out
}

/// Ring-free profiles with a feature a large blend could pass over and a
/// middling one cross: a bite beside a corner, a stepped corner, a notch
/// mid-wall, a slot from a side, an acute triangle, a short-topped
/// trapezoid, a sawtooth wall and a thin fin.
fn featured() -> Vec<(&'static str, Vec<[f64; 2]>)> {
    vec![
        (
            "bite",
            vec![
                [0.0, 0.0],
                [5.0, 0.0],
                [5.0, 1.0],
                [6.0, 1.0],
                [6.0, 0.0],
                [80.0, 0.0],
                [80.0, 50.0],
                [0.0, 50.0],
            ],
        ),
        (
            "step",
            vec![
                [2.0, 0.0],
                [80.0, 0.0],
                [80.0, 50.0],
                [0.0, 50.0],
                [0.0, 2.0],
                [2.0, 2.0],
            ],
        ),
        (
            "notch",
            vec![
                [0.0, 0.0],
                [40.0, 0.0],
                [40.0, 1.0],
                [41.0, 1.0],
                [41.0, 0.0],
                [80.0, 0.0],
                [80.0, 50.0],
                [0.0, 50.0],
            ],
        ),
        (
            "slot",
            vec![
                [0.0, 0.0],
                [80.0, 0.0],
                [80.0, 50.0],
                [0.0, 50.0],
                [0.0, 15.0],
                [30.0, 15.0],
                [30.0, 10.0],
                [0.0, 10.0],
            ],
        ),
        ("acute", vec![[0.0, 0.0], [100.0, 0.0], [10.0, 20.0]]),
        (
            "trapezoid",
            vec![[0.0, 0.0], [80.0, 0.0], [43.0, 30.0], [37.0, 30.0]],
        ),
        (
            "saw",
            vec![
                [0.0, 0.0],
                [80.0, 0.0],
                [80.0, 40.0],
                [60.0, 40.0],
                [55.0, 37.0],
                [50.0, 40.0],
                [30.0, 40.0],
                [28.0, 30.0],
                [26.0, 40.0],
                [0.0, 40.0],
            ],
        ),
        (
            "fin",
            vec![[0.0, 0.0], [80.0, 0.0], [80.0, 2.0], [0.0, 2.0]],
        ),
    ]
}

/// Claim 1, single edges: on ring-free bodies with a feature, at three
/// heights, a stated range builds at every fraction down to a quarter.
#[test]
#[ignore = "a broad hunt, minutes in release: run with --ignored"]
fn a_range_builds_down_to_a_quarter_on_featured_ring_free_bodies() {
    let mut t = Tally::default();
    for (tag, points) in featured() {
        for height in [3.0, 10.0, 100.0] {
            let s = solid(&format!("r4-{tag}-{height}"), vec![chain(&points)], height);
            sweep(&format!("{tag}/{height}"), &s, &singles(&s), false, &mut t);
        }
    }
    t.hold("featured singles");
}

/// Claim 1, edge sets: pairs and the whole edge set on the same bodies.
#[test]
#[ignore = "a broad hunt, minutes in release: run with --ignored"]
fn a_range_builds_down_to_a_quarter_on_edge_sets_of_featured_bodies() {
    let mut t = Tally::default();
    for (tag, points) in featured() {
        let s = solid(&format!("r4-sets-{tag}"), vec![chain(&points)], 10.0);
        sweep(&format!("sets-{tag}"), &s, &sets(&s, 3), false, &mut t);
    }
    t.hold("featured sets");
}

/// Claim 1, the delta-2 bodies at the finer ladder: plate, parallelogram,
/// L and spike.
#[test]
fn a_range_builds_down_to_a_quarter_on_the_delta_2_bodies() {
    let mut t = Tally::default();
    let bodies: Vec<(&str, LoopProgram<Formula>, f64)> = vec![
        ("plate", rect(80.0, 50.0), 10.0),
        ("long", rect(120.0, 50.0), 200.0),
        (
            "para",
            chain(&[
                [0.0, 0.0],
                [80.0, 0.0],
                [105.0, 43.301_270_189],
                [25.0, 43.301_270_189],
            ]),
            10.0,
        ),
        (
            "L",
            chain(&[
                [0.0, 0.0],
                [80.0, 0.0],
                [80.0, 20.0],
                [30.0, 20.0],
                [30.0, 60.0],
                [0.0, 60.0],
            ]),
            40.0,
        ),
        (
            "spike",
            chain(&[
                [0.0, 0.0],
                [300.0, 0.0],
                [300.0, 100.0],
                [295.0, 100.0],
                [290.0, 5.0],
                [285.0, 100.0],
                [0.0, 100.0],
            ]),
            100.0,
        ),
    ];
    for (tag, profile, height) in bodies {
        let s = solid(&format!("r4-d2-{tag}"), vec![profile], height);
        sweep(tag, &s, &singles(&s), false, &mut t);
        sweep(&format!("{tag}-sets"), &s, &sets(&s, 2), false, &mut t);
    }
    t.hold("delta-2 bodies");
}

/// Claim 1, a neighbouring blend: a plate and an L with one edge already
/// filleted or chamfered (still ring-free), then every edge of the
/// result blended.
#[test]
#[ignore = "a broad hunt, minutes in release: run with --ignored"]
fn a_range_builds_down_to_a_quarter_beside_a_neighbouring_blend() {
    let mut t = Tally::default();
    let mut bodies = 0;
    let bases = [
        ("plate", solid("r4-nb-plate", vec![rect(80.0, 50.0)], 20.0)),
        (
            "L",
            solid(
                "r4-nb-L",
                vec![chain(&[
                    [0.0, 0.0],
                    [80.0, 0.0],
                    [80.0, 20.0],
                    [30.0, 20.0],
                    [30.0, 60.0],
                    [0.0, 60.0],
                ])],
                40.0,
            ),
        ),
    ];
    for (tag, base) in &bases {
        for edge in [0, 3, 5, 8, 11] {
            for (first, chamfer) in [(4.0, false), (4.0, true), (12.0, false)] {
                let Some(s) = blended_first(base, edge, first, chamfer) else {
                    continue;
                };
                bodies += 1;
                sweep(
                    &format!("{tag}+e{edge}/{first}/{chamfer}"),
                    &s,
                    &singles(&s),
                    false,
                    &mut t,
                );
            }
        }
    }
    println!("bodies with a first blend: {bodies}");
    assert!(bodies > 0, "the premise: a first blend builds");
    t.hold("beside a neighbouring blend");
}

/// Claims 1 and 2 on a cylinder and a split cylinder: ring-free bodies
/// with curved walls.
#[test]
fn a_stated_size_holds_on_cylinders() {
    let mut t = Tally::default();
    let s = solid("r4-cyl", vec![circle(0.0, 0.0, 20.0)], 30.0);
    sweep("cyl", &s, &singles(&s), false, &mut t);
    let s = solid(
        "r4-cyl4",
        vec![LoopProgram::CircleSplit {
            centre: [mm(0.0), mm(0.0)],
            radius: mm(20.0),
            n: 4,
            phase: Formula::angle_in(0.0, quantity::DEG).unwrap(),
        }],
        30.0,
    );
    sweep("cyl4", &s, &singles(&s), false, &mut t);
    println!(
        "cylinders: ranges={} points={} no-number={} broken={}",
        t.ranges,
        t.points,
        t.none,
        t.broken.len()
    );
    assert!(t.broken.is_empty(), "{}", t.broken.join("\n"));
}

/// Claim 2: on bodies with a ring, a stated size is a point, and the
/// point builds as told: holes of several sizes and places, two holes,
/// and a hole in an L.
#[test]
#[ignore = "a broad hunt, minutes in release: run with --ignored"]
fn a_point_builds_as_told_on_ringed_bodies() {
    let mut t = Tally::default();
    for (tag, holes) in [
        ("centre", vec![[40.0, 25.0, 5.0]]),
        ("near", vec![[40.0, 10.0, 5.0]]),
        ("big", vec![[40.0, 25.0, 15.0]]),
        ("corner", vec![[12.0, 12.0, 4.0]]),
        ("tiny-corner", vec![[3.0, 3.0, 1.0]]),
        ("edge-hug", vec![[40.0, 2.0, 1.5]]),
        ("two", vec![[12.0, 12.0, 4.0], [60.0, 30.0, 8.0]]),
    ] {
        for height in [10.0, 100.0] {
            let mut loops = vec![rect(80.0, 50.0)];
            loops.extend(holes.iter().map(|h| circle(h[0], h[1], h[2])));
            let s = solid(&format!("r4-ring-{tag}-{height}"), loops, height);
            sweep(
                &format!("ring-{tag}/{height}"),
                &s,
                &singles(&s),
                true,
                &mut t,
            );
        }
    }
    let s = solid(
        "r4-ring-L",
        vec![
            chain(&[
                [0.0, 0.0],
                [80.0, 0.0],
                [80.0, 20.0],
                [30.0, 20.0],
                [30.0, 60.0],
                [0.0, 60.0],
            ]),
            circle(15.0, 40.0, 5.0),
        ],
        40.0,
    );
    sweep("ring-L", &s, &singles(&s), true, &mut t);
    sweep("ring-L-sets", &s, &sets(&s, 2), true, &mut t);
    t.hold("ringed bodies");
}

/// Claim 2, the number itself: a point is the size the door tried, three
/// figures of a metre, so told in millimetres it reads at three figures
/// and types back to the double tried.
#[test]
fn a_point_told_is_three_figures_and_types_back_to_the_size_tried() {
    let s = solid(
        "r4-point-figures",
        vec![rect(80.0, 50.0), circle(12.0, 12.0, 4.0)],
        100.0,
    );
    let mut seen = 0;
    let mut broken = Vec::new();
    for request in singles(&s) {
        for size in SIZES {
            for chamfer in [false, true] {
                let Some((d, e)) = refused(&s, &request, size, chamfer) else {
                    continue;
                };
                let failure = e.failure(&d, Speaker::of(&d));
                for l in &failure.levers {
                    let FailureLever::Slot {
                        shown: Some(SizeShown::Builds(told)),
                        ..
                    } = l
                    else {
                        continue;
                    };
                    seen += 1;
                    for unit in [quantity::MM, quantity::IN, quantity::M] {
                        let n = Notation {
                            length: unit,
                            ..Notation::DEFAULT
                        };
                        let said = geom_core::Tell::told_in(told, n).to_string();
                        let number = said.split(' ').next().unwrap_or_default();
                        let digits = number
                            .split('e')
                            .next()
                            .unwrap_or_default()
                            .replace('.', "");
                        let figures = digits.trim_start_matches('0').trim_end_matches('0').len();
                        if unit != quantity::IN && figures > 3 {
                            broken.push(format!("{size} mm: told {said}: {figures} figures"));
                        }
                        // Typed back in the unit told, it is the blend
                        // size the door tried: it builds.
                        let typed: f64 = number.parse().unwrap();
                        let back = Formula::length_in(typed, unit).unwrap();
                        let node = if chamfer {
                            Node::chamfer(s.target, back, request.clone())
                        } else {
                            Node::fillet(s.target, back, request.clone())
                        };
                        let (doc, node) = mint(&s.doc, node);
                        if !matches!(eval(&doc).nodes.get(&node), Some(NodeResult::Ok(_))) {
                            broken.push(format!(
                                "{size} mm chamfer={chamfer}: told \"{said}\", typed back in \
                                 that unit it is refused"
                            ));
                        }
                    }
                }
            }
        }
    }
    println!("points seen: {seen}");
    assert!(seen > 0, "the premise: some refusal states a point");
    assert!(broken.is_empty(), "{}", broken.join("\n"));
}

/// The least of three timings of one evaluation of the blend, seconds,
/// and whether it built.
fn timed(s: &Solid, request: &[StableName], size: f64, chamfer: bool) -> (f64, bool) {
    let node = if chamfer {
        Node::chamfer(s.target, mm(size), request.to_vec())
    } else {
        Node::fillet(s.target, mm(size), request.to_vec())
    };
    let (doc, node) = mint(&s.doc, node);
    // What the blend's own evaluation costs: the document with it, less
    // the document without, each the least of three.
    let least = |d: &ProfileDoc| {
        (0..3)
            .map(|_| {
                let t = std::time::Instant::now();
                let ev = eval(d);
                (t.elapsed().as_secs_f64(), ev)
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .expect("three runs")
    };
    let (with, ev) = least(&doc);
    let (without, _) = least(&s.doc);
    (
        (with - without).max(1.0e-6),
        matches!(ev.nodes.get(&node), Some(NodeResult::Ok(_))),
    )
}

/// **Claim 5, the cost of a refusal** (release; `--ignored`): over the
/// featured and the ringed bodies, each refusal's evaluation beside a
/// build of the same request at the largest size of the ladder that
/// builds. The lane's account: a refusal stating a size costs 5 to 10
/// builds, one stating none at most a build.
#[test]
#[ignore = "a timing row: run in release, alone"]
fn a_refusal_costs_no_more_than_the_account_says() {
    let mut bodies: Vec<(String, Solid)> = featured()
        .into_iter()
        .map(|(tag, points)| {
            (
                tag.to_string(),
                solid(&format!("r4-cost-{tag}"), vec![chain(&points)], 10.0),
            )
        })
        .collect();
    for (tag, hole) in [("corner", [12.0, 12.0, 4.0]), ("big", [40.0, 25.0, 15.0])] {
        bodies.push((
            format!("holed-{tag}"),
            solid(
                &format!("r4-cost-holed-{tag}"),
                vec![rect(80.0, 50.0), circle(hole[0], hole[1], hole[2])],
                100.0,
            ),
        ));
    }
    // (ratio, line) by what the refusal states.
    let mut stated: Vec<(f64, String)> = Vec::new();
    let mut silent: Vec<(f64, String)> = Vec::new();
    for (tag, s) in &bodies {
        let mut requests = singles(s);
        requests.push(s.edges.clone());
        for (i, request) in requests.iter().enumerate() {
            for chamfer in [false, true] {
                let runs: Vec<(f64, f64, bool)> = SIZES
                    .iter()
                    .map(|&size| {
                        let (t, built) = timed(s, request, size, chamfer);
                        (size, t, built)
                    })
                    .collect();
                let Some(build) = runs.iter().rev().find(|r| r.2).map(|r| r.1) else {
                    continue;
                };
                for &(size, t, built) in &runs {
                    if built {
                        continue;
                    }
                    let (d, e) = refused(s, request, size, chamfer).expect("refused above");
                    let line = format!(
                        "{tag}#{i} chamfer={chamfer} {size} mm: {:.2} ms against a build's \
                         {:.2} ms ({:.1}x) | {}",
                        t * 1e3,
                        build * 1e3,
                        t / build,
                        line_of(&d, &e)
                    );
                    if shown(&d, &e).is_some() {
                        stated.push((t / build, line));
                    } else {
                        silent.push((t / build, line));
                    }
                }
            }
        }
    }
    for (what, rows) in [
        ("stating a size", &mut stated),
        ("stating none", &mut silent),
    ] {
        rows.sort_by(|a, b| b.0.total_cmp(&a.0));
        let median = rows.get(rows.len() / 2).map_or(0.0, |r| r.0);
        println!(
            "refusals {what}: {} rows, median {median:.1}x, worst:",
            rows.len()
        );
        for (_, line) in rows.iter().take(6) {
            println!("  {line}");
        }
    }
    let over = |rows: &[(f64, String)], cap: f64| rows.iter().filter(|r| r.0 > cap).count();
    assert!(
        over(&stated, 15.0) == 0 && over(&silent, 3.0) == 0,
        "{} refusals stating a size cost over 15 builds, {} stating none over 3 builds",
        over(&stated, 15.0),
        over(&silent, 3.0)
    );
}

/// Claim 1 off the simply connected bodies: a plate shelled with no
/// face open is hollow, two shells whose every face is bounded by its
/// outer loop alone, so the door reads it ring-free and states ranges.
/// A blend large enough reaches the void; one under a stated bound must
/// still build.
#[test]
fn a_range_builds_down_to_a_quarter_on_a_hollow_body() {
    let base = solid("r4-hollow", vec![rect(80.0, 50.0)], 30.0);
    let faces = editor_core::all_faces(&eval(&base.doc), base.target);
    let mut t = Tally::default();
    let mut bodies = 0;
    for (tag, open) in [("closed", Vec::new()), ("open", vec![faces[0].clone()])] {
        let (doc, target) = mint(&base.doc, Node::shell(base.target, mm(3.0), open));
        let ev = eval(&doc);
        if !matches!(ev.nodes.get(&target), Some(NodeResult::Ok(_))) {
            println!("hollow-{tag}: the shell does not build");
            continue;
        }
        bodies += 1;
        let edges = editor_core::all_edges(&ev, target);
        let s = Solid { doc, target, edges };
        // The open shell's rim is a ring: a range there is a break.
        sweep(
            &format!("hollow-{tag}"),
            &s,
            &singles(&s),
            tag == "open",
            &mut t,
        );
    }
    println!("eps={} hollow bodies={bodies}", Tol::witness().eps());
    assert!(bodies > 0, "the premise: a shell builds");
    t.hold("hollow bodies");
}

/// **The break the featured sweep finds, alone and fast**: a plate with
/// two teeth cut in one wall, 100 mm tall. A 6 mm chamfer of a tooth's
/// vertical edge does not fit its 5.831 mm flank and the refusal states
/// "under" a size the door built; the chamfer builds up to about
/// 5.32 mm, is refused from there on, and builds again only on an island
/// about the size the door tried. The body has no ring. Each range
/// stated is held at itself and a hair and a hundredth under.
#[test]
fn a_range_stated_on_a_tooths_flank_builds_just_under_itself() {
    let points = featured()
        .into_iter()
        .find(|f| f.0 == "saw")
        .expect("the saw")
        .1;
    let s = solid("r4-saw-100", vec![chain(&points)], 100.0);
    let mut ranges = 0;
    let mut broken = Vec::new();
    for (i, edge) in s.edges.iter().enumerate() {
        let request = std::slice::from_ref(edge);
        let Some((d, e)) = refused(&s, request, 6.0, true) else {
            continue;
        };
        let Some((true, bound)) = shown(&d, &e) else {
            continue;
        };
        ranges += 1;
        for k in [1.0, 0.999, 0.99] {
            if let Some((d2, e2)) = refused(&s, request, bound * k, true) {
                broken.push(format!(
                    "edge {i}: a 6 mm chamfer said under {bound} mm; {} mm is refused: {}",
                    bound * k,
                    line_of(&d2, &e2)
                ));
            }
        }
    }
    println!(
        "eps={} ranges={ranges} broken={}",
        Tol::witness().eps(),
        broken.len()
    );
    assert!(ranges > 0, "the premise: some 6 mm chamfer states a range");
    assert!(broken.is_empty(), "{}", broken.join("\n"));
}
