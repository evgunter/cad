//! **The band-end model**: what predicate 6 decided at an open chain's
//! end, as the plans read it — the section a plane end face cuts from a
//! band ([`EndSection`]), and a turn ([`Turn`]): where its two bands
//! meet ([`TurnMeet`]) and how its mitre meets the third edge
//! ([`TurnRunOut`], [`Overrun`]), with the accessors the
//! plans read a turn through (which foot a band ends at on each face,
//! [`Turn::foot_on`]); the per-end verdict itself ([`BandEnd`]); and
//! the mixed corner predicate 6 admitted ([`MixedVertex`]). The
//! decisions that mint these are [`super::battery`]'s; nothing here
//! decides.

use geom_brep::TiltedSection;
use geom_core::{Point3, Real, Vec3};
use topo::{EdgeKey, FaceKey, VertexKey};

use super::seam::Seam;
use super::trihedron::Trihedron;

/// **What a band's plane end face cuts from it**: a chord from a plane
/// band, from a cylinder band the kind [`cap_transverse`] picked, and
/// from a band about a circular rim, whose end face holds the rim's
/// axis, the ball's circle or a frustum's generator — one kind per
/// configuration (D3).
///
/// [`cap_transverse`]: super::battery::cap_transverse
#[derive(Clone, Debug)]
pub enum EndSection<T: Real> {
    /// A chamfer's section, the straight chord between the feet: a
    /// strip's by a plane at any angle, a frustum's by a plane through
    /// its axis.
    Chord,
    /// The end face is perpendicular to the spine: the section is the
    /// circle of the band's radius about the spine's crossing, a circle
    /// only where the cap's departure from perpendicular, held here, is
    /// Zero.
    Circle(geom_core::MarginDiag),
    /// The end face is oblique: the section is this ellipse, its axis the
    /// end face's unit normal, its minor semi-axis the band's radius
    /// across the tilt and its major the radius over the cosine of the
    /// tilt, along the tilt's trace. Its centre runs off as the end face
    /// nears the spine, so it is not placed here: the plan holds it at a
    /// foot, a point of its arc.
    Ellipse(TiltedSection<T>),
}

/// **The ends predicate 6 cut off**, each the end at one vertex of one
/// link. A vertex may end several links and cut off only some of them (a
/// ruled link meets its cap at a corner whose rims are requested too), so
/// an end is read by its link and its vertex together.
#[derive(Clone, Debug)]
pub struct CutOffs<T: Real>(Vec<(EdgeKey, VertexKey, EndSection<T>)>);

impl<T: Real> CutOffs<T> {
    pub(super) fn none() -> Self {
        Self(Vec::new())
    }

    pub(super) fn push(&mut self, link: EdgeKey, vertex: VertexKey, section: EndSection<T>) {
        self.0.push((link, vertex, section));
    }

    /// The section the end of `link` at `vertex` is cut off in, `None`
    /// where that end is no cut-off.
    pub fn at(&self, link: EdgeKey, vertex: VertexKey) -> Option<&EndSection<T>> {
        self.0
            .iter()
            .find(|(e, v, _)| (*e, *v) == (link, vertex))
            .map(|(_, _, section)| section)
    }

    /// Every cut-off end, its link's edge first.
    pub fn iter(&self) -> impl Iterator<Item = &(EdgeKey, VertexKey, EndSection<T>)> {
        self.0.iter()
    }
}

/// **A turn predicate 6 admitted**: two of a trivalent vertex's three
/// edges requested ([`Trihedron::edges`]), the third
/// ([`Trihedron::third`]) not, and the two bands' feet on it decided one
/// point or definitely apart (`battery::turn_at`). The two bands meet
/// along their intersection, from [`TurnMeet::crossing`] on the face
/// they share down to the third edge's face that the nearer foot lies
/// on; where the feet stand apart, the band reaching further is cut off
/// past the mitre by that face ([`Overrun`]). The third edge ends at
/// `foot`. The battery's reading of the
/// turn is the only one: the planar band's plan carves from these
/// fields.
#[derive(Clone, Debug)]
pub struct Turn<T: Real> {
    /// The vertex the two bands end at.
    pub vertex: VertexKey,
    /// The two bands and where they meet, read before the verdict.
    pub meet: TurnMeet<T>,
    /// Where the third edge ends: at a mitre the midpoint of the two bands'
    /// feet on it, which the verdict put within its zero band of each
    /// other; at an overrun the far band's foot.
    pub foot: Point3<T>,
    /// What the verdict decided of the feet.
    pub run_out: TurnRunOut<T>,
}

/// **A turn's two bands and where they meet**, read off the two links
/// and the trihedron they make (`battery::turn_reading`), and what the
/// plan carves the mitre between. Its pairs, the trihedron's
/// [`Trihedron::edges`] and [`Trihedron::others`] among them, are one
/// per band, in the order of the trihedron's edges, all minted together
/// from one pair of links; an index into one ([`Overrun::far`]) indexes
/// them all.
#[derive(Clone, Copy, Debug)]
pub struct TurnMeet<T: Real> {
    /// The trihedron the two requested links make at the vertex, its
    /// edges in key order.
    pub trihedron: Trihedron,
    /// Each requested edge's unit direction out of the turn's vertex.
    pub out: [Vec3<T>; 2],
    /// Where the two bands' trimlines on `shared` cross.
    pub crossing: Point3<T>,
    /// The bands' seam where a band goes about a circular rim, `None`
    /// where both are straight and the mitre lies in a plane.
    pub seam: Option<Seam<T>>,
}

