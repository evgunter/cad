//! **An add of one body changes nothing in the product but this**: the body
//! asked for comes, and each listed body that it was made of goes. Every other
//! stays as the list shows it, whatever features have made of it since.
//!
//! Each press of a sequence of two or three is held to that rule by what the
//! lists show, by volume, and by the words of its button. What the rule wants is
//! worked out here from a table of what was made of what, and not asked of the
//! viewer.

#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use std::collections::{BTreeMap, BTreeSet};

use pncad::document::{
    Bodies, BodyRead, Doc, Formula, Node, Operand, ProfileProgram, RecipeNodeId, Spell, TargetAxis,
};
use pncad::geom_core::Tol;
use viewer::session::{Refusal, SessionOp};

use crate::common::{self, drawn, session_insert};
use crate::rows_in_lists::{
    Made, SHELL, SIZE, a_group_of, a_group_with, after_adds, an_add, cells, does, holds,
    in_the_slot, landed, listing, members_by_name, of_each, one, row, said_wrong, shown_by_name,
};

/// A product to press in.
struct Scene {
    what: String,
    doc: Doc<ProfileProgram>,
    /// Each feature that is pressed.
    pressed: Vec<RecipeNodeId>,
    /// The members of each that are pressed.
    members: Vec<u32>,
    /// By the name of a body, what a member of it was made of, `*` its own index
    /// values. What is not here is made of nothing that a list has.
    of: &'static [(&'static str, &'static [&'static str])],
    /// The volume of a body by its name, in boxes; 1 for one that is not here.
    volumes: &'static [(&'static str, f64)],
}

const ABOVE: &str = "the above half of Split";
const BELOW: &str = "the below half of Split";

type Shown = BTreeMap<String, usize>;

/// One body that a press asks for.
struct Asked {
    node: RecipeNodeId,
    body: u32,
    name: String,
}

impl Scene {
    fn asks(&self) -> Vec<Asked> {
        let mut asks = Vec::new();
        for &node in &self.pressed {
            let outputs = self.doc.outputs(node);
            let names: Vec<String> = { outputs.iter() }
                .map(|&out| viewer::group::named(&self.doc, &[out]))
                .collect();
            let keys = viewer::world::members_of(&self.doc, node).expect("a family");
            for &member in &self.members {
                let key = keys[usize::try_from(member).expect("few")].iter();
                let key: Vec<String> = key.map(i64::to_string).collect();
                let of = |at: usize| format!("{}[{}]", names[at], key.join(", "));
                for at in 0..names.len() {
                    let (count, out) = (names.len(), u32::try_from(at).expect("few"));
                    asks.push(Asked {
                        node,
                        body: member * u32::try_from(count).expect("few") + out,
                        name: of(at),
                    });
                }
            }
        }
        asks
    }

    /// All that `name` was made of.
    fn made_of(&self, name: &str) -> BTreeSet<String> {
        let mut found = BTreeSet::new();
        let mut next = vec![name.to_owned()];
        while let Some(name) = next.pop() {
            let (family, key) = name.split_once('[').unwrap_or((&name, ""));
            let of = self.of.iter().find(|(held, _)| *held == family);
            for under in of.into_iter().flat_map(|(_, of)| *of) {
                let under = under.replace('*', key.trim_end_matches(']'));
                if found.insert(under.clone()) {
                    next.push(under);
                }
            }
        }
        found
    }

    /// What the product shows of `had` after an add of `asked`; `None` where it
    /// has that already.
    fn wants(&self, had: &Shown, asked: &Asked) -> Option<Shown> {
        if had.contains_key(&asked.name) {
            return None;
        }
        let of = self.made_of(&asked.name);
        let mut wants = had.clone();
        wants.retain(|name, _| !of.contains(name));
        wants.insert(asked.name.clone(), 1);
        // The other half of what was split on the way from a body that went.
        let went: Vec<&String> = had.keys().filter(|&name| of.contains(name)).collect();
        for half in of.iter().chain([&asked.name]) {
            let other = match half.split_once('[') {
                Some((ABOVE, key)) => format!("{BELOW}[{key}"),
                Some((BELOW, key)) => format!("{ABOVE}[{key}"),
                _ => continue,
            };
            let under = self.made_of(half);
            let held = |name: &String| *name == other || self.made_of(name).contains(&other);
            if went.iter().any(|&name| under.contains(name))
                && !of.contains(&other)
                && !had.keys().any(held)
            {
                wants.insert(other, 1);
            }
        }
        Some(wants)
    }

    /// What each of `shown` comes from: the bodies made of no other.
    fn sources(&self, shown: &Shown) -> BTreeSet<String> {
        let with_itself = |name: &String| {
            let mut all = self.made_of(name);
            all.insert(name.clone());
            all
        };
        let all = shown.keys().flat_map(with_itself);
        all.filter(|name| self.made_of(name).is_empty()).collect()
    }

    /// **No body that the product had is lost**: whatever it was made from is in
    /// something still.
    fn loses_nothing(&self, had: &Shown, has: &Shown, what: &str) {
        let (had, has) = (self.sources(had), self.sources(has));
        let lost: Vec<&String> = had.difference(&has).collect();
        assert!(lost.is_empty(), "{what}: lost {lost:?}");
    }

    fn volume(&self, shown: &Shown) -> f64 {
        let of = |name: &String| {
            let family = name.split('[').next().unwrap_or(name);
            let held = self.volumes.iter().find(|(held, _)| *held == family);
            held.map_or(1.0, |&(_, volume)| volume)
        };
        shown.keys().map(of).sum()
    }

