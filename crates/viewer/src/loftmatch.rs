//! **How a loft's sections match, as the loft tool drafts it**: the
//! choice, the struts an author picks point by point, what trying the
//! loft said of them, and the point under the cursor.
//!
//! A loft commits the match it was shown with and no other
//! (`crates/sweep/README.md`, "A loft's correspondence is written on the
//! loft"). So a draft either holds a choice a person made, or none, and
//! then stands on `In order` where the trial of that builds and on
//! nothing where it does not ([`MatchDraft::stands`]).
//!
//! **Whether a match builds is the kernel's answer**, given by trying the
//! loft on a scratch document ([`Tried`]); its refusal is the only account
//! of why one does not. Nothing here judges a strut.
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use pncad::document::{
    Dimension, Doc, DrawnPiece, Failure, Formula, LoftMatch, LoftStrut, LoftStrutEnd, Node,
    NodeErrorKind, ProfileProgram, RecipeNodeId, Sentence, SlotId, StrutId,
};
use pncad::geom_core::{Point3, RigidMotion};

use crate::camera::Camera;
use crate::input::ViewportSize;
use crate::pickindex::{
    EDGE_PICK_RADIUS_PX, SEAT_VERTEX_PICK_RADIUS_PX, ray_segment_closest, segment_distance_px,
};
use crate::vocab::vocabulary;

vocabulary! {
    /// **The ways to match that the row offers**, in its order. `Wrap`,
    /// which the kernel does not build yet
    /// (`work/loftmatch/a-wrapped-loft-needs-walls-whose-rim-is-one-point.md`),
    /// goes between the two.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum MatchChoice {
        /// [`LoftMatch::InOrder`].
        InOrder = "In order",
        /// [`LoftMatch::Struts`].
        Points = "Match points",
    }

    /// Every choice, with its button's label.
    pub const ALL;
}

impl MatchChoice {
    /// What its button's hover says it does.
    #[must_use]
    pub fn does(self) -> &'static str {
        match self {
            Self::InOrder => {
                "join the first corner of every section, then the second, and so on, each \
                 counted from where its outline starts"
            }
            Self::Points => {
                "join the points you pick, one on each section: the loft has a strut through \
                 them, and its walls run from strut to strut"
            }
        }
    }
}

/// A strut's end as drafted: what the document will hold.
pub type End = LoftStrutEnd<Formula>;

/// The end `hundredths` of the way along `piece` as drawn.
fn along(piece: DrawnPiece, hundredths: u32) -> End {
    let Ok(fraction) = Formula::scalar(f64::from(hundredths) / 100.0) else {
        unreachable!("a whole number of hundredths is finite")
    };
    LoftStrutEnd::Along { piece, fraction }
}

/// **How far along its piece `end` is**, 0 at a vertex, under the
/// variables of `doc`; `None` where its fraction has no one value.
#[must_use]
pub fn part(doc: &Doc<ProfileProgram>, end: &End) -> Option<f64> {
    let fraction = match end {
        LoftStrutEnd::Vertex { .. } => return Some(0.0),
        LoftStrutEnd::Along { fraction, .. } => fraction,
    };
    if let Some(literal) = fraction.literal_value() {
        return Some(literal);
    }
    let of = (
        SlotId::StrutFraction {
            strut: 0,
            section: 0,
        },
        Dimension::Scalar,
    );
    let row = crate::props::formula_row(doc, of, String::new(), fraction);
    match row.value.ok()?.one()? {
        crate::props::SlotValue::Continuous(value) => Some(value),
        crate::props::SlotValue::Count(_) => None,
    }
}

/// **`end` in words**, on a section that is `profile`: `start of step 1`,
/// `25% along step 0`. A piece that is not `profile`'s says so.
#[must_use]
pub fn end_said(doc: &Doc<ProfileProgram>, end: &End, profile: RecipeNodeId) -> String {
    let piece = match crate::axispick::piece_in(doc, end.piece()) {
        Some((id, piece)) if id == profile => piece,
        _ => format!(
            "a step that {} no longer has",
            crate::nodes::name_of(doc, profile)
        ),
    };
    match (end, part(doc, end)) {
        (LoftStrutEnd::Vertex { .. }, _) => format!("start of {piece}"),
        (LoftStrutEnd::Along { .. }, Some(at)) => {
            format!("{}% along {piece}", (at * 1000.0).round() / 10.0)
        }
        (LoftStrutEnd::Along { .. }, None) => format!("part way along {piece}"),
    }
}

