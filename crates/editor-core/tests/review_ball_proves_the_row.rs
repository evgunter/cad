//! Review probes of the coincidence replay's ball (PR 11302): the door's
//! whole answer over scenes no other row reads, printed so that two
//! trees' answers can be compared (`REVIEW_ANSWERS=<file>`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::blocks::run;
use crate::corpus::quarter_beside_its_turn::{REACH, knob_beside_another, swept_at};
use crate::corpus::{Recorder, placed_in};
use crate::fixture::{len, len2};
use editor_core::{
    BodyRead, Coord, Dimension, DocEdit, Formula, FreeVar, LoopProgram, Node, Operand, Placed,
    ProfileDoc, ProfileProgram, RecipeNodeId, TargetAxis, VarDecl, VarName, coincide,
};
use geom_core::Tol;

/// Every row of `doc`, the operations' then those at rest, each with the
/// door's whole answer.
fn answers(what: &str, doc: &ProfileDoc) -> Vec<String> {
    let ev = run(doc);
    let mut lines = vec![format!("== {what} {:?}", crate::corpus::failures(&ev))];
    for (node, rows, proofs) in crate::coincidence_door::proved_rows(doc, &ev) {
        for (row, proof) in rows.iter().zip(proofs) {
            lines.push(format!(
                "{what} op {} {:?} {:?} {:?} {proof:?}",
                node.0.ordinal(),
                row.relation,
                row.site,
                kinds(&ev, row),
            ));
        }
    }
    let rest = crate::coincidence_door::at_rest_rows(doc, &ev);
    let rows: Vec<_> = rest
        .iter()
        .map(|(node, row)| (*node, std::slice::from_ref(row)))
        .collect();
    let proofs = coincide::prove(
        doc,
        &rows,
        None,
        Tol::witness(),
        &editor_core::Stop::default(),
    )
    .expect("an uncanceled door");
    for ((node, row), proof) in rest.iter().zip(proofs) {
        lines.push(format!(
            "{what} rest {} {:?} {:?} {:?} {:?}",
            node.0.ordinal(),
            row.relation,
            row.site,
            kinds(&ev, row),
            proof[0]
        ));
    }
    lines
}

/// The number of cells; their surfaces are read by the probe build.
fn kinds(_: &editor_core::Evaluation<f64>, row: &editor_core::NamedCoincidence) -> usize {
    row.cells.len()
}

fn name(n: &'static str, d: Dimension) -> Formula {
    Formula::named(VarName::from_static(n), d)
}

/// A block `x` by `y` about `centre`, extruded `deep`, stood in the space
/// `beside` is in, slid by `z` along the space's `z`.
fn block_in(
    r: &mut Recorder,
    beside: &Operand,
    (centre, size): ([f64; 2], [f64; 2]),
    (z, deep): (f64, f64),
) -> RecipeNodeId {
    let profile = r.insert(Node::Profile(ProfileProgram {
        loops: vec![LoopProgram::Rectangle {
            centre: len2(centre),
            width: len(size[0]),
            height: len(size[1]),
        }],
        ids: Vec::new(),
        on: None,
    }));
    let block = r.insert(Node::Extrude {
        profile: profile.into(),
        distance: len(deep),
    });
    let zero = |d| Formula::zero(d);
    placed_in(
        r,
        beside,
        Operand::output(block, 0),
        Placed {
            mates: Vec::new(),
            values: vec![
                (Coord::slide(TargetAxis::X), zero(Dimension::Length)),
                (Coord::slide(TargetAxis::Y), zero(Dimension::Length)),
                (Coord::slide(TargetAxis::Z), len(z)),
                (Coord::Spin(Some(TargetAxis::X)), zero(Dimension::Angle)),
                (Coord::Spin(Some(TargetAxis::Y)), zero(Dimension::Angle)),
                (Coord::Spin(Some(TargetAxis::Z)), zero(Dimension::Angle)),
            ],
        },
    )
}

/// What a socket and the body in it are turned from.
#[derive(Clone, Copy, Debug)]
enum Shape {
    /// A torus's rim, a cone's shoulder and flat ends.
    Knob,
    /// A ball's zone, its centre on the axis.
    Ball,
}