    /// Every sequence of `depth` presses of one body, after none and after an
    /// add of all of each of `first`; a product that was met is not pressed in
    /// again. How many presses that was.
    fn holds(&self, first: &[RecipeNodeId], depth: usize) -> usize {
        assert!(members_by_name(&self.doc).is_some(), "one name for two");
        let asks = self.asks();
        let whole = first.iter().map(|&node| {
            let doc = after_adds(&self.doc, &[(node, None)]);
            (doc, format!("{}, all of one", self.what))
        });
        let mut layer = vec![(self.doc.clone(), self.what.clone())];
        layer.extend(whole);
        let mut met: Vec<Shown> = Vec::new();
        let mut presses = 0;
        for _ in 0..depth {
            for (doc, what) in std::mem::take(&mut layer) {
                let had = shown_by_name(&doc);
                if met.contains(&had) {
                    continue;
                }
                assert!(had.values().all(|&times| times == 1), "{what}: {had:?}");
                for asked in &asks {
                    let what = format!("{what}, then {}", asked.name);
                    let after = self.holds_after(&doc, &had, asked, &what);
                    presses += 1;
                    layer.extend(after.map(|after| (after, what)));
                }
                met.push(had);
            }
        }
        presses
    }

    /// The product after `asked` is pressed in `doc`, which shows `had`, where
    /// that brings it, held to the rule.
    fn holds_after(
        &self,
        doc: &Doc<ProfileProgram>,
        had: &Shown,
        asked: &Asked,
        what: &str,
    ) -> Option<Doc<ProfileProgram>> {
        let (node, body) = (asked.node, Some(asked.body));
        let mut session = landed(doc.clone());
        let act = session.tried_out(|session| session.product_act(node, body));
        let act = act.answer.expect("the button");
        let refusal = (session.perform(SessionOp::AddToProduct { node, body })).refusal;
        session.pump();
        let after = session.committed_doc().clone();
        let wants = self.wants(had, asked);
        assert_eq!(act.held.is_none(), wants.is_some(), "{what}: {}", act.label);
        let Some(wants) = wants else {
            let held = matches!(refusal, Some(Refusal::InTheProduct { .. }));
            assert!(held && after.bit_eq(doc), "{what}: {refusal:?}");
            return None;
        };
        assert!(refusal.is_none(), "{what}: {refusal:?}");
        let has = shown_by_name(&after);
        assert_eq!(has, wants, "{what}: {}", act.label);
        self.loses_nothing(had, &has, what);
        assert_eq!(said_wrong(doc, &after, &act.label), None, "{what}");
        holds(&session, self.volume(&wants), what);
        does(&mut session, SessionOp::Undo);
        assert!(session.committed_doc().bit_eq(doc), "{what}: undone");
        Some(after)
    }
}

/// `doc`, whose product is a group that lists `entries`.
fn held(doc: &Doc<ProfileProgram>, entries: Vec<Spell<Formula>>) -> Doc<ProfileProgram> {
    let (doc, copy) = placed(doc, entries, 0.1);
    in_the_slot(&doc, copy)
}

/// A group that lists `entries`, in the world `by` along y.
fn placed(
    doc: &Doc<ProfileProgram>,
    entries: Vec<Spell<Formula>>,
    by: f64,
) -> (Doc<ProfileProgram>, RecipeNodeId) {
    let (doc, list) = listing(doc, entries);
    let place = common::world_place(list.into());
    let (doc, copy) = common::inserted(&doc, place, Tol::witness());
    let doc = drawn::pinned(doc, copy, &drawn::translated([0.3, by, 0.0]));
    (doc, copy)
}

fn whole(of: RecipeNodeId) -> Spell<Formula> {
    cells(of, &[], &[])
}

fn itself(of: RecipeNodeId) -> Spell<Formula> {
    Spell::One(BodyRead::plain(Operand::from(of)))
}

/// Three boxes, and a post by itself in their space, above them.
fn boxes_and_a_post() -> (Doc<ProfileProgram>, RecipeNodeId, RecipeNodeId) {
    let mut session = landed(Doc::empty_derived("boxes-and-a-post", Tol::witness()));
    let raw = common::xy_box_in(&mut session, SIZE);
    let family = session_insert(&mut session, row(raw, TargetAxis::X, 3, 0.05));
    session.pump();
    let op = common::place_named(session.committed_doc(), raw, "post");
    let post = session.perform(op).made.expect("a copy");
    session.pump();
    let home = session.committed_doc().node_space(family).expect("a space");
    if session.committed_doc().node_space(post) != Some(home) {
        common::into_space(&mut session, post, home);
        session.pump();
    }
    let doc = session.committed_doc().clone();
    let doc = drawn::pinned(doc, post, &drawn::translated([0.0, 0.0, 0.05]));
    (doc, family, post)
}

const SHELLS: &[(&str, &[&str])] = &[("Shell", &["the pattern of Extrude[*]"])];

/// `entries` of boxes and a shell of each.
fn shells_in(
    what: &str,
    entries: impl Fn(RecipeNodeId, RecipeNodeId) -> Vec<Spell<Formula>>,
) -> (Scene, RecipeNodeId) {
    let (session, f, made) = a_group_with(None, (false, &[Made::EachShell], false));
    let scene = Scene {
        what: what.to_owned(),
        doc: held(session.committed_doc(), entries(f, made[0])),
        pressed: vec![f, made[0]],
        members: vec![0, 1],
        of: SHELLS,
        volumes: &[("Shell", SHELL)],
    };
    (scene, made[0])
}

/// **Three presses in a row, on boxes and a shell of each**. Red if a second press brings, or takes out, a
/// body that it does not name.
#[test]
fn three_presses_move_a_body_each() {
    let (scene, _) = shells_in("whole", |f, _| vec![whole(f)]);
    let presses = scene.holds(&[], 3);
    assert!(presses > 12, "{presses}");
}

