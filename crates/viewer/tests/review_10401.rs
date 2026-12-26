//! **What a space and a variable are called, over random edits**: the
//! kept tables (`Doc::space_index`, `Doc::first_reader`) say, after every
//! edit, undo, save-and-load, split and inline, what a plain walk of the
//! document says. The walks here are the ones `viewer::spaces` and
//! `viewer::props` took before the tables were kept.

#![allow(clippy::expect_used, clippy::panic)]

use std::collections::{BTreeMap, BTreeSet};

use pncad::document::{
    BodyRead, Dimension, Doc, DocEdit, Formula, FreeVar, Label, LineMove, Node, Operand,
    OperandSlot, Pose2Def, ProfileProgram, RecipeNodeId, Said, Sentence, SketchAxis, SlotId,
    SlotValue, Speaker, TargetAxis, VarDecl, VarId, VarKind, VarName, VarRef, stand,
};
use pncad::geom_core::Tol;
use viewer::spaces::Stands;
use viewer::test_support::{len, rectangle, try_edited, try_inserted};

use crate::fixture::resolver::PartStore;

type D = Doc<ProfileProgram>;

fn first_placed(doc: &D, space: VarId) -> Option<RecipeNodeId> {
    let mut copies = doc.copies().into_iter();
    copies.find(|&copy| doc.node_space(copy) == Some(space))
}

/// What a person called `space`: its label, else its variable's name.
fn own_name(doc: &D, node: RecipeNodeId, space: VarId) -> Option<Sentence> {
    let labelled = matches!(doc.node(node), Some(Node::Space)) && doc.label(node).is_some();
    if labelled {
        return Some(pncad::document::sentence!(Speaker::of(doc).node(node)));
    }
    doc.var_name(space).map(|name| name.to_string().into())
}

/// Every space's name by a plain walk, the world's too.
fn walked_spaces(doc: &D) -> BTreeMap<VarId, Sentence> {
    let by = Speaker::of(doc);
    let standing = doc.spaces();
    let spaces: Vec<(VarId, Option<Sentence>, Option<RecipeNodeId>)> = (doc.ids().into_iter())
        .filter_map(|node| {
            let (space, of) = if matches!(doc.node(node), Some(Node::Space)) {
                let space = *doc.outputs(node).first()?;
                (space, first_placed(doc, space))
            } else {
                let own = *standing.get(&node)?;
                (doc.operation_of(own) == Some(node)).then_some((own, Some(node)))?
            };
            Some((space, own_name(doc, node, space), of))
        })
        .collect();
    let key = |said: &Sentence| {
        let said = viewer::nodes::said_in(doc, said);
        said.trim().to_lowercase()
    };
    let world = Said(&doc.spoken_space(VarId::WORLD), by).sentence();
    let body = |of: Option<RecipeNodeId>, nth: Option<usize>| match (of, nth) {
        (Some(of), None) => pncad::document::sentence!("the space of ", by.node(of)),
        (Some(of), Some(nth)) => {
            pncad::document::sentence!(format!("space {nth} of "), by.node(of))
        }
        (None, None) => "Space".into(),
        (None, Some(nth)) => format!("Space {nth}").into(),
    };
    let bodies: Vec<String> = spaces
        .iter()
        .map(|&(_, _, of)| key(&body(of, None)))
        .collect();
    let owns: Vec<Option<String>> = (spaces.iter())
        .map(|(_, own, _)| own.as_ref().map(key))
        .collect();
    let mut told: Vec<bool> = spaces.iter().map(|(_, own, _)| own.is_none()).collect();
    loop {
        let said: Vec<Sentence> = (0..spaces.len())
            .map(|at| {
                let (_, own, of) = &spaces[at];
                let alike: Vec<usize> = (0..spaces.len())
                    .filter(|&b| told[b] && bodies[b] == bodies[at] && owns[b] == owns[at])
                    .collect();
                let nth = alike.iter().position(|&b| b == at);
                let nth = nth.filter(|_| alike.len() > 1).map(|nth| nth + 1);
                match own {
                    Some(own) if !told[at] => own.clone(),
                    Some(own) => {
                        let mut said = own.clone();
                        said.append(", ".into());
                        said.append(body(*of, nth));
                        said
                    }
                    None => body(*of, nth),
                }
            })
            .collect();
        let mut keys: Vec<String> = said.iter().map(key).collect();
        keys.push(key(&world));
        let next: Vec<bool> = (0..said.len())
            .map(|at| told[at] || keys.iter().filter(|&other| *other == keys[at]).count() > 1)
            .collect();
        if next == told {
            let named = spaces.iter().map(|&(space, ..)| space).zip(said);
            return named.chain([(VarId::WORLD, world)]).collect();
        }
        told = next;
    }
}

