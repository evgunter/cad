//! **The caption of each space the picture shows that is not the
//! world** (GUI-DESIGN G6): the picture draws every space where the
//! recipe stands it, so a body in a space of its own looks as if it
//! stood among the world's. Its space is said under it, in the words
//! every pane says it in ([`crate::spaces::Stands`]).
//!
//! **Only where a picture can be misread**: one body stands beside
//! nothing, and bodies that are all in the world stand where they look
//! to ([`PickIndex::mixes_spaces`]). There nothing here reads a mesh.
//!
//! **A caption has one place, under what it captions, or it is not
//! drawn** ([`place`]), read off this frame alone: the selected body's
//! Properties say its space whether the picture does or not. Under a
//! body of another space it would be read as that body's, so it is not
//! drawn there either.
//!
//! Module kind: **driver** (`crates/viewer/README.md`, Module
//! boundaries).

use std::collections::BTreeMap;

use eframe::egui;
use pncad::document::VarId;
use pncad::geom_core::Point3;

use crate::camera::Camera;
use crate::display::DisplayView;
use crate::input::ViewportSize;
use crate::pickindex::PickIndex;
use crate::spaces::Stands;

/// The gap a caption keeps from everything it stands clear of and from
/// the viewport's edge.
const GAP: f32 = 8.0;

/// The widest a caption runs before it wraps: a label is as long as its
/// author made it.
const WIDTH: f32 = 260.0;

/// **What is drawn, as the viewport sees it**: a box about each drawn
/// face, in points, with the space its body stands in, and the spaces
/// other than the world, each with the box about its bodies.
struct Seen {
    faces: Vec<(Option<VarId>, egui::Rect)>,
    spaces: BTreeMap<VarId, egui::Rect>,
}

/// A frame's camera, over the viewport `rect` of the window.
#[derive(Clone, Copy)]
pub(super) struct Eye<'a> {
    pub(super) camera: &'a Camera,
    pub(super) rect: egui::Rect,
    pub(super) viewport: ViewportSize,
    pub(super) pixels_per_point: f64,
}

impl Eye<'_> {
    /// How far past the near plane `p` is.
    fn past(&self, p: Point3<f64>) -> f64 {
        (p - self.camera.eye()).dot(self.camera.forward()) - self.camera.near()
    }

    /// Where `p`, past the near plane, is on the window, in points.
    fn at(&self, p: Point3<f64>) -> Option<egui::Pos2> {
        let ndc = self.camera.project(p, self.viewport.aspect()?).ok()??;
        let px = self.viewport.cursor_of([ndc[0], ndc[1]])?;
        Some(on_screen(self.rect, px, self.pixels_per_point))
    }

    /// The part of `from`–`to` at the near plane or past it, in points
    /// on the window; `None` where all of it is nearer, which the
    /// picture draws none of.
    fn leg(&self, from: Point3<f64>, to: Point3<f64>) -> Option<[egui::Pos2; 2]> {
        let clipped = match (self.past(from), self.past(to)) {
            (a, b) if a < 0.0 && b < 0.0 => return None,
            (a, b) if a < 0.0 => [from + (to - from) * (a / (a - b)), to],
            (a, b) if b < 0.0 => [from, from + (to - from) * (a / (a - b))],
            _ => [from, to],
        };
        let [Some(from), Some(to)] = clipped.map(|p| self.at(p)) else {
            return None;
        };
        Some([from, to])
    }

    /// What the view shows of the box with these corners, bit `k` of a
    /// corner's place its side along axis `k`. With every corner past the
    /// near plane they are its ends, eight projections in place of its
    /// twelve edges' twenty-four, on every drawn face of every frame.
    fn boxed(&self, corners: &[Point3<f64>; 8]) -> Option<egui::Rect> {
        if corners.iter().all(|&p| self.past(p) >= 0.0) {
            let mut held = egui::Rect::NOTHING;
            corners
                .iter()
                .filter_map(|&p| self.at(p))
                .for_each(|end| held.extend_with(end));
            return held
                .intersects(self.rect)
                .then(|| held.intersect(self.rect));
        }
        let ends: Vec<egui::Pos2> = (0..8usize)
            .flat_map(|from| (0..3).map(move |axis| (from, from | 1 << axis)))
            .filter(|(from, to)| from != to)
            .filter_map(|(from, to)| self.leg(corners[from], corners[to]))
            .flatten()
            .collect();
        let held = egui::Rect::from_points(&ends);
        (!ends.is_empty() && held.intersects(self.rect)).then(|| held.intersect(self.rect))
    }
}

