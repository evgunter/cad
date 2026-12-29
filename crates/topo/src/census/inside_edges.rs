//! **The touches at a point that no vertex names**: two edges crossing, and
//! an edge touching a face inside both. Which of them the records and the
//! confirmed pairs vouch for, where each is, and which are at one point.

use geom_core::{Band, Margin, Point3, Real};

use super::{
    CensusRead, CensusSubject, CensusUnsupportedCause, Declared, EdgesMeeting, EdgesUnread, Geo,
    Held, Magnitude, MeetingAsked, PairFindings, Ties, TouchSides, TouchSite, TouchUnread,
    TouchVerdict, ValidationError, census_entity_solid, census_fault, curved, edges_meet,
    ee_cross_point, in_one_solid, planar_face, point, self_link_verdict, witness,
};
use crate::body::Body;
use crate::contact::{ContactReach, ContactRefusal};
use crate::entity::{EdgeKey, EntityId, FaceKey};
use crate::live::NAMES_ONLY_LIVE;

/// **One point where a solid touches itself**: every face known to hold it,
/// and how, or why the point is not read.
pub(super) struct SelfTouch<T: Real> {
    solid: crate::SolidKey,
    at: Point3<T>,
    holds: std::collections::BTreeMap<FaceKey, Vec<Held>>,
    unread: Option<TouchUnread>,
}

impl<T: geom_brep::ScalarLanes> SelfTouch<T> {
    pub(super) fn new(
        solid: crate::SolidKey,
        at: Point3<T>,
        holds: Result<std::collections::BTreeMap<FaceKey, Vec<Held>>, TouchUnread>,
    ) -> Self {
        let (holds, unread) = match holds {
            Ok(holds) => (holds, None),
            Err(why) => (std::collections::BTreeMap::new(), Some(why)),
        };
        Self {
            solid,
            at,
            holds,
            unread,
        }
    }

    /// **Takes in `touch` where it is at this point**, so that every sheet
    /// through the point is read together: a sheet left out can turn a rest
    /// into a crossing and a crossing into a rest ([`super::rest::one_material`]).
    /// Whether it did. Two whose distance does not decide leave this point
    /// unread, and `touch` out of it.
    pub(super) fn absorb(&mut self, touch: &Self, band: Band) -> bool {
        if self.solid != touch.solid {
            return false;
        }
        match self.at_one_point(touch, band) {
            Ok(false) => return false,
            Ok(true) => {}
            Err(why) => {
                self.keep(why);
                return false;
            }
        }
        if let Some(why) = touch.unread {
            self.keep(why);
        }
        for (&f, how) in &touch.holds {
            let all = self.holds.entry(f).or_default();
            for &h in how {
                if !all.contains(&h) {
                    all.push(h);
                }
            }
        }
        true
    }

    /// Whether `touch` is at this point.
    fn at_one_point(&self, touch: &Self, band: Band) -> Result<bool, TouchUnread> {
        let apart = Margin::norm3(self.at - touch.at);
        let read = CensusRead::TouchesTogether;
        let (apart, _) = geom_core::k_stats::decide_magnitude_reported(read, apart, band)
            .map_err(|_| TouchUnread::InBand)?;
        Ok(apart == Magnitude::Zero)
    }

    /// Leaves the point unread for `why`. Of several causes the first is
    /// kept, but one that refuses goes over a curved one, which the census
    /// holds on the touch's record ([`TouchUnread::curved_unread`]): so the
    /// order the touches come in decides no more than which cause is named.
    fn keep(&mut self, why: TouchUnread) {
        if self
            .unread
            .is_none_or(|kept| kept.curved_unread() && !why.curved_unread())
        {
            self.unread = Some(why);
        }
    }

    /// What the solid's link at the point refuses with: `None` for a rest.
    pub(super) fn finding(
        &self,
        body: &Body<T>,
        geo: &Geo<T>,
        band: Band,
    ) -> Option<ValidationError> {
        let verdict = match self.unread {
            Some(why) => why.into(),
            None => self_link_verdict(body, geo, &self.holds, self.at, band),
        };
        let (solid, witness) = (self.solid, witness(self.at));
        match verdict {
            TouchVerdict::Rest(_) => None,
            TouchVerdict::Crossing => {
                Some(ValidationError::BoundaryCrossesItself { solid, witness })
            }
            TouchVerdict::Unread(why) => Some(ValidationError::BoundaryCrossesItselfUndecided {
                solid,
                witness,
                why,
            }),
        }
    }
}

