//! What a frame costs: `frame_cost [shape] [size] [still|hover|orbit|drag] [frames]`.
#![allow(clippy::expect_used, clippy::panic, clippy::print_stdout)]
use eframe::egui;
use pncad::document::*;
use pncad::geom_core::Tol;
use viewer::app::drive::Driver;
use viewer::test_support::*;

type D = Doc<ProfileProgram>;

/// `body` copied into `space`, slid by `by`.
fn copy(
    doc: &D,
    body: impl Into<Operand>,
    space: VarId,
    by: [f64; 3],
    tol: Tol,
) -> (D, RecipeNodeId) {
    let mut at = TargetAxis::ALL.into_iter().zip(translation(by));
    let slides: Vec<_> = at.by_ref().map(|(a, by)| (Coord::slide(a), by)).collect();
    let mut bundle = stand().bundle();
    for c in &mut bundle {
        let Some(v) = c.value() else { continue };
        if let Some((coord, by)) = slides.iter().find(|(coord, _)| *coord == v.coord) {
            *c = Constraint::of_value(
                c.id,
                Value {
                    coord: coord.clone(),
                    by: by.clone(),
                },
            );
        }
    }
    inserted(
        doc,
        Node::place(BodyRead::plain(body.into()), Operand::Var(space), bundle),
        tol,
    )
}

fn block(doc: &D, at: [f64; 2], tol: Tol) -> (D, RecipeNodeId) {
    let (doc, p) = inserted(doc, rectangle(at, 0.01, 0.01), tol);
    inserted(
        &doc,
        Node::Extrude {
            profile: p.into(),
            distance: len(0.01),
        },
        tol,
    )
}