/// **A turned body at rest in the cavity its twin cut from a block**: each
/// of its walls against its cavity, at rest in the world. `own` names the
/// variables that the twin reads of its own.
fn at_rest_in_its_socket(shape: Shape, own: &[&'static str]) -> ProfileDoc {
    use editor_core::{ProgramArcData, ProgramStep, ProgramTarget};
    const VARS: [(&str, &str, f64); 4] = [
        ("reach", "reach2", REACH),
        ("tube", "tube2", 0.2),
        ("neck", "neck2", 0.1),
        ("tall", "tall2", 0.4),
    ];
    let mut r = Recorder::new();
    for (one, two, at) in VARS {
        for n in [one, two] {
            r.push(DocEdit::DeclareVar {
                name: VarName::from_static(n),
                def: VarDecl::Free(FreeVar::continuous(Dimension::Length, at)),
            });
        }
    }
    let zero = || Formula::zero(Dimension::Length);
    let quarter = || Formula::turn_over(4).unwrap();
    let mut turned = |own: &[&'static str]| {
        let read = |n: &str| {
            let (one, two, _) = VARS.into_iter().find(|v| v.0 == n).unwrap();
            name(
                if own.contains(&one) { two } else { one },
                Dimension::Length,
            )
        };
        let to = |p| ProgramStep::LineTo(ProgramTarget::Point(p));
        let arc = |r| {
            ProgramStep::ArcTo(ProgramArcData::Sweep {
                r,
                side: profile::ArcSide::Left,
                angle: quarter(),
            })
        };
        let mut steps = vec![
            ProgramStep::At([zero(), zero()]),
            to([read("reach"), zero()]),
            ProgramStep::Angle(quarter()),
        ];
        match shape {
            Shape::Knob => steps.extend([
                arc(read("tube")),
                to([read("neck"), read("tall")]),
                to([zero(), read("tall")]),
            ]),
            Shape::Ball => steps.push(arc(read("reach"))),
        }
        steps.push(ProgramStep::LineTo(ProgramTarget::Start));
        let profile = r.insert(Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::Chain(steps)],
            ids: Vec::new(),
            on: None,
        }));
        r.insert(crate::fixture::revolve_about(
            profile,
            (0.0, 0.0),
            crate::fixture::along_y(),
            Formula::turn_over(1).unwrap(),
        ))
    };
    let (body, twin) = (turned(&[]), turned(own));
    let tool = Operand::output(twin, 0);
    // The cavity open below, its ceiling a stretch of the block's.
    let block = block_in(&mut r, &tool, ([0.0, 0.4], [2.0, 0.8]), (-1.0, 2.0));
    let cut = r.insert(Node::Subtract {
        from: BodyRead::plain(Operand::output(block, 0)),
        tool: editor_core::Bodies::spelled(vec![BodyRead::plain(tool)]),
    });
    crate::corpus::PlacePart::place_part(&mut r, Operand::output(body, 0));
    crate::corpus::PlacePart::place_part(&mut r, cut);
    r.doc
}

/// Two blocks in one space, each posed by three spins and three slides of
/// named variables, one the other's lengths written the other way about.
fn posed_alike(shared: bool, spins: [f64; 3]) -> ProfileDoc {
    let mut r = Recorder::new();
    for (n, d, at) in [
        ("rx", Dimension::Angle, spins[0]),
        ("ry", Dimension::Angle, spins[1]),
        ("rz", Dimension::Angle, spins[2]),
        ("qx", Dimension::Angle, spins[0]),
        ("sx", Dimension::Length, 0.3),
        ("sy", Dimension::Length, -0.2),
        ("sz", Dimension::Length, 0.7),
        ("h", Dimension::Length, 0.5),
        ("w", Dimension::Length, 1.0),
    ] {
        r.push(DocEdit::DeclareVar {
            name: VarName::from_static(n),
            def: VarDecl::Free(FreeVar::continuous(d, at)),
        });
    }
    let l = |n| name(n, Dimension::Length);
    let a = |n| name(n, Dimension::Angle);
    let mut body = |x: f64, width: Formula| {
        let profile = r.insert(Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::Rectangle {
                centre: len2([x, 0.0]),
                width,
                height: l("w"),
            }],
            ids: Vec::new(),
            on: None,
        }));
        r.insert(Node::Extrude {
            profile: profile.into(),
            distance: l("h"),
        })
    };
    let (one, two) = (body(0.0, l("w")), body(0.25, l("w")));
    let base = block_in_new(&mut r);
    let posed = |spin: &'static str| Placed {
        mates: Vec::new(),
        values: vec![
            (Coord::slide(TargetAxis::X), l("sx")),
            (Coord::slide(TargetAxis::Y), l("sy")),
            (Coord::slide(TargetAxis::Z), l("sz")),
            (Coord::Spin(Some(TargetAxis::X)), a(spin)),
            (Coord::Spin(Some(TargetAxis::Y)), a("ry")),
            (Coord::Spin(Some(TargetAxis::Z)), a("rz")),
        ],
    };
    let first = placed_in(&mut r, &base, Operand::output(one, 0), posed("rx"));
    let second = placed_in(
        &mut r,
        &base,
        Operand::output(two, 0),
        posed(if shared { "rx" } else { "qx" }),
    );
    let whole = r.insert(Node::Union {
        members: editor_core::Bodies::spelled(vec![first.into(), second.into()]),
    });
    crate::corpus::PlacePart::place_part(&mut r, whole);
    r.doc
}