/// A variable's name by a plain walk.
fn walked_variable(doc: &D, var: VarId) -> String {
    if let Some(name) = doc.var_name(var) {
        return name.to_string();
    }
    doc.ids()
        .iter()
        .find_map(|&node| {
            let held = doc.node(node)?;
            let mut slots = doc.slots(node).into_iter();
            let slot = slots.find(|&slot| doc.slot(node, slot) == Some(var))?;
            Some(format!(
                "the {} of {}",
                held.slot_label(slot),
                viewer::nodes::name_of(doc, node)
            ))
        })
        .unwrap_or_else(|| viewer::nodes::said(&Speaker::of(doc).read(var)))
}

/// `body` repeated twice along x, or `None` where a door refuses it.
fn row(doc: &D, body: VarId) -> Option<D> {
    let tol = Tol::witness();
    let mut index = (0..).map(|n| VarName::new(format!("k{n}")).expect("a name"));
    let index = index.find(|name| doc.var_named(name.as_str()).is_none())?;
    let count = pncad::pattern::index_decl(index.clone(), Formula::count(2), None);
    let doc = try_edited(doc, count, tol).ok()?.0;
    let space = doc.space_of(body)?;
    let along = (pncad::pattern::RowDirection::Axis(TargetAxis::X), len(3.0));
    let read = BodyRead::plain(Operand::Var(body));
    let node = pncad::pattern::linear_pattern(&index, read, Operand::Var(space), &[along], None);
    let (doc, row) = try_inserted(&doc, node.ok()?, tol).ok()?;
    let yields =
        pncad::pattern::yields_edit(doc.var_named(index.as_str())?, &[doc.output(row, 0)?]);
    Some(try_edited(&doc, yields, tol).ok()?.0)
}

/// What was seen, so that a run that tried nothing says so.
#[derive(Debug, Default)]
struct Seen {
    states: usize,
    refused: usize,
    applied: BTreeMap<&'static str, usize>,
    names: BTreeSet<String>,
    /// Spaces labelled as the world is said, told further.
    further: usize,
}

fn compare(doc: &D, seen: &mut Seen, after: &str) {
    seen.states += 1;
    let mut vars = doc.var_ids();
    vars.push(VarId::WORLD);
    let mut read = BTreeSet::new();
    let walked = walked_spaces(doc);
    for var in vars {
        let stands = Stands::at(doc, var);
        let name = stands.name();
        let want = walked.get(&var).cloned();
        let want =
            want.unwrap_or_else(|| Said(&doc.spoken_space(var), Speaker::of(doc)).sentence());
        assert_eq!(name, viewer::nodes::said_in(doc, &want), "after {after}");
        assert_eq!(*stands.sentence(), want, "mentions and all, after {after}");
        let mut target = want;
        if var != VarId::WORLD {
            target.append(", not the world".into());
        }
        assert_eq!(stands.target(), target, "after {after}");
        if doc.var(var).map(pncad::document::Var::kind) == Some(VarKind::Space) {
            seen.further += usize::from(name.starts_with("The world, "));
            seen.names.insert(name);
            let heading = stands.heading().trim().to_lowercase();
            assert!(read.insert(heading), "two read {stands}, after {after}");
        }
        let said = viewer::props::variable_label(doc, var);
        assert_eq!(said, walked_variable(doc, var), "after {after}");
        seen.names.insert(said);
        // `first_placed` is also what a body's own line reads.
        for node in doc.copies() {
            let owner = doc.operation_of(var).map(|made| {
                let space = matches!(doc.node(made), Some(Node::Space));
                space
                    .then(|| first_placed(doc, var))
                    .flatten()
                    .unwrap_or(made)
            });
            if var != VarId::WORLD && doc.node_space(node) == Some(var) {
                let line = viewer::nodes::said(&stands.line(doc, &[], node));
                assert_eq!(
                    line.starts_with("in its own space"),
                    owner == Some(node),
                    "{line}, after {after}"
                );
            }
        }
    }
    for node in doc.ids() {
        if matches!(doc.node(node), Some(Node::Space)) && doc.label(node).is_none() {
            let space = doc.outputs(node)[0];
            let want = doc.var_name(space).map_or_else(
                || viewer::nodes::said_in(doc, &walked[&space]),
                ToString::to_string,
            );
            assert_eq!(viewer::nodes::name_of(doc, node), want, "after {after}");
        }
        seen.names.insert(viewer::nodes::name_of(doc, node));
    }
}

