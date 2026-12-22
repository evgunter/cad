//! Reviewer's rows over `crates/viewer/README.md`, *Where a body
//! stands*: names told apart, the caption off every body and still
//! while the camera moves.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]
#![allow(clippy::print_stderr)]

use crate::common;
use pncad::document::{
    BodyRead, Doc, DocEdit, Node, Operand, ProfileProgram, RecipeNodeId, VarId, stand,
};
use pncad::geom_core::Tol;
use viewer::test_support::{edited, inserted, len, rectangle};

type D = Doc<ProfileProgram>;

fn block(doc: &D, at: [f64; 2], size: [f64; 3], tol: Tol) -> (D, RecipeNodeId) {
    let (doc, profile) = inserted(doc, rectangle(at, size[0], size[1]), tol);
    inserted(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(size[2]),
        },
        tol,
    )
}

fn copy(doc: &D, read: Operand, into: VarId, tol: Tol) -> (D, RecipeNodeId) {
    inserted(
        doc,
        Node::place(BodyRead::plain(read), Operand::Var(into), stand().bundle()),
        tol,
    )
}

fn name(doc: &D, node: RecipeNodeId) -> String {
    viewer::tree::spelled(&doc.spoken(node))
}

/// Two placements of two different unlabelled bodies read differently.
#[test]
fn copies_of_two_unlabelled_bodies_are_told_apart() {
    let tol = Tol::witness();
    let (doc, a) = block(&Doc::empty_derived("two", tol), [0.0, 0.0], [0.01; 3], tol);
    let (doc, b) = block(&doc, [0.02, 0.0], [0.01; 3], tol);
    let (doc, ca) = copy(&doc, a.into(), VarId::WORLD, tol);
    let (doc, cb) = copy(&doc, b.into(), VarId::WORLD, tol);
    assert_ne!(name(&doc, ca), name(&doc, cb));
}

/// The two halves of one split, each placed once, are not numbered as
/// copies of one thing: `SpokenCopy::which` counts "the placements
/// copying the same thing".
#[test]
fn copies_of_a_splits_two_halves_are_not_copies_of_one_thing() {
    let tol = Tol::witness();
    let (doc, a) = block(
        &Doc::empty_derived("halves", tol),
        [0.0, 0.0],
        [0.01; 3],
        tol,
    );
    let tool =
        editor_core::test_support::plane_on(&doc, a, [0.0, 0.0, 0.005], [0.0, 0.0, 1.0], tol);
    let (doc, split) = inserted(
        &doc,
        Node::Split {
            target: a.into(),
            tool,
        },
        tol,
    );
    let half = |h: pncad::select::SplitHalf| Operand::output(split, h.port());
    let (doc, up) = copy(
        &doc,
        half(pncad::select::SplitHalf::Above),
        VarId::WORLD,
        tol,
    );
    let (doc, down) = copy(
        &doc,
        half(pncad::select::SplitHalf::Below),
        VarId::WORLD,
        tol,
    );
    let which = |node| doc.spoken(node).copy().expect("a copy").which();
    eprintln!("{} / {}", name(&doc, up), name(&doc, down));
    assert_eq!([which(up), which(down)], [None, None]);
}

/// Two unlabelled `new_space()`s are told apart by where a body stands.
#[test]
fn two_new_spaces_are_told_apart() {
    let tol = Tol::witness();
    let (doc, a) = block(
        &Doc::empty_derived("spaces", tol),
        [0.0, 0.0],
        [0.01; 3],
        tol,
    );
    let mut doc = doc;
    let mut said = Vec::new();
    for _ in 0..2 {
        let (next, space) = inserted(&doc, Node::Space, tol);
        let var = next.output(space, 0).expect("a space");
        let (next, c) = copy(&next, a.into(), var, tol);
        doc = next;
        said.push(viewer::tree::said(
            &viewer::spaces::Stands::of(&doc, c)
                .expect("stands")
                .line(&doc, &[], c),
        ));
    }
    eprintln!("{said:?}");
    assert_ne!(said[0], said[1]);
}