/// **The points where one solid touches itself inside an edge**: two of its
/// edges crossing ([`TouchSite::EdgeCross`]), and an edge touching a face
/// ([`TouchSite::EdgeAtFace`]), of the touches `declared` vouches for. One
/// for each touch, holding the faces that touch names: two at one point are
/// the reader's to join ([`SelfTouch::absorb`]). A touch whose point the
/// reading does not place again is unread.
pub(super) fn touches_inside_edges<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    geo: &Geo<T>,
    declared: &Declared,
    band: Band,
) -> Vec<SelfTouch<T>> {
    let mut out = Vec::new();
    for &site in declared.vouched.borrow().iter() {
        let (x, y) = site.entities();
        let Some(solid) =
            census_entity_solid(body, x).filter(|&s| census_entity_solid(body, y) == Some(s))
        else {
            continue;
        };
        let mut holds: std::collections::BTreeMap<FaceKey, Vec<Held>> =
            std::collections::BTreeMap::new();
        let mut along = |e: EdgeKey| {
            let sides = crate::readback::edge_sides(body, e).unwrap_or_else(|_| {
                census_fault(format_args!("edge {e:?} does not resolve"), NAMES_ONLY_LIVE)
            });
            let (f, g) = sides.faces();
            for f in [f, g] {
                let all = holds.entry(f).or_default();
                if !all.contains(&Held::Edge(e)) {
                    all.push(Held::Edge(e));
                }
            }
        };
        let (edge, points) = match site {
            TouchSite::EdgeCross(a, b) => {
                along(a);
                along(b);
                (a, crossing_points(body, geo, (a, b), band))
            }
            TouchSite::EdgeAtFace(e, f) => {
                along(e);
                holds.entry(f).or_default().push(Held::Inside);
                let at = point::edge_touch(
                    body,
                    e,
                    f,
                    band,
                    &mut PairFindings::of(EntityId::Edge(e), EntityId::Face(f)),
                );
                (e, at.into_iter().collect())
            }
            TouchSite::VertexVertex(..)
            | TouchSite::VertexOnEdge(..)
            | TouchSite::VertexOnFace(..)
            | TouchSite::EdgeEdge(..)
            | TouchSite::EdgeInFace(..) => continue,
        };
        if points.is_empty() {
            let end = crate::query::edge_ends(body, edge).0;
            let at = geo.vmap.get(&end).copied().unwrap_or_else(|| {
                census_fault(format_args!("vertex {end:?} has no point"), NAMES_ONLY_LIVE)
            });
            out.push(SelfTouch::new(solid, at, Err(TouchUnread::InBand)));
            continue;
        }
        out.extend(
            points
                .into_iter()
                .map(|at| SelfTouch::new(solid, at, Ok(holds.clone()))),
        );
    }
    out
}

/// **The sides of two solids where an edge of one touches a face of the
/// other inside both** ([`TouchSite::EdgeAtFace`]), at each such touch that
/// `declared` vouches for: the reading the census takes of the site, taken
/// at the gate, where no sweep reaches it.
///
/// A crossing is the two solids' interference. A side that a reading ran on
/// and did not decide refuses, as it does at every other record whose sides
/// the gate reads; one that no reading reaches holds the record on its
/// citation, as a pair of kinds with no lane does.
pub(super) fn read_edge_face_sides<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    geo: &Geo<T>,
    declared: &Declared,
    band: Band,
    errors: &mut Vec<ValidationError>,
) {
    let ties = Ties::of(declared, &[]);
    for &site in declared.vouched.borrow().iter() {
        let TouchSite::EdgeAtFace(edge, face) = site else {
            continue;
        };
        if in_one_solid(body, edge, face) {
            continue;
        }
        let (sides, at) = site.verdict_at(body, geo, &ties, band);
        let witness = || at.map_or_else(|| "no point read".to_owned(), witness);
        errors.push(match sides {
            TouchSides::Rest(_) => continue,
            TouchSides::Crossing => ValidationError::TouchInterference {
                a: crate::Cell::Edge(edge),
                b: crate::Cell::Face(face),
                witness: witness(),
            },
            TouchSides::Unread(why) if why.curved_unread() => ValidationError::CensusUnsupported {
                subject: CensusSubject::CellOfPair {
                    cell: EntityId::Edge(edge),
                    a: EntityId::Edge(edge),
                    b: EntityId::Face(face),
                },
                cause: CensusUnsupportedCause::ContactLane(ContactRefusal::NotCertifiable {
                    what: "the sides of an edge and a face that touch at a point, where a \
                           face there has no normal that is read",
                    reach: ContactReach::NoLane,
                }),
            },
            TouchSides::Unread(why) => ValidationError::FaceThroughEdgeWedgeUndecided {
                edge,
                face,
                witness: witness(),
                why,
            },
        });
    }
}

