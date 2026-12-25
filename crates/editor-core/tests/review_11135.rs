//! Review probes of PR 11135: round bodies cut on a slant, driven over their
//! radius, the drive's leaves printed.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout)]

use crate::fixture::{desc, insert, len, slid, step};
use crate::m10_3_driver_interval::uniform;
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::{
    Bodies, BodyRead, Dimension, DocEdit, Formula, FreeVar, LoopProgram, Node, Operand, ProfileDoc,
    ProfileProgram, RecipeNodeId, UnitSym, VarName,
};
use geom_core::Tol;

fn doc(half: f64, slope: f64, again: bool) -> ProfileDoc {
    let doc = ProfileDoc::empty_derived("review-11135", Tol::witness());
    let (doc, _) = step(
        doc,
        DocEdit::DeclareVar {
            name: VarName::from_static("r"),
            def: editor_core::VarDecl::Free(FreeVar::Continuous {
                dim: Dimension::Length,
                value: 0.5,
                display_unit: UnitSym::canonical_for(Dimension::Length),
                distribution: Some(uniform(half)),
            }),
        },
    );
    let r = Formula::named(VarName::from_static("r"), Dimension::Length);
    let (doc, p) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::Circle {
                centre: [len(0.0), len(1.0)],
                radius: r,
            }],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, stock) = insert(
        doc,
        Node::Extrude {
            profile: p.into(),
            distance: len(4.0),
            slide: editor_core::straight(),
        },
    );
    let cut = |doc: ProfileDoc, from: RecipeNodeId, at: [f64; 3], loop_: Vec<(f64, f64)>| {
        let (doc, q) = insert(doc, Node::Profile(desc(vec![loop_])));
        let (doc, tool) = insert(
            doc,
            Node::Extrude {
                profile: q.into(),
                distance: len(2.0),
                slide: editor_core::straight(),
            },
        );
        let (doc, placed) = slid(doc, from, tool, at);
        insert(
            doc,
            Node::Subtract {
                from: BodyRead::plain(Operand::Node(from)),
                tool: Bodies::spelled(vec![BodyRead::plain(Operand::Node(placed))]),
            },
        )
    };
    // A notch across the round, its walls slanted.
    let (doc, first) = cut(
        doc,
        stock,
        [0.0, 0.0, 1.0],
        vec![(-2.0, 0.9), (2.0, 0.9 + slope), (2.0, 3.0), (-2.0, 3.0)],
    );
    if !again {
        return doc;
    }
    cut(doc, first, [0.0, 0.0, 3.5], vec![(-2.0, -2.0), (2.0, -2.0), (2.0, 3.0), (-2.0, 3.0)]).0
}

fn driven(what: &str, d: &ProfileDoc) {
    let t = std::time::Instant::now();
    let analyzed = analyzed_box(d, &AnalysisPolicy::default());
    let v = drive(
        d,
        &analyzed,
        &DriveConfig {
            max_leaves: 4,
            ..DriveConfig::default()
        },
        &editor_core::Stop::default(),
        Tol::witness(),
    );
    match v {
        Ok(v) => {
            println!(
                "ROW {what}: certified {} refused {} in {:?}",
                v.certified().len(),
                v.refused().len(),
                t.elapsed()
            );
            for l in v.refused().iter().take(2) {
                let why: String = format!("{:?}", l.reason).chars().take(420).collect();
                println!("ROW    {why}");
            }
        }
        Err(e) => {
            let why: String = format!("{e:?}").chars().take(420).collect();
            println!("ROW {what}: no drive {why}");
        }
    }
}

#[test]
fn notch() {
    driven("notch", &doc(0.01, 0.0, false));
}
#[test]
fn slanted_notch() {
    driven("slanted notch", &doc(0.01, 0.2, false));
}
#[test]
fn cut_twice() {
    driven("cut twice", &doc(0.01, 0.2, true));
}