/// **One strut being drafted**: an end for each section, `None` until its
/// point is picked.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DraftStrut {
    /// The strut of the loft edited that it is, so that the walls named
    /// by it keep their names.
    id: Option<StrutId>,
    ends: Vec<Option<End>>,
}

impl DraftStrut {
    /// Its ends, one for each section in skin order.
    #[must_use]
    pub fn ends(&self) -> &[Option<End>] {
        &self.ends
    }

    /// The first section it has no point on.
    pub fn wants(&self) -> Option<usize> {
        self.ends.iter().position(Option::is_none)
    }
}

/// **What a match still needs before it is one** ([`MatchDraft::stated`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unstated {
    /// No choice stands.
    Choice,
    /// `Match points`, and no strut yet.
    Struts,
    /// Strut `strut` has no point on section `section`.
    End {
        /// Its place in the list.
        strut: usize,
        /// The section, in skin order.
        section: usize,
    },
}

/// **The match a loft tool drafts.**
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MatchDraft {
    /// The choice a person made; `None` while nobody has.
    choice: Option<MatchChoice>,
    /// The struts, kept while another choice stands.
    struts: Vec<DraftStrut>,
    /// The strut whose row was pressed: the next point is its end.
    moved: Option<usize>,
}

impl MatchDraft {
    /// **The match `matching` as a draft of it**: the loft `node`'s own,
    /// each fraction still reading the variable it reads.
    #[must_use]
    pub fn of(doc: &Doc<ProfileProgram>, node: RecipeNodeId) -> Option<Self> {
        let Node::Loft { matching, .. } = doc.node(node)? else {
            return None;
        };
        let written = matching
            .try_map(&mut |var| {
                Ok::<_, core::convert::Infallible>(Formula::var(*var, Dimension::Scalar))
            })
            .unwrap_or_else(|never| match never {});
        let struts = match written {
            LoftMatch::InOrder => {
                return Some(Self {
                    choice: Some(MatchChoice::InOrder),
                    ..Self::default()
                });
            }
            LoftMatch::Struts(struts) => struts,
        };
        let struts = struts
            .into_iter()
            .map(|LoftStrut { ends, id }| DraftStrut {
                id,
                ends: ends.into_iter().map(Some).collect(),
            })
            .collect();
        Some(Self {
            choice: Some(MatchChoice::Points),
            struts,
            moved: None,
        })
    }

    /// **The choice the row shows, which is the one a commit writes**: the
    /// person's, or `In order` where `builds` says that its trial does.
    #[must_use]
    pub fn stands(&self, builds: bool) -> Option<MatchChoice> {
        self.choice
            .or_else(|| builds.then_some(MatchChoice::InOrder))
    }

    /// The person chose `choice`.
    pub fn choose(&mut self, choice: MatchChoice) {
        self.choice = Some(choice);
        self.moved = None;
    }

    /// The struts, in list order.
    #[must_use]
    pub fn struts(&self) -> &[DraftStrut] {
        &self.struts
    }

    /// The strut the next point goes to, `None` for one not begun: the one
    /// whose row was pressed, or one still without a point.
    #[must_use]
    pub fn open(&self) -> Option<usize> {
        self.moved
            .or_else(|| self.struts.iter().position(|strut| strut.wants().is_some()))
    }

    /// Whether the next point can go on `section` without moving one
    /// picked there.
    #[must_use]
    pub fn wanting(&self, section: usize) -> bool {
        self.open()
            .is_none_or(|open| matches!(self.struts[open].ends.get(section), Some(None)))
    }

    /// The row of strut `strut` was pressed: the next point is its end, or
    /// not where it was that already.
    pub fn press(&mut self, strut: usize) {
        self.moved = (self.moved != Some(strut) && strut < self.struts.len()).then_some(strut);
    }

    /// Strut `strut` leaves the list.
    pub fn remove(&mut self, strut: usize) {
        if strut < self.struts.len() {
            self.struts.remove(strut);
            self.moved = None;
        }
    }

    /// **A point picked on section `section` of `sections`**: the end
    /// there of the strut that is open ([`Self::open`]), or of a new one.
    pub fn point(&mut self, section: usize, end: End, sections: usize) {
        let at = self.open().unwrap_or_else(|| {
            self.struts.push(DraftStrut {
                id: None,
                ends: vec![None; sections],
            });
            self.struts.len() - 1
        });
        if let Some(held) = self.struts[at].ends.get_mut(section) {
            *held = Some(end);
        }
        self.moved = None;
    }

    /// A section was added last: every strut needs a point there.
    pub fn section_added(&mut self) {
        for strut in &mut self.struts {
            strut.ends.push(None);
        }
        self.moved = None;
    }