/// The same of a list of one box and another, and of one that has a shell; also
/// after an add of every shell.
#[test]
fn two_presses_on_a_list_of_some_move_a_body_each() {
    let (scene, shells) = shells_in("one by one", |f, _| vec![one(f, &[0]), one(f, &[2])]);
    scene.holds(&[shells], 2);
    let a_shell = |f, s| vec![cells(f, &[], &[&[0]]), one(s, &[0])];
    let (scene, shells) = shells_in("a shell", a_shell);
    scene.holds(&[shells], 2);
}

/// **Two features of each**: a split of each shell, where a half takes the
/// place of the box or of its shell, whichever is there, and brings the other
/// half. Red if a press on one feature's body moves more of the other's.
#[test]
fn a_half_takes_the_place_of_what_is_there() {
    let (session, f, made) = a_group_with(None, (false, &[Made::EachShell], false));
    let raw = drawn_of(session.committed_doc(), f);
    let (doc, t) = a_split_of_each(session.committed_doc(), raw, made[0], 0.004);
    let of_shells = Scene {
        what: "a split of each shell".to_owned(),
        doc: held(&doc, vec![whole(f)]),
        pressed: vec![made[0], t],
        members: vec![0, 1],
        of: &[
            ("Shell", &["the pattern of Extrude[*]"]),
            (ABOVE, &["Shell[*]"]),
            (BELOW, &["Shell[*]"]),
        ],
        volumes: &[
            ("Shell", SHELL),
            (ABOVE, 0.6 - 0.8 * 0.8 * 0.4),
            (BELOW, 0.4 - 0.8 * 0.8 * 0.2),
        ],
    };
    of_shells.holds(&[], 2);
}

/// **A group that lists two things**, the boxes and an image of each, with a
/// shell of each box and a split of each image. Red if a press on one feature's
/// body moves a body of the other's.
#[test]
fn a_press_moves_no_body_of_another_feature() {
    let made = [Made::EachShell, Made::EachMirror];
    let (session, f, made) = a_group_with(None, (false, &made, false));
    let raw = drawn_of(session.committed_doc(), f);
    let (doc, t) = a_split_of_each(session.committed_doc(), raw, made[1], 0.024);
    let of_images = Scene {
        what: "boxes and images".to_owned(),
        doc: held(&doc, vec![whole(f), whole(made[1])]),
        pressed: vec![made[0], t],
        members: vec![0, 2],
        of: &[
            ("Shell", &["the pattern of Extrude[*]"]),
            (ABOVE, &["Mirror[*]"]),
            (BELOW, &["Mirror[*]"]),
        ],
        volumes: &[("Shell", SHELL), (ABOVE, 0.6), (BELOW, 0.4)],
    };
    of_images.holds(&[], 2);
}

/// The box that `family` is a pattern of.
fn drawn_of(doc: &Doc<ProfileProgram>, family: RecipeNodeId) -> RecipeNodeId {
    let read = doc.copied_read(family).expect("a pattern");
    doc.operation_of(doc.through_sources(read).read)
        .expect("a box")
}

/// A split of each of `of`, `up` from the foot of the box `raw`.
fn a_split_of_each(
    doc: &Doc<ProfileProgram>,
    raw: RecipeNodeId,
    of: RecipeNodeId,
    up: f64,
) -> (Doc<ProfileProgram>, RecipeNodeId) {
    let plane = common::cut_across(&landed(doc.clone()), raw, up);
    let viewer::session::ToolPlane::Read(tool) = plane else {
        panic!("a plane read")
    };
    of_each(doc, of, |target| Node::Split { target, tool })
}

/// **A body made of several takes the place of each that is listed**: a union
/// of each box with one post, listed or not, and with its own copy in a second
/// pattern. Red if a box is there by itself and in its union, or if a union
/// takes a copy that is another's.
#[test]
fn a_union_takes_the_place_of_each_of_its_bodies() {
    let volumes = &[("Union", 2.0)];
    let (doc, f, post) = boxes_and_a_post();
    let (doc, u) = a_union_with(&doc, f, post);
    let name = viewer::group::named(&doc, &doc.outputs(post));
    assert_eq!(name, "the copy of Extrude");
    let of_post: &[(&str, &[&str])] = &[(
        "Union",
        &["the pattern of Extrude[*]", "the copy of Extrude"],
    )];
    for (what, entries) in [
        ("a union with a post", vec![whole(f)]),
        ("the post listed", vec![whole(f), itself(post)]),
    ] {
        let scene = Scene {
            what: what.to_owned(),
            doc: held(&doc, entries),
            pressed: vec![u],
            members: vec![0, 1, 2],
            of: of_post,
            volumes,
        };
        // Two unions of one post are there together, as they were asked for.
        scene.holds(&[], 2);
    }

    let (doc, f, copies, u) = a_union_with_its_copy();
    let lists = vec![whole(f), one(copies, &[0, 1]), one(copies, &[1, 1])];
    let scene = Scene {
        what: "a union with its copy".to_owned(),
        doc: held(&doc, lists),
        pressed: vec![f, u],
        members: vec![0, 1, 2],
        of: &[(
            "Union",
            &[
                "the pattern of Extrude[*]",
                "the pattern of the pattern of Extrude[*, 1]",
            ],
        )],
        volumes,
    };
    scene.holds(&[], 2);
}

