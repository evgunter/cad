//! **A size under a stated bound builds** (PR 9168, delta review 2):
//! where a blend's clearance refusal states "under X", the request at X
//! itself and at every fraction of X tried below it is admitted whole,
//! by every decision of the blend, not by the clearance screen alone.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use editor_core::{
    AuthoredNode, CancelToken, DocEdit, DocumentId, EvalOptions, Evaluation, FailureLever, Formula,
    LoopProgram, Node, NodeError, NodeResult, ProfileDoc, ProfileProgram, ProgramStep,
    ProgramTarget, RecipeNodeId, Speaker, StableName, apply, evaluate,
};
use geom_core::{Notation, Tol};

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

struct Solid {
    doc: ProfileDoc,
    extrude: RecipeNodeId,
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
    let (doc, extrude) = mint(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            distance: mm(height),
        },
    );
    let ev = eval(&doc);
    let edges = editor_core::all_edges(&ev, extrude);
    Solid {
        doc,
        extrude,
        edges,
    }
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
        Node::chamfer(s.extrude, mm(size), edges.to_vec())
    } else {
        Node::fillet(s.extrude, mm(size), edges.to_vec())
    };
    let (doc, node) = mint(&s.doc, node);
    match eval(&doc).nodes.get(&node) {
        Some(NodeResult::Failed(error)) => Some((doc.clone(), error.clone())),
        Some(NodeResult::Ok(_)) => None,
        other => panic!("neither built nor failed: {other:?}"),
    }
}

/// The bound a failure states on its size lever, in mm as told.
fn stated(doc: &ProfileDoc, e: &NodeError) -> Option<f64> {
    let failure = e.failure(doc, Speaker::of(doc));
    let n = failure.notation(Notation::DEFAULT);
    failure.levers.iter().find_map(|l| match l {
        FailureLever::Slot {
            shown: Some(sweep::blend::SizeShown::Under(under)),
            ..
        } => {
            let told = geom_core::Tell::told_in(under, n).to_string();
            Some(
                told.trim_end_matches(" mm")
                    .parse()
                    .unwrap_or_else(|_| panic!("the bound reads in mm: {told}")),
            )
        }
        _ => None,
    })
}

/// The one size a failure shows builds on its size lever, in mm as told
/// (`SizeShown::Builds`): stated where a smaller size may be refused
/// while that one builds, so only it is held to building.
fn builds(doc: &ProfileDoc, e: &NodeError) -> Option<f64> {
    let failure = e.failure(doc, Speaker::of(doc));
    let n = failure.notation(Notation::DEFAULT);
    failure.levers.iter().find_map(|l| match l {
        FailureLever::Slot {
            shown: Some(sweep::blend::SizeShown::Builds(size)),
            ..
        } => {
            let told = geom_core::Tell::told_in(size, n).to_string();
            Some(
                told.trim_end_matches(" mm")
                    .parse()
                    .unwrap_or_else(|_| panic!("the size reads in mm: {told}")),
            )
        }
        _ => None,
    })
}

fn line_of(doc: &ProfileDoc, e: &NodeError) -> String {
    e.failure(doc, Speaker::of(doc))
        .line(Notation::DEFAULT)
        .to_string()
}

fn verbose() -> bool {
    std::env::var_os("REVIEW3_VERBOSE").is_some()
}

/// The fractions of a told bound a person might type under it: the
/// bound itself (`Told::at_most`: "every value not above it works"),
/// and sizes well below it.
const UNDER: [f64; 5] = [1.0, 0.999, 0.99, 0.9, 0.5];