/// Copies of copies and of patterns are said without a doubled noun.
#[test]
fn a_copy_of_a_copy_is_said_without_a_doubled_noun() {
    let tol = Tol::witness();
    let (doc, a) = block(
        &Doc::empty_derived("names", tol),
        [0.0, 0.0],
        [0.01; 3],
        tol,
    );
    let (doc, one) = copy(&doc, a.into(), VarId::WORLD, tol);
    let (doc, row) = viewer::test_support::row_of_copies(
        &doc,
        a,
        3,
        (pncad::document::TargetAxis::X, 0.05),
        tol,
    );
    let (doc, row2) = viewer::test_support::row_of_copies(
        &doc,
        one,
        3,
        (pncad::document::TargetAxis::Y, 0.05),
        tol,
    );
    let mut doc = doc;
    let mut last = one;
    let mut all = vec![a, one, row, row2];
    for _ in 0..4 {
        let (next, c) = copy(&doc, last.into(), VarId::WORLD, tol);
        doc = next;
        last = c;
        all.push(c);
    }
    for n in &all {
        eprintln!("{}", name(&doc, *n));
    }
    let longest = all.iter().map(|&n| name(&doc, n).len()).max();
    let doubled = all
        .iter()
        .map(|&n| name(&doc, n))
        .find(|said| said.contains("the copy of the copy of"));
    eprintln!("longest {longest:?}");
    assert_eq!(doubled, None, "a doubled noun");
}

/// A copy whose target's owner is deleted is still in its body's list of
/// copies.
#[test]
fn a_copy_whose_space_is_deleted_is_still_listed() {
    let tol = Tol::witness();
    let (doc, a) = block(&Doc::empty_derived("gone", tol), [0.0, 0.0], [0.01; 3], tol);
    let (doc, b) = block(&doc, [0.02, 0.0], [0.01; 3], tol);
    let into = doc.node_space(b).expect("a space");
    let (doc, c) = copy(&doc, a.into(), into, tol);
    let (doc, _) = edited(&doc, DocEdit::DeleteNode { id: b }, tol);
    let stands = viewer::spaces::Stands::of(&doc, c);
    eprintln!(
        "{:?} copies {:?}",
        stands.map(|s| viewer::tree::said(&s.said())),
        viewer::spaces::copies(&doc, a)
            .iter()
            .map(|(_, s)| viewer::tree::said(s))
            .collect::<Vec<_>>()
    );
    // The body's list of its copies names every copy, standing or not.
    assert_eq!(viewer::spaces::copies(&doc, a).len(), 1);
}

/// **What is said is where the body was put**, over generated
/// documents: each construction in its own space, each copy in the
/// target it was given (the world, another body's space, a
/// `new_space()`), a union and a split in their operands'. Every body is
/// labelled as the viewer labels it, and no two copies read alike.
#[test]
fn every_generated_body_is_said_where_it_was_put_and_no_two_copies_alike() {
    use pncad::document::{Bodies, Label};
    let tol = Tol::witness();
    let mut alike = Vec::new();
    for seed in 1..60u64 {
        let mut state = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let mut pick = |n: usize| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            usize::try_from(state >> 33).expect("fits") % n
        };
        let mut doc: D = Doc::empty_derived("generated", tol);
        // Each body, and the space it was put in.
        let mut put: Vec<(RecipeNodeId, VarId)> = Vec::new();
        let mut spaces = vec![(VarId::WORLD, "the world".to_owned())];
        let label = |doc: &D, node, text: String| {
            edited(
                doc,
                DocEdit::SetLabel {
                    node,
                    label: Some(Label::new(&text).expect("a label")),
                },
                tol,
            )
            .0
        };
        for at in 0..14 {
            match if put.is_empty() { 0 } else { pick(6) } {
                0 => {
                    let x = f64::from(at) * 0.02;
                    let (next, body) = block(&doc, [x, 0.0], [0.01; 3], tol);
                    doc = label(&next, body, format!("Block {at}"));
                    let own = doc.node_space(body).expect("a construction has a space");
                    put.push((body, own));
                    spaces.push((own, format!("the space of Block {at}, not the world")));
                }
                1 => {
                    let (next, room) = inserted(&doc, Node::Space, tol);
                    doc = label(&next, room, format!("Room {at}"));
                    let var = doc.output(room, 0).expect("a space");
                    spaces.push((var, format!("Room {at}, not the world")));
                }
                2 => {
                    let (a, space) = put[pick(put.len())];
                    let Some(&(b, _)) = put.iter().find(|&&(b, s)| b != a && s == space) else {
                        continue;
                    };
                    let (next, union) = inserted(
                        &doc,
                        Node::Union {
                            members: Bodies::spelled(vec![
                                Operand::Node(a).into(),
                                Operand::Node(b).into(),
                            ]),
                        },
                        tol,
                    );
                    doc = label(&next, union, format!("Union {at}"));
                    put.push((union, space));
                }
                _ => {
                    let (source, _) = put[pick(put.len())];
                    let into = spaces[pick(spaces.len())].0;
                    // A repeated read shares its source by a name.
                    let edit = DocEdit::InsertNode {
                        node: Box::new(Node::place(
                            BodyRead::plain(Operand::Node(source)),
                            Operand::Var(into),
                            stand().bundle(),
                        )),
                        fresh: Vec::new(),
                    };
                    let Ok(applied) = doc.apply(&edit, tol) else {
                        continue;
                    };
                    doc = applied.doc;
                    put.push((*doc.ids().last().expect("inserted"), into));
                }
            }
        }
        for &(node, space) in &put {
            let want = &spaces
                .iter()
                .find(|(var, _)| *var == space)
                .expect("a space")
                .1;
            let said = viewer::spaces::Stands::of(&doc, node).expect("a body stands somewhere");
            assert_eq!(&viewer::tree::said(&said.said()), want, "seed {seed}");
        }
        for (i, &(a, _)) in put.iter().enumerate() {
            for &(b, _) in &put[i + 1..] {
                if name(&doc, a) == name(&doc, b) {
                    alike.push((seed, name(&doc, a)));
                }
            }
        }
    }
    assert!(alike.is_empty(), "{} pairs alike: {alike:?}", alike.len());
}