/// **Wherever the product shows them**: in a list that the group's list has,
/// and in a second group. Red if a box stays in one list where its shell comes
/// in another, or if a list that is left with nothing is kept.
#[test]
fn a_shell_takes_the_place_of_a_box_in_any_list() {
    let (session, f, made) = a_group_with(None, (false, &[Made::EachShell], false));
    let (doc, s) = (session.committed_doc(), made[0]);
    let nested = |inner, outer: Vec<Spell<Formula>>| {
        let (doc, list) = listing(doc, inner);
        let first = std::iter::once(itself(list));
        held(&doc, first.chain(outer).collect())
    };
    let two = |a, b| {
        let (doc, a) = placed(doc, a, 0.1);
        let (doc, b) = placed(&doc, b, 0.3);
        let (doc, product) = listing(&doc, vec![itself(a), itself(b)]);
        in_the_slot(&doc, product)
    };
    let but_0 = || cells(f, &[], &[&[0]]);
    for (what, doc) in [
        ("all in the inner", nested(vec![whole(f)], vec![])),
        (
            "box 1 in the inner",
            nested(vec![one(f, &[1])], vec![cells(f, &[], &[&[1]])]),
        ),
        (
            "shell 0 in the inner",
            nested(vec![one(s, &[0])], vec![but_0()]),
        ),
        (
            "shell 0 in the second",
            two(vec![but_0()], vec![one(s, &[0])]),
        ),
        (
            "shell 0 in the first",
            two(vec![one(s, &[0])], vec![but_0()]),
        ),
        (
            "box 2 by itself in the second",
            two(vec![cells(f, &[], &[&[2]])], vec![one(f, &[2])]),
        ),
    ] {
        let scene = Scene {
            what: what.to_owned(),
            doc,
            pressed: vec![s],
            members: vec![0, 1, 2],
            of: SHELLS,
            volumes: &[("Shell", SHELL)],
        };
        scene.holds(&[], 2);
    }
}

/// **A copy that stands on a box that is there is held**, also where another
/// copy of its pattern came before it, and a pattern was made of that. Red if
/// the box is there twice.
#[test]
fn a_copy_on_a_box_is_held_after_another_copy_came() {
    let made = [Made::EachPattern, Made::RowOfLast, Made::ShellOfLast];
    let whole = vec![whole(a_group_of(None, (false, Made::Nothing, false)).1)];
    let (session, _, made) = a_group_with(Some(whole), (false, &made, true));
    let doc = after_adds(session.committed_doc(), &[(made[0], Some(1))]);
    for body in [0, 2, 4] {
        an_add(&doc, (made[0], Some(body)), None, "a copy on a box");
    }
    // The first copies are the boxes, for an add of the whole pattern too.
    let label = an_add(&doc, (made[0], None), Some(6.0), "each copy");
    assert!(label.starts_with("Add the rest of "), "{label}");
}

/// **A half by itself**: with nothing to take the place of, the one that is
/// asked for comes, and where the other half is there beside the box, that one
/// stays as it is. Red if a half comes that nobody asked for, or is there twice.
#[test]
fn a_half_comes_by_itself_where_nothing_gives_way() {
    let (session, f, made) = a_group_with(None, (false, &[Made::EachSplit], false));
    let (doc, t) = (session.committed_doc(), made[0]);
    let but_0 = held(doc, vec![cells(f, &[], &[&[0]])]);
    let after = after_adds(&but_0, &[(t, Some(0))]);
    let shown = |of: &[&str]| -> Shown { of.iter().map(|&of| (of.to_owned(), 1)).collect() };
    let (above, below) = (format!("{ABOVE}[0]"), format!("{BELOW}[0]"));
    let boxes = ["the pattern of Extrude[1]", "the pattern of Extrude[2]"];
    let want = shown(&[&above, boxes[0], boxes[1]]);
    assert_eq!(shown_by_name(&after), want);

    let both = held(doc, vec![whole(f), half_of_0(doc, t, 1)]);
    let label = an_add(&both, (t, Some(0)), Some(3.0), "the other half is there");
    let after = after_adds(&both, &[(t, Some(0))]);
    let want = shown(&[&above, &below, boxes[0], boxes[1]]);
    assert_eq!(shown_by_name(&after), want);
    assert_eq!(said_wrong(&both, &after, &label), None);
}

/// The upper half of box 0, or the lower (`port` 1), of the split `split` of each.
fn half_of_0(doc: &Doc<ProfileProgram>, split: RecipeNodeId, port: usize) -> Spell<Formula> {
    let half = Operand::Var(doc.outputs(split)[port]);
    Spell::One(BodyRead::indexed(half, vec![Formula::count(0)]))
}

/// The groups of the product, by the placements `groups`, and what each shows.
fn shown_in(doc: &Doc<ProfileProgram>, groups: &[RecipeNodeId]) -> Vec<Vec<String>> {
    let shown = |&group: &RecipeNodeId| {
        let entries = viewer::lists::of_the_product(doc).into_iter();
        let is_it = |entry: &viewer::lists::Entry| doc.operation_of(entry.var()) == Some(group);
        if !{ entries }.any(|entry| is_it(&entry)) {
            return Vec::new();
        }
        let alone = in_the_slot(doc, group);
        shown_by_name(&alone).into_keys().collect()
    };
    groups.iter().map(shown).collect()
}

/// `doc` with two groups in the product, which list `a` and `b`, the second
/// where the first is or `apart` from it.
fn two_groups(
    doc: &Doc<ProfileProgram>,
    a: Vec<Spell<Formula>>,
    b: Vec<Spell<Formula>>,
    apart: bool,
) -> (Doc<ProfileProgram>, [RecipeNodeId; 2]) {
    let (doc, a) = listing(doc, a);
    let (doc, b) = listing(&doc, b);
    let place = |doc: &Doc<ProfileProgram>, list: RecipeNodeId| {
        common::inserted(doc, common::world_place(list.into()), Tol::witness())
    };
    let (doc, a) = place(&doc, a);
    let (doc, b) = place(&doc, b);
    let doc = if apart {
        drawn::pinned(doc, b, &drawn::translated([0.3, 0.1, 0.0]))
    } else {
        doc
    };
    let (doc, product) = listing(&doc, vec![itself(a), itself(b)]);
    (in_the_slot(&doc, product), [a, b])
}

