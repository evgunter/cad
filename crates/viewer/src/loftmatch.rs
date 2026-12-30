//! **How a loft's sections match, as the loft tool drafts it**: the
//! choice, the struts an author picks point by point, what trying the
//! loft said of them, and the point under the cursor.
//!
//! A loft commits the match it was shown with and no other
//! (`crates/sweep/README.md`, "A loft's correspondence is written on the
//! loft"). So a draft either holds a choice a person made, or none, and
//! then stands on `In order` where the trial of that builds, else on
//! `Wrap` where that does, and else on nothing ([`MatchDraft::stands`]).
//!
//! **Whether a match builds is the kernel's answer**, given by trying the
//! loft on a scratch document ([`Tried`]); its refusal is the only account
//! of why one does not. Nothing here judges a strut.
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use editor_core::eval::ProfilePieces;
use pncad::document::{
    Dimension, Doc, DrawnPiece, Evaluation, Failure, Formula, LoftMatch, LoftStrut, LoftStrutEnd,
    Node, NodeError, NodeErrorKind, ProfileProgram, RecipeNodeId, Sentence, SlotId, StrutId,
    ValuePayload,
};
use pncad::geom_core::{Point3, RigidMotion};
use pncad::sweep::{LoftError, SkinError};

use crate::camera::Camera;
use crate::input::ViewportSize;
use crate::pickindex::{
    EDGE_PICK_RADIUS_PX, SEAT_VERTEX_PICK_RADIUS_PX, ray_segment_closest, segment_distance_px,
};
use crate::vocab::vocabulary;

