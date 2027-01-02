//! **Which nappe a cone face lies on — decided once for the offset
//! lane, and for tier 3′ at a cone's apex.**
//!
//! A cone is a double cone, and `geom_brep::offset_surface` moves it by
//! sliding the apex along the axis: the pushforward along the
//! continuous extension of the OPENING nappe's normal field
//! (`geom_brep::ConeOffset`'s ratified contract). `n₊` does not flip
//! across the apex, so a mirror-nappe face's material moves `−d` along
//! its OWN chart normal — and a distance stated the way every offset
//! door states it, along the FACE's outward direction, has to be turned
//! before it reaches that action.
//!
//! Which nappe a FACE is on is a fact only the face has, so the turn is
//! the consumer's. This module is the one place the OFFSET LANE reads
//! it: [`face_nappe`] decides it from the face's own corner stations,
//! [`group_nappe`] agrees it across a chart's faces, and the axial
//! door, the general door, that door's apex-window gate and
//! `geom_brep::ConeOffset::displacement` all turn by the single answer
//! those two return. A second reading of the same fact — per point, per
//! window, per door — is a sign that can disagree with itself, which is
//! the whole hazard.
//!
//! The census asks it too, of a face with a corner at its apex
//! (`census::tangent_sectors`), since the way an edge leaves the apex may
//! point at the other nappe. The boolean's, the splitter's and the star
//! walk's readers of such a corner do take it from that, *not yet* from
//! here
//! (`work/embedgate/the-booleans-readers-of-a-cones-apex-take-its-half-from-an-edges-slope.md`).
//!
//! **The tree at large reads the nappe in four more places**, none of
//! them this lane's and none of them this module's to unify:
//! `geom-brep/src/pcurve_cache.rs` (`geom_brep::ChartClass::ConeNappe`, per
//! point), `geom-brep/src/props/curved.rs` (`geom_brep::ConeFaceRead::Nappe`, over a
//! window) and `topo/src/solid_contain.rs` (three predicates
//! over a slant window). That class is filed as
//! `work/honeone/cone-nappe-is-decided-in-five-places.md`.
//!
//! # The premise, ENFORCED
//!
//! The predicate is `OffsetNappeRead::Nappe`, over the face's extreme corner
//! stations `(p − apex)·axis`. Both extremes are decided, not their
//! sum: a sum is a lever, and it answers `Opening` for a face with
//! corners on both nappes as readily as for one with none there. The
//! extremes bound every other corner, so deciding the two decides the
//! set.
//!
//! A corner whose station decides Zero is taken for the apex, the one
//! point of a cone at its apex station, and it is on both nappes, so it
//! decides neither. The station is a height: a corner of the cone within ε
//! of the apex's stands up to `ε/cos α` from the apex, 560 ε at a
//! half-angle of 1.569. It decides neither nappe there either, and the
//! face's other corners do. A face that REACHES its apex lies on the nappe its
//! other corners stand on, and its apex corner moves with the apex: the
//! offset slides the apex along the axis, so the moved apex is where
//! that corner lands, whichever nappe the face is on. A face with
//! corners strictly on both sides of its apex, or with every corner at
//! it, has no nappe and is refused
//! ([`ReplaceFaceError::NappeStraddles`]), never guessed.

use geom::Surface;
use geom_core::ladder::{Answering, Climb, Differing, Disagree, Rung, climb, climb_differing};
use geom_core::{Band, Decide, Margin, Point3, Real, Sign};

use crate::body::Body;
use crate::entity::{EntityId, FaceKey};
use crate::live::{BoundaryMember, FaceView};
use crate::replace_face::ReplaceFaceError;

pub use geom_brep::Nappe;

geom_core::decisions! {
    /// Which nappe of its cone a face is on.
    pub enum OffsetNappeRead {
        /// A face's vertex is on one side of the apex.
        Nappe,
        /// The one side of the apex a chart group's faces lie on, asked
        /// of all of them together.
        GroupNappe,
    }
}