/// **Two groups of the product**: the body comes where the first thing that it
/// was made of was, and once. Of two groups that both show the box and stand
/// apart, each has a box of its own, and the first gives its one up; where they
/// stand at one place, both do. A group that is left with nothing is out of the
/// product. Red if the body comes in the other group or in both, or if the
/// second group loses a box that stands elsewhere.
#[test]
fn a_body_comes_once_where_two_groups_show_what_it_is_made_of() {
    let (session, f, made) = a_group_with(None, (false, &[Made::EachShell], false));
    let (doc, s) = (session.committed_doc(), made[0]);
    let boxes = |of: &[i64]| -> Vec<String> {
        let name = |at: &i64| format!("the pattern of Extrude[{at}]");
        of.iter().map(name).collect()
    };
    let shell = |at: i64, with: &[i64]| -> Vec<String> {
        let shell = std::iter::once(format!("Shell[{at}]"));
        shell.chain(boxes(with)).collect()
    };
    let but = |at| vec![cells(f, &[], &[&[at]])];
    // Box 1 is in the second alone, and the first has the other shells already.
    let shells = vec![cells(s, &[], &[&[1]])];
    let (one_each, groups) = two_groups(doc, shells, but(0), true);
    let after = after_adds(&one_each, &[(s, Some(1))]);
    let others = ["Shell[0]", "Shell[2]"].map(str::to_owned).to_vec();
    assert_eq!(shown_in(&after, &groups), [others, shell(1, &[2])]);

    for (apart, want) in [
        (true, [shell(1, &[0]), boxes(&[1, 2])]),
        (false, [shell(1, &[0]), boxes(&[2])]),
    ] {
        let (both, groups) = two_groups(doc, but(2), but(0), apart);
        let after = after_adds(&both, &[(s, Some(1))]);
        assert_eq!(shown_in(&after, &groups), want, "apart: {apart}");
    }

    // A shell in one place and its box in another are two bodies as well.
    let raw = drawn_of(doc, f);
    let (halves, t) = a_split_of_each(doc, raw, s, 0.004);
    let (both, groups) = two_groups(&halves, vec![one(s, &[1])], but(0), true);
    let after = after_adds(&both, &[(t, Some(2))]);
    let split = [format!("{ABOVE}[1]"), format!("{BELOW}[1]")].to_vec();
    assert_eq!(shown_in(&after, &groups), [split, boxes(&[1, 2])]);

    let (doc, f, post) = boxes_and_a_post();
    let (doc, u) = a_union_with(&doc, f, post);
    let (two, groups) = two_groups(&doc, vec![whole(f)], vec![itself(post)], true);
    let label = an_add(
        &two,
        (u, Some(0)),
        Some(4.0),
        "a box and a post in two groups",
    );
    let after = after_adds(&two, &[(u, Some(0))]);
    let first = std::iter::once("Union[0]".to_owned());
    let first: Vec<String> = first.chain(boxes(&[1, 2])).collect();
    assert_eq!(shown_in(&after, &groups), [first, Vec::new()]);
    assert_eq!(said_wrong(&two, &after, &label), None);
    // The same of a list in the group's list, which goes from that.
    let (nested, inner) = listing(&doc, vec![itself(post)]);
    let (nested, outer) = listing(&nested, vec![whole(f), itself(inner)]);
    let nested = held(&nested, vec![itself(outer)]);
    an_add(&nested, (u, Some(0)), Some(4.0), "a post in the inner list");
    let after = after_adds(&nested, &[(u, Some(0))]);
    let entries = viewer::lists::entries(&after, outer).into_iter();
    let inner = after.output(inner, 0).expect("the list stays");
    assert!(!{ entries }.any(|entry| entry.var() == inner));
}

/// A union of each of `f` with `post`.
fn a_union_with(
    doc: &Doc<ProfileProgram>,
    f: RecipeNodeId,
    post: RecipeNodeId,
) -> (Doc<ProfileProgram>, RecipeNodeId) {
    of_each(doc, f, |each| Node::Union {
        members: Bodies::Spelled(vec![Spell::One(each), itself(post)]),
    })
}

/// **A cut's tool stays**: of each box less its copy half a box up, where the
/// group lists both. Red if the copy goes with the box.
#[test]
fn a_cuts_tool_stays_where_the_cut_comes() {
    let mut session = landed(Doc::empty_derived("cuts", Tol::witness()));
    let raw = common::xy_box_in(&mut session, SIZE);
    let f = session_insert(&mut session, row(raw, TargetAxis::X, 3, 0.05));
    session.pump();
    let copies = session_insert(&mut session, row(f, TargetAxis::Z, 2, 0.5 * SIZE[2]));
    session.pump();
    let (doc, cut) = of_each(session.committed_doc(), f, |from| {
        let mut tool = from.at.clone();
        tool.push(Formula::count(1));
        let tool = BodyRead::indexed(Operand::from(copies), tool);
        Node::Subtract {
            from,
            tool: Bodies::Spelled(vec![Spell::One(tool)]),
        }
    });
    let scene = Scene {
        what: "a cut of each".to_owned(),
        doc: held(&doc, vec![whole(f), one(copies, &[0, 1])]),
        pressed: vec![cut],
        members: vec![0, 1],
        of: &[("Subtract", &["the pattern of Extrude[*]"])],
        volumes: &[("Subtract", 0.5)],
    };
    scene.holds(&[], 2);
}

