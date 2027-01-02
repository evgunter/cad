//! Throwaway probes of a thread's size in the window. They print.
use super::*;
use crate::sizes::{LengthEntry, SizeTo};
use pncad::document::{DocEdit, FreeVar, ThreadName, ThreadRow, ThreadTable, VarDecl};
use pncad::quantity::{MM, WrittenLength};
use std::panic::{AssertUnwindSafe, catch_unwind};

fn row(n: &str) -> ThreadSize<Formula> {
    ThreadSize::Row(ThreadName::new(n).unwrap())
}
fn docd(defs: Vec<(&str, VarDecl)>) -> Doc<ProfileProgram> {
    let tol = Tol::witness();
    let mut doc = Doc::<ProfileProgram>::empty_derived("sizes-probes", tol);
    for (name, def) in defs {
        doc = doc
            .apply(
                &DocEdit::DeclareVar {
                    name: VarName::new(name).unwrap(),
                    def,
                },
                tol,
            )
            .unwrap_or_else(|e| panic!("{name}: {e:?}"))
            .doc;
    }
    doc
}
fn on(doc: Doc<ProfileProgram>) -> Driver {
    let mut d = started(Vec::new());
    let seam = Box::new(crate::evalseam::InlineEvaluator::new());
    d.app.session = DocSession::new(doc, Tol::witness(), seam);
    d.app.session.set_notation(Notation {
        length: MM,
        ..Notation::DEFAULT
    });
    d.settle().unwrap();
    d
}
fn pane(d: &Driver) -> String {
    let all = d.dump();
    let at = all.find("Variables").unwrap_or(0);
    all[at..]
        .lines()
        .map(|l| l.splitn(3, ' ').nth(2).unwrap_or(l))
        .collect::<Vec<_>>()
        .join(" | ")
}
fn var(d: &Driver, n: &str) -> pncad::document::VarId {
    d.session().committed_doc().var_named(n).unwrap()
}
fn op(d: &mut Driver, op: SessionOp) -> String {
    let r = catch_unwind(AssertUnwindSafe(|| {
        let out = d.app.session.perform(op);
        out.refusal
            .map(|w| (w.keeps_text(), crate::shown(&w).to_string()))
    }));
    match r {
        Ok(None) => "taken".into(),
        Ok(Some((k, w))) => format!("REFUSED keeps={k}: {w}"),
        Err(_) => "PANIC".into(),
    }
}
fn inch() -> ThreadTable {
    let unit = pncad::quantity::IN;
    let r = |n: &str, d: f64, p: f64| ThreadRow {
        name: ThreadName::new(n).unwrap(),
        diameter: WrittenLength::in_unit(d, unit),
        pitch: WrittenLength::in_unit(p, unit),
    };
    ThreadTable::new(
        "inches",
        vec![
            r("1/4-20", 0.25, 1.0 / 20.0),
            r("1/2-13", 0.5, 1.0 / 13.0),
            r("M6", 0.3, 0.1),
        ],
    )
    .unwrap()
}
fn coarse() -> VarDecl {
    VarDecl::Threads(ThreadTable::iso_metric_coarse())
}
fn size(t: &str, s: ThreadSize<Formula>) -> VarDecl {
    VarDecl::size(VarName::new(t).unwrap(), s)
}
fn mm(x: f64) -> Formula {
    Formula::length_in(x, MM).unwrap()
}