/// Every request of `requests` at every size of `sizes`, as a fillet
/// and as a chamfer: where the refusal states a bound, each fraction of
/// [`UNDER`] of it must build, and where it states one size that builds,
/// that size must. Returns (sizes stated, the breaks).
fn sweep(
    label: &str,
    s: &Solid,
    requests: &[Vec<StableName>],
    sizes: &[f64],
) -> (usize, Vec<String>) {
    let mut stated_count = 0;
    let mut broken = Vec::new();
    for (i, request) in requests.iter().enumerate() {
        for &size in sizes {
            for chamfer in [false, true] {
                let what = if chamfer { "chamfer" } else { "fillet" };
                let Some((d, e)) = refused(s, request, size, chamfer) else {
                    continue;
                };
                if let Some(shown) = builds(&d, &e) {
                    stated_count += 1;
                    if let Some((d2, e2)) = refused(s, request, shown, chamfer) {
                        broken.push(format!(
                            "{label}#{i} {what} {size} mm: said {shown} mm builds, and it is \
                             refused: {}",
                            line_of(&d2, &e2)
                        ));
                    }
                    continue;
                }
                let Some(bound) = stated(&d, &e) else {
                    if verbose() {
                        println!("{label}#{i} {what} {size}: no bound | {}", line_of(&d, &e));
                    }
                    continue;
                };
                stated_count += 1;
                assert!(
                    bound < size,
                    "{label}#{i} {what} {size}: the bound {bound} is not under the size refused"
                );
                if verbose() {
                    println!(
                        "{label}#{i} {what} {size}: under {bound} | {}",
                        line_of(&d, &e)
                    );
                }
                for k in UNDER {
                    if let Some((d2, e2)) = refused(s, request, bound * k, chamfer) {
                        broken.push(format!(
                            "{label}#{i} {what} {size} mm: said under {bound} mm; {k} x it ({} mm) is refused: {}",
                            bound * k,
                            line_of(&d2, &e2)
                        ));
                    }
                }
            }
        }
    }
    (stated_count, broken)
}

fn singles(s: &Solid) -> Vec<Vec<StableName>> {
    s.edges.iter().map(|e| vec![e.clone()]).collect()
}

fn pairs(s: &Solid) -> Vec<Vec<StableName>> {
    let mut out = Vec::new();
    for i in 0..s.edges.len() {
        for j in (i + 1)..s.edges.len() {
            out.push(vec![s.edges[i].clone(), s.edges[j].clone()]);
        }
    }
    out
}

fn hold(stated: usize, broken: &[String]) {
    println!("stated={stated} broken={}", broken.len());
    assert!(stated > 0, "the premise: some refusal states a bound");
    assert!(
        broken.is_empty(),
        "{} sizes under a stated bound were refused ({stated} bounds stated):\n{}",
        broken.len(),
        broken.join("\n")
    );
}

const PARALLELOGRAM: [[f64; 2]; 4] = [
    [0.0, 0.0],
    [80.0, 0.0],
    [105.0, 43.301_270_189],
    [25.0, 43.301_270_189],
];

#[test]
fn on_a_plate() {
    let s = solid("r3-plate", vec![rect(80.0, 50.0)], 10.0);
    let (n, b) = sweep("plate", &s, &singles(&s), &[90.0, 60.0, 30.0, 12.0]);
    hold(n, &b);
}

#[test]
fn on_a_parallelogram() {
    let s = solid("r3-para", vec![chain(&PARALLELOGRAM)], 10.0);
    let (n, b) = sweep("para", &s, &singles(&s), &[150.0, 100.0, 60.0, 45.0, 12.0]);
    hold(n, &b);
}

#[test]
fn on_an_l() {
    let s = solid(
        "r3-L",
        vec![chain(&[
            [0.0, 0.0],
            [80.0, 0.0],
            [80.0, 20.0],
            [30.0, 20.0],
            [30.0, 60.0],
            [0.0, 60.0],
        ])],
        40.0,
    );
    let (n, b) = sweep("L", &s, &singles(&s), &[70.0, 45.0, 25.0]);
    hold(n, &b);
}

/// Holes inside the strip, crossing it and outside it: the 80 x 50
/// plate, 100 tall, its hole at the middle, near one long wall, large,
/// and off toward a corner.
#[test]
fn on_holed_plates() {
    let (mut n, mut b) = (0, Vec::new());
    for (tag, hole) in [
        ("centre", [40.0, 25.0, 5.0]),
        ("near", [40.0, 10.0, 5.0]),
        ("big", [40.0, 25.0, 15.0]),
        ("corner", [12.0, 12.0, 4.0]),
    ] {
        let s = solid(
            &format!("r3-holed-{tag}"),
            vec![rect(80.0, 50.0), circle(hole[0], hole[1], hole[2])],
            100.0,
        );
        let (n1, b1) = sweep(
            &format!("holed-{tag}"),
            &s,
            &singles(&s),
            &[120.0, 60.0, 49.0, 28.0, 22.0, 12.0, 7.0],
        );
        n += n1;
        b.extend(b1);
    }
    hold(n, &b);
}