/// A small deterministic generator (xorshift).
struct Dice(u64);

impl Dice {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % u64::try_from(n.max(1)).expect("small")).expect("small")
    }

    fn of<T: Clone>(&mut self, from: &[T]) -> Option<T> {
        (!from.is_empty()).then(|| from[self.below(from.len())].clone())
    }
}

/// Labels a person could type that read as a generated name does.
const LABELS: [&str; 14] = [
    "pin",
    "Space",
    "Space 2",
    "Tube",
    "Tube 1",
    "Extrude 1",
    "the copy of Tube",
    "the copy of pin",
    "copy 2 of Tube",
    "copy 1 of pin",
    "the pattern of Tube",
    "the space of Tube",
    "n0",
    "The world",
];

/// One random edit of `doc`: what it was, and the document after it, or
/// `None` where the door refused it.
#[allow(clippy::too_many_lines)]
fn step(
    doc: &D,
    past: &[D],
    parts: &mut PartStore,
    dice: &mut Dice,
    n: usize,
) -> (&'static str, Option<D>) {
    let tol = Tol::witness();
    let bodies: Vec<VarId> = (doc.ids().into_iter())
        .filter(|&id| doc.node_space(id).is_some())
        .flat_map(|id| doc.outputs(id))
        .filter(|&var| doc.space_of(var).is_some())
        .collect();
    let mut spaces: Vec<VarId> = (doc.ids().into_iter())
        .filter(|&id| matches!(doc.node(id), Some(Node::Space)))
        .flat_map(|id| doc.outputs(id))
        .collect();
    spaces.push(VarId::WORLD);
    spaces.extend(doc.spaces().into_values());
    let ids = doc.ids();
    let vars = doc.var_ids();
    let insert = |node| try_inserted(doc, node, tol).ok().map(|(doc, _)| doc);
    let edit = |edit| try_edited(doc, edit, tol).ok().map(|(doc, _)| doc);
    let tube = Node::Tube {
        major_radius: len(1.0),
        window: pncad::document::TubeWindow::Full,
        minor_radius: len(0.25),
    };
    let place = |body, space| {
        let read = BodyRead::plain(Operand::Var(body));
        Node::place(read, Operand::Var(space), stand().bundle())
    };
    match dice.below(31) {
        0..=2 => ("space", insert(Node::Space)),
        3 => ("tube", insert(tube)),
        4 => (
            "extrude",
            insert(rectangle([0.0, 0.0], 0.01, 0.01)).and_then(|doc| {
                let profile = (*doc.ids().last()?).into();
                let distance = len(0.01);
                let made = Node::Extrude {
                    profile,
                    distance,
                    slide: pncad::document::straight(),
                };
                Some(try_inserted(&doc, made, tol).ok()?.0)
            }),
        ),
        5..=8 => {
            let (Some(body), Some(space)) = (dice.of(&bodies), dice.of(&spaces)) else {
                return ("place", None);
            };
            ("place", insert(place(body, space)))
        }
        9 => {
            let Some(body) = dice.of(&bodies) else {
                return ("pattern", None);
            };
            ("pattern", row(doc, body))
        }
        10..=13 => {
            // Spaces, copies and what they copy, each as likely as any.
            let node = dice.of(&ids);
            let label = dice.of(&LABELS).filter(|_| dice.below(3) > 0);
            let label = label.map(|text| Label::new(text).expect("a label"));
            (
                "label",
                node.and_then(|node| edit(DocEdit::SetLabel { node, label })),
            )
        }
        14 | 15 => {
            let Some(var) = dice.of(if dice.0 & 1024 == 0 { &spaces } else { &vars }) else {
                return ("rename", None);
            };
            let name = format!("n{}", dice.below(4));
            let name = (dice.below(3) > 0).then(|| VarName::new(name).expect("a name"));
            let var = VarRef::Id(var);
            ("rename", edit(DocEdit::RenameVar { var, name }))
        }
        16..=18 => (
            "delete",
            dice.of(&ids)
                .and_then(|id| edit(DocEdit::DeleteNode { id })),
        ),
        19 | 20 => {
            let (Some(node), Some(space)) = (dice.of(&doc.copies()), dice.of(&spaces)) else {
                return ("retarget", None);
            };
            let moved = try_edited(doc, stand().write(node), tol).ok();
            let to = DocEdit::SetParam {
                node,
                slot: SlotId::Operand(OperandSlot::Space),
                value: SlotValue::Read(Operand::Var(space)),
                fresh: Vec::new(),
            };
            let moved = moved.and_then(|(doc, _)| try_edited(&doc, to, tol).ok());
            ("retarget", moved.map(|(doc, _)| doc))
        }
        21 => {
            let name = VarName::new(format!("v{n}")).expect("a name");
            let read = dice.of(&vars).filter(|&var| {
                doc.var(var).and_then(|var| var.kind().dimension()) == Some(Dimension::Length)
            });
            let def = match read {
                Some(read) => VarDecl::defined(Formula::var(read, Dimension::Length)),
                None => VarDecl::Free(FreeVar::continuous(Dimension::Length, 0.1)),
            };
            ("declare", edit(DocEdit::DeclareVar { name, def }))
        }
        22 => {
            let Some(body) = dice.of(&bodies) else {
                return ("source", None);
            };
            let name = VarName::new(format!("s{n}")).expect("a name");
            let def = VarDecl::Source(BodyRead::plain(Operand::Var(body)));
            ("source", edit(DocEdit::DeclareVar { name, def }))
        }
        23 => {
            let (Some(node), Some(var)) = (dice.of(&ids), dice.of(&vars)) else {
                return ("read", None);
            };
            let slots = doc.slots(node);
            let Some(slot) = dice.of(&slots) else {
                return ("read", None);
            };
            let kind = doc.var(var).and_then(|var| var.kind().dimension());
            let read = kind.and_then(|dimension| {
                edit(DocEdit::SetStructuralParam {
                    node,
                    slot,
                    expr: Formula::var(var, dimension),
                    fresh: Vec::new(),
                })
            });
            ("read", read)
        }
        24 => ("undo", dice.of(past)),
        25 => {
            let text = editor_core::persist::save(doc, tol).expect("saves");
            let loaded = editor_core::persist::load(&text, tol).expect("loads");
            assert!(loaded.bit_eq(doc));
            ("load", Some(loaded))
        }
        _ => {
            let instances: Vec<RecipeNodeId> = (ids.iter().copied())
                .filter(|&id| matches!(doc.node(id), Some(Node::InstantiatePart { .. })))
                .collect();
            if let Some(instance) = dice.of(&instances).filter(|_| dice.below(3) > 0) {
                let resolver: std::sync::Arc<dyn editor_core::PartResolver> =
                    std::sync::Arc::new(parts.clone());
                let out = editor_core::refactor::inline(doc, instance, &resolver, tol);
                return ("inline", out.ok().map(|out| out.doc));
            }
            let of: Vec<RecipeNodeId> = (ids.iter().copied())
                .filter(|&id| matches!(doc.node(id), Some(Node::Tube { .. })))
                .collect();
            let Some(body) = dice.of(&of) else {
                return ("split", None);
            };
            let part = pncad::document::DocumentId::derive(&format!("part-{n}-{}", dice.0));
            let mut cut = BTreeSet::from([body]);
            cut.extend(doc.read_index().placements_of(body).iter().copied());
            let stop = editor_core::Stop::default();
            let Ok(out) = editor_core::refactor::split(doc, &cut, part, tol, None, &stop) else {
                return ("split", None);
            };
            compare(&out.part, &mut Seen::default(), "a split, in its part");
            parts.insert(out.part, tol);
            ("split", Some(out.remainder))
        }
    }
}