/// The whole walk from an empty document, by mouse and by keyboard.
#[test]
fn probe_walk() {
    let mut d = started(Vec::new());
    println!("empty: {}", pane(&d));
    click(&mut d, NEW_SIZE);
    println!("form focus {:?}: {}", d.focused(), pane(&d));
    d.type_text("screw").unwrap();
    d.key(egui::Key::Enter, egui::Modifiers::NONE).unwrap();
    println!("enter with no size: focus {:?}: {}", d.focused(), pane(&d));
    for k in 0..6 {
        d.key(egui::Key::Tab, egui::Modifiers::NONE).unwrap();
        println!("tab {k}: {:?}", d.focused());
    }
    click(&mut d, "size");
    println!(
        "list: {}",
        d.dump()
            .lines()
            .filter(|l| l.contains("iameter") || l.contains("coarse"))
            .collect::<Vec<_>>()
            .join(" | ")
    );
    click(&mut d, "M6: diameter 6 mm, pitch 1 mm");
    println!("picked: focus {:?} {}", d.focused(), pane(&d));
    click(&mut d, NEW_SIZE_COMMIT);
    println!("made: focus {:?} {}", d.focused(), pane(&d));
    click(&mut d, "M6");
    println!(
        "choices: {}",
        d.dump()
            .lines()
            .filter(|l| l.contains("iameter") || l.contains("written"))
            .map(|l| l.to_owned())
            .collect::<Vec<_>>()
            .join(" | ")
    );
    click(&mut d, WRITTEN_OUT);
    println!("written: focus {:?} {}", d.focused(), pane(&d));
    click(&mut d, "screw =");
    println!(
        "selected: {}",
        d.dump()
            .lines()
            .filter(|l| l.contains("screw")
                || l.contains("Delete")
                || l.contains("row")
                || l.contains("Rename")
                || l.contains("name"))
            .collect::<Vec<_>>()
            .join(" | ")
    );
    click(&mut d, "threads = 23 threads, M1.6 to M24");
    println!(
        "table selected: {}",
        d.dump()
            .lines()
            .filter(|l| l.contains("thread") || l.contains("Delete") || l.contains("name"))
            .collect::<Vec<_>>()
            .join(" | ")
    );
}

/// Texts and numbers at a written length.
#[test]
fn probe_entries() {
    for text in [
        "0",
        "0 mm",
        "-1",
        "-1 mm",
        "1/0",
        "1 mm / 0",
        "0.05 in",
        "screw.pitch",
        "screw.diameter",
        "other.pitch",
        "w",
        "w * 2",
        "nope",
        "nope.pitch",
        "other",
        "threads",
        "1 deg",
        "3",
        "1e400",
        "",
        "   ",
        "other.size",
        "1 mm +",
        "n",
        "0.1",
        "1e-12",
        "1/0 mm",
    ] {
        let mut d = on(docd(vec![
            ("threads", coarse()),
            (
                "w",
                VarDecl::Free(FreeVar::continuous(Dimension::Length, 2e-3)),
            ),
            ("other", size("threads", row("M8"))),
            ("n", VarDecl::Free(FreeVar::Count { value: 3 })),
            (
                "screw",
                size(
                    "threads",
                    ThreadSize::Written {
                        diameter: mm(6.0),
                        pitch: mm(1.0),
                    },
                ),
            ),
        ]));
        let v = var(&d, "screw");
        let fields = d.screen().iter().filter(|r| r.text == "1 mm").count();
        let r = catch_unwind(AssertUnwindSafe(|| {
            d.click("1 mm", 0).unwrap();
            d.settle().unwrap();
            // replaces the text
            d.type_text(text).unwrap();
            d.key(egui::Key::Enter, egui::Modifiers::NONE).unwrap();
            d.settle().unwrap();
        }));
        if r.is_err() {
            println!("{text:?}: PANIC");
            continue;
        }
        let doc = d.session().committed_doc().clone();
        let stands = d
            .app
            .drafts
            .standing(&crate::drafts::EntryField::SizeLength {
                var: v,
                which: ThreadLength::Pitch,
            })
            .map(str::to_owned);
        let read = doc
            .parse_formula("screw.pitch")
            .ok()
            .map(|f| {
                format!(
                    "{:?}",
                    crate::props::formula_reading(&doc, &f, Dimension::Length)
                )
            })
            .unwrap_or_default();
        println!(
            "{text:?} ({fields}): stands {stands:?} vars {} reads {} :: {}",
            doc.vars().len(),
            read.chars().take(150).collect::<String>(),
            pane(&d).chars().take(600).collect::<String>()
        );
    }
}