/// Which nappe `face` lies on, from the face's own corner stations.
///
/// A face carrying any other surface has one sheet, on which the mint's
/// convention and the face-outward one already agree, and answers
/// [`Nappe::Opening`] — whose turn is the identity. The answer is TOTAL
/// deliberately: a caller holding a face of unknown kind gets a turn it
/// can apply, rather than an `Option` every call site would unwrap the
/// same way. A door that already knows it holds a cone is free to ask
/// only there, and both of them do.
///
/// # Errors
///
/// [`ReplaceFaceError::NappeStraddles`] when the face has corners
/// strictly on both sides of its apex, or none off it (module docs).
/// [`ReplaceFaceError::Escalated`] when either extreme lands in the
/// ambiguity band, [`ReplaceFaceError::StaleFace`] when `face` does not
/// resolve.
///
/// # Panics
///
/// On a torn body — the face's surface, a loop, a walk or a corner's
/// point that does not resolve — naming the record (D2 row 4).
pub fn face_nappe<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    band: Band,
) -> Result<Nappe, ReplaceFaceError<T>> {
    face_nappe_reading(body, face, band).map_err(|refusal| match refusal {
        NappeRefusal::Stale => ReplaceFaceError::StaleFace { face },
        NappeRefusal::Escalated(source) => ReplaceFaceError::Escalated { source },
        NappeRefusal::Straddles {
            station_min,
            station_max,
        } => ReplaceFaceError::NappeStraddles {
            face,
            station_min,
            station_max,
            what: "a cone face whose corners stand on both sides of its apex, or all at it, so \
                   it lies on neither side of the apex alone",
        },
    })
}

/// Why [`face_nappe_reading`] names no nappe: the three refusals
/// [`face_nappe`] gives, as their own type, so a reader that is not the
/// replace-face door matches them exhaustively.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum NappeRefusal<T: Real> {
    /// `face` does not resolve.
    Stale,
    /// An extreme corner station lands in the ambiguity band.
    Escalated(geom_core::Indeterminate),
    /// The corners stand on both sides of the apex, or all at it.
    Straddles {
        /// The lowest corner station.
        station_min: T,
        /// The highest corner station.
        station_max: T,
    },
}

/// [`face_nappe`], read as its own type ([`NappeRefusal`]).
///
/// # Errors
///
/// [`NappeRefusal`].
///
/// # Panics
///
/// [`face_nappe`]'s.
pub(crate) fn face_nappe_reading<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    band: Band,
) -> Result<Nappe, NappeRefusal<T>> {
    let view = body.face(face).ok_or(NappeRefusal::Stale)?;
    let Ok(Surface::Cone(cone)) = view.surface() else {
        return Ok(Nappe::Opening);
    };
    let axis = cone.apex_frame().axis_line();
    let (station_min, station_max) = corner_stations(body, view, axis);
    // `station_min ≤ station_max` by construction: `corner_stations` folds
    // one set of corners into its `min` and its `max`. No assertion reads
    // it, since `T` has no order of its own (an interval brackets).
    // The lowest station decided above the apex puts every corner above
    // it, and the highest decided below puts every corner below: either
    // answers alone, whatever the other read (`station_min ≤
    // station_max`; [`climb`], [`Answering::Any`]). Only where neither
    // does are both read together.
    //
    // The proof `min-le-max`: no reading answers past a kept
    // rung here. The min is read first: it answers only decided above,
    // and it is kept only in band. The max answers only decided below
    // (`max < −escalate`), and then `min ≤ max` decides the min below
    // too, so the min passed. A kept min is never followed by an answer.
    let mut signs = [Sign::Zero; 2];
    let extremes = [
        (station_min, Sign::Positive, Nappe::Opening),
        (station_max, Sign::Negative, Nappe::Mirror),
    ];
    // any-climb: proof — min-le-max: the proof stated above `signs` (a kept min is never followed
    // by an answer).
    let alone = climb(
        Answering::Any,
        extremes.into_iter().enumerate(),
        |(at, (station, alone, nappe))| {
            Rung::decide(OffsetNappeRead::Nappe, Margin::of(station), band, |d| {
                signs[at] = d.sign;
                (d.sign == alone).then_some(nappe)
            })
        },
    );
    match alone {
        Climb::Answered { answer, .. } => return Ok(answer),
        Climb::Undecided(cause) => return Err(NappeRefusal::Escalated(cause)),
        Climb::Passed => {}
    }
    match (signs[0], signs[1]) {
        (Sign::Zero | Sign::Positive, Sign::Positive) => Ok(Nappe::Opening),
        (Sign::Negative, Sign::Negative | Sign::Zero) => Ok(Nappe::Mirror),
        _ => Err(NappeRefusal::Straddles {
            station_min,
            station_max,
        }),
    }
}