/// Two tubes, and a copy of each in a space of its own, nothing
/// labelled: the tubes, and each space with its copy.
fn two_copies_said_alike(name: &str) -> (D, [RecipeNodeId; 2], Vec<(VarId, RecipeNodeId)>) {
    let tol = Tol::witness();
    let tube = || Node::Tube {
        major_radius: len(1.0),
        window: pncad::document::TubeWindow::Full,
        minor_radius: len(0.25),
    };
    let put = |doc: &D, node| try_inserted(doc, node, tol).expect("inserts");
    let (doc, first) = put(&Doc::empty_derived(name, tol), tube());
    let (mut doc, other) = put(&doc, tube());
    let mut spaces = Vec::new();
    for body in [first, other] {
        let (next, space) = put(&doc, Node::Space);
        let space = next.outputs(space)[0];
        let read = BodyRead::plain(Operand::Node(body));
        let made = Node::place(read, Operand::Var(space), stand().bundle());
        let (next, copy) = put(&next, made);
        doc = next;
        spaces.push((space, copy));
    }
    (doc, [first, other], spaces)
}

/// **Every space's and every variable's name is what a plain walk says**,
/// after each of many random edits.
#[test]
fn a_kept_name_is_a_walked_one_after_every_edit() {
    let runs: u64 = std::env::var("RUNS").map_or(40, |runs| runs.parse().expect("a count"));
    let mut seen = Seen::default();
    for run in 0..runs {
        let mut dice = Dice(0x9E37_79B9_7F4A_7C15 ^ (run + 1).wrapping_mul(0x5851_F42D_4C95_7F2D));
        let mut parts = PartStore::new();
        let name = format!("review-10401-{run}");
        let mut doc = match run % 2 {
            0 => two_copies_said_alike(&name).0,
            _ => Doc::empty_derived(&name, Tol::witness()),
        };
        compare(&doc, &mut seen, &format!("run {run}, its start"));
        let mut past = Vec::new();
        for n in 0..60 {
            let (what, next) = step(&doc, &past, &mut parts, &mut dice, n);
            let Some(next) = next else {
                seen.refused += 1;
                continue;
            };
            *seen.applied.entry(what).or_default() += 1;
            compare(&next, &mut seen, &format!("run {run}, step {n}, {what}"));
            past.push(std::mem::replace(&mut doc, next));
        }
        // The documents asked long ago still answer for themselves.
        for doc in past.iter().rev().take(5) {
            compare(doc, &mut seen, &format!("run {run}, undone"));
        }
    }
    eprintln!(
        "{} states, {} refused, {:?}, {} names",
        seen.states,
        seen.refused,
        seen.applied,
        seen.names.len()
    );
    let has = |like: &str| seen.names.iter().any(|name| name.starts_with(like));
    for like in [
        "Space 2",
        "space 2 of the copy of",
        "space 2 of ",
        "the space of",
    ] {
        assert!(has(like), "the edits reach a space said `{like}`");
    }
    assert!(seen.further > 0, "the edits reach a label told further");
    for what in [
        "place", "label", "delete", "retarget", "undo", "load", "pattern", "split", "inline",
    ] {
        assert!(seen.applied.contains_key(what), "{what} applies");
    }
}