/// Written out: digits, units, the way back, and what is lost.
#[test]
fn probe_out_and_back() {
    let mut d = on(docd(vec![
        ("inches", VarDecl::Threads(inch())),
        ("bolt", size("inches", row("1/2-13"))),
        ("twin", size("inches", row("M6"))),
    ]));
    println!("inch: {}", pane(&d));
    let v = var(&d, "bolt");
    let before = reads(&d, "bolt.pitch");
    println!(
        "{}",
        op(
            &mut d,
            SessionOp::SetThreadSize {
                var: v,
                to: SizeTo::WrittenOut
            }
        )
    );
    d.settle().unwrap();
    println!(
        "bits kept {} {} doc {}",
        reads(&d, "bolt.pitch").to_bits() == before.to_bits(),
        before,
        pane(&d)
    );
    println!(
        "number: {}",
        op(
            &mut d,
            SessionOp::SetThreadSize {
                var: v,
                to: SizeTo::Length {
                    which: ThreadLength::Pitch,
                    by: LengthEntry::Text("2 mm".into())
                }
            }
        )
    );
    println!(
        "name: {}",
        op(
            &mut d,
            SessionOp::SetThreadSize {
                var: v,
                to: SizeTo::Length {
                    which: ThreadLength::Diameter,
                    by: LengthEntry::Text("twin.diameter * 2".into())
                }
            }
        )
    );
    d.settle().unwrap();
    println!("{}", pane(&d));
    println!(
        "number over formula: {}",
        op(
            &mut d,
            SessionOp::SetThreadSize {
                var: v,
                to: SizeTo::Length {
                    which: ThreadLength::Diameter,
                    by: LengthEntry::Number(0.01)
                }
            }
        )
    );
    println!(
        "negative number: {}",
        op(
            &mut d,
            SessionOp::SetThreadSize {
                var: v,
                to: SizeTo::Length {
                    which: ThreadLength::Diameter,
                    by: LengthEntry::Number(-0.01)
                }
            }
        )
    );
    println!(
        "nan: {}",
        op(
            &mut d,
            SessionOp::SetThreadSize {
                var: v,
                to: SizeTo::Length {
                    which: ThreadLength::Diameter,
                    by: LengthEntry::Number(f64::NAN)
                }
            }
        )
    );
    d.settle().unwrap();
    println!("after negative: {}", pane(&d));
    println!(
        "row: {}",
        op(
            &mut d,
            SessionOp::SetThreadSize {
                var: v,
                to: SizeTo::Row(ThreadName::new("1/4-20").unwrap())
            }
        )
    );
    println!(
        "no such row: {}",
        op(
            &mut d,
            SessionOp::SetThreadSize {
                var: v,
                to: SizeTo::Row(ThreadName::new("M99").unwrap())
            }
        )
    );
    println!(
        "length over a row: {}",
        op(
            &mut d,
            SessionOp::SetThreadSize {
                var: v,
                to: SizeTo::Length {
                    which: ThreadLength::Diameter,
                    by: LengthEntry::Text("3 mm".into())
                }
            }
        )
    );
    d.settle().unwrap();
    println!(
        "vars {} {}",
        d.session().committed_doc().vars().len(),
        pane(&d)
    );
}

/// A named variable and a shared one behind a length.
#[test]
fn probe_named_length() {
    let mut d = on(docd(vec![
        ("threads", coarse()),
        (
            "w",
            VarDecl::Free(FreeVar::continuous(Dimension::Length, 2e-3)),
        ),
        ("screw", size("threads", row("M6"))),
    ]));
    let v = var(&d, "screw");
    op(
        &mut d,
        SessionOp::SetThreadSize {
            var: v,
            to: SizeTo::Length {
                which: ThreadLength::Pitch,
                by: LengthEntry::Text("w".into()),
            },
        },
    );
    d.settle().unwrap();
    println!("reads w: {}", pane(&d));
    println!(
        "number over w: {}",
        op(
            &mut d,
            SessionOp::SetThreadSize {
                var: v,
                to: SizeTo::Length {
                    which: ThreadLength::Pitch,
                    by: LengthEntry::Number(3e-3)
                }
            }
        )
    );
    println!("w {} pitch {}", reads(&d, "w"), reads(&d, "screw.pitch"));
}

