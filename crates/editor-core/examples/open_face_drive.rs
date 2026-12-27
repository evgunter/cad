//! Review probe of PR 11784 (never merged): documents whose shells are read by
//! a face's point or aim, driven over a box. `OFS_MUTANT=9` is main's reading.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout)]
#![allow(dead_code, unused_imports)]
#[path = "../tests/corpus/mod.rs"]
mod corpus;
#[path = "../tests/fixture/mod.rs"]
mod fixture;

use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::{
    Bodies, Dimension, Distribution, DocEdit, Formula, FreeVar, LoopProgram, Node, ProfileProgram,
    ProgramStep, ProgramTarget, RecipeNodeId, UnitSym, VarDecl, VarName,
};
use fixture::{Recorder, len};
use geom_core::Tol;

fn slides(r: &mut Recorder, at: f64, half: f64) -> Formula {
    let name = VarName::from_static("w");
    r.push(DocEdit::DeclareVar {
        name: name.clone(),
        def: VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: at,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(Distribution::Uniform { lo: -half, hi: half }),
        }),
    });
    Formula::named(name, Dimension::Length)
}

fn solid(r: &mut Recorder, outline: LoopProgram<Formula>, by: Formula, at: [f64; 3]) -> RecipeNodeId {
    let profile = r.insert(Node::Profile(ProfileProgram {
        loops: vec![outline.into()],
        ids: Vec::new(),
        on: None,
    }));
    let solid = r.insert(Node::Extrude {
        profile: profile.into(),
        distance: by,
        slide: editor_core::straight(),
    });
    r.in_world_by(solid, fixture::turned_to(at, &[]))
}

/// Three points of a circle of radius 2, joined by arcs that bulge outward.
fn half_ellipse() -> LoopProgram<Formula> {
    let at = |k: usize| {
        let turn = std::f64::consts::TAU * k as f64 / 3.0 + 0.1;
        [len(2.0 * turn.cos()), len(2.0 * turn.sin())]
    };
    let mut steps = vec![ProgramStep::Start(at(0))];
    for k in 1..=3 {
        let target = if k == 3 { ProgramTarget::Start } else { ProgramTarget::Point(at(k)) };
        let b = editor_core::test_support::scl(0.5);
        steps.push(ProgramStep::ArcTo(editor_core::ProgramArcData::Bulge { target, b }));
    }
    LoopProgram::Chain(steps)
}

/// A slanted rod of radius 1 through the block's middle.
fn rod(r: &mut Recorder) -> RecipeNodeId {
    let profile = r.insert(Node::Profile(ProfileProgram {
        loops: vec![LoopProgram::Circle { centre: [len(0.0), len(0.0)], radius: len(1.0) }.into()],
        ids: Vec::new(),
        on: None,
    }));
    let rod = r.insert(Node::Extrude {
        profile: profile.into(),
        distance: len(9.0),
        slide: editor_core::straight(),
    });
    let turn = (editor_core::TargetAxis::X, Formula::turn_over(12).unwrap());
    r.in_world_by(rod, fixture::turned_to([0.0, 1.5, -3.0], &[turn]))
}

fn square(side: f64) -> LoopProgram<Formula> {
    let s = side;
    LoopProgram::polygon(vec![(-s, -s), (s, -s), (s, s), (-s, s)]).unwrap()
}

fn document(which: &str, half: f64) -> Recorder {
    let mut r = Recorder::new();
    match which {
        "half" => {
            let by = slides(&mut r, 1.0, half);
            solid(&mut r, half_ellipse(), by, [0.0; 3]);
        }
        "cavity" => {
            let by = slides(&mut r, 1.0, half);
            let block = solid(&mut r, square(4.0), len(4.0), [0.0; 3]);
            let hole = solid(&mut r, half_ellipse(), by, [0.0, 0.0, 1.0]);
            r.insert(Node::Subtract {
                from: block.into(),
                tool: Bodies::spelled(vec![hole.into()]),
            });
        }
        // A slanted hole refilled by the rod it was cut with; and that rod alone.
        "oblique" | "slug" => {
            let by = slides(&mut r, 1.0, half);
            let block = solid(&mut r, square(4.0), by, [0.0; 3]);
            let one = rod(&mut r);
            let slug = r.insert(Node::Intersect {
                members: Bodies::spelled(vec![one.into(), block.into()]),
            });
            if which == "oblique" {
                let cut = r.insert(Node::Subtract {
                    from: block.into(),
                    tool: Bodies::spelled(vec![one.into()]),
                });
                r.insert(Node::Union {
                    members: Bodies::spelled(vec![cut.into(), slug.into()]),
                });
            }
        }
        // A plug flush at both ends of its hole; and in a pocket.
        "plug" | "pocket" => {
            let by = slides(&mut r, 1.0, half);
            let block = solid(&mut r, square(4.0), by.clone(), [0.0; 3]);
            let pocket = which == "pocket";
            let (deep, from) = if pocket { (len(3.0), 0.5) } else { (len(3.0), -1.0) };
            let hole = solid(&mut r, half_ellipse(), deep, [0.0, 0.0, from]);
            let cut = r.insert(Node::Subtract {
                from: block.into(),
                tool: Bodies::spelled(vec![hole.into()]),
            });
            let high = if pocket {
                let by = by.clone();
                Formula::sub(by, len(0.5)).unwrap()
            } else {
                by
            };
            let plug = solid(&mut r, half_ellipse(), high, [0.0, 0.0, if pocket { 0.5 } else { 0.0 }]);
            r.insert(Node::Union {
                members: Bodies::spelled(vec![cut.into(), plug.into()]),
            });
        }
        other => panic!("no document {other}"),
    }
    r
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let half: f64 = args[2].parse().unwrap();
    let r = document(&args[1], half);
    let config = DriveConfig {
        max_depth: 1,
        max_leaves: 2,
        ..DriveConfig::default()
    };
    eprintln!("BUILT");
    let start = std::time::Instant::now();
    let v = drive(
        &r.doc,
        &analyzed_box(&r.doc, &AnalysisPolicy::default()),
        &config,
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("the drive runs");
    let took = start.elapsed();
    let mut why: Vec<String> = v.refused().iter().map(|l| format!("{:.300?}", l.reason)).collect();
    why.sort();
    why.dedup();
    println!("{} {half}: {:?} in {took:?}; {:.900?}", args[1], v.receipt(), why);
}