vocabulary! {
    /// **The ways to match that the row offers**, in its order.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum MatchChoice {
        /// [`LoftMatch::InOrder`].
        InOrder = "In order",
        /// [`LoftMatch::Wrap`].
        Wrap = "Wrap",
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
            Self::Wrap => {
                "join the sides that face the same way: each corner or side of one section goes \
                 to where the next faces as it does. For outlines with no inward bend, in parallel \
                 planes"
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

/// Whether `pieces`, what a profile draws, have `end`.
fn drawn(pieces: &ProfilePieces, end: &End) -> bool {
    let is = |piece: Option<DrawnPiece>| piece.as_ref() == Some(end.piece());
    match end {
        LoftStrutEnd::Vertex { .. } => {
            (pieces.vertices.iter().flatten()).any(|vertex| is(vertex.piece().drawn()))
        }
        LoftStrutEnd::Along { .. } => pieces.edges.iter().flatten().any(|edge| is(edge.drawn())),
    }
}

/// **`end` in words**, on a section that is `profile`: `start of step 1`,
/// `25% along step 0`. A step that is not `profile`'s says so, and so does
/// a piece that `profile` does not draw in `evaluation`;
/// a profile with no value has only its steps to look the end up in.
#[must_use]
pub fn end_said(
    doc: &Doc<ProfileProgram>,
    evaluation: Option<&Evaluation<f64>>,
    end: &End,
    profile: RecipeNodeId,
) -> String {
    let gone = |what: &str, verb: &str| {
        let profile = crate::nodes::name_of(doc, profile);
        format!("a {what} that {profile} no longer {verb}")
    };
    let pieces = evaluation
        .and_then(|evaluation| evaluation.value(profile))
        .and_then(|value| match &value.payload {
            ValuePayload::Profile(value) => Some(&value.pieces),
            _ => None,
        });
    let piece = match crate::axispick::piece_in(doc, end.piece()) {
        Some((id, _)) if id != profile => gone("step", "has"),
        None => gone("step", "has"),
        Some(_) if pieces.is_some_and(|pieces| !drawn(pieces, end)) => gone("piece", "draws"),
        Some((_, piece)) => piece,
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
        let chosen = |choice| Self {
            choice: Some(choice),
            ..Self::default()
        };
        let struts = match written {
            LoftMatch::InOrder => return Some(chosen(MatchChoice::InOrder)),
            LoftMatch::Wrap => return Some(chosen(MatchChoice::Wrap)),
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
            struts,
            ..chosen(MatchChoice::Points)
        })
    }

    /// **The choice the row shows, which is the one a commit writes**: the
    /// person's, or `builds`, what the trials say to fill in: `In order`
    /// where that builds, else `Wrap` where it does.
    #[must_use]
    pub fn stands(&self, builds: Option<MatchChoice>) -> Option<MatchChoice> {
        self.choice.or(builds)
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
    /// a strut left with none goes too. So does one that is now another
    /// written twice, as two are that only parted there.
    pub fn section_dropped(&mut self, section: usize) {
        for strut in &mut self.struts {
            if section < strut.ends.len() {
                strut.ends.remove(section);
            }
        }
        let mut kept: Vec<DraftStrut> = Vec::new();
        for strut in self.struts.drain(..) {
            let whole = strut.wants().is_none();
            let twice = whole && kept.iter().any(|held| held.ends == strut.ends);
            if !twice && strut.ends.iter().any(Option::is_some) {
                kept.push(strut);
            }
        }
        self.struts = kept;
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
            MatchChoice::Wrap => Ok(LoftMatch::Wrap),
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

/// **What trying a loft said**: where its sections stand, the struts it
/// built, and why it does not build.
#[derive(Clone, Debug)]
pub struct Tried {
    /// Each section's plane in the first one's coordinates
    /// ([`editor_core::eval::loft_section_planes`]), whether or not the
    /// loft builds; empty where they have none.
    pub planes: Vec<RigidMotion<f64>>,
    /// The points it ends at, its start's and its end's, in the same
    /// coordinates ([`editor_core::eval::loft_end_points`]).
    pub ends: [Option<Point3<f64>>; 2],
    /// The struts of the loft it built, in the same coordinates
    /// ([`editor_core::eval::loft_struts`]); empty where it does not.
    pub struts: Vec<Vec<Point3<f64>>>,
    /// Why it does not; `None` for one that builds.
    pub refused: Option<Refused>,
}

/// **Why a loft tried does not build.**
#[derive(Clone, Debug)]
pub enum Refused {
    /// The loft's failure, or that of a node before it.
    Failed(Box<Failure>, Blames),
    /// It was not tried, or not written: what stood in the way, in
    /// words.
    Unreached(Sentence),
}

/// **What answers a loft's failure**, which says whether the loft may be
/// committed with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blames {
    /// Its match: the row answers it, so the loft is not committed.
    Match,
    /// Its own values, the sections having been matched: where a section
    /// stands, and the degree. Its rows answer it once it is made, so it
    /// may be committed.
    Values,
    /// Neither, or nothing is known to: a section that no loft takes, a
    /// refusal from before the match was read, a fault of the kernel's.
    Another,
}

impl Blames {
    /// Of the loft `loft`, which has no value for `error`: its own, or
    /// that of a node before it, which no value of this loft answers though
    /// it be another loft's.
    #[must_use]
    pub fn of(loft: RecipeNodeId, error: &NodeError) -> Self {
        if error.node == loft {
            Self::of_kind(&error.kind)
        } else {
            Self::Another
        }
    }

    /// Of a loft that failed with `kind`.
    fn of_kind(kind: &NodeErrorKind) -> Self {
        match kind {
            NodeErrorKind::LoftStrut { .. } => Self::Match,
            NodeErrorKind::Skin { error, .. } => Self::of_skin(error),
            NodeErrorKind::Loft(error) => Self::of_loft(error),
            // An operand's failure, or a slot's.
            _ => Self::Another,
        }
    }

    /// Of a skin's refusal. Each variant is named, so that a new one is
    /// sorted here when it is added.
    fn of_skin(error: &SkinError) -> Self {
        match error {
            SkinError::Match(_) | SkinError::StrutsShareASlab { .. } => Self::Match,
            // Raised over a match that was read, and answered by the degree
            // or by moving a section.
            // So is a hole beside a point, by ending the loft at the outline.
            SkinError::CornerRimDegree { .. }
            | SkinError::PointDegree { .. }
            | SkinError::HoleBesidePoint { .. }
            | SkinError::NoParameterStep { .. } => Self::Values,
            // Read before the match is, so the sections were not compared:
            // the counts (the degree is one of the loft's values, but
            // nothing has been said to match), a section by itself, the
            // band. A section by itself is refused after the match too,
            // where its curve is made, and no value of the loft answers it
            // at either.
            SkinError::TooFewSections { .. }
            | SkinError::PlacementCount { .. }
            | SkinError::BadDegree { .. }
            | SkinError::Section { .. }
            | SkinError::Band(_)
            // The skin's own arithmetic, whose account names no value of
            // the loft.
            | SkinError::NotCompatible { .. }
            | SkinError::DomainNotUnit { .. }
            | SkinError::RowMotionUndecided { .. }
            | SkinError::ParametersInvalid { .. }
            | SkinError::Fit(_)
            | SkinError::KnotAlgebra(_)
            | SkinError::Structure(_)
            // A path sweep's, which a loft does not raise.
            | SkinError::Profile(_)
            | SkinError::PathTangentVanishes { .. }
            | SkinError::PathStationsCoincide { .. }
            | SkinError::PathFoldsBack { .. }
            | SkinError::PathRollAlongTangent { .. }
            | SkinError::PathUndecided { .. }
            | SkinError::StationNotFinite { .. } => Self::Another,
        }
    }

    /// Of a refusal of the body, sorted as [`Self::of_skin`] sorts.
    fn of_loft(error: &LoftError) -> Self {
        match error {
            LoftError::Skin(error) => Self::of_skin(error),
            // How the sections stand to each other, decided over the match,
            // and what their walls then come to. One of it is whether the
            // walls lie flat where the corner between them turns.
            LoftError::NotFinished { .. }
            | LoftError::TurnUndecided { .. }
            | LoftError::SectionRim { .. }
            | LoftError::ReversedStacking { .. }
            | LoftError::PointNotPast { .. }
            | LoftError::PointUndecided { .. }
            | LoftError::DegenerateStacking { .. }
            | LoftError::CornerRimFlat { .. }
            | LoftError::PinnedCorner { .. }
            | LoftError::CornerEscalated { .. }
            | LoftError::JointEscalated { .. }
            | LoftError::SectionsTouch { .. }
            | LoftError::ClearanceUndecided { .. }
            | LoftError::FarSectionNotForward { .. }
            | LoftError::FarStackingEscalated { .. }
            | LoftError::StackingEscalated { .. } => Self::Values,
            // Read before the match is.
            LoftError::SectionNotFinite { .. }
            | LoftError::PointNotFinite { .. }
            // Raised over the match, as the skin's own is before it: a
            // tolerance with no band, which no value of the loft answers.
            | LoftError::Band(_)
            // Faults of the assembly, whose accounts name no value.
            | LoftError::Euler(_)
            | LoftError::ClearanceFault { .. } => Self::Another,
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

    /// What answers it.
    #[must_use]
    pub fn blames(&self) -> Blames {
        match self {
            Self::Failed(_, blames) => *blames,
            Self::Unreached(_) => Blames::Another,
        }
    }

    /// **Why the loft is not committed with it**; `None` where it may be.
    /// The account itself is [`Self::said`]'s, and stands above.
    #[must_use]
    pub fn withheld(&self) -> Option<&'static str> {
        match self.blames() {
            Blames::Match => Some("the sections do not match yet: the reason is above"),
            Blames::Another => Some("the loft cannot be made: the reason is above"),
            Blames::Values => None,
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

/// How long each chord of `points` is.
fn chords(points: &[Point3<f64>]) -> Vec<f64> {
    (points.windows(2))
        .map(|pair| (pair[1] - pair[0]).norm())
        .collect()
}

impl Side {
    /// `at` of the way along the side as its author drew it, as a part of
    /// the way along [`Self::points`], or the other way round.
    fn walked(&self, at: f64) -> f64 {
        if self.reversed { 1.0 - at } else { at }
    }

    /// The point `at` of the way along the side as drawn, by length.
    fn along(&self, at: f64) -> Option<Point3<f64>> {
        let chords = chords(&self.points);
        let mut left = self.walked(at) * chords.iter().sum::<f64>();
        for (pair, chord) in self.points.windows(2).zip(chords) {
            if left <= chord && chord > 0.0 {
                return Some(pair[0] + (pair[1] - pair[0]) * (left / chord).max(0.0));
            }
            left -= chord;
        }
        self.points.last().copied()
    }

    /// How far along the side as drawn the point `s` of the way along chord
    /// `chord` of [`Self::points`] is, by length: what [`Self::along`] finds
    /// a point from.
    fn part_at(&self, chord: usize, s: f64) -> f64 {
        let chords = chords(&self.points);
        let before: f64 = chords[..chord].iter().sum();
        self.walked((before + s * chords[chord]) / chords.iter().sum::<f64>())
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

/// `strut`, with the points before and after it that its loft ends at.
#[must_use]
pub fn to_ends(strut: Vec<Point3<f64>>, ends: [Option<Point3<f64>>; 2]) -> Vec<Point3<f64>> {
    let [before, after] = ends;
    before.into_iter().chain(strut).chain(after).collect()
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
///
/// What of a side is behind the eye is passed over, a flattened segment at
/// a time, and the side counts as long in the picture.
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
            let pixels: Vec<Option<[f64; 2]>> =
                side.points.iter().map(|&point| pixel(point)).collect();
            let whole: f64 = (pixels.windows(2))
                .map(|pair| Some(apart(pair[0]?, pair[1]?)))
                .sum::<Option<f64>>()
                .unwrap_or(f64::INFINITY);
            let reach = SEAT_VERTEX_PICK_RADIUS_PX.min((whole / 3.0).max(EDGE_PICK_RADIUS_PX));
            // The vertex at the far end is the next side's own.
            if let (Some(&Some(first)), Some(vertex)) = (pixels.first(), &side.vertex) {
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
            for (chord, (pair, ends)) in (pixels.windows(2).zip(side.points.windows(2))).enumerate()
            {
                let &[Some(from), Some(to)] = pair else {
                    continue;
                };
                let (distance, near) = segment_distance_px(cursor, from, to);
                if distance <= EDGE_PICK_RADIUS_PX
                    && let Ok(ray) = camera.ray_through(near, viewport)
                {
                    // Measured along the side itself, which the picture
                    // foreshortens.
                    let (s, _) = ray_segment_closest(&ray, ends[0], ends[1]);
                    let end = along(piece.clone(), hundredths(side.part_at(chord, s), whole));
                    offer((wants, false, distance), Point { section, end });
                }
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

    /// *Red if* two struts that part only on the section that leaves are
    /// both written, or one still without a point is taken for either.
    #[test]
    fn struts_that_parted_on_the_section_that_leaves_are_written_once() {
        let mut draft = MatchDraft::default();
        draft.choose(MatchChoice::Points);
        for last in [20, 30] {
            draft.point(0, end(10), 2);
            draft.point(1, end(last), 2);
        }
        draft.section_dropped(1);
        assert_eq!(drafted(&draft), [[Some(end(10))]]);
    }

    /// **A seam that turns is answered by the loft's heights**, and a
    /// refusal from before the match was read by nothing here.
    ///
    /// *Red if* an unfinished body withholds the commit, or a section by
    /// itself is said to match.
    #[test]
    fn a_seam_that_turns_is_the_values_to_answer_and_a_section_by_itself_is_not() {
        let turning = topo::NotFinished::for_tests(vec![topo::ValidationError::MixedDihedral {
            edge: topo::EdgeKey::default(),
            stations: geom_brep::MixedStations::Sign {
                convex: 7,
                concave: 6,
            },
        }]);
        let turning = LoftError::NotFinished { findings: turning };
        assert_eq!(
            Blames::of_kind(&NodeErrorKind::Loft(turning)),
            Blames::Values
        );
        let alone = SkinError::Section {
            section: 1,
            source: pncad::sweep::ProfileRefusal::Empty,
        };
        let alone = NodeErrorKind::Loft(LoftError::Skin(alone));
        assert_eq!(Blames::of_kind(&alone), Blames::Another);
    }

    /// *Red if* a loft that could not be tried may be committed, or is told
    /// as a match that fails.
    #[test]
    fn a_loft_not_tried_is_withheld_and_blames_no_match() {
        let refused = Refused::Unreached("the run stopped".to_owned().into());
        assert_eq!(refused.blames(), Blames::Another);
        let withheld = refused.withheld().expect("withheld");
        assert!(!withheld.contains("match"), "{withheld}");
    }

    /// *Red if* the row fills in a choice whose trial does not build, or
    /// puts the filled one over the person's own.
    #[test]
    fn a_choice_is_filled_in_only_where_it_builds_and_nobody_chose() {
        let mut draft = MatchDraft::default();
        assert_eq!(draft.stands(None), None);
        let filled = Some(MatchChoice::Wrap);
        assert_eq!(draft.stands(filled), filled);
        draft.choose(MatchChoice::Points);
        assert_eq!(draft.stands(filled), Some(MatchChoice::Points));
    }
}