/// What the picture shows of `index` under `display`, `None` where no
/// space needs saying.
fn seen(index: &PickIndex, display: &DisplayView, eye: Eye<'_>) -> Option<Seen> {
    if !index.mixes_spaces(display) {
        return None;
    }
    let mut seen = Seen {
        faces: Vec::new(),
        spaces: BTreeMap::new(),
    };
    for part in index.drawn_boxes(display) {
        for face in part.faces.iter().filter_map(|face| eye.boxed(face)) {
            seen.faces.push((part.space, face));
            if let Some(space) = part.space.filter(|&space| space != VarId::WORLD) {
                seen.spaces
                    .entry(space)
                    .and_modify(|held| *held = held.union(face))
                    .or_insert(face);
            }
        }
    }
    Some(seen)
}

/// The pixel `px` of the viewport, in points on the window.
#[allow(clippy::cast_possible_truncation)]
fn on_screen(rect: egui::Rect, px: [f64; 2], pixels_per_point: f64) -> egui::Pos2 {
    rect.min
        + egui::vec2(
            (px[0] / pixels_per_point) as f32,
            (px[1] / pixels_per_point) as f32,
        )
}

/// **What a caption stands clear of**: the drawn faces, each with the
/// space its body stands in, boxes about what else is written over the
/// picture, and legs (the drawn profiles and datums, which a person
/// clicks), in points.
#[derive(Default)]
struct Taken {
    faces: Vec<(Option<VarId>, egui::Rect)>,
    boxes: Vec<egui::Rect>,
    legs: Vec<[egui::Pos2; 2]>,
}

impl Taken {
    /// Whether `at` is a gap clear of all of it.
    fn clears(&self, at: egui::Rect) -> bool {
        // A hair inside, so a box exactly a gap away is clear.
        let clear = at.expand(GAP - 0.5);
        let faces = self.faces.iter().map(|(_, face)| face);
        !faces
            .chain(&self.boxes)
            .any(|taken| taken.intersects(clear))
            && !self.legs.iter().any(|&leg| crosses(clear, leg))
    }

    /// **Whether a caption at `at` reads as naming a body of `space`**:
    /// one stands over its width, and no other space's body over that
    /// width reaches down to within the caption's own height of it, or
    /// lower. A person reads a caption as the body's it is under, and
    /// between two nearly level either may be read.
    fn under(&self, at: egui::Rect, space: VarId) -> bool {
        let lowest = |own: bool| {
            self.faces
                .iter()
                .filter(|(of, face)| {
                    (*of == Some(space)) == own
                        && face.bottom() <= at.top()
                        && face.right() > at.left()
                        && face.left() < at.right()
                })
                .map(|(_, face)| face.bottom())
                .reduce(f32::max)
        };
        lowest(true).is_some_and(|own| lowest(false).is_none_or(|other| other < own - at.height()))
    }
}

/// Whether any of the leg `from`–`to` is in `held`: what is left of it
/// between each pair of sides in turn.
fn crosses(held: egui::Rect, [from, to]: [egui::Pos2; 2]) -> bool {
    let along = to - from;
    let (mut start, mut end) = (0.0f32, 1.0f32);
    for (at, step, low, high) in [
        (from.x, along.x, held.left(), held.right()),
        (from.y, along.y, held.top(), held.bottom()),
    ] {
        if step == 0.0 {
            if at < low || at > high {
                return false;
            }
            continue;
        }
        let (a, b) = ((low - at) / step, (high - at) / step);
        start = start.max(a.min(b));
        end = end.min(a.max(b));
    }
    start <= end
}

