//! **Review B of PR 10277: a generator of cuts, joins and meets across
//! rounded bodies**, read through the document.
//!
//! Two kinds of scene. A *generic* one has nothing of its two bodies
//! coinciding, by construction (every pose is a tilt and a slide by
//! numbers with no relation to the parts), so its booleans decide no vertex
//! identity and the checks say nothing. A *special* one has one stated
//! coincidence, and is run again with its tool slid a little: the
//! coincidence is said where it holds, and not where the slide took it
//! away.
//!
//! With `REVIEW_10277_DUMP` set to a directory, each family also writes
//! what every node built (its body, key-free and by its `Debug`; its
//! coincidence rows; its cautions) to a file there, so that two checkouts
//! can be compared line by line.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
// The poses are typed angles, chosen for no relation to the parts.
#![allow(clippy::approx_constant)]

use crate::blocks::{block, failure, run};
use crate::fixture::digest::{IdFree, KeyFree, fnv};
use crate::fixture::{against, along_x, ang, band, insert, len, len2, revolve_about, scl};
use editor_core::{
    Advisory, Bodies, ChecksConfig, Evaluation, Formula, Frame, LoopProgram, Node, Operand,
    ProfileDoc, ProfileProgram, ProgramArcData, ProgramStep, ProgramTarget, RecipeNodeId, Severity,
    ValuePayload,
};
use geom_core::Tol;
use std::fmt::Write as _;
use topo::DecisionSite;

type Built = (ProfileDoc, RecipeNodeId);

fn profile(doc: ProfileDoc, outline: LoopProgram<Formula>) -> Built {
    insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![outline.into()],
            ids: Vec::new(),
            on: None,
        }),
    )
}

fn extruded(doc: ProfileDoc, outline: LoopProgram<Formula>, height: f64) -> Built {
    let (doc, p) = profile(doc, outline);
    insert(
        doc,
        Node::Extrude {
            profile: p.into(),
            distance: len(height),
            slide: editor_core::straight(),
        },
    )
}

fn bulge(to: ProgramTarget<Formula>, b: f64) -> ProgramStep<Formula> {
    ProgramStep::ArcTo(ProgramArcData::Bulge {
        target: to,
        b: scl(b),
    })
}

fn pt(x: f64, y: f64) -> ProgramTarget<Formula> {
    ProgramTarget::Point(len2([x, y]).into())
}

/// The parts. Each is built in `doc` and is the root of its own space.
#[derive(Clone, Copy, Debug)]
enum Part {
    /// The half disc of radius 5 on `x ≥ 0`, four high.
    HalfDisc,
    /// The square `[0,6]²` with its corner at `(6, 0)` filleted at radius
    /// 1.5, four high: the arc runs from `(4.5, 0)` to `(6, 1.5)`.
    Filleted,
    /// A disc of radius 5 as two arcs, joined at `phase` and opposite.
    TwoArcDisc(f64),
    /// A trapezoid turned about `x`: a bore of radius 1, a cone outside
    /// from radius 3 to 2, over `0 ≤ x ≤ 4`.
    ConeBand,
    /// A block `[0,10] × [0,10] × [0,4]`.
    Block,
    /// A big block `[-20,20] × [-20,20] × [0,20]`.
    Slab,
    /// A rod of radius 1.5 about `z`, twenty high, as two arcs.
    Rod,
    /// A small half disc of radius 2, three high.
    Chip,
}

