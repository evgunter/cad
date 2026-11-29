//! **The band-end model**: what predicate 6 decided at an open chain's
//! end, as the plans read it — the section a plane end face cuts from a
//! band ([`EndSection`]), and a turn ([`Turn`]) with how its mitre meets
//! the third edge ([`TurnRunOut`], [`Overrun`]). Data only: the
//! decisions that mint these are [`super::battery`]'s.

use geom::Curve3;
use geom_core::{Point3, Real, Vec3};
use topo::{EdgeKey, FaceKey, VertexKey};

/// **What a band's plane end face cuts from it**: a chord from a plane
/// band, and from a cylinder band the kind [`cap_transverse`] picked —
/// one kind per configuration (D3).
///
/// [`cap_transverse`]: super::battery::cap_transverse
#[derive(Clone, Debug)]
pub enum EndSection<T: Real> {
    /// A plane band's (the chamfer's) section, at any angle: the
    /// straight chord between the feet.
    Chord,
    /// The end face is perpendicular to the spine: the section is the
    /// circle of the band's radius about the spine's crossing.
    Circle,
    /// The end face is oblique: the section is this ellipse, as
    /// [`geom::Curve3::ellipse`] admitted it — about the origin, its
    /// axis the end face's unit normal, its minor semi-axis the band's
    /// radius across the tilt and its major the radius over the
    /// cosine of the tilt, along the tilt's trace. The plan carries it
    /// to the spine's crossing.
    Ellipse(Curve3<T>),
}

/// **A turn predicate 6 admitted**: two of a trivalent vertex's three
/// edges requested, the third, `edge`, not, and the two bands' feet on
/// it decided one point or definitely apart (`battery::turn_at`). The two
/// bands meet along their intersection, from `crossing` on the face
/// they share down to `edge`'s face that the nearer foot lies on; where
/// the feet stand apart, the band reaching further is cut off past the
/// mitre by that face ([`Overrun`]). `edge` ends at `foot`. The
/// battery's reading of the turn is the only one: the planar band's
/// plan carves from these fields.
#[derive(Clone, Debug)]
pub struct Turn<T: Real> {
    /// The vertex the two bands end at.
    pub vertex: VertexKey,
    /// The two requested edges, in key order; `others` and `out` are
    /// in the same order.
    pub requested: [EdgeKey; 2],
    /// The unrequested edge.
    pub edge: EdgeKey,
    /// The face both requested edges bound.
    pub shared: FaceKey,
    /// Each requested edge's other support: a face of `edge`.
    pub others: [FaceKey; 2],
    /// Each requested edge's unit direction out of `vertex`.
    pub out: [Vec3<T>; 2],
    /// Where the two bands' trimlines on `shared` cross.
    pub crossing: Point3<T>,
    /// Where `edge` ends: at a mitre the midpoint of the two bands'
    /// feet on it, which the verdict put within its zero band of each
    /// other; at an overrun the far band's foot.
    pub foot: Point3<T>,
    /// What the verdict decided of the feet.
    pub run_out: TurnRunOut<T>,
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
    /// The far band, as an index into [`Turn::requested`].
    pub far: usize,
    /// The mitre's end `q`, on the near band's trimline on its face of
    /// the third edge: the mitre's plane met with that trimline.
    pub end: Point3<T>,
    /// The far band's section by the near band's face of the third
    /// edge: a chamfer's chord, a fillet's circle or ellipse as
    /// `fillet3_cap_transverse` picks it for any cut-off.
    pub section: EndSection<T>,
}

impl<T: Real> Overrun<T> {
    /// The near band, as an index into [`Turn::requested`]: the one the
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

    /// The band's foot on `face`, where its trimline there starts: the
    /// turn foot, but on the near band's face at an overrun, the mitre's
    /// end. `None` for a face not in [`Turn::others`].
    pub fn foot_on(&self, face: FaceKey) -> Option<Point3<T>> {
        let i = self.others.iter().position(|f| *f == face)?;
        Some(match self.overrun() {
            Some(o) if o.near() == i => o.end,
            _ => self.foot,
        })
    }
}