/// Speaking every node costs near-linear time in the copies: the chrome
/// says them on every frame.
#[test]
fn speaking_a_document_of_many_copies_is_not_quadratic() {
    let tol = Tol::witness();
    let time = |n: usize| {
        let (mut doc, a) = block(&Doc::empty_derived("many", tol), [0.0, 0.0], [0.01; 3], tol);
        for _ in 0..n {
            doc = copy(&doc, a.into(), VarId::WORLD, tol).0;
        }
        let ids = doc.ids();
        let start = std::time::Instant::now();
        for &id in &ids {
            core::hint::black_box(doc.spoken(id));
        }
        start.elapsed().as_secs_f64()
    };
    let (small, large) = (time(40), time(240));
    eprintln!("40 copies {small:.4}s, 240 copies {large:.4}s");
    assert!(
        large < small * 18.0,
        "6x the copies cost {}x",
        large / small
    );
}

#[cfg(feature = "app")]
mod driven {
    use super::{D, block, common};
    use eframe::egui::{Modifiers, PointerButton as Button, Rect, vec2};
    use pncad::document::Doc;
    use viewer::app::drive::Driver;
    use viewer::session::Selection;

    fn on(label: &str, doc: D) -> Driver {
        let tol = pncad::tolerance::witness();
        // From a file: a document whose product is empty opens so.
        let dir = common::tempdir(label);
        let path = dir.join("d.pncad");
        viewer::docio::save(
            &path,
            &doc,
            pncad::workspace::Replaces::Overwrite,
            &[],
            pncad::workspace::Missing::Refuse,
            tol,
        )
        .expect("saves");
        let mut d = Driver::start(dir.join("prefs.toml"), tol).expect("starts");
        d.open(&path).expect("opens");
        d.settle().expect("settles");
        d
    }

    fn captions(d: &Driver) -> Vec<(String, Rect)> {
        let view = d.viewport().expect("a view");
        d.screen()
            .iter()
            .filter(|run| run.text.ends_with(", not the world"))
            .filter_map(|run| Some((run.text.clone(), run.visible()?)))
            .filter(|(_, at)| view.contains_rect(*at))
            .collect()
    }

    /// The body under some point of `at`, by clicking a grid over it.
    fn covered(d: &mut Driver, at: Rect) -> bool {
        for ix in 0..5u8 {
            for iy in 0..3u8 {
                let p = at.lerp_inside(vec2(f32::from(ix) / 4.0, f32::from(iy) / 2.0));
                d.click_at(p, Button::Primary, Modifiers::NONE, 1)
                    .expect("clicks");
                if d.session().selection() != &Selection::None {
                    return true;
                }
            }
        }
        false
    }