/// **How a turn's mitre meets its third edge** ([`Turn::run_out`]).
#[derive(Clone, Debug)]
pub enum TurnRunOut<T: Real> {
    /// The two bands' feet on the third edge are one point, so the mitre
    /// lands on it and four edges meet there: the coincidence the
    /// verdict decided ([`topo::Relation::CommonFoot`], the gap and the
    /// chord both decided Zero).
    Mitre(topo::Coincidence),
    /// The feet stand definitely apart, both readings on one side: the
    /// OVERRUN.
    Overrun(Overrun<T>),
}

/// **A turn's overrun**: the mitre lands first on the near band's face
/// of the third edge, at `end` on that band's trimline, and the far band
/// `far` is cut off past it by that face, from `end` down to its own
/// foot ([`Turn::foot`]) — band `far`'s cut-off at that face, clipped at
/// `end`. A fillet's cut-off arc is tangent to the mitre at `end` and to
/// the third edge at the far foot (the crate README's turn clause). A
/// just-definite overrun leaves an edge from `end` to the far foot, a
/// chord or an arc, barely longer than the band's `escalate` width.
#[derive(Clone, Debug)]
pub struct Overrun<T: Real> {
    /// The far band, as an index into [`Trihedron::edges`].
    pub far: usize,
    /// The mitre's end `q`, on the near band's trimline on its face of
    /// the third edge: the mitre's plane met with that trimline.
    pub end: Point3<T>,
    /// The far band's section by the near band's face of the third
    /// edge: a chamfer's chord, a fillet's circle or ellipse as
    /// `BlendDecision::CapTransverse` picks it for any cut-off.
    pub section: EndSection<T>,
}

impl<T: Real> Overrun<T> {
    /// The near band, as an index into [`Trihedron::edges`]: the one the
    /// mitre is cut across, whose face of the third edge the far band's
    /// cut-off runs on.
    pub fn near(&self) -> usize {
        1 - self.far
    }
}

impl<T: Real> Turn<T> {
    /// The coincidence a mitred turn recorded; an overrun records none.
    pub fn coincidence(&self) -> Option<&topo::Coincidence> {
        match &self.run_out {
            TurnRunOut::Mitre(row) => Some(row),
            TurnRunOut::Overrun(_) => None,
        }
    }

    /// The overrun, where the feet stand apart.
    pub fn overrun(&self) -> Option<&Overrun<T>> {
        match &self.run_out {
            TurnRunOut::Mitre(_) => None,
            TurnRunOut::Overrun(o) => Some(o),
        }
    }

    /// **Where the turn ends a band's trimline on `face`**: the
    /// trimlines' crossing on the shared face, the band's foot
    /// ([`Self::foot_on`]) on either of the third edge's faces. `None`
    /// for a face of neither.
    pub fn trim_end(&self, face: FaceKey) -> Option<Point3<T>> {
        if face == self.meet.trihedron.shared {
            Some(self.meet.crossing)
        } else {
            self.foot_on(face)
        }
    }

    /// The band's foot on `face`, where its trimline there starts: the
    /// turn foot, but on the near band's face at an overrun, the mitre's
    /// end. `None` for a face not in [`Trihedron::others`].
    pub fn foot_on(&self, face: FaceKey) -> Option<Point3<T>> {
        let i = self.meet.trihedron.others.iter().position(|f| *f == face)?;
        Some(match self.overrun() {
            Some(o) if o.near() == i => o.end,
            _ => self.foot,
        })
    }
}

/// **How a band ends**: predicate 6's verdict at each end of an open
/// chain, which the plans read rather than re-deciding it. The pair's
/// chain through a mixed corner is a link, not an end, so that corner
/// rides on the patch its three requested edges close.
pub(super) enum BandEnd<T: Real> {
    /// All three edges of a trivalent vertex requested: the corner
    /// patch, and at a vertex whose edges round both ways the mixed
    /// corner, the odd band cut off in `E` and the pair's link through
    /// it.
    Patch(Option<MixedVertex>),
    /// All three edges of a trivalent vertex requested, a circular rim
    /// among them: the corner patch over a round wall.
    RoundPatch(Box<RoundCorner<T>>),
    /// One edge requested: cut off in the section its end face cuts.
    CutOff(EndSection<T>),
    /// Two edges requested: the turn, mitred or overrun as its
    /// [`Turn::run_out`] says.
    Turn(Box<Turn<T>>),
}

/// **A corner with a round rim predicate 6 admitted with all three edges
/// requested**: two rims of one plane face, at least one circular, and the
/// edge between their walls, square to that face, all rounding one way.
///
/// The ball at rest there touches the face where the two rims' trims
/// cross, so its centre stands one radius below that crossing, and each of
/// the three bands ends on a great circle of it.
#[derive(Clone, Debug)]
pub struct RoundCorner<T: Real> {
    /// The corner's vertex.
    pub vertex: VertexKey,
    /// The plane face the two rims share.
    pub shared: FaceKey,
    /// The ball's foot on that face: the two rims' trims' crossing.
    pub foot: Point3<T>,
    /// The two walls, each with the ball's foot on it.
    pub walls: [(FaceKey, Point3<T>); 2],
    /// The ball's centre at rest.
    pub centre: Point3<T>,
    /// The turn that the two rims make there without the third edge.
    pub turn: Turn<T>,
}

/// **A mixed corner predicate 6 admitted with all three edges
/// requested** (the battery's `mixed_corner_square`): the trihedron of
/// the PAIR, the two edges whose convexity agrees. Its third edge is the
/// odd edge and its shared face is `E`, the face the odd edge does not
/// lie in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct MixedVertex {
    /// The corner's vertex.
    pub(crate) vertex: VertexKey,
    /// The pair's trihedron.
    pub(crate) pair: Trihedron,
}