/// **A label that reads as a generated name is numbered with it**, and
/// relabelling the body copied, which is no space, takes the numbers off.
#[test]
fn a_label_that_imitates_a_generated_name_is_numbered_with_it() {
    let tol = Tol::witness();
    let (doc, [first, other], spaces) = two_copies_said_alike("imitated");
    let label = |doc: &D, node, text: &str| {
        let label = Some(Label::new(text).expect("a label"));
        let edit = DocEdit::SetLabel { node, label };
        try_edited(doc, edit, tol).expect("labels").0
    };
    let names = |doc: &D| {
        spaces
            .iter()
            .map(|&(space, _)| viewer::nodes::said_in(doc, &Stands::at(doc, space).target()))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        names(&doc),
        [
            "space 1 of the copy of Tube, not the world",
            "space 2 of the copy of Tube, not the world"
        ]
    );
    let doc = label(&doc, other, "pin");
    assert_eq!(
        names(&doc),
        [
            "the space of the copy of Tube, not the world",
            "the space of the copy of pin, not the world"
        ]
    );
    let doc = label(&doc, spaces[1].1, "the copy of Tube");
    assert_eq!(
        names(&doc),
        [
            "space 1 of the copy of Tube, not the world",
            "space 2 of the copy of Tube, not the world"
        ]
    );
    let doc = label(&doc, first, "pin");
    assert_eq!(
        names(&doc),
        [
            "the space of the copy of pin, not the world",
            "the space of the copy of Tube, not the world"
        ]
    );
}