    /// Section `section` left: every strut's point there goes with it, and
    /// a strut left with none goes too.
    pub fn section_dropped(&mut self, section: usize) {
        for strut in &mut self.struts {
            if section < strut.ends.len() {
                strut.ends.remove(section);
            }
        }
        self.struts
            .retain(|strut| strut.ends.iter().any(Option::is_some));
        self.moved = None;
    }

    /// **The match of `stands`, whole**: what the trial and the commit
    /// write. `None` is the choice a person made.
    ///
    /// # Errors
    ///
    /// What it still needs.
    pub fn stated(&self, stands: Option<MatchChoice>) -> Result<LoftMatch<Formula>, Unstated> {
        match stands.or(self.choice).ok_or(Unstated::Choice)? {
            MatchChoice::InOrder => Ok(LoftMatch::InOrder),
            MatchChoice::Points if self.struts.is_empty() => Err(Unstated::Struts),
            MatchChoice::Points => (self.struts.iter().enumerate())
                .map(|(strut, drafted)| {
                    let ends = (drafted.ends.iter().enumerate())
                        .map(|(section, end)| match end {
                            Some(end) => Ok(end.clone()),
                            None => Err(Unstated::End { strut, section }),
                        })
                        .collect::<Result<_, _>>()?;
                    Ok(LoftStrut {
                        ends,
                        id: drafted.id,
                    })
                })
                .collect::<Result<_, _>>()
                .map(LoftMatch::Struts),
        }
    }
}

/// **What trying a loft said**: where its sections stand, and why it does
/// not build.
#[derive(Clone, Debug)]
pub struct Tried {
    /// Each section's plane in the first one's coordinates
    /// ([`editor_core::eval::loft_section_planes`]), whether or not the
    /// loft builds; empty where they have none.
    pub planes: Vec<RigidMotion<f64>>,
    /// Why it does not; `None` for one that builds.
    pub refused: Option<Refused>,
}

/// **Why a loft tried does not build.**
#[derive(Clone, Debug)]
pub enum Refused {
    /// The loft's own failure.
    Failed(Box<Failure>, Blames),
    /// It was not reached, or not written: what stood in the way, in
    /// words.
    Unreached(Sentence),
}

/// **What a loft's failure is of.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blames {
    /// Its match: the row answers it, so it is not committed.
    Match,
    /// Something else, which the values of the loft once made may answer.
    Another,
}

impl Blames {
    /// Of a loft that failed with `kind`.
    #[must_use]
    pub fn of(kind: &NodeErrorKind) -> Self {
        match kind {
            NodeErrorKind::LoftStrut { .. } => Self::Match,
            NodeErrorKind::Skin { error, .. }
                if matches!(
                    **error,
                    pncad::sweep::SkinError::Match(_)
                        | pncad::sweep::SkinError::StrutsShareASlab { .. }
                ) =>
            {
                Self::Match
            }
            _ => Self::Another,
        }
    }
}

impl Refused {
    /// Its sentences, told for a reader working in `notation`: the
    /// headline, and the mechanism where the kernel writes it apart.
    #[must_use]
    pub fn said(&self, notation: crate::props::Notation) -> Vec<Sentence> {
        match self {
            Self::Failed(failure, _) => core::iter::once(failure.headline(notation))
                .chain(failure.account(notation))
                .collect(),
            Self::Unreached(said) => vec![said.clone()],
        }
    }

    /// Whether the match has to change before the loft is committed.
    #[must_use]
    pub fn holds_the_commit(&self) -> bool {
        match self {
            Self::Failed(_, Blames::Match) | Self::Unreached(_) => true,
            Self::Failed(_, Blames::Another) => false,
        }
    }
}

/// **One side of a section, where the loft stands it**: from its own
/// vertex to the next, in the loop's canonical sense.
#[derive(Clone, Debug)]
pub struct Side {
    /// The loop it is a side of.
    pub loop_: usize,
    /// The vertex the side is drawn from here, as the piece that starts
    /// there.
    pub vertex: Option<DrawnPiece>,
    /// The piece the side is.
    pub piece: Option<DrawnPiece>,
    /// Whether the loop is walked against the way its author drew it.
    pub reversed: bool,
    /// The side, flattened.
    pub points: Vec<Point3<f64>>,
}

impl Side {
    /// The point `at` of the way along the side as drawn, by length.
    fn along(&self, at: f64) -> Option<Point3<f64>> {
        let lengths: Vec<f64> = (self.points.windows(2))
            .map(|pair| (pair[1] - pair[0]).norm())
            .collect();
        let whole: f64 = lengths.iter().sum();
        let mut left = whole * if self.reversed { 1.0 - at } else { at };
        for (pair, length) in self.points.windows(2).zip(lengths) {
            if left <= length && length > 0.0 {
                return Some(pair[0] + (pair[1] - pair[0]) * (left / length).max(0.0));
            }
            left -= length;
        }
        self.points.last().copied()
    }
}

