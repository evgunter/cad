//! **The caption of each space the picture shows that is not the
//! world** (GUI-DESIGN G6): the picture draws every space where the
//! recipe stands it, so a body in a space of its own looks as if it
//! stood among the world's. Its space is said beside it, in the words
//! every pane says it in ([`crate::spaces::Stands`]).
//!
//! A document whose shown bodies are all in the world has no caption,
//! and nothing here reads its meshes.
//!
//! Module kind: **driver** (`crates/viewer/README.md`, Module
//! boundaries).

use std::collections::BTreeMap;

use eframe::egui;
use pncad::document::VarId;

use crate::camera::Camera;
use crate::display::DisplayView;
use crate::input::ViewportSize;
use crate::pickindex::PickIndex;
use crate::spaces::Stands;

/// The gap a caption keeps from a body, from another caption and from
/// the viewport's edge.
const GAP: f32 = 8.0;

/// The widest a caption runs before it wraps: a label is as long as its
/// author made it.
const WIDTH: f32 = 260.0;

/// **What is drawn, as the viewport sees it**: a box about each drawn
/// face, in points, and the spaces other than the world each with the
/// box about its bodies.
struct Seen {
    faces: Vec<egui::Rect>,
    spaces: BTreeMap<VarId, egui::Rect>,
}