/// A round or oval bar whose size is a variable, and a block placed inside
/// it: the block's side of the bar's caps is read at a cap's interior point.
fn hollow(shape: &str, half: f64, subtract: bool) -> ProfileDoc {
    let doc = ProfileDoc::empty_derived("review-11135-hollow", Tol::witness());
    let (doc, _) = step(
        doc,
        DocEdit::DeclareVar {
            name: VarName::from_static("r"),
            def: editor_core::VarDecl::Free(FreeVar::Continuous {
                dim: Dimension::Length,
                value: 2.0,
                display_unit: UnitSym::canonical_for(Dimension::Length),
                distribution: Some(uniform(half)),
            }),
        },
    );
    let r = Formula::named(VarName::from_static("r"), Dimension::Length);
    let centre = [len(0.0), len(0.0)];
    let outline = match shape {
        "disc" => LoopProgram::Circle { centre, radius: r },
        "oval" => LoopProgram::Ellipse {
            centre,
            along: [Formula::scalar(1.0).unwrap(), Formula::scalar(0.0).unwrap()],
            a: r,
            b: len(1.5),
        },
        other => panic!("{other}"),
    };
    let (doc, p) = insert(
        doc,
        Node::Profile(ProfileProgram { loops: vec![outline], ids: Vec::new(), on: None }),
    );
    let (doc, stock) = insert(
        doc,
        Node::Extrude { profile: p.into(), distance: len(4.0), slide: editor_core::straight() },
    );
    let (doc, q) = insert(
        doc,
        Node::Profile(desc(vec![vec![(0.1, 0.2), (0.6, 0.2), (0.6, 0.8), (0.1, 0.8)]])),
    );
    let (doc, tool) = insert(
        doc,
        Node::Extrude { profile: q.into(), distance: len(1.0), slide: editor_core::straight() },
    );
    let (doc, placed) = slid(doc, stock, tool, [0.0, 0.0, 1.3]);
    if subtract {
        insert(
            doc,
            Node::Subtract {
                from: BodyRead::plain(Operand::Node(stock)),
                tool: Bodies::spelled(vec![BodyRead::plain(Operand::Node(placed))]),
            },
        )
        .0
    } else {
        insert(
            doc,
            Node::clearance(
                placed,
                stock,
                editor_core::ClearanceBounds::AtLeast(len(0.001)),
            ),
        )
        .0
    }
}

fn hollows(shape: &str, subtract: bool) {
    for half in [1e-10, 1e-6, 1e-4, 1e-2] {
        driven(&format!("{shape} subtract={subtract} half={half:e}"), &hollow(shape, half, subtract));
    }
}
#[test]
fn hollow_disc() {
    hollows("disc", true);
}
#[test]
fn block_in_disc() {
    hollows("disc", false);
}

/// A round post whose radius is a variable, set flush on or in a block or on
/// another post, so that its rim lies on the other's boundary and its disc's
/// interior point is asked for.
fn flush(what: &str, half: f64) -> ProfileDoc {
    let doc = ProfileDoc::empty_derived("review-11135-flush", Tol::witness());
    let (doc, _) = step(
        doc,
        DocEdit::DeclareVar {
            name: VarName::from_static("r"),
            def: editor_core::VarDecl::Free(FreeVar::Continuous {
                dim: Dimension::Length,
                value: 0.7,
                display_unit: UnitSym::canonical_for(Dimension::Length),
                distribution: Some(uniform(half)),
            }),
        },
    );
    let r = || Formula::named(VarName::from_static("r"), Dimension::Length);
    let round = |doc: ProfileDoc, d: f64| {
        let (doc, p) = insert(
            doc,
            Node::Profile(ProfileProgram {
                loops: vec![LoopProgram::Circle { centre: [len(0.0), len(0.0)], radius: r() }],
                ids: Vec::new(),
                on: None,
            }),
        );
        insert(
            doc,
            Node::Extrude { profile: p.into(), distance: len(d), slide: editor_core::straight() },
        )
    };
    let (doc, base) = if what == "stack" {
        round(doc, 1.0)
    } else {
        let square = vec![(-2.0, -1.5), (2.0, -1.5), (2.0, 1.5), (-2.0, 1.5)];
        let (doc, q) = insert(doc, Node::Profile(desc(vec![square])));
        insert(
            doc,
            Node::Extrude { profile: q.into(), distance: len(1.0), slide: editor_core::straight() },
        )
    };
    let (doc, post) = round(doc, if what == "through" { 1.0 } else { 0.5 });
    let lift = match what {
        "stack" | "boss" => 1.0,
        "blind" => 0.5,
        _ => 0.0,
    };
    let (doc, placed) = slid(doc, base, post, [0.0, 0.0, lift]);
    let node = match what {
        "stack" | "boss" => Node::Union {
            members: Bodies::spelled(vec![base.into(), placed.into()]),
        },
        _ => Node::Subtract {
            from: BodyRead::plain(Operand::Node(base)),
            tool: Bodies::spelled(vec![BodyRead::plain(Operand::Node(placed))]),
        },
    };
    insert(doc, node).0
}
fn flushes(what: &str) {
    for half in [1e-10, 1e-6, 1e-4, 1e-2] {
        driven(&format!("{what} half={half:e}"), &flush(what, half));
    }
}
#[test]
fn flush_stack() {
    flushes("stack");
}
#[test]
fn flush_boss() {
    flushes("boss");
}
#[test]
fn flush_blind() {
    flushes("blind");
}
#[test]
fn flush_through() {
    flushes("through");
}