/// **Where `end` is on `section`**, the sides of one section; `None` where
/// the section does not draw its piece.
#[must_use]
pub fn place(doc: &Doc<ProfileProgram>, section: &[Side], end: &End) -> Option<Point3<f64>> {
    match end {
        LoftStrutEnd::Vertex { piece } => section
            .iter()
            .find(|side| side.vertex.as_ref() == Some(piece))?
            .points
            .first()
            .copied(),
        LoftStrutEnd::Along { piece, .. } => section
            .iter()
            .find(|side| side.piece.as_ref() == Some(piece))?
            .along(part(doc, end)?),
    }
}

/// **The struts `In order` gives `sections`**: vertex `k` of every
/// section's loop on one. `None` where the sections have not as many of
/// each.
#[must_use]
pub fn in_order(sections: &[Vec<Side>]) -> Option<Vec<Vec<Point3<f64>>>> {
    let loops = |section: &[Side]| section.iter().map(|side| side.loop_).collect::<Vec<_>>();
    let first = loops(sections.first()?);
    if sections.iter().any(|section| loops(section) != first) {
        return None;
    }
    (0..first.len())
        .map(|at| {
            (sections.iter())
                .map(|section| section[at].points.first().copied())
                .collect()
        })
        .collect()
}

/// **The point a click takes**: a section, and the end it gives a strut
/// there.
#[derive(Clone, Debug, PartialEq)]
pub struct Point {
    /// The section, in skin order.
    pub section: usize,
    /// The end.
    pub end: End,
}

/// The steps a point along a side is rounded to, in hundredths of the
/// side, the coarsest first: the finest that is still
/// [`EDGE_PICK_RADIUS_PX`] on screen is taken, so that a click lands on a
/// round part. Each is a whole number of the next, so a middle and a
/// quarter are there at every zoom.
const STEPS: [u32; 3] = [25, 5, 1];

/// `t` of the way along a side `px` long on screen, in hundredths, on the
/// step [`STEPS`] gives, and never at an end: a vertex is picked as one.
fn hundredths(t: f64, px: f64) -> u32 {
    let step = STEPS
        .into_iter()
        .rfind(|&step| f64::from(step) / 100.0 * px >= EDGE_PICK_RADIUS_PX)
        .unwrap_or(STEPS[0]);
    let last = 100 / step - 1;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let at = (t * 100.0 / f64::from(step)).round() as u32;
    at.clamp(1, last) * step
}

/// How far apart two pixels are.
fn apart(a: [f64; 2], b: [f64; 2]) -> f64 {
    ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt()
}