fn block_in_new(r: &mut Recorder) -> Operand {
    let profile = r.insert(Node::Profile(ProfileProgram {
        loops: vec![LoopProgram::Rectangle {
            centre: len2([0.0, 0.0]),
            width: len(1.0),
            height: len(1.0),
        }],
        ids: Vec::new(),
        on: None,
    }));
    let block = r.insert(Node::Extrude {
        profile: profile.into(),
        distance: len(1.0),
    });
    Operand::output(block, 0)
}

/// Writes every scene's answers to `REVIEW_ANSWERS`.
#[test]
#[ignore = "a comparison of two trees: REVIEW_ANSWERS=<file>"]
fn answers_over_the_reviews_scenes() {
    let mut scenes: Vec<(String, ProfileDoc)> = Vec::new();
    let all = ["reach", "tube", "neck", "tall"];
    for bits in 0..16u32 {
        let own: Vec<&'static str> = all
            .iter()
            .enumerate()
            .filter(|(i, _)| bits >> i & 1 == 1)
            .map(|(_, n)| *n)
            .collect();
        scenes.push((format!("knobs{own:?}"), knob_beside_another(&own).doc));
        scenes.push((
            format!("socket{own:?}"),
            at_rest_in_its_socket(Shape::Knob, &own),
        ));
    }
    for ball in ["ball", "reach"] {
        scenes.push((format!("octant {ball}"), swept_at(ball, REACH).0.doc));
    }
    for own in [&[][..], &["reach"]] {
        scenes.push((
            format!("ball socket{own:?}"),
            at_rest_in_its_socket(Shape::Ball, own),
        ));
    }
    for shared in [true, false] {
        for spins in [[0.3, 0.0, 0.0], [0.3, 0.2, 0.0], [0.3, 0.2, 0.7]] {
            scenes.push((
                format!("posed {shared} {spins:?}"),
                posed_alike(shared, spins),
            ));
        }
    }
    let mut out = Vec::new();
    for (what, doc) in &scenes {
        let t = std::time::Instant::now();
        out.extend(answers(what, doc));
        println!("{what}: {:.2} s", t.elapsed().as_secs_f64());
    }
    if let Ok(path) = std::env::var("REVIEW_ANSWERS") {
        std::fs::write(path, out.join("\n")).unwrap();
    }
}

/// Writes every corpus document's answers whose index is `REVIEW_PART`
/// modulo 4 to `REVIEW_ANSWERS`.
#[test]
#[ignore = "a comparison of two trees: REVIEW_ANSWERS=<file> REVIEW_PART=<0..4>"]
fn answers_over_the_corpus() {
    let part: usize = std::env::var("REVIEW_PART").unwrap().parse().unwrap();
    let mut out = Vec::new();
    for (_, cd) in crate::corpus::documents()
        .into_iter()
        .chain(crate::corpus::stage6_beside_the_registry())
        .enumerate()
        .filter(|(i, _)| i % 4 == part)
    {
        let t = std::time::Instant::now();
        out.extend(answers(cd.name, &cd.doc));
        println!("{}: {:.2} s", cd.name, t.elapsed().as_secs_f64());
    }
    std::fs::write(std::env::var("REVIEW_ANSWERS").unwrap(), out.join("\n")).unwrap();
}