#[test]
fn on_a_spike() {
    let s = solid(
        "r3-spike",
        vec![chain(&[
            [0.0, 0.0],
            [300.0, 0.0],
            [300.0, 100.0],
            [295.0, 100.0],
            [290.0, 5.0],
            [285.0, 100.0],
            [0.0, 100.0],
        ])],
        100.0,
    );
    let (n, b) = sweep("spike", &s, &singles(&s), &[120.0, 40.0, 10.0, 8.0, 6.0]);
    hold(n, &b);
}

/// Two-edge requests: the pairs that share a vertex (one chain or a
/// corner) and the pairs that do not (two chains whose strips meet on a
/// common face).
#[test]
fn on_two_edge_requests() {
    let (mut n, mut b) = (0, Vec::new());
    for (tag, w, h, z) in [("plate", 80.0, 50.0, 10.0), ("long", 120.0, 50.0, 200.0)] {
        let s = solid(&format!("r3-two-{tag}"), vec![rect(w, h)], z);
        let (n1, b1) = sweep(
            &format!("two-{tag}"),
            &s,
            &pairs(&s),
            &[60.0, 45.0, 27.0, 8.0],
        );
        n += n1;
        b.extend(b1);
    }
    hold(n, &b);
}

/// How far under the largest size that builds a stated bound sits: on
/// each fixture's single edges, the largest building size found by
/// bisection between the bound and the size refused. A bound under 90%
/// of it sends a person well below what the part takes.
#[test]
fn a_stated_bound_is_near_the_largest_size_that_builds() {
    let fixtures = [
        (solid("r3-slack-plate", vec![rect(80.0, 50.0)], 10.0), 60.0),
        (
            solid("r3-slack-para", vec![chain(&PARALLELOGRAM)], 10.0),
            150.0,
        ),
        (
            solid(
                "r3-slack-holed",
                vec![rect(80.0, 50.0), circle(40.0, 25.0, 5.0)],
                100.0,
            ),
            60.0,
        ),
    ];
    let mut far = Vec::new();
    let mut seen = 0;
    for (f, (s, size)) in fixtures.iter().enumerate() {
        for (i, edge) in s.edges.iter().enumerate() {
            for chamfer in [false, true] {
                let request = std::slice::from_ref(edge);
                let Some((d, e)) = refused(s, request, *size, chamfer) else {
                    continue;
                };
                let Some(bound) = stated(&d, &e) else {
                    continue;
                };
                if refused(s, request, bound * 0.999, chamfer).is_some() {
                    continue;
                }
                seen += 1;
                let (mut lo, mut hi) = (bound * 0.999, *size);
                for _ in 0..14 {
                    let mid = 0.5 * (lo + hi);
                    if refused(s, request, mid, chamfer).is_none() {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                let line = format!(
                    "fixture {f} edge {i} chamfer={chamfer}: said under {bound} mm; builds up to ~{lo:.3} mm ({:.1}%)",
                    100.0 * bound / lo
                );
                if verbose() {
                    println!("{line}");
                }
                if bound < 0.9 * lo {
                    far.push(line);
                }
            }
        }
    }
    assert!(seen > 0, "the premise: some bound is stated and holds");
    assert!(
        far.is_empty(),
        "{} of {seen} bounds sit under 90% of the largest size that builds:\n{}",
        far.len(),
        far.join("\n")
    );
}

/// A bound told at three figures, read back in metres.
fn told_back(bound: f64, unit: quantity::LengthUnit) -> (String, f64) {
    let notation = Notation {
        length: unit,
        ..Notation::DEFAULT
    };
    let told = geom_core::Told::at_most_figures(&bound, geom_core::Dimension::Length, 3);
    let said = geom_core::Tell::told_in(&told, notation).to_string();
    let number: f64 = said
        .split(' ')
        .next()
        .and_then(|n| n.parse().ok())
        .unwrap_or_else(|| panic!("a number and a unit: {said}"));
    let metres = match said.split(' ').nth(1) {
        Some("mm") => number * 1e-3,
        Some("in") => number * 0.0254,
        Some("m") => number,
        other => panic!("the unit asked for: {other:?} in {said}"),
    };
    (said, metres)
}

/// **The told bound is three figures of the reader's unit, rounded
/// down**: over a ladder of bounds in millimetres, inches and metres it
/// is never above the bound, never more than one step of its third
/// figure under it, and never spelled past three figures.
#[test]
fn the_told_bound_is_three_figures_of_the_readers_unit_and_not_above_the_bound() {
    let mut broken = Vec::new();
    for unit in [quantity::MM, quantity::IN, quantity::M] {
        let mut bound = 1.0e-4_f64;
        while bound < 50.0 {
            let (said, metres) = told_back(bound, unit);
            let digits = said
                .split(' ')
                .next()
                .unwrap_or_default()
                .split('e')
                .next()
                .unwrap_or_default()
                .trim_start_matches(['0', '.'])
                .replace('.', "");
            let figures = digits.trim_end_matches('0').len();
            if metres > bound * (1.0 + 4.0 * f64::EPSILON) {
                broken.push(format!("{bound} m told {said}: above the bound"));
            }
            if metres < bound * 0.99 {
                broken.push(format!(
                    "{bound} m told {said}: more than a third-figure step under"
                ));
            }
            if figures > 3 {
                broken.push(format!("{bound} m told {said}: {figures} figures"));
            }
            bound *= 1.003_7;
        }
    }
    assert!(broken.is_empty(), "{}", broken.join("\n"));
}

/// **A bound a hair under a round number is not told as that number**:
/// the bound is offered to be typed back, and the door tried the bound
/// itself, so the number told is not above it by more than the float's
/// own spacing.
#[test]
fn a_bound_a_hair_under_a_round_number_is_not_told_as_the_round_number() {
    let mut broken = Vec::new();
    for round in [0.05_f64, 0.01, 0.2, 2.0] {
        for hair in [1.0e-15, 1.0e-13, 9.0e-13, 1.0e-11] {
            let bound = round * (1.0 - hair);
            if bound >= round {
                continue;
            }
            for unit in [quantity::MM, quantity::M] {
                let (said, metres) = told_back(bound, unit);
                if metres > bound {
                    broken.push(format!(
                        "{round} m less {hair} of it is told {said}, above the bound"
                    ));
                }
            }
        }
    }
    assert!(broken.is_empty(), "{}", broken.join("\n"));
}

/// A plate 20 m by 12 m, where the band's escalation threshold is
/// within a float's rounding of the room: the bound told is still one
/// that builds when typed back.
#[test]
fn on_a_building_sized_plate() {
    let s = solid("r3-building", vec![rect(20_000.0, 12_000.0)], 1_000.0);
    let (n, b) = sweep("building", &s, &singles(&s), &[15_000.0]);
    hold(n, &b);
}

/// **A refused blend's decision record is its own request's**: the
/// verdicts a node carries (NAMING-DESIGN N5, what the verdict diff
/// attributes flips from) are the decisions taken on the size asked
/// for. The size is decided once per request (`fillet3_size`), so a
/// record holding it more than once holds another request's decisions:
/// the runs the door makes under the bound it states.
#[test]
fn a_refused_blends_verdicts_are_the_ones_its_own_size_took() {
    let s = solid("r3-verdicts", vec![rect(80.0, 50.0)], 10.0);
    let edge = s
        .edges
        .iter()
        .find(|name| format!("{name:?}").contains("LateralEdge"))
        .expect("the plate has a vertical edge")
        .clone();
    let verdicts = |size: f64| {
        let (doc, node) = mint(
            &s.doc,
            Node::fillet(s.extrude, mm(size), vec![edge.clone()]),
        );
        match eval(&doc).nodes.get(&node) {
            Some(NodeResult::Failed(e)) => (false, e.verdicts.to_vec()),
            Some(NodeResult::Ok(v)) => (true, v.verdicts.to_vec()),
            other => panic!("neither built nor failed: {other:?}"),
        }
    };
    let (built, whole) = verdicts(49.0);
    assert!(built, "the premise: a 49 mm fillet builds");
    let (built, refused) = verdicts(60.0);
    assert!(!built, "the premise: a 60 mm fillet is refused");
    let sized = |record: &[geom_core::k_stats::Verdict]| {
        record
            .iter()
            .filter(|v| v.predicate == "fillet3_size")
            .count()
    };
    assert_eq!(
        sized(&whole),
        1,
        "the premise: a request decides its size once"
    );
    assert_eq!(
        sized(&refused),
        1,
        "the refused 60 mm fillet records {} verdicts, the 49 mm one that builds {}: the \
         refusal's record holds the decisions of sizes nobody asked for",
        refused.len(),
        whole.len()
    );
    assert!(
        refused.len() < whole.len(),
        "a request refused at its clearance screen decides less than one that builds: {} \
         against {}",
        refused.len(),
        whole.len()
    );
}
