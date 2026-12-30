//! **Where two edges cut by one pair of surfaces stand on its section.**
//!
//! Two operations that cut one pair of surfaces fit its section twice, so
//! one curve reaches a third operation as two edges, a few times the fit's
//! error apart. How near the two fits run says nothing: that error can be
//! wider than the band. What says that they are one curve is what made them.
//! Each edge lies on both surfaces of its own two faces. Where the glue
//! decided those surfaces one with the other edge's two, crosswise
//! ([`Crosswise`]), the two edges lie on one section, and where each stands on
//! it is read from the section alone ([`Crosswise::arcs`]).

use geom_brep::curve_pair::SpanEnd;
use geom_brep::{SiteFoot, SiteReading, SiteRefusal};
use geom_core::{Band, Point3, Real, Sign};

use super::join::{GermJoinRead, reaches, site_refusal};
use super::sectors::ends_apart;
use super::{BooleanError, Operand};
use crate::body::Body;
use crate::entity::{EdgeKey, FaceKey};

geom_core::decisions! {
    /// Whether an edge on a face's carrier is one of the face's own boundary
    /// edges, the one question that [`own_or_beside`] asks. No map to a
    /// question: where no edge answers, the refusal kept is raised.
    pub enum OwnBoundaryRead {
        /// Some boundary edge is one arc of a section with it.
        Same,
    }
}

/// An edge of one operand.
#[derive(Clone, Copy)]
pub(super) struct Cut<'a, T: Real> {
    pub(super) body: &'a Body<T>,
    pub(super) operand: Operand,
    pub(super) edge: EdgeKey,
}

impl<'a, T: crate::props::AtRestPolicy> Cut<'a, T> {
    /// The edge's own curve.
    fn curve(&self) -> Result<&'a geom_brep::EdgeCurve<T>, BooleanError> {
        let edge = self.body.proven_edge(self.edge);
        edge.certified()
            .ok_or(BooleanError::ClassificationInvariant {
                what: "a section edge is null scaffolding",
            })
    }

    /// The faces either side of the edge.
    fn faces(&self) -> Result<[FaceKey; 2], BooleanError> {
        let lost = |what| BooleanError::ClassificationInvariant { what };
        let plus = self.body.proven_edge(self.edge).record().he_plus;
        let minus = self
            .body
            .mate(plus)
            .ok_or(lost("a section edge's half has no mate"))?;
        let face = |h| {
            self.body
                .face_of_half_edge(h)
                .ok_or(lost("a section edge's half bounds no face"))
        };
        Ok([face(plus)?, face(minus)?])
    }
}

/// **The glue's record that two edges are cut by one pair of surfaces**: the
/// two faces beside the one are each decided one carrier with one of the two
/// beside the other ([`super::GluedPairs::verified_one_carrier`]).
pub(super) struct Crosswise<'a, T: crate::props::AtRestPolicy> {
    cuts: [Cut<'a, T>; 2],
    /// One face of each edge, on the two surfaces: the first edge's on the
    /// one and the second's on the other, both ways round.
    across: [[FaceKey; 2]; 2],
    declared: &'a super::GluedPairs<T>,
}

/// How two edges on one section stand to each other ([`Crosswise::arcs`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Arcs {
    /// They are one arc of it.
    Same,
    /// They meet at their ends at most: they are on two of its components,
    /// or are the two arcs of a closed one between one pair of ends.
    Beside,
}

/// An edge's arc of a section.
struct Arc<T: Real> {
    component: usize,
    /// Its ends, in the order that the component runs through them.
    ends: [Point3<T>; 2],
}

