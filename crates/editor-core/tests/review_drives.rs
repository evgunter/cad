//! **Drives of a turned part whose side is a spindle sheet**: a barrel's arc
//! short of the axis, whose circle runs on past it, so each apex stands off the
//! face and is read through the sheet's chart.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    dead_code,
    unused
)]

mod blocks;
mod corpus;
mod fixture;
mod wire;

use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::{
    Bodies, BodyRead, Coord, Dimension, Distribution, DocEdit, Formula, FreeVar, LoopEntry,
    LoopProgram, Node, Operand, Placed, ProfileDoc, ProfileProgram, ProgramArcData, ProgramStep,
    ProgramTarget, Stop, TargetAxis, UnitSym, VarDecl, VarName,
};
use geom_core::Tol;

use crate::corpus::{PlacePart, placed_in, revolved};
use crate::fixture::{Recorder, len, len2, scl};

fn free(r: &mut Recorder, name: &'static str, value: f64, within: f64) -> Formula {
    let name = VarName::from_static(name);
    r.push(DocEdit::DeclareVar {
        name: name.clone(),
        def: VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(Distribution::Uniform {
                lo: -within,
                hi: within,
            }),
        }),
    });
    Formula::named(name, Dimension::Length)
}

/// The barrel's steps: its foot's radius, its top's, its height, its arc's
/// bulge.
fn barrel(foot: Formula, top: Formula, bulge: f64) -> Vec<ProgramStep<Formula>> {
    vec![
        ProgramStep::Start(len2([0.0, 0.0])),
        ProgramStep::LineTo(ProgramTarget::Point([foot, len(0.0)])),
        ProgramStep::ArcTo(ProgramArcData::Bulge {
            target: ProgramTarget::Point([top, len(0.6)]),
            b: scl(bulge),
        }),
        ProgramStep::LineTo(ProgramTarget::Point(len2([0.0, 0.6]))),
        ProgramStep::LineTo(ProgramTarget::Start),
    ]
}

/// The barrel alone, its top's radius over a box.
fn turned(bulge: f64, within: f64) -> ProfileDoc {
    let mut r = Recorder::new();
    let top = free(&mut r, "p", 0.3, within);
    let part = revolved(&mut r, barrel(len(0.4), top, bulge)).body();
    r.place_part(part);
    r.doc
}

/// The barrel sunk in a block's top, at a height over a box.
fn sunk(op: usize, bulge: f64, within: f64) -> ProfileDoc {
    let mut r = Recorder::new();
    let height = free(&mut r, "p", 0.7, within);
    let profile = r.insert(Node::Profile(ProfileProgram {
        loops: vec![LoopEntry::Drawn(
            LoopProgram::polygon([(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)]).unwrap(),
        )],
        ids: Vec::new(),
        on: None,
    }));
    let block: Operand = r
        .insert(Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        })
        .into();
    let part = revolved(&mut r, barrel(len(0.4), len(0.3), bulge)).body();
    let at = Placed {
        mates: Vec::new(),
        values: [
            (Coord::slide(TargetAxis::X), len(1.0)),
            (Coord::slide(TargetAxis::Y), len(0.9)),
            (Coord::slide(TargetAxis::Z), height),
            (
                Coord::Spin(Some(TargetAxis::X)),
                Formula::turn_over(4).unwrap(),
            ),
            (
                Coord::Spin(Some(TargetAxis::Y)),
                Formula::zero(Dimension::Angle),
            ),
            (
                Coord::Spin(Some(TargetAxis::Z)),
                Formula::zero(Dimension::Angle),
            ),
        ]
        .into_iter()
        .collect(),
    };
    let part = placed_in(&mut r, &block, part, at);
    let both = || Bodies::spelled(vec![BodyRead::plain(block.clone()), part.into()]);
    let whole = match op {
        0 => r.insert(Node::Subtract {
            from: BodyRead::plain(block.clone()),
            tool: part.into(),
        }),
        1 => r.insert(Node::Intersect { members: both() }),
        _ => r.insert(Node::Union { members: both() }),
    };
    r.place_part(whole);
    r.doc
}

fn run(name: &str, doc: &ProfileDoc) {
    let config = DriveConfig {
        max_leaves: 6,
        max_depth: 4,
        ..DriveConfig::default()
    };
    let analyzed = analyzed_box(doc, &AnalysisPolicy::default());
    let start = std::time::Instant::now();
    match drive(doc, &analyzed, &config, &Stop::default(), Tol::witness()) {
        Ok(v) => {
            eprintln!("DRIVE {name}: {:?} in {:?}", v.receipt(), start.elapsed());
            for leaf in v.refused().iter().take(2) {
                let said = format!("{leaf:?}");
                eprintln!("  refused {}", said.chars().take(700).collect::<String>());
            }
        }
        Err(e) => eprintln!(
            "DRIVE {name}: refused {}",
            format!("{e:?}").chars().take(900).collect::<String>()
        ),
    }
}

