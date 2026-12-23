//! Rows over `crates/viewer/README.md`, *Where a body
//! stands*: names told apart, the caption off every body and still
//! while the camera moves.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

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
    viewer::tree::name_of(doc, node)
}

/// The two halves of one split, each placed once, are two things copied
/// once each: neither copy is numbered, and each says its half.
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
    assert_eq!(
        [name(&doc, up), name(&doc, down)],
        [
            "the copy of the above half of Split",
            "the copy of the below half of Split"
        ]
    );
    let offers =
        viewer::frame::placement_offers(&doc, &viewer::world::RunStanding::healthy(), up, tol);
    let said: Vec<_> = offers.iter().map(|offer| offer.said.as_str()).collect();
    assert_eq!(
        said,
        ["the copy of the above half of Split: a feature on it belongs to this copy alone"],
        "the line under its name says the same name"
    );
}

/// A pattern is one thing, "the pattern of X", counted apart from the
/// single copies of the same body.
///
/// Red if patterns and single copies share one count ("copy 2 of" for
/// the lone copy), or a pattern is named as a copy.
#[test]
fn a_pattern_is_named_as_one_and_counted_apart_from_single_copies() {
    let tol = Tol::witness();
    let (doc, a) = block(
        &Doc::empty_derived("patterns", tol),
        [0.0, 0.0],
        [0.01; 3],
        tol,
    );
    let row = |doc: &D| {
        let along = (pncad::document::TargetAxis::X, 0.02);
        viewer::test_support::row_of_copies(doc, a, 3, along, tol)
    };
    let (doc, first) = row(&doc);
    let (doc, single) = copy(&doc, a.into(), VarId::WORLD, tol);
    assert_eq!(
        [name(&doc, first), name(&doc, single)],
        ["the pattern of Extrude", "the copy of Extrude"]
    );
    let (doc, second) = row(&doc);
    assert_eq!(
        [first, second, single].map(|node| name(&doc, node)),
        [
            "pattern 1 of Extrude",
            "pattern 2 of Extrude",
            "the copy of Extrude"
        ]
    );
}