/// Leaves to the touch analysis each point where a record's edge touches its
/// face inside both ([`Declared::vouch`]). No sweep reads such a pair: a
/// line edge and a plane meet at no such point, and arm 1 refuses a curved
/// pair it cannot part.
pub(super) fn vouch_edge_face_points<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    geo: &Geo<T>,
    declared: &Declared,
    band: Band,
) {
    for &(e, f) in &declared.ef {
        if geo.line_edge(e).is_some() && planar_face(geo, f).is_some()
            || body.get_edge(e).is_none()
            || body.get_face(f).is_none()
        {
            continue;
        }
        if point::edge_touch(
            body,
            e,
            f,
            band,
            &mut PairFindings::of(EntityId::Edge(e), EntityId::Face(f)),
        )
        .is_ok()
        {
            declared.vouch(TouchSite::EdgeAtFace(e, f), (&[], &[]));
        }
    }
}

/// Leaves to the touch analysis each recorded pair of edges that meets at a
/// point ([`Declared::vouch`]), for the gate, whose confirmation runs no
/// pass 5 to vouch for them ([`super::ee_crossing_lane`]).
pub(super) fn vouch_recorded_crossings<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    geo: &Geo<T>,
    declared: &Declared,
    band: Band,
) {
    for &(a, b) in declared.ee.iter().filter(|(a, b)| a < b) {
        let at_a_point = match edges_meet(body, geo, (a, b), MeetingAsked::Whether, band) {
            Ok(read) => matches!(read.meeting, EdgesMeeting::Point(_)),
            Err(EdgesUnread::NotOne) => true,
            Err(EdgesUnread::Finding(_)) => false,
        };
        if at_a_point {
            declared.vouch(TouchSite::EdgeCross(a, b), (&[], &[]));
        }
    }
}

/// The points two edges' interiors cross or touch at, of two that a reading
/// found to meet at points: two lines' one, and every one that the curved
/// lane places of a curved pair. *Not yet*: a meeting that it leaves in band
/// beside one that it placed is read by nobody
/// (`work/censusread/the-census-reads-only-the-first-of-two-meetings-inside-two-curved-edges.md`).
fn crossing_points<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    geo: &Geo<T>,
    (a, b): (EdgeKey, EdgeKey),
    band: Band,
) -> Vec<Point3<T>> {
    if let (Some(ea), Some(eb)) = (geo.line_edge(a), geo.line_edge(b)) {
        return vec![ee_cross_point(ea, eb)];
    }
    curved::interior_meetings(
        body,
        (a, b),
        MeetingAsked::Whole,
        band,
        &mut PairFindings::of(EntityId::Edge(a), EntityId::Edge(b)),
    )
    .map_or_else(Vec::new, |(all, _)| {
        all.into_iter()
            .filter(|m| !m.overlap)
            .map(|m| m.point)
            .collect()
    })
}

/// **Of the touches at one point, one whose cause refuses is the one the
/// point keeps**, whichever comes first: a curved cause is held on its
/// record, and would hold the other with it.
#[cfg(test)]
#[test]
#[allow(clippy::expect_used)]
fn a_point_keeps_the_cause_that_refuses() {
    use crate::CurvedUnread::Unreadable;
    let band = Band::linear(geom_core::Tol::witness()).expect("the witness tolerance is a band");
    let touch = |why| {
        SelfTouch::<f64>::new(
            crate::SolidKey::default(),
            Point3::new(0.0, 0.0, 0.0),
            Err(why),
        )
    };
    let (curved, refuses) = (TouchUnread::Curved(Unreadable), TouchUnread::InBand);
    for (first, then) in [(curved, refuses), (refuses, curved)] {
        let mut point = touch(first);
        assert!(point.absorb(&touch(then), band), "one point");
        assert_eq!(point.unread, Some(refuses), "{first:?}, then {then:?}");
    }
    // A touch a few bands off: in band of this point, so not taken in.
    let mut point = touch(curved);
    let mut off = touch(curved);
    off.at.x = 3.0 * band.zero();
    assert!(!point.absorb(&off, band), "not one point");
    assert_eq!(point.unread, Some(refuses), "a distance in band");
}