/// **What was made of a box is no other version of it**: with a union of box 0
/// in the group, an add of the whole pattern leaves something of each box. Red
/// if the union and the box each give way to the other, or if one union brings
/// the rest.
#[test]
fn an_add_of_a_pattern_beside_a_union_of_its_box_keeps_both() {
    let (mut session, f, _) = a_group_of(None, (false, Made::Nothing, false));
    let raw = drawn_of(session.committed_doc(), f);
    // One of another pattern of the same box: they are two of its versions.
    let above = session_insert(&mut session, row(raw, TargetAxis::Z, 2, 0.05));
    session.pump();
    let (doc, u) = of_each(session.committed_doc(), f, |each| {
        let other = viewer::combine::member_read(above, &[1]);
        Node::Union {
            members: Bodies::Spelled(vec![Spell::One(each), Spell::One(other)]),
        }
    });
    let doc = held(&doc, vec![whole(f)]);
    let first = after_adds(&doc, &[(u, Some(0))]);
    let boxes = [
        "Union[0]",
        "pattern 1 of Extrude[1]",
        "pattern 1 of Extrude[2]",
    ];
    let shown: Vec<String> = shown_by_name(&first).into_keys().collect();
    assert_eq!(shown, boxes, "one union, and the others as they were");
    let after = after_adds(&first, &[(f, None)]);
    let shown = shown_by_name(&after);
    let of_box = |at: u32| {
        let names = ["Union", "pattern 1 of Extrude"].map(|of| format!("{of}[{at}]"));
        names
            .iter()
            .filter_map(|name| shown.get(name))
            .sum::<usize>()
    };
    assert_eq!([0, 1, 2].map(of_box), [1; 3], "{shown:?}");
}

/// Boxes, a pattern of them, and a union of each with its copy there.
fn a_union_with_its_copy() -> (
    Doc<ProfileProgram>,
    RecipeNodeId,
    RecipeNodeId,
    RecipeNodeId,
) {
    let (session, f, made) = a_group_with(None, (false, &[Made::EachPattern], false));
    let copies = made[0];
    let (doc, u) = of_each(session.committed_doc(), f, |each| {
        let mut copy = each.at.clone();
        copy.push(Formula::count(1));
        let copy = BodyRead::indexed(Operand::from(copies), copy);
        Node::Union {
            members: Bodies::Spelled(vec![Spell::One(each), Spell::One(copy)]),
        }
    });
    (doc, f, copies, u)
}

/// **What a list has twice already stays**: a box and the copy that stands on
/// it, both listed, where the shell of another box comes. Red if an add of one
/// body mends the rest of the list.
#[test]
fn a_box_that_is_listed_twice_stays_so() {
    let made = [Made::EachPattern, Made::EachShell];
    let (session, f, made) = a_group_with(None, (false, &made, false));
    let lists = vec![whole(f), one(made[0], &[0, 0])];
    let doc = held(session.committed_doc(), lists);
    let after = after_adds(&doc, &[(made[1], Some(1))]);
    let shown = shown_by_name(&after);
    let want = [
        "Shell[1]",
        "the pattern of Extrude[0]",
        "the pattern of Extrude[2]",
        "the pattern of the pattern of Extrude[0, 0]",
    ];
    assert_eq!(shown.into_keys().collect::<Vec<_>>(), want);
}

/// A split of each box, and a shell of each upper half.
fn shells_of_upper_halves() -> (
    Doc<ProfileProgram>,
    RecipeNodeId,
    RecipeNodeId,
    RecipeNodeId,
) {
    let made = [Made::EachSplit, Made::ShellOfLast];
    let (session, f, made) = a_group_with(None, (false, &made, false));
    (session.committed_doc().clone(), f, made[0], made[1])
}

/// What the upper half of a box, 6 mm high, keeps in a shell of 2 mm.
const SHELL_ABOVE: f64 = 0.6 - 0.8 * 0.8 * 0.2;

/// **The other half comes with what was made of one**: a shell of the upper half
/// of a box takes the place of the box, and the lower half comes with it, since
/// it would be gone else. Where the box gave way before, or a half is listed, no
/// half comes. Red if the material of the lower half is lost, or comes twice.
#[test]
fn the_other_half_comes_with_a_shell_of_one() {
    let (doc, f, t, s) = shells_of_upper_halves();
    let above = half_of_0(&doc, t, 0);
    let lists = [
        ("whole", vec![whole(f)]),
        ("a half by itself", vec![cells(f, &[], &[&[0]]), above]),
        ("a half beside", vec![whole(f), half_of_0(&doc, t, 1)]),
    ];
    for (what, entries) in lists {
        let scene = Scene {
            what: what.to_owned(),
            doc: held(&doc, entries),
            pressed: vec![t, s],
            members: vec![0],
            of: &[
                ("Shell", &["the above half of Split[*]"]),
                (ABOVE, &["the pattern of Extrude[*]"]),
                (BELOW, &["the pattern of Extrude[*]"]),
            ],
            volumes: &[("Shell", SHELL_ABOVE), (ABOVE, 0.6), (BELOW, 0.4)],
        };
        scene.holds(&[], 2);
    }
    let boxes = held(&doc, vec![whole(f)]);
    let label = an_add(&boxes, (s, Some(0)), Some(2.4 + SHELL_ABOVE), "said");
    let says = "Place Shell[0] and the below half of Split[0] into the world and replace \
                the pattern of Extrude[0] with those in the product";
    assert_eq!(label, says);
}