impl<'a, T: crate::props::AtRestPolicy> Crosswise<'a, T> {
    /// The record of `a` and `b`, edges of the two operands. `None` where the
    /// glue holds none, and for an edge with one face on both sides, which is
    /// no section of two.
    ///
    /// # Errors
    ///
    /// [`BooleanError::ClassificationInvariant`] where an edge's half has no
    /// mate or no face.
    pub(super) fn of(
        a: Cut<'a, T>,
        b: Cut<'a, T>,
        declared: &'a super::GluedPairs<T>,
    ) -> Result<Option<Self>, BooleanError> {
        let ([a0, a1], [b0, b1]) = (a.faces()?, b.faces()?);
        if a0 == a1 || b0 == b1 {
            return Ok(None);
        }
        let one = |fa, fb| declared.verified_one_carrier(a.operand, fa, b.operand, fb);
        let across = if one(a0, b0) && one(a1, b1) {
            [[a0, b1], [a1, b0]]
        } else if one(a0, b1) && one(a1, b0) {
            [[a0, b0], [a1, b1]]
        } else {
            return Ok(None);
        };
        Ok(Some(Self {
            cuts: [a, b],
            across,
            declared,
        }))
    }

    /// Whether the two surfaces are a plane and a cylinder or cone.
    ///
    /// # Errors
    ///
    /// [`BooleanError::ClassificationInvariant`] where a face's carrier does
    /// not read.
    pub(super) fn plane_and_quadric(&self) -> Result<bool, BooleanError> {
        use geom::SurfaceKind::{Cone, Cylinder, Plane};
        let kind = |f| {
            crate::readback::face_carrier_kind(self.cuts[0].body, f).map_err(|_| {
                BooleanError::ClassificationInvariant {
                    what: "a section edge's face carrier does not read",
                }
            })
        };
        let [[f, _], [g, _]] = self.across;
        Ok(matches!(
            (kind(f)?, kind(g)?),
            (Plane, Cylinder | Cone) | (Cylinder | Cone, Plane)
        ))
    }

    /// **How the two edges stand on their section**, by the section that the
    /// operation holds for the pair ([`super::section_table`]). Each edge's
    /// arc is the component that its ends have their feet on, and the way that
    /// the edge leaves the first along the component's own tangent. No curve is
    /// read against the other, and no point of either but its ends.
    ///
    /// No component runs through a node or a joint, so an arc between two feet
    /// on one passes none, and two arcs on two components do not meet.
    ///
    /// `None` where the section says nothing of the two, and they are read as
    /// two edges with no record:
    ///
    /// - the operation carries no section for the pair;
    /// - an end stands at a node, where several arcs leave, at a joint, where a
    ///   closed wall's seam parts one loop into components, or on no
    ///   component, since a section is held over the region that both solids
    ///   reach and an edge may end past it;
    /// - an edge does not run between its two feet as one arc;
    /// - the two share a stretch and not both ends.
    ///
    /// # Errors
    ///
    /// Each reading's escalation: an end's place on the section, the way an
    /// edge leaves along it, and whether two ends are apart.
    pub(super) fn arcs(&self, band: Band) -> Result<Option<Arcs>, BooleanError> {
        self.section()
            .map_or(Ok(None), |section| self.arcs_on(section, band))
    }

    /// The section that the operation carries for the two edges' faces, by
    /// whichever two of them it holds one for.
    ///
    /// A section that was refused is no section here, and its refusal is not
    /// raised: the two edges are then read as two with no record, by readings
    /// that take nothing from it.
    fn section(&self) -> Option<&'a geom_brep::CarriedSection<T>> {
        let [a, b] = self.cuts;
        let sections = &self.declared.sections;
        self.across.iter().find_map(|&[fa, fb]| {
            let of = ((a.body, fa), (b.body, fb));
            match a.operand {
                Operand::A => sections.carried(of.0, of.1),
                Operand::B => sections.carried(of.1, of.0),
            }?
            .ok()
        })
    }

    /// [`Self::arcs`] on `section`, the pair's own.
    fn arcs_on(
        &self,
        section: &geom_brep::CarriedSection<T>,
        band: Band,
    ) -> Result<Option<Arcs>, BooleanError> {
        let [a, b] = self.cuts;
        let (Some(a), Some(b)) = (arc(section, a, band)?, arc(section, b, band)?) else {
            return Ok(None);
        };
        if a.component != b.component {
            return Ok(Some(Arcs::Beside));
        }
        let ([a0, a1], [b0, b1]) = (a.ends, b.ends);
        let apart = |ends: [(Point3<T>, Point3<T>); 2]| {
            ends_apart(ends, band).map_err(|undecided| {
                super::refusal_routes::AskedReading::of_one_cuts_end(undecided).raise()
            })
        };
        if !apart([(a0, b0), (a1, b1)])? {
            return Ok(Some(Arcs::Same));
        }
        Ok((!apart([(a0, b1), (a1, b0)])?).then_some(Arcs::Beside))
    }
}