fn part(doc: ProfileDoc, part: Part) -> Built {
    let two_arcs = |r: f64, phase: f64| LoopProgram::CircleSplit {
        centre: len2([0.0, 0.0]).into(),
        radius: len(r),
        n: 2,
        phase: ang(phase),
    };
    let half = |r: f64| {
        LoopProgram::Chain(vec![
            ProgramStep::Start(len2([0.0, -r]).into()),
            bulge(pt(0.0, r), 1.0),
            ProgramStep::LineTo(ProgramTarget::Start),
        ])
    };
    match part {
        Part::HalfDisc => extruded(doc, half(5.0), 4.0),
        Part::Filleted => extruded(
            doc,
            LoopProgram::Chain(vec![
                ProgramStep::Start(len2([0.0, 0.0]).into()),
                ProgramStep::Toward {
                    dx: scl(1.0),
                    dy: scl(0.0),
                },
                ProgramStep::Fillet(len(1.5)),
                ProgramStep::Toward {
                    dx: scl(0.0),
                    dy: scl(1.0),
                },
                ProgramStep::FarEndTo(len2([6.0, 6.0]).into()),
                ProgramStep::LineTo(pt(0.0, 6.0)),
                ProgramStep::LineTo(ProgramTarget::Start),
            ]),
            4.0,
        ),
        Part::TwoArcDisc(phase) => extruded(doc, two_arcs(5.0, phase), 4.0),
        Part::ConeBand => {
            let (doc, p) = insert(
                doc,
                Node::Profile(crate::fixture::desc(vec![vec![
                    (0.0, 1.0),
                    (4.0, 1.0),
                    (4.0, 2.0),
                    (0.0, 3.0),
                ]])),
            );
            let turn = Formula::turn_over(1).expect("a whole turn");
            insert(doc, revolve_about(p, (0.0, 0.0), along_x(), turn))
        }
        Part::Block => block(doc, (0.0, 10.0), (0.0, 10.0), 4.0),
        Part::Slab => block(doc, (-20.0, 20.0), (-20.0, 20.0), 20.0),
        Part::Rod => extruded(doc, two_arcs(1.5, 0.41), 20.0),
        Part::Chip => extruded(doc, half(2.0), 3.0),
    }
}

/// A tool's pose in the base's space: a turn about an axis, then a slide.
type Pose = (([f64; 3], f64), [f64; 3]);

/// One scene: `tool` posed against `base`.
#[derive(Clone, Copy, Debug)]
struct Scene {
    name: &'static str,
    base: Part,
    tool: Part,
    pose: Pose,
}

/// What one node of a scene built.
struct Read {
    /// `subtract`, `union`, `intersect`, then the same with the operands
    /// the other way round.
    verb: &'static str,
    /// `None` where the node built a body.
    refused: Option<String>,
    /// The body, key-free, and its `Debug`'s digest.
    body: Option<(String, u64)>,
    /// `VertexFusion` rows, id-free.
    fusions: Vec<String>,
    /// Every other row, id-free.
    others: Vec<String>,
    /// How many cautions the `unproven-coincidence` check gives the node.
    cautions: usize,
}

fn posed(doc: ProfileDoc, base: RecipeNodeId, tool: RecipeNodeId, pose: Pose) -> Built {
    let ((axis, angle), to) = pose;
    let at = Frame::rotate_then_translate(axis, angle, to, band()).unwrap();
    against(doc, Operand::output(base, 0), Operand::output(tool, 0), &at)
}

/// The body a node builds: its first output, which a revolve has to be
/// asked for by place.
fn body_of(id: RecipeNodeId) -> editor_core::BodyRead<Formula> {
    editor_core::BodyRead::plain(Operand::output(id, 0))
}

fn slid(pose: Pose, by: [f64; 3]) -> Pose {
    let (turn, to) = pose;
    (turn, [to[0] + by[0], to[1] + by[1], to[2] + by[2]])
}