/// **Of several splits in a row, every other half comes**, and none that a body
/// of the product was made of. Red if a piece of the box is lost, or there twice.
#[test]
fn every_other_half_on_the_way_comes_once() {
    let (doc, f, t, _) = shells_of_upper_halves();
    let raw = drawn_of(&doc, f);
    let (twice, v) = a_split_of_each(&doc, raw, t, 0.007);
    let boxes = held(&twice, vec![whole(f)]);
    for body in [0, 1] {
        an_add(&boxes, (v, Some(body)), Some(3.0), "three pieces of box 0");
    }
    // A shell of the lower half has it.
    let Spell::One(below) = half_of_0(&doc, t, 1) else {
        panic!("one body")
    };
    let shell = Node::shell(below, common::len(0.001), None);
    let (doc, shell) = common::inserted(&doc, shell, Tol::witness());
    let boxes = held(&doc, vec![whole(f), itself(shell)]);
    let shelled = 0.4 - 0.9 * 0.9 * 0.2;
    let want = Some(2.6 + shelled);
    an_add(&boxes, (t, Some(0)), want, "the lower half in its shell");
}

/// **A version of the box had both halves**: where the group lists a shell of
/// each box and an upper half is added, the lower half comes too. Where it lists
/// a shell of each upper half and another is added, no half comes. Red if the rest
/// of a box is lost, or if a half comes that was not there.
#[test]
fn the_other_half_comes_for_another_version_of_the_box() {
    let (doc, _, t, s) = shells_of_upper_halves();
    let (doc, thin) = of_each(&doc, t, |each| Node::shell(each, common::len(0.001), None));
    let upper = held(&doc, vec![whole(s)]);
    let want = 2.0 * SHELL_ABOVE + 0.6 - 0.9 * 0.9 * 0.4;
    an_add(
        &upper,
        (thin, Some(0)),
        Some(want),
        "another shell of the half",
    );

    let made = [Made::EachShell, Made::EachSplit];
    let (session, _, made) = a_group_with(None, (false, &made, false));
    let shells = held(session.committed_doc(), vec![cells(made[0], &[], &[])]);
    let want = Some(2.0 * SHELL + 1.0);
    an_add(
        &shells,
        (made[1], Some(0)),
        want,
        "the box for its shell, in halves",
    );
}

/// `of` spliced into a list, the row at `at` of it or all, less `less`.
fn spliced(of: RecipeNodeId, at: Vec<Formula>, less: &[&[i64]]) -> Spell<Formula> {
    let key = |key: &&[i64]| key.iter().map(|&at| Formula::count(at)).collect();
    let read = BodyRead::indexed(Operand::from(of), at);
    Spell::less(read, less.iter().map(key).collect())
}

/// **Of a union that takes a family by a splice, the members that it takes give
/// way, and no other**: a union of each row of a pattern of the boxes, one of
/// each box with all of that pattern less a copy, and one of a shell of each box
/// with all boxes less one. Red if a body that the union does not have goes with
/// it, or if one that it has stays beside it.
#[test]
fn a_union_of_a_splice_takes_the_place_of_what_it_has() {
    let union = |entries| Node::Union {
        members: Bodies::Spelled(entries),
    };
    let made = [Made::EachPattern, Made::EachShell];
    let (session, f, made) = a_group_with(None, (false, &made, false));
    let (doc, copies, shells) = (session.committed_doc(), made[0], made[1]);
    let boxes = |of: &[i64]| -> Vec<String> {
        let name = |at: &i64| format!("the pattern of Extrude[{at}]");
        of.iter().map(name).collect()
    };
    let copied = |of: &[[i64; 2]]| -> Vec<String> {
        let name = |[a, b]: &[i64; 2]| format!("the pattern of the pattern of Extrude[{a}, {b}]");
        of.iter().map(name).collect()
    };
    let (rows, of_rows) = of_each(doc, f, |each| union(vec![spliced(copies, each.at, &[])]));
    let (most, of_most) = of_each(doc, f, |each| {
        let copies = spliced(copies, Vec::new(), &[&[2, 1]]);
        union(vec![Spell::One(each), copies])
    });
    let (with, of_with) = of_each(doc, shells, |each| {
        union(vec![Spell::One(each), spliced(f, Vec::new(), &[&[1]])])
    });
    let but_1 = || vec![cells(f, &[], &[&[1]])];
    for (what, doc, union, stays, volume) in [
        (
            "a row, of boxes",
            held(&rows, vec![whole(f)]),
            of_rows,
            boxes(&[1, 2]),
            4.0,
        ),
        (
            "a row, of copies",
            held(&rows, vec![whole(copies)]),
            of_rows,
            copied(&[[1, 0], [1, 1], [2, 0], [2, 1]]),
            6.0,
        ),
        (
            "all copies less one",
            held(&most, vec![whole(copies)]),
            of_most,
            copied(&[[2, 1]]),
            6.0,
        ),
        (
            "a shell with boxes less one",
            held(&with, but_1()),
            of_with,
            Vec::new(),
            2.0,
        ),
    ] {
        let label = an_add(&doc, (union, Some(0)), Some(volume), what);
        let after = after_adds(&doc, &[(union, Some(0))]);
        let shown: Vec<String> = shown_by_name(&after).into_keys().collect();
        let first = std::iter::once("Union[0]".to_owned());
        assert_eq!(shown, first.chain(stays).collect::<Vec<_>>(), "{what}");
        assert_eq!(said_wrong(&doc, &after, &label), None, "{what}");
    }
}

/// **A copy that stands on the box is the box**: where a group lists a pattern of
/// the boxes, a shell of box 0 takes the place of the copy there. Red if the
/// shell stands inside its own box.
#[test]
fn a_shell_takes_the_place_of_the_copy_on_its_box() {
    let made = [Made::EachPattern, Made::EachShell];
    let (session, _, made) = a_group_with(None, (false, &made, false));
    let doc = held(session.committed_doc(), vec![whole(made[0])]);
    let label = an_add(&doc, (made[1], Some(0)), Some(5.0 + SHELL), "the copy goes");
    let says = "Place Shell[0] into the world and replace the pattern of the pattern of \
                Extrude[0, 0] with Shell[0] in the product";
    assert_eq!(label, says);
}