/// The table deleted, renamed, redefined under a size.
#[test]
fn probe_tables() {
    let base = || {
        docd(vec![
            ("threads", coarse()),
            ("screw", size("threads", row("M6"))),
            (
                "fine",
                size(
                    "threads",
                    ThreadSize::Written {
                        diameter: mm(6.0),
                        pitch: mm(0.75),
                    },
                ),
            ),
        ])
    };
    let mut d = on(base());
    let t = var(&d, "threads");
    println!(
        "delete table: {}",
        op(&mut d, SessionOp::DeleteVar { var: t })
    );
    d.settle().unwrap();
    println!("after: {}", pane(&d));
    let n = d.session().committed_doc().var_named("screw");
    println!("screw there {n:?}");
    if let Some(v) = n {
        println!(
            "row M8: {}",
            op(
                &mut d,
                SessionOp::SetThreadSize {
                    var: v,
                    to: SizeTo::Row(ThreadName::new("M8").unwrap())
                }
            )
        );
        println!(
            "out: {}",
            op(
                &mut d,
                SessionOp::SetThreadSize {
                    var: v,
                    to: SizeTo::WrittenOut
                }
            )
        );
        println!(
            "length: {}",
            op(
                &mut d,
                SessionOp::SetThreadSize {
                    var: v,
                    to: SizeTo::Length {
                        which: ThreadLength::Pitch,
                        by: LengthEntry::Text("1 mm".into())
                    }
                }
            )
        );
        let f = var(&d, "fine");
        println!(
            "fine length: {}",
            op(
                &mut d,
                SessionOp::SetThreadSize {
                    var: f,
                    to: SizeTo::Length {
                        which: ThreadLength::Pitch,
                        by: LengthEntry::Text("1 mm + 1 mm".into())
                    }
                }
            )
        );
        d.settle().unwrap();
        println!(
            "list: {:?}",
            crate::sizes::tables_offered(d.session().committed_doc()).len()
        );
    }
    let mut d = on(base());
    println!(
        "rename: {}",
        op(
            &mut d,
            SessionOp::RenameVar {
                var: t,
                name: Some(VarName::from_static("iso"))
            }
        )
    );
    d.settle().unwrap();
    println!("renamed: {}", pane(&d));
    println!(
        "unname: {}",
        op(&mut d, SessionOp::RenameVar { var: t, name: None })
    );
    d.settle().unwrap();
    println!("unnamed: {}", pane(&d));
    // Redefined without M6.
    let small = ThreadTable::new(
        "mine",
        vec![ThreadRow {
            name: ThreadName::new("M8").unwrap(),
            diameter: WrittenLength::in_unit(8.0, MM),
            pitch: WrittenLength::in_unit(1.0, MM),
        }],
    )
    .unwrap();
    let doc = base()
        .apply(
            &DocEdit::DefineVar {
                var: t.into(),
                def: VarDecl::Threads(small),
                fresh: Vec::new(),
            },
            Tol::witness(),
        )
        .unwrap()
        .doc;
    let mut d = on(doc);
    println!("lacks M6: {}", pane(&d));
    click(&mut d, "M6");
    d.hover(WRITTEN_OUT, 0).unwrap();
    println!(
        "choices: {}",
        d.dump()
            .lines()
            .filter(|l| l.contains("M8") || l.contains("written") || l.contains("does not"))
            .collect::<Vec<_>>()
            .join(" | ")
    );
    // Two tables with the same names.
    let mut d = on(docd(vec![
        ("threads", coarse()),
        ("inches", VarDecl::Threads(inch())),
    ]));
    click(&mut d, NEW_SIZE);
    d.type_text("s").unwrap();
    click(&mut d, "size");
    println!(
        "two tables: {}",
        d.dump()
            .lines()
            .filter(|l| l.contains("M6:")
                || l.contains("threads")
                || l.contains("inches")
                || l.contains("1/2"))
            .collect::<Vec<_>>()
            .join(" | ")
    );
    d.click("M6: diameter 0.3 in, pitch 0.1 in", 0)
        .map_err(|e| println!("not clickable {e}"))
        .ok();
    d.settle().unwrap();
    println!("picked: {}", pane(&d));
}

