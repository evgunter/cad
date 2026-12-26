//! **The captions under the drawn bodies** (GUI-DESIGN G6), of three kinds
//! ([`About`]):
//!
//! - **a space that is not the world**: the picture draws every space
//!   where the recipe stands it, so a body in a space of its own looks
//!   as if it stood among the world's. It is said in the words every
//!   pane says it in ([`crate::spaces::Stands`]);
//! - **a stand-in** (GUI-DESIGN GQ2): a body drawn because the node that
//!   reads it has no value, and which that is ([`InPlace::said`]);
//! - **a body from before the document as it stands** (GUI-DESIGN GQ2),
//!   drawn while its node is worked out again, once it is marked as one:
//!   what it is, and what its node waits for ([`waited_said`]).
//!
//! **Only where a picture can be misread**: with no stand-in, one body
//! stands beside nothing, and bodies that are all in the world stand
//! where they look to ([`PickIndex::mixes_spaces`]). There nothing here
//! reads a mesh.
//!
//! **A caption has one place, under what it captions, or it is not
//! drawn** ([`place`]), read off this frame alone. Under a body it is
//! not about it would be read as that body's, so it is not drawn there
//! either. A stand-in with no caption is said in the stand-ins' line, in
//! the viewport's corner (`super::viewport`); the selected body's
//! Properties say either kind's words whether the picture does or not.
//!
//! Module kind: **driver** (`crates/viewer/README.md`, Module
//! boundaries).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use eframe::egui;
use pncad::document::{RecipeNodeId, Sentence, Speaker, VarId};
use pncad::geom_core::Point3;

use crate::camera::{Camera, Projector};
use crate::display::DisplayView;
use crate::input::ViewportSize;
use crate::pickindex::{DrawnFace, InPlace, PickIndex, Waited};
use crate::session::LandedRun;
use crate::spaces::Stands;

/// The gap a caption keeps from everything it stands clear of and from
/// the viewport's edge.
const GAP: f32 = 8.0;

/// The widest a caption runs before it wraps: a label is as long as its
/// author made it.
pub(super) const WIDTH: f32 = 260.0;

/// What the picture marks as waiting ([`PickIndex::waiting`]).
type Waiting = BTreeMap<(RecipeNodeId, u32), Waited>;

/// **What a caption is about**, in the order captions are placed: a
/// space first, since nothing else on the picture says it, where a
/// stand-in's words go to its line.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum About<'a> {
    /// The bodies of a space other than the world.
    Space(VarId),
    /// The bodies of a stand-in.
    StandIn(InPlace<'a>),
    /// The bodies drawn for a node that is being worked out.
    Waited(Waited),
}

impl About<'_> {
    /// **The caption's words**, `run` the landed one; `None` where its
    /// document, which may be a later one than the picture's, no longer has
    /// what it is about.
    pub(super) fn said(self, run: &LandedRun) -> Option<Sentence> {
        let (doc, _) = run.pair();
        match self {
            Self::Space(space) => {
                (doc.var(space).is_some()).then(|| Stands::at(doc, space).within())
            }
            Self::StandIn(stand_in) => stand_in.said(doc),
            Self::Waited(waited) => waited_said(run, waited),
        }
    }

    /// The node whose bodies it is about; `None` for a space.
    pub(super) fn node(self) -> Option<RecipeNodeId> {
        match self {
            Self::Space(_) => None,
            Self::StandIn(stand_in) => Some(stand_in.node),
            Self::Waited(waited) => Some(waited.node()),
        }
    }
}

/// **What a body is, drawn while `run` has not got to that of the node it
/// waits for**: `fillet, as it was, until plate is worked out`, or, for a
/// node that never had one, `fillet, waiting until plate is worked out`.
fn waited_said(run: &LandedRun, waited: Waited) -> Option<Sentence> {
    use pncad::document::Owed;
    let (doc, _) = run.pair();
    let node = waited.node();
    doc.node(node)?;
    let mut said = pncad::document::sentence!(Speaker::of(doc).node(node));
    let again = matches!(waited, Waited::Again(_));
    if again {
        said.append(Sentence::from(", as it was".to_owned()));
    }
    match run.owed(node) {
        Some(owed) => match crate::nodes::owed_said(doc, owed) {
            Some(until) => {
                let waits = if again { ", " } else { ", waiting " };
                said.append(Sentence::from(waits.to_owned()));
                said.append(until);
            }
            None => said.append(Sentence::from(
                match owed {
                    Owed::Queued => ", still to be worked out",
                    Owed::Stopped => ", not worked out",
                    Owed::Running | Owed::Waiting { .. } => ", being worked out",
                }
                .to_owned(),
            )),
        },
        // It has its result, and that is not in the picture yet, or a later
        // run works it out.
        None => said.append(Sentence::from(", being worked out".to_owned())),
    }
    Some(said)
}