/// The six nodes of `scene`, evaluated in one document.
fn reads(scene: &Scene) -> Vec<Read> {
    let doc = ProfileDoc::empty_derived("review_10277_b", Tol::witness());
    let (doc, base) = part(doc, scene.base);
    let (doc, tool) = part(doc, scene.tool);
    let (doc, tool) = posed(doc, base, tool, scene.pose);
    let two = |a: RecipeNodeId, b: RecipeNodeId| Bodies::spelled(vec![body_of(a), body_of(b)]);
    let one = |a: RecipeNodeId| Bodies::spelled(vec![body_of(a)]);
    let nodes: Vec<(&'static str, editor_core::AuthoredNode)> = vec![
        (
            "subtract",
            Node::Subtract {
                from: body_of(base),
                tool: one(tool),
            },
        ),
        (
            "union",
            Node::Union {
                members: two(base, tool),
            },
        ),
        (
            "intersect",
            Node::Intersect {
                members: two(base, tool),
            },
        ),
        (
            "subtract-rev",
            Node::Subtract {
                from: body_of(tool),
                tool: one(base),
            },
        ),
        (
            "union-rev",
            Node::Union {
                members: two(tool, base),
            },
        ),
        (
            "intersect-rev",
            Node::Intersect {
                members: two(tool, base),
            },
        ),
    ];
    let mut doc = doc;
    let mut ids = Vec::new();
    for (verb, node) in nodes {
        let (d, id) = insert(doc, node);
        doc = d;
        ids.push((verb, id));
    }
    let ev = run(&doc);
    let cfg = ChecksConfig {
        connectedness: Advisory::Off,
        at_rest: Severity::Off,
        unproven_coincidence: Advisory::Warn,
        unused: Advisory::Off,
    };
    let findings = editor_core::run_checks(
        &doc,
        &ev,
        &cfg,
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("the checks run")
    .findings;
    ids.into_iter()
        .map(|(verb, id)| read(&ev, verb, id, &findings))
        .collect()
}

fn read(
    ev: &Evaluation<f64>,
    verb: &'static str,
    id: RecipeNodeId,
    findings: &[editor_core::CheckFinding],
) -> Read {
    let refused = failure(ev, id).map(|kind| {
        let text = format!("{kind:?}");
        text.chars().take(160).collect::<String>()
    });
    let Some(value) = ev.value(id) else {
        return Read {
            verb,
            refused: Some(refused.unwrap_or_else(|| "no value".into())),
            body: None,
            fusions: Vec::new(),
            others: Vec::new(),
            cautions: 0,
        };
    };
    let body = match &value.payload {
        ValuePayload::Boolean(editor_core::BooleanValue::Body { body, .. }) => {
            let body = body.body();
            Some((
                KeyFree::new(body).body(),
                fnv(format!("{body:?}").as_bytes()),
            ))
        }
        _ => None,
    };
    let (fusions, others): (Vec<_>, Vec<_>) = value
        .coincidences
        .iter()
        .partition(|row| row.site == DecisionSite::VertexFusion);
    let ids = IdFree::of(ev);
    let spell = |rows: Vec<&editor_core::NamedCoincidence>| -> Vec<String> {
        rows.iter()
            .map(|row| ids.spell(&format!("{row:?}")))
            .collect()
    };
    let here = format!("{id:?}");
    let cautions = findings
        .iter()
        .filter(|f| format!("{f:?}").contains(&here))
        .count();
    Read {
        verb,
        refused,
        body,
        fusions: spell(fusions),
        others: spell(others),
        cautions,
    }
}

/// `scenes`' reads, written under `family` scene by scene where a dump is
/// asked for.
fn family(family: &str, scenes: &[Scene]) -> Vec<(Scene, Vec<Read>)> {
    let dump = std::env::var("REVIEW_10277_DUMP").ok();
    let mut out = String::new();
    let mut all = Vec::new();
    for scene in scenes {
        let started = std::time::Instant::now();
        let reads = reads(scene);
        for r in &reads {
            let _ = writeln!(out, "## {} / {}", scene.name, r.verb);
            let _ = writeln!(out, "refused: {:?}", r.refused);
            match &r.body {
                Some((key_free, debug)) => {
                    let census = key_free.lines().last().unwrap_or("");
                    let _ = writeln!(
                        out,
                        "body: {census} keyfree {:016x} debug {debug:016x}",
                        fnv(key_free.as_bytes())
                    );
                }
                None => {
                    let _ = writeln!(out, "body: none");
                }
            }
            let _ = writeln!(out, "cautions: {}", r.cautions);
            let _ = writeln!(out, "fusions: {}", r.fusions.len());
            for row in &r.fusions {
                let _ = writeln!(out, "  F {row}");
            }
            let _ = writeln!(out, "others: {}", r.others.len());
            for row in &r.others {
                let _ = writeln!(out, "  O {row}");
            }
        }
        if let Some(dir) = &dump {
            std::fs::create_dir_all(dir).unwrap();
            std::fs::write(format!("{dir}/{family}.txt"), &out).unwrap();
            let line = format!("{family}: {} in {:?}\n", scene.name, started.elapsed());
            let mut log = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(format!("{dir}/progress.log"))
                .unwrap();
            std::io::Write::write_all(&mut log, line.as_bytes()).unwrap();
        }
        all.push((*scene, reads));
    }
    all
}

/// Three generic poses: tilts and slides by unrelated numbers.
const TILT_A: Pose = (([0.0, 1.0, 0.0], 0.3137), [2.117, 0.213, 3.071]);
const TILT_B: Pose = (([0.61, 0.52, 0.598], 1.0471), [1.313, -0.877, 1.459]);
const UPRIGHT: Pose = (([0.0, 0.0, 1.0], 0.0), [23.0171, -10.0, -1.0313]);

fn generic(bases: &[(&'static str, Part)], tools: &[(&'static str, Part, Pose)]) -> Vec<Scene> {
    let mut scenes = Vec::new();
    for (bn, base) in bases {
        for (tn, tool, pose) in tools {
            let name: &'static str = Box::leak(format!("{bn} x {tn}").into_boxed_str());
            scenes.push(Scene {
                name,
                base: *base,
                tool: *tool,
                pose: *pose,
            });
        }
    }
    scenes
}

/// Every built node of a generic scene decides no vertex identity and has
/// no caution. A node may refuse: that is said in the dump and is not this
/// row's claim.
fn assert_generic_quiet(all: &[(Scene, Vec<Read>)]) {
    let mut loud = Vec::new();
    let mut built = 0;
    for (scene, reads) in all {
        for r in reads {
            if r.body.is_some() {
                built += 1;
            }
            if !r.fusions.is_empty() || r.cautions != 0 {
                loud.push(format!(
                    "{} / {}: {} fusions, {} cautions",
                    scene.name,
                    r.verb,
                    r.fusions.len(),
                    r.cautions
                ));
            }
        }
    }
    assert!(built > 0, "no node of the family built a body");
    assert!(loud.is_empty(), "{loud:#?}");
}

const TOOLS: [(&str, Part, Pose); 5] = [
    ("slab tilted", Part::Slab, TILT_A),
    ("slab upright", Part::Slab, UPRIGHT),
    ("block skew", Part::Block, TILT_B),
    (
        "slab across the fillet",
        Part::Slab,
        (([0.0, 0.0, 1.0], 0.0), [25.3171, -10.0, -1.0313]),
    ),
    (
        "slab turned across the fillet",
        Part::Slab,
        (([0.0, 0.0, 1.0], 0.5), [24.0, 9.0, -1.0313]),
    ),
];

/// **Extruded rounded outlines, crossed by flat-sided and round tools in
/// general position, have no caution**: in each verb and each order. The
/// round tool crosses the half disc alone: one such scene takes over a
/// minute in an unoptimised build.
#[test]
fn generic_cuts_of_extruded_rounds_are_quiet() {
    let bases = [
        ("half disc", Part::HalfDisc),
        ("filleted", Part::Filleted),
        ("two-arc disc", Part::TwoArcDisc(0.37)),
    ];
    let chip = (([0.2, 0.9, 0.38], 0.5417), [3.7, 0.41, 2.9]);
    let mut scenes = generic(&bases, &TOOLS);
    scenes.extend(generic(&bases[..1], &[("chip skew", Part::Chip, chip)]));
    assert_generic_quiet(&family("extruded", &scenes));
}

/// **A revolved body (a cone outside, a bore inside), crossed by
/// flat-sided tools, has no caution.** A torus and round tools against it
/// are left out: each takes minutes in an unoptimised build.
#[test]
fn generic_cuts_of_revolved_bodies_are_quiet() {
    let bases = [("cone band", Part::ConeBand)];
    let tools = [
        (
            "slab tilted",
            Part::Slab,
            (([0.0, 1.0, 0.0], 0.3137), [2.117, 0.213, 1.071]),
        ),
        (
            "block skew",
            Part::Block,
            (([0.61, 0.52, 0.598], 1.0471), [1.313, -0.877, 0.459]),
        ),
    ];
    assert_generic_quiet(&family("revolved", &generic(&bases, &tools)));
}

/// **A block crossed by round tools has no caution.**
#[test]
fn generic_cuts_of_a_block_by_rounds_are_quiet() {
    let bases = [("block", Part::Block)];
    let tools = [
        (
            "rod skew",
            Part::Rod,
            (([0.83, 0.31, 0.46], 0.7313), [4.9, 5.37, -3.3]),
        ),
        (
            "chip skew",
            Part::Chip,
            (([0.2, 0.9, 0.38], 0.5417), [9.2, 4.41, 2.9]),
        ),
        (
            "cone skew",
            Part::ConeBand,
            (([0.3, 0.5, 0.81], 0.9), [8.3, 5.1, 2.2]),
        ),
        (
            "half disc skew",
            Part::HalfDisc,
            (([0.1, 0.2, 0.97], 0.77), [7.7, 9.1, 1.3]),
        ),
    ];
    assert_generic_quiet(&family("block", &generic(&bases, &tools)));
}

/// The special scenes: each has one stated coincidence at its pose.
fn specials() -> Vec<Scene> {
    let s3 = 0.75f64.sqrt();
    vec![
        // The slab's side is the plane `x = 3`, and its top the plane
        // `z = 2`: their edge runs along `y` through the wall, crossing no
        // rim. The side crosses both rims. Nothing coincides.
        Scene {
            name: "control: a slab's edge through the wall",
            base: Part::HalfDisc,
            tool: Part::Block,
            pose: (([0.0, 0.0, 1.0], 0.0), [3.0, -5.0, -2.0]),
        },
        // A corner of the block, where three of its faces meet, on the top
        // rim at `(3, 4, 4)`.
        Scene {
            name: "a tool's corner on the top rim",
            base: Part::HalfDisc,
            tool: Part::Block,
            pose: (([0.0, 0.0, 1.0], 0.0), [3.0, 4.0, 4.0]),
        },
        // The side `x = 3` turned so that it passes through the outline's
        // corner `(0, -5)` and crosses the arc again.
        Scene {
            name: "a side through the outline's corner",
            base: Part::HalfDisc,
            tool: Part::Slab,
            pose: (
                ([0.0, 0.0, 1.0], -30f64.to_radians()),
                [
                    20.0 * 30f64.to_radians().cos(),
                    -5.0 - 20.0 * 30f64.to_radians().sin(),
                    -1.0,
                ],
            ),
        },
        // The slab's side `x = 2.5` through the joint of the two arcs at
        // 60°, crossing the other arc.
        Scene {
            name: "a side through the joint of two arcs",
            base: Part::TwoArcDisc(60f64.to_radians()),
            tool: Part::Slab,
            pose: (([0.0, 0.0, 1.0], 0.0), [22.5, 0.0, -1.0]),
        },
        // The slab's side tangent to the wall along the line `x = 5`.
        Scene {
            name: "a side tangent to the wall",
            base: Part::HalfDisc,
            tool: Part::Slab,
            pose: (([0.0, 0.0, 1.0], 0.0), [25.0, 0.0, -1.0]),
        },
        // The slab's top is the base's top, and its side crosses the rims:
        // a crossing in the base rim and a coincidence along the top.
        Scene {
            name: "a tool flush with the top, across the rim",
            base: Part::HalfDisc,
            tool: Part::Slab,
            pose: (([0.0, 0.0, 1.0], 0.0), [23.0, 0.0, -16.0]),
        },
        // The rod's rim circle (its base, at height 2) passes through the
        // half disc's wall: a circle through a cylinder, and the rod's
        // seam lines are not on anything.
        Scene {
            name: "control: a rod standing in the wall",
            base: Part::HalfDisc,
            tool: Part::Rod,
            pose: (([0.0, 0.0, 1.0], 0.0), [4.3, 0.7, 2.0]),
        },
        // The same rod with its seam (at 0.41 rad) on the base's wall:
        // the seam's foot is at radius 5 from the base's axis.
        Scene {
            name: "a rod's seam on the wall",
            base: Part::HalfDisc,
            tool: Part::Rod,
            pose: (
                ([0.0, 0.0, 1.0], 0.0),
                [5.0 - 1.5 * 0.41f64.cos(), -1.5 * 0.41f64.sin(), 2.0],
            ),
        },
        // A corner of a tilted block on the top rim at `(3, 4, 4)`: three
        // of its faces pass through one point of a curved edge.
        Scene {
            name: "a tilted tool's corner on the top rim",
            base: Part::HalfDisc,
            tool: Part::Block,
            pose: (TILT_B.0, [3.0, 4.0, 4.0]),
        },
        Scene {
            name: "a side through the joint, y of the joint",
            base: Part::TwoArcDisc(60f64.to_radians()),
            tool: Part::Slab,
            pose: (
                ([0.0, 0.0, 1.0], 1.5707963267948966),
                [0.0, 5.0 * s3 + 20.0, -1.0],
            ),
        },
    ]
}

/// **A stated coincidence is said, and a slide takes it away.** For each
/// special scene whose name does not begin with `control`, the cut (base
/// less tool) decides a coincidence at the pose, and none of its vertex
/// identities survive the slide. A control decides none either way.
#[test]
fn a_real_coincidence_is_said_and_a_slide_takes_it_away() {
    let at = specials();
    let off: Vec<Scene> = at
        .iter()
        .map(|s| Scene {
            name: Box::leak(format!("{} (slid)", s.name).into_boxed_str()),
            pose: slid(s.pose, [0.0113, 0.0071, 0.0057]),
            ..*s
        })
        .collect();
    let at = family("special", &at);
    let off = family("special-slid", &off);
    let mut wrong = Vec::new();
    for ((scene, here), (_, there)) in at.iter().zip(&off) {
        let control = scene.name.starts_with("control");
        for (h, t) in here.iter().zip(there) {
            let said = h.fusions.len() + h.others.len();
            // A meet that is empty leaves no body and says nothing.
            if h.body.is_some() && (said == 0) != control {
                wrong.push(format!(
                    "{} / {}: {} rows where it holds",
                    scene.name, h.verb, said
                ));
            }
            if t.refused.is_none() && (!t.fusions.is_empty() || t.cautions != 0) {
                wrong.push(format!(
                    "{} / {}: {} fusions and {} cautions after the slide",
                    scene.name,
                    t.verb,
                    t.fusions.len(),
                    t.cautions
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **Near a coincidence, by how much**: the slab's side slid `d` off the
/// joint of two arcs, and `d` inside the tangent plane of the wall, `d`
/// being so many ε. A name
/// beginning `said` decides a coincidence, one beginning `quiet` decides
/// none, and one beginning `band` is only written down.
#[test]
fn a_side_near_a_joint_and_near_a_tangent_plane() {
    let eps = Tol::witness().eps();
    let mut scenes = Vec::new();
    for (word, n) in [
        ("said", 0.0),
        ("said", 0.3),
        ("band", 3.0),
        ("quiet", 30.0),
        ("quiet", 1e3),
    ] {
        let d = n * eps;
        scenes.push(Scene {
            name: Box::leak(format!("{word}: a side {n} ε past the joint").into_boxed_str()),
            base: Part::TwoArcDisc(60f64.to_radians()),
            tool: Part::Slab,
            pose: (([0.0, 0.0, 1.0], 0.0), [22.5 + d, 0.0, -1.0]),
        });
    }
    for (word, n) in [
        ("said", 0.3),
        ("band", 3.0),
        ("quiet", 30.0),
        ("quiet", 1e3),
        ("quiet", 1e5),
    ] {
        let d = n * eps;
        scenes.push(Scene {
            name: Box::leak(format!("{word}: a side {n} ε inside the tangent").into_boxed_str()),
            base: Part::HalfDisc,
            tool: Part::Slab,
            pose: (([0.0, 0.0, 1.0], 0.0), [25.0 - d, 0.0, -1.0]),
        });
    }
    let all = family("bands", &scenes);
    let mut wrong = Vec::new();
    for (scene, reads) in &all {
        for r in reads {
            // A refusal builds nothing, and an empty meet says nothing.
            if r.body.is_none() {
                continue;
            }
            let said = r.fusions.len() + r.others.len();
            let want = if scene.name.starts_with("said") {
                said > 0
            } else if scene.name.starts_with("quiet") {
                said == 0 && r.cautions == 0
            } else {
                true
            };
            if !want {
                wrong.push(format!(
                    "{} / {}: {} rows, {} cautions",
                    scene.name, r.verb, said, r.cautions
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **A vertex one cut minted is an ordinary vertex to the next cut**: the
/// half disc less a slab at `x ≥ 3` has vertices at `(3, ±4, 0)` and
/// `(3, ±4, 4)`, and a second slab whose side is the plane `y = 4` passes
/// through two of them. That is a coincidence of the second cut, said by
/// it, as one fold of two tools and as two cuts in a row. Slid off, the
/// second cut says nothing.
#[test]
fn a_second_cut_through_a_minted_vertex_says_so() {
    let mut out = String::new();
    let mut wrong = Vec::new();
    for (what, y) in [("through", 4.0), ("off", 4.0131)] {
        let doc = ProfileDoc::empty_derived("review_10277_b_fold", Tol::witness());
        let (doc, base) = part(doc, Part::HalfDisc);
        let (doc, a) = part(doc, Part::Slab);
        let (doc, a) = posed(doc, base, a, (([0.0, 0.0, 1.0], 0.0), [23.0, 0.0, -1.0]));
        let (doc, b) = part(doc, Part::Slab);
        let (doc, b) = posed(
            doc,
            base,
            b,
            (([0.0, 0.0, 1.0], 0.0), [0.0, y + 20.0, -2.0]),
        );
        let (doc, first) = insert(
            doc,
            Node::Subtract {
                from: base.into(),
                tool: a.into(),
            },
        );
        let (doc, second) = insert(
            doc,
            Node::Subtract {
                from: first.into(),
                tool: b.into(),
            },
        );
        let (doc, fold) = insert(
            doc,
            Node::Subtract {
                from: base.into(),
                tool: Bodies::spelled(vec![a.into(), b.into()]),
            },
        );
        let ev = run(&doc);
        for (verb, id) in [("first", first), ("second", second), ("fold", fold)] {
            let r = read(&ev, verb, id, &[]);
            let _ = writeln!(
                out,
                "## {what} / {verb}\nrefused: {:?}\nbody: {:?}\nfusions: {}\nothers: {}",
                r.refused,
                r.body.as_ref().map(|(k, d)| (fnv(k.as_bytes()), *d)),
                r.fusions.len(),
                r.others.len()
            );
            for row in r.fusions.iter().chain(&r.others) {
                let _ = writeln!(out, "  R {row}");
            }
            if r.refused.is_some() {
                continue;
            }
            let said = r.fusions.len() + r.others.len();
            let want = match (what, verb) {
                (_, "first") | ("off", _) => said == 0,
                _ => !r.fusions.is_empty(),
            };
            if !want {
                wrong.push(format!(
                    "{what} / {verb}: {} fusions, {} others",
                    r.fusions.len(),
                    r.others.len()
                ));
            }
        }
    }
    if let Ok(dir) = std::env::var("REVIEW_10277_DUMP") {
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(format!("{dir}/fold.txt"), out).unwrap();
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **The person's parts, as documents the app opens**: written beside the
/// dump where one is asked for, and each cut quiet here.
#[test]
fn the_persons_cuts_are_quiet_and_save_as_documents() {
    let upright = (([0.0, 0.0, 1.0], 0.0), [23.0, 0.0, -1.0]);
    let through_corner = (
        ([0.0, 0.0, 1.0], -30f64.to_radians()),
        [
            20.0 * 30f64.to_radians().cos(),
            -5.0 - 20.0 * 30f64.to_radians().sin(),
            -1.0,
        ],
    );
    for (file, base, pose, quiet) in [
        ("half-disc-cut", Part::HalfDisc, upright, true),
        (
            "filleted-cut",
            Part::Filleted,
            (upright.0, [25.3, 0.0, -1.0]),
            true,
        ),
        ("corner-cut", Part::HalfDisc, through_corner, false),
    ] {
        let doc = ProfileDoc::empty_derived("review_10277_b_doc", Tol::witness());
        let (doc, base) = part(doc, base);
        let (doc, tool) = part(doc, Part::Slab);
        let (doc, tool) = posed(doc, base, tool, pose);
        let (doc, cut) = insert(
            doc,
            Node::Subtract {
                from: base.into(),
                tool: tool.into(),
            },
        );
        let ev = run(&doc);
        let cfg = ChecksConfig {
            connectedness: Advisory::Off,
            at_rest: Severity::Off,
            unproven_coincidence: Advisory::Warn,
            unused: Advisory::Off,
        };
        let stop = editor_core::Stop::default();
        let findings = editor_core::run_checks(&doc, &ev, &cfg, &stop, Tol::witness())
            .expect("the checks run")
            .findings;
        let r = read(&ev, "subtract", cut, &findings);
        assert!(r.body.is_some(), "{file}: {:?}", r.refused);
        assert_eq!(
            r.fusions.is_empty() && findings.is_empty(),
            quiet,
            "{file}: {:?} {findings:?}",
            r.fusions
        );
        if let Ok(dir) = std::env::var("REVIEW_10277_DUMP") {
            let text =
                editor_core::persist::save(&doc, Tol::witness()).expect("the document saves");
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(format!("{dir}/{file}.pncad"), text).unwrap();
        }
    }
}