/// **Two bounds of one corner whose edges the glue's record puts on one
/// section**, with the section held.
pub(super) struct BoundsOnOne<'a, T: crate::props::AtRestPolicy> {
    section: &'a geom_brep::CarriedSection<T>,
    /// Each edge, and the end of it that is at the corner.
    bounds: [(Cut<'a, T>, SpanEnd); 2],
}

impl<'a, T: crate::props::AtRestPolicy> BoundsOnOne<'a, T> {
    /// The bounds that leave their corners along `a` and `b`, each from the end
    /// beside it. `None` where the glue holds no record of the two edges, or
    /// the operation carries no section for it.
    ///
    /// # Errors
    ///
    /// [`Crosswise::of`]'s.
    pub(super) fn of(
        (a, from_a): (Cut<'a, T>, SpanEnd),
        (b, from_b): (Cut<'a, T>, SpanEnd),
        declared: &'a super::GluedPairs<T>,
    ) -> Result<Option<Self>, BooleanError> {
        let record = Crosswise::of(a, b, declared)?;
        let section = record.and_then(|record| record.section());
        Ok(section.map(|section| Self {
            section,
            bounds: [(a, from_a), (b, from_b)],
        }))
    }

    /// **Whether the two leave the corner along each other**: both are on one
    /// component there, and head the same way along it. Where they head
    /// opposite ways, one runs on from the other through the corner, and they
    /// share no direction. No tangent is read against the other's, and nothing
    /// is read of where either edge ends.
    ///
    /// `None` where the section does not say: the corner is a node or a
    /// joint of it, or on no component, or the two are on two components.
    ///
    /// # Errors
    ///
    /// The corner's place on the section, and the way that an edge leaves along
    /// it.
    pub(super) fn alike(&self, band: Band) -> Result<Option<bool>, BooleanError> {
        let way = |(cut, from): (Cut<'a, T>, SpanEnd)| -> Result<_, BooleanError> {
            let curve = cut.curve()?;
            let ((t0, t1), (leaves, arrives)) = (curve.params(), curve.walk_tangents(true));
            let (t, away) = match from {
                SpanEnd::Start => (t0, leaves),
                SpanEnd::Stop => (t1, -arrives),
            };
            let Some(foot) = foot(self.section, curve.carrier().eval(t), band)? else {
                return Ok(None);
            };
            Ok(match runs(self.section, &foot, away, band)? {
                Sign::Positive => Some((foot.component, true)),
                Sign::Negative => Some((foot.component, false)),
                Sign::Zero => None,
            })
        };
        let [a, b] = self.bounds;
        Ok(match (way(a)?, way(b)?) {
            (Some((c, up)), Some((d, as_well))) if c == d => Some(up == as_well),
            _ => None,
        })
    }
}

/// **The edges of `face`'s boundary that lie beside `swept` on its section.**
/// `None` where `swept` is one of the boundary's own edges.
///
/// # Errors
///
/// A reading of [`Crosswise::arcs`], where no edge is `swept` itself.
pub(super) fn beside_on_section<T: crate::props::AtRestPolicy>(
    swept: Cut<'_, T>,
    (body, face): (&Body<T>, FaceKey),
    declared: &super::GluedPairs<T>,
    band: Band,
) -> Result<Option<Vec<EdgeKey>>, BooleanError> {
    let boundary = crate::face_boundary::face_boundary(body, face)?;
    // The sections are asked for ahead of the question. A held one is derived
    // again wherever its record is not exact, and a question's readings record
    // otherwise than a reading outside one.
    let mut cuts = Vec::new();
    for edge in boundary.iter().flat_map(|b| &b.edges).map(|e| e.key) {
        let operand = swept.operand.other();
        let of = Cut {
            body,
            operand,
            edge,
        };
        if let Some(record) = Crosswise::of(swept, of, declared)?
            && let Some(section) = record.section()
        {
            cuts.push((edge, record, section));
        }
    }
    let own = own_or_beside(&cuts, |(_, record, section)| record.arcs_on(section, band))?;
    Ok(own.map(|beside| beside.into_iter().map(|(edge, ..)| *edge).collect()))
}

/// [`beside_on_section`] over `edges`, `arcs` reading how each stands to the
/// edge asked about. One that is the same arc decides, past any that is left
/// undecided.
fn own_or_beside<E>(
    edges: &[E],
    arcs: impl Fn(&E) -> Result<Option<Arcs>, BooleanError>,
) -> Result<Option<Vec<&E>>, BooleanError> {
    // any-climb: pin — an_edge_of_the_boundary_is_known_past_an_undecided_one
    let own = geom_core::ladder::climb_any(
        OwnBoundaryRead::Same,
        edges,
        |edge| arcs(edge).map(|read| read == Some(Arcs::Same)),
        BooleanError::refusal,
    )?;
    if own {
        return Ok(None);
    }
    let mut beside = Vec::new();
    for edge in edges {
        if arcs(edge)? == Some(Arcs::Beside) {
            beside.push(edge);
        }
    }
    Ok(Some(beside))
}

/// The foot of `p` on `section`; `None` at a node or a joint of it, and on no
/// component.
fn foot<T: crate::props::AtRestPolicy>(
    section: &geom_brep::CarriedSection<T>,
    p: Point3<T>,
    band: Band,
) -> Result<Option<SiteFoot<T>>, BooleanError> {
    match section.site(p, band) {
        Ok(SiteReading::OnArc(foot)) => Ok(Some(foot)),
        Ok(SiteReading::AtNode(_) | SiteReading::AtJoint(_)) | Err(SiteRefusal::Desync(_)) => {
            Ok(None)
        }
        Err(e) => Err(site_refusal(e)),
    }
}

/// Which way `along` heads along `section`'s own direction at `foot`.
fn runs<T: crate::props::AtRestPolicy>(
    section: &geom_brep::CarriedSection<T>,
    foot: &SiteFoot<T>,
    along: geom_core::Vec3<T>,
    band: Band,
) -> Result<Sign, BooleanError> {
    let along = along.map(Real::without_tangent).normalize();
    Ok(section.heading(GermJoinRead::FootHeading, foot, along, band)?)
}

/// The arc of `section` that `cut` runs along ([`Crosswise::arcs`]).
fn arc<T: crate::props::AtRestPolicy>(
    section: &geom_brep::CarriedSection<T>,
    cut: Cut<'_, T>,
    band: Band,
) -> Result<Option<Arc<T>>, BooleanError> {
    let curve = cut.curve()?;
    let (t0, t1) = curve.params();
    let ends = [t0, t1].map(|t| curve.carrier().eval(t));
    let (Some(f0), Some(f1)) = (foot(section, ends[0], band)?, foot(section, ends[1], band)?)
    else {
        return Ok(None);
    };
    if f0.component != f1.component {
        return Ok(None);
    }
    let (leaves, _) = curve.walk_tangents(true);
    let up = match runs(section, &f0, leaves, band)? {
        Sign::Positive => true,
        Sign::Negative => false,
        Sign::Zero => return Ok(None),
    };
    let component = &section.components()[f0.component];
    let (start, stop) =
        cut.body
            .edge_vertices(cut.edge)
            .ok_or(BooleanError::ClassificationInvariant {
                what: "a section edge has no two ends",
            })?;
    // An edge with one vertex is the whole of a closed component; an open one
    // comes back to no point. Round a closed one every foot is ahead.
    let one_arc = component.closed()
        || (start != stop && reaches(component, (f0.t, up), (f1.t, ends[1]), band)?);
    let [p, q] = ends;
    Ok(one_arc.then_some(Arc {
        component: f0.component,
        ends: if up { [p, q] } else { [q, p] },
    }))
}

#[cfg(test)]
#[path = "one_section_rows.rs"]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod one_section_rows;