/// **A button says that one of two groups gives its box up**, where the other,
/// which stands elsewhere, has the same one still. Red if the box goes unsaid.
#[test]
fn a_box_that_goes_from_one_of_two_groups_is_said() {
    let (session, f, made) = a_group_with(None, (false, &[Made::EachShell], false));
    let whole = || vec![whole(f)];
    let (doc, _) = two_groups(session.committed_doc(), whole(), whole(), true);
    let label = an_add(&doc, (made[0], Some(0)), Some(5.0 + SHELL), "one of two");
    let says = "Place Shell[0] into the world and replace the pattern of Extrude[0] in one group \
                with Shell[0] in the product";
    assert_eq!(label, says);
}

/// **A copy that stands on a box is that box, and no other version of it**: with
/// a union of box 0 and its copy above in the group, the copy that stands on
/// box 0 comes beside the union, as the box does; and an add of the whole
/// pattern takes no union out. Red if the union goes, and its second box with it.
#[test]
fn a_copy_on_a_box_takes_no_union_of_it_out() {
    let (doc, f, copies, u) = a_union_with_its_copy();
    let boxes = held(&doc, vec![whole(f)]);
    let with_one = after_adds(&boxes, &[(u, Some(0))]);
    for (node, what) in [(copies, "the copy on box 0"), (f, "box 0")] {
        an_add(&with_one, (node, Some(0)), Some(5.0), what);
    }
    let with_all = after_adds(&boxes, &[(u, None)]);
    let had = shown_by_name(&with_all);
    let mut session = landed(with_all);
    // Held or not, no union goes.
    let _ = session.perform(SessionOp::AddToProduct {
        node: copies,
        body: None,
    });
    session.pump();
    let has = shown_by_name(session.committed_doc());
    let unions = |shown: &Shown| {
        shown
            .keys()
            .filter(|name| name.starts_with("Union"))
            .count()
    };
    assert_eq!((unions(&had), unions(&has)), (3, 3), "{has:?}");
}

/// **A version of the box that has another body as well stays**, and what is added
/// comes beside it: a union of box 0 and the copy above it, where a shell of either
/// comes. Red if the union goes, and the body that nothing else has with it.
#[test]
fn a_union_stays_where_a_shell_of_one_of_its_bodies_comes() {
    let (doc, f, copies, u) = a_union_with_its_copy();
    let (doc, of_boxes) = a_shell_of_each_of(&doc, f);
    let (doc, of_copies) = a_shell_of_each_of(&doc, copies);
    let with_one = after_adds(&held(&doc, vec![whole(f)]), &[(u, Some(0))]);
    let scene = Scene {
        what: "a union and its shells".to_owned(),
        doc: with_one.clone(),
        pressed: vec![],
        members: vec![],
        of: &[(
            "Union",
            &[
                "the pattern of Extrude[*]",
                "the pattern of the pattern of Extrude[*, 1]",
            ],
        )],
        volumes: &[],
    };
    let had = shown_by_name(&with_one);
    for (add, what) in [
        ((of_boxes, Some(0)), "a shell of box 0"),
        ((of_copies, Some(1)), "a shell of the copy above"),
    ] {
        an_add(&with_one, add, Some(4.0 + SHELL), what);
        let after = after_adds(&with_one, &[add]);
        scene.loses_nothing(&had, &shown_by_name(&after), what);
    }
}

fn a_shell_of_each_of(
    doc: &Doc<ProfileProgram>,
    of: RecipeNodeId,
) -> (Doc<ProfileProgram>, RecipeNodeId) {
    of_each(doc, of, |each| Node::shell(each, common::len(0.002), None))
}

/// **Two unions that share one body stand side by side**, since each has another
/// that the first is not made of; and one goes for another of the same bodies.
/// Red if a box, or the post, is lost.
#[test]
fn unions_that_share_a_body_stand_side_by_side() {
    let (doc, f, post) = boxes_and_a_post();
    let (doc, u) = a_union_with(&doc, f, post);
    let (doc, shells) = a_shell_of_each_of(&doc, f);
    let (doc, v) = a_union_with(&doc, shells, post);
    let doc = held(&doc, vec![whole(f)]);
    let with_one = after_adds(&doc, &[(u, Some(0))]);
    let other = (v, Some(1));
    an_add(
        &with_one,
        other,
        Some(4.0 + SHELL),
        "one post in two unions",
    );
    let same = (v, Some(0));
    an_add(&with_one, same, Some(3.0 + SHELL), "the same two bodies");

    let made = [Made::Union(0, 2), Made::Union(1, 2), Made::Shell(2)];
    let (session, _, made) = a_group_with(Some(vec![whole(f_of_boxes())]), (false, &made, true));
    let with_a = after_adds(session.committed_doc(), &[(made[0], None)]);
    holds(&landed(with_a.clone()), 3.0, "boxes 0 and 2 in one");
    an_add(&with_a, (made[1], None), Some(4.0), "boxes 1 and 2 beside");
    an_add(
        &with_a,
        (made[2], None),
        Some(3.0 + SHELL),
        "a shell of box 2",
    );

    // A row of the first takes its place in the list, and an add of the row has
    // nothing to bring: the second is no version of it.
    let mut session = landed(after_adds(&with_a, &[(made[1], None)]));
    let of_a = session_insert(&mut session, row(made[0], TargetAxis::Y, 2, 0.06));
    session.pump();
    holds(&session, 6.0, "a row of one, and the other");
    let doc = session.committed_doc();
    an_add(doc, (of_a, None), None, "the row is there");
}

/// The pattern of the boxes, as [`a_group_with`] makes it each time.
fn f_of_boxes() -> RecipeNodeId {
    a_group_of(None, (false, Made::Nothing, false)).1
}