/// Names: taken, not allowed, `threads` itself.
#[test]
fn probe_names() {
    for name in [
        "threads", "threads2", "2x", "a b", "mm", "pi", "screw", "  ok  ", "diameter",
    ] {
        let mut d = on(docd(vec![(
            "screw",
            VarDecl::Free(FreeVar::continuous(Dimension::Length, 1e-3)),
        )]));
        click(&mut d, NEW_SIZE);
        d.type_text(name).unwrap();
        click(&mut d, "size");
        click(&mut d, "M6: diameter 6 mm, pitch 1 mm");
        let steps = d.session().history().len();
        let _ = d.click(NEW_SIZE_COMMIT, 0);
        d.settle().unwrap();
        let doc = d.session().committed_doc();
        println!(
            "{name:?}: steps {} vars {:?} :: {}",
            d.session().history().len() - steps,
            doc.var_ids()
                .iter()
                .map(|v| crate::nodes::spelled_var(&doc.spoken_var(*v)))
                .collect::<Vec<_>>(),
            pane(&d).chars().take(260).collect::<String>()
        );
    }
    // `threads` is a length.
    let mut d = on(docd(vec![(
        "threads",
        VarDecl::Free(FreeVar::continuous(Dimension::Length, 1e-3)),
    )]));
    println!("{}", op(&mut d, sized("M6")));
    println!("{}", pane(&d));
}

/// Every door that takes a variable, over a table and a size.
#[test]
fn probe_doors() {
    for (name, n) in [
        ("threads", "threads"),
        ("size", "screw"),
        ("written", "fine"),
    ] {
        let make = || {
            on(docd(vec![
                ("threads", coarse()),
                ("screw", size("threads", row("M6"))),
                (
                    "fine",
                    size(
                        "threads",
                        ThreadSize::Written {
                            diameter: mm(6.0),
                            pitch: mm(0.75),
                        },
                    ),
                ),
            ]))
        };
        let mut d = make();
        let v = var(&d, n);
        let screw_var = var(&d, "screw");
        println!(
            "{name} set value: {}",
            op(
                &mut d,
                SessionOp::SetVariable {
                    var: v,
                    value: crate::props::SlotValue::Continuous(1e-3)
                }
            )
        );
        let mut d = make();
        println!(
            "{name} set text: {}",
            op(
                &mut d,
                SessionOp::SetVariableText {
                    var: v,
                    text: "3 mm".into()
                }
            )
        );
        println!(
            "{name} set unit: {}",
            op(
                &mut d,
                SessionOp::SetVariableUnit {
                    var: v,
                    unit: MM.def()
                }
            )
        );
        println!(
            "{name} row: {}",
            op(
                &mut d,
                SessionOp::SetThreadSize {
                    var: v,
                    to: SizeTo::WrittenOut
                }
            )
        );
        let mut d = make();
        println!(
            "{name} begin: {}",
            op(&mut d, SessionOp::BeginVariableGesture { var: v })
        );
        println!(
            "{name} set size in the middle: {}",
            op(
                &mut d,
                SessionOp::SetThreadSize {
                    var: screw_var,
                    to: SizeTo::Row(ThreadName::new("M8").unwrap())
                }
            )
        );
        println!(
            "{name} declare in the middle: {}",
            op(
                &mut d,
                SessionOp::DeclareThreadSize {
                    name: VarName::from_static("q"),
                    table: None,
                    row: ThreadName::new("M8").unwrap()
                }
            )
        );
        println!("{name} undo in the middle: {}", op(&mut d, SessionOp::Undo));
        println!(
            "{name} preview: {}",
            op(
                &mut d,
                SessionOp::PreviewVariableGesture {
                    var: v,
                    value: 2e-3
                }
            )
        );
        println!(
            "{name} commit: {}",
            op(&mut d, SessionOp::CommitVariableGesture { var: v })
        );
        println!(
            "{name} set after: {}",
            op(
                &mut d,
                SessionOp::SetThreadSize {
                    var: screw_var,
                    to: SizeTo::Row(ThreadName::new("M8").unwrap())
                }
            )
        );
    }
    let mut d = on(docd(vec![("threads", coarse())]));
    println!(
        "declare M99: {} vars {}",
        op(
            &mut d,
            SessionOp::DeclareThreadSize {
                name: VarName::from_static("q"),
                table: None,
                row: ThreadName::new("M99").unwrap()
            }
        ),
        d.session().committed_doc().vars().len()
    );
}