/// About `n` nodes of `shape`.
fn doc(shape: &str, n: usize, tol: Tol) -> D {
    let mut doc: D = Doc::empty_derived("frame-cost", tol);
    match shape {
        "requirements" => {
            let (d, blocks, _) = two_blocks_apart(tol);
            doc = d;
            let mut session = viewer::session::DocSession::inline(doc.clone(), tol);
            session.pump();
            let (_, run) = session.landed_pair().expect("landed");
            use pncad::select::*;
            let sides = [CapEnd::Start, CapEnd::End].map(|end| {
                let cap = Selector::of(
                    NamePat::of_kind(EntityKind::Face).seg(SegPat::tag(SegTag::Cap).side(end)),
                );
                SitedRef::new(blocks[0], select(run, blocks[0], &cap)[0].clone())
            });
            for _ in 0..n / 2 {
                let [a, b] = sides.clone();
                let (d, m) = inserted(
                    &doc,
                    Node::measure(&MeasurePrimitive::Distance { a, b }),
                    tol,
                );
                let out = d.output(m, 0).expect("value");
                doc = inserted(
                    &d,
                    Node::Assertion(Claim::Value {
                        value: Formula::var(out, Dimension::Length),
                        bound: len(0.005),
                        relation: AssertionRelation::AtLeast,
                    }),
                    tol,
                )
                .0;
            }
        }
        "bodies" => {
            for i in 0..n / 3 {
                let at = [0.02 * (i % 12) as f64, 0.02 * (i / 12) as f64];
                let (d, b) = block(&doc, at, tol);
                doc = copy(&d, b, VarId::WORLD, [0.0; 3], tol).0;
            }
            doc = editor_core::test_support::assemble_world_copies(doc, tol);
        }
        "copies" => {
            let (d, b) = block(&doc, [0.0, 0.0], tol);
            // A body placed again shares its source by name.
            let name = VarName::from_static("part");
            doc = edited(
                &d,
                DocEdit::DeclareVar {
                    name: name.clone(),
                    def: VarDecl::Source(BodyRead::plain(Operand::Node(b))),
                },
                tol,
            )
            .0;
            let part = doc.var_named("part").expect("declared");
            for i in 0..n {
                let by = [0.02 * (i % 12) as f64, 0.02 * (i / 12) as f64, 0.0];
                doc = copy(&doc, Operand::Var(part), VarId::WORLD, by, tol).0;
            }
            doc = editor_core::test_support::assemble_world_copies(doc, tol);
        }
        "chain" => {
            let (d, mut body) = block(&doc, [0.0, 0.0], tol);
            doc = d;
            for i in 0..n / 4 {
                let (d, b) = block(&doc, [0.0, 0.0], tol);
                let out = d.first_output(body).expect("out");
                let space = d.space_of(out).expect("space");
                let (d, c) = copy(
                    &d,
                    b,
                    space,
                    [
                        0.005 * (i + 1) as f64,
                        0.001 * (i + 1) as f64,
                        0.0013 * (i + 1) as f64,
                    ],
                    tol,
                );
                let (d, u) = inserted(
                    &d,
                    Node::Union {
                        members: Bodies::spelled(vec![
                            Operand::Node(body).into(),
                            Operand::Node(c).into(),
                        ]),
                    },
                    tol,
                );
                doc = d;
                body = u;
            }
            doc = placed(&doc, body, tol).0;
        }
        "variables" => {
            let (d, b) = block(&doc, [0.0, 0.0], tol);
            doc = placed(&d, b, tol).0;
            for i in 0..n {
                let name = VarName::new(format!("v{i}")).expect("name");
                let def = if i % 4 == 0 {
                    VarDecl::Free(FreeVar::continuous(
                        Dimension::Length,
                        0.01 + i as f64 * 1e-4,
                    ))
                } else {
                    let before = doc.var_named(&format!("v{}", i - 1)).expect("before");
                    VarDecl::defined(Formula::var(before, Dimension::Length))
                };
                doc = edited(&doc, DocEdit::DeclareVar { name, def }, tol).0;
            }
        }
        other => panic!("no shape {other}"),
    }
    doc
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (shape, n, what) = (&args[0], args[1].parse().expect("size"), &args[2]);
    let frames: usize = args[3].parse().expect("frames");
    let tol = pncad::tolerance::witness();
    let doc = doc(shape, n, tol);
    let (nodes, vars) = (doc.len(), doc.vars().len());
    let mut d = Driver::start_on(
        std::env::temp_dir().join("frame-cost-prefs-none"),
        tol,
        Some(doc),
    )
    .expect("starts");
    if args.get(4).is_some() {
        println!("{}", d.dump());
    }
    let at = d.in_viewport(0.5, 0.5).expect("viewport");
    let button = |pos, button, pressed| egui::Event::PointerButton {
        pos,
        button,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    let mut held = at;
    match what.as_str() {
        "orbit" => {
            d.move_to(at);
            d.step(vec![button(at, egui::PointerButton::Middle, true)]);
        }
        // A slot's value, dragged: the block's height, in its panel.
        "drag" => {
            let node = if shape == "requirements" {
                "left"
            } else {
                "Extrude"
            };
            let find = d.find("Find a node", 0).expect("find");
            d.click_at(find, egui::PointerButton::Primary, egui::Modifiers::NONE, 1)
                .expect("focused");
            d.type_text(node).expect("typed");
            d.key(egui::Key::Enter, egui::Modifiers::NONE)
                .expect("entered");
            for _ in 0..5 {
                d.step(vec![]);
            }
            if args.get(4).is_some() {
                println!("{}", d.dump());
            }
            held = d.find("distance", 0).expect("the height") + egui::vec2(55.0, 0.0);
            d.move_to(held);
            d.step(vec![button(held, egui::PointerButton::Primary, true)]);
        }
        _ => {}
    }
    let mut times = Vec::new();
    for i in 0..frames {
        let f = (i % 20) as f32 / 20.0;
        let events = match what.as_str() {
            "still" => vec![],
            "hover" => vec![egui::Event::PointerMoved(
                d.in_viewport(0.3 + 0.4 * f, 0.5).expect("viewport"),
            )],
            "orbit" => vec![egui::Event::PointerMoved(
                at + egui::vec2(3.0 * (i + 1) as f32, 0.0),
            )],
            "drag" => vec![egui::Event::PointerMoved(
                held + egui::vec2((i + 1) as f32, 0.0),
            )],
            other => panic!("no {other}"),
        };
        let t = std::time::Instant::now();
        d.step(events);
        times.push(t.elapsed().as_secs_f64() * 1e3);
    }
    times.sort_by(f64::total_cmp);
    println!(
        "{shape:13} {what:6} nodes {nodes:4} vars {vars:4}  median {:8.2} ms  min {:8.2}",
        times[frames / 2],
        times[0]
    );
}