/// A placement's source is not offered a re-point onto the body it
/// copies already, which would change nothing; another body is offered.
///
/// Red if the button stops asking what the source reads.
#[test]
fn no_repoint_is_offered_onto_the_body_already_copied() {
    let tol = Tol::witness();
    let (doc, a) = block(
        &Doc::empty_derived("repoint", tol),
        [0.0, 0.0],
        [0.01; 3],
        tol,
    );
    let (doc, b) = block(&doc, [0.02, 0.0], [0.01; 3], tol);
    let (doc, placed) = copy(&doc, a.into(), VarId::WORLD, tol);
    let source = doc.copied_read(placed).expect("the copy's source");
    let button = |onto| viewer::frame::repoint_button(&doc, source, onto, tol);
    assert_eq!(button(Some(a)), None, "it copies this body already");
    assert!(
        button(Some(b)).is_some_and(|button| button.op.is_ok()),
        "another body is offered"
    );
    assert!(button(None).is_some(), "and it says what it waits for");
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
    // The body's list of its copies names every copy, standing or not.
    let listed: Vec<RecipeNodeId> = viewer::spaces::copies(&doc, a)
        .into_iter()
        .map(|(copy, _)| copy)
        .collect();
    assert_eq!(listed, [c]);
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
        let mut spaces = vec![(VarId::WORLD, "in the world".to_owned())];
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
                    spaces.push((own, format!("in the space of Block {at}, not in the world")));
                }
                1 => {
                    let (next, room) = inserted(&doc, Node::Space, tol);
                    doc = label(&next, room, format!("Room {at}"));
                    let var = doc.output(room, 0).expect("a space");
                    spaces.push((var, format!("in Room {at}, not in the world")));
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
            assert_eq!(&viewer::tree::said(&said.within()), want, "seed {seed}");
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

#[cfg(feature = "app")]
mod driven {
    use super::{D, Tol, VarId, block, common, copy};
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
            .filter(|run| run.text.ends_with(", not in the world"))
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
    /// near end is behind the eye, and a block beside it, since a picture
    /// of one body has no caption.
    #[test]
    fn no_caption_is_over_a_body_with_part_of_it_behind_the_eye() {
        let tol = pncad::tolerance::witness();
        let (doc, _) = block(
            &Doc::empty_derived("bar", tol),
            [-0.5, -0.02],
            [1.0, 0.04, 0.005],
            tol,
        );
        let (doc, _) = block(&doc, [0.4, 0.3], [0.01; 3], tol);
        let mut d = on("review-behind", doc);
        let (mut shown, mut over) = (0, Vec::new());
        let mid = d.in_viewport(0.5, 0.5).expect("view");
        d.scroll(mid, vec2(0.0, 800.0)).expect("zooms");
        for zoom in 0..2 {
            for tilt in 0..2 {
                for turn in 0..12 {
                    for (_, at) in captions(&d) {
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
        assert!(shown > 0, "the premise: some view is captioned");
        assert!(
            over.is_empty(),
            "{} of {shown} captions over a body: {over:?}",
            over.len()
        );
    }

    /// **A caption has one place while the camera orbits**: over steps of
    /// a few points it moves with what it captions and never to another
    /// side of it. It may go, where its place is taken, and comes back to
    /// the same place.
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
            let (mut jumps, mut shown) = (Vec::new(), 0);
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
                if let (Some(a), Some(b)) = (last, now)
                    && a.distance(b) > 60.0
                {
                    jumps.push((step, a.distance(b).round()));
                }
                shown += usize::from(now.is_some());
                last = now;
            }
            seen.push((zoom, jumps, shown));
            d.scroll(mid, vec2(0.0, 60.0)).expect("zooms");
        }
        assert!(
            seen.iter()
                .all(|(_, jumps, shown)| jumps.is_empty() && *shown > 10),
            "zoom, jumps, frames captioned of 90: {seen:?}"
        );
    }

    /// **A caption does not blink**: over a slow full turn, from a view
    /// where the profile's outline takes its place more than once, it
    /// goes and comes back for a stretch of the turn and never for a
    /// frame or two. A drag shorter than a click's slop orbits nothing,
    /// so each step of 4 points is one of 12 and one back of 8.
    #[test]
    fn a_caption_does_not_blink_over_a_slow_turn() {
        let tol = pncad::tolerance::witness();
        let (doc, _, _) = viewer::test_support::tube_on_an_elbow(tol);
        let mut d = on("review-blink", doc);
        let mid = d.in_viewport(0.5, 0.5).expect("view");
        let orbit = |d: &mut Driver, by| {
            d.drag(mid, mid + by, Button::Middle, Modifiers::NONE, 1)
                .expect("orbits");
        };
        orbit(&mut d, vec2(0.0, 30.0));
        let mut runs: Vec<(bool, usize)> = Vec::new();
        for _ in 0..197 {
            orbit(&mut d, vec2(12.0, 0.0));
            orbit(&mut d, vec2(-8.0, 0.0));
            let drawn = !captions(&d).is_empty();
            match runs.last_mut() {
                Some((was, steps)) if *was == drawn => *steps += 1,
                _ => runs.push((drawn, 1)),
            }
        }
        assert!(runs.len() > 3, "the premise: it goes and comes: {runs:?}");
        // The first and the last are one stretch, cut where the turn
        // starts.
        assert!(
            runs[1..runs.len() - 1].iter().all(|&(_, steps)| steps >= 5),
            "drawn, for how many of 197 steps: {runs:?}"
        );
    }

    /// Three 10 mm blocks in a row, `down` lower in the middle: at the
    /// left one in its own space, at the right a copy in that space, and
    /// between them a copy in the world.
    fn three_in_a_row(down: f64, tol: Tol) -> D {
        let doc = Doc::empty_derived("three", tol);
        let (doc, own) = block(&doc, [0.0, 0.0], [0.01; 3], tol);
        let (doc, right) = block(&doc, [0.04, 0.0], [0.01; 3], tol);
        let (doc, middle) = block(&doc, [0.02, 0.0], [0.01; 3], tol);
        let space = doc.node_space(own).expect("a body's space");
        let (doc, _) = copy(&doc, right.into(), space, tol);
        let (doc, middle) = copy(&doc, middle.into(), VarId::WORLD, tol);
        let pose = pncad::document::Frame {
            columns: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            translation: [0.0, 0.0, -down],
        };
        let opts = pncad::document::EvalOptions::default();
        viewer::test_support::pin(&doc, middle, &pose, &opts, tol)
    }

    /// **A caption is not drawn under a body it does not caption**: with
    /// the row side on, the middle block is what stands over the place
    /// between the other two, level with them, lower or higher, and the
    /// caption would be read as saying the world's block is not in the
    /// world. With the row end on, one of its own is nearest, and it is
    /// drawn.
    #[test]
    fn a_caption_is_not_drawn_under_a_block_in_the_world() {
        let tol = pncad::tolerance::witness();
        for down in [0.0, 0.0002, -0.0002, 0.002, -0.002] {
            let mut d = on("review-three", three_in_a_row(down, tol));
            let mid = d.in_viewport(0.5, 0.5).expect("view");
            let mut turned = |steps: usize| {
                for _ in 0..steps {
                    d.drag(
                        mid,
                        mid + vec2(8.0, 0.0),
                        Button::Middle,
                        Modifiers::NONE,
                        1,
                    )
                    .expect("orbits");
                }
                captions(&d).len()
            };
            assert_eq!(turned(8), 0, "side on, the middle {down} m lower");
            assert_eq!(turned(17), 1, "end on, the middle {down} m lower");
        }
    }

    /// **No caption stands under a body of another space**: `A` at the
    /// left in its own space, a copy of `B` at the right in `A`'s, and a
    /// copy of `W` between them in the world. What a person reads a caption
    /// as naming is the body right over it, so where that is `W` alone the
    /// caption says of a body in the world that it is not there.
    ///
    /// Red while a caption is centred under the box about all its space's
    /// bodies whatever stands in the gap.
    #[test]
    fn no_caption_is_under_a_body_of_another_space() {
        use pncad::document::VarId;
        let tol = pncad::tolerance::witness();
        let (doc, a) = block(
            &Doc::empty_derived("between", tol),
            [-0.04, 0.0],
            [0.01; 3],
            tol,
        );
        let (doc, b) = block(&doc, [0.03, 0.0], [0.01; 3], tol);
        let (doc, w) = block(&doc, [-0.005, 0.0], [0.01; 3], tol);
        let into = doc.node_space(a).expect("a space");
        let (doc, _) = super::copy(&doc, b.into(), into, tol);
        let (doc, world) = super::copy(&doc, w.into(), VarId::WORLD, tol);
        let mut d = on("review-between", doc);
        let mid = d.in_viewport(0.5, 0.5).expect("view");
        d.drag(
            mid,
            mid + vec2(0.0, -57.0),
            Button::Middle,
            Modifiers::NONE,
            1,
        )
        .expect("tilts");
        let (mut shown, mut under) = (0, Vec::new());
        for step in 0..30 {
            d.drag(
                mid,
                mid + vec2(6.0, 0.0),
                Button::Middle,
                Modifiers::NONE,
                1,
            )
            .expect("orbits");
            for (_, at) in captions(&d) {
                shown += 1;
                // The first body straight over the caption's middle.
                for up in 1..12u8 {
                    let p = at.center_top() - vec2(0.0, 10.0 * f32::from(up));
                    d.click_at(p, Button::Primary, Modifiers::NONE, 1)
                        .expect("clicks");
                    if let Some(node) = d.session().selection().seat_node() {
                        if node == world {
                            under.push((step, at));
                        }
                        break;
                    }
                }
            }
        }
        assert!(
            under.is_empty(),
            "{} of {shown} captions of A's space stand under the world's body, the first {:?}",
            under.len(),
            under.first()
        );
    }

    /// **A line that names a space by the variable's name still says who
    /// else stands there**: a copy in `A`'s space, that space named
    /// `bench`. The name says nothing of `A`, so `A` is among "with".
    ///
    /// Red while the space's owner is left out whatever the space is
    /// named by.
    #[test]
    fn a_named_spaces_owner_is_said_to_stand_there() {
        use pncad::document::{DocEdit, Label, VarName};
        let tol = pncad::tolerance::witness();
        let (doc, a) = block(
            &Doc::empty_derived("named", tol),
            [0.0, 0.0],
            [0.01; 3],
            tol,
        );
        let (doc, b) = block(&doc, [0.02, 0.0], [0.01; 3], tol);
        let into = doc.node_space(a).expect("a space");
        let (doc, copied) = super::copy(&doc, b.into(), into, tol);
        let label = |doc: &D, node, text| {
            let label = Some(Label::new(text).expect("a label"));
            super::edited(doc, DocEdit::SetLabel { node, label }, tol).0
        };
        let doc = label(&label(&doc, a, "Left"), copied, "Right");
        let name = Some(VarName::new("bench").expect("a name"));
        let named = DocEdit::RenameVar {
            var: into.into(),
            name,
        };
        let (doc, _) = super::edited(&doc, named, tol);
        let mut d = on("review-named", doc);
        for nth in 0.. {
            d.click("Right", nth).expect("a box selects it");
            if d.session().selection() == &Selection::Node(copied) {
                break;
            }
        }
        assert!(
            d.shows("in `bench`, not in the world, with Left"),
            "{}",
            d.dump()
        );
    }

    /// `points`, in millimetres, extruded 6 mm in a space of its own, and
    /// a 12 mm block with its low corner at `at` placed in the world.
    fn hollow(points: &[(f64, f64)], at: [f64; 2], tol: Tol) -> (D, pncad::document::RecipeNodeId) {
        use pncad::document::{LoopProgram, Node, ProfileProgram};
        use viewer::test_support::{inserted, len};
        let corners = points.iter().map(|&(x, y)| (x * 1e-3, y * 1e-3));
        let (doc, profile) = inserted(
            &Doc::empty_derived("hollow", tol),
            Node::Profile(ProfileProgram {
                loops: vec![LoopProgram::polygon(corners).expect("finite corners")],
                ids: Vec::new(),
                on: None,
            }),
            tol,
        );
        let (doc, _) = inserted(
            &doc,
            Node::Extrude {
                profile: profile.into(),
                distance: len(0.006),
            },
            tol,
        );
        let (doc, middle) = block(&doc, at, [0.012, 0.012, 0.006], tol);
        copy(&doc, middle.into(), VarId::WORLD, tol)
    }

    /// **No caption stands under a body in the hollow of the one it
    /// captions**: an L and an arch, each in a space of its own, and in
    /// the hollow of each a block in the world, over a full turn. The
    /// body a click meets first straight over the caption's middle is
    /// the one it is read as naming.
    ///
    /// Red while a body is taken to reach down as far as the box about
    /// its face does, where the body itself is not over the caption or
    /// is behind the block.
    #[test]
    fn no_caption_is_under_a_body_in_the_hollow_of_its_own() {
        let tol = pncad::tolerance::witness();
        let ell = [
            (0.0, 0.0),
            (50.0, 0.0),
            (50.0, 6.0),
            (6.0, 6.0),
            (6.0, 50.0),
            (0.0, 50.0),
        ];
        let arch = [
            (0.0, 0.0),
            (6.0, 0.0),
            (6.0, 40.0),
            (54.0, 40.0),
            (54.0, 0.0),
            (60.0, 0.0),
            (60.0, 46.0),
            (0.0, 46.0),
        ];
        let mut seen = Vec::new();
        for (name, points, at) in [
            ("L", ell.as_slice(), [0.022, 0.022]),
            ("arch", arch.as_slice(), [0.024, 0.018]),
        ] {
            let (doc, world) = hollow(points, at, tol);
            let mut d = on(&format!("review-hollow-{name}"), doc);
            let mid = d.in_viewport(0.5, 0.5).expect("view");
            let (mut shown, mut under) = (0, Vec::new());
            for step in 0..24 {
                d.drag(
                    mid,
                    mid + vec2(30.0, 0.0),
                    Button::Middle,
                    Modifiers::NONE,
                    1,
                )
                .expect("orbits");
                for (_, at) in captions(&d) {
                    shown += 1;
                    for up in 2..60u8 {
                        let p = at.center_top() - vec2(0.0, 4.0 * f32::from(up));
                        d.click_at(p, Button::Primary, Modifiers::NONE, 1)
                            .expect("clicks");
                        if let Some(node) = d.session().selection().seat_node() {
                            if node == world {
                                under.push(step);
                            }
                            break;
                        }
                    }
                    d.key(eframe::egui::Key::Escape, Modifiers::NONE)
                        .expect("lets go");
                }
            }
            seen.push((name, shown, under));
        }
        assert!(
            seen.iter()
                .all(|(_, shown, under)| *shown > 0 && under.is_empty()),
            "scene, captions shown, steps of 24 where the world's block is the first body over \
             it: {seen:?}"
        );
    }

    /// **Captions of several spaces hold still over a slow turn**: four
    /// blocks in a row, each in a space of its own. As
    /// `a_caption_does_not_blink_over_a_slow_turn` asks of one caption:
    /// none goes or comes for under five steps, and none moves by a
    /// caption's height or more between two steps.
    ///
    /// Red while a caption stacked under another moves up when the other
    /// goes.
    #[test]
    fn captions_of_four_spaces_hold_still_over_a_slow_turn() {
        use pncad::document::{DocEdit, Label};
        use std::collections::BTreeMap;
        let tol = pncad::tolerance::witness();
        let mut doc = Doc::empty_derived("four", tol);
        for i in 0..4u8 {
            let (next, node) = block(&doc, [0.02 * f64::from(i), 0.0], [0.01; 3], tol);
            let label = Some(Label::new(&format!("Block {i}")).expect("a label"));
            doc = super::edited(&next, DocEdit::SetLabel { node, label }, tol).0;
        }
        let mut d = on("review-four", doc);
        let mid = d.in_viewport(0.5, 0.5).expect("view");
        let orbit = |d: &mut Driver, by| {
            d.drag(mid, mid + by, Button::Middle, Modifiers::NONE, 1)
                .expect("orbits");
        };
        let mut runs: BTreeMap<String, Vec<(bool, usize)>> = BTreeMap::new();
        let mut last: BTreeMap<String, Rect> = BTreeMap::new();
        let mut moved = Vec::new();
        for step in 0..197 {
            orbit(&mut d, vec2(12.0, 0.0));
            orbit(&mut d, vec2(-8.0, 0.0));
            let now: BTreeMap<String, Rect> = captions(&d).into_iter().collect();
            for i in 0..4 {
                let text = format!("in the space of Block {i}, not in the world");
                let drawn = now.contains_key(&text);
                if let (Some(was), Some(is)) = (last.get(&text), now.get(&text)) {
                    let down = is.top() - was.top();
                    if down.abs() >= was.height() {
                        moved.push((step, i, down.round()));
                    }
                }
                let runs = runs.entry(text).or_default();
                match runs.last_mut() {
                    Some((was, steps)) if *was == drawn => *steps += 1,
                    _ => runs.push((drawn, 1)),
                }
            }
            last = now;
        }
        let short: Vec<_> = runs
            .values()
            .flat_map(|runs| runs.iter().skip(1).rev().skip(1))
            .filter(|(_, steps)| *steps < 5)
            .collect();
        assert!(
            short.is_empty() && moved.is_empty(),
            "stretches under five steps {short:?}; moved a line or more (step, block, points) \
             {moved:?}; drawn, for how many of 197 steps {runs:?}"
        );
    }
}