/// **Where each caption stands**: under the box of what it captions,
/// centred on it and slid inside `rect`; where that would run into a
/// caption placed before it, under that one. `None`, and not drawn,
/// where the place is outside `rect` or not a gap clear of `taken`, or
/// where it would not be read as naming a body of its own space
/// ([`Taken::under`]): there is no second place to jump to.
fn place(
    rect: egui::Rect,
    wanted: &[(egui::Vec2, VarId, egui::Rect)],
    taken: &Taken,
) -> Vec<Option<egui::Rect>> {
    let room = rect.shrink(GAP);
    let mut placed: Vec<egui::Rect> = Vec::new();
    wanted
        .iter()
        .map(|&(size, space, about)| {
            let left = (about.center().x - size.x / 2.0)
                .min(room.right() - size.x)
                .max(room.left());
            let under =
                |bottom: f32| egui::Rect::from_min_size(egui::pos2(left, bottom + GAP), size);
            let mut at = under(about.bottom());
            // Each step goes under a caption lower than the last, so
            // each caption is passed at most once.
            while let Some(earlier) = placed
                .iter()
                .find(|held| held.intersects(at.expand(GAP - 0.5)))
            {
                at = under(earlier.bottom());
            }
            let stands = rect.shrink(GAP - 0.5).contains_rect(at)
                && taken.clears(at)
                && taken.under(at, space);
            stands.then(|| {
                placed.push(at);
                at
            })
        })
        .collect()
}