/// **What is said on the picture of the bodies `display` shows**, spaces
/// aside: the stand-ins, and those `waiting` for a node.
pub(super) fn standing<'a>(
    index: &'a PickIndex,
    display: &DisplayView,
    waiting: &Waiting,
) -> BTreeSet<About<'a>> {
    let waits = (waiting.iter())
        .filter(|&(&(node, body), _)| !display.hides(node, body))
        .map(|(_, &waited)| About::Waited(waited));
    let stand_ins = index.shown_in_place(display).into_iter();
    stand_ins.map(About::StandIn).chain(waits).collect()
}

/// **A drawn face as the viewport sees it**: the space its body stands
/// in, what that stands in for, and a box about the face, in points.
#[derive(Clone, Copy)]
struct Face<'a> {
    space: Option<VarId>,
    stands_in: Option<InPlace<'a>>,
    waited: Option<Waited>,
    held: egui::Rect,
    of: DrawnFace,
}

impl Face<'_> {
    /// Whether a caption about `about` is about this face's body.
    fn is(&self, about: About<'_>) -> bool {
        match about {
            About::Space(space) => self.space == Some(space),
            About::StandIn(stand_in) => self.stands_in == Some(stand_in),
            About::Waited(waited) => self.waited == Some(waited),
        }
    }
}

/// **What is drawn, as the viewport sees it**: its faces, and what there
/// is to caption, each with its bodies.
struct Seen<'a> {
    faces: Vec<Face<'a>>,
    captioned: BTreeMap<About<'a>, Bodies>,
}

/// The bodies a caption is about, by their place among those drawn, and
/// the box about them.
struct Bodies {
    drawn: BTreeSet<usize>,
    held: egui::Rect,
}

/// **A caption to place**: its size, what it is about, the box about
/// those bodies, and the last caption before it about the same ones.
#[derive(Clone, Copy, Debug)]
struct Wanted<'a> {
    size: egui::Vec2,
    about: About<'a>,
    held: egui::Rect,
    under: Option<usize>,
}

/// A frame's camera, over the viewport `rect` of the window. Its matrix
/// is formed once for the thousands of points a frame asks it for.
#[derive(Clone, Copy)]
pub(super) struct Eye {
    projector: Projector,
    near: f64,
    rect: egui::Rect,
    viewport: ViewportSize,
    pixels_per_point: f64,
}

impl Eye {
    /// `None` where the viewport has no size, or the camera no
    /// projection over it.
    pub(super) fn new(
        camera: &Camera,
        rect: egui::Rect,
        viewport: ViewportSize,
        pixels_per_point: f64,
    ) -> Option<Self> {
        Some(Self {
            projector: camera.projector(viewport.aspect()?).ok()?,
            near: camera.near(),
            rect,
            viewport,
            pixels_per_point,
        })
    }

    /// How far past the near plane `p` is.
    fn past(&self, p: Point3<f64>) -> f64 {
        self.projector.depth(p) - self.near
    }