#[test]
fn review_turned_barrels() {
    for bulge in [0.1, 0.25, -0.1] {
        for within in [1e-9, 1e-6, 1e-4] {
            run(
                &format!("turned {bulge} ±{within:e}"),
                &turned(bulge, within),
            );
        }
    }
}

#[test]
fn review_sunk_barrels() {
    for op in 0..3 {
        for within in [1e-8, 1e-6] {
            run(
                &format!("sunk op {op} ±{within:e}"),
                &sunk(op, 0.25, within),
            );
        }
    }
}

/// A barrel on a long shaft, whose shaft's end alone goes into a block's top,
/// the barrel's own spindle face clear of the block. Its foot is up.
fn shafted(op: usize, bulge: f64, within: f64) -> ProfileDoc {
    leaning(op, bulge, within, false)
}

/// [`shafted`], over the block's height or, `turned`, over the radius at the
/// barrel's far end.
fn leaning(op: usize, bulge: f64, within: f64, turned: bool) -> ProfileDoc {
    let mut r = Recorder::new();
    let p = free(&mut r, "p", if turned { 0.3 } else { 0.7 }, within);
    let (height, end) = if turned { (len(0.7), p) } else { (p, len(0.3)) };
    let profile = r.insert(Node::Profile(ProfileProgram {
        loops: vec![LoopEntry::Drawn(
            LoopProgram::polygon([(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)]).unwrap(),
        )],
        ids: Vec::new(),
        on: None,
    }));
    let block: Operand = r
        .insert(Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        })
        .into();
    let steps = vec![
        ProgramStep::Start(len2([0.0, 0.0])),
        ProgramStep::LineTo(ProgramTarget::Point(len2([0.2, 0.0]))),
        ProgramStep::LineTo(ProgramTarget::Point(len2([0.2, 1.0]))),
        ProgramStep::ArcTo(ProgramArcData::Bulge {
            target: ProgramTarget::Point([end, len(1.6)]),
            b: scl(bulge),
        }),
        ProgramStep::LineTo(ProgramTarget::Point(len2([0.0, 1.6]))),
        ProgramStep::LineTo(ProgramTarget::Start),
    ];
    let part = revolved(&mut r, steps).body();
    let at = Placed {
        mates: Vec::new(),
        values: [
            (Coord::slide(TargetAxis::X), len(1.0)),
            (Coord::slide(TargetAxis::Y), len(0.9)),
            (Coord::slide(TargetAxis::Z), height),
            (
                Coord::Spin(Some(TargetAxis::X)),
                Formula::turn_over(4).unwrap(),
            ),
            (
                Coord::Spin(Some(TargetAxis::Y)),
                Formula::zero(Dimension::Angle),
            ),
            (
                Coord::Spin(Some(TargetAxis::Z)),
                Formula::zero(Dimension::Angle),
            ),
        ]
        .into_iter()
        .collect(),
    };
    let part = placed_in(&mut r, &block, part, at);
    let both = || Bodies::spelled(vec![BodyRead::plain(block.clone()), part.into()]);
    let whole = match op {
        0 => r.insert(Node::Subtract {
            from: BodyRead::plain(block.clone()),
            tool: part.into(),
        }),
        1 => r.insert(Node::Subtract {
            from: BodyRead::plain(part),
            tool: block.clone().into(),
        }),
        _ => r.insert(Node::Union { members: both() }),
    };
    r.place_part(whole);
    r.doc
}

#[test]
fn review_shafted_barrels() {
    for bulge in [0.25, 0.1] {
        for op in 0..3 {
            for within in [1e-7, 1e-5] {
                run(
                    &format!("shafted {bulge} op {op} ±{within:e}"),
                    &shafted(op, bulge, within),
                );
            }
        }
    }
}

#[test]
fn review_shafted_barrels_wide() {
    for (turned, within) in [
        (false, 1e-2),
        (false, 1e-1),
        (true, 1e-9),
        (true, 1e-6),
        (true, 1e-3),
    ] {
        for op in [0, 1] {
            let doc = leaning(op, 0.1, within, turned);
            run(&format!("wide {turned} op {op} ±{within:e}"), &doc);
        }
    }
}