impl crate::app::ViewerBehavior<'_> {
    /// **Each shown space that is not the world, captioned under what
    /// stands in it**, sized and coloured as the picture's other labels
    /// and clear of every drawn body, of `outlines`, the ends of each
    /// drawn leg of a profile or a datum, and of `overlays`, what else
    /// is written over the picture. Painted, not laid out: it takes no
    /// pointer, so a pick passes through it.
    pub(super) fn space_captions(
        &self,
        ui: &egui::Ui,
        eye: Eye<'_>,
        display: &DisplayView,
        outlines: &[[f32; 3]],
        overlays: &[egui::Rect],
    ) {
        let (Some(index), Some((doc, _))) = (self.index, self.session.landed_pair()) else {
            return;
        };
        let Some(seen) = seen(index, display, eye) else {
            return;
        };
        let rect = eye.rect;
        let painter = ui.painter_at(rect);
        let ink = ui.visuals().text_color();
        let (galleys, wanted): (Vec<_>, Vec<_>) = seen
            .spaces
            .iter()
            // The picture may be an older document's than the one landed.
            .filter(|&(&space, _)| doc.var(space).is_some())
            .map(|(&space, &about)| {
                let galley = painter.layout(
                    crate::tree::said_in(doc, &Stands::at(doc, space).within()),
                    super::viewport::label_font(),
                    ink,
                    WIDTH.min(rect.width() - 2.0 * GAP),
                );
                let size = galley.size();
                (galley, (size, space, about))
            })
            .unzip();
        let point = |p: [f32; 3]| Point3::from_array(p.map(f64::from));
        let taken = Taken {
            faces: seen.faces,
            boxes: overlays.to_vec(),
            legs: outlines
                .chunks_exact(2)
                .filter_map(|leg| eye.leg(point(leg[0]), point(leg[1])))
                .collect(),
        };
        for (galley, at) in galleys.into_iter().zip(place(rect, &wanted, &taken)) {
            if let Some(at) = at {
                painter.galley(at.min, galley, ink);
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::{Eye, GAP, Taken, place};
    use eframe::egui::{Rect, Vec2, pos2, vec2};
    use pncad::document::VarId;

    const SIZE: Vec2 = vec2(120.0, 14.0);

    fn view() -> Rect {
        Rect::from_min_size(pos2(100.0, 50.0), vec2(600.0, 400.0))
    }

    fn body(x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::from_min_size(pos2(x, y), vec2(w, h))
    }

    /// A space that is not the world.
    const SPACE: VarId = VarId(pncad::document::MintId::new(1, 7));

    /// Bodies of [`SPACE`], drawn.
    fn boxes(bodies: &[Rect]) -> Taken {
        Taken {
            faces: bodies.iter().map(|&body| (Some(SPACE), body)).collect(),
            ..Taken::default()
        }
    }

    /// Reds if a caption is centred on its body, or stood on it with no
    /// gap.
    #[test]
    fn a_caption_stands_under_its_body_and_off_it() {
        let own = body(300.0, 150.0, 100.0, 80.0);
        let placed =
            place(view(), &[(SIZE, SPACE, own)], &boxes(&[own]))[0].expect("there is room");
        assert_eq!(placed.top(), own.bottom() + GAP);
        assert_eq!(placed.center().x, own.center().x);
    }

    /// Spaces side by side: where two captions would overlap, the later
    /// stands under the earlier. Reds if a caption reads none of the
    /// captions before it, or moves aside instead of down.
    #[test]
    fn a_later_caption_stands_under_the_one_it_would_overlap() {
        let bodies = [250.0, 300.0, 350.0].map(|x| body(x, 150.0, 40.0, 80.0));
        let wanted: Vec<_> = bodies.iter().map(|&own| (SIZE, SPACE, own)).collect();
        let placed: Vec<Rect> = place(view(), &wanted, &boxes(&bodies))
            .into_iter()
            .map(|at| at.expect("there is room for three"))
            .collect();
        for (i, at) in placed.iter().enumerate() {
            assert_eq!(at.center().x, bodies[i].center().x, "{placed:?}");
            let above = if i == 0 { bodies[0] } else { placed[i - 1] };
            assert_eq!(at.top(), above.bottom() + GAP, "{placed:?}");
        }
    }

    /// **Where its one place is taken, a caption is not drawn**: by
    /// another body, by a leg of an outline running through it, or by
    /// the edge of the view. A leg that only passes by leaves it. Reds
    /// if a second place is tried, a leg is not read, or a leg is read as
    /// its box.
    #[test]
    fn a_caption_whose_place_is_taken_is_not_drawn() {
        let own = body(300.0, 150.0, 100.0, 80.0);
        let wanted = [(SIZE, SPACE, own)];
        let at = place(view(), &wanted, &boxes(&[own]))[0].expect("the premise: it is free");
        let below = body(at.left(), at.top(), 10.0, 10.0);
        assert_eq!(place(view(), &wanted, &boxes(&[own, below])), [None]);
        let legged = |from, to| Taken {
            legs: vec![[from, to]],
            ..boxes(&[own])
        };
        let through = legged(pos2(150.0, at.center().y), pos2(600.0, at.center().y + 1.0));
        assert_eq!(place(view(), &wanted, &through), [None]);
        // From the right of the place to under it: the two share a box.
        let beside = legged(
            pos2(at.right() + 60.0, at.top()),
            pos2(at.center().x, at.bottom() + 60.0),
        );
        assert_eq!(place(view(), &wanted, &beside), [Some(at)]);
        let low = body(300.0, 380.0, 100.0, 60.0);
        assert_eq!(place(view(), &[(SIZE, SPACE, low)], &boxes(&[low])), [None]);
    }

    /// **A caption is not drawn where it would read as another space's
    /// body's.** Its own stand at either side of one in the world. With
    /// that one lower, level, or higher by less than the caption is
    /// tall, it is not drawn, so a point either way changes nothing; with
    /// it clearly higher, or aside, it is. Nor is it drawn where none of
    /// its own is over its width.
    ///
    /// Reds if the nearest body alone decides it, or a body aside of the
    /// caption counts.
    #[test]
    fn a_caption_is_not_drawn_under_a_body_of_another_space() {
        let sides = [
            body(300.0, 150.0, 60.0, 60.0),
            body(440.0, 150.0, 60.0, 60.0),
        ];
        let about = sides[0].union(sides[1]);
        let drawn = |size: Vec2, other: Rect| {
            let mut taken = boxes(&sides);
            taken.faces.push((Some(VarId::WORLD), other));
            place(view(), &[(size, SPACE, about)], &taken)[0].is_some()
        };
        // The caption runs from 340 to 460, under all three.
        let middle = |down: f32| body(370.0, 150.0 + down, 60.0, 60.0);
        for down in [5.0, 1.0, 0.0, -1.0, 1.0 - SIZE.y] {
            assert!(!drawn(SIZE, middle(down)), "{down} lower than its own");
        }
        assert!(drawn(SIZE, middle(-1.0 - SIZE.y)), "clearly higher");
        assert!(drawn(SIZE, body(600.0, 150.0, 60.0, 60.0)), "aside");
        let narrow = vec2(60.0, 14.0);
        assert!(!drawn(narrow, middle(-40.0)), "none of its own is over it");
    }

    /// **A caption moved down under an earlier one is judged where it
    /// ends**: a body in the world stands between where it starts and
    /// where it ends, so it ends under that body and is not drawn. Reds
    /// if the place it starts from is the one judged.
    #[test]
    fn a_caption_under_another_is_judged_where_it_ends() {
        const EARLIER: VarId = VarId(pncad::document::MintId::new(1, 8));
        let (own, beside) = (
            body(300.0, 150.0, 100.0, 60.0),
            body(410.0, 150.0, 100.0, 60.0),
        );
        let wanted = [(SIZE, EARLIER, beside), (SIZE, SPACE, own)];
        let mut taken = boxes(&[own]);
        taken.faces.push((Some(EARLIER), beside));
        let placed = place(view(), &wanted, &taken);
        let (first, second) = (
            placed[0].expect("there is room"),
            placed[1].expect("there is room under it"),
        );
        assert_eq!(second.top(), first.bottom() + GAP);
        let between = body(300.0, own.bottom() + GAP + 2.0, 30.0, 4.0);
        assert!(between.bottom() + GAP < second.top());
        taken.faces.push((Some(VarId::WORLD), between));
        assert_eq!(place(view(), &wanted, &taken), [Some(first), None]);
    }

    /// A part running off every edge leaves no caption rather than one
    /// over it.
    #[test]
    fn a_part_that_fills_the_view_is_not_written_on() {
        assert_eq!(
            place(view(), &[(SIZE, SPACE, view())], &boxes(&[view()])),
            [None]
        );
    }

    /// A body against one side of the view: the caption is slid inside
    /// it. Reds if a caption may leave the view.
    #[test]
    fn a_caption_stays_inside_the_view() {
        let own = body(100.0, 200.0, 60.0, 150.0);
        let placed =
            place(view(), &[(SIZE, SPACE, own)], &boxes(&[own]))[0].expect("there is room");
        assert_eq!(placed.top(), own.bottom() + GAP);
        assert_eq!(placed.left(), view().left() + GAP);
    }

    /// **No caption is placed over a body part of which is behind the
    /// eye**: a long bar in its own space, from every camera about its
    /// middle whose eye is over it, against points of the bar itself. A
    /// block stands beside it, since a picture of one body has no caption.
    ///
    /// Reds if a face with a corner behind the eye is boxed by the
    /// corners in front alone.
    #[test]
    fn no_caption_is_over_a_bar_running_behind_the_eye() {
        use crate::test_support::{inserted_and_evaluated, len, rectangle};
        use pncad::document::{Doc, Node};
        use pncad::geom_core::{Point3, Tol};
        let tol = Tol::witness();
        const HALF: [f64; 2] = [0.5, 0.02];
        const TOP: f64 = 0.005;
        let (doc, profile) = crate::test_support::inserted(
            &Doc::empty_derived("bar", tol),
            rectangle([-HALF[0], -HALF[1]], 2.0 * HALF[0], 2.0 * HALF[1]),
            tol,
        );
        let (doc, _, _) = inserted_and_evaluated(
            &doc,
            Node::Extrude {
                profile: profile.into(),
                distance: len(TOP),
            },
            tol,
        );
        let (doc, profile) =
            crate::test_support::inserted(&doc, rectangle([0.4, 0.3], 0.01, 0.01), tol);
        let (doc, eval, _) = inserted_and_evaluated(
            &doc,
            Node::Extrude {
                profile: profile.into(),
                distance: len(TOP),
            },
            tol,
        );
        let index = crate::pickindex::PickIndex::build(
            &doc,
            &eval,
            crate::pickindex::PictureKey::of(
                crate::generation::Generation::FIRST,
                crate::test_support::corpus_delta(),
                crate::world::Shown::none(),
            ),
            tol,
        )
        .expect("the bar is indexed");
        let display = crate::display::DisplayView::none();
        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(844.0, 718.0));
        let size = crate::input::ViewportSize {
            width_px: 844.0,
            height_px: 718.0,
        };
        let (mut placed, mut over) = (0, Vec::new());
        for distance in [0.1, 0.2, 0.3] {
            for yaw in 0..36u32 {
                for pitch in 1..12u32 {
                    let (yaw, pitch) = (f64::from(yaw) * 10.0, f64::from(pitch) * 5.0);
                    let camera = crate::camera::Camera::new(
                        Point3::new(0.0, 0.0, 0.0),
                        distance,
                        yaw.to_radians(),
                        pitch.to_radians(),
                        std::f64::consts::FRAC_PI_4,
                        0.5,
                    )
                    .expect("a camera");
                    let eye = Eye {
                        camera: &camera,
                        rect,
                        viewport: size,
                        pixels_per_point: 1.0,
                    };
                    let seen =
                        super::seen(&index, &display, eye).expect("the bar is in its own space");
                    let wanted: Vec<_> = seen
                        .spaces
                        .iter()
                        .map(|(&space, &about)| (vec2(210.0, 14.0), space, about))
                        .collect();
                    let taken = Taken {
                        faces: seen.faces,
                        ..Taken::default()
                    };
                    let covers = |at: Rect| {
                        (0..=400u32).any(|i| {
                            (0..=8u32).any(|j| {
                                let point = Point3::new(
                                    HALF[0] * (f64::from(i) / 200.0 - 1.0),
                                    HALF[1] * (f64::from(j) / 4.0 - 1.0),
                                    TOP,
                                );
                                camera
                                    .project(point, 844.0 / 718.0)
                                    .ok()
                                    .flatten()
                                    .and_then(|ndc| size.cursor_of([ndc[0], ndc[1]]))
                                    .is_some_and(|px| at.contains(super::on_screen(rect, px, 1.0)))
                            })
                        })
                    };
                    for at in place(rect, &wanted, &taken).into_iter().flatten() {
                        placed += 1;
                        if covers(at) {
                            over.push((distance, yaw, pitch, at));
                        }
                    }
                }
            }
        }
        assert!(placed > 0, "the premise: some camera leaves room");
        assert!(
            over.is_empty(),
            "{} of {placed} captions over the bar, the first at (distance, yaw, pitch, rect) \
             {:?}",
            over.len(),
            over.first()
        );
    }

    // THE REVIEWER'S CAMERA SWEEP. Never merges. Run it (about 25 s, debug build):
    //   cargo nextest run -p viewer --features app --lib --no-capture -E 'test(zz_probe)' 2>&1 | grep ZZ
    // To move it to another head: copy from here to the end of the file into that head's
    // `captions.rs` tests module, and make `display_map` in `pickindex.rs` `pub(crate)`.
    // It prints counts and asserts nothing about them. Per scene and distance (z, in scene
    // sizes): captions drawn, touching a drawn triangle (covers), overlapping; with another
    // space's body nearest over the middle column (mid-other) or over most of 21 columns
    // (most-other); stretches under 5 of 197 steps (short); moves over 25 points (jumps).
    // Captions are taken as 210 by 14 points; outlines and overlays are left out.
    type D = pncad::document::Doc<pncad::document::ProfileProgram>;
    fn zcopy(d: &D, b: pncad::document::RecipeNodeId, into: VarId, t: [f64; 3]) -> D {
        use pncad::document::*;
        let tol = pncad::geom_core::Tol::witness();
        let (d, c) = crate::test_support::inserted(d, Node::place(BodyRead::plain(Operand::Node(b)), Operand::Var(into), stand().bundle()), tol);
        let pose = Frame { columns: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], translation: t };
        crate::test_support::pin(&d, c, &pose, &EvalOptions::default(), tol)
    }
    fn zpoly(d: &D, pts: &[(f64, f64)], h: f64) -> (D, pncad::document::RecipeNodeId) {
        use pncad::document::*;
        let tol = pncad::geom_core::Tol::witness();
        let (d, p) = crate::test_support::inserted(d, Node::Profile(ProfileProgram { loops: vec![LoopProgram::polygon(pts.iter().map(|&(x, y)| (x * 1e-3, y * 1e-3))).expect("p")], ids: Vec::new(), on: None }), tol);
        crate::test_support::inserted(&d, Node::Extrude { profile: p.into(), distance: crate::test_support::len(h * 1e-3) }, tol)
    }
    fn zscenes() -> Vec<(&'static str, D)> {
        let tol = pncad::geom_core::Tol::witness();
        let e = |n: &str| pncad::document::Doc::empty_derived(n, tol);
        let sq = |x: f64, y: f64, s: f64| [(x, y), (x + s, y), (x + s, y + s), (x, y + s)];
        let w = VarId::WORLD;
        let mut out: Vec<(&'static str, D)> = vec![("tubes", crate::test_support::tube_on_an_elbow(tol).0)];
        // three in a row, own - world - own
        let (d, a) = zpoly(&e("row"), &sq(0.0, 0.0, 10.0), 10.0);
        let s = d.node_space(a).expect("s");
        let d = zcopy(&d, a, s, [0.04, 0.0, 0.0]);
        let (d, b) = zpoly(&d, &sq(20.0, 0.0, 10.0), 10.0);
        out.push(("row", zcopy(&d, b, w, [0.0; 3])));
        // an arch in its own space, a world block between its legs
        let (d, _) = zpoly(&e("arch"), &[(0.0, 0.0), (6.0, 0.0), (6.0, 40.0), (54.0, 40.0), (54.0, 0.0), (60.0, 0.0), (60.0, 46.0), (0.0, 46.0)], 6.0);
        let (d, b) = zpoly(&d, &sq(24.0, 18.0, 12.0), 6.0);
        out.push(("arch", zcopy(&d, b, w, [0.0; 3])));
        // an L with a world block in its corner
        let (d, _) = zpoly(&e("ell"), &[(0.0, 0.0), (50.0, 0.0), (50.0, 6.0), (6.0, 6.0), (6.0, 50.0), (0.0, 50.0)], 6.0);
        let (d, b) = zpoly(&d, &sq(22.0, 22.0, 12.0), 6.0);
        out.push(("ell", zcopy(&d, b, w, [0.0; 3])));
        // a thin diagonal bar, a world block beside its middle
        let (d, _) = zpoly(&e("diag"), &[(0.0, 0.0), (4.0, 0.0), (54.0, 50.0), (50.0, 50.0)], 6.0);
        let (d, b) = zpoly(&d, &sq(32.0, 10.0, 10.0), 6.0);
        out.push(("diag", zcopy(&d, b, w, [0.0; 3])));
        // the block of two spaces interleaved: A W A W
        let (d, a) = zpoly(&e("inter"), &sq(0.0, 0.0, 10.0), 10.0);
        let s = d.node_space(a).expect("s");
        let d = zcopy(&d, a, s, [0.03, 0.0, 0.0]);
        let (d, b) = zpoly(&d, &sq(15.0, 0.0, 10.0), 10.0);
        let r = d.node_space(b).expect("s");
        out.push(("inter", zcopy(&d, b, r, [0.03, 0.0, 0.0])));
        // four spaces side by side, and spread wider
        for (n, step) in [("four", 20.0), ("wide", 45.0)] {
            let mut d = e(n);
            for i in 0..4 { d = zpoly(&d, &sq(f64::from(i) * step, 0.0, 10.0), 10.0).0; }
            out.push((n, d));
        }
        out
    }
    #[test]
    fn zz_probe() {
        use pncad::geom_core::Point3;
        let tol = pncad::geom_core::Tol::witness();
        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(844.0, 718.0));
        let size = crate::input::ViewportSize { width_px: 844.0, height_px: 718.0 };
        for (name, doc) in zscenes() {
            let ev = pncad::document::evaluate(&doc, None, &pncad::document::CancelToken::new(), &pncad::document::EvalOptions::default(), tol);
            let index = crate::pickindex::PickIndex::build(&doc, &ev, crate::pickindex::PictureKey::of(crate::generation::Generation::FIRST, crate::test_support::corpus_delta(), crate::world::Shown::none()), tol).expect("i");
            let display = crate::display::DisplayView::none();
            let spaces: Vec<_> = index.drawn_boxes(&display).iter().map(|b| b.space).collect();
            assert_eq!(spaces.len(), index.parts().len());
            let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
            let tris: Vec<(Option<VarId>, Vec<[Point3<f64>; 3]>)> = index.parts().iter().zip(&spaces).map(|(p, &s)| {
                let m = p.mesh(); let map = crate::pickindex::display_map(&display, p); let pts: Vec<Point3<f64>> = m.positions.iter().map(|&q| map.map_or(q, |m| m.transform_point(q))).collect();
                for q in &pts { for (k, v) in [q.x, q.y, q.z].into_iter().enumerate() { lo[k] = lo[k].min(v); hi[k] = hi[k].max(v); } }
                (s, m.patches.iter().flat_map(|pt| pt.triangles.iter().map(|t| t.map(|i| pts[i as usize]))).collect())
            }).collect();
            let c = Point3::new((lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0, (lo[2] + hi[2]) / 2.0);
            let ext = (0..3).map(|k| (hi[k] - lo[k]).powi(2)).sum::<f64>().sqrt();
            for zoom in [1.5, 1.0, 0.6] {
                let (mut frames, mut drawn, mut mid, mut major, mut noown, mut over, mut overlap, mut short, mut jump) = (0, 0, 0, 0, 0, 0, 0, vec![], vec![]);
                let mut first = None;
                for pitch in [5.0f64, 20.0, 35.0, 60.0, 80.0, -20.0] {
                    let mut runs: std::collections::BTreeMap<VarId, Vec<(bool, u32)>> = Default::default();
                    let mut last: std::collections::BTreeMap<VarId, Rect> = Default::default();
                    for k in 0..197u32 {
                        let yaw = f64::from(k) * 360.0 / 197.0;
                        let Ok(camera) = crate::camera::Camera::new(c, ext * zoom, yaw.to_radians(), pitch.to_radians(), std::f64::consts::FRAC_PI_4, ext / 2.0) else { panic!("cam") };
                        let eye = Eye { camera: &camera, rect, viewport: size, pixels_per_point: 1.0 };
                        let seen = super::seen(&index, &display, eye).expect("mixed");
                        let wanted: Vec<_> = seen.spaces.iter().map(|(&s, &a)| (vec2(210.0, 14.0), s, a)).collect();
                        let taken = Taken { faces: seen.faces, ..Taken::default() };
                        let placed = place(rect, &wanted, &taken);
                        frames += 1;
                        let got: Vec<Rect> = placed.iter().flatten().copied().collect();
                        for (i, a) in got.iter().enumerate() { for b in &got[i + 1..] { if a.intersects(*b) { overlap += 1; } } }
                        for (&(_, s, _), at) in wanted.iter().zip(&placed) {
                            let r = runs.entry(s).or_default();
                            match r.last_mut() { Some((h, n)) if *h == at.is_some() => *n += 1, _ => r.push((at.is_some(), 1)) }
                            let Some(at) = *at else { last.remove(&s); continue; };
                            if let Some(b) = last.insert(s, at) { let q = (at.center() - b.center()).length(); if q > 25.0 { jump.push((pitch, k, q.round())); } }
                            drawn += 1;
                            // truth, by columns
                            let cols: Vec<f32> = (0..=20).map(|j| at.left() + at.width() * j as f32 / 20.0).collect();
                            let mut own = [f32::MIN; 21]; let mut oth = [f32::MIN; 21];
                            let mut cov = false;
                            for (of, ts) in &tris { for t in ts { for e in 0..3 {
                                let Some([a, b]) = eye.leg(t[e], t[(e + 1) % 3]) else { continue };
                                if super::crosses(at, [a, b]) { cov = true; }
                                for (j, &x) in cols.iter().enumerate() {
                                    if (a.x - x) * (b.x - x) > 0.0 || a.x == b.x { continue; }
                                    let y = a.y + (b.y - a.y) * (x - a.x) / (b.x - a.x);
                                    if y > at.top() || y < 0.0 { continue; }
                                    let v = if *of == Some(s) { &mut own[j] } else { &mut oth[j] };
                                    *v = v.max(y);
                                }
                            } } }
                            let wins = |j: usize| oth[j] > own[j];
                            let any = (0..21).filter(|&j| own[j].max(oth[j]) > f32::MIN).count();
                            let bad = (0..21).filter(|&j| wins(j)).count();
                            over += usize::from(cov);
                            if wins(10) { mid += 1; }
                            if bad * 2 > any && any > 0 { major += 1; if first.is_none() { first = Some((pitch, k, at, own[10], oth[10])); } }
                            if own.iter().all(|&v| v == f32::MIN) { noown += 1; }
                        }
                    }
                    for r in runs.values() { if r.len() > 2 { for &(h, n) in &r[1..r.len() - 1] { if n < 5 { short.push((pitch, h, n)); } } } }
                }
                eprintln!("ZZ {name} z{zoom}: frames {frames} drawn {drawn} covers {over} overlap {overlap} | mid-other {mid} most-other {major} no-own-over {noown} | short {} {:?} | jumps>25 {} {:?} | first {first:?}", short.len(), &short[..short.len().min(8)], jump.len(), &jump[..jump.len().min(5)]);
            }
        }
    }
}