/// **`first_reader` answers no operand's slot**, though a body's only
/// reader is one: `Doc::slots`, where it looks, lists none, and
/// `Doc::slot` does answer one that is named.
#[test]
fn an_operand_is_no_first_reader() {
    let tol = Tol::witness();
    let empty = Doc::empty_derived("operands", tol);
    let put = |doc: &D, node| try_inserted(doc, node, tol).expect("inserts");
    let (doc, profile) = put(&empty, rectangle([0.0, 0.0], 0.01, 0.01));
    let distance = len(0.01);
    let made = Node::Extrude {
        profile: profile.into(),
        distance,
        slide: pncad::document::straight(),
    };
    let (doc, extrude) = put(&doc, made);
    let read = doc.outputs(profile)[0];
    let at = SlotId::Operand(OperandSlot::Profile);
    assert_eq!(doc.slot(extrude, at), Some(read), "the extrude reads it");
    assert_eq!(doc.first_reader(read), None);
    let distance = doc.slot(extrude, SlotId::Distance).expect("its distance");
    assert_eq!(
        doc.first_reader(distance),
        Some((extrude, SlotId::Distance))
    );
}

/// **A variable only an axis line's slide reads is said by its revolve.**
#[test]
fn an_axis_slides_variable_is_said_by_its_revolve() {
    let tol = Tol::witness();
    let put = |doc: &D, node| try_inserted(doc, node, tol).expect("inserts");
    let (doc, profile) = put(
        &Doc::empty_derived("slid", tol),
        rectangle([0.0, 0.0], 0.01, 0.01),
    );
    let line = Pose2Def::moved(
        SketchAxis::Y,
        [len(-0.02), len(0.0)],
        Formula::zero(Dimension::Angle),
    );
    let made = Node::Revolve {
        profile: profile.into(),
        axis: line.into(),
        angle: viewer::test_support::ang(core::f64::consts::TAU),
    };
    let (doc, revolve) = put(&doc, made);
    let slot = SlotId::AxisLine(LineMove::SlideX);
    let slide = doc.slot(revolve, slot).expect("its slide");
    assert_eq!(doc.first_reader(slide), Some((revolve, slot)));
    let name = viewer::nodes::name_of(&doc, revolve);
    assert_eq!(
        viewer::props::variable_label(&doc, slide),
        format!("the axis slide x of {name}")
    );
}

/// **A frame of copies each in a space of its own derives nothing of the
/// document whole**, unlabelled and labelled. *Breaks if* the kept
/// answer is not found again: `Doc::space_index` finds it by the address
/// of the naming function, and makes it anew, without a word, where the
/// address is another.
#[cfg(feature = "app")]
#[test]
fn a_frame_of_copies_in_their_own_spaces_derives_nothing() {
    let tol = Tol::witness();
    for labelled in [false, true] {
        let tube = Node::Tube {
            major_radius: len(0.01),
            window: pncad::document::TubeWindow::Full,
            minor_radius: len(0.0025),
        };
        let put = |doc: &D, node| try_inserted(doc, node, tol).expect("inserts");
        let (doc, body) = put(&Doc::empty_derived("spaced", tol), tube);
        let name = VarName::new("part").expect("a name");
        let def = VarDecl::Source(BodyRead::plain(Operand::Node(body)));
        let mut doc = try_edited(&doc, DocEdit::DeclareVar { name, def }, tol)
            .expect("declares")
            .0;
        let part = Operand::Var(doc.var_named("part").expect("declared"));
        let copy = |space| {
            let read = BodyRead::plain(part.clone());
            Node::place(read, Operand::Var(space), stand().bundle())
        };
        doc = put(&doc, copy(VarId::WORLD)).0;
        for n in 0..6 {
            let (next, space) = put(&doc, Node::Space);
            doc = put(&next, copy(next.outputs(space)[0])).0;
            if labelled {
                let label = Some(Label::new(format!("bay {n}")).expect("a label"));
                let edit = DocEdit::SetLabel { node: space, label };
                doc = try_edited(&doc, edit, tol).expect("labels").0;
            }
        }
        let doc = editor_core::test_support::assemble_world_copies(doc, tol);
        let label = if labelled {
            "spaced-labelled"
        } else {
            "spaced"
        };
        let prefs = crate::common::tempdir(label).join("prefs.toml");
        let mut driver =
            viewer::app::drive::Driver::start_on(prefs, tol, Some(doc)).expect("starts");
        driver.settle().expect("settles");
        let named = driver.dump();
        assert!(
            named.contains(if labelled {
                "bay"
            } else {
                "the space of copy 4"
            }),
            "the frame names the spaces:\n{named}"
        );
        let count = editor_core::test_support::derivations(|| driver.step(Vec::new()));
        assert_eq!(count, 0, "labelled: {labelled}");
    }
}