/// The one nappe a chart GROUP lies on: every face decided, and the
/// agreement enforced.
///
/// A surface can be worn by more than one face, and nothing about
/// sharing a cone makes two faces share a nappe — a chart with a band
/// above the apex and a band below it wears one surface and has two
/// answers. The offset doors move a chart, not a face, so the number
/// they turn is the group's; deciding one member and minting for all of
/// them is how a face's sign comes to stand for its neighbour's.
///
/// # Errors
///
/// [`face_nappe`]'s, plus [`ReplaceFaceError::NappeStraddles`] naming
/// the first member that disagrees with the group's answer.
/// [`ReplaceFaceError::EmptyGroup`] for an empty group.
///
/// # Panics
///
/// [`face_nappe`]'s.
pub fn group_nappe<T: Decide>(
    body: &Body<T>,
    faces: &[FaceKey],
    band: Band,
) -> Result<Nappe, ReplaceFaceError<T>> {
    geom_core::k_stats::asked_bare(OffsetNappeRead::GroupNappe, || {
        read_group_nappe(body, faces, band)
    })
}

/// **The distance `d` that a move of the chart of `faces` names, as the mint
/// takes it**, and the nappe that a cone's faces are on, `None` for any other
/// chart.
///
/// A move states its distance along its chart's own normal.
/// `geom_brep::ConeOffset`'s action runs along the OPENING nappe's normal
/// field, which does not flip across the apex, so on the mirror nappe the two
/// are opposite and the distance is turned over. Unturned, a cone frustum's
/// cavity is larger than its operand. A move names a chart, so every face of
/// it is decided and their answers agreed ([`group_nappe`]) before the one
/// distance is turned for all of them. Only a cone is asked: every other chart
/// has one sheet, whose own normal is the mint's field.
///
/// # Errors
///
/// [`group_nappe`]'s.
pub(crate) fn as_minted<T: Decide>(
    body: &Body<T>,
    faces: &[FaceKey],
    d: T,
    band: Band,
) -> Result<(Option<Nappe>, T), ReplaceFaceError<T>> {
    let first = *faces.first().ok_or(ReplaceFaceError::EmptyGroup)?;
    let nappe = match body.proven_face(first).surface() {
        Ok(Surface::Cone(_)) => Some(group_nappe(body, faces, band)?),
        _ => None,
    };
    Ok((nappe, nappe.map_or(d, |nappe| nappe.turn(d))))
}