    /// **No caption stands over a body from close up**: a long bar in its
    /// own space, seen along its length from a camera low over it, so its
    /// near end is behind the eye.
    #[test]
    fn no_caption_is_over_a_body_with_part_of_it_behind_the_eye() {
        let tol = pncad::tolerance::witness();
        let (doc, _) = block(
            &Doc::empty_derived("bar", tol),
            [-0.5, -0.02],
            [1.0, 0.04, 0.005],
            tol,
        );
        let mut d = on("review-behind", doc);
        let (mut shown, mut none, mut over) = (0, 0, Vec::new());
        let mid = d.in_viewport(0.5, 0.5).expect("view");
        d.scroll(mid, vec2(0.0, 800.0)).expect("zooms");
        for zoom in 0..2 {
            for tilt in 0..2 {
                for turn in 0..12 {
                    let found = captions(&d);
                    if found.is_empty() {
                        none += 1;
                    }
                    for (_, at) in found {
                        shown += 1;
                        if covered(&mut d, at) {
                            over.push((zoom, tilt, turn, at));
                        }
                    }
                    d.drag(
                        mid,
                        mid + vec2(60.0, 0.0),
                        Button::Middle,
                        Modifiers::NONE,
                        1,
                    )
                    .expect("orbits");
                }
                let by = if zoom % 2 == 0 { -35.0 } else { 35.0 };
                d.drag(mid, mid + vec2(0.0, by), Button::Middle, Modifiers::NONE, 1)
                    .expect("tilts");
            }
            d.scroll(mid, vec2(0.0, 400.0)).expect("zooms");
        }
        eprintln!("shown {shown}, none {none}, over {over:?}");
        assert!(shown > 0, "the premise: some view is captioned");
        assert!(
            over.is_empty(),
            "{} of {shown} captions over a body: {over:?}",
            over.len()
        );
    }

    /// **A caption keeps its side of its body while the camera orbits**:
    /// over steps of a few points it neither jumps nor blinks.
    #[test]
    fn a_caption_does_not_jump_while_orbiting() {
        let tol = pncad::tolerance::witness();
        let (doc, _, _) = viewer::test_support::tube_on_an_elbow(tol);
        let mut d = on("review-jump", doc);
        let mid = d.in_viewport(0.5, 0.5).expect("view");
        d.scroll(mid, vec2(0.0, 60.0)).expect("zooms");
        let mut seen = Vec::new();
        for zoom in 0..2 {
            let mut last: Option<eframe::egui::Pos2> = None;
            let (mut jumps, mut blinks, mut none) = (Vec::new(), 0, 0);
            for step in 0..90 {
                let down = if step % 60 < 30 { 3.0 } else { -3.0 };
                d.drag(
                    mid,
                    mid + vec2(8.0, down),
                    Button::Middle,
                    Modifiers::NONE,
                    1,
                )
                .expect("orbits");
                let now = captions(&d).first().map(|(_, at)| at.center());
                match (last, now) {
                    (Some(a), Some(b)) if a.distance(b) > 60.0 => {
                        jumps.push((step, a.distance(b).round()));
                    }
                    (Some(_), None) => blinks += 1,
                    _ => {}
                }
                none += usize::from(now.is_none());
                last = now;
            }
            seen.push((zoom, jumps, blinks, none));
            d.scroll(mid, vec2(0.0, 60.0)).expect("zooms");
        }
        eprintln!("zoom, jumps, blinks, frames with none: {seen:?}");
        assert!(
            seen.iter()
                .all(|(_, jumps, blinks, _)| jumps.is_empty() && *blinks == 0),
            "{seen:?}"
        );
    }

    /// Two bodies in one named-alike pair of spaces are captioned in
    /// words a person can tell apart.
    #[test]
    fn two_unlabelled_bodies_own_spaces_are_captioned_apart() {
        let tol = pncad::tolerance::witness();
        let (doc, _) = block(&Doc::empty_derived("pair", tol), [0.0, 0.0], [0.01; 3], tol);
        let (doc, _) = block(&doc, [0.03, 0.0], [0.01; 3], tol);
        let d = on("review-pair", doc);
        let found = captions(&d);
        eprintln!("{found:?}");
        let mut words: Vec<&str> = found.iter().map(|(text, _)| text.as_str()).collect();
        words.dedup();
        assert_eq!(found.len(), 2, "the premise: both are captioned");
        assert_eq!(words.len(), 2, "{found:?}");
    }
}