/// What the picture shows of `index` under `display`, `None` where every
/// drawn body is in the world.
fn seen(
    index: &PickIndex,
    display: &DisplayView,
    camera: &Camera,
    rect: egui::Rect,
    (viewport, pixels_per_point): (ViewportSize, f64),
) -> Option<Seen> {
    if !index.shows_a_space(display) {
        return None;
    }
    let aspect = viewport.aspect()?;
    let mut seen = Seen {
        faces: Vec::new(),
        spaces: BTreeMap::new(),
    };
    for part in index.drawn_boxes(display) {
        for corners in part.faces {
            // A corner behind the eye has no place on screen, and its
            // face reaches past the edge of the view: the ones in front
            // still say which side of the view it covers.
            let at: Vec<egui::Pos2> = corners
                .into_iter()
                .filter_map(|corner| camera.project(corner, aspect).ok().flatten())
                .filter_map(|ndc| viewport.cursor_of([ndc[0], ndc[1]]))
                .map(|px| on_screen(rect, px, pixels_per_point))
                .collect();
            let face = egui::Rect::from_points(&at);
            if at.is_empty() || !face.intersects(rect) {
                continue;
            }
            let face = face.intersect(rect);
            seen.faces.push(face);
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

/// **Where each caption stands**: beside the box of what it captions —
/// under it, over it, right of it, left of it, whichever is free first —
/// and else in a corner of the view. Free is inside `rect`, and a gap
/// clear of everything in `taken` and of the captions placed before it.
/// `None` where nothing is free: a caption never covers the part, so a
/// view the part fills shows none.
fn place(
    rect: egui::Rect,
    wanted: &[(egui::Vec2, egui::Rect)],
    taken: &[egui::Rect],
) -> Vec<Option<egui::Rect>> {
    let room = rect.shrink(GAP);
    let mut taken = taken.to_vec();
    wanted
        .iter()
        .map(|&(size, about)| {
            let across = |at: f32, low: f32, high: f32| at.min(high).max(low);
            let x = across(
                about.center().x - size.x / 2.0,
                room.left(),
                room.right() - size.x,
            );
            let y = across(
                about.center().y - size.y / 2.0,
                room.top(),
                room.bottom() - size.y,
            );
            let place = [
                egui::pos2(x, about.bottom() + GAP),
                egui::pos2(x, about.top() - GAP - size.y),
                egui::pos2(about.right() + GAP, y),
                egui::pos2(about.left() - GAP - size.x, y),
                room.left_top(),
                egui::pos2(room.right() - size.x, room.top()),
                egui::pos2(room.left(), room.bottom() - size.y),
                egui::pos2(room.right() - size.x, room.bottom() - size.y),
            ]
            .into_iter()
            .map(|at| egui::Rect::from_min_size(at, size))
            .find(|at| {
                // A hair inside, so a box exactly a gap away is clear.
                let clear = at.expand(GAP - 0.5);
                rect.shrink(GAP - 0.5).contains_rect(*at)
                    && !taken.iter().any(|t| t.intersects(clear))
            })?;
            taken.push(place);
            Some(place)
        })
        .collect()
}

impl crate::app::ViewerBehavior<'_> {
    /// **Each shown space that is not the world, captioned beside what
    /// stands in it**, sized and coloured as the picture's other labels
    /// and clear of every drawn body and of `overlays`, what else is
    /// written over the picture. Painted, not laid out: it takes no
    /// pointer, so a pick passes through it.
    pub(super) fn space_captions(
        &self,
        ui: &egui::Ui,
        rect: egui::Rect,
        display: &DisplayView,
        (viewport, pixels_per_point): (ViewportSize, f64),
        overlays: &[egui::Rect],
    ) {
        let (Some(index), Some((doc, _))) = (self.index, self.session.landed_pair()) else {
            return;
        };
        let Some(seen) = seen(
            index,
            display,
            self.camera,
            rect,
            (viewport, pixels_per_point),
        ) else {
            return;
        };
        let painter = ui.painter_at(rect);
        let ink = ui.visuals().text_color();
        let (galleys, wanted): (Vec<_>, Vec<_>) = seen
            .spaces
            .iter()
            // The picture may be an older document's than the one landed.
            .filter(|&(&space, _)| doc.var(space).is_some())
            .map(|(&space, &about)| {
                let galley = painter.layout(
                    crate::tree::said(&Stands::at(doc, space).said()),
                    super::viewport::label_font(),
                    ink,
                    WIDTH.min(rect.width() - 2.0 * GAP),
                );
                let size = galley.size();
                (galley, (size, about))
            })
            .unzip();
        let mut taken = seen.faces;
        taken.extend_from_slice(overlays);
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
    use super::{GAP, place};
    use eframe::egui::{Rect, Vec2, pos2, vec2};

    const SIZE: Vec2 = vec2(120.0, 14.0);

    fn view() -> Rect {
        Rect::from_min_size(pos2(100.0, 50.0), vec2(600.0, 400.0))
    }

    fn body(x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::from_min_size(pos2(x, y), vec2(w, h))
    }

    /// Reds if a caption is centred on its body, or stood on it with no
    /// gap.
    #[test]
    fn a_caption_stands_under_its_body_and_off_it() {
        let own = body(300.0, 150.0, 100.0, 80.0);
        let placed = place(view(), &[(SIZE, own)], &[own])[0].expect("there is room");
        assert_eq!(placed.top(), own.bottom() + GAP);
        assert_eq!(placed.center().x, own.center().x);
    }

    /// Two spaces side by side, a third behind them: every caption is
    /// placed, none over another nor over any body. Reds if a caption
    /// reads only its own body, or none of the captions before it.
    #[test]
    fn several_captions_cover_neither_a_body_nor_each_other() {
        let bodies = [
            body(250.0, 150.0, 80.0, 80.0),
            body(340.0, 150.0, 80.0, 80.0),
            body(300.0, 245.0, 80.0, 60.0),
        ];
        let wanted: Vec<_> = bodies.iter().map(|&own| (SIZE, own)).collect();
        let placed: Vec<Rect> = place(view(), &wanted, &bodies)
            .into_iter()
            .map(|at| at.expect("there is room for three"))
            .collect();
        for (i, at) in placed.iter().enumerate() {
            assert!(view().contains_rect(*at), "in the view: {at:?}");
            assert!(bodies.iter().all(|b| !b.intersects(*at)), "{at:?}");
            assert!(
                placed[i + 1..].iter().all(|other| !other.intersects(*at)),
                "{placed:?}"
            );
        }
    }

    /// A part running off every edge leaves no caption rather than one
    /// over it. Reds if the last candidate is taken unread.
    #[test]
    fn a_part_that_fills_the_view_is_not_written_on() {
        assert_eq!(place(view(), &[(SIZE, view())], &[view()]), [None]);
    }

    /// A body against the view's foot and one side: the caption goes
    /// over it, slid inside the view. Reds if a caption may leave the
    /// view.
    #[test]
    fn a_caption_stays_inside_the_view() {
        let own = body(100.0, 300.0, 60.0, 150.0);
        let placed = place(view(), &[(SIZE, own)], &[own])[0].expect("there is room");
        assert_eq!(placed.bottom(), own.top() - GAP);
        assert_eq!(placed.left(), view().left() + GAP);
    }

    /// **No caption is placed over a body part of which is behind the
    /// eye**: a long bar in its own space, from every camera about its
    /// middle whose eye is over it, against points of the bar itself.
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
                    let seen = super::seen(&index, &display, &camera, rect, (size, 1.0))
                        .expect("the bar is in its own space");
                    let wanted: Vec<_> = seen
                        .spaces
                        .values()
                        .map(|&about| (vec2(210.0, 14.0), about))
                        .collect();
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
                    for at in place(rect, &wanted, &seen.faces).into_iter().flatten() {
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
}