/// [`group_nappe`]'s reading.
fn read_group_nappe<T: Decide>(
    body: &Body<T>,
    faces: &[FaceKey],
    band: Band,
) -> Result<Nappe, ReplaceFaceError<T>> {
    // Every face's nappe, and the group's only where every one is decided
    // ([`climb_differing`]). That the faces agree is what is asked, so a
    // face left undecided answers nothing for the others: its nearest corner
    // may be in the band of the apex and the rest of it on the other side.
    // One that does not resolve or straddles the apex stops the read, and
    // two decided apart answer whatever another read.
    // any-climb: row — t4-ports-unpinned-for-a-kept-reading-ahead-of-an-answer
    let climbed = climb_differing(
        faces,
        |&face| match face_nappe(body, face, band) {
            Ok(here) => Rung::Answers(Ok((face, here))),
            Err(e) => Rung::refused(e, ReplaceFaceError::refusal, Err),
        },
        |a, b| matches!((a, b), (Ok((_, x)), Ok((_, y))) if x != y),
    );
    match climbed {
        Differing::Agreed(all) => match all.into_iter().next() {
            Some(first) => first.map(|(_, nappe)| nappe),
            None => Err(ReplaceFaceError::EmptyGroup),
        },
        Differing::Aborted(answer) => answer.map(|(_, nappe)| nappe),
        Differing::Undecided(e) => Err(e),
        // `face_nappe` resolved this face and answered `Mirror` or
        // `Opening` against another member's other answer, and only a
        // cone has two.
        Differing::Differ(Disagree { other, .. }) => {
            let face = match other {
                Ok((face, _)) => face,
                Err(e) => return Err(e),
            };
            let view = body.proven_face(face);
            let Some(cone) = view.expect_described().cone() else {
                unreachable!("{face:?} disagreed on a nappe, which only a cone face has")
            };
            let axis = cone.apex_frame().axis_line();
            let (station_min, station_max) = corner_stations(body, view, axis);
            Err(ReplaceFaceError::NappeStraddles {
                face,
                station_min,
                station_max,
                what: "faces of one cone that do not all lie on the same side of its apex, \
                       so one offset cannot move them all the same way",
            })
        }
    }
}

/// `face`'s extreme corner stations `(min, max)` on the cone
/// `(apex, axis)`: every half-edge's start, and an empty loop's lone
/// vertex, so a face (whose outer loop is a cycle or holds a vertex)
/// always has one.
///
/// The comparison picks WHICH station is metered and decides nothing:
/// the extremes bound every corner, so their two verdicts carry the
/// whole set's.
///
/// # Panics
///
/// Where a boundary hop past `face` (a loop, a member's edge, a lone vertex's
/// point) does not resolve, or a loop walk does not close
/// ([`crate::live::NAMES_ONLY_LIVE`] / [`crate::body::WALKS_CLOSE`];
/// [`crate::live::OPERATORS_KEEP_LINKS`]).
#[track_caller]
fn corner_stations<T: Decide>(
    body: &Body<T>,
    data: FaceView<'_, T>,
    axis: geom::Line<T>,
) -> (T, T) {
    let geom::Line {
        origin: apex,
        dir: axis,
    } = axis;
    let station = |p: Point3<T>| (p - apex).dot(axis.get());
    let stations: Vec<T> = data
        .boundary()
        .map(|member| {
            station(match member {
                BoundaryMember::Isolated { point, .. } => point,
                BoundaryMember::Edge { he, half, .. } => {
                    body.linked_vertex_point(half.start, EntityId::HalfEdge(he), "start")
                }
            })
        })
        .collect();
    let Some(&first) = stations.first() else {
        unreachable!(
            "{:?}'s outer loop holds a vertex or a cycle, so it has a corner",
            data.key()
        )
    };
    stations
        .iter()
        .fold((first, first), |(a, b), &h| (a.min(h), b.max(h)))
}

/// **`corner_stations` panics on a ring link that does not resolve**,
/// where it stepped over it.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod torn_hop_rows {
    use super::*;
    use crate::live::OPERATORS_KEEP_LINKS;
    use crate::review_d18::{ROW_FOUR, assert_torn_op_panics};
    use geom_core::Tol;

    #[test]
    fn the_corner_stations_panic_on_a_torn_ring_link() {
        let mut body = crate::test_support_fixtures::geometric_cube::<f64>(Tol::witness()).body;
        let face = body.faces().next().unwrap().0;
        let axis = geom::Line {
            origin: Point3::new(0.0, 0.0, -1.0),
            dir: geom_core::UnitVec3::exact_z(),
        };
        let (lo, hi) = corner_stations(&body, body.proven_face(face), axis);
        assert!(lo <= hi, "ordered stations");
        let named = crate::review_d18::tear_ring(&mut body, face);
        assert_torn_op_panics(
            "corner_stations",
            &mut body,
            &[&named, ROW_FOUR, OPERATORS_KEEP_LINKS],
            |b| corner_stations(b, b.proven_face(face), axis),
        );
    }
}

#[cfg(test)]
#[path = "group_nappe_rows.rs"]
mod group_nappe_rows;