/// **The point under the cursor**, of the sections where the loft stands
/// them: a vertex within [`SEAT_VERTEX_PICK_RADIUS_PX`], narrowed on a
/// short side to a third of it so that its middle stays pickable, else a
/// point along the side within [`EDGE_PICK_RADIUS_PX`]. A section that is
/// `wanting` a point is meant before one that is not, a vertex of it
/// included, since the sections lie on one another in the picture.
#[must_use]
pub fn under(
    sections: &[Vec<Side>],
    wanting: impl Fn(usize) -> bool,
    camera: &Camera,
    viewport: ViewportSize,
    cursor: [f64; 2],
) -> Option<Point> {
    let projector = camera.projector(viewport.aspect()?).ok()?;
    let pixel = |point: Point3<f64>| {
        let ndc = projector.project(point).ok()??;
        viewport.cursor_of([ndc[0], ndc[1]])
    };
    // Ranked: a section with room, a vertex, the nearer.
    let mut best: Option<((bool, bool, f64), Point)> = None;
    let mut offer = |rank: (bool, bool, f64), point: Point| {
        let nearer = |held: &(bool, bool, f64)| {
            (rank.0, rank.1)
                .cmp(&(held.0, held.1))
                .then(held.2.total_cmp(&rank.2))
                .is_gt()
        };
        if best.as_ref().is_none_or(|(held, _)| nearer(held)) {
            best = Some((rank, point));
        }
    };
    for (section, sides) in sections.iter().enumerate() {
        let wants = wanting(section);
        for side in sides {
            let Some(pixels) = (side.points.iter())
                .map(|&point| pixel(point))
                .collect::<Option<Vec<_>>>()
            else {
                continue;
            };
            let lengths: Vec<f64> = (pixels.windows(2))
                .map(|pair| apart(pair[0], pair[1]))
                .collect();
            let whole: f64 = lengths.iter().sum();
            let reach = SEAT_VERTEX_PICK_RADIUS_PX.min((whole / 3.0).max(EDGE_PICK_RADIUS_PX));
            // The vertex at the far end is the next side's own.
            if let (Some(&first), Some(vertex)) = (pixels.first(), &side.vertex) {
                let (distance, _) = segment_distance_px(cursor, first, first);
                if distance <= reach {
                    let end = LoftStrutEnd::Vertex {
                        piece: vertex.clone(),
                    };
                    offer((wants, true, distance), Point { section, end });
                }
            }
            let Some(piece) = side.piece.as_ref().filter(|_| whole > 0.0) else {
                continue;
            };
            // Measured along the side itself, which the picture foreshortens.
            let chords: Vec<f64> = (side.points.windows(2))
                .map(|pair| (pair[1] - pair[0]).norm())
                .collect();
            let long: f64 = chords.iter().sum();
            let mut before = 0.0;
            for ((pair, ends), chord) in
                (pixels.windows(2).zip(side.points.windows(2))).zip(&chords)
            {
                let (distance, near) = segment_distance_px(cursor, pair[0], pair[1]);
                if distance <= EDGE_PICK_RADIUS_PX
                    && let Ok(ray) = camera.ray_through(near, viewport)
                {
                    let (s, _) = ray_segment_closest(&ray, ends[0], ends[1]);
                    let at = hundredths((before + s * chord) / long, whole);
                    let at = if side.reversed { 100 - at } else { at };
                    let end = along(piece.clone(), at);
                    offer((wants, false, distance), Point { section, end });
                }
                before += chord;
            }
        }
    }
    best.map(|(_, point)| point)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]

    use pncad::document::{MintId, StepId};
    use pncad::select::PieceRole;

    use super::*;

    /// A point a section's program does not have to resolve: only which
    /// one it is matters here.
    fn end(at: u32) -> End {
        let piece = DrawnPiece {
            step: StepId(MintId::new(1, 1)),
            role: PieceRole::Leg,
            member: Vec::new(),
        };
        along(piece, at)
    }

    fn drafted(draft: &MatchDraft) -> Vec<Vec<Option<End>>> {
        (draft.struts().iter())
            .map(|strut| strut.ends().to_vec())
            .collect()
    }

    /// *Red if* a click half way along a long side reads 49%, a short side
    /// is cut finer than a click can aim, or a click by a corner reads 0%
    /// or 100%, which is the corner and not a point of the side.
    #[test]
    fn a_click_lands_on_a_round_part_of_the_side_and_never_on_its_end() {
        assert_eq!(hundredths(0.494, 300.0), 50);
        assert_eq!(hundredths(0.32, EDGE_PICK_RADIUS_PX * 4.0), 25);
        assert_eq!(hundredths(0.32, 1.0), 25);
        for px in [1.0, 30.0, 300.0, 3000.0] {
            for t in [0.0, 1.0] {
                let at = hundredths(t, px);
                assert!((1..100).contains(&at), "{t} of {px} px: {at}");
            }
        }
    }

    /// *Red if* the struts of a loft that gains a section are taken for
    /// whole, or a section that leaves takes another's points with it.
    #[test]
    fn a_struts_points_follow_the_sections_picked() {
        let mut draft = MatchDraft::default();
        draft.choose(MatchChoice::Points);
        draft.point(0, end(10), 2);
        draft.point(1, end(20), 2);
        assert!(draft.stated(None).is_ok());

        draft.section_added();
        let wants = Unstated::End {
            strut: 0,
            section: 2,
        };
        assert_eq!(draft.stated(None), Err(wants));
        draft.point(2, end(30), 3);
        // Begun on the section that leaves next, and on no other.
        draft.point(0, end(40), 3);

        draft.section_dropped(0);
        assert_eq!(drafted(&draft), [[Some(end(20)), Some(end(30))]]);
        assert!(draft.stated(None).is_ok());
    }

    /// *Red if* the row fills in a choice whose trial does not build, or
    /// puts the filled one over the person's own.
    #[test]
    fn a_choice_is_filled_in_only_where_it_builds_and_nobody_chose() {
        let mut draft = MatchDraft::default();
        assert_eq!(draft.stands(false), None);
        assert_eq!(draft.stands(true), Some(MatchChoice::InOrder));
        draft.choose(MatchChoice::Points);
        assert_eq!(draft.stands(true), Some(MatchChoice::Points));
    }
}