/// Typing in the middle of things: undo with a refused text standing, a row
/// chosen over one, and both forms open.
#[test]
fn probe_middle() {
    let mut d = started(vec![sized("M6")]);
    click(&mut d, "M6");
    click(&mut d, WRITTEN_OUT);
    click(&mut d, "1 mm");
    type_in(&mut d, "5 deg");
    println!("standing: {}", pane(&d));
    d.app.perform_batch(vec![SessionOp::Undo]);
    d.settle().unwrap();
    println!(
        "undone under it: {} leaves {:?}",
        pane(&d),
        d.app
            .drafts
            .standing(&crate::drafts::EntryField::SizeLength {
                var: super::probes::var(&d, "screw"),
                which: ThreadLength::Pitch
            })
    );
    click(&mut d, "M6");
    click(&mut d, WRITTEN_OUT);
    println!("written out again: {}", pane(&d));
    click(&mut d, NEW_VARIABLE_T);
    click(&mut d, NEW_SIZE);
    println!("both forms: {}", pane(&d));
    // A drag of a written number, and Escape out of it.
    let mut d = started(vec![sized("M6")]);
    click(&mut d, "M6");
    click(&mut d, WRITTEN_OUT);
    click(&mut d, "1 mm");
    type_in(&mut d, "5 deg");
    d.click("5 deg", 0).unwrap();
    d.key(egui::Key::Escape, egui::Modifiers::NONE).unwrap();
    d.settle().unwrap();
    println!("escaped: {}", pane(&d));
    d.key(egui::Key::Escape, egui::Modifiers::NONE).unwrap();
    d.settle().unwrap();
    println!("escaped twice: {}", pane(&d));
}
const NEW_VARIABLE_T: &str = "New variable…";

/// A drag over a field whose refused text stands, and over a formula.
#[test]
fn probe_drag_standing() {
    let mut d = started(vec![sized("M6")]);
    click(&mut d, "M6");
    click(&mut d, WRITTEN_OUT);
    click(&mut d, "1 mm");
    type_in(&mut d, "5 deg");
    let pull = |d: &mut Driver, what: &str| {
        let from = d.find(what, 0).unwrap();
        d.drag(
            from,
            from + egui::vec2(30.0, 0.0),
            egui::PointerButton::Primary,
            egui::Modifiers::NONE,
            6,
        )
        .unwrap();
        d.settle().unwrap();
    };
    pull(&mut d, "5 deg");
    println!(
        "dragged over standing: pitch {} {}",
        reads(&d, "screw.pitch"),
        pane(&d)
    );
    let mut d = started(vec![sized("M6")]);
    click(&mut d, "M6");
    click(&mut d, WRITTEN_OUT);
    let steps = d.session().history().len();
    pull(&mut d, "6 mm");
    println!(
        "drag steps {} {}",
        d.session().history().len() - steps,
        pane(&d)
    );
    click(&mut d, "1 mm");
    type_in(&mut d, "1 mm + 1 mm");
    pull(&mut d, "2 mm");
    println!("formula dragged: {}", d.dump());
}

/// Saved and read back.
#[test]
fn probe_saved() {
    let mut d = started(vec![sized("M6")]);
    let v = var(&d, "screw");
    op(
        &mut d,
        SessionOp::SetThreadSize {
            var: v,
            to: SizeTo::Length {
                which: ThreadLength::Pitch,
                by: LengthEntry::Text("screw2".into()),
            },
        },
    );
    op(
        &mut d,
        SessionOp::SetThreadSize {
            var: v,
            to: SizeTo::Length {
                which: ThreadLength::Pitch,
                by: LengthEntry::Text("0.3 mm + 0.1 mm".into()),
            },
        },
    );
    d.settle().unwrap();
    let path = std::env::temp_dir().join(format!("sizes-probe-{}.pncad", std::process::id()));
    println!("save {:?}", d.save(&path));
    let doc = d.session().committed_doc().clone();
    println!("open {:?}", d.open(&path));
    println!(
        "same {} {}",
        d.session().committed_doc().bit_eq(&doc),
        pane(&d)
    );
}