    /// Where `p`, past the near plane, is on the window, in points.
    fn at(&self, p: Point3<f64>) -> Option<egui::Pos2> {
        let ndc = self.projector.project(p).ok()??;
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

    /// The triangles of `face` ([`Outlines`]), each by the ends of its
    /// sides past the near plane.
    fn outlines(
        &self,
        index: &PickIndex,
        display: &DisplayView,
        face: &Face,
        each: &mut dyn FnMut(&[egui::Pos2]) -> bool,
    ) {
        for [a, b, c] in index.drawn_triangles(face.of, display) {
            let more = if [a, b, c].iter().all(|&p| self.past(p) >= 0.0) {
                match [a, b, c].map(|p| self.at(p)) {
                    [Some(a), Some(b), Some(c)] => each(&[a, b, c]),
                    _ => true,
                }
            } else {
                let ends: Vec<egui::Pos2> = [(a, b), (b, c), (c, a)]
                    .into_iter()
                    .filter_map(|(from, to)| self.leg(from, to))
                    .flatten()
                    .collect();
                each(&ends)
            };
            if !more {
                return;
            }
        }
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

/// Whether anything `index` draws under `display` is captioned.
pub(super) fn any(index: &PickIndex, display: &DisplayView, waiting: &Waiting) -> bool {
    index.mixes_spaces(display) || !standing(index, display, waiting).is_empty()
}

/// What the picture shows of `index` under `display`, `None` where
/// nothing needs saying.
fn seen<'a>(
    index: &'a PickIndex,
    display: &DisplayView,
    waiting: &Waiting,
    eye: Eye,
) -> Option<Seen<'a>> {
    if !any(index, display, waiting) {
        return None;
    }
    let mixed = index.mixes_spaces(display);
    let mut seen = Seen {
        faces: Vec::new(),
        captioned: BTreeMap::new(),
    };
    for (body, part) in index.drawn_boxes(display, waiting).iter().enumerate() {
        let space = part
            .space
            .filter(|&space| mixed && space != VarId::WORLD)
            .map(About::Space);
        let stand_in = part.stands_in.map(About::StandIn);
        for face in &part.faces {
            let Some(held) = eye.boxed(&face.corners) else {
                continue;
            };
            seen.faces.push(Face {
                space: part.space,
                stands_in: part.stands_in,
                waited: part.waited,
                held,
                of: face.of,
            });
            for about in [space, stand_in, part.waited.map(About::Waited)]
                .into_iter()
                .flatten()
            {
                seen.captioned
                    .entry(about)
                    .and_modify(|bodies| {
                        bodies.drawn.insert(body);
                        bodies.held = bodies.held.union(held);
                    })
                    .or_insert_with(|| Bodies {
                        drawn: BTreeSet::from([body]),
                        held,
                    });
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

/// **What else is over the picture, as this frame draws it**, in points:
/// boxes about what is written there, and the lines leading to it.
#[derive(Default)]
pub(super) struct Overlays {
    pub(super) boxes: Vec<egui::Rect>,
    pub(super) lines: Vec<[egui::Pos2; 2]>,
}

/// **What a caption stands clear of**: the drawn faces, boxes about what
/// else is written over the picture, and legs (the drawn profiles and
/// datums, which a person clicks, and a callout's leader), in points.
#[derive(Default)]
struct Taken<'a> {
    faces: Vec<Face<'a>>,
    boxes: Vec<egui::Rect>,
    legs: Vec<[egui::Pos2; 2]>,
}

impl Taken<'_> {
    /// Whether `at` is a gap clear of all of it.
    fn clears(&self, at: egui::Rect) -> bool {
        // A hair inside, so a box exactly a gap away is clear.
        let clear = at.expand(GAP - 0.5);
        let faces = self.faces.iter().map(|face| &face.held);
        !faces
            .chain(&self.boxes)
            .any(|taken| taken.intersects(clear))
            && !self.legs.iter().any(|&leg| crosses(clear, leg))
    }

    /// **Whether a caption at `at` reads as naming a body it is `about`**:
    /// one stands over its width less an eighth at each end, and no other
    /// body over any of its width reaches down to within the
    /// caption's own height of it, or lower. A person reads a caption as
    /// the body's it is under: between two nearly level either may be
    /// read, and a body over an end alone is not the one.
    ///
    /// A body's bottom is what is drawn of it there, read off its
    /// triangles (`outlines`): the box about an L reaches down where the
    /// L does not. A dense face has thousands, asked for in every frame,
    /// so a face is read only where its box leaves the answer open, and
    /// only until it is known: its own faces first, until one is clear of
    /// every other's box, then the others that could still be as low.
    fn under(&self, at: egui::Rect, about: About<'_>, outlines: Outlines<'_>) -> bool {
        let over = |own: bool, width: egui::Rangef| {
            self.faces.iter().filter(move |face| {
                face.is(about) == own
                    && face.held.bottom() <= at.top()
                    && face.held.right() > width.min
                    && face.held.left() < width.max
            })
        };
        let width = at.x_range();
        let middle = width.shrink(at.width() / 8.0);
        // Lower than this, no other body can be as low.
        let clear = over(false, width)
            .map(|face| face.held.bottom())
            .fold(f32::NEG_INFINITY, f32::max)
            + at.height();
        let mut own = f32::NEG_INFINITY;
        for face in over(true, middle) {
            if own > clear {
                break;
            }
            if face.held.bottom() > own {
                outlines(face, &mut |ends| {
                    let bottom = bottom_over(ends, middle);
                    // What is out of the view above it is not over the caption.
                    if bottom > face.held.top() {
                        own = own.max(bottom);
                    }
                    own <= clear
                });
            }
        }
        let as_low = own - at.height();
        own > f32::NEG_INFINITY
            && !over(false, width).any(|face| {
                let mut reaches = false;
                if face.held.bottom() >= as_low {
                    outlines(face, &mut |ends| {
                        reaches = bottom_over(ends, width) >= as_low;
                        !reaches
                    });
                }
                reaches
            })
    }
}

/// **The drawn triangles of a face**, each as the points it is the hull
/// of on the window, handed over until one is answered `false`.
type Outlines<'a> = &'a dyn Fn(&Face<'_>, &mut dyn FnMut(&[egui::Pos2]) -> bool);

/// The lowest point over `width` of the hull of `ends`, which is on a
/// line between two of them; minus infinity where it is not over it.
fn bottom_over(ends: &[egui::Pos2], width: egui::Rangef) -> f32 {
    let mut lowest = f32::NEG_INFINITY;
    if ends.iter().all(|end| end.x < width.min) || ends.iter().all(|end| end.x > width.max) {
        return lowest;
    }
    for (i, &a) in ends.iter().enumerate() {
        for &b in &ends[i + 1..] {
            let (left, right) = if a.x <= b.x { (a, b) } else { (b, a) };
            let (from, to) = (left.x.max(width.min), right.x.min(width.max));
            if from > to {
                continue;
            }
            for x in [from, to] {
                let along = if right.x > left.x {
                    (x - left.x) / (right.x - left.x)
                } else {
                    0.0
                };
                lowest = lowest.max(left.y + (right.y - left.y) * along);
            }
            if left.x == right.x {
                lowest = lowest.max(right.y);
            }
        }
    }
    lowest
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

/// **Where each caption stands**: under the box of what it captions, and
/// under the place of an earlier caption about the same bodies, centred
/// on them and slid inside `rect`. `None`, and not drawn, where that
/// place is outside `rect`, not a gap clear of `taken` or of the place of
/// a caption before it, or where it would not be read as naming a body it
/// is about ([`Taken::under`]); nor where all the view shows of those
/// bodies is a sliver at its top, thinner than the caption.
///
/// There is no second place to jump to, and a place counts whether or
/// not its caption is drawn, so none comes, goes or moves for another.
fn place(
    rect: egui::Rect,
    wanted: &[Wanted<'_>],
    taken: &Taken<'_>,
    outlines: Outlines<'_>,
) -> Vec<Option<egui::Rect>> {
    let room = rect.shrink(GAP);
    let mut places: Vec<egui::Rect> = Vec::with_capacity(wanted.len());
    for want in wanted {
        let left = (want.held.center().x - want.size.x / 2.0)
            .min(room.right() - want.size.x)
            .max(room.left());
        let over = want.under.map_or(want.held, |earlier| places[earlier]);
        places.push(egui::Rect::from_min_size(
            egui::pos2(left, over.bottom() + GAP),
            want.size,
        ));
    }
    wanted
        .iter()
        .enumerate()
        .map(|(i, want)| {
            let at = places[i];
            let clear = at.expand(GAP - 0.5);
            let sliver = want.held.top() <= rect.top() && want.held.height() < want.size.y;
            let stands = !sliver
                && rect.shrink(GAP - 0.5).contains_rect(at)
                && !places[..i].iter().any(|earlier| earlier.intersects(clear))
                && taken.clears(at)
                && taken.under(at, want.about, outlines);
            stands.then_some(at)
        })
        .collect()
}

impl crate::app::ViewerBehavior<'_> {
    /// **Each shown space that is not the world and each stand-in,
    /// captioned under its bodies**, sized and coloured as the picture's
    /// other labels and clear of every drawn body, of `outlines`, the
    /// ends of each drawn leg of a profile or a datum, and of `overlays`,
    /// what else is written over the picture. Painted, not laid out: it
    /// takes no pointer, so a pick passes through it. Answers the
    /// ones that are drawn.
    pub(super) fn captions<'i>(
        &self,
        ui: &egui::Ui,
        eye: Eye,
        index: &'i PickIndex,
        display: &DisplayView,
        outlines: &[[f32; 3]],
        overlays: Overlays,
    ) -> BTreeSet<About<'i>> {
        let mut said_there = BTreeSet::new();
        let Some(run) = self.session.landed_run() else {
            return said_there;
        };
        let (doc, _) = run.pair();
        let Some(seen) = seen(index, display, self.waiting, eye) else {
            return said_there;
        };
        let rect = eye.rect;
        let painter = ui.painter_at(rect);
        let ink = ui.visuals().text_color();
        let mut captions: Vec<(Arc<egui::Galley>, Wanted<'i>, BTreeSet<usize>)> = Vec::new();
        for (about, bodies) in seen.captioned {
            let Some(said) = about.said(run) else {
                continue;
            };
            let galley = painter.layout(
                crate::nodes::said_in(doc, &said),
                super::viewport::label_font(),
                ink,
                WIDTH.min(rect.width() - 2.0 * GAP),
            );
            let wanted = Wanted {
                size: galley.size(),
                about,
                held: bodies.held,
                under: captions
                    .iter()
                    .rposition(|(_, _, drawn)| *drawn == bodies.drawn),
            };
            captions.push((galley, wanted, bodies.drawn));
        }
        let wanted: Vec<Wanted<'_>> = captions.iter().map(|&(_, wanted, _)| wanted).collect();
        let point = |p: [f32; 3]| Point3::from_array(p.map(f64::from));
        let taken = Taken {
            faces: seen.faces,
            boxes: overlays.boxes,
            legs: outlines
                .chunks_exact(2)
                .filter_map(|leg| eye.leg(point(leg[0]), point(leg[1])))
                .chain(overlays.lines)
                .collect(),
        };
        let placed = place(rect, &wanted, &taken, &|face, each| {
            eye.outlines(index, display, face, each);
        });
        for ((galley, wanted, _), at) in captions.into_iter().zip(placed) {
            if let Some(at) = at {
                painter.galley(at.min, galley, ink);
                said_there.insert(wanted.about);
            }
        }
        said_there
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::{About, Eye, Face, GAP, Taken, Wanted};
    use crate::pickindex::InPlace;
    use eframe::egui::{Rect, Vec2, pos2, vec2};
    use pncad::document::{RecipeNodeId, VarId};

    const SIZE: Vec2 = vec2(120.0, 14.0);

    fn view() -> Rect {
        Rect::from_min_size(pos2(100.0, 50.0), vec2(600.0, 400.0))
    }

    fn body(x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::from_min_size(pos2(x, y), vec2(w, h))
    }

    /// A space that is not the world.
    const SPACE: VarId = VarId(pncad::document::MintId::new(1, 7));

    /// A caption of [`SPACE`].
    const OWN: About<'_> = About::Space(SPACE);

    /// Bodies of [`SPACE`], drawn.
    fn boxes(bodies: &[Rect]) -> Taken<'static> {
        Taken {
            faces: bodies.iter().map(|&body| drawn(SPACE, body)).collect(),
            ..Taken::default()
        }
    }

    /// A body of `space` drawn as the whole of its box.
    fn drawn(space: VarId, held: Rect) -> Face<'static> {
        Face {
            space: Some(space),
            stands_in: None,
            waited: None,
            held,
            of: crate::pickindex::DrawnFace::default(),
        }
    }

    /// Captions of these sizes, each about bodies of its own.
    fn apart<'a>(wanted: &[(Vec2, About<'a>, Rect)]) -> Vec<Wanted<'a>> {
        let each = wanted.iter().map(|&(size, about, held)| Wanted {
            size,
            about,
            held,
            under: None,
        });
        each.collect()
    }

    /// [`super::place`] in [`view`], every body the whole of its box.
    fn place(
        view: Rect,
        wanted: &[(Vec2, About<'_>, Rect)],
        taken: &Taken<'_>,
    ) -> Vec<Option<Rect>> {
        whole(view, &apart(wanted), taken)
    }

    /// [`place`] of captions some of which are about the same bodies.
    fn whole(view: Rect, wanted: &[Wanted<'_>], taken: &Taken<'_>) -> Vec<Option<Rect>> {
        super::place(view, wanted, taken, &|face, each| {
            let Rect { min, max } = face.held;
            each(&[min, pos2(max.x, min.y), max, pos2(min.x, max.y)]);
        })
    }

    /// Reds if a caption is centred on its body, or stood on it with no
    /// gap.
    #[test]
    fn a_caption_stands_under_its_body_and_off_it() {
        let own = body(300.0, 150.0, 100.0, 80.0);
        let placed = place(view(), &[(SIZE, OWN, own)], &boxes(&[own]))[0].expect("there is room");
        assert_eq!(placed.top(), own.bottom() + GAP);
        assert_eq!(placed.center().x, own.center().x);
    }

    /// **A caption whose place overlaps an earlier one's is not drawn,
    /// whether or not the earlier is**, so none comes, goes or moves for
    /// another; clear of it, both are drawn where they would be alone.
    /// Reds if a later caption moves down, or takes the place of one that
    /// is not drawn.
    #[test]
    fn a_caption_gives_way_to_an_earlier_ones_place() {
        const LATER: VarId = VarId(pncad::document::MintId::new(1, 8));
        let own = body(300.0, 150.0, 60.0, 60.0);
        let both = |x: f32, taken_too: &[Rect]| {
            let other = body(x, 150.0, 60.0, 60.0);
            let mut taken = boxes(&[own]);
            taken.faces.push(drawn(LATER, other));
            taken.boxes = taken_too.to_vec();
            place(
                view(),
                &[(SIZE, OWN, own), (SIZE, About::Space(LATER), other)],
                &taken,
            )
        };
        let far = both(500.0, &[]);
        assert!(far.iter().all(Option::is_some), "{far:?}");
        let first = far[0].expect("just asked");
        // The second runs from 390; the first ends there.
        let near = both(420.0, &[]);
        assert_eq!(near, [Some(first), None]);
        // What takes the first's place is clear of the second's.
        let gone = both(420.0, &[body(275.0, first.top(), 5.0, 5.0)]);
        assert_eq!(gone, [None, None]);
    }

    /// **Two captions about the same bodies stand one under the other**,
    /// the second in that place whether or not the first is drawn; and a
    /// stand-in's is not drawn where another body of its own space is as
    /// low over it.
    ///
    /// Reds if one hides the other, if the second takes the place of a
    /// first that is not drawn, or if a stand-in's is read as about every
    /// body of its space.
    #[test]
    fn captions_of_the_same_bodies_stand_one_under_the_other() {
        let id = |n| RecipeNodeId(pncad::document::MintId::new(1, n));
        let readers = [id(10)];
        let stand_in = InPlace {
            node: id(9),
            readers: &readers,
        };
        let own = body(300.0, 150.0, 60.0, 60.0);
        let both = {
            let mut both = apart(&[(SIZE, OWN, own), (SIZE, About::StandIn(stand_in), own)]);
            both[1].under = Some(0);
            both
        };
        let placed = |others: &[Face<'_>], boxes: &[Rect]| {
            let mut faces = vec![Face {
                stands_in: Some(stand_in),
                waited: None,
                ..drawn(SPACE, own)
            }];
            faces.extend(others);
            let taken = Taken {
                faces,
                boxes: boxes.to_vec(),
                ..Taken::default()
            };
            whole(view(), &both, &taken)
        };
        let clear = placed(&[], &[]);
        let first = clear[0].expect("the premise: room for the first");
        let second = clear[1].expect("the premise: room for the second");
        assert_eq!(second.top(), first.bottom() + GAP);
        assert_eq!(second.center().x, first.center().x);
        // To the left of the first, level with it alone.
        let beside = Rect::from_min_size(first.min - vec2(6.0, 0.0), vec2(2.0, 1.0));
        assert_eq!(placed(&[], &[beside]), [None, Some(second)]);
        let level = drawn(SPACE, body(362.0, 150.0, 60.0, 60.0));
        assert_eq!(placed(&[level], &[]), [Some(first), None]);
    }

    /// **Where its one place is taken, a caption is not drawn**: by
    /// another body, by a leg of an outline running through it, or by
    /// the edge of the view. A leg that only passes by leaves it. Reds
    /// if a second place is tried, a leg is not read, or a leg is read as
    /// its box.
    #[test]
    fn a_caption_whose_place_is_taken_is_not_drawn() {
        let own = body(300.0, 150.0, 100.0, 80.0);
        let wanted = [(SIZE, OWN, own)];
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
        assert_eq!(place(view(), &[(SIZE, OWN, low)], &boxes(&[low])), [None]);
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
        let stands = |size: Vec2, other: Rect| {
            let mut taken = boxes(&sides);
            taken.faces.push(drawn(VarId::WORLD, other));
            place(view(), &[(size, OWN, about)], &taken)[0].is_some()
        };
        // The caption runs from 340 to 460, under all three.
        let middle = |down: f32| body(370.0, 150.0 + down, 60.0, 60.0);
        for down in [5.0, 1.0, 0.0, -1.0, 1.0 - SIZE.y] {
            assert!(!stands(SIZE, middle(down)), "{down} lower than its own");
        }
        assert!(stands(SIZE, middle(-1.0 - SIZE.y)), "clearly higher");
        assert!(stands(SIZE, body(600.0, 150.0, 60.0, 60.0)), "aside");
        let narrow = vec2(60.0, 14.0);
        assert!(!stands(narrow, middle(-40.0)), "none of its own is over it");
    }

    /// **A body reaches down as far as it is drawn over the caption's
    /// width, not as far as the box about it.** An L in [`SPACE`] with a
    /// body of the world in its corner: over the caption the L is only
    /// its upper bar, above the world's body, and its foot is aside.
    /// With the world's body gone the L is over the caption, and it is
    /// drawn; and with the foot over it too, the world's body is not the
    /// nearest. Reds if a body's bottom is its box's.
    #[test]
    fn a_body_is_as_low_as_it_is_drawn_over_the_caption() {
        let ell = body(300.0, 100.0, 300.0, 100.0);
        let corner = drawn(VarId::WORLD, body(420.0, 130.0, 60.0, 50.0));
        let stands = |foot: f32, others: &[Face]| {
            let mut taken = boxes(&[ell]);
            taken.faces.extend(others);
            let (bar, foot) = (
                body(300.0, 100.0, 300.0, 10.0),
                body(300.0, 100.0, foot, 100.0),
            );
            let wanted = [(SIZE, OWN, ell)];
            super::place(view(), &apart(&wanted), &taken, &|face, each| {
                let parts = if face.space == Some(SPACE) {
                    vec![bar, foot]
                } else {
                    vec![face.held]
                };
                for Rect { min, max } in parts {
                    if !each(&[min, pos2(max.x, min.y), max, pos2(min.x, max.y)]) {
                        break;
                    }
                }
            })[0]
                .is_some()
        };
        // The caption runs from 390 to 510.
        assert!(!stands(20.0, &[corner]), "the foot is aside");
        assert!(stands(20.0, &[]), "nothing else is over it");
        assert!(stands(135.0, &[corner]), "the foot is over it");
    }

    /// **A few points of its own body over one end of a caption do not
    /// make it that body's**: the foot of an L in [`SPACE`] is over the
    /// caption's first 3 points, and a body of the world is over its
    /// middle, 31 points higher, more than twice the caption's height. It
    /// reads as the world's body's. With 45 points of the foot over it, it
    /// reads as the L's.
    ///
    /// Reds while how low its own body reaches is asked and not how much
    /// of the caption that is over.
    #[test]
    fn a_caption_is_not_its_own_bodys_by_a_sliver_at_one_end() {
        let ell = body(300.0, 100.0, 300.0, 100.0);
        let middle = drawn(VarId::WORLD, body(420.0, 119.0, 60.0, 50.0));
        let stands = |foot: f32| {
            let mut taken = boxes(&[ell]);
            taken.faces.push(middle);
            let parts = [
                body(300.0, 100.0, 300.0, 10.0),
                body(300.0, 100.0, foot, 100.0),
            ];
            super::place(
                view(),
                &apart(&[(SIZE, OWN, ell)]),
                &taken,
                &|face, each| {
                    let own = face.space == Some(SPACE);
                    let held = [face.held];
                    for Rect { min, max } in if own { &parts[..] } else { &held[..] } {
                        if !each(&[*min, pos2(max.x, min.y), *max, pos2(min.x, max.y)]) {
                            break;
                        }
                    }
                },
            )[0]
            .is_some()
        };
        // The caption runs from 390 to 510.
        assert!(stands(135.0), "the foot is over 45 points of it");
        assert!(!stands(93.0), "the foot is over 3 points of it");
    }

    /// **A face too high to decide a caption is not read by its
    /// triangles**: the caption's own body reaches down to 230, and a body
    /// of the world over it ends at 160 by its box, so nothing of it can be
    /// within the caption's height of the first. A dense face has thousands
    /// of triangles, asked for in every frame.
    ///
    /// Reds while another space's faces are read before it is known how low
    /// its own body is.
    #[test]
    fn a_face_too_high_to_matter_is_not_read() {
        let own = body(300.0, 150.0, 100.0, 80.0);
        let mut taken = boxes(&[own]);
        let high = body(300.0, 100.0, 100.0, 60.0);
        taken.faces.push(drawn(VarId::WORLD, high));
        let read = core::cell::Cell::new(0);
        let placed = super::place(
            view(),
            &apart(&[(SIZE, OWN, own)]),
            &taken,
            &|face, each| {
                if face.space != Some(SPACE) {
                    read.set(read.get() + 1);
                }
                let Rect { min, max } = face.held;
                each(&[min, pos2(max.x, min.y), max, pos2(min.x, max.y)]);
            },
        );
        assert!(placed[0].is_some(), "the premise: it is drawn");
        assert_eq!(read.get(), 0, "faces of the world's body read");
    }

    /// **The lowest of a triangle over a width is on its sides, cut
    /// there**: not a corner aside of the width, nor the corners alone.
    #[test]
    fn a_triangles_bottom_is_cut_at_the_width() {
        let corners = [pos2(0.0, 0.0), pos2(100.0, 0.0), pos2(100.0, 100.0)];
        let over = |from: f32, to: f32| super::bottom_over(&corners, (from..=to).into());
        assert_eq!(over(20.0, 50.0), 50.0);
        assert_eq!(over(50.0, 200.0), 100.0);
        assert_eq!(over(-50.0, 0.0), 0.0);
        assert_eq!(over(101.0, 200.0), f32::NEG_INFINITY);
    }

    /// **All the view shows of a body is a sliver at its top**, thinner
    /// than the caption: it is not captioned. As thin inside the view, it
    /// is seen whole and is. Reds if either is not asked.
    #[test]
    fn a_sliver_at_the_top_of_the_view_is_not_captioned() {
        let at = |top: f32| {
            let own = body(300.0, top, 100.0, SIZE.y - 1.0);
            place(view(), &[(SIZE, OWN, own)], &boxes(&[own]))[0].is_some()
        };
        assert!(!at(view().top()));
        assert!(at(view().top() + 1.0));
    }

    /// A part running off every edge leaves no caption rather than one
    /// over it.
    #[test]
    fn a_part_that_fills_the_view_is_not_written_on() {
        assert_eq!(
            place(view(), &[(SIZE, OWN, view())], &boxes(&[view()])),
            [None]
        );
    }

    /// A body against one side of the view: the caption is slid inside
    /// it. Reds if a caption may leave the view.
    #[test]
    fn a_caption_stays_inside_the_view() {
        let own = body(100.0, 200.0, 60.0, 150.0);
        let placed = place(view(), &[(SIZE, OWN, own)], &boxes(&[own]))[0].expect("there is room");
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
                slide: pncad::document::straight(),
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
                slide: pncad::document::straight(),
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
                    let eye = Eye::new(&camera, rect, size, 1.0).expect("a view");
                    let seen =
                        super::seen(&index, &display, &std::collections::BTreeMap::new(), eye)
                            .expect("the bar is in its own space");
                    let wanted: Vec<_> = seen
                        .captioned
                        .iter()
                        .map(|(&about, bodies)| (vec2(210.0, 14.0), about, bodies.held))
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
                    let at = super::place(rect, &apart(&wanted), &taken, &|face, each| {
                        eye.outlines(&index, &display, face, each);
                    });
                    for at in at.into_iter().flatten() {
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