/// What reads the size follows, and what does not stands.
#[test]
fn probe_follow() {
    let doc = docd(vec![
        ("threads", coarse()),
        ("screw", size("threads", row("M6"))),
        ("other", size("threads", row("M6"))),
    ]);
    let hole = VarDecl::Defined(
        doc.parse_formula("screw.diameter + screw.pitch / 2")
            .unwrap(),
    );
    let doc = doc
        .apply(
            &DocEdit::DeclareVar {
                name: VarName::from_static("hole"),
                def: hole,
            },
            Tol::witness(),
        )
        .unwrap()
        .doc;
    let fine = VarDecl::size(
        VarName::from_static("threads"),
        ThreadSize::Written {
            diameter: doc.parse_formula("screw.diameter").unwrap(),
            pitch: mm(0.5),
        },
    );
    let doc = doc
        .apply(
            &DocEdit::DeclareVar {
                name: VarName::from_static("fine"),
                def: fine,
            },
            Tol::witness(),
        )
        .unwrap()
        .doc;
    let mut d = on(doc);
    let all = |d: &Driver| {
        [
            "screw.diameter",
            "screw.pitch",
            "hole",
            "hole * 2",
            "fine.diameter",
            "fine.pitch",
            "other.diameter",
        ]
        .map(|t| (t, reads(d, t)))
    };
    println!("M6 {:?}", all(&d));
    let steps = d.session().history().len();
    d.click("M6", 0).unwrap();
    d.settle().unwrap();
    click(&mut d, "M8: diameter 8 mm, pitch 1.25 mm");
    println!(
        "M8 steps {} {:?}",
        d.session().history().len() - steps,
        all(&d)
    );
    d.app.perform_batch(vec![SessionOp::Undo]);
    println!("undone {:?}", all(&d));
}

/// The same drag over a plain variable's row whose refused text stands.
#[test]
fn probe_plain_standing() {
    let mut d = on(docd(vec![(
        "w",
        VarDecl::Free(FreeVar::continuous(Dimension::Length, 2e-3)),
    )]));
    println!("plain: {}", pane(&d));
    click(&mut d, "0.002");
    type_in(&mut d, "5 deg");
    println!("plain standing: {}", pane(&d));
    let from = d.find("5 deg", 0).unwrap();
    d.drag(
        from,
        from + egui::vec2(30.0, 0.0),
        egui::PointerButton::Primary,
        egui::Modifiers::NONE,
        6,
    )
    .unwrap();
    d.settle().unwrap();
    println!("plain dragged: {}", pane(&d));
}

/// A refused text whose field is gone from the screen, and what leaving says.
#[test]
fn probe_hidden_text() {
    let mut d = started(vec![sized("M6")]);
    click(&mut d, "M6");
    click(&mut d, WRITTEN_OUT);
    click(&mut d, "1 mm");
    type_in(&mut d, "5 deg");
    click(&mut d, WRITTEN_OUT);
    click(&mut d, "M8: diameter 8 mm, pitch 1.25 mm");
    println!("hidden: {}", pane(&d));
    let doc = d.session().committed_doc().clone();
    println!(
        "typed texts {:?}",
        d.app
            .drafts
            .typed_texts(crate::loss::Goes::Everything, &d.app.tools, &doc)
    );
    click(&mut d, "M8");
    click(&mut d, WRITTEN_OUT);
    println!("back: {}", pane(&d));
    click(&mut d, "New…");
    println!(
        "new asks: {}",
        d.dump()
            .lines()
            .filter(|l| l.contains("5 deg") || l.contains("lose") || l.contains("typed"))
            .collect::<Vec<_>>()
            .join(" | ")
    );
}
