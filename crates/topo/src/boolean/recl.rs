//! Vertex-vertex classification, part 2: reclassification of ON cases.
//!
//! - [`recl_sectors`] — Program 15.10 IN FULL (coplanar sector pairs
//!   read through the glue door's record ([`require_same`]) + Eq. 15.3,
//!   neighbor propagation,
//!   cancellation): a neighbor's shared-bound code is rewritten to the
//!   Eq. 15.3 lump and uniform records cancel.
//! - [`recl_edges`] — the unprinted `srecledges`, designed from TOG
//!   §6.2.2: **edge-sector coincidence** (two flanking test sectors
//!   keyed by their noncoplanar bound vs the reference sector, a
//!   crossing where exactly one lies in the reference's material — TOG's
//!   Tables II and III, see `resolve_edge_sector`) and **edge-edge
//!   coincidence** (the derived
//!   membership rule subsuming the angular sort and the Table I tie
//!   rules — see [`resolve_edge_edge`]). Where one solid holds several
//!   mentions on the ray (a contact line), each solid's material about
//!   the line is wedges ([`Wedge`]): a real edge's between its flanking
//!   faces, and a face's that holds the line, a half-turn, where a
//!   subdivision bisector parts it on the ray or where the solid holds
//!   nothing else there. Each wedge of one solid meets each of the
//!   other's by the edge-edge rule.
//!
//! Germ attribution: a crossing along an on-edge is recorded on the
//! flanking sector the one fold rule
//! ([`super::sectors::fold_on_bound`], placed by
//! [`super::sectors::crossing_flank`]) makes the transition — the
//! on-bound joins the In run, so the germ goes on the flanker whose
//! other bound reads Out — with the On code rewritten to the transition
//! partner of that other bound. At an edge-edge site each solid applies
//! the rule to its OWN flankers' membership keys, apart: the germ's
//! record is the pair of the two solids' transition flankers, minted
//! when `pair_search` met no such pair (two coplanar flankers touching
//! along the edge never make a record of their own). An edge-sector
//! crossing's record is minted the same way where the search did not
//! meet the fold flanker (`resolve_edge_sector`). Two germs leave the
//! fold rule's flanker for the edge's other one, inside the other
//! solid's wedge: an edge two crossing pairs at one vertex both run a
//! germ along, which folds Out in each ([`Reversed`]); and a wedge that
//! crosses both wedges of a slit's line, whose germs then lie apart on
//! their own sides ([`onto_inside`]).
//!
//! Postcondition (checked loudly): no surviving record carries an On
//! code.

use geom_core::{Band, Decide, Sign, Vec3, structure_ascends};

use super::refusal_routes::{AskedReading, Flanks, RAY_COLLINEAR};
use super::sectors::{
    BoolSector, BoundSupport, FaceShape, Flank, PairRecord, Which, crossing_flank, pair_codes,
    parallel_same_as,
};
use super::tables::{eq15_3_lump, surviving_copy};
use super::{BooleanError, BooleanOp, Operand, SideCode, SlitLineGap};
use crate::body::Body;
use crate::entity::EntityId;
use crate::live::{Proven, proven};
use geom_core::scalar_map::MapScalar as _;

geom_core::decisions! {
    /// Which side of the other face a tied corner is on.
    pub enum ReclassifyRead {
        /// Which side the corner's bisector is on.
        BisectorSide,
    }
}

/// **The carrier identity of a sector on another's plane at an edge**,
/// which is the glue door's alone: a pair it glued one carrier reads the
/// door's verdict, used on the two faces
/// ([`super::GluedPairs::glued_use`]), and no ladder measures it again. Any other pair refuses:
///
/// - C8: a CURVED face's unglued on-carrier pair keeps the typed
///   frontier refusal;
/// - two planes, on `on`, the reading that put the first sector on the
///   second's plane ([`super::unglued_corner`]).
#[allow(clippy::too_many_arguments)]
pub(super) fn require_same<T: crate::props::AtRestPolicy>(
    body1: &Body<T>,
    o1: super::Operand,
    s1: &BoolSector<T>,
    body2: &Body<T>,
    o2: super::Operand,
    s2: &BoolSector<T>,
    declared: &super::GluedPairs<T>,
    on: super::CornerOn,
    band: Band,
) -> Result<super::CarrierUse, BooleanError> {
    // A glued tangency or junction has no carrier-identity answer (its
    // carriers are distinct); every lane that meets one lumps it, a
    // tangency by its curving ([`super::sectors::tangent_lump`]), a
    // junction on its certificate ([`super::sectors::junction_lump`]),
    // before reaching here.
    match declared.class_of(o1, s1.face, o2, s2.face) {
        Some(crate::contact::GlueClass::Tangent) => {
            return Err(BooleanError::ClassificationInvariant {
                what: "a glued tangency reached the carrier-identity check",
            });
        }
        Some(crate::contact::GlueClass::Junction) => {
            return Err(BooleanError::ClassificationInvariant {
                what: "a glued rim junction reached the carrier-identity check",
            });
        }
        Some(crate::contact::GlueClass::Rest | crate::contact::GlueClass::Continuation) | None => {}
    }
    if let Some(verdict) = declared.glued_use((o1, body1, s1.face), (o2, body2, s2.face)) {
        return Ok(verdict);
    }
    for (body, operand, s) in [(body1, o1, s1), (body2, o2, s2)] {
        let kind = body.proven_face(s.face).expect_described().kind();
        if FaceShape::of_kind(kind) != FaceShape::Plane {
            return Err(BooleanError::CurvedBooleanUnsupported {
                operand,
                face: s.face,
                kind,
            });
        }
    }
    Err(super::unglued_corner(on, (o1, s1.face, s2.face), band))
}

/// The point of the vertex a sector of `body` stands at: a line
/// bound's base, or else its orbit half-edge's start.
fn corner_of<T: Decide>(body: &Body<T>, s: &BoolSector<T>) -> geom_core::Point3<T> {
    match (s.start_reach, s.end_reach) {
        (BoundSupport::Chord { base, .. }, _) | (_, BoundSupport::Chord { base, .. }) => base,
        _ => body.resolve_vertex_point(
            proven(&body.half_edges, s.he, EntityId::HalfEdge).start,
            Proven,
        ),
    }
}

fn cancel_uniform(r: &mut PairRecord) {
    if super::sectors::one_side(r.sa) || super::sectors::one_side(r.sb) {
        r.intersect = false;
    }
}

/// Program 15.10 (module docs). `records` are rewritten in place,
/// sequentially, in creation (A-major) order — later coplanar pairs see
/// propagated codes, as the book.
///
/// Each coincident pair whose lump keeps one copy of the region is
/// pushed onto `covered` as `(A face, B face)`
/// (`BooleanReduction::covered`), and what it owes the dropped copy
/// onto `fates` ([`super::fate`]): each edge of the kept copy's sector
/// that runs into the dropped copy's, or the dropped sector the kept
/// one holds wholly. `first_read` holds the codes
/// as first read, parallel to `records`, which the germ loci are derived
/// from ([`super::sectors::germ_locus`]); a declared-`Tangent` record's
/// is overwritten with its second-order reading.
///
/// `pinches` holds the fates to what a face that passes the point at two of
/// its operand's `vertices` holds there ([`super::pinch`]): a kept edge cuts
/// the dropped face only where it runs inside it, and a corner is named by a
/// direction that both faces hold.
#[allow(clippy::too_many_arguments)]
pub(super) fn recl_sectors<T: crate::props::AtRestPolicy>(
    (pinches, vertices): (&super::pinch::Pinches<T>, [crate::VertexKey; 2]),
    records: &mut [PairRecord],
    first_read: &mut [PairRecord],
    a_sectors: &[BoolSector<T>],
    b_sectors: &[BoolSector<T>],
    a_body: &Body<T>,
    b_body: &Body<T>,
    op: BooleanOp,
    declared: &super::GluedPairs<T>,
    band: Band,
    covered: &mut Vec<(crate::entity::FaceKey, crate::entity::FaceKey)>,
    fates: &mut super::fate::Fates<T>,
) -> Result<(), BooleanError> {
    let (n_a, n_b) = (a_sectors.len(), b_sectors.len());
    for i in 0..records.len() {
        let r = records[i];
        // Only the meeting's coincidence is lumped: a record of a pair it
        // read crossing goes on as its codes say.
        let Some(by) = r.coincident else {
            continue;
        };
        let sa = &a_sectors[r.a];
        let sb = &b_sectors[r.b];
        // Declared-`Tangent` (distinct carriers touching): the all-on
        // reading is the tangent-plane degeneracy — the sectors do
        // NOT coincide, only the tangency locus does — so the record
        // descends PER BOUND to the second-order side
        // ([`super::sectors::tangent_relative_side`]): a bound along
        // the locus honestly stays `On` (the recl edge engine
        // adjudicates it, exactly as a first-order On), other bounds
        // take the side their carrier curves to, levered by the pair's
        // arm ([`super::sectors::SecondArm`]): how far both faces run off
        // the locus where they run beside each other, each bound's own
        // reach where they meet only on it or the door kept none. No
        // Eq. 15.3 lump: nothing here is a coincident-sector identity.
        // Neighbours take each shared bound's own code below.
        let pair = (super::Operand::A, sa.face, super::Operand::B, sb.face);
        let class = declared.class_of(pair.0, pair.1, pair.2, pair.3);
        let read = declared.declared_read(&[pair]);
        // Declared-`Junction` (two faces ending on one rim, their
        // interiors meeting nowhere near it): the all-on reading is the
        // rim's shared tangent plane, and each bound reads the junction's
        // certificate ([`super::sectors::junction_bound_side`]): one riding
        // the rim stays `On`, every other lies outside the other operand.
        // Nothing curves here: a junction claims no touch.
        use crate::contact::GlueClass;
        let codes = match class {
            Some(class @ (GlueClass::Tangent | GlueClass::Junction)) => {
                let p = a_body.half_edge_start_point(sa.he).ok_or(
                    BooleanError::ClassificationInvariant {
                        what: "v-v site lost its point",
                    },
                )?;
                if class == GlueClass::Tangent {
                    let s_a = a_body.proven_face(sa.face).expect_described().clone();
                    let s_b = b_body.proven_face(sb.face).expect_described().clone();
                    let second = super::sectors::SecondArm::of(
                        declared.shared_run(super::Operand::A, sa.face, super::Operand::B, sb.face),
                        read,
                    )?;
                    // A bound the touch does not decide holds `On`: an
                    // interim, as this descent cannot yet reach the other
                    // body's cell beside it (row
                    // `a-zero-run-bound-holds-on-where-its-reader-cannot-reach-the-neighbouring-cell`).
                    let side =
                        |own: &geom::Surface<T>, other: &geom::Surface<T>, n, (d, reached)| {
                            super::sectors::tangent_relative_side(
                                own,
                                other,
                                n,
                                p,
                                d,
                                (second, reached),
                                read,
                                band,
                            )
                            .map(|read| match read {
                                super::sectors::SideRead::Side(code) => code,
                                super::sectors::SideRead::Abstains => SideCode::On,
                            })
                        };
                    let [a_start, a_end] = sa.reached_bounds();
                    let [b_start, b_end] = sb.reached_bounds();
                    Some((
                        (
                            side(&s_a, &s_b, sb.plane(super::Operand::B)?, a_start)?,
                            side(&s_a, &s_b, sb.plane(super::Operand::B)?, a_end)?,
                        ),
                        (
                            side(&s_b, &s_a, sa.plane(super::Operand::A)?, b_start)?,
                            side(&s_b, &s_a, sa.plane(super::Operand::A)?, b_end)?,
                        ),
                    ))
                } else {
                    let rim = declared
                        .junction(super::Operand::A, sa.face, super::Operand::B, sb.face)
                        .and_then(super::JunctionCert::rim);
                    // Each bound with the edge behind it, which a bound
                    // rides the rim only by being.
                    let side = |body: &Body<T>, operand, face, bound, other| {
                        let kind = body.proven_face(face).expect_described().kind();
                        super::sectors::junction_bound_side(
                            rim, p, bound, other, operand, face, kind, read, band,
                        )
                    };
                    let (on_a, on_b) = ((a_body, sa.face), (b_body, sb.face));
                    Some((
                        (
                            side(
                                a_body,
                                super::Operand::A,
                                sa.face,
                                (sa.start, sa.start_reach),
                                on_b,
                            )?,
                            side(
                                a_body,
                                super::Operand::A,
                                sa.face,
                                (sa.end, sa.end_reach),
                                on_b,
                            )?,
                        ),
                        (
                            side(
                                b_body,
                                super::Operand::B,
                                sb.face,
                                (sb.start, sb.start_reach),
                                on_a,
                            )?,
                            side(
                                b_body,
                                super::Operand::B,
                                sb.face,
                                (sb.end, sb.end_reach),
                                on_a,
                            )?,
                        ),
                    ))
                }
            }
            Some(GlueClass::Rest | GlueClass::Continuation) | None => None,
        };
        if let Some((ca, cb)) = codes {
            // Per-bound propagation, the Rest loop's shape with the
            // SHARED bound's own code (definite codes only — an `On`
            // is this record's own edge-engine business): the sector
            // sharing r.a's start holds it as its END, and so on.
            let a_start_nbr = (r.a + 1) % n_a;
            let a_end_nbr = (r.a + n_a - 1) % n_a;
            let b_start_nbr = (r.b + 1) % n_b;
            let b_end_nbr = (r.b + n_b - 1) % n_b;
            for rec in records.iter_mut() {
                if rec.a == a_start_nbr
                    && rec.b == r.b
                    && rec.sa.0 != SideCode::On
                    && ca.0 != SideCode::On
                {
                    rec.sa.1 = ca.0;
                }
                if rec.a == a_end_nbr
                    && rec.b == r.b
                    && rec.sa.1 != SideCode::On
                    && ca.1 != SideCode::On
                {
                    rec.sa.0 = ca.1;
                }
                if rec.b == b_start_nbr
                    && rec.a == r.a
                    && rec.sb.0 != SideCode::On
                    && cb.0 != SideCode::On
                {
                    rec.sb.1 = cb.0;
                }
                if rec.b == b_end_nbr
                    && rec.a == r.a
                    && rec.sb.1 != SideCode::On
                    && cb.1 != SideCode::On
                {
                    rec.sb.0 = cb.1;
                }
                cancel_uniform(rec);
            }
            // A junction's bounds are `On` or outside, however its faces turn.
            let opposed = class == Some(GlueClass::Junction) || {
                let (na, nb) = (sa.plane(Operand::A)?, sb.plane(Operand::B)?);
                structure_ascends(na.vec().dot(nb.vec()), T::zero())
            };
            // A tangent pair with every bound held `On`, one that the touch
            // abstains for among them, is dropped where the glue recorded one
            // face on one side of the other's carrier: such a pair crosses
            // nowhere. The record gives no bound a side here.
            let on = |codes| codes == (SideCode::On, SideCode::On);
            let sided = |own: Operand, of, target| {
                matches!(
                    declared.cover(own, of, own.other(), target),
                    Some(super::CoverSide::Off(_))
                )
            };
            if class == Some(GlueClass::Tangent)
                && on(ca)
                && on(cb)
                && (sided(Operand::A, sa.face, sb.face) || sided(Operand::B, sb.face, sa.face))
            {
                records[i].intersect = false;
                continue;
            }
            let holds = |held_by: Operand, which| match held_by {
                Operand::A => super::sectors::holds_bound(sa, sb, which, band),
                Operand::B => super::sectors::holds_bound(sb, sa, which, band),
            };
            // A pair that speaks for no ray keeps its first reading, all On,
            // which names none.
            let Some(silent) = spoken([ca, cb], opposed, holds)? else {
                records[i].intersect = false;
                continue;
            };
            let rec = &mut records[i];
            rec.sa = ca;
            rec.sb = cb;
            rec.silent = silent;
            cancel_uniform(rec);
            // The first-order reading of a tangent or junction pair is all
            // On; its own reading is the first that decides anything, and
            // the germ loci are read from it.
            first_read[i].sa = ca;
            first_read[i].sb = cb;
            first_read[i].silent = silent;
            continue;
        }
        // The pair is one carrier only as the glue door recorded it; C8:
        // a curved face's unglued coincidence keeps the frontier refusal.
        let rel = match by {
            super::fan::Coincident::Glued(verdict) => verdict.on(sa.face, sb.face),
            super::fan::Coincident::Frontier(operand) => {
                let (body, face) = match operand {
                    Operand::A => (a_body, sa.face),
                    Operand::B => (b_body, sb.face),
                };
                return Err(BooleanError::CurvedBooleanUnsupported {
                    operand,
                    face,
                    kind: body.proven_face(face).expect_described().kind(),
                });
            }
        };
        if let Some(keeper) = surviving_copy(op, rel) {
            covered.push((sa.face, sb.face));
            let (body, own, other) = match keeper {
                Operand::A => (a_body, sa, sb),
                Operand::B => (b_body, sb, sa),
            };
            let mut runs = false;
            let carried = own.carried.as_deref();
            let curves = [
                own.end_edge().then(|| carried.and_then(|c| c.end.clone())),
                own.start_edge()
                    .then(|| carried.and_then(|c| c.start.clone())),
            ]
            .into_iter()
            .flatten();
            for ((edge, dir, reach), curve) in super::sectors::bound_reaches(body, own)
                .into_iter()
                .zip(curves)
            {
                let dropped = keeper.other();
                let site = (dropped, vertices[dropped.index()]);
                if super::sectors::runs_into(other, (dir, reach, curve.as_ref()), band)?
                    && pinches.runs_inside(site, other, (dir, reach), band)?
                {
                    runs = true;
                    fates.edges.push(super::fate::FateEdge {
                        holder: keeper,
                        edge,
                        kept: own.face,
                        face: other.face,
                        aligned: rel.aligned(),
                    });
                }
            }
            if !runs {
                // No edge of the kept sector runs into the dropped one, so the
                // kept corner holds it wholly, and a direction over the
                // dropped sector names the piece of the kept face over it,
                // wherever the join divides that face after; the kept
                // sector's own may lie in another piece.
                // Where a corner spans more than its face, it is a direction
                // that both faces hold.
                let part = pinches.overlap(vertices, [sa, sb], rel.aligned(), band)?;
                let inside = match part {
                    super::pinch::Overlap::At(inside) => inside,
                    _ => super::fate::inside(other, Some(own), band)?,
                };
                fates.corners.push(super::fate::FateCorner {
                    holder: keeper,
                    dropped: super::fate::SectorAt {
                        he: other.he,
                        face: other.face,
                        dir: inside,
                    },
                    kept: super::fate::KeptAt::Sector(super::fate::SectorAt {
                        he: own.he,
                        face: own.face,
                        dir: inside,
                    }),
                });
            }
        }
        let (newsa, newsb) = (
            eq15_3_lump(op, Operand::A, rel),
            eq15_3_lump(op, Operand::B, rel),
        );
        // Cyclic neighbors through the shared-bound chain:
        // start(k) == end(k+1); end(k) == start(k−1).
        let a_start_nbr = (r.a + 1) % n_a; // shares r.a's start (as its end)
        let a_end_nbr = (r.a + n_a - 1) % n_a; // shares r.a's end (as its start)
        let b_start_nbr = (r.b + 1) % n_b;
        let b_end_nbr = (r.b + n_b - 1) % n_b;
        for rec in records.iter_mut() {
            if rec.a == a_start_nbr && rec.b == r.b && rec.sa.0 != SideCode::On {
                rec.sa.1 = newsa;
            }
            if rec.a == a_end_nbr && rec.b == r.b && rec.sa.1 != SideCode::On {
                rec.sa.0 = newsa;
            }
            if rec.b == b_start_nbr && rec.a == r.a && rec.sb.0 != SideCode::On {
                rec.sb.1 = newsb;
            }
            if rec.b == b_end_nbr && rec.a == r.a && rec.sb.1 != SideCode::On {
                rec.sb.0 = newsb;
            }
            cancel_uniform(rec);
        }
        let rec = &mut records[i];
        rec.sa = (newsa, newsa);
        rec.sb = (newsb, newsb);
        rec.intersect = false;
    }
    Ok(())
}

/// **Whether a touching pair's `On`s are of rays that it speaks for**: for A's
/// and for B's, whether it is silent of its ray. `None` where it speaks for no
/// ray and meets nothing.
///
/// An `On` is a statement about one ray: the bound that carries it leaves
/// along the other *face's surface*, as far out as it is read. The face is a
/// sector of that surface, and the pair is read where the two sectors overlap,
/// so it speaks for the ray only where the other sector holds it too, as a
/// bound or inside. A wall cut anywhere but along the touch can overlap the
/// other's off the touch alone, each reaching its line by the opposite ray,
/// and an edge along either ray does not lie on the other face. Beside a ray
/// that both hold, an `On` can be that of a cut whose bend is under the band.
///
/// `holds(X, which)` is whether operand `X`'s sector holds the bound `which`
/// of the other's; `opposed` whether the two faces' normals are opposite ways,
/// where both sides read of the gap between them are one code. The overlap of
/// two sectors, neither holding the other's `On`, runs between their other
/// bounds. Where the two codes there are of one side, the pair meets nothing.
/// Where they part, the faces cross between them, along no bound: the codes
/// stay as read and name no ray.
///
/// *Not yet*: an `On` that the other sector does not hold still names its
/// ray where that sector has both bounds `On`, or none and is on both sides
/// (`work/sectarms/a-touch-off-a-ray-that-the-other-sector-does-not-hold-can-still-name-it.md`).
fn spoken(
    codes: [(SideCode, SideCode); 2],
    opposed: bool,
    holds: impl Fn(Operand, Which) -> Result<bool, BooleanError>,
) -> Result<Option<[bool; 2]>, BooleanError> {
    if codes.into_iter().any(super::sectors::one_side) {
        return Ok(Some([false; 2])); // it meets nothing, whatever its `On` is of
    }
    let (mut held, mut silent) = (false, [false; 2]);
    for (own, (codes, silent)) in [Operand::A, Operand::B]
        .into_iter()
        .zip(codes.into_iter().zip(&mut silent))
    {
        if let Some(at_start) = on_bound(codes) {
            let which = if at_start { Which::Start } else { Which::End };
            *silent = !holds(own.other(), which)?;
            held |= !*silent;
        }
    }
    if held || silent == [false; 2] {
        return Ok(Some(silent));
    }
    let off = |codes: (SideCode, SideCode)| {
        on_bound(codes).map(|at_start| if at_start { codes.1 } else { codes.0 })
    };
    let Some((a, b)) = off(codes[0]).zip(off(codes[1])) else {
        return Ok(Some([false; 2]));
    };
    Ok(((a == b) != opposed).then_some(silent))
}

/// The bound that names a ray for `side`'s solid in `r`, whether its start: its
/// `On` one ([`on_bound`]), where the pair speaks for its ray ([`spoken`]).
fn named(r: &PairRecord, side: Operand) -> Option<bool> {
    let codes = match side {
        Operand::A => r.sa,
        Operand::B => r.sb,
    };
    on_bound(codes).filter(|_| !r.silent[side.index()])
}

/// Which bound of the record's own-side codes is On (post-15.10 a
/// record has at most one On per side).
fn on_bound(codes: (SideCode, SideCode)) -> Option<bool /* at start */> {
    match codes {
        // A coincidence's are lumped by 15.10 (`recl_sectors`); a crossing
        // record's both On is not resolved here.
        (SideCode::On, SideCode::On) => None,
        (SideCode::On, _) => Some(true),
        (_, SideCode::On) => Some(false),
        _ => None,
    }
}

/// The two flanking sectors of a bound: `(start_holder, end_holder)` —
/// the bound is `start_holder.start == end_holder.end` and
/// `end_holder == start_holder + 1` in the chained array.
fn flankers(idx: usize, at_start: bool, n: usize) -> (usize, usize) {
    if at_start {
        (idx, (idx + 1) % n)
    } else {
        ((idx + n - 1) % n, idx)
    }
}

/// A germ host: a record matching `(a, b)` that still CARRIES an On
/// code (cancelled/rewritten records are never resurrected as germs).
fn find_on_record(records: &[PairRecord], a: usize, b: usize) -> Option<usize> {
    records.iter().position(|r| {
        r.a == a && r.b == b && (on_bound(r.sa).is_some() || on_bound(r.sb).is_some())
    })
}

/// The reference sector for an on-bound event whose own-side bound has
/// start-holder `f_s`: the other-solid sector index of the first record,
/// in `records`, whose own-side On code names **that bound**
/// (start-holder match) — NOT any On record on the flanking twins: a
/// vertex pair can host
/// several distinct on-direction events at once (e.g. a collinear-edge
/// overlap AND a transverse crossing along a subdivision bisector — the
/// R-1 fixture), and matching any On record conflates them, keying the
/// event against the wrong face.
fn find_ref_sector(
    records: &[PairRecord],
    a_side: bool,
    f_s: usize,
    n_own: usize,
) -> Option<usize> {
    records.iter().find_map(|r| {
        let (own_i, other_i) = if a_side { (r.a, r.b) } else { (r.b, r.a) };
        let at_start = named(r, if a_side { Operand::A } else { Operand::B })?;
        (flankers(own_i, at_start, n_own).0 == f_s).then_some(other_i)
    })
}

/// `idx` and its twins: the entries of one physical sector split at a
/// subdivision bisector, `idx + 1` across a bisector start (an entry's
/// start is the next one's end) and `idx − 1` across a bisector end.
/// A germ on a subdivided sector may be recorded on either.
fn twins<T: geom_core::Real>(secs: &[BoolSector<T>], idx: usize) -> Vec<usize> {
    let n = secs.len();
    let mut out = vec![idx];
    if !secs[idx].start_edge() {
        out.push((idx + 1) % n);
    }
    if !secs[idx].end_edge() {
        out.push((idx + n - 1) % n);
    }
    out
}

/// A flanking sector's noncoplanar bound (per TOG: a wide flanker keys
/// by its bisector, which is exactly the twin-shared bound) read
/// against the reference face through the one bound-side reading.
/// Always computed fresh — post-15.10 record codes are resolutions,
/// and reading them would hide the ON (coplanar test sector) case.
fn flank_read<T: geom_brep::ScalarLanes>(
    own: &[BoolSector<T>],
    idx: usize,
    key_from_start: bool, // true: the noncoplanar bound is the START
    reference: &BoolSector<T>,
    touch: Option<super::sectors::TangentTouch<T>>,
    band: Band,
) -> Result<super::sectors::BoundRead, BooleanError> {
    let which = if key_from_start {
        super::sectors::Which::Start
    } else {
        super::sectors::Which::End
    };
    super::sectors::side_read(&own[idx], which, reference, touch, band)
}

/// **A representative's side of a sheet's face in a line cone**
/// ([`resolve_edge_edge`]): the one bound-side reading, over the distance
/// between the two vertices, as [`flank_read`] reads a flanker against its
/// reference. A
/// bound its descent leaves unparted from the face, on the band or over
/// that distance, is on the face, as [`flank_read`] keys it, and the
/// coincidence lump reads it ([`crate::link::Material::On`]); beside the
/// side, the reading that tied it, or read it in band.
fn sheet_side<T: Decide>(
    (dir, reach): Rep<T>,
    sheet: &BoolSector<T>,
    rd: crate::link::metric::Reading<T::Value>,
) -> (Option<Sign>, Option<super::sectors::SheetRead<T::Value>>) {
    use super::sectors::Unparted;
    super::sectors::given_side_read(
        dir.map(geom_core::Real::without_tangent),
        reach.projected(),
        sheet.datum().projected(),
        rd,
        Unparted::OnTheFace,
    )
}

/// **A flanker's key against a reference** ([`flank_keys`]), with its
/// bound's first-order tie where it tied: what a flanker on the
/// reference lies there by.
#[derive(Clone, Copy, Debug)]
enum FlankKey {
    /// Decided off the reference at first order: its side.
    Off(SideCode),
    /// Tied with the reference at first order, keyed by the side it
    /// leaves to one order down, its twin tied too.
    Leaves(SideCode),
    /// On the reference: what put it there.
    On(super::sectors::BoundTie),
}

impl FlankKey {
    /// The key as a side code.
    const fn code(self) -> SideCode {
        match self {
            Self::Off(code) | Self::Leaves(code) => code,
            Self::On(_) => SideCode::On,
        }
    }

    /// Whether the flanker's bound tied with the reference at first order.
    const fn tied(self) -> bool {
        !matches!(self, Self::Off(_))
    }
}

/// **The two flankers' keys against a reference sector**
/// (flankers `f_s` and `f_e`, the noncoplanar bound of each: `f_s`'s
/// end, `f_e`'s start), the one rule both on-edge gateways read
/// ([`resolve_edge_sector`], [`resolve_bisector_graze`]). A flanker
/// decided off the reference at first order keys its side. A flanker
/// tied with the reference keys the side it leaves to one order down
/// only where its twin ties too: the pair then turns about the
/// reference together, and the transition is where they part. A lone
/// tied flanker keys `On`, so it is read as lying in the reference and
/// lumps whole: beside a flanker decided off the
/// reference, its second-order side would put the crossing on the tied
/// flanker, which meets the reference only along its bound
/// (`the_stadium_answers_every_op`). The rule reads geometry alone: a
/// declared tangency does not enable it. It only levers a tied bound's
/// second order, where a flanker's face is glued `Tangent` to the
/// reference's (`touch` of the flanker's face), at the faces' shared run
/// ([`super::sectors::side_read`]).
fn flank_keys<T: geom_brep::ScalarLanes>(
    own: &[BoolSector<T>],
    (f_s, f_e): (usize, usize),
    reference: &BoolSector<T>,
    touch: impl Fn(crate::entity::FaceKey) -> Option<super::sectors::TangentTouch<T>>,
    band: Band,
) -> Result<[FlankKey; 2], BooleanError> {
    let reads = [
        flank_read(own, f_s, false, reference, touch(own[f_s].face), band)?,
        flank_read(own, f_e, true, reference, touch(own[f_e].face), band)?,
    ];
    let both = reads.iter().all(|r| r.tie.is_some());
    Ok(reads.map(|r| match r.tie {
        None => FlankKey::Off(r.code),
        Some(_) if both && r.code != SideCode::On => FlankKey::Leaves(r.code),
        Some(tie) => FlankKey::On(tie),
    }))
}

/// Rewrites EVERY On code of a surviving germ record to the transition
/// partner of its side's other code (both sides — a germ record with a
/// grazing subdivision-bisector bound on the opposite side gets that
/// graze resolved to the transition too), and marks it surviving.
fn mark_germ(rec: &mut PairRecord) -> Result<(), BooleanError> {
    for codes in [&mut rec.sa, &mut rec.sb] {
        match on_bound(*codes) {
            Some(true) => codes.0 = codes.1.opposite(),
            Some(false) => codes.1 = codes.0.opposite(),
            None => {}
        }
        let clean = (codes.0 == SideCode::In && codes.1 == SideCode::Out)
            || (codes.0 == SideCode::Out && codes.1 == SideCode::In);
        if !clean {
            return Err(BooleanError::ClassificationInvariant {
                what: "germ record without a clean In/Out transition after rewrite",
            });
        }
    }
    rec.intersect = true;
    Ok(())
}

/// `srecledges` (module docs) — the UNIFIED on-direction event engine:
/// every On code of a surviving record names a bound direction (a real
/// edge chord or a subdivision bisector); directions are grouped into
/// ray events (parallel-same across both solids), and each event is
/// resolved EXACTLY ONCE:
///
/// - real edge in BOTH solids ⇒ **edge-edge coincidence**: each
///   flanker's membership in the other solid's material about the common
///   line, a coplanar flanker lumped (Eq. 15.3); a germ where exactly one
///   of a solid's two flankers lies inside ([`resolve_edge_edge`]).
/// - real edge in ONE solid ⇒ **edge-sector coincidence**: a crossing
///   where exactly one of the two flanking test sectors lies in the
///   reference's material, by their keys (per TOG, a wide flanker keys
///   by its bisector — exactly the twin's shared bound), a flanker on
///   the reference lumped (`resolve_edge_sector`).
/// - bisector-only ⇒ a **subdivision artifact graze**: the wide sector
///   is genuinely crossed iff its two halves' outer keys transition.
/// - several mentions of one solid ⇒ a **contact line** that solid
///   holds: each solid's material about the line is wedges, each of one
///   solid's against each of the other's by the edge-edge rule
///   ([`resolve_edge_edge`]). A real edge bounds a wedge between its
///   flanking faces; a face that holds the line bounds a half-turn,
///   where a bisector parts it on the ray, or, for a solid with no
///   mention on the ray, where the other's mentions were read On
///   against it. A solid with an edge on the ray folds a plane face of
///   its own holding the line into that edge's wedge ([`Folded`]), and
///   meets a curved one on its own. Two crossings on the ray refuse
///   typed ([`BooleanError::CrossingsAlongAContactLine`]), whether two
///   wedge pairs cross or one solid's material's boundary about the
///   line crosses twice, except on a solid's own slit or ring line
///   ([`crate::sector_shape::SlitTips`]). There the slit's two edges are two
///   wedges lying apart, so the material sectors decide each germ: one
///   per wedge pair that crosses, a wedge crossing two of the other's
///   holding each on its flanker inside the wedge it crosses
///   ([`onto_inside`]), so the two lie apart along the line on their
///   own sides. Where the result keeps only the slit's face there, on
///   both sides, the zip glues the face's halves of the two edges into
///   one edge and the output stage closes the face across it
///   (`slit::close_struts`).
///
/// `held` is each solid's face through the point that the other's
/// vertex touches ([`HeldFace`]), read with every edge-edge meeting of
/// that solid's wedges, as a folded face is; `beside` is each operand's
/// sectors at its other vertices at the point ([`Beside`]), which a touch's
/// reading takes in where they hold the event's line ([`EdgeEdge::touch`]).
///
/// A group is every mention the first one reads on its ray; three or
/// more must read so pairwise too, or the event refuses.
///
/// Each germ of the event is marked on ONE deterministic record (a
/// slit's line holds one per crossing wedge pair); every other
/// surviving record carrying an On in the event is cancelled (unless it
/// was itself germ-marked by an earlier event).
///
/// An edge-edge germ along an edge in `reversed` goes on that solid's
/// other flanker, folding the edge into the run on its Out side
/// ([`Reversed`]).
///
/// An edge-edge event whose two edges touch in the result
/// ([`EdgeEdge::touch`]) puts its two half-edges at this vertex, A's then
/// B's, on `touches`, for the reduction's edge-edge row.
#[allow(clippy::too_many_arguments)]
pub(super) fn recl_edges<T: crate::props::AtRestPolicy>(
    records: &mut Vec<PairRecord>,
    first_read: &mut Vec<PairRecord>,
    a_sectors: &[BoolSector<T>],
    b_sectors: &[BoolSector<T>],
    a_body: &Body<T>,
    b_body: &Body<T>,
    op: BooleanOp,
    declared: &super::GluedPairs<T>,
    band: Band,
    reversed: &Reversed,
    held: [Option<HeldFace<T>>; 2],
    beside: [Beside<'_, T>; 2],
    touches: &mut Vec<[crate::entity::HalfEdgeKey; 2]>,
    tips: &[crate::sector_shape::SlitTips; 2],
) -> Result<(), BooleanError> {
    let (n_a, n_b) = (a_sectors.len(), b_sectors.len());

    // ---- Collect on-bound mentions from surviving records. ----
    #[derive(Clone, Copy)]
    struct Mention<T2: geom_core::Real> {
        a_side: bool,
        start_holder: usize,
        real: bool,
        dir: geom_core::Vec3<T2>,
        /// What lies behind the direction ([`BoundSupport`]).
        reach: BoundSupport<T2>,
        /// The mentioning sector's arm, which its direction's readings
        /// are metered at.
        arm: geom_core::Lever<T2>,
    }
    let mut mentions: Vec<Mention<T>> = Vec::new();
    for r in records.iter().filter(|r| r.intersect) {
        for a_side in [true, false] {
            let side = if a_side { Operand::A } else { Operand::B };
            let Some(at_start) = named(r, side) else {
                continue;
            };
            let (secs, idx, n) = if a_side {
                (a_sectors, r.a, n_a)
            } else {
                (b_sectors, r.b, n_b)
            };
            let (f_s, _) = flankers(idx, at_start, n);
            let real = if at_start {
                secs[idx].start_edge()
            } else {
                secs[idx].end_edge()
            };
            let (dir, reach) = if at_start {
                (secs[idx].start, secs[idx].start_reach)
            } else {
                (secs[idx].end, secs[idx].end_reach)
            };
            if !mentions
                .iter()
                .any(|m| m.a_side == a_side && m.start_holder == f_s)
            {
                mentions.push(Mention {
                    a_side,
                    start_holder: f_s,
                    real,
                    dir,
                    reach,
                    arm: secs[idx].arm,
                });
            }
        }
    }
    // ---- Group mentions into ray events and resolve each once. ----
    let mut used = vec![false; mentions.len()];
    let mut marked: Vec<usize> = Vec::new();
    for i in 0..mentions.len() {
        if used[i] {
            continue;
        }
        used[i] = true;
        let mut group = vec![mentions[i]];
        for j in (i + 1)..mentions.len() {
            // Metered at the shorter of the two mentioning sectors' arms,
            // as every other reading of two directions at a corner is.
            // No row reaches this margin with a direction the band alone
            // groups: the reduction splits a line edge at a vertex of the
            // other's lying on it, onto that vertex's own bits
            // (`split_edge_at`), so coincident line edges reach this
            // site between the same two points, their chords bit-equal.
            let arm = mentions[i].arm.min(mentions[j].arm);
            // question-mark: not-a-search — recl_edges classifies every mention pair.
            if !used[j]
                && parallel_same_as(mentions[i].dir, mentions[j].dir, arm, RAY_COLLINEAR, band)?
            {
                used[j] = true;
                group.push(mentions[j]);
            }
        }
        // Each member was read against the seed alone; three or more are
        // one ray only if every pair reads so.
        for (p, &m) in group.iter().enumerate().skip(1) {
            for &n in &group[p + 1..] {
                // question-mark: not-a-search — recl_edges classifies every mention pair.
                if !parallel_same_as(m.dir, n.dir, m.arm.min(n.arm), RAY_COLLINEAR, band)? {
                    return Err(BooleanError::ClassificationInvariant {
                        what: "a ray event's directions are each on the seed's ray but not \
                               on one another's",
                    });
                }
            }
        }
        let a_ms: Vec<Mention<T>> = group.iter().filter(|m| m.a_side).copied().collect();
        let b_ms: Vec<Mention<T>> = group.iter().filter(|m| !m.a_side).copied().collect();
        // The common edge's half-edge at this vertex: the start bound
        // of the start holder is the next sector's own chord.
        let bound = |secs: &[BoolSector<T>], f_s: usize| secs[(f_s + 1) % secs.len()].he;
        // Whether this ray is a solid's own slit or ring line: the
        // solid's vertex is the slit's tip ([`crate::sector_shape::SlitTips`])
        // and an edge of its on this ray bounds the face the slit lies
        // in, which only the slit's two edges do at its tip. Its refusal
        // is a construction gap ([`BooleanError::SlitLineCrossed`]): the
        // recourse `CrossingsAlongAContactLine` names, the pieces before
        // they are joined, is no lever on the kernel's own slit.
        let slit_line = |a_vertex, b_vertex| {
            let sides = [
                (Operand::A, a_vertex, &a_ms, a_sectors, a_body),
                (Operand::B, b_vertex, &b_ms, b_sectors, b_body),
            ];
            for (operand, vertex, ms, secs, body) in sides {
                let Some(face) = tips[operand.index()].face_at(vertex) else {
                    continue;
                };
                let bounds_face = |he: crate::entity::HalfEdgeKey| {
                    [Some(he), body.mate(he)]
                        .into_iter()
                        .flatten()
                        .any(|h| body.face_of_half_edge(h) == Some(face))
                };
                if ms
                    .iter()
                    .any(|m| m.real && bounds_face(bound(secs, m.start_holder)))
                {
                    return Some(SlitLine {
                        operand,
                        vertex,
                        face,
                    });
                }
            }
            None
        };
        let on_slit = |e: BooleanError| -> BooleanError {
            let BooleanError::CrossingsAlongAContactLine { a_vertex, b_vertex } = e else {
                return e;
            };
            slit_line(a_vertex, b_vertex).map_or(e, |slit| slit.refusal(SlitLineGap::CrossedTwice))
        };
        // One wedge of each solid by the edge-edge rule
        // ([`resolve_edge_edge`]): its germ, an edge in `reversed` folded
        // to its other flanker; and whether its two edges touch in the
        // result, which `touch_rows` takes only where both ends of the
        // touch read it.
        let mut meet = |aw: Wedge, bw: Wedge, faces: [&[Folded<T>]; 2], fallback| {
            let EdgeEdge {
                germ,
                inside,
                touch,
            } = resolve_edge_edge(
                a_sectors, b_sectors, a_body, b_body, op, declared, band, held, faces, beside, aw,
                bw, fallback,
            )
            .map_err(&on_slit)?;
            let edge =
                |secs: &[BoolSector<T>], w: Wedge| w.edge.then(|| bound(secs, w.flankers[0]));
            let (ha, hb) = (edge(a_sectors, aw), edge(b_sectors, bw));
            let germ = germ.map(|mut germ| {
                if ha.is_some_and(|h| reversed.a.contains(&h)) {
                    (germ.a, germ.sa) = reflank(germ.a, germ.sa, n_a);
                }
                if hb.is_some_and(|h| reversed.b.contains(&h)) {
                    (germ.b, germ.sb) = reflank(germ.b, germ.sb, n_b);
                }
                germ
            });
            if touch && let (Some(ha), Some(hb)) = (ha, hb) {
                touches.push([ha, hb]);
            }
            Ok::<_, BooleanError>((germ, inside))
        };

        let germs: Vec<usize> = if a_ms.len() > 1 || b_ms.len() > 1 {
            // Each solid's material about the line is wedges lying apart,
            // so a wedge the other solid's crosses is crossed whatever
            // else lies round the line. A solid with no mention on the ray
            // holds it inside a face: the sector each of the other's
            // mentions was read On against.
            let wedges = |ms: &[Mention<T>], other: &[Mention<T>], a_side: bool| {
                let secs = if a_side { a_sectors } else { b_sectors };
                if !ms.is_empty() {
                    return Ok(ms
                        .iter()
                        .map(|m| Wedge::at_bound(secs, m.start_holder))
                        .collect());
                }
                let mut faces: Vec<Wedge> = Vec::new();
                for m in other {
                    let n = if m.a_side { n_a } else { n_b };
                    let idx = find_ref_sector(first_read, m.a_side, m.start_holder, n).ok_or(
                        BooleanError::ClassificationInvariant {
                            what: "a contact line in a face without a reference sector",
                        },
                    )?;
                    let w = Wedge::in_sector(idx);
                    if !faces.iter().any(|f| f.flankers == w.flankers) {
                        faces.push(w);
                    }
                }
                Ok::<_, BooleanError>(faces)
            };
            // Two wedges neither of which is an edge's meet along the
            // ray's edge, or the ray itself where it holds none.
            let line = group.iter().find(|m| m.real).unwrap_or(&group[0]);
            let (line_of, line) = (usize::from(!line.a_side), (line.dir, line.reach));
            // A solid with an edge on the line folds a plane face of its
            // own holding the line into that edge's wedge ([`Folded`]); a
            // curved face is met on its own
            // (`work/tang/a-line-held-by-a-curved-touched-face-refuses-at-the-edge-edge-event.md`).
            // The face is here because its bisector was read on the
            // line's ray, or the line read On it: a definite side of its
            // plane contradicts that reading.
            let split = |ws: Vec<Wedge>,
                         secs: &[BoolSector<T>]|
             -> Result<(Vec<Wedge>, Vec<Folded<T>>), BooleanError> {
                let has_edge = ws.iter().any(|w| w.edge);
                let (mut met, mut folded) = (Vec::new(), Vec::new());
                for w in ws {
                    let face = if has_edge && !w.edge {
                        Folded::of(secs, w)
                    } else {
                        None
                    };
                    match face {
                        // question-mark: not-a-search — recl_edges classifies every mention pair.
                        Some(face) if face.datum.holds_line(line.0, line.1, band)? => {
                            folded.push(face);
                        }
                        Some(_) => {
                            return Err(BooleanError::ClassificationInvariant {
                                what: "a face read on a contact line's ray lies off the line",
                            });
                        }
                        None => met.push(w),
                    }
                }
                Ok((met, folded))
            };
            let (a_ws, a_faces) = split(wedges(&a_ms, &b_ms, true)?, a_sectors)?;
            let (b_ws, b_faces) = split(wedges(&b_ms, &a_ms, false)?, b_sectors)?;
            let mut germs = Vec::new();
            for (i, &aw) in a_ws.iter().enumerate() {
                for (j, &bw) in b_ws.iter().enumerate() {
                    let faces: [&[Folded<T>]; 2] = [
                        if aw.edge { &a_faces } else { &[] },
                        if bw.edge { &b_faces } else { &[] },
                    ];
                    let (germ, flanks) = meet(aw, bw, faces, Some((line_of, line)))?;
                    germs.extend(germ.map(|g| (g, [i, j], flanks)));
                }
            }
            let vertex = |body: &Body<T>, secs: &[BoolSector<T>]| {
                proven(&body.half_edges, secs[0].he, EntityId::HalfEdge).start
            };
            // Two germs along the ray lie apart only on a slit's line,
            // whose two edges are two wedges of material, apart.
            let slit = if germs.len() > 1 {
                let Some(slit) = slit_line(vertex(a_body, a_sectors), vertex(b_body, b_sectors))
                else {
                    return Err(BooleanError::CrossingsAlongAContactLine {
                        a_vertex: vertex(a_body, a_sectors),
                        b_vertex: vertex(b_body, b_sectors),
                    });
                };
                Some(slit)
            } else {
                None
            };
            // A wedge crossing two of the other's along the slit's line
            // holds one germ per wedge it crosses, each on its flanker
            // lying in that wedge, not the fold rule's Out flanker: the two
            // lie apart along the line, on the sides of the material each
            // crosses into. The flanker is set, not toggled, so an edge
            // `reversed` already moved there stays.
            let crossed =
                |side: usize, w: usize| germs.iter().filter(|(_, ws, _)| ws[side] == w).count();
            // A germ whose crossing is a face folded into its wedge, not
            // the wedge's own flanks, has no flanker of the wedge to sit
            // on: one material crossing twice.
            let off_wedge = || {
                slit.map_or(
                    BooleanError::ClassificationInvariant {
                        what: "a wedge crossed twice off a slit's line",
                    },
                    |slit| slit.refusal(SlitLineGap::CrossedTwice),
                )
            };
            let mut moved = Vec::with_capacity(germs.len());
            for &(mut g, [i, j], [a_in, b_in]) in &germs {
                if crossed(0, i) > 1 {
                    (g.a, g.sa) =
                        onto_inside(a_ws[i], a_in, (g.a, g.sa), n_a).ok_or_else(off_wedge)?;
                }
                if crossed(1, j) > 1 {
                    (g.b, g.sb) =
                        onto_inside(b_ws[j], b_in, (g.b, g.sb), n_b).ok_or_else(off_wedge)?;
                }
                moved.push(g);
            }
            let mut placed = Vec::with_capacity(moved.len());
            for g in moved {
                let at = EdgeGerm::Folded(g).place(records, first_read, &marked)?;
                mark_germ(&mut records[at])?;
                marked.push(at);
                placed.push(at);
            }
            placed
        } else {
            let germ = match (a_ms.first().copied(), b_ms.first().copied()) {
                (Some(am), Some(bm)) if am.real && bm.real => meet(
                    Wedge::at_bound(a_sectors, am.start_holder),
                    Wedge::at_bound(b_sectors, bm.start_holder),
                    [&[], &[]],
                    None,
                )?
                .0
                .map(|germ| EdgeGerm::Folded(germ).place(records, first_read, &marked))
                .transpose()?,
                (Some(am), bm) if am.real => resolve_edge_sector(
                    records,
                    first_read,
                    a_sectors,
                    b_sectors,
                    a_body,
                    b_body,
                    op,
                    declared,
                    band,
                    true,
                    am.start_holder,
                    bm.map(|m| m.start_holder),
                )?
                .map(|germ| germ.place(records, first_read, &marked))
                .transpose()?,
                (am, Some(bm)) if bm.real => resolve_edge_sector(
                    records,
                    first_read,
                    a_sectors,
                    b_sectors,
                    a_body,
                    b_body,
                    op,
                    declared,
                    band,
                    false,
                    bm.start_holder,
                    am.map(|m| m.start_holder),
                )?
                .map(|germ| germ.place(records, first_read, &marked))
                .transpose()?,
                (am, bm) => resolve_bisector_graze(
                    records,
                    a_sectors,
                    b_sectors,
                    |o1, f1, o2, f2| declared.touch(o1, f1, o2, f2),
                    band,
                    am.map(|m| m.start_holder),
                    bm.map(|m| m.start_holder),
                )?,
            };
            if let Some(g) = germ {
                mark_germ(&mut records[g])?;
                marked.push(g);
            }
            germ.into_iter().collect()
        };
        // Cancel every other surviving record mentioning the event.
        let in_event = |a_side: bool, holder: usize| {
            group
                .iter()
                .any(|m| m.a_side == a_side && m.start_holder == holder)
        };
        for (j, rec) in records.iter_mut().enumerate() {
            if germs.contains(&j) || marked.contains(&j) || !rec.intersect {
                continue;
            }
            let mut hit = false;
            if let Some(at_start) = named(rec, Operand::A) {
                let (f_s, _) = flankers(rec.a, at_start, n_a);
                hit |= in_event(true, f_s);
            }
            if let Some(at_start) = named(rec, Operand::B) {
                let (f_s, _) = flankers(rec.b, at_start, n_b);
                hit |= in_event(false, f_s);
            }
            if hit {
                rec.intersect = false;
            }
        }
    }

    // ---- Postcondition: no surviving On codes. ----
    for r in records.iter() {
        if r.intersect
            && (r.sa.0 == SideCode::On
                || r.sa.1 == SideCode::On
                || r.sb.0 == SideCode::On
                || r.sb.1 == SideCode::On)
        {
            // A fan of a cone's rulings with a bound on the partner's
            // face is a reading the edge rules above have no arm for:
            // they settle a planar sector's On bound by its plane. It
            // refuses by name, as the readers with no fan arm do
            // (`BoolSector::plane`), rather than read as the kernel's
            // own fault. No row reaches it: an apex corner's sectors are
            // cut by the window its shape decides (`star::Star::walk`),
            // so a seam's bound is never a
            // collapsed quarter's left `On`; the guard is owned by
            // `work/splitdoor/recl-fan-on-guard-has-no-reaching-row.md`.
            for (operand, s) in [(Operand::A, &a_sectors[r.a]), (Operand::B, &b_sectors[r.b])] {
                if s.apex().is_some() {
                    return Err(BooleanError::VertexPairAtConeApex {
                        operand,
                        face: s.face,
                    });
                }
            }
            return Err(BooleanError::ClassificationInvariant {
                what: "surviving record with an On code after srecledges",
            });
        }
    }
    Ok(())
}

/// **The edges along which a vertex pair's edge-edge germs fold Out.**
/// Two crossing pairs sharing a vertex may each hold a germ along one
/// of its edges: an operand's two vertices at one point (a pinch) meet
/// the other operand's vertex, whose edge runs along the pinch line.
/// [`fold_on_bound`](super::sectors::fold_on_bound) folds the edge
/// into each pair's In run, and the two In runs lie on either side of
/// it, so the two pairs' cuts interleave around the shared vertex. The
/// pinch's pieces meet only along the line, so the edge's Out side is
/// one run for both: folded Out, each pair cuts on its own side of the
/// edge.
///
/// A section segment along the edge puts its two ends' null edges into
/// one face only if the fold is reversed at both ends, and each end is
/// a v-v site of the edge's vertex with both pieces' vertices. An end
/// at a vertex of the pinch is one already. An end inside the pinch's
/// coincident edges, where the edge's own vertex meets them, or inside
/// the edge where a pinch vertex meets it, starts as a vertex-on-edge
/// event, and the reduction splits the edges there before this lane
/// reads `contacts.vv()`, so that end too pairs one vertex with both
/// pieces' (the witness's top end does: its prism corner meets the
/// pinch edges' interiors). The pieces' membership about the edge
/// reads the same along it, so both ends hold the same two crossing
/// germs, and both reverse.
#[derive(Clone, Debug, Default)]
pub(super) struct Reversed {
    /// Bound half-edges in A's orbit (each the end bound's `he` of its
    /// after-flanker).
    pub a: Vec<crate::entity::HalfEdgeKey>,
    /// Bound half-edges in B's orbit.
    pub b: Vec<crate::entity::HalfEdgeKey>,
}

/// The bound half-edge, in `a_side`'s orbit, of a germ record (codes as
/// first read) that runs along an edge of both solids: the edge's half
/// at that vertex.
pub(super) fn edge_edge_bound<T: geom_core::Real>(
    read: &PairRecord,
    a_sectors: &[BoolSector<T>],
    b_sectors: &[BoolSector<T>],
    a_side: bool,
) -> Option<crate::entity::HalfEdgeKey> {
    let bound = |secs: &[BoolSector<T>], idx: usize, codes| match on_bound(codes)? {
        true => secs[idx]
            .start_edge()
            .then(|| secs[(idx + 1) % secs.len()].he),
        false => secs[idx].end_edge().then_some(secs[idx].he),
    };
    let a = bound(a_sectors, read.a, read.sa)?;
    let b = bound(b_sectors, read.b, read.sb)?;
    Some(if a_side { a } else { b })
}

/// **A solid's own slit or ring line through a vertex pair**
/// ([`recl_edges`]): the solid, its tip there ([`crate::sector_shape::SlitTips`])
/// and the face the slit lies in.
#[derive(Clone, Copy, Debug)]
struct SlitLine {
    operand: Operand,
    vertex: crate::entity::VertexKey,
    face: crate::entity::FaceKey,
}

impl SlitLine {
    /// The refusal where the line lacks `gap`.
    const fn refusal(self, gap: SlitLineGap) -> BooleanError {
        BooleanError::SlitLineCrossed {
            operand: self.operand,
            vertex: self.vertex,
            face: self.face,
            gap,
        }
    }
}

/// `inside`'s side code: a flank in the other's material reads `In`.
const fn side_of(inside: bool) -> SideCode {
    if inside { SideCode::In } else { SideCode::Out }
}

/// Whether `op` keeps `operand`'s flank that lies `inside` the other's
/// material or not: its side is the operand's kept side.
fn kept_by(op: BooleanOp, operand: Operand, inside: bool) -> bool {
    side_of(inside) == super::finish::kept_side(op, operand)
}

/// A germ's flanker `at` (with its codes as read) set onto the flanker
/// of wedge `w` that lies inside the other's wedge (`inside`, per flank),
/// moved across the edge ([`reflank`]) where the fold rule put it on the
/// other. `None` where `at` is neither of `w`'s flankers (a crossing of
/// a face folded into it) or `w` is no edge's.
fn onto_inside(
    w: Wedge,
    inside: [bool; 2],
    at: (usize, (SideCode, SideCode)),
    n: usize,
) -> Option<(usize, (SideCode, SideCode))> {
    if !w.edge || inside[0] == inside[1] || !w.flankers.contains(&at.0) {
        return None;
    }
    let target = w.flankers[usize::from(inside[1])];
    if at.0 == target {
        return Some(at);
    }
    let moved = reflank(at.0, at.1, n);
    (moved.0 == target).then_some(moved)
}

/// An edge-edge germ moved to its edge's other flanker, the edge read
/// On at the bound that flanker holds and its other bound reading the
/// opposite key, so [`mark_germ`] folds it to the same transition.
fn reflank(idx: usize, codes: (SideCode, SideCode), n: usize) -> (usize, (SideCode, SideCode)) {
    match codes {
        (SideCode::On, k) => ((idx + 1) % n, (k.opposite(), SideCode::On)),
        (k, _) => ((idx + n - 1) % n, (SideCode::On, k.opposite())),
    }
}

/// Each flank of an edge-edge event's two wedges read against the
/// other's material, A's wedge's then B's ([`resolve_edge_edge`]).
pub(super) type FlankRead = [[bool; 2]; 2];

/// **What an edge-edge event reads** ([`resolve_edge_edge`]).
#[derive(Clone, Copy, Debug)]
pub(super) struct EdgeEdge {
    /// Where the two wedges' boundaries cross along the common line, the
    /// germ, on the fold flanker's record with the edge On at its bound.
    pub(super) germ: Option<PairRecord>,
    /// Each wedge's two flanks' membership in the material that the other
    /// solid has about the line at its vertex.
    pub(super) inside: FlankRead,
    /// **Whether the two edges touch in the result**: both stay on its
    /// boundary ([`edges_survive`]), and not as the one edge that the germ
    /// crosses.
    pub(super) touch: bool,
}

/// Where an on-edge event's germ goes.
#[derive(Clone, Copy, Debug)]
pub(super) enum EdgeGerm {
    /// On this flanking record as it stands.
    Held(usize),
    /// On the record of this sector pair with these codes as read: the
    /// fold flanker, the edge On at its bound.
    Folded(PairRecord),
}

impl EdgeGerm {
    /// The index of the record the germ goes on ([`place_germ`]).
    fn place(
        self,
        records: &mut Vec<PairRecord>,
        first_read: &mut Vec<PairRecord>,
        marked: &[usize],
    ) -> Result<usize, BooleanError> {
        match self {
            Self::Held(g) => Ok(g),
            Self::Folded(germ) => place_germ(records, first_read, marked, germ),
        }
    }
}

/// Puts a folded germ on the record of its sector pair, minting the
/// record when `pair_search` met no such pair, with its codes as read
/// (the edge On at its bound) in both arrays; `mark_germ` folds them.
/// Returns the record's index.
///
/// An existing record of the pair is overwritten only when no earlier
/// event marked it its germ: a record that crosses along one ray of
/// the pair's two planes crosses along no other, so its codes then are
/// this event's On codes (cancelled below whatever they read) or a
/// lump with nothing to cross. An edge-sector germ is minted on the
/// pair of its fold flanker and the reference itself, and only where no
/// record of the fold flanker with the reference or any of its
/// [`twins`] carries an On code: a record of the minted pair that exists
/// has had its codes resolved, by 15.10 (a lump with nothing to cross)
/// or by an earlier event's germ. A record an earlier event already
/// holds as its germ would lose that germ, which is refused, never
/// overwritten.
fn place_germ(
    records: &mut Vec<PairRecord>,
    first_read: &mut Vec<PairRecord>,
    marked: &[usize],
    germ: PairRecord,
) -> Result<usize, BooleanError> {
    match records.iter().position(|r| r.a == germ.a && r.b == germ.b) {
        Some(g) if marked.contains(&g) => Err(BooleanError::ClassificationInvariant {
            what: "a germ's sector pair already holds another event's germ",
        }),
        Some(g) => {
            records[g] = germ;
            first_read[g] = germ;
            Ok(g)
        }
        None => {
            records.push(germ);
            first_read.push(germ);
            Ok(records.len() - 1)
        }
    }
}

/// A flanker's representative direction and the reach behind it.
type Rep<T> = (Vec3<T>, BoundSupport<T>);

/// A wedge's two flankers with their representatives.
type FlankPair<T> = [(usize, Rep<T>); 2];

/// A boundary of a solid's about a line that crosses the other solid's
/// material: its two flankers, and which of them lie in it.
type Crossing<T> = (FlankPair<T>, [bool; 2]);

/// **A face of one solid's through a vertex pair's point**: the face
/// the other solid's vertex there touches (`vtxfac`'s pierce read
/// again). It carries the datum that touch was read against, and the
/// touch's vertices, which a refusal along the face names
/// ([`BooleanError::PartnerAlongFace`]).
///
/// The face is the solid's but no sector of its vertex's, since the
/// vertex lies on its own face. Where the face holds a common line
/// through the point, it is one face of the solid's material about the
/// line, its whole plane, beside its wedge, as with a face of its own it
/// folds ([`Folded`], [`resolve_edge_edge`]).
#[derive(Clone, Copy, Debug)]
pub(super) struct HeldFace<T: geom_core::Real> {
    /// The face's datum at the point.
    pub datum: super::vtxfac::PierceDatum<T::Value>,
    /// The other operand, whose vertex touches the face.
    pub operand: Operand,
    /// Its touching vertex.
    pub vertex: crate::entity::VertexKey,
    /// The face.
    pub face: crate::entity::FaceKey,
    /// The face's solid's vertex at the point.
    pub partner: crate::entity::VertexKey,
}

impl<T: Decide> HeldFace<T> {
    /// Whether the face holds the common line `axis`, read off the
    /// line's own bound (`reach`) as the touch reads its partners
    /// (`PierceDatum::side`): a decided zero holds it, a definite side
    /// does not, and a reading within the band refuses typed. A curved
    /// face holding the line refuses as a partner along it does
    /// (`PierceDatum::curved_along`), so a face that holds a line is a
    /// plane.
    fn holds(
        &self,
        axis: Vec3<T>,
        reach: BoundSupport<T>,
        band: Band,
    ) -> Result<bool, BooleanError> {
        let on = self.datum.holds_line(axis, reach, band)?;
        match self.datum.curved_along(on) {
            Some(how) => Err(self.along(how)),
            None => Ok(on),
        }
    }

    /// The refusal of a touch whose vertex is read again by its pair
    /// while the pair's own vertex touches a face of the touching
    /// solid's: two solids each holding the line in a face the other's
    /// vertex touches cross along it, and each touch's reading of the
    /// other's material is blind to the other touch.
    const fn read_twice(&self) -> BooleanError {
        BooleanError::VertexReadTwice {
            operand: self.operand,
            vertex: self.vertex,
            reads: [
                super::SectorRead::Pierce(self.face),
                super::SectorRead::Pair(self.partner),
            ],
            in_band: None,
        }
    }

    /// The refusal of a line on the face whose reading `along` names.
    const fn along(&self, along: super::AlongFace) -> BooleanError {
        BooleanError::PartnerAlongFace {
            operand: self.operand,
            vertex: self.vertex,
            face: self.face,
            partner: self.partner,
            along,
        }
    }
}

/// **Whether both edges of an edge-edge event stay on the result's
/// boundary.** An edge does where the op keeps both of its flanks, or keeps
/// one, the other solid's boundary crossing it there. `inside` is each
/// edge's two flanks in the other solid's material about the line, A's then
/// B's.
fn edges_survive(op: BooleanOp, inside: FlankRead) -> bool {
    Operand::BOTH
        .into_iter()
        .zip(inside)
        .all(|(operand, flanks)| flanks.into_iter().any(|i| kept_by(op, operand, i)))
}

/// **How the sectors of one vertex of a solid's hold a line**, the ray
/// `axis` from the point: each of its edges on the line by the two sectors it
/// bounds, and each plane face by the sector it runs inside, or by the two
/// that a bisector on it parts. A curved face holding the line inside it is
/// left out whole, as a wedge's own cone leaves it ([`Folded`]). What is left
/// closes about the line.
///
/// # Errors
///
/// A sector's reading in band, where no other decides that it does not hold
/// the line.
fn line_sheets<T: Decide>(
    secs: &[BoolSector<T>],
    (axis, reach): Rep<T>,
    arm: geom_core::Lever<T>,
    band: Band,
) -> Result<Vec<super::sectors::LineSheet>, BooleanError> {
    use super::sectors::{LineSheet, every_holds, face_holds_ray};
    let mut sheets = Vec::new();
    for (i, s) in secs.iter().enumerate() {
        let along = |dir| parallel_same_as(dir, axis, arm.min(s.arm), RAY_COLLINEAR, band);
        let datum = plane_datum(s);
        let (start, end) = (along(s.start)?, along(s.end)?);
        if start && (s.start_edge() || datum.is_some()) {
            sheets.push(LineSheet::Start(i));
        }
        if end && (s.end_edge() || datum.is_some()) {
            sheets.push(LineSheet::End(i));
        }
        let Some(datum) = datum.filter(|_| !start && !end) else {
            continue;
        };
        if every_holds([&|| datum.holds_line(axis, reach, band), &|| {
            face_holds_ray(s, (axis, reach), band)
        }])? {
            sheets.push(LineSheet::Across(i));
        }
    }
    Ok(sheets)
}

/// The datum of a sector's plane face, `None` for a curved one: read as a
/// held face's is (`vtxfac::PierceDatum::side`).
fn plane_datum<T: Decide>(sector: &BoolSector<T>) -> Option<super::vtxfac::PierceDatum<T::Value>> {
    (sector.bend.shape() == FaceShape::Plane).then(|| super::vtxfac::PierceDatum {
        normal: sector.tangent().projected(),
        bend: sector.bend.projected(),
        lever: super::sectors::PierceLever::Everywhere(super::sectors::NO_CURVATURE()),
    })
}

/// **A plane face of a solid's own vertex holding the line beside its
/// edge**, which [`recl_edges`] folds into that edge's wedge: the face's
/// half-turn about the line ([`Wedge`]: a bisector's, whose two sectors
/// are the face's halves) and its datum, read as a held face's is
/// ([`HeldFace`], `vtxfac::PierceDatum::side`).
#[derive(Clone, Copy, Debug)]
pub(super) struct Folded<T: geom_core::Real> {
    wedge: Wedge,
    datum: super::vtxfac::PierceDatum<T::Value>,
}

impl<T: Decide> Folded<T> {
    /// The face of the half-turn wedge `w` (no edge's), where it lies on
    /// a plane; `None` for a curved face.
    fn of(secs: &[BoolSector<T>], w: Wedge) -> Option<Self> {
        plane_datum(&secs[w.flankers[0]]).map(|datum| Self { wedge: w, datum })
    }
}

/// **What a sector of a solid's line cone is read from**
/// ([`resolve_edge_edge`]): one of its sectors at a vertex of its at the
/// point (a flank, or a half of a face holding the line), or a face its
/// vertex lies on that the other solid's vertex touches, whose whole plane
/// it is.
#[derive(Clone, Copy)]
enum Sheet<'a, T: geom_core::Real> {
    Sector(&'a BoolSector<T>),
    Held(HeldFace<T>),
}

/// A bound with no extent refuses by name. An apex ruling bounds only an
/// apex's sectors, which `BoolSector::plane` refuses by name before its reach
/// is read, so today only a cut whose far side the walk could not bound
/// reaches here.
fn unreached(why: crate::bound_side::NoReach) -> BooleanError {
    BooleanError::ClassificationInvariant { what: why.what() }
}

/// A vertex's sectors and those that hold the line, its point, and whether it
/// is the pair's own.
type VertexAt<'a, 'b, T> = (
    &'a [BoolSector<T>],
    &'b [super::sectors::LineSheet],
    (geom_core::Point3<T>, bool),
);

/// The common line of an edge-edge event ([`common_line`]), and the two
/// vertices, A's and B's, that it is read at.
struct LineAt<T: geom_core::Real> {
    points: [geom_core::Point3<T>; 2],
    /// The operand, 0 or 1, whose vertex the line leaves.
    of: usize,
    axis: Rep<T>,
}

impl<T: crate::props::AtRestPolicy> LineAt<T> {
    /// A solid's line cone, of operand `slot`, read about the other's point,
    /// and what each of its sectors is read from: a flank's or a face's
    /// sector, of the vertices `sheets` names, or the held face's whole plane,
    /// last.
    fn cone<'a>(
        &self,
        slot: usize,
        sheets: &[VertexAt<'a, '_, T>],
        held: Option<HeldFace<T>>,
    ) -> Result<LineCone<'a, T>, BooleanError> {
        use super::sectors::LineSheet;
        let (mut from, mut fans) = (Vec::new(), Vec::new());
        for &(secs, sheets, (at, own)) in sheets {
            // A fan of a cone's rulings is no half-plane: the line cone has
            // no arm for it, and refuses by name (`BoolSector::plane`).
            for &sheet in sheets {
                let (LineSheet::Start(i) | LineSheet::End(i) | LineSheet::Across(i)) = sheet;
                secs[i].plane(Operand::BOTH[slot])?;
            }
            // The line leaves its own solid's vertex, and parts a face of
            // another vertex about that vertex.
            let (axis, reach) = self.axis;
            let line = crate::link::Dir::of_bound(axis, reach).map_err(unreached)?;
            let line = if own && slot == self.of {
                line
            } else {
                line.moved(self.points[self.of], at)
            };
            for (i, fan) in super::sectors::line_fans(secs, sheets, at, line).map_err(unreached)? {
                from.push(Sheet::Sector(&secs[i]));
                fans.push(geom_core::scalar_map::MapScalar::projected(&fan));
            }
        }
        from.extend(held.map(Sheet::Held));
        // Read on the value channel, where a held face's datum is.
        let cone = crate::link::Cone::gathered(
            self.points[1 - slot].map(geom_core::Real::without_tangent),
            fans,
            held.map(|face| face.datum.normal.vec()),
        )
        .map_err(|_| BooleanError::ClassificationInvariant {
            what: "a solid's line cone holds no face",
        })?;
        Ok((cone, from))
    }
}

/// **How a solid of an operand is read about the line**
/// ([`EdgeEdge::touch`]).
enum Solid<'a, T: geom_core::Real> {
    /// Its line cone.
    Cone(LineCone<'a, T>),
    /// The one face that holds the line inside it, its material behind it: a
    /// cone of one plane has no ray to read a direction from.
    Behind(HeldFace<T>),
}

/// **What of an operand stands at a vertex pair's point beside the pair's own
/// vertex**: the sectors of its other vertices there, and the operand as the
/// op was given it. The reduction's clone holds every shell under one solid,
/// and its faces keep their keys, so the operand says which solid each is of.
#[derive(Clone, Copy, Debug)]
pub(super) struct Beside<'a, T: geom_core::Real> {
    pub(super) operand: &'a Body<T>,
    pub(super) sectors: &'a [&'a [BoolSector<T>]],
}

impl<'a, T: geom_core::Real> Beside<'a, T> {
    /// Operands A's then B's, `sectors` their other vertices'.
    pub(super) fn of(
        operands: [&'a Body<T>; 2],
        sectors: &'a [Vec<&'a [BoolSector<T>]>; 2],
    ) -> [Self; 2] {
        [0, 1].map(|slot| Self {
            operand: operands[slot],
            sectors: &sectors[slot],
        })
    }
}

/// Two operands with no vertex at the point but the pair's own.
#[cfg(test)]
pub(super) fn alone<'a, T: geom_core::Real>(operands: [&'a Body<T>; 2]) -> [Beside<'a, T>; 2] {
    operands.map(|operand| Beside {
        operand,
        sectors: &[],
    })
}

/// The sectors of one vertex about the line, and how those that hold it do
/// ([`line_sheets`]).
struct VertexSheets<'a, T: geom_core::Real> {
    sectors: std::borrow::Cow<'a, [BoolSector<T>]>,
    sheets: Vec<super::sectors::LineSheet>,
    /// Whether the vertex is the pair's own.
    own: bool,
}

/// A solid's sheets about the line: those of its vertices at the point, and
/// its held face.
type SolidSheets<'a, T> = (Vec<&'a VertexSheets<'a, T>>, Option<HeldFace<T>>);

/// A solid's line cone ([`resolve_edge_edge`]), and what each of its sectors
/// is read from.
type LineCone<'a, T> = (
    crate::link::Cone<
        <T as geom_core::Real>::Value,
        crate::link::Dir<<T as geom_core::Real>::Value>,
    >,
    Vec<Sheet<'a, T>>,
);

/// **A wedge of one solid's material about a common line**
/// ([`resolve_edge_edge`]): its two flankers `[before, after]`, the first's
/// end bound and the second's start bound its flanks.
#[derive(Clone, Copy, Debug)]
pub(super) struct Wedge {
    /// The flankers.
    flankers: [usize; 2],
    /// Whether `before`'s start bound, on the line, is a real edge.
    edge: bool,
}

impl Wedge {
    /// The wedge a bound on the line bounds, `start_holder` the sector
    /// it starts: a real edge's, between the sectors either side of it;
    /// a subdivision bisector's, the half-turn of the face it parts (a
    /// bisector bounds no face, so its two sectors are one of the face's).
    pub(super) fn at_bound<T: geom_core::Real>(
        secs: &[BoolSector<T>],
        start_holder: usize,
    ) -> Self {
        Self {
            flankers: [start_holder, (start_holder + 1) % secs.len()],
            edge: secs[start_holder].start_edge(),
        }
    }

    /// The half-turn of the face whose sector `idx` the line runs
    /// inside, flanked by that sector's own two bounds.
    const fn in_sector(idx: usize) -> Self {
        Self {
            flankers: [idx, idx],
            edge: false,
        }
    }
}

/// A wedge's two flanks: each flanker's bound off the line.
fn wedge_flanks<T: geom_core::Real>(secs: &[BoolSector<T>], w: Wedge) -> FlankPair<T> {
    let [before, after] = w.flankers;
    [
        (before, (secs[before].end, secs[before].end_reach)),
        (after, (secs[after].start, secs[after].start_reach)),
    ]
}

/// **The common line two wedges meet along**, with the reach behind it:
/// an edge's start bound, A's where both are edges — `sector_shape`'s
/// unit direction of a chord its arm rung decided long, so the axis as
/// it stands — else `fallback`. With it, the operand's slot (A's 0, B's 1)
/// whose vertex it leaves and its reach is read from.
/// Two wedges neither of which is an edge's, with no fallback, have no
/// line to meet along: no caller passes them.
fn common_line<T: geom_core::Real>(
    a_sectors: &[BoolSector<T>],
    b_sectors: &[BoolSector<T>],
    aw: Wedge,
    bw: Wedge,
    fallback: Option<(usize, Rep<T>)>,
) -> Result<(usize, Rep<T>), BooleanError> {
    let bound = |s: &BoolSector<T>| (s.start, s.start_reach);
    match (aw.edge, bw.edge, fallback) {
        (true, _, _) => Ok((0, bound(&a_sectors[aw.flankers[0]]))),
        (false, true, _) => Ok((1, bound(&b_sectors[bw.flankers[0]]))),
        (false, false, Some(line)) => Ok(line),
        (false, false, None) => Err(BooleanError::ClassificationInvariant {
            what: "an edge-edge site's common line is an edge of neither solid",
        }),
    }
}

/// **The line's own refusal for a cone's unread reading**, where it is
/// not a margin a coincidence names ([`resolve_edge_edge`]): a held
/// face's side the cone decided against, that contradiction; no
/// reference that any band gives ([`crate::link::Unread::NoReference`]),
/// that limit; and where no gate's margin refused (a reference a tighter
/// band may give, an unplaced crossing), the line's faces too close to
/// place it. `None` where the cause escalated on a margin, which the
/// caller names as a coincidence.
fn line_unread_of<T: Decide>(
    cause: &crate::link::Unread<T>,
    escalated: bool,
) -> Option<super::LineUnread> {
    use super::LineUnread;
    use crate::link::Unread;
    match cause {
        _ if cause.contradicted() => Some(LineUnread::Contradicted),
        // No reference no band gives: a limit, not a sliver.
        Unread::NoReference => Some(LineUnread::NoReference),
        // A reference a tighter band may give: the faces too close.
        Unread::ReferenceInBand => Some(LineUnread::Unplaced),
        _ if escalated => None,
        _ => Some(LineUnread::Unplaced),
    }
}

/// **A solid's sectors at a shared line, each flank whose edge the glue's
/// record puts on a face of the other solid laid in its own face**
/// ([`resolve_edge_edge`]): borrowed where no flank of `wedges` is.
///
/// The edge lies on its own face, and the record says that what its
/// tangent stands off the shared surface is no side: a curve fitted within
/// ε of a face may leave it at a slope of ε over one span of the fit, and
/// its reach is many spans long. So the site reads the tangent's part in the
/// face's plane, over the same reach, wherever it reads the flank: as the
/// direction it orders, and as the bound of its own solid's half-plane.
///
/// The faces about the line are half-planes of it, so the tangent's error
/// within the plane matters only where it could turn the flank across the
/// line `axis`. That error is not measured, and is taken to be no more than
/// the one that is dropped. Where the flank does not stand clear of the line
/// by it, the refusal is `unclear`'s. A flank of an apex's sector is laid in
/// no plane, and refuses by name (`BoolSector::plane`, `operand` the
/// sectors').
fn laid_in_faces<'a, T: Decide>(
    (operand, sectors): (Operand, &'a [BoolSector<T>]),
    wedges: &[Wedge],
    axis: Vec3<T>,
    band: Band,
    unclear: impl Fn() -> BooleanError,
) -> Result<std::borrow::Cow<'a, [BoolSector<T>]>, BooleanError> {
    use super::sectors::Which;
    let mut laid = std::borrow::Cow::Borrowed(sectors);
    for &Wedge { flankers, .. } in wedges {
        for (i, which) in flankers.into_iter().zip([Which::End, Which::Start]) {
            let s = &sectors[i];
            if !s.recorded(which) {
                continue;
            }
            let (dir, reach) = match which {
                Which::Start => (s.start, s.start_reach),
                Which::End => (s.end, s.end_reach),
            };
            let m = s.plane(operand)?.vec();
            let ray = geom_core::UnitVec3::along(dir).get();
            let off = ray.dot(m);
            let along = ray - m * off;
            let across = m.cross(axis).normalize();
            geom_core::k_stats::decide_positive(
                super::BooleanSiteRead::RecordedEdgeClear,
                geom_core::Margin::levered(along.dot(across).abs() - off.abs(), reach.lever()),
                band,
            )
            .map_err(|_| unclear())?;
            let along = geom_core::UnitVec3::along(along).get();
            let reach = match reach {
                BoundSupport::Chord { base, far } => BoundSupport::Chord {
                    base,
                    far: base + along * (far - base).norm(),
                },
                reach => reach,
            };
            let s = &mut laid.to_mut()[i];
            match which {
                Which::Start => (s.start, s.start_reach) = (along, reach),
                Which::End => (s.end, s.end_reach) = (along, reach),
            }
        }
    }
    Ok(laid)
}

/// Edge-edge coincidence — the DERIVED membership rule (subsumes TOG's
/// angular sort and its Table I ties): around the common line, each
/// solid's material is the region its faces holding the line bound. A
/// germ exists iff EXACTLY ONE of A's two flanking representatives (the
/// noncoplanar bound of each flanking sector) lies in B's material —
/// with a representative lying ON a B face resolved by the coincidence
/// lump: overlapping-coplanar (inside that face's half-plane) ⇒ the
/// Eq. 15.3 lump of a pair the glue door glued decides (In ⇒ inside), and
/// an unglued pair refuses on the representative's own reading
/// ([`require_same`]); touching (on its plane outside it) ⇒ outside. The symmetric B-vs-A evaluation must agree (checked;
/// disagreement is a typed invariant failure). For all-pairwise-coplanar
/// configurations every membership resolves by lump and the rule
/// reproduces Table I's verdicts; for generic (tie-free) configurations
/// "exactly one inside" IS the mixed angular order.
///
/// Each solid's material about the line is read through one cone of it,
/// its line cone ([`super::sectors::line_fans`],
/// [`crate::link::Cone::reads_tied`]): its wedge's flanks, each the
/// half-plane its sector spans about the line, and each plane face of
/// its own holding the line beside the wedge — a face among its vertex's
/// own sectors (`faces`, [`Folded`]), its plane's two halves; or a face
/// its vertex lies on, which the other solid's vertex touches
/// ([`HeldFace`]), its whole plane. Each is handed the representative's
/// side of its face by the one bound-side reading, over the distance
/// between its vertex and that face's apex,
/// with its descent ([`sheet_side`], the held face's
/// `vtxfac::PierceDatum::side`), as the edge-sector site reads a flanker
/// ([`flank_read`]); the cone reads parity over it, and a representative
/// on one face's interior by the side it was handed. A face is read only
/// where it holds the line to a decided zero; a line within the band of
/// it refuses typed. A representative the cone reads on one face, riding
/// it to the orders read or its side there unresolved, is the
/// coincidence lump's; on two, or on a bound, it runs along the line or the other
/// solid touches itself there ([`super::LineUnread::Along`]). A reading
/// that refuses refuses by its cause ([`crate::link::Unread`]): the
/// representative on a flank's plane, where in it in band, the
/// membership tie between the two flanks ([`super::Coincide::FlankSense`]); its
/// side of a face's plane in band, that side ([`super::Coincide::SectorSide`]);
/// the parity arc in band, the sectors' coincidence; and where no gate's
/// margin refused (no reference to read by, an arc's crossing left
/// unplaced), the faces about the line too close to place it
/// ([`super::LineUnread::Unplaced`]).
///
/// **Whether the two edges touch in the result ([`EdgeEdge::touch`]) is read
/// off the whole of each solid about the line**: one more line cone, of every
/// sector that holds the line at any of the solid's vertices at the point
/// ([`line_sheets`]: the pair's own, then `beside`), and its held face. Both
/// ends of a touch read it, and the vertices of one end need not be split as
/// the other's are. An operand of several solids has a cone for each, and a
/// flank is inside it where it is inside any: they can overlap, and the
/// parity of one cone would read what two hold as held by none.
///
/// **The germ is read at the vertex alone.** It cuts this vertex's own
/// boundary, and what crosses the solid at another of its vertices is that
/// vertex's pair to cut. A wedge that crosses this one and a face at another
/// vertex has a germ with each, at its own pair; one cone of both would read
/// two crossings along one line, and refuse
/// ([`BooleanError::CrossingsAlongAContactLine`]).
///
/// In a solid's whole cone a flank inside two sheets runs where the solid rests on
/// itself, face to face, and has its material on both sides: it is inside.
#[allow(clippy::too_many_arguments)]
pub(super) fn resolve_edge_edge<T: crate::props::AtRestPolicy>(
    a_sectors: &[BoolSector<T>],
    b_sectors: &[BoolSector<T>],
    a_body: &Body<T>,
    b_body: &Body<T>,
    op: BooleanOp,
    declared: &super::GluedPairs<T>,
    band: Band,
    held: [Option<HeldFace<T>>; 2],
    faces: [&[Folded<T>]; 2],
    beside: [Beside<'_, T>; 2],
    aw: Wedge,
    bw: Wedge,
    fallback: Option<(usize, Rep<T>)>,
) -> Result<EdgeEdge, BooleanError> {
    use super::sectors::LineSheet;
    use crate::link::Material;
    use std::collections::BTreeMap;
    let (line_of, (axis, axis_reach)) = common_line(a_sectors, b_sectors, aw, bw, fallback)?;
    // Each solid's face holding the line, A's then B's.
    let mut holding = [None; 2];
    for (slot, face) in holding.iter_mut().zip(held) {
        if let Some(face) = face
            && face.holds(axis, axis_reach, band)?
        {
            *slot = Some(face);
        }
    }
    // Each solid holding the line in a face the other's vertex touches:
    // the two cross along the line, and each touch's reading of the
    // other's material is blind to the other touch.
    if let [Some(face), Some(_)] = holding {
        return Err(face.read_twice());
    }
    // Each solid's sectors, their recorded bounds laid in their faces:
    // every reading below is of these.
    let wedges_of = |w: Wedge, faces: &[Folded<T>]| {
        core::iter::once(w)
            .chain(faces.iter().map(|face| face.wedge))
            .collect::<Vec<_>>()
    };
    let vertices = || {
        [(a_body, a_sectors), (b_body, b_sectors)]
            .map(|(body, secs)| proven(&body.half_edges, secs[0].he, EntityId::HalfEdge).start)
    };
    let unread = |why| {
        let [a_vertex, b_vertex] = vertices();
        BooleanError::LineMaterialUnread {
            a_vertex,
            b_vertex,
            why,
        }
    };
    let unclear = || unread(super::LineUnread::EdgeByLine);
    let laid = [
        laid_in_faces(
            (Operand::A, a_sectors),
            &wedges_of(aw, faces[0]),
            axis,
            band,
            unclear,
        )?,
        laid_in_faces(
            (Operand::B, b_sectors),
            &wedges_of(bw, faces[1]),
            axis,
            band,
            unclear,
        )?,
    ];
    let [a_sectors, b_sectors] = [&*laid[0], &*laid[1]];
    // Every vertex's sheets, where the touch reads them, laid so too: held
    // here for the cones that borrow them.
    let whole_sheets = std::cell::OnceCell::<[Vec<VertexSheets<'_, T>>; 2]>::new();
    let ([fa_s, _], [fb_s, _]) = (aw.flankers, bw.flankers);
    let arm = a_sectors[fa_s].arm.min(b_sectors[fb_s].arm);
    let secs_of = |slot: usize| if slot == 0 { a_sectors } else { b_sectors };
    let body_of = |slot: usize| if slot == 0 { a_body } else { b_body };
    let operand_of = |slot: usize| Operand::BOTH[slot];
    let wedges = [aw, bw];
    let a_fl = wedge_flanks(a_sectors, aw);
    let b_fl = wedge_flanks(b_sectors, bw);
    for slot in 0..2 {
        let bounds = wedge_flanks(secs_of(slot), wedges[slot]).map(|(_, rep)| rep);
        // A face of a solid's holding the line beside its wedge lies to
        // one side of it, read off the wedge's own bounds as the touch
        // reads its partners' (`vtxfac::PierceDatum::side`).
        let to_one_side = |datum: super::vtxfac::PierceDatum<T::Value>| match bounds
            .map(|(dir, reach)| datum.side(dir, reach, crate::link::metric::Reading::plain(band)))
        {
            [Ok(SideCode::In), Ok(SideCode::In)] | [Ok(SideCode::Out), Ok(SideCode::Out)] => Ok(()),
            [Err(e), _] | [_, Err(e)] => Err(e),
            _ => Err(BooleanError::ClassificationInvariant {
                what: "a solid's wedge about a line lies across or on its own face holding the line",
            }),
        };
        if let Some(face) = holding[slot] {
            to_one_side(face.datum)?;
        }
        for face in faces[slot] {
            to_one_side(face.datum)?;
        }
        // Two faces of one solid holding one line through its vertex lie
        // in one plane (the line and the vertex's wedge fix it): with
        // opposite normals the solid touches itself face to face across
        // the line, and with one normal they are one face left unmerged.
        // Neither is a solid the door admits, and a held face's partner
        // with a face on it refuses first (`AlongFace::FaceOnFace`).
        if faces[slot].len() + usize::from(holding[slot].is_some()) > 1 {
            return Err(BooleanError::ClassificationInvariant {
                what: "two faces of one solid hold one line through its vertex",
            });
        }
    }
    let point_of = |slot: usize| corner_of(body_of(slot), &secs_of(slot)[wedges[slot].flankers[0]]);
    let points = [point_of(0), point_of(1)];
    let sheets_of = |w: Wedge| match w.flankers {
        [i, j] if i == j => vec![LineSheet::Across(i)],
        [i, j] => vec![LineSheet::Start(i), LineSheet::End(j)],
    };
    let line = LineAt {
        points,
        of: line_of,
        axis: (axis, axis_reach),
    };
    let own_sheets = [0, 1].map(|slot| {
        let folded = faces[slot].iter().map(|face| face.wedge);
        core::iter::once(wedges[slot])
            .chain(folded)
            .flat_map(sheets_of)
            .collect::<Vec<_>>()
    });
    let mut cones = Vec::with_capacity(2);
    for (slot, sheets) in own_sheets.iter().enumerate() {
        let own = [(secs_of(slot), &sheets[..], (points[slot], true))];
        cones.push(line.cone(slot, &own, holding[slot])?);
    }
    // A representative on the other solid's face `other_sec`, inside it:
    // overlapping coplanar flanks, the glue door's record's to lump, or
    // refused on `on`, what put the representative there.
    let coplanar = |own: usize,
                    own_idx: usize,
                    other_sec: &BoolSector<T>,
                    on: super::CornerOn|
     -> Result<bool, BooleanError> {
        let other = 1 - own;
        let own_sec = &secs_of(own)[own_idx];
        let (own_body, other_body) = (body_of(own), body_of(other));
        let (own_op, other_op) = (operand_of(own), operand_of(other));
        // Declared-`Tangent` flanking pairs (distinct carriers touching
        // along the on-edge): the membership verdict is the second-order
        // descent — which side the OWN sector's carrier curves to
        // relative to the other face's material — not carrier identity
        // (whose Same± question is ill-posed across distinct carriers).
        let class = declared.class_of(own_op, own_sec.face, other_op, other_sec.face);
        let read = declared.declared_read(&[(own_op, own_sec.face, other_op, other_sec.face)]);
        let site = || {
            own_body.half_edge_start_point(own_sec.he).ok_or(
                BooleanError::ClassificationInvariant {
                    what: "edge-edge site lost its point",
                },
            )
        };
        let lump = if class == Some(crate::contact::GlueClass::Junction) {
            // A junction lumps on its certificate: outside the other
            // operand wherever the site is on the rim
            // ([`super::sectors::junction_lump`]).
            super::sectors::junction_lump(
                declared
                    .junction(own_op, own_sec.face, other_op, other_sec.face)
                    .and_then(super::JunctionCert::rim),
                site()?,
                (other_body, other_sec.face),
                own_op,
                own_sec.face,
                own_body.proven_face(own_sec.face).expect_described().kind(),
                read,
                band,
            )?
        } else if class == Some(crate::contact::GlueClass::Tangent) {
            let s_own = own_body
                .proven_face(own_sec.face)
                .expect_described()
                .clone();
            let s_other = other_body
                .proven_face(other_sec.face)
                .expect_described()
                .clone();
            let p = site()?;
            let reach = declared.reach_of(own_op, own_sec.face, other_op, other_sec.face)?;
            let second = super::sectors::SecondArm::of(
                declared.shared_run(own_op, own_sec.face, other_op, other_sec.face),
                read,
            );
            super::sectors::tangent_lump(
                &s_own,
                &s_other,
                reach,
                other_sec.plane(other_op)?,
                own_sec.plane(own_op)?,
                p,
                op,
                own_op,
                own_sec.face,
                (own_sec.reached_bounds(), second),
                arm,
                declared.tangent_locus(own_op, own_sec.face, other_op, other_sec.face),
                declared.cover(own_op, own_sec.face, other_op, other_sec.face),
                read,
                band,
            )?
        } else {
            let rel = require_same(
                own_body, own_op, own_sec, other_body, other_op, other_sec, declared, on, band,
            )?;
            eq15_3_lump(op, own_op, rel)
        };
        Ok(lump == SideCode::In)
    };
    // A representative on the other solid's face `sheet`'s plane, where in
    // it in band: whether the two flanks overlap or only touch. No
    // declaration the door verifies settles it: two planar flanks are
    // conformal, and its screen refuses `Tangent` there, while `Rest`
    // changes nothing here; a curved flank goes on, on either sense, to a
    // face pair the Boolean cannot yet meet.
    let flanks_of = |own: usize, own_idx: usize, sheet: &BoolSector<T>| {
        let other = 1 - own;
        let (own_face, other_face) = (secs_of(own)[own_idx].face, sheet.face);
        let planar = [(body_of(own), own_face), (body_of(other), other_face)]
            .iter()
            .all(|&(body, face)| {
                FaceShape::of_kind(body.proven_face(face).expect_described().kind())
                    == FaceShape::Plane
            });
        let flanks = if planar {
            Flanks::Plane
        } else {
            Flanks::Curved
        };
        let read =
            declared.declared_read(&[(operand_of(own), own_face, operand_of(other), other_face)]);
        (flanks, read)
    };
    // Membership of one flanker's representative in the other solid's
    // material, read through its line cone: of its own vertex, or `whole`.
    let membership = |((cone, from), whole): (&LineCone<'_, T>, bool),
                      own_is_a: bool,
                      own_idx: usize,
                      which: super::sectors::Which,
                      (dir, reach): Rep<T>|
     -> Result<bool, BooleanError> {
        let (own, other) = if own_is_a { (0, 1) } else { (1, 0) };
        // The representative's side of every face of the cone, read
        // through the one bound-side reading over the distance between its
        // vertex and the face's, as the cone reads it:
        // a sheet's face as the edge-sector site reads a flanker
        // against its reference, the held face as the touch reads it.
        let mut given = Vec::with_capacity(from.len());
        let mut departed = Vec::new();
        let mut on = vec![None; from.len()];
        // The sheets whose glued touch does not decide the bound: crossed
        // by the cone's parity as every sheet is, never its reference.
        let mut abstained = Vec::new();
        for (k, sheet) in from.iter().enumerate() {
            let rd = cone.given_reading(k, band);
            let side = match sheet {
                Sheet::Sector(sheet) => {
                    let own_sec = &secs_of(own)[own_idx];
                    // The one rule past first order, across a glued
                    // touch where there is one
                    // ([`super::sectors::touch_or_departure`]).
                    let touch = declared.touch(
                        operand_of(own),
                        own_sec.face,
                        operand_of(other),
                        sheet.face,
                    );
                    let departure = match super::sectors::touch_or_departure(
                        own_sec, which, sheet, touch, band,
                    )? {
                        super::sectors::Departed::Touch(read) => Some(read.code),
                        super::sectors::Departed::Recorded => {
                            on[k] = Some(super::sectors::SheetRead::Recorded);
                            given.push((k, Sign::Zero));
                            continue;
                        }
                        super::sectors::Departed::Curve(departure) => departure,
                        // The glued touch does not decide the bound: the
                        // sheet is handed nothing and is no parity
                        // reference, and the cells beside the bound decide
                        // it.
                        super::sectors::Departed::Abstains => {
                            abstained.push(k);
                            continue;
                        }
                    };
                    match departure {
                        Some(code) if code != SideCode::On => {
                            departed.push(k);
                            Some(code.plane_side())
                        }
                        _ => {
                            super::sectors::charge_clears(own_sec, which, sheet, rd)?;
                            let (side, read) = sheet_side((dir, reach), sheet, rd);
                            on[k] = read;
                            side
                        }
                    }
                }
                Sheet::Held(face) => face.datum.given(dir, reach, rd),
            };
            given.extend(side.map(|side| (k, side)));
        }
        if abstained.len() == from.len() {
            return Err(BooleanError::ClassificationInvariant {
                what: "every sheet of a line cone abstains on a flanker's bound: no cell of the \
                       other solid lies beside it",
            });
        }
        // The refusal a cone's unread reading carries: the representative
        // on a flank's plane, where in it in band, the two flanks' sense;
        // its side of a face's plane, that side; the parity arc, the
        // sectors' coincidence; the held face's side the cone decided
        // against, that contradiction; no reference that any band gives,
        // that limit; and where no gate's margin refused (a reference a
        // tighter band may give, an unplaced crossing), the line's faces
        // too close to place it.
        // The cone left the representative on, or in band of, a sheet
        // whose glued touch abstained: that touch does not decide the
        // bound, and no cell beside it did.
        let abstained_on = |k: usize, cause: Option<&crate::link::Unread<T::Value>>| {
            let Sheet::Sector(sheet) = from[k] else {
                unreachable!("only a sheet of the other solid's sectors abstains")
            };
            let (own_face, other_face) = (secs_of(own)[own_idx].face, sheet.face);
            let read = declared.declared_read(&[(
                operand_of(own),
                own_face,
                operand_of(other),
                other_face,
            )]);
            match cause.and_then(|cause| AskedReading::of_abstained(cause, band, read)) {
                Some(asked) => asked.raise(),
                None => BooleanError::ClassificationInvariant {
                    what: "a line cone read a representative on a sheet whose glued touch does \
                           not decide it, and no cell beside it decided it",
                },
            }
        };
        let unread_of = |cause: crate::link::Unread<T::Value>| {
            use crate::link::Unread;
            if let Some(k) = cause.sector().filter(|k| abstained.contains(k)) {
                return abstained_on(k, Some(&cause));
            }
            let sheet = cause.sector().map(|k| from[k]);
            if let Some(why) = line_unread_of(&cause, cause.in_band()) {
                return unread(why);
            }
            let flanks = match (&cause, sheet) {
                (Unread::Place { .. }, Some(Sheet::Sector(sheet))) => {
                    Some(flanks_of(own, own_idx, sheet))
                }
                _ => None,
            };
            // A zero the gate lets pass on a second reading names no margin:
            // the crossing is unplaced, as `line_unread_of` has it.
            AskedReading::of_line_cone(&cause, band, flanks)
                .map_or_else(|| unread(super::LineUnread::Unplaced), AskedReading::raise)
        };
        let at = crate::link::Dir::of_bound(
            dir.map(geom_core::Real::without_tangent),
            reach.projected(),
        )
        .map_err(unreached)?;
        match cone.reads_tied_departed(at, &given, (&departed, &abstained), band) {
            Ok(Material::On(k)) if abstained.contains(&k) => Err(abstained_on(k, None)),
            Ok(Material::In) => Ok(true),
            Ok(Material::Out) => Ok(false),
            // Inside two sheets, not on the line, which no flank is along:
            // the solid rests on itself there.
            Ok(Material::Boundary) if whole => Ok(true),
            Ok(Material::Boundary) => Err(unread(super::LineUnread::Along)),
            Ok(Material::On(k)) => match from[k] {
                // The representative's own reading of the face is what
                // put it there. A sheet its departure or that reading
                // decided off the face was given its nonzero side, and
                // the cone reads `On` only a sheet given Zero or given
                // nothing (`link::Cone::reads_given`: a given side the
                // cone agrees with, or a departure's, is that side; one
                // it decides against is `Unsettled::Contradicted`).
                Sheet::Sector(sheet) => match on[k] {
                    Some(read) => coplanar(own, own_idx, sheet, read.corner_on(band)),
                    None => Err(BooleanError::ClassificationInvariant {
                        what: "a line cone read a representative on a sheet its departure \
                               or its own reading decided it off",
                    }),
                },
                Sheet::Held(face) => Err(face.along(super::AlongFace::Flush)),
            },
            Err(cause) => Err(unread_of(cause)),
        }
    };
    let (end, start) = (super::sectors::Which::End, super::sectors::Which::Start);
    // Each wedge's two flanks' membership in the other's material, A's then
    // B's, `read` in the operand it is given.
    let read_flanks = |read: &dyn Fn(
        usize,
        bool,
        usize,
        super::sectors::Which,
        Rep<T>,
    ) -> Result<bool, BooleanError>|
     -> Result<FlankRead, BooleanError> {
        let of = |own_is_a: bool, fl: &FlankPair<T>| {
            let other = usize::from(own_is_a);
            Ok::<_, BooleanError>([
                read(other, own_is_a, fl[0].0, end, fl[0].1)?,
                read(other, own_is_a, fl[1].0, start, fl[1].1)?,
            ])
        };
        Ok([of(true, &a_fl)?, of(false, &b_fl)?])
    };
    let at_the_vertex = |other: usize, own_is_a, own_idx, which, rep| {
        membership((&cones[other], false), own_is_a, own_idx, which, rep)
    };
    let inside = read_flanks(&at_the_vertex)?;
    let [a_in, b_in] = inside;
    // Each solid's boundary about the line that crosses the other's
    // material: its wedge's flanks, and each face of its own folded in.
    // A held face bounds none of it that the other crosses: the other's
    // vertex only touches it, so its flanks lie on one side of the face.
    let crossings = |own_is_a: bool,
                     fl: FlankPair<T>,
                     inside: [bool; 2]|
     -> Result<Vec<Crossing<T>>, BooleanError> {
        let mut crossing = Vec::new();
        if inside[0] != inside[1] {
            crossing.push((fl, inside));
        }
        for face in faces[usize::from(!own_is_a)] {
            let fl = wedge_flanks(secs_of(usize::from(!own_is_a)), face.wedge);
            let rays = [
                at_the_vertex(usize::from(own_is_a), own_is_a, fl[0].0, end, fl[0].1)?,
                at_the_vertex(usize::from(own_is_a), own_is_a, fl[1].0, start, fl[1].1)?,
            ];
            if rays[0] != rays[1] {
                crossing.push((fl, rays));
            }
        }
        Ok(crossing)
    };
    let cross_a = crossings(true, a_fl, a_in)?;
    let cross_b = crossings(false, b_fl, b_in)?;
    if cross_a.len() > 1 || cross_b.len() > 1 {
        let [a_vertex, b_vertex] = vertices();
        return Err(BooleanError::CrossingsAlongAContactLine { a_vertex, b_vertex });
    }
    if cross_a.is_empty() != cross_b.is_empty() {
        return Err(BooleanError::ClassificationInvariant {
            what: "edge-edge membership disagreement between the two solids",
        });
    }
    // Whether the two edges touch in the result, by the whole of each solid
    // about the line. Two edges that are the germ's one are not asked.
    let touches = |germ: bool| -> Result<bool, BooleanError> {
        let one_edge = germ && [a_in, b_in].iter().all(|[before, after]| before != after);
        if !(aw.edge && bw.edge) || one_edge {
            return Ok(false);
        }
        let mut held = [Vec::new(), Vec::new()];
        for (slot, held) in held.iter_mut().enumerate() {
            let others = beside[slot].sectors.iter().copied();
            for (k, secs) in core::iter::once(secs_of(slot)).chain(others).enumerate() {
                let sheets = line_sheets(secs, line.axis, arm, band)?;
                if sheets.is_empty() {
                    continue;
                }
                let wedges: Vec<_> = sheets
                    .iter()
                    .filter_map(|sheet| match *sheet {
                        LineSheet::Start(i) => Some(Wedge::at_bound(secs, i)),
                        LineSheet::Across(i) => Some(Wedge::in_sector(i)),
                        LineSheet::End(_) => None,
                    })
                    .collect();
                let sectors =
                    laid_in_faces((operand_of(slot), secs), &wedges, axis, band, unclear)?;
                held.push(VertexSheets {
                    sectors,
                    sheets,
                    own: k == 0,
                });
            }
        }
        let held = whole_sheets.get_or_init(|| held);
        // Each operand's solids that hold the line, by its vertices' sectors
        // and its held face.
        let mut solids: [BTreeMap<_, SolidSheets<'_, T>>; 2] = Default::default();
        let mut more = false;
        for (slot, solids) in solids.iter_mut().enumerate() {
            let solid = |face| beside[slot].operand.solid_of_face(face);
            for at in &held[slot] {
                more |= !at.own || at.sheets.len() > own_sheets[slot].len();
                let of = solids.entry(solid(at.sectors[0].face)).or_default();
                of.0.push(at);
            }
            if let Some(face) = holding[slot] {
                solids.entry(solid(face.face)).or_default().1 = Some(face);
            }
            more |= solids.len() > 1;
        }
        // Where the pair's own wedges and faces are all of it, they are read.
        if !more {
            return Ok(edges_survive(op, inside));
        }
        let mut whole = [Vec::new(), Vec::new()];
        for (slot, read) in whole.iter_mut().enumerate() {
            for (sheets, held) in solids[slot].values() {
                read.push(match held {
                    Some(face) if sheets.is_empty() => Solid::Behind(*face),
                    _ => {
                        let sheets: Vec<_> = sheets
                            .iter()
                            .map(|at| {
                                let point = corner_of(body_of(slot), &at.sectors[0]);
                                (&*at.sectors, &at.sheets[..], (point, at.own))
                            })
                            .collect();
                        Solid::Cone(line.cone(slot, &sheets, *held)?)
                    }
                });
            }
        }
        let inside = read_flanks(&|other, own_is_a, own_idx, which, (dir, reach)| {
            super::sectors::any_holds(whole[other].iter().map(|solid| {
                || match solid {
                    Solid::Cone(cone) => {
                        membership((cone, true), own_is_a, own_idx, which, (dir, reach))
                    }
                    Solid::Behind(face) => {
                        let rd = crate::link::metric::Reading::plain(band);
                        match face.datum.side(dir, reach, rd)? {
                            SideCode::In => Ok(true),
                            SideCode::Out => Ok(false),
                            SideCode::On => Err(face.along(super::AlongFace::Flush)),
                        }
                    }
                }
            }))
        })?;
        Ok(edges_survive(op, inside))
    };
    if cross_a.is_empty() {
        return Ok(EdgeEdge {
            germ: None,
            inside,
            touch: touches(false)?,
        });
    }
    // The one fold rule per solid, on that solid's own membership keys:
    // the common edge joins the run `fold_on_bound` names, so the
    // crossing is recorded on the flanker `crossing_flank` picks, with
    // the edge read On at its bound — `mark_germ` then folds it. The two
    // solids decide apart, so the record is the pair of their two
    // flankers whether or not `pair_search` met that pair (two coplanar
    // flankers touching along the edge are never a record of their own).
    let pick = |fl: &[(usize, Rep<T>); 2], inside: [bool; 2]| {
        let (before, after) = (side_of(inside[0]), side_of(inside[1]));
        match crossing_flank(before, after) {
            Some(Flank::Before) => Ok((fl[0].0, (SideCode::On, before))),
            Some(Flank::After) => Ok((fl[1].0, (after, SideCode::On))),
            None => Err(BooleanError::ClassificationInvariant {
                what: "an edge-edge germ whose flankers read one side",
            }),
        }
    };
    let (a, sa) = pick(&cross_a[0].0, cross_a[0].1)?;
    let (b, sb) = pick(&cross_b[0].0, cross_b[0].1)?;
    let germ = PairRecord {
        a,
        b,
        sa,
        sb,
        intersect: true,
        coincident: None,
        ray: None,
        unplaced: None,
        silent: [false; 2],
    };
    Ok(EdgeEdge {
        germ: Some(germ),
        inside,
        touch: touches(true)?,
    })
}

/// **Which flanker an edge-sector crossing is recorded on**
/// ([`resolve_edge_sector`]), from the two flankers' keys against the
/// reference face, `Before`'s then `After`'s, and `lumps_in` for a
/// flanker keyed `On` (on the face): whether it lies in the reference's
/// material as it lumps. A crossing is exactly one flanker inside, TOG's
/// Table II, its `Rule` cells Table III's lump. Beside a flanker on the
/// face it is recorded on the other flanker, the on-flanker lumping whole
/// with the face; else on the one fold rule's
/// ([`super::sectors::crossing_flank`]). Both on the face to every order
/// read is no crossing: the edge lies in it with both its faces. Returns
/// the flanker, and whether the other one is on the face.
fn edge_sector_crossing(
    keys: [FlankKey; 2],
    lumps_in: impl FnOnce(Flank, super::sectors::BoundTie) -> Result<bool, BooleanError>,
) -> Result<Option<(Flank, bool)>, BooleanError> {
    let (on, tie, other) = match keys {
        [FlankKey::On(_), FlankKey::On(_)] => return Ok(None),
        [FlankKey::On(tie), other] => (Flank::Before, tie, other.code()),
        [other, FlankKey::On(tie)] => (Flank::After, tie, other.code()),
        [before, after] => {
            return Ok(crossing_flank(before.code(), after.code()).map(|at| (at, false)));
        }
    };
    if lumps_in(on, tie)? == (other == SideCode::In) {
        return Ok(None);
    }
    Ok(Some((
        match on {
            Flank::Before => Flank::After,
            Flank::After => Flank::Before,
        },
        true,
    )))
}

/// Edge-sector coincidence (module docs): the other solid's material
/// about the edge's line is the reference face's half-turn, so a flanker
/// lies in it by its side of the face ([`flank_keys`], the one
/// bound-side reading), and one on the face as it lumps (Eq. 15.3, or a
/// glued tangency's curving). A crossing is exactly one flanker inside:
/// TOG's Table II, its `Rule` cells Table III's lump. `other_holder` is
/// the other solid's start-holder twin when the ray also grazes its
/// bisector.
#[allow(clippy::too_many_arguments)]
fn resolve_edge_sector<T: crate::props::AtRestPolicy>(
    records: &[PairRecord],
    first_read: &[PairRecord],
    a_sectors: &[BoolSector<T>],
    b_sectors: &[BoolSector<T>],
    a_body: &Body<T>,
    b_body: &Body<T>,
    op: BooleanOp,
    declared: &super::GluedPairs<T>,
    band: Band,
    a_side: bool,
    f_s: usize,
    other_holder: Option<usize>,
) -> Result<Option<EdgeGerm>, BooleanError> {
    let (own_secs, ref_secs): (&[BoolSector<T>], &[BoolSector<T>]) = if a_side {
        (a_sectors, b_sectors)
    } else {
        (b_sectors, a_sectors)
    };
    let n_own = own_secs.len();
    let f_e = (f_s + 1) % n_own;
    let ref_idx = match other_holder {
        Some(h) => h,
        // Read off the codes as first read: an edge read On decides
        // which flanker carries its crossing, so it is read against the
        // face it was read On against even where another event's germ,
        // sharing its record, has since rewritten that On (`mark_germ`
        // rewrites every On of a germ record, a second edge's on a ray
        // `parallel_same_as` reads apart among them).
        None => find_ref_sector(first_read, a_side, f_s, n_own).ok_or(
            BooleanError::ClassificationInvariant {
                what: "on-edge event without a reference sector",
            },
        )?,
    };
    let ref_sector = &ref_secs[ref_idx];
    let (own_body, ref_body): (&Body<T>, &Body<T>) = if a_side {
        (a_body, b_body)
    } else {
        (b_body, a_body)
    };
    let (own_op, ref_op) = if a_side {
        (super::Operand::A, super::Operand::B)
    } else {
        (super::Operand::B, super::Operand::A)
    };
    let tangent_read = |face| declared.declared_read(&[(own_op, face, ref_op, ref_sector.face)]);
    let site_point = |sec: &BoolSector<T>| {
        own_body
            .half_edge_start_point(sec.he)
            .ok_or(BooleanError::ClassificationInvariant {
                what: "edge-sector site lost its point",
            })
    };
    // A fan of a cone's rulings has no plane to key the flankers by:
    // refused by name (`BoolSector::plane`).
    ref_sector.plane(ref_op)?;
    let keys = flank_keys(
        own_secs,
        (f_s, f_e),
        ref_sector,
        |face| declared.touch(own_op, face, ref_op, ref_sector.face),
        band,
    )?;
    let comparison = if a_side { Operand::A } else { Operand::B };
    // A flanker on the face lies in the reference's material as it lumps:
    // a glued tangency's by the side its carrier curves to
    // ([`super::sectors::tangent_lump`]), any other by its carrier
    // identity with the reference (Eq. 15.3). Either lumps In or Out.
    let flanker = |k: Flank| match k {
        Flank::Before => f_s,
        Flank::After => f_e,
    };
    let lumps_in = |flank: Flank, tie: super::sectors::BoundTie| -> Result<bool, BooleanError> {
        let own_sec = &own_secs[flanker(flank)];
        let arm = own_sec.arm.min(ref_sector.arm);
        let class = declared.class_of(own_op, own_sec.face, ref_op, ref_sector.face);
        let lump = if class == Some(crate::contact::GlueClass::Junction) {
            // A junction's flanker lumps on its certificate
            // ([`super::sectors::junction_lump`]).
            super::sectors::junction_lump(
                declared
                    .junction(own_op, own_sec.face, ref_op, ref_sector.face)
                    .and_then(super::JunctionCert::rim),
                site_point(own_sec)?,
                (ref_body, ref_sector.face),
                own_op,
                own_sec.face,
                own_body.proven_face(own_sec.face).expect_described().kind(),
                tangent_read(own_sec.face),
                band,
            )?
        } else if class == Some(crate::contact::GlueClass::Tangent) {
            let read = tangent_read(own_sec.face);
            let p = site_point(own_sec)?;
            let second = super::sectors::SecondArm::of(
                declared.shared_run(own_op, own_sec.face, ref_op, ref_sector.face),
                read,
            );
            super::sectors::tangent_lump(
                own_body.proven_face(own_sec.face).expect_described(),
                ref_body.proven_face(ref_sector.face).expect_described(),
                declared.reach_of(own_op, own_sec.face, ref_op, ref_sector.face)?,
                ref_sector.plane(ref_op)?,
                own_sec.plane(own_op)?,
                p,
                op,
                comparison,
                own_sec.face,
                (own_sec.reached_bounds(), second),
                arm,
                declared.tangent_locus(own_op, own_sec.face, ref_op, ref_sector.face),
                declared.cover(own_op, own_sec.face, ref_op, ref_sector.face),
                read,
                band,
            )?
        } else {
            // A flanker keyed `On` is a lone tie, or one its descent
            // leaves riding the reference: its first-order tie is the
            // reading that put it there.
            let relation = require_same(
                own_body,
                own_op,
                own_sec,
                ref_body,
                ref_op,
                ref_sector,
                declared,
                tie.corner_on(),
                band,
            )?;
            eq15_3_lump(op, comparison, relation)
        };
        match lump {
            SideCode::In => Ok(true),
            SideCode::Out => Ok(false),
            SideCode::On => Err(BooleanError::ClassificationInvariant {
                what: "an edge-sector flanker on the face lumps neither In nor Out",
            }),
        }
    };
    let Some((at, on_face)) = edge_sector_crossing(keys, lumps_in)? else {
        return Ok(None);
    };
    let flank = flanker(at);
    let pair = |r: usize| if a_side { (flank, r) } else { (r, flank) };
    let held = twins(ref_secs, ref_idx).into_iter().find_map(|r| {
        let (ra, rb) = pair(r);
        find_on_record(records, ra, rb)
    });
    if let Some(g) = held {
        return Ok(Some(EdgeGerm::Held(g)));
    }
    // The reference holds the on-bound's ray (its record named the
    // bound, or the ray runs along its bisector), and both of a mixed
    // pair's flankers hold the bound, so the reference meets the fold
    // flanker along it whether or not `pair_search`'s common line, which
    // swings off the bound where the two planes are nearly parallel, met
    // that pair.
    if on_face {
        return Err(BooleanError::ClassificationInvariant {
            what: "single-on-edge crossing without a flanking record",
        });
    }
    let (a, b) = pair(ref_idx);
    let (sa, sb) = pair_codes(
        &a_sectors[a],
        &b_sectors[b],
        declared.touch(
            super::Operand::A,
            a_sectors[a].face,
            super::Operand::B,
            b_sectors[b].face,
        ),
        band,
    )?;
    Ok(Some(EdgeGerm::Folded(PairRecord {
        a,
        b,
        sa,
        sb,
        intersect: true,
        coincident: None,
        ray: None,
        unplaced: None,
        silent: [false; 2],
    })))
}

/// Bisector-only graze (module docs): the wide sector is crossed iff
/// its halves' outer keys transition.
fn resolve_bisector_graze<T: geom_brep::ScalarLanes>(
    records: &[PairRecord],
    a_sectors: &[BoolSector<T>],
    b_sectors: &[BoolSector<T>],
    touch: impl Fn(
        super::Operand,
        crate::entity::FaceKey,
        super::Operand,
        crate::entity::FaceKey,
    ) -> Option<super::sectors::TangentTouch<T>>,
    band: Band,
    a_holder: Option<usize>,
    b_holder: Option<usize>,
) -> Result<Option<usize>, BooleanError> {
    let (a_side, f_s) = match (a_holder, b_holder) {
        (Some(h), _) => (true, h),
        (None, Some(h)) => (false, h),
        (None, None) => return Ok(None),
    };
    let own_secs: &[BoolSector<T>] = if a_side { a_sectors } else { b_sectors };
    let n_own = own_secs.len();
    let f_e = (f_s + 1) % n_own;
    let ref_idx = match if a_side { b_holder } else { a_holder } {
        Some(h) => h,
        // Read off the codes as they stand: a bisector's On only relays
        // its sector's side between twins, and `mark_germ` resolves a
        // grazing bisector on its germ record's other side into that
        // germ's transition, so a graze no surviving record names is
        // already resolved.
        None => match find_ref_sector(records, a_side, f_s, n_own) {
            Some(f) => f,
            None => return Ok(None),
        },
    };
    let ref_sector = if a_side {
        &b_sectors[ref_idx]
    } else {
        &a_sectors[ref_idx]
    };
    let (own_op, ref_op) = if a_side {
        (super::Operand::A, super::Operand::B)
    } else {
        (super::Operand::B, super::Operand::A)
    };
    ref_sector.plane(ref_op)?;
    let [k1, k2] = flank_keys(
        own_secs,
        (f_s, f_e),
        ref_sector,
        |face| touch(own_op, face, ref_op, ref_sector.face),
        band,
    )?;
    // Both outer keys definitely on one side: the grazing bisector
    // cannot read Zero at an admitted K (the argument at `vtxfac`'s on-edge
    // resolution — the keys are the physical sector's own bounds, read
    // at their far vertices, and the bisector at the sector's arm), and
    // a reflex sector with both bounds on one side does cross the
    // plane. So this Zero is the ambiguity band's, and it refuses
    // rather than read "not crossed".
    // The bisector's `On` rides a record's code, which keeps no margin
    // (a coplanar pair's codes are `On` with no bound read at all), so
    // the Zero the gate rejects is the one every `On` states: within
    // `±zero`. A key tied at first order leaves the bisector's Zero
    // its sector's tangency, not the band's: the keys' sides are their
    // second order, which the argument does not bound.
    if k1.code() == k2.code() && k1.code() != SideCode::On && !k1.tied() && !k2.tied() {
        let on = super::sectors::OnReading {
            predicate: ReclassifyRead::BisectorSide.erased(),
            decided: geom_core::Decided {
                sign: geom_core::Sign::Zero,
                margin: geom_core::MarginDiag::enclosure(-band.zero(), band.zero()),
                predicate: ReclassifyRead::BisectorSide.erased(),
            },
            by: crate::bound_side::TiedBy::Band,
        };
        return Err(super::sectors::bisector_zero_refusal(on, band));
    }
    let crossing = matches!(
        (k1.code(), k2.code()),
        (SideCode::In, SideCode::Out) | (SideCode::Out, SideCode::In)
    );
    if !crossing {
        return Ok(None);
    }
    let g = twins(if a_side { b_sectors } else { a_sectors }, ref_idx)
        .into_iter()
        .flat_map(|r| [f_s, f_e].map(|own| if a_side { (own, r) } else { (r, own) }))
        .find_map(|(ra, rb)| find_on_record(records, ra, rb));
    g.map(Some).ok_or(BooleanError::ClassificationInvariant {
        what: "bisector-graze crossing without a twin record",
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::boolean::{BooleanSiteRead, Coincide, DeclarationRead};
    use crate::bound_side::BoundSideRead;
    use crate::contact::GlueClass;
    use crate::link::LinkRead;
    use SideCode::{In, On, Out};

    /// A wedge about the common line +z as two sectors flanking it the
    /// way a site's flankers do: the first holds the line as its start
    /// and runs to `first`, the second runs from `second` to the line,
    /// each counterclockwise about its outward normal, every bound a
    /// chord of length `len`. The material turns clockwise about +z from
    /// `first` to `second`.
    fn wedge_about_z(first: [f64; 3], second: [f64; 3], len: f64) -> [BoolSector<f64>; 2] {
        use geom_brep::OutwardNormal;
        use geom_core::Point3;
        let o = Point3::new(0.0, 0.0, 0.0);
        let v = |c: [f64; 3]| Vec3::from_array(c).normalize();
        let chord = |d: Vec3<f64>| BoundSupport::Chord {
            base: o,
            far: o + d * len,
        };
        let sector = |start: Vec3<f64>, end: Vec3<f64>| BoolSector {
            carried: None,
            he: crate::entity::HalfEdgeKey::default(),
            start,
            end,
            start_reach: chord(start),
            end_reach: chord(end),
            face: crate::entity::FaceKey::default(),
            at_vertex: crate::star::StarFace::Tangent(OutwardNormal::from_chart(
                start.cross(end).normalize(),
                geom_brep::FaceSense::ALONG,
            )),
            arm: geom_core::test_support::fixture_lever(len),
            bend: crate::bound_side::FaceBend::Plane,
        };
        let axis = v([0.0, 0.0, 1.0]);
        [sector(axis, v(first)), sector(v(second), axis)]
    }

    /// The line cone of `wedge` about +z at the origin
    /// ([`super::super::sectors::line_fans`]).
    fn line_cone_of(wedge: &[BoolSector<f64>]) -> crate::link::Cone<f64, crate::link::Dir<f64>> {
        use super::super::sectors::{LineSheet, line_fans};
        let o = geom_core::Point3::new(0.0, 0.0, 0.0);
        let fans = line_fans(
            wedge,
            &[LineSheet::Start(0), LineSheet::End(1)],
            o,
            crate::link::point_ray(o, o + Vec3::new(0.0, 0.0, 1.0)),
        )
        .expect("every ray has an extent");
        crate::link::Cone::gathered(o, fans.into_iter().map(|(_, f)| f), []).expect("a line cone")
    }

    /// The line cone at the origin of `sectors` with `sheets`, about the
    /// line `line`, reading the probe `t` rad off `−z` toward `+x` at a
    /// length of 40, at ε 1e-9 (zero 1e-9, escalation 1e-8).
    fn line_cone_reads_off_minus_z(
        sectors: &[BoolSector<f64>],
        sheets: &[super::super::sectors::LineSheet],
        line: crate::link::Dir<f64>,
        t: f64,
    ) -> Result<crate::link::Material, crate::link::Unread<f64>> {
        let band = Band::linear_at(geom_core::Tol::witness(), 1e-9).unwrap();
        let o = geom_core::Point3::new(0.0, 0.0, 0.0);
        let fans = super::super::sectors::line_fans(sectors, sheets, o, line)
            .expect("every ray has an extent");
        let cone = crate::link::Cone::gathered(o, fans.into_iter().map(|(_, f)| f), [])
            .expect("a line cone");
        cone.reads_tied(
            crate::link::point_ray(o, o + Vec3::new(t, 0.0, -1.0) * 40.0),
            &[],
            band,
        )
    }

    /// A face's corner at the origin from `start` to `end`, each a chord
    /// of its own length, its arm the lesser.
    fn chord_sector(start: Vec3<f64>, end: Vec3<f64>) -> BoolSector<f64> {
        use geom_brep::OutwardNormal;
        let chord = super::super::sectors::bound_rows::chord_bound;
        BoolSector {
            carried: None,
            he: crate::entity::HalfEdgeKey::default(),
            start: start.normalize(),
            end: end.normalize(),
            start_reach: chord(start),
            end_reach: chord(end),
            face: crate::entity::FaceKey::default(),
            at_vertex: crate::star::StarFace::Tangent(OutwardNormal::from_chart(
                start.cross(end).normalize(),
                geom_brep::FaceSense::ALONG,
            )),
            arm: geom_core::test_support::fixture_lever(start.norm().min(end.norm())),
            bend: crate::bound_side::FaceBend::Plane,
        }
    }

    /// **A sector's line opposite is read over the extent of the bound
    /// along the line, not the sector's other bound.** A quarter-turn
    /// about `+z`: the face from `+z` to `+x`, and the face from `−y` to
    /// `+z`, the bound along `+z` 1 long, the others 40. A probe of 40 `t`
    /// rad off `−z` toward `+x` stands on the first face's plane, beside
    /// the line's opposite ray; the turn between the two is levered at the
    /// lesser of their extents, 1. At `t = 5e-9` it reads `5e-9`, in band:
    /// the probe refuses. Levered at the far bound's 40 it would read
    /// `2e-7`, decided. At `t = 2e-8` it is decided at 1, on the face.
    #[test]
    fn a_sectors_line_opposite_is_read_at_the_lines_bound() {
        use super::super::sectors::LineSheet;
        let z = Vec3::new(0.0, 0.0, 1.0);
        let secs = [
            chord_sector(z, Vec3::new(40.0, 0.0, 0.0)),
            chord_sector(Vec3::new(0.0, -40.0, 0.0), z),
        ];
        let sheets = [LineSheet::Start(0), LineSheet::End(1)];
        let line = crate::link::point_ray(
            geom_core::Point3::new(0.0, 0.0, 0.0),
            geom_core::Point3::new(0.0, 0.0, 1.0),
        );
        assert!(
            line_cone_reads_off_minus_z(&secs, &sheets, line, 5e-9).is_err(),
            "5e-9 at the line bound's 1: in band"
        );
        assert!(
            matches!(
                line_cone_reads_off_minus_z(&secs, &sheets, line, 2e-8),
                Ok(crate::link::Material::On(_))
            ),
            "2e-8 at 1: decided, on the face"
        );
    }

    /// **A line across a sector is read with its opposite over the line's
    /// own extent.** The face in the plane `y = 0` from `(1, 0, 1)` to
    /// `(−1, 0, 1)`, each 40 long, holds the line `+z`, of extent 1,
    /// inside it. A probe of 40 `t` rad off `−z` toward `+x` stands on the
    /// face's plane beside the line's opposite ray: at `t = 5e-9` the turn
    /// between them reads `5e-9` levered at the line's 1, in band, and the
    /// probe refuses; levered at the sector's bounds' 40 it would read
    /// `2e-7`, decided. At `t = 2e-8` it is decided, on the face.
    #[test]
    fn a_line_across_a_sector_is_read_at_its_own_extent() {
        use super::super::sectors::LineSheet;
        let secs = [chord_sector(
            Vec3::new(1.0, 0.0, 1.0) * (40.0 / 2_f64.sqrt()),
            Vec3::new(-1.0, 0.0, 1.0) * (40.0 / 2_f64.sqrt()),
        )];
        let line = crate::link::Dir::at(
            geom_core::UnitVec3::along(Vec3::new(0.0, 0.0, 1.0)),
            geom_brep::LeverBounds::Exact(geom_core::test_support::fixture_lever(1.0)),
        );
        let sheets = [LineSheet::Across(0)];
        assert!(
            line_cone_reads_off_minus_z(&secs, &sheets, line, 5e-9).is_err(),
            "5e-9 at the line's 1: in band"
        );
        assert!(
            matches!(
                line_cone_reads_off_minus_z(&secs, &sheets, line, 2e-8),
                Ok(crate::link::Material::On(_))
            ),
            "2e-8 at 1: decided, on the face"
        );
    }

    /// **A wedge about a line reads by parity at any turn.** Material
    /// under the plane y = 0 from +x round to the second face: a
    /// quarter-turn, three quarters, and a half-turn (the second face in
    /// the first's plane), which no convexity reading decides and the
    /// line cone reads like any other. Each probe stands off the line
    /// along +z too: the cone reads directions about the line, not from
    /// the point.
    #[test]
    fn a_line_cone_reads_a_wedge_of_any_turn_by_parity() {
        use crate::link::Material::{In as MIn, On as MOn, Out as MOut};
        use geom_core::{Point3, Tol};
        let band = Band::linear(Tol::witness()).unwrap();
        let probe = |x: f64, y: f64| Point3::new(x, y, 0.7);
        for (label, second, probes) in [
            (
                "a quarter-turn",
                [0.0, -1.0, 0.0],
                vec![
                    (probe(1.0, -1.0), MIn),
                    (probe(1.0, 1.0), MOut),
                    (probe(-1.0, 1.0), MOut),
                    (probe(-1.0, -1.0), MOut),
                    (probe(1.0, 0.0), MOn(0)),
                    (probe(-1.0, 0.0), MOut),
                ],
            ),
            (
                "three quarters",
                [0.0, 1.0, 0.0],
                vec![
                    (probe(1.0, -1.0), MIn),
                    (probe(-1.0, -1.0), MIn),
                    (probe(-1.0, 1.0), MIn),
                    (probe(1.0, 1.0), MOut),
                ],
            ),
            (
                "a half-turn",
                [-1.0, 0.0, 0.0],
                vec![
                    (probe(1.0, -1.0), MIn),
                    (probe(-1.0, -1.0), MIn),
                    (probe(1.0, 1.0), MOut),
                    (probe(-1.0, 1.0), MOut),
                    (probe(-1.0, 0.0), MOn(1)),
                ],
            ),
        ] {
            let wedge = wedge_about_z([1.0, 0.0, 0.0], second, 1.0);
            let cone = line_cone_of(&wedge);
            for (q, want) in probes {
                assert_eq!(
                    cone.reads_tied(crate::link::point_ray(Point3::origin(), q), &[], band)
                        .ok(),
                    Some(want),
                    "{label}: {q:?}"
                );
            }
        }
    }

    /// **A flanker reads its side of the other's faces at its own
    /// reach.** One tilt off a face's plane clears the band on a
    /// metre-long edge and lands in it on a short one: the line cone then
    /// names the face it was in band of and the plane reading's
    /// escalation. A bound along the line lies on every face's bound, the
    /// material's boundary.
    #[test]
    fn a_flanker_reads_its_side_of_the_other_faces_at_its_reach() {
        use crate::link::Material;
        use geom_core::{Point3, Tol};
        let band = Band::linear(Tol::witness()).unwrap();
        let cone = line_cone_of(&wedge_about_z([1.0, 0.0, 0.0], [0.0, -1.0, 0.0], 1.0));
        let tilt = 1e3 * band.escalate();
        let bound = Vec3::new(1.0, -tilt, 1.0).normalize();
        assert_eq!(
            cone.reads_tied(
                crate::link::point_ray(Point3::origin(), Point3::origin() + bound),
                &[],
                band
            )
            .ok(),
            Some(Material::In),
            "a metre-long edge stands a thousand bands inside the first face"
        );
        let mid = (band.zero() + band.escalate()) / 2.0;
        let short = Point3::origin() + bound * (mid / (tilt * bound.x));
        let unread = cone
            .reads_tied(crate::link::point_ray(Point3::origin(), short), &[], band)
            .expect_err("the same tilt on an edge whose far end stands in band");
        assert!(
            matches!(unread, crate::link::Unread::Side { sector: 0, .. }),
            "the first face's side, named: {unread:?}"
        );
        let diag = unread.escalation_as(band).expect("an escalation");
        assert_eq!(diag.predicate, LinkRead::Plane.erased());
        let margin = diag
            .margin
            .diagnostic_f64_for_error_text()
            .value()
            .expect("the margin rides the payload");
        assert!(
            band.zero() < margin.abs() && margin.abs() < band.escalate(),
            "the margin {margin:e} lies in the band"
        );
        assert_eq!(
            cone.reads_tied(
                crate::link::point_ray(Point3::origin(), Point3::new(0.0, 0.0, 1.0)),
                &[],
                band
            )
            .ok(),
            Some(Material::Boundary),
            "a bound along the line"
        );
    }

    /// **A sliver wedge at an edge-edge site refuses typed** (review
    /// probe, PR 6282): B's wedge between `+x` and a direction `1e-12`
    /// turned from it, so its two flanks lie on one plane within the
    /// band. A direction across the line lies on both planes, outside
    /// both sectors, so no sector gives a reference to read it by: the
    /// cone says so, and the site refuses as the line's faces too close
    /// to place it, with that recourse, not as a kernel invariant.
    #[test]
    fn review_probe_a_sliver_at_an_edge_edge_site_refuses_typed() {
        use crate::boolean::{Glue, GluedPairs};
        use crate::test_support_fixtures::prism_z;
        use geom_core::{Point3, Tol};
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let d = 1e-12_f64;
        let sliver = [1.0, 0.0, 0.0];
        let turned = [d.cos(), -d.sin(), 0.0];
        let cone = line_cone_of(&wedge_about_z(sliver, turned, 1.0));
        let unread = cone
            .reads_tied(
                crate::link::point_ray(Point3::origin(), Point3::new(-1.0, 0.0, 0.7)),
                &[],
                band,
            )
            .expect_err("the sliver reads nothing across the line");
        assert!(
            matches!(unread, crate::link::Unread::ReferenceInBand),
            "no reference to read by: {unread:?}"
        );
        let p = prism_z::<f64>(
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
            0.0,
            1.0,
            tol,
        );
        // Each sector on a live half-edge of the prism, which the refusal
        // names the vertices by.
        let he = p.body.half_edges.keys().next().expect("a half-edge");
        let live = |w: [BoolSector<f64>; 2]| w.map(|s| BoolSector { he, ..s });
        let a = live(wedge_about_z([-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 1.0));
        let b = live(wedge_about_z(sliver, turned, 1.0));
        let declared = GluedPairs::<f64>::of_one_carrier(&Glue::none(), Default::default());
        let got = resolve_edge_edge(
            &a,
            &b,
            &p.body,
            &p.body,
            BooleanOp::Union,
            &declared,
            band,
            [None, None],
            [&[], &[]],
            alone([&p.body, &p.body]),
            Wedge::at_bound(&a, 0),
            Wedge::at_bound(&b, 0),
            None,
        );
        assert!(
            matches!(
                got,
                Err(BooleanError::LineMaterialUnread {
                    why: super::super::LineUnread::Unplaced,
                    ..
                })
            ),
            "a typed refusal with its recourse: {got:?}"
        );
    }

    /// The edge-edge site of `a` and `b` about `+z` at a vertex of a unit
    /// prism, both wedges' sectors on its live half-edge and face, at ε
    /// 1e-9 (zero 1e-9, escalation 1e-8): A's wedge at its bound along
    /// the line, B's `bw`.
    fn edge_edge_on_a_prism(
        a: &[BoolSector<f64>],
        b: &[BoolSector<f64>],
        bw: Wedge,
    ) -> Result<EdgeEdge, BooleanError> {
        use crate::boolean::{Glue, GluedPairs};
        use crate::test_support_fixtures::prism_z;
        let tol = geom_core::Tol::witness();
        let band = Band::linear_at(tol, 1e-9).unwrap();
        let p = prism_z::<f64>(
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
            0.0,
            1.0,
            tol,
        );
        let he = p.body.half_edges.keys().next().expect("a half-edge");
        let face = p.body.faces.keys().next().expect("a face");
        let live = |w: &[BoolSector<f64>]| -> Vec<BoolSector<f64>> {
            w.iter()
                .map(|s| BoolSector {
                    he,
                    face,
                    ..s.clone()
                })
                .collect()
        };
        let (a, b) = (live(a), live(b));
        let declared = GluedPairs::<f64>::of_one_carrier(&Glue::none(), Default::default());
        resolve_edge_edge(
            &a,
            &b,
            &p.body,
            &p.body,
            BooleanOp::Union,
            &declared,
            band,
            [None, None],
            [&[], &[]],
            alone([&p.body, &p.body]),
            Wedge::at_bound(&a, 0),
            bw,
            None,
        )
    }

    /// The predicate an escalated refusal names, if the site refused on
    /// one.
    fn refused_on(got: &Result<EdgeEdge, BooleanError>) -> Option<geom_core::Predicate> {
        match got {
            Err(BooleanError::Escalated(diag)) => Some(diag.predicate),
            _ => None,
        }
    }

    /// **A curved flanker is read over its reach from the vertex at both
    /// bounds.** B's wedge about `+z`: the face from `+z` to `+x` and the
    /// face from `+y` to `+z`, every bound 40 long. A's face from `+z`
    /// to a curved bound (extent 20, its reach from the vertex √101 to
    /// `above`) leaving `t` rad past `+x` toward `−z`, on B's first face's
    /// plane, then A's face from `−y` to `+z`. Where A's flanker stands
    /// against B's bound `+x` is levered at the lesser of the two, its
    /// reach: at `t = 6e-10`, `6e-9` from below, in band, and the site
    /// refuses; at `t = 1.2e-9` it is decided from below, and the site
    /// reads on to the corner's bound, which this fixture leaves on the
    /// plane (`geom_brep::EntersRead::Enters`, in band of zero).
    #[test]
    fn a_curved_flanker_is_read_over_its_reach_at_both_bounds() {
        let z = Vec3::new(0.0, 0.0, 1.0);
        let b = [
            chord_sector(z * 40.0, Vec3::new(40.0, 0.0, 0.0)),
            chord_sector(Vec3::new(0.0, 40.0, 0.0), z * 40.0),
        ];
        let read = |t: f64, above: f64| {
            let flank = Vec3::new(t.cos(), 0.0, -t.sin());
            let a = [
                BoolSector {
                    end_reach: super::super::sectors::bound_rows::rim_bound(101_f64.sqrt(), above),
                    ..chord_sector(z * 40.0, flank * 40.0)
                },
                chord_sector(Vec3::new(0.0, -40.0, 0.0), z * 40.0),
            ];
            edge_edge_on_a_prism(&a, &b, Wedge::at_bound(&b, 0))
        };
        assert_eq!(
            refused_on(&read(6e-10, 11.0)),
            Some(LinkRead::Wedge.erased()),
            "6e-9 to 6.6e-9 over the reach: in band"
        );
        assert_eq!(
            refused_on(&read(6e-10, 30.0)),
            Some(LinkRead::Wedge.erased()),
            "in band from below, decided from above: no verdict"
        );
        let past = read(1.2e-9, 11.0);
        assert!(
            matches!(
                &past,
                Err(BooleanError::Escalated(diag)) if matches!(diag.decision(), crate::boolean::BooleanDecision::Coincidence(Coincide::CornerBound, _)) && diag.predicate == geom_brep::EntersRead::Enters.erased()
            ),
            "1.2e-8 from below: the turn decided, the site reads on to the corner's bound: {past:?}"
        );
    }

    /// **A curved line is read over its reach from the vertex where it
    /// runs across a sector.** A's face from its bound along `+z`, curved
    /// (extent 20, its reach from the vertex √101 to `above`), to a bound
    /// 40 long leaving `t` rad off `−z` toward `+x`, then its face from
    /// `−y` to `+z`. B's one face in the plane `y = 0`, from `(1, 0, 1)`
    /// to `(−1, 0, 1)`, each 40 long, holds the line inside it: its line
    /// cone parts the face's plane at the line and its opposite, each over
    /// the line's own reach. Where A's flanker stands against the line's
    /// opposite is levered at the lesser of the two, the line's reach: at
    /// `t = 6e-10`, `6e-9` from below, in band, and the site refuses; at
    /// `t = 1.2e-9` it is decided from below, and the site reads on to the
    /// corner's bound, which this fixture leaves on the plane
    /// (`BoundSideRead::ChordSide`, in band of zero).
    #[test]
    fn a_curved_line_across_a_sector_is_read_over_its_reach() {
        let z = Vec3::new(0.0, 0.0, 1.0);
        let r2 = 40.0 / 2_f64.sqrt();
        let b = [chord_sector(
            Vec3::new(r2, 0.0, r2),
            Vec3::new(-r2, 0.0, r2),
        )];
        let read = |t: f64, above: f64| {
            let flank = Vec3::new(t.sin(), 0.0, -t.cos());
            let a = [
                BoolSector {
                    start_reach: super::super::sectors::bound_rows::rim_bound(
                        101_f64.sqrt(),
                        above,
                    ),
                    ..chord_sector(z * 40.0, flank * 40.0)
                },
                chord_sector(Vec3::new(0.0, -40.0, 0.0), z * 40.0),
            ];
            edge_edge_on_a_prism(&a, &b, Wedge::in_sector(0))
        };
        assert_eq!(
            refused_on(&read(6e-10, 11.0)),
            Some(LinkRead::Wedge.erased()),
            "6e-9 to 6.6e-9 over the reach: in band"
        );
        assert_eq!(
            refused_on(&read(6e-10, 30.0)),
            Some(LinkRead::Wedge.erased()),
            "in band from below, decided from above: no verdict"
        );
        let past = read(1.2e-9, 11.0);
        assert!(
            matches!(
                &past,
                Err(BooleanError::Escalated(diag)) if matches!(diag.decision(), crate::boolean::BooleanDecision::Coincidence(Coincide::CornerBound, _)) && diag.predicate == BoundSideRead::ChordSide.erased()
            ),
            "1.2e-8 from below: the turn decided, the site reads on to the corner's bound: {past:?}"
        );
    }

    /// **A line cone's reading of a flanker is levered at the two things
    /// it compares, not at the cone's shortest ray.** B's wedge about
    /// `+z`: the face from `+z` to `+x`, each 40 long, and the face from a
    /// divider along `+y` to `+z`, the divider's arm 40 and its reach from
    /// the vertex between 1e-3 and 2e-3. A's flanker of 40 leaves `t` rad
    /// past `+x` toward `−z`, on B's first face's plane; where it stands
    /// against `+x` is levered at the lesser of the two, 40, and the
    /// divider is no part of that comparison. At ε 1e-9:
    /// - `t = 3e-11`: `1.2e-9`, in band, and the site refuses on the turn
    ///   (`LinkRead::Wedge`); at the cone's shortest reach, 1e-3, it would read
    ///   `3e-14`, under the zero, and read on;
    /// - `t = 5e-6`: `2e-4`, decided, and the site reads on to the corner's
    ///   bound, which this fixture leaves on the plane (`BoundSideRead::ChordSide`);
    ///   at 1e-3 the turn would read `5e-9`, in band, and refuse.
    #[test]
    fn a_line_cones_reading_is_levered_at_what_it_compares_not_its_shortest_ray() {
        use crate::bound_side::DividerReach;
        let lever = geom_core::test_support::fixture_lever::<f64>;
        let z = Vec3::new(0.0, 0.0, 1.0);
        let b = [
            chord_sector(z * 40.0, Vec3::new(40.0, 0.0, 0.0)),
            BoolSector {
                start_reach: BoundSupport::Bisector {
                    arm: lever(40.0),
                    reach: DividerReach::Over(geom_brep::LeverBounds::Between {
                        below: lever(1e-3),
                        above: lever(2e-3),
                    }),
                    bend: Some(Vec3::new(0.0, 0.0, 0.0)),
                    run: None,
                },
                ..chord_sector(Vec3::new(0.0, 40.0, 0.0), z * 40.0)
            },
        ];
        let read = |t: f64| {
            let flank = Vec3::new(t.cos(), 0.0, -t.sin());
            let a = [
                chord_sector(z * 40.0, flank * 40.0),
                chord_sector(Vec3::new(0.0, -40.0, 0.0), z * 40.0),
            ];
            edge_edge_on_a_prism(&a, &b, Wedge::at_bound(&b, 0))
        };
        assert_eq!(
            refused_on(&read(3e-11)),
            Some(LinkRead::Wedge.erased()),
            "1.2e-9 at 40: in band"
        );
        let past = read(5e-6);
        assert!(
            matches!(
                &past,
                Err(BooleanError::Escalated(diag)) if matches!(diag.decision(), crate::boolean::BooleanDecision::Coincidence(Coincide::CornerBound, _)) && diag.predicate == BoundSideRead::ChordSide.erased()
            ),
            "2e-4 at 40: the turn decided, the site reads on to the corner's bound: {past:?}"
        );
    }

    /// **A sheet's cut with no far side refuses as an invariant, by name.**
    /// B's wedge about `+z` with its face's far bound a divider whose far
    /// side the walk could not bound
    /// ([`crate::bound_side::NoReach::CutWithoutFarSide`]): its line cone
    /// has no extent to lever a turn against it at, and the site refuses
    /// with why.
    #[test]
    fn a_sheets_cut_with_no_far_side_refuses_by_name() {
        use crate::bound_side::{DividerReach, NoReach};
        let z = Vec3::new(0.0, 0.0, 1.0);
        let a = [
            chord_sector(z * 40.0, Vec3::new(40.0, 0.0, -1.0)),
            chord_sector(Vec3::new(0.0, -40.0, 0.0), z * 40.0),
        ];
        let b = [
            BoolSector {
                end_reach: BoundSupport::Bisector {
                    arm: geom_core::test_support::fixture_lever(40.0),
                    reach: DividerReach::Without(NoReach::CutWithoutFarSide),
                    bend: Some(Vec3::new(0.0, 0.0, 0.0)),
                    run: None,
                },
                ..chord_sector(z * 40.0, Vec3::new(-40.0, 0.0, 0.0))
            },
            chord_sector(Vec3::new(0.0, 40.0, 0.0), z * 40.0),
        ];
        let got = edge_edge_on_a_prism(&a, &b, Wedge::at_bound(&b, 0));
        assert!(
            matches!(
                got,
                Err(BooleanError::ClassificationInvariant {
                    what: "a cut's far side has no extent"
                })
            ),
            "{got:?}"
        );
    }

    /// **A cone with no reference that any band gives refuses as a limit
    /// on the line, not as a sliver** (PR 6637's delta review): the line's
    /// own refusal for each unescalated cause ([`line_unread_of`]).
    /// `resolve_edge_edge` cannot build a line cone of whole planes alone:
    /// each wedge's flanks add their sectors, and only the held face is a
    /// whole plane. So the mapping is read here, by the function the site
    /// calls.
    #[test]
    fn no_reference_is_a_limit_on_the_line_and_one_in_band_a_sliver() {
        use super::super::LineUnread;
        use crate::link::Unread;
        assert_eq!(
            line_unread_of(&Unread::<f64>::NoReference, false),
            Some(LineUnread::NoReference)
        );
        assert_eq!(
            line_unread_of(&Unread::<f64>::ReferenceInBand, false),
            Some(LineUnread::Unplaced)
        );
        assert_eq!(
            line_unread_of(
                &Unread::<f64>::Arc {
                    sector: None,
                    why: crate::link::Unsettled::Unplaced
                },
                false
            ),
            Some(LineUnread::Unplaced)
        );
        // An escalated cause is the caller's coincidence, and a side the
        // cone contradicted is that contradiction, escalated or not.
        let arc = Unread::<f64>::Arc {
            sector: None,
            why: crate::link::Unsettled::Unplaced,
        };
        assert_eq!(line_unread_of(&arc, true), None);
        let contradicted = Unread::<f64>::Side {
            sector: 0,
            why: crate::link::Unsettled::Contradicted,
        };
        assert_eq!(
            line_unread_of(&contradicted, true),
            Some(LineUnread::Contradicted)
        );
    }

    /// **A milliradian wedge's unread reading carries a cause** (review
    /// probe, PR 6282; `link_line_cone_fuzz` seed `0x66dbd7a298d67d55`
    /// found 16 of 2730 such): a flank pair a milliradian apart about a
    /// tilted line, read by a direction along the line's opposite ray,
    /// on both planes and outside both sectors: it reads `Out`, or
    /// refuses for want of a reference, the cause it carries.
    #[test]
    fn review_a_thin_wedges_unread_carries_a_cause() {
        use super::super::sectors::{LineSheet, line_fans};
        use geom_brep::OutwardNormal;
        use geom_core::{Point3, Tol};
        let band = Band::linear_at(Tol::witness(), 1e-9).unwrap();
        let o = Point3::new(0.0, 0.0, 0.0);
        let v = |x: f64, y: f64, z: f64| Vec3::new(x, y, z);
        let chord = |far: Vec3<f64>| BoundSupport::Chord {
            base: o,
            far: o + far,
        };
        let sector = |start: Vec3<f64>, end: Vec3<f64>, sr, er| BoolSector {
            carried: None,
            he: Default::default(),
            start,
            end,
            start_reach: chord(sr),
            end_reach: chord(er),
            face: Default::default(),
            arm: geom_core::test_support::fixture_lever(1.0),
            at_vertex: crate::star::StarFace::Tangent(OutwardNormal::from_chart(
                start.cross(end).normalize(),
                geom_brep::FaceSense::ALONG,
            )),
            bend: crate::bound_side::FaceBend::Plane,
        };
        let l = v(1.1386830835597155, 1.1083678797405883, -0.8879257898085735);
        let ld = v(0.6255470621715182, 0.6088930985165015, -0.4877910081044508);
        let secs = [
            sector(
                ld,
                v(
                    -0.8756407265252273,
                    0.47674041926522437,
                    0.07727800909178531,
                ),
                l,
                v(
                    -0.09833444089017884,
                    0.05353794216976118,
                    0.008678319300316298,
                ),
            ),
            sector(
                v(-0.8758871143819221, 0.4763624985364093, 0.07681492594450243),
                ld,
                v(-1.0864961131208093, 0.5909049175378623, 0.09528524520794943),
                l,
            ),
        ];
        let fans = line_fans(
            &secs,
            &[LineSheet::Start(0), LineSheet::End(1)],
            o,
            crate::link::point_ray(o, o + l),
        )
        .unwrap();
        let cone = crate::link::Cone::gathered(o, fans.into_iter().map(|(_, f)| f), []).unwrap();
        let q = Point3::new(-0.5008053050815183, -0.4874724522590562, 0.3905195472673006);
        match cone.reads_tied(crate::link::point_ray(o, q), &[], band) {
            Ok(m) => assert_eq!(m, crate::link::Material::Out),
            Err(unread) => assert!(
                matches!(unread, crate::link::Unread::ReferenceInBand),
                "an unread reading's cause: {unread:?}"
            ),
        }
    }

    /// **Material about a line is not material from its point.** A thin
    /// pyramid about +x with its apex at the point, its edges along
    /// e1 = (1,0,0), e2 = (1,.2,0), e3 = (1,0,.2): about the common line
    /// e1 its cross-section is the quarter-turn between its two faces
    /// holding the line, which holds the representative
    /// w = (0,1,1)/√2; read from the apex, w leaves the pyramid at once.
    /// The line cone (the edge's two flanks as half-planes) reads it In;
    /// the vertex cone (the pyramid's three faces at the apex,
    /// [`super::super::sectors::fans`]) reads it Out, both correctly.
    #[test]
    fn a_thin_pyramids_line_cone_holds_what_its_vertex_cone_does_not() {
        use super::super::sectors::{LineSheet, fans, line_fans};
        use crate::link::{Cone, Material};
        use geom_brep::OutwardNormal;
        use geom_core::{Point3, Tol};
        let band = Band::linear(Tol::witness()).unwrap();
        let o = Point3::origin();
        let (e1, e2, e3) = (
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(1.0, 0.2, 0.0).normalize(),
            Vec3::new(1.0, 0.0, 0.2).normalize(),
        );
        let chord = |d: Vec3<f64>| BoundSupport::Chord {
            base: o,
            far: o + d,
        };
        let face = |n: u64| crate::entity::FaceKey::from(slotmap::KeyData::from_ffi((1 << 32) | n));
        let he =
            |n: u64| crate::entity::HalfEdgeKey::from(slotmap::KeyData::from_ffi((1 << 32) | n));
        // Each face's corner at the apex, its bounds counterclockwise
        // about its outward normal, and the orbit's order: each sector's
        // start the next one's end.
        let sector = |k: u64, start: Vec3<f64>, end: Vec3<f64>| BoolSector {
            carried: None,
            he: he(k),
            start,
            end,
            start_reach: chord(start),
            end_reach: chord(end),
            face: face(k),
            at_vertex: crate::star::StarFace::Tangent(OutwardNormal::from_chart(
                start.cross(end).normalize(),
                geom_brep::FaceSense::ALONG,
            )),
            arm: geom_core::test_support::fixture_lever(1.0),
            bend: crate::bound_side::FaceBend::Plane,
        };
        let secs = [sector(1, e1, e3), sector(2, e2, e1), sector(3, e3, e2)];
        for s in &secs {
            assert!(
                s.tangent().vec().dot(e1 + e2 + e3) < 0.0,
                "each face faces away from the pyramid's axis"
            );
        }
        let w = o + Vec3::new(0.0, 1.0, 1.0).normalize();
        let line = Cone::gathered(
            o,
            line_fans(
                &secs,
                &[LineSheet::Start(0), LineSheet::End(1)],
                o,
                crate::link::point_ray(o, o + e1),
            )
            .expect("every ray has an extent")
            .into_iter()
            .map(|(_, f)| f),
            [],
        )
        .expect("a line cone");
        assert_eq!(
            line.reads_tied(crate::link::point_ray(o, w), &[], band)
                .ok(),
            Some(Material::In),
            "about the line, w lies between the two faces holding it"
        );
        let vertex = Cone::gathered(o, fans(&secs, o).expect("every ray has an extent"), [])
            .expect("a vertex cone");
        assert_eq!(
            vertex
                .reads_tied(crate::link::point_ray(o, w), &[], band)
                .ok(),
            Some(Material::Out),
            "from the apex, w leaves the pyramid"
        );
    }

    /// A grazing bisector between keys read Out is the band's Zero
    /// (reachable only at K ≤ 2, which no run admits), and it refuses
    /// rather than read "not crossed"; between keys In and Out it is a
    /// crossing.
    #[test]
    fn a_grazing_bisector_between_one_sided_keys_refuses() {
        use super::super::sectors::BoundSupport;
        use geom_brep::OutwardNormal;
        use geom_core::{Point3, Tol};
        let band = Band::linear(Tol::witness()).unwrap();
        let o = Point3::new(0.0, 0.0, 0.0);
        let chord = |v: [f64; 3]| BoundSupport::Chord {
            base: o,
            far: Point3::from_array(v),
        };
        let twin = |start: Vec3<f64>, sr, end: Vec3<f64>, er| BoolSector {
            carried: None,
            he: crate::entity::HalfEdgeKey::default(),
            start,
            end,
            start_reach: sr,
            end_reach: er,
            face: crate::entity::FaceKey::default(),
            at_vertex: crate::star::StarFace::Tangent(OutwardNormal::from_chart(
                Vec3::new(0.0, 1.0, 0.0),
                geom_brep::FaceSense::ALONG,
            )),
            arm: geom_core::test_support::fixture_lever(1.0),
            bend: crate::bound_side::FaceBend::Plane,
        };
        let bis = Vec3::new(0.0, 0.0, -1.0);
        let twins = |far_end: [f64; 3], far_start: [f64; 3]| {
            [
                twin(
                    bis,
                    BoundSupport::straight_bisector(geom_core::test_support::fixture_lever(1.0)),
                    Vec3::from_array(far_end).normalize(),
                    chord(far_end),
                ),
                twin(
                    Vec3::from_array(far_start).normalize(),
                    chord(far_start),
                    bis,
                    BoundSupport::straight_bisector(geom_core::test_support::fixture_lever(1.0)),
                ),
            ]
        };
        let reference = [BoolSector {
            carried: None,
            at_vertex: crate::star::StarFace::Tangent(OutwardNormal::from_chart(
                Vec3::new(0.0, 0.0, 1.0),
                geom_brep::FaceSense::ALONG,
            )),
            ..twin(
                bis,
                BoundSupport::straight_bisector(geom_core::test_support::fixture_lever(1.0)),
                bis,
                BoundSupport::straight_bisector(geom_core::test_support::fixture_lever(1.0)),
            )
        }];
        let one_sided = twins([1.0, 0.0, 0.5], [-1.0, 0.0, 0.5]);
        let bracket = geom_core::k_stats::Bracket::open();
        let got = resolve_bisector_graze(
            &[],
            &one_sided,
            &reference,
            |_, _, _, _| None,
            band,
            Some(0),
            Some(0),
        );
        let log = bracket.finish();
        let Some((crate::boolean::BooleanDecision::BisectorSide, diag)) =
            got.as_ref().err().and_then(BooleanError::escalated)
        else {
            panic!(
                "the graze between two Out keys refuses as the bisector's own decision: {got:?}"
            );
        };
        assert_eq!(diag.predicate, ReclassifyRead::BisectorSide.erased());
        assert_eq!(
            diag.margin.rejected_sign(),
            Some(geom_core::Sign::Zero),
            "the nonzero gate's rejection of the graze's Zero"
        );
        assert_eq!(
            diag.margin.diagnostic_f64_for_error_text(),
            geom_core::ErrorTextReading::Enclosure {
                lo: -band.zero(),
                hi: band.zero()
            },
            "the graze quotes the zero band an `On` states"
        );
        assert_eq!(
            log.escalations.last().map(|e| e.source),
            Some(diag),
            "the rejection is on the log"
        );
        let crossing = twins([1.0, 0.0, 0.5], [-1.0, 0.0, -0.5]);
        let records = [rec(0, 0, (On, Out), (Out, In))];
        assert_eq!(
            resolve_bisector_graze(
                &records,
                &crossing,
                &reference,
                |_, _, _, _| None,
                band,
                Some(0),
                Some(0),
            )
            .unwrap(),
            Some(0),
            "between keys Out and In the graze is a crossing"
        );
    }

    /// **A bisector on the common line reads its face as a half-turn
    /// wedge.** A's face is the plane y = 0, its material y < 0, parted
    /// along +z by a subdivision bisector; B is a convex wedge about +z
    /// with a real edge there. B inside A's half-turn is dropped by a
    /// union, B outside it touches the face and is kept, and B across
    /// the face's plane crosses it, the germ on the flankers keyed Out
    /// by the one fold rule: A's 0° half and B's 150° face. Two
    /// half-turns with no line given refuse loudly.
    #[test]
    fn a_bisector_on_the_common_line_reads_its_face_as_a_half_turn() {
        use crate::boolean::{Glue, GluedPairs};
        use crate::test_support_fixtures::prism_z;
        use geom_brep::OutwardNormal;
        use geom_core::{Point3, Tol};
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let o = Point3::new(0.0, 0.0, 0.0);
        let z = Vec3::new(0.0, 0.0, 1.0);
        let ray = |deg: f64| Vec3::new(deg.to_radians().cos(), deg.to_radians().sin(), 0.0);
        let sector = |start: Vec3<f64>, end: Vec3<f64>, normal: Vec3<f64>| BoolSector {
            carried: None,
            he: crate::entity::HalfEdgeKey::default(),
            start,
            end,
            start_reach: BoundSupport::Chord {
                base: o,
                far: o + start,
            },
            end_reach: BoundSupport::Chord {
                base: o,
                far: o + end,
            },
            face: crate::entity::FaceKey::default(),
            at_vertex: crate::star::StarFace::Tangent(OutwardNormal::from_chart(
                normal,
                geom_brep::FaceSense::ALONG,
            )),
            arm: geom_core::test_support::fixture_lever(1.0),
            bend: crate::bound_side::FaceBend::Plane,
        };
        let up = Vec3::new(0.0, 1.0, 0.0);
        let mut half_turn = [sector(z, ray(0.0), up), sector(ray(180.0), z, up)];
        half_turn[0].start_reach =
            BoundSupport::straight_bisector(geom_core::test_support::fixture_lever(1.0));
        half_turn[1].end_reach =
            BoundSupport::straight_bisector(geom_core::test_support::fixture_lever(1.0));
        let p = prism_z::<f64>(
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
            0.0,
            1.0,
            tol,
        );
        let declared = GluedPairs::<f64>::of_one_carrier(&Glue::none(), Default::default());
        // B's convex wedge counterclockwise about +z from `b1` to `b2`
        // (degrees), each face's corner counterclockwise about its
        // outward normal, which turns away from the wedge.
        let resolve = |b1: f64, b2: f64| {
            let (b1, b2) = (ray(b1), ray(b2));
            let b = [sector(z, b2, z.cross(b2)), sector(b1, z, b1.cross(z))];
            resolve_edge_edge(
                &half_turn,
                &b,
                &p.body,
                &p.body,
                BooleanOp::Union,
                &declared,
                band,
                [None, None],
                [&[], &[]],
                alone([&p.body, &p.body]),
                Wedge::at_bound(&half_turn, 0),
                Wedge::at_bound(&b, 0),
                None,
            )
        };
        let inside = resolve(200.0, 250.0).unwrap();
        assert!(inside.germ.is_none(), "{inside:?}");
        assert_eq!(
            inside.inside,
            [[false; 2], [true; 2]],
            "B lies within A's half-turn"
        );
        let outside = resolve(30.0, 80.0).unwrap();
        assert!(outside.germ.is_none(), "{outside:?}");
        assert_eq!(
            outside.inside, [[false; 2]; 2],
            "B lies outside A's half-turn"
        );
        let across = resolve(150.0, 250.0);
        assert!(
            matches!(
                across,
                Ok(EdgeEdge {
                    germ: Some(PairRecord { a: 0, b: 1, .. }),
                    ..
                })
            ),
            "B across A's face crosses it, on A's 0° half and B's 150° face: {across:?}"
        );
        // Two half-turns, given no line to meet along, have none.
        let neither = resolve_edge_edge(
            &half_turn,
            &half_turn,
            &p.body,
            &p.body,
            BooleanOp::Union,
            &declared,
            band,
            [None, None],
            [&[], &[]],
            alone([&p.body, &p.body]),
            Wedge::at_bound(&half_turn, 0),
            Wedge::at_bound(&half_turn, 0),
            None,
        );
        assert!(
            matches!(
                neither,
                Err(BooleanError::ClassificationInvariant {
                    what: "an edge-edge site's common line is an edge of neither solid"
                })
            ),
            "two bisectors and no line: {neither:?}"
        );
    }

    /// What the glue's record puts A's wall's edge on
    /// ([`recorded_wall_edge`]).
    #[derive(Clone, Copy, Debug)]
    enum OnRecord {
        /// B's wall, and B's wall's edge on A's: the walls are glued one
        /// carrier.
        TheWall,
        /// Another face of B.
        AnotherFace,
        /// Nothing.
        Nothing,
    }

    /// The face about the line that B has beside its wedge
    /// ([`recorded_wall_edge`]).
    #[derive(Clone, Copy, Debug)]
    enum FaceBeside {
        /// None.
        Nothing,
        /// One that A's vertex touches, on the plane that starts at the
        /// angle, its material the half turn from there.
        Held(f64),
        /// B's wall itself, folded at the line, its material the half turn
        /// above it, where B's wedge starts at another face.
        Wall,
    }

    /// Two tangents that run in their wall, square to the line.
    const ON: [(f64, f64); 2] = [(0.0, 0.0); 2];

    /// A's wedge about `+z` from `a.0` to `a.1` rad against B's from
    /// `b.0` to `b.1`, each convex and counterclockwise and starting at
    /// its wall, both walls on the plane `y = 0`, B with a face about the
    /// line `beside` its wedge. `mirrored` turns every angle `t` to `π − t`,
    /// where each wedge ends at its wall. The tangents of A's wall's edge and B's each stand `off` rad past
    /// the plane and lean `lean` rad toward the line (`tilts`), and A's wall
    /// stands off it too where the record does not put its edge on B's.
    fn recorded_wall_edge(
        a: (f64, f64),
        tilts: [(f64, f64); 2],
        b: (f64, f64),
        beside: FaceBeside,
        record: OnRecord,
        mirrored: bool,
    ) -> Result<EdgeEdge, BooleanError> {
        use crate::boolean::{Glue, GluedPair, GluedPairs};
        use crate::bound_side::{BoundCarriers, BoundCurve};
        use crate::test_support_fixtures::prism_z;
        use geom_brep::OutwardNormal;
        use geom_core::{Point3, Tol};
        use std::f64::consts::PI;
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let o = Point3::origin();
        let square =
            |w: f64| prism_z::<f64>(&[(0.0, 0.0), (w, 0.0), (w, 1.0), (0.0, 1.0)], 0.0, 1.0, tol);
        let (pa, pb) = (square(1.0), square(2.0));
        let (wall_a, wall_b) = (pa.side_faces[0], pb.side_faces[0]);
        let z = Vec3::unit_z();
        let ray = |t: f64| Vec3::new(t.cos(), t.sin(), 0.0);
        let turned = |t: f64| if mirrored { PI - t } else { t };
        let chord = |d: Vec3<f64>| BoundSupport::Chord {
            base: o,
            far: o + d,
        };
        let sector = |start: Vec3<f64>, end: Vec3<f64>, he, face| BoolSector {
            carried: None,
            he,
            start,
            end,
            start_reach: chord(start),
            end_reach: chord(end),
            face,
            at_vertex: crate::star::StarFace::Tangent(OutwardNormal::from_chart(
                start.cross(end).normalize(),
                geom_brep::FaceSense::ALONG,
            )),
            arm: geom_core::test_support::fixture_lever(1.0),
            bend: crate::bound_side::FaceBend::Plane,
        };
        // Each wedge's faces: its wall, and its far one. The bound that is
        // the wall's edge starts the wedge, and ends it mirrored.
        let near = usize::from(!mirrored);
        let wedge =
            |(from, to): (f64, f64), p: &crate::test_support_fixtures::Prism<f64>, wall, far| {
                let he = p.body.half_edges.keys().next().expect("a half-edge");
                if mirrored {
                    let (from, to) = (turned(to), turned(from));
                    [sector(z, ray(to), he, wall), sector(ray(from), z, he, far)]
                } else {
                    [sector(z, ray(to), he, far), sector(ray(from), z, he, wall)]
                }
            };
        // An unrecorded wall is a wall of its own, standing where its edge
        // does; the recorded one is on the plane, its edge's tangent alone
        // off it.
        let stands = match record {
            OnRecord::TheWall => a.0,
            OnRecord::AnotherFace | OnRecord::Nothing => a.0 + tilts[0].0,
        };
        let sa = wedge((stands, a.1), &pa, wall_a, pa.side_faces[2]);
        let mut sb = wedge(b, &pb, wall_b, pb.side_faces[2]).to_vec();
        let mut sa = sa.to_vec();
        // Where B's wall is the face beside its wedge, its wedge starts at a
        // face of its own.
        let (b_wall, b_from) = if let FaceBeside::Wall = beside {
            sb[near].face = pb.side_faces[1];
            sb.extend(wedge((0.0, PI), &pb, wall_b, wall_b));
            (2 + near, 0.0)
        } else {
            (near, b.0)
        };
        let walls = [(&mut sa[near], a.0), (&mut sb[b_wall], b_from)];
        for ((wall, stands), (off, lean)) in walls.into_iter().zip(tilts) {
            let dir = ray(turned(stands + off)) * lean.cos() + z * lean.sin();
            if mirrored {
                (wall.end, wall.end_reach) = (dir, chord(dir));
            } else {
                (wall.start, wall.start_reach) = (dir, chord(dir));
            }
        }
        let (on_b, on_a) = match record {
            OnRecord::TheWall => (vec![(Operand::B, wall_b)], vec![(Operand::A, wall_a)]),
            OnRecord::AnotherFace => (vec![(Operand::B, pb.top_face)], Vec::new()),
            OnRecord::Nothing => (Vec::new(), Vec::new()),
        };
        let carry = |s: &mut BoolSector<f64>, operand, recorded: Option<Vec<_>>| {
            let dir = if mirrored { s.end } else { s.start };
            let edge = recorded.map(|recorded| BoundCurve {
                carrier: geom::Curve3::line(o, geom_core::UnitVec3::along(dir)),
                params: (0.0, 1.0),
                from: geom_brep::curve_pair::SpanEnd::Start,
                recorded,
                rims: Vec::new(),
            });
            let (start, end) = if mirrored { (None, edge) } else { (edge, None) };
            s.carried = Some(std::sync::Arc::new(BoundCarriers {
                start,
                end,
                face: None,
                at: o,
                arm: None,
                clear: [false; 2],
                who: (operand, s.face),
            }));
        };
        for (k, s) in sa.iter_mut().enumerate() {
            carry(s, Operand::A, (k == near).then(|| on_b.clone()));
        }
        for (k, s) in sb.iter_mut().enumerate() {
            carry(s, Operand::B, (k == b_wall).then(|| on_a.clone()));
        }
        // The face's material is the half turn from its plane's start.
        let held_at = match beside {
            FaceBeside::Held(from) if mirrored => Some(-from),
            FaceBeside::Held(from) => Some(from),
            FaceBeside::Nothing | FaceBeside::Wall => None,
        };
        let held = held_at.map(|from| HeldFace {
            datum: super::super::vtxfac::PierceDatum {
                normal: OutwardNormal::from_chart(
                    Vec3::new(from.sin(), -from.cos(), 0.0),
                    geom_brep::FaceSense::ALONG,
                ),
                bend: crate::bound_side::FaceBend::Plane,
                lever: super::super::sectors::PierceLever::Everywhere(
                    super::super::sectors::NO_CURVATURE(),
                ),
            },
            operand: Operand::A,
            vertex: crate::entity::VertexKey::default(),
            face: crate::entity::FaceKey::default(),
            partner: crate::entity::VertexKey::default(),
        });
        let decls = Glue {
            pairs: vec![GluedPair::read(
                (&pa.body, wall_a),
                (&pb.body, wall_b),
                GlueClass::Continuation,
                band,
            )],
            ..Glue::none()
        };
        let declared = GluedPairs::of_one_carrier(&decls, [(wall_a, wall_b)].into_iter().collect());
        let folded = if let FaceBeside::Wall = beside {
            let wall = Wedge {
                flankers: [2, 3],
                edge: false,
            };
            vec![Folded::of(&sb, wall).expect("a plane")]
        } else {
            Vec::new()
        };
        resolve_edge_edge(
            &sa,
            &sb,
            &pa.body,
            &pb.body,
            BooleanOp::Union,
            &declared,
            band,
            [None, held],
            [&[], &folded],
            alone([&pa.body, &pb.body]),
            Wedge {
                flankers: [0, 1],
                edge: true,
            },
            Wedge {
                flankers: [0, 1],
                edge: true,
            },
            None,
        )
    }

    /// **An edge the glue's record puts on a wall is on it, whatever its
    /// tangent measures** (`crates/topo/README.md`, C4): A's wall's edge
    /// along B's wall, its tangent `±29 ε` off the wall's plane over its
    /// reach, reads as the edge that lies on the plane does. The record
    /// vouches for the wall it names alone: with the record naming another
    /// face of B, or none, the same edge is measured, and lies on the side
    /// it is on.
    #[test]
    fn an_edge_recorded_on_a_wall_is_on_it_whatever_its_tangent_measures() {
        let band = Band::linear(geom_core::Tol::witness()).unwrap();
        let tilt = 2.9 * band.escalate();
        let (a, b) = ((0.0, 1.0), (0.0, 1.5));
        let on = recorded_wall_edge(a, ON, b, FaceBeside::Nothing, OnRecord::TheWall, false)
            .expect("the exact edge reads");
        for t in [tilt, -tilt] {
            let got = recorded_wall_edge(
                a,
                [(t, 0.0), (0.0, 0.0)],
                b,
                FaceBeside::Nothing,
                OnRecord::TheWall,
                false,
            )
            .expect("on the wall");
            assert_eq!(
                format!("{got:?}"),
                format!("{on:?}"),
                "tilted {t:e} and recorded on the wall"
            );
            for record in [OnRecord::AnotherFace, OnRecord::Nothing] {
                let EdgeEdge {
                    inside: [a_in, _], ..
                } = recorded_wall_edge(
                    a,
                    [(t, 0.0), (0.0, 0.0)],
                    b,
                    FaceBeside::Nothing,
                    record,
                    false,
                )
                .unwrap_or_else(|e| panic!("{record:?} at {t:e} is measured: {e:?}"));
                assert_eq!(a_in[1], t > 0.0, "{record:?} at {t:e}: the side it is on");
            }
        }
    }

    /// **A recorded edge is ordered by where it lies in its wall, and not by
    /// its tangent**: B's far face stands `25 ε` short of the wall's plane,
    /// half a turn round, where A's wall goes on, so the edge lies outside B.
    /// Its tangent `60 ε` off, on B's side, measures inside B. So it is where
    /// B's nearer matter is a face that the line runs inside.
    #[test]
    fn a_recorded_edge_is_ordered_by_its_place_in_its_wall() {
        use std::f64::consts::PI;
        let band = Band::linear(geom_core::Tol::witness()).unwrap();
        let (short, off) = (2.5 * band.escalate(), 6.0 * band.escalate());
        for (a, off, b, held) in [
            ((PI, PI + 1.0), -off, (0.0, PI - short), FaceBeside::Nothing),
            ((0.0, 1.0), -off, (0.0, 1.5), FaceBeside::Held(PI - short)),
        ] {
            let read = |off, record| {
                let EdgeEdge {
                    inside: [a_in, _], ..
                } = recorded_wall_edge(a, [(off, 0.0), (0.0, 0.0)], b, held, record, false)
                    .unwrap_or_else(|e| panic!("{held:?}, {off:e}, {record:?}: {e:?}"));
                a_in[1]
            };
            let on = read(0.0, OnRecord::TheWall);
            if matches!(held, FaceBeside::Nothing) {
                assert_ne!(read(off, OnRecord::Nothing), on, "the premise");
            }
            assert_eq!(read(off, OnRecord::TheWall), on, "{held:?}");
        }
    }

    /// **Two recorded edges off their wall are read as on it wherever they
    /// are read**, as the direction ordered and as the bound of its own
    /// solid's wall: the site answers what it answers for tangents in the
    /// wall that lean toward the line alike, and refuses where it refuses
    /// them. The tangents stand `±29 ε` off, one or both, each way, leaning
    /// up to half a radian. The far faces stand `12 ε` or `60 ε` off the
    /// wall's plane, or clear of it, with and without a face that the line
    /// runs inside. At `12 ε` a tangent as it measures crosses the other
    /// solid's face.
    #[test]
    fn two_recorded_edges_off_their_wall_answer_as_on_it() {
        use std::f64::consts::PI;
        let band = Band::linear(geom_core::Tol::witness()).unwrap();
        let [near, tilt, clear] = [1.2, 2.9, 6.0].map(|x| x * band.escalate());
        let (mut answered, mut refused) = (0, 0);
        for (a, b, held, mirrored) in [
            (near, 2.0 * PI - near, FaceBeside::Nothing),
            (PI - near, PI + near, FaceBeside::Nothing),
            (PI + near, PI - near, FaceBeside::Nothing),
            (1.0, 2.0 * PI - near, FaceBeside::Nothing),
            (1.0, PI - near, FaceBeside::Nothing),
            (1.0, PI - clear, FaceBeside::Nothing),
            (PI + near, PI + clear, FaceBeside::Nothing),
            (PI - near, 1.5, FaceBeside::Nothing),
            (1.0, 1.5, FaceBeside::Held(PI - near)),
            (1.0, 1.5, FaceBeside::Held(PI - clear)),
            (1.0, 1.5, FaceBeside::Held(2.5)),
        ]
        .into_iter()
        .flat_map(|(a, b, held)| [false, true].map(|mirrored| (a, b, held, mirrored)))
        {
            let read = |tilts| {
                recorded_wall_edge((0.0, a), tilts, (0.0, b), held, OnRecord::TheWall, mirrored)
            };
            for lean in [0.0, tilt, -0.5] {
                let on = read([(0.0, lean), (0.0, -lean)]);
                for (ta, tb) in [
                    (1.0, -1.0),
                    (-1.0, 1.0),
                    (0.0, 1.0),
                    (0.0, -1.0),
                    (1.0, 0.0),
                ] {
                    let at = format!(
                        "A to {a}, B to {b}, {held:?}, off {ta}, {tb}, lean {lean}, mirrored {mirrored}"
                    );
                    match (read([(ta * tilt, lean), (tb * tilt, -lean)]), &on) {
                        (Ok(got), Ok(on)) => {
                            assert_eq!(format!("{got:?}"), format!("{on:?}"), "{at}");
                            answered += 1;
                        }
                        (Err(got), Err(on)) => {
                            let invariant = |e: &BooleanError| {
                                matches!(e, BooleanError::ClassificationInvariant { .. })
                            };
                            assert!(!invariant(&got) && !invariant(on), "{at}: {got:?}");
                            refused += 1;
                        }
                        (got, on) => panic!("{at}: {got:?}, on the wall {on:?}"),
                    }
                }
            }
        }
        assert!(answered > 0 && refused > 0, "{answered}, {refused}");
    }

    /// **A recorded edge of a face folded at the line is laid in it**: B's
    /// wall holds the line beside B's wedge, and A's wedge stands on it, `25 ε`
    /// wide, inside the matter above it. The tangent of the wall's edge `60 ε`
    /// off, on A's side, puts all of A's wedge below the wall. The site reads
    /// what it reads for a tangent in the wall, each way round.
    #[test]
    fn a_folded_faces_recorded_edge_is_laid_in_it() {
        let band = Band::linear(geom_core::Tol::witness()).unwrap();
        let (thin, off) = (2.5 * band.escalate(), 6.0 * band.escalate());
        for mirrored in [false, true] {
            let read = |off| {
                recorded_wall_edge(
                    (0.0, thin),
                    [(0.0, 0.0), (off, 0.0)],
                    (4.0, 4.5),
                    FaceBeside::Wall,
                    OnRecord::TheWall,
                    mirrored,
                )
            };
            let EdgeEdge {
                inside: [a_in, _], ..
            } = read(0.0).expect("the exact edge reads");
            assert!(a_in[usize::from(mirrored)], "A's far face is inside B");
            for off in [off, -off] {
                assert_eq!(
                    format!("{:?}", read(off)),
                    format!("{:?}", read(0.0)),
                    "off {off:e}, mirrored {mirrored}"
                );
            }
        }
    }

    /// **A recorded edge whose tangent is worth nothing refuses**: laid in
    /// its wall, it has to stand clear of the line by as much as its
    /// tangent stands off the wall, to either side. A tangent past an eighth of a turn off
    /// the wall does not, nor one `20 ε` from the line and `29 ε` off the
    /// wall; `40 ε` from the line does.
    #[test]
    fn a_recorded_edge_no_clearer_of_the_line_than_its_error_refuses() {
        use std::f64::consts::{FRAC_PI_2, PI};
        let band = Band::linear(geom_core::Tol::witness()).unwrap();
        let [near, tilt, clear] = [2.0, 2.9, 4.0].map(|x| x * band.escalate());
        // A tangent `x` along the wall from the line and `y` off the wall.
        let by_the_line = |x: f64, y: f64| (y.atan2(x), FRAC_PI_2 - x.hypot(y));
        for (tilt, refuses) in [
            ((0.2 * PI, 0.0), false),
            ((0.3 * PI, 0.0), true),
            (by_the_line(clear, tilt), false),
            (by_the_line(near, tilt), true),
        ]
        .into_iter()
        .flat_map(|((off, lean), refuses)| [off, -off].map(|off| ((off, lean), refuses)))
        {
            let got = recorded_wall_edge(
                (0.0, 1.0),
                [tilt, (0.0, 0.0)],
                (0.0, 1.5),
                FaceBeside::Nothing,
                OnRecord::TheWall,
                false,
            );
            let by_line = matches!(
                got,
                Err(BooleanError::LineMaterialUnread {
                    why: super::super::LineUnread::EdgeByLine,
                    ..
                })
            );
            assert!(
                by_line == refuses && got.is_err() == refuses,
                "{tilt:?}: {got:?}"
            );
        }
    }

    fn rec(a: usize, b: usize, sa: (SideCode, SideCode), sb: (SideCode, SideCode)) -> PairRecord {
        PairRecord {
            a,
            b,
            sa,
            sb,
            intersect: true,
            coincident: None,
            ray: None,
            unplaced: None,
            silent: [false; 2],
        }
    }

    /// **An edge-edge membership tie offers a declaration only where one
    /// the door admits would settle it** (the second review's probe P2,
    /// adopted). Two quarter-turn corners along a common line `z`, A's
    /// under the plane `y = 0` and B's over it, each with a flank along
    /// `x` in that plane, B's bounds at an arm short enough that where
    /// A's flank lies in B's is in band, and at a zero-band arm (a
    /// decided zero refuses as the same question, with its margin, on the
    /// frame's escalation log):
    ///
    /// - **planar flanks** (two prisms' shared side plane): the door
    ///   verifies `Rest` there, and the tie refuses the declared pair
    ///   all the same; it glues them under no `Tangent`. No
    ///   admitted declaration settles it, so none is offered, and the
    ///   refusal ends in the corner's lever. The flanks overlap on this
    ///   side, so a smaller tolerance leads to the door asking whether
    ///   they are one face: the tolerance their arm gives is offered to
    ///   the declared `Rest` pair alone (executed: `offer_rows`'
    ///   `flanks_along_a_short_arm` and its `_declared_rest` twin).
    /// - **curved flanks** (a cylinder resting on a plane along the
    ///   line): the door refuses `Tangent` there
    ///   (`glue::decided_glue` glues them under no `Tangent`), so no
    ///   declaration is offered;
    ///   either sense goes on to the curved flank, which the Boolean
    ///   cannot yet meet (executed: `offer_rows`'
    ///   `membership_along_a_curved_flank`), so no tolerance is offered
    ///   either, and the refusal ends in the corner's lever alone.
    #[test]
    fn an_edge_edge_membership_tie_offers_a_declaration_only_where_one_settles_it() {
        use super::super::sectors::BoundSupport;
        use crate::boolean::{BooleanDecision, Glue, GluedPair, GluedPairs};
        use crate::entity::FaceKey;
        use crate::test_support_fixtures::prism_z;
        use geom_brep::OutwardNormal;
        use geom_core::k_stats::Bracket;
        use geom_core::{Point3, Tol};
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let o = Point3::new(0.0, 0.0, 0.0);
        let (x, y, z) = (
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        );
        // Each corner's face counterclockwise about its outward normal,
        // its bounds at `reach`.
        let sector =
            |start: Vec3<f64>, end: Vec3<f64>, reach: f64, arm: f64, face: FaceKey| BoolSector {
                carried: None,
                he: crate::entity::HalfEdgeKey::default(),
                start,
                end,
                start_reach: BoundSupport::Chord {
                    base: o,
                    far: o + start * reach,
                },
                end_reach: BoundSupport::Chord {
                    base: o,
                    far: o + end * reach,
                },
                face,
                at_vertex: crate::star::StarFace::Tangent(OutwardNormal::from_chart(
                    start.cross(end),
                    geom_brep::FaceSense::ALONG,
                )),
                arm: geom_core::test_support::fixture_lever(arm),
                bend: crate::bound_side::FaceBend::Plane,
            };
        let run = |a: (&crate::body::Body<f64>, FaceKey),
                   b: (&crate::body::Body<f64>, FaceKey),
                   arm: f64,
                   class: Option<GlueClass>| {
            let sa = [sector(z, x, 1.0, arm, a.1), sector(-y, z, 1.0, arm, a.1)];
            let sb = [sector(z, y, arm, arm, b.1), sector(x, z, arm, arm, b.1)];
            let decls = Glue {
                pairs: class
                    .map(|class| vec![GluedPair::read(a, b, class, band)])
                    .unwrap_or_default(),
                ..Glue::none()
            };
            let one = crate::boolean::verify_glued_contacts(a.0, b.0, &decls, band)
                .expect("the door verifies the declaration");
            let declared = GluedPairs::build(&decls, one, a.0, b.0, Default::default(), band)
                .expect("the declared faces' extents read");
            resolve_edge_edge(
                &sa,
                &sb,
                a.0,
                b.0,
                BooleanOp::Union,
                &declared,
                band,
                [None, None],
                [&[], &[]],
                alone([a.0, b.0]),
                Wedge::at_bound(&sa, 0),
                Wedge::at_bound(&sb, 0),
                None,
            )
        };
        let mid = (band.zero() + band.escalate()) / 2.0;
        let arms = [
            // In band the escalation is the question's that read the wedge
            // (`Sector::place`); a decided zero's is minted outside it.
            (mid, "an in-band arm", LinkRead::InSector),
            (0.5 * band.zero(), "a zero-band arm", LinkRead::Wedge),
        ];

        // Planar flanks: two unit prisms side by side on the plane x = 1.
        let pa = prism_z::<f64>(
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
            0.0,
            1.0,
            tol,
        );
        let pb = prism_z::<f64>(
            &[(1.0, 0.0), (2.0, 0.0), (2.0, 1.0), (1.0, 1.0)],
            0.0,
            1.0,
            tol,
        );
        let (fa, fb) = (pa.side_faces[1], pb.side_faces[3]);
        assert!(
            matches!(
                crate::boolean::rest_pair_verdict(&pa.body, fa, &pb.body, fb, band),
                Ok(crate::contact::RestVerdict::Rest(_))
            ),
            "the door verifies Rest on the planar flanks"
        );
        assert!(
            !crate::boolean::glue::decided_glue(
                &crate::face_boxes::Indexed::fresh(&pa.body, band),
                &crate::face_boxes::Indexed::fresh(&pb.body, band),
                &crate::boolean::Glue::none(),
                band
            )
            .expect("the door reads every pair")
            .pairs
            .iter()
            .any(|p| (p.a, p.b) == (fa, fb) && p.class() == Some(GlueClass::Tangent)),
            "the glue door glues the planar flanks under no Tangent"
        );
        for (arm, label, asked) in arms {
            for (class, read) in [
                (None, DeclarationRead::Moot),
                (
                    Some(GlueClass::Rest),
                    DeclarationRead::Spent(GlueClass::Rest),
                ),
            ] {
                let bracket = Bracket::open();
                let err =
                    run((&pa.body, fa), (&pb.body, fb), arm, class).expect_err("the tie refuses");
                let log = bracket.finish();
                let Some((decision, diag)) = err.escalated() else {
                    panic!("{label}, {class:?}: an escalation: {err:?}");
                };
                assert_eq!(
                    decision,
                    BooleanDecision::Coincidence(Coincide::FlankSense, read),
                    "{label}, {class:?}"
                );
                assert_eq!(diag.predicate, LinkRead::Wedge.erased(), "{label}");
                assert_eq!(
                    diag.margin.diagnostic_f64_for_error_text().value(),
                    Some(arm),
                    "{label}: the margin the funnel read rides the payload"
                );
                assert!(
                    log.escalations.iter().any(|e| {
                        e.source.predicate == asked.erased() && e.source.margin == diag.margin
                    }),
                    "{label}: the refusal is on the frame's escalation log"
                );
                let text = err.render(geom_brep::recourse::Reading::Build);
                let lever = "make the edges at the corner where the two faces meet span clearly \
                             more than the tolerance";
                // The sized ending is the margin's own sentence for this
                // decision's words; the moot declaration ends in the lever.
                let ending = match class {
                    None => format!("Recourse: {lever}"),
                    Some(_) => geom_core::MarginDiag::value(arm).sized_recourse(
                        band,
                        geom_core::SizedWords {
                            lever,
                            size: "length of the corner's shorter edge",
                            passes: geom_core::SizedPass::NonZero,
                            no_size: None,
                            unreadable: geom_core::UNREADABLE_MARGIN_NOTE,
                            refused: geom_core::RefusedReading::AsShown,
                        },
                    ),
                };
                assert!(
                    !text.contains("declare") && text.ends_with(&ending),
                    "{label}, {class:?}: {text}"
                );
            }
        }

        // Curved flanks: a unit cylinder along z resting on the plane
        // y = 0, tangent along the common line.
        let (ca, fca) = face_on(geom::Surface::Cylinder {
            frame: geom::Frame::new(Point3::new(0.0, 1.0, 0.0), z, x),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        });
        let (cb, fcb) = face_on(crate::test_support_fixtures::plane(&[o, o + x, o + z], tol));
        // Two skeletal faces, each a ruled carrier whose outer loop is a
        // lone vertex, have no cover, so no consumed extent: the glue door
        // reads no carrier verdict over them, glues nothing, and leaves
        // the pair to the stage that meets it.
        let none = crate::boolean::Glue::none();
        let (ia, ib) = [&ca, &cb]
            .map(|body| crate::face_boxes::Indexed::fresh(body, band))
            .into();
        let glued = crate::boolean::glue::decided_glue(&ia, &ib, &none, band)
            .expect("an uncovered pair is left unread, not refused");
        assert!(
            glued.pairs.is_empty(),
            "no pair is glued over faces with no cover: {glued:?}"
        );
        for (arm, label, _) in arms {
            let err = run((&ca, fca), (&cb, fcb), arm, None).expect_err("the tie refuses");
            let Some((decision, _)) = err.escalated() else {
                panic!("{label}: an escalation: {err:?}");
            };
            assert_eq!(
                decision,
                BooleanDecision::Coincidence(Coincide::CurvedFlankSense, DeclarationRead::Moot),
                "{label}"
            );
            assert!(
                err.render(geom_brep::recourse::Reading::Build).ends_with(
                    "Recourse: reshape the parts so the faces along that edge are planes that \
                     only touch there"
                ),
                "{label}: {err_at}",
                err_at = err.render(geom_brep::recourse::Reading::Build)
            );
        }
    }

    /// **Two bound directions at an edge event are grouped at their
    /// corners' own arm**: two corners along a common line `z`, both of
    /// whose arms are an in-band length, mention the same direction. The
    /// grouping reads their sense at those arms, where it cannot tell,
    /// and refuses as the corner's sense; metered at a metre it would read
    /// the sense and go on to the membership.
    #[test]
    fn edge_event_mentions_are_grouped_at_their_corners_arm() {
        use super::super::sectors::BoundSupport;
        use crate::boolean::{BooleanDecision, Glue, GluedPairs};
        use geom_brep::OutwardNormal;
        use geom_core::{Point3, Tol};
        let band = Band::linear(Tol::witness()).unwrap();
        let o = Point3::new(0.0, 0.0, 0.0);
        let (x, y, z) = (
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        );
        let arm = (band.zero() + band.escalate()) / 2.0;
        let sector = |start: Vec3<f64>, end: Vec3<f64>| BoolSector {
            carried: None,
            he: crate::entity::HalfEdgeKey::default(),
            start,
            end,
            start_reach: BoundSupport::Chord {
                base: o,
                far: o + start,
            },
            end_reach: BoundSupport::Chord {
                base: o,
                far: o + end,
            },
            face: crate::entity::FaceKey::default(),
            at_vertex: crate::star::StarFace::Tangent(OutwardNormal::from_chart(
                y,
                geom_brep::FaceSense::ALONG,
            )),
            arm: geom_core::test_support::fixture_lever(arm),
            bend: crate::bound_side::FaceBend::Plane,
        };
        let corner = [sector(z, x), sector(x, z)];
        let mut records = vec![rec(0, 0, (On, Out), (On, Out))];
        let mut first_read = records.clone();
        let declared = GluedPairs::<f64>::of_one_carrier(&Glue::none(), Default::default());
        let body = crate::body::Body::<f64>::new();
        let err = recl_edges(
            &mut records,
            &mut first_read,
            &corner,
            &corner,
            &body,
            &body,
            BooleanOp::Union,
            &declared,
            band,
            &Reversed::default(),
            [None, None],
            alone([&body, &body]),
            &mut Vec::new(),
            &Default::default(),
        )
        .expect_err("the sense at an in-band arm refuses");
        let Some((decision, diag)) = err.escalated() else {
            panic!("an escalation: {err:?}");
        };
        assert_eq!(
            decision,
            BooleanDecision::DirectionSense,
            "{err_at}",
            err_at = err.render(geom_brep::recourse::Reading::Build)
        );
        assert_eq!(
            diag.margin.diagnostic_f64_for_error_text().value(),
            Some(arm),
            "the sense is metered at the corners' arm"
        );
    }

    /// **A curved flank pair tied at first order is decided alike at the
    /// edge-sector and the edge-edge sites, by its descent**, undeclared:
    /// A's quarter-turn corner about the line `z` (faces on the planes
    /// `y = 0` and `x = 0`, its material `x > 0, y < 0`), and B's corner
    /// about the same line, a face on the plane at 135° and a bore's wall
    /// (the cylinder about `(0, −1)`, B's material outside it) tangent to
    /// A's plane `y = 0` along the line. Each solid's flank there lies in
    /// the other's face's tangent plane: B's along the bore's circle,
    /// bending into A; A's along `x`, which the bore bends away from. The
    /// edge-sector site reads each flank against the other's face on the
    /// band ([`flank_read`]), the edge-edge site hands the line cone the
    /// same reading on the cone's own ([`sheet_side`]), and the cone's
    /// membership is that side's: each flank in the other's material, a
    /// germ. Read at first order alone (the flank's tangent ray on the
    /// face's plane) it would be the coincidence lump's, which cannot meet
    /// a plane and a cylinder.
    #[test]
    fn a_curved_flank_pair_tied_at_first_order_reads_alike_at_both_sites() {
        use super::super::sectors::BoundSupport;
        use crate::boolean::{Glue, GluedPairs};
        use geom_brep::{ConicBend, OutwardNormal};
        use geom_core::{Point3, Tol};
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let o = Point3::new(0.0, 0.0, 0.0);
        let (x, y, z) = (
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        );
        let (pa, fa) = face_on(crate::test_support_fixtures::plane(&[o, o + x, o + z], tol));
        let bore = geom::Surface::Cylinder {
            frame: geom::Frame::new(Point3::new(0.0, -1.0, 0.0), z, y),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        // A bore: the material outside the cylinder.
        let bend_b = crate::bound_side::FaceBend::at(&bore, geom_brep::FaceSense::AGAINST, o);
        let (cb, fb) = face_on(bore);
        // The bore's circle through the point, leaving along `x`.
        let circle = geom::Curve3::circle(
            Point3::new(0.0, -1.0, 0.0),
            -z,
            geom_core::Size::fixture(1.0),
            y,
        );
        let span = std::f64::consts::FRAC_PI_4;
        let extent = geom_brep::edge_extent_inf(&circle, 0.0, span);
        let tangent = circle.deriv(0.0);
        let arc = (
            tangent.normalize() * extent.length(),
            BoundSupport::Conic {
                extent,
                reach: geom_brep::LeverBounds::Exact(extent),
                bend: ConicBend::of(&circle, tangent, circle.deriv2(0.0), span),
                arc: crate::bound_side::ConicArc::on(&circle, 0.0, span),
            },
        );
        let chord = |d: Vec3<f64>| {
            (
                d,
                BoundSupport::Chord {
                    base: o,
                    far: o + d,
                },
            )
        };
        let sector = |(start, start_reach): (Vec3<f64>, BoundSupport<f64>),
                      (end, end_reach): (Vec3<f64>, BoundSupport<f64>),
                      face,
                      bend| BoolSector {
            carried: None,
            he: crate::entity::HalfEdgeKey::default(),
            start,
            end,
            start_reach,
            end_reach,
            face,
            at_vertex: crate::star::StarFace::Tangent(OutwardNormal::from_chart(
                start.cross(end).normalize(),
                geom_brep::FaceSense::ALONG,
            )),
            arm: geom_core::test_support::fixture_lever(1.0),
            bend,
        };
        let plane = crate::bound_side::FaceBend::Plane;
        let sa = [
            sector(chord(z), chord(x), fa, plane),
            sector(chord(-y), chord(z), fa, plane),
        ];
        let d2 = Vec3::new(-1.0, 1.0, 0.0).normalize();
        let sb = [
            sector(chord(z), chord(d2), fb, plane),
            sector(arc, chord(z), fb, bend_b),
        ];
        // The edge-sector site: each flank against the other's face.
        let b_flank = flank_read(&sb, 1, true, &sa[0], None, band).expect("B's flank reads");
        let a_flank = flank_read(&sa, 0, false, &sb[1], None, band).expect("A's flank reads");
        for (what, read) in [("B's bore flank", b_flank), ("A's flank along x", a_flank)] {
            assert!(read.tie.is_some(), "{what} ties at first order");
            assert_eq!(read.code, In, "{what} descends into the other's material");
        }
        // The edge-edge site: the same reading, handed to each line cone.
        let declared = GluedPairs::<f64>::of_one_carrier(&Glue::none(), Default::default());
        let EdgeEdge {
            germ,
            inside: [a_in, b_in],
            ..
        } = resolve_edge_edge(
            &sa,
            &sb,
            &pa,
            &cb,
            BooleanOp::Union,
            &declared,
            band,
            [None, None],
            [&[], &[]],
            alone([&pa, &cb]),
            Wedge::at_bound(&sa, 0),
            Wedge::at_bound(&sb, 0),
            None,
        )
        .expect("the curved flank pair reads by its descent");
        assert_eq!(
            (a_in[0], b_in[1]),
            (true, true),
            "each tied flank lies in the other's material, as the edge-sector site reads it"
        );
        assert_eq!(
            (a_in[1], b_in[0]),
            (false, false),
            "the flanks decided at first order lie outside"
        );
        assert!(
            germ.is_some(),
            "each solid crosses the other along the line"
        );
    }

    /// **A sheet's side is read over the distance between the two
    /// vertices**: A's quarter-turn corner about the line `z` under its
    /// face on `y = 0` (outward `+y`), and B's corner over it, B's face on
    /// that plane, face to face with A's, its flank dipped under A's face
    /// by `d`, B's vertex `tie` up the line from A's, on a band with
    /// `K = 1.4`. Flush at one point, the flank lies on A's face, and the
    /// pair, which no glue backs, refuses on the flank's own tie, Zero.
    /// Dipped `1.5·zero` at one point, the band decides the flank into A's
    /// material and A's along the plane into B's, so each solid crosses the
    /// other: halfway along either sheet the two are one within the band, and
    /// at the sheet's own edge they are not. Dipped `1.2·zero` at one point, in
    /// band, the reading hands no side and the cone reads the flank in band of
    /// A's face: its side. With the tie `0.9·zero`, the band decides the dip
    /// and the tie as slack does not: the flank's side is unresolved, so it
    /// lies on A's face to the orders read, and the corner refuses on what put
    /// it there: the dip moved by the slack either way, `[d − s, d + s]`, which
    /// straddles the band.
    #[test]
    fn a_sheets_side_decided_within_the_cones_tie_is_the_corners() {
        use super::super::sectors::BoundSupport;
        use crate::boolean::{BooleanDecision, Glue, GluedPairs};
        use geom_brep::OutwardNormal;
        use geom_core::{Point3, Tol};
        let tol = Tol::witness();
        let zero = Band::linear(tol).unwrap().zero();
        let band = Band::new(zero, 1.4 * zero).unwrap();
        let o = Point3::new(0.0, 0.0, 0.0);
        let (x, y, z) = (
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        );
        // A under the plane `y = 0` and B over it, each with a face on it.
        let block = |y: [f64; 2]| {
            let corners = [(0.0, y[0]), (1.0, y[0]), (1.0, y[1]), (0.0, y[1])];
            crate::test_support::prism_z::<f64>(&corners, 0.0, 1.0, tol)
        };
        let (pa, pb) = (block([-1.0, 0.0]), block([0.0, 1.0]));
        let (fa, fb) = (pa.side_faces[2], pb.side_faces[0]);
        let (pa, pb) = (pa.body, pb.body);
        let sector =
            |body: &crate::Body<f64>, base: Point3<f64>, start: Vec3<f64>, end, face| BoolSector {
                carried: None,
                he: body.half_edges.keys().next().unwrap(),
                start,
                end,
                start_reach: BoundSupport::Chord {
                    base,
                    far: base + start,
                },
                end_reach: BoundSupport::Chord {
                    base,
                    far: base + end,
                },
                face,
                at_vertex: crate::star::StarFace::Tangent(OutwardNormal::from_chart(
                    start.cross(end).normalize(),
                    geom_brep::FaceSense::ALONG,
                )),
                arm: geom_core::test_support::fixture_lever(1.0),
                bend: crate::bound_side::FaceBend::Plane,
            };
        let sa = [sector(&pa, o, z, x, fa), sector(&pa, o, -y, z, fa)];
        let declared = GluedPairs::<f64>::of_one_carrier(&Glue::none(), Default::default());
        let run = |tie: f64, d: f64| {
            let at = o + z * tie;
            let flank = Vec3::new(1.0, -d, 0.0).normalize();
            let sb = [sector(&pb, at, z, -x, fb), sector(&pb, at, flank, z, fb)];
            resolve_edge_edge(
                &sa,
                &sb,
                &pa,
                &pb,
                BooleanOp::Union,
                &declared,
                band,
                [None, None],
                [&[], &[]],
                alone([&pa, &pb]),
                Wedge::at_bound(&sa, 0),
                Wedge::at_bound(&sb, 0),
                None,
            )
        };
        let refused = |tie: f64, d: f64| run(tie, d).expect_err("a typed refusal");
        // The corner's own reading: its predicate, and the sign it rejected.
        let corner = |read: &BooleanError| match read {
            BooleanError::Escalated(asked) => {
                let diag = asked.reading();
                matches!(
                    asked.decision(),
                    BooleanDecision::Coincidence(Coincide::CornerBound, _)
                )
                .then(|| (diag.predicate, diag.margin.rejected_sign()))
            }
            _ => None,
        };
        let flush = refused(0.0, 0.0);
        assert_eq!(
            corner(&flush),
            Some((
                BoundSideRead::ChordSide.erased(),
                Some(geom_core::Sign::Zero)
            )),
            "flush, the flank's tie, Zero: {flush:?}"
        );
        // Dipped in band at one point: no side, so the cone reads the flank
        // in band of A's face, that side, not the corner's.
        let in_band = refused(0.0, 1.2 * zero);
        assert!(
            matches!(
                &in_band,
                BooleanError::Escalated(asked) if matches!(
                    asked.decision(),
                    BooleanDecision::Coincidence(Coincide::SectorSide, _)
                )
            ),
            "dipped in band, the flank's side: {in_band:?}"
        );
        let EdgeEdge {
            germ: dipped,
            inside,
            ..
        } = run(0.0, 1.5 * zero).expect("dipped at one point, decided");
        assert!(dipped.is_some(), "{dipped:?}");
        assert_eq!(
            inside,
            [[true, false], [false, true]],
            "the two flanks along the plane, each in the other's material"
        );
        let slack = refused(0.9 * zero, 1.5 * zero);
        assert_eq!(
            corner(&slack),
            Some((BooleanSiteRead::CornerSideSlackStraddle.erased(), None)),
            "dipped within the slack, on the face to the orders read: the dip moved by the \
             slack either way straddles the band: {slack:?}"
        );
        // The straddle encloses the dip's reading over the slack either
        // way: the flank dips under A's face, `d = −1.5·zero` as the side
        // is read, so `[d − s, d + s] = [−2.4·zero, −0.6·zero]`, whose upper end
        // the band reads Zero.
        let geom_core::ErrorTextReading::Enclosure { lo, hi } = (match &slack {
            BooleanError::Escalated(asked) => {
                asked.reading().margin.diagnostic_f64_for_error_text()
            }
            other => panic!("an escalation: {other:?}"),
        }) else {
            panic!("an enclosure: {slack:?}");
        };
        assert!(
            (lo - -2.4 * zero).abs() < 1e-3 * zero && (hi - -0.6 * zero).abs() < 1e-3 * zero,
            "the straddle's enclosure is the dip over the slack: [{lo:e}, {hi:e}]"
        );
    }

    /// A line edge's bound out of `base` to `base + v`.
    fn chord(base: geom_core::Point3<f64>, v: Vec3<f64>) -> Rep<f64> {
        let far = base + v;
        (v.normalize(), BoundSupport::Chord { base, far })
    }

    /// A sector on the plane its two bounds span.
    fn plane_sector(
        (he, face): (crate::entity::HalfEdgeKey, crate::entity::FaceKey),
        (start, start_reach): Rep<f64>,
        (end, end_reach): Rep<f64>,
    ) -> BoolSector<f64> {
        BoolSector {
            carried: None,
            he,
            start,
            end,
            start_reach,
            end_reach,
            face,
            at_vertex: crate::star::StarFace::Tangent(geom_brep::OutwardNormal::from_chart(
                start.cross(end).normalize(),
                geom_brep::FaceSense::ALONG,
            )),
            arm: geom_core::test_support::fixture_lever(1.0),
            bend: crate::bound_side::FaceBend::Plane,
        }
    }

    /// **A touching pair speaks for a ray of the touch only where both its
    /// sectors hold it** ([`spoken`]), read on sectors in the plane `x = 0`, B's
    /// normal opposite A's or along it, their bounds at these degrees and the
    /// touch along the `On`s.
    #[test]
    fn a_touching_pair_speaks_for_the_rays_both_its_sectors_hold() {
        use crate::entity::{FaceKey, HalfEdgeKey};
        fn turned<T>([a, b]: [T; 2], swap: bool) -> [T; 2] {
            if swap { [b, a] } else { [a, b] }
        }
        let band = Band::linear(geom_core::Tol::witness()).unwrap();
        let sector = |bounds: [f64; 2]| {
            let [start, end] = bounds.map(|deg| {
                let (sin, cos) = deg.to_radians().sin_cos();
                chord(geom_core::Point3::origin(), Vec3::new(0.0, cos, sin))
            });
            plane_sector((HalfEdgeKey::default(), FaceKey::default()), start, end)
        };
        for (what, a, b, opposed, want) in [
            (
                "opposite rays, the overlap off both",
                ([-45.0, 90.0], (Out, On)),
                ([0.0, -90.0], (Out, On)),
                true,
                None,
            ),
            (
                "opposite rays, one face within the other's solid",
                ([-45.0, 90.0], (Out, On)),
                ([-90.0, 0.0], (On, In)),
                false,
                None,
            ),
            (
                "opposite rays, the faces crossing between them",
                ([-45.0, 90.0], (Out, On)),
                ([0.0, -90.0], (In, On)),
                true,
                Some([true, true]),
            ),
            (
                "one ray",
                ([-90.0, 45.0], (On, Out)),
                ([0.0, -90.0], (Out, On)),
                true,
                Some([false, false]),
            ),
            (
                "a ray inside the other's sector",
                ([-45.0, 90.0], (Out, On)),
                ([120.0, 0.0], (In, Out)),
                true,
                Some([false, false]),
            ),
            (
                "a ray outside the other's sector, which has no `On`: as read",
                ([-60.0, 90.0], (Out, On)),
                ([0.0, -120.0], (In, Out)),
                true,
                Some([false, false]),
            ),
            (
                "a ray inside the other's sector, whose cut is on by its short reach",
                ([135.0, 270.0], (Out, On)),
                ([315.0, 180.0], (On, Out)),
                true,
                Some([false, true]),
            ),
            (
                "two `On`s name no ray, and one inside the other's sector does",
                ([-30.0, 90.0], (On, On)),
                ([40.0, -20.0], (Out, On)),
                true,
                Some([false, false]),
            ),
            (
                "a sector on the touch whole, the other's `On` outside it: as read",
                ([-30.0, 90.0], (On, On)),
                ([40.0, -90.0], (Out, On)),
                true,
                Some([false, false]),
            ),
        ] {
            let (sa, sb) = (sector(a.0), sector(b.0));
            for swap in [false, true] {
                let holds = |by: Operand, which| match (by, swap) {
                    (Operand::A, false) | (Operand::B, true) => {
                        super::super::sectors::holds_bound(&sa, &sb, which, band)
                    }
                    _ => super::super::sectors::holds_bound(&sb, &sa, which, band),
                };
                let got = spoken(turned([a.1, b.1], swap), opposed, holds).unwrap();
                assert_eq!(
                    got.map(|got| turned(got, swap)),
                    want,
                    "{what}, swapped {swap}"
                );
            }
        }
        // A pair on one side meets nothing, and no ray is asked of it.
        let codes = [(Out, On), (Out, Out)];
        let got = spoken(codes, true, |_, _| panic!("asked")).unwrap();
        assert_eq!(got, Some([false; 2]));
    }

    /// **The common line, the other solid's edge, is read at this solid's
    /// vertex over its reach less the distance between the two.** A's edge
    /// runs up `z` from the origin; B's face on `y = 0`, its vertex
    /// `0.9·zero` up the line, holds the line inside it, so A's edge parts
    /// it into the two halves of B's line cone. A's flank lies in that face
    /// `30°` off the line, a unit long, so where in it the flank lies is its
    /// turn from the line, half the line's length, on a band with
    /// `K = 1.4`:
    /// - with the line `2·(K·zero + 1.25·tie)` long the turn clears
    ///   `K·zero` over the tie at the reach read from A's vertex and not at
    ///   that reach less the tie: the flank's place is in band. Red where
    ///   the line keeps the reach it was read at;
    /// - a tie longer still, the flank lies in the face, and the pair,
    ///   which no glue backs, refuses as a corner on it.
    #[test]
    fn the_other_solids_edge_is_read_at_this_vertex_over_its_reach_less_the_tie() {
        use crate::boolean::{BooleanDecision, Glue, GluedPairs};
        use geom_core::{Point3, Tol};
        let tol = Tol::witness();
        let zero = Band::linear(tol).unwrap().zero();
        let band = Band::new(zero, 1.4 * zero).unwrap();
        let o = Point3::new(0.0, 0.0, 0.0);
        let z = Vec3::new(0.0, 0.0, 1.0);
        let in_face = |deg: f64| Vec3::new(deg.to_radians().sin(), 0.0, deg.to_radians().cos());
        let surface =
            || crate::test_support_fixtures::plane(&[o, o + z, o + Vec3::new(1.0, 0.0, 0.0)], tol);
        let (pa, fa) = face_on(surface());
        let (pb, fb) = face_on(surface());
        let sector = |base, start, end, face| {
            let he = crate::entity::HalfEdgeKey::default();
            plane_sector((he, face), chord(base, start), chord(base, end))
        };
        let declared = GluedPairs::<f64>::of_one_carrier(&Glue::none(), Default::default());
        let tie = 0.9 * zero;
        let sb = [sector(o + z * tie, in_face(-60.0), in_face(60.0), fb)];
        let run = |line: f64| {
            let edge = z * line;
            let sa = [
                sector(o, edge, in_face(30.0), fa),
                sector(o, Vec3::new(0.0, -1.0, 0.0), edge, fa),
            ];
            match resolve_edge_edge(
                &sa,
                &sb,
                &pa,
                &pb,
                BooleanOp::Union,
                &declared,
                band,
                [None, None],
                [&[], &[]],
                alone([&pa, &pb]),
                Wedge::at_bound(&sa, 0),
                Wedge::in_sector(0),
                None,
            ) {
                Err(BooleanError::Escalated(asked))
                    if let BooleanDecision::Coincidence(which, _) = asked.decision() =>
                {
                    which
                }
                other => panic!("a coincidence: {other:?}"),
            }
        };
        let short = 2.0 * (1.4 * zero + 1.25 * tie);
        assert_eq!(
            run(short),
            Coincide::FlankSense,
            "where in the face the flank lies, over the line less the tie"
        );
        assert_eq!(
            run(short + tie),
            Coincide::CornerBound,
            "a line longer by the tie places the flank in the face"
        );
    }

    /// What the two rows below stand on: a half-edge and a face of a real
    /// body, a band with `K = 1.4`, two vertices `tie = 0.9·zero` apart
    /// along the line `z`, one solid's face on `y = 0` holding the line
    /// inside it with its vertex at the origin, and a line short of what
    /// that face needs. Its two halves lie in one plane, so an arc from
    /// the other solid's flank ends on both planes, and is placed by its
    /// turn from the line: past `(K·zero + tie)/cos 30°`, over the line's
    /// length less the tie. The length is half a tie short of it.
    struct FaceOnTheLine {
        body: crate::body::Body<f64>,
        of: (crate::entity::HalfEdgeKey, crate::entity::FaceKey),
        band: Band,
        tie: f64,
        short: f64,
        across: [BoolSector<f64>; 1],
        /// The other solid's vertex.
        other: geom_core::Point3<f64>,
    }

    impl FaceOnTheLine {
        fn new() -> Self {
            let tol = geom_core::Tol::witness();
            let zero = Band::linear(tol).unwrap().zero();
            let (band, tie) = (Band::new(zero, 1.4 * zero).unwrap(), 0.9 * zero);
            let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
            let body = crate::test_support_fixtures::quad_prism(&square, 1.0, tol);
            let of = (
                body.half_edges.keys().next().unwrap(),
                body.faces.keys().next().unwrap(),
            );
            let o = geom_core::Point3::new(0.0, 0.0, 0.0);
            let (s, c) = 60f64.to_radians().sin_cos();
            let across = [plane_sector(
                of,
                chord(o, Vec3::new(-s, 0.0, c)),
                chord(o, Vec3::new(s, 0.0, c)),
            )];
            Self {
                body,
                of,
                band,
                tie,
                short: (1.4 * zero + tie) / 30f64.to_radians().cos() + 0.5 * tie,
                across,
                other: o + Vec3::new(0.0, 0.0, tie),
            }
        }

        /// The other solid's unit flank, square to the line at the azimuth
        /// `deg` from `x`.
        fn flank(&self, deg: f64) -> Rep<f64> {
            let (s, c) = deg.to_radians().sin_cos();
            chord(self.other, Vec3::new(c, s, 0.0))
        }
    }

    /// **B's edge, where it is the common line, leaves B's vertex**: A's
    /// face holds the line inside it, and B's wedge stands above the face
    /// ([`FaceOnTheLine`]), so B's edge parts A's face, read at A's vertex
    /// over its reach less the tie. Too short by half the tie the faces are
    /// too close to place the line; longer by a tie each solid lies outside
    /// the other. Red where the line is taken to leave A's vertex.
    #[test]
    fn a_line_that_is_bs_edge_leaves_bs_vertex() {
        use crate::boolean::{Glue, GluedPairs};
        let at = FaceOnTheLine::new();
        let declared = GluedPairs::<f64>::of_one_carrier(&Glue::none(), Default::default());
        let run = |length: f64| {
            let edge = chord(at.other, Vec3::new(0.0, 0.0, length));
            let wedge = [
                plane_sector(at.of, edge, at.flank(135.0)),
                plane_sector(at.of, at.flank(45.0), edge),
            ];
            resolve_edge_edge(
                &at.across,
                &wedge,
                &at.body,
                &at.body,
                BooleanOp::Union,
                &declared,
                at.band,
                [None, None],
                [&[], &[]],
                alone([&at.body, &at.body]),
                Wedge::in_sector(0),
                Wedge::at_bound(&wedge, 0),
                None,
            )
            .map(|read| read.inside)
        };
        let short = run(at.short);
        assert!(
            matches!(
                short,
                Err(BooleanError::LineMaterialUnread {
                    why: crate::boolean::LineUnread::Unplaced,
                    ..
                })
            ),
            "{short:?}"
        );
        assert_eq!(run(at.short + at.tie).unwrap(), [[false; 2]; 2]);
    }

    /// **A contact line that is no edge leaves the vertex of the solid that
    /// names it**: A's two faces each hold the line, parted by a bisector
    /// on it, and B's face holds it unparted ([`FaceOnTheLine`]), so A's
    /// first bisector is the line, and parts B's face, read at B's vertex
    /// over its reach less the tie. Too short by half the tie the faces are
    /// too close to place it; longer by a tie both of A's faces cross B's
    /// along it. Red where the line is taken to leave B's vertex.
    #[test]
    fn a_contact_line_that_is_no_edge_leaves_its_own_solids_vertex() {
        use crate::boolean::{Glue, GluedPairs};
        let at = FaceOnTheLine::new();
        let declared = GluedPairs::<f64>::of_one_carrier(&Glue::none(), Default::default());
        let run = |length: f64| {
            let line = (
                Vec3::new(0.0, 0.0, 1.0),
                BoundSupport::straight_bisector(geom_core::test_support::fixture_lever(length)),
            );
            let parted = |deg: f64| {
                [
                    plane_sector(at.of, line, at.flank(deg)),
                    plane_sector(at.of, at.flank(deg + 180.0), line),
                ]
            };
            let two_faces = [parted(60.0), parted(120.0)].concat();
            let mut records = vec![
                rec(0, 0, (On, Out), (In, Out)),
                rec(2, 0, (On, Out), (In, Out)),
            ];
            let mut first_read = records.clone();
            recl_edges(
                &mut records,
                &mut first_read,
                &two_faces,
                &at.across,
                &at.body,
                &at.body,
                BooleanOp::Union,
                &declared,
                at.band,
                &Reversed::default(),
                [None, None],
                alone([&at.body, &at.body]),
                &mut Vec::new(),
                &Default::default(),
            )
        };
        let short = run(at.short);
        assert!(
            matches!(
                short,
                Err(BooleanError::LineMaterialUnread {
                    why: crate::boolean::LineUnread::Unplaced,
                    ..
                })
            ),
            "{short:?}"
        );
        let long = run(at.short + at.tie);
        assert!(
            matches!(long, Err(BooleanError::CrossingsAlongAContactLine { .. })),
            "{long:?}"
        );
    }

    /// **A held face is charged nothing for the tie between the two
    /// vertices**: it stands at the vertex that touches it, which the
    /// representative leaves. A's narrow wedge above a face of A's holding
    /// the line `z` (outward `+y`), and B's corner below it with one flank
    /// dipped under the face by `d`, B's vertex `tie` up the line from
    /// A's, on a band with `K = 1.4`. Dipped `d = 1.5·zero`, past the
    /// escalation, the flank reads under the face and the pass builds, with
    /// the vertices at one point and `0.9·zero` apart alike. Red where the
    /// held face is charged the tie, over which `d` decides no side and the
    /// flank would read on the face.
    #[test]
    fn a_held_faces_side_is_charged_nothing_for_the_vertices_tie() {
        use super::super::sectors::{BoundSupport, PierceLever};
        use super::super::vtxfac::PierceDatum;
        use crate::boolean::{Glue, GluedPairs};
        use geom_brep::OutwardNormal;
        use geom_core::{Point3, Tol};
        let zero = Band::linear(Tol::witness()).unwrap().zero();
        let band = Band::new(zero, 1.4 * zero).unwrap();
        let z = Vec3::new(0.0, 0.0, 1.0);
        let (u, v) = (1.0 / 5f64.sqrt(), 2.0 / 5f64.sqrt());
        let h = std::f64::consts::FRAC_1_SQRT_2;
        let sector =
            |o: Point3<f64>, start: Vec3<f64>, end: Vec3<f64>, normal: Vec3<f64>| BoolSector {
                carried: None,
                he: crate::entity::HalfEdgeKey::default(),
                start,
                end,
                start_reach: BoundSupport::Chord {
                    base: o,
                    far: o + start,
                },
                end_reach: BoundSupport::Chord {
                    base: o,
                    far: o + end,
                },
                face: crate::entity::FaceKey::default(),
                at_vertex: crate::star::StarFace::Tangent(OutwardNormal::from_chart(
                    normal,
                    geom_brep::FaceSense::ALONG,
                )),
                arm: geom_core::test_support::fixture_lever(1.0),
                bend: crate::bound_side::FaceBend::Plane,
            };
        let corner = |o, p: Vec3<f64>, q: Vec3<f64>, np: Vec3<f64>, nq: Vec3<f64>| {
            [sector(o, z, p, np), sector(o, q, z, nq)]
        };
        let o = Point3::new(0.0, 0.0, 0.0);
        let above = corner(
            o,
            Vec3::new(-u, v, 0.0),
            Vec3::new(u, v, 0.0),
            Vec3::new(-v, -u, 0.0),
            Vec3::new(v, -u, 0.0),
        );
        let dipped = |tie: f64, d: f64| {
            let flank = Vec3::new(1.0, -d, 0.0).normalize();
            corner(
                o + z * tie,
                flank,
                Vec3::new(-h, -h, 0.0),
                Vec3::new(-flank.y, flank.x, 0.0),
                Vec3::new(-h, h, 0.0),
            )
        };
        let held = HeldFace {
            datum: PierceDatum {
                normal: OutwardNormal::from_chart(
                    Vec3::new(0.0, 1.0, 0.0),
                    geom_brep::FaceSense::ALONG,
                ),
                bend: crate::bound_side::FaceBend::Plane,
                lever: PierceLever::Everywhere(super::super::sectors::NO_CURVATURE()),
            },
            operand: Operand::B,
            vertex: crate::entity::VertexKey::default(),
            face: crate::entity::FaceKey::default(),
            partner: crate::entity::VertexKey::default(),
        };
        let declared = GluedPairs::<f64>::of_one_carrier(&Glue::none(), Default::default());
        let body = crate::body::Body::<f64>::new();
        let run = |tie: f64, d: f64| {
            let b = dipped(tie, d);
            let mut records = vec![rec(0, 0, (On, Out), (On, Out))];
            let mut first_read = records.clone();
            let mut touches = Vec::new();
            recl_edges(
                &mut records,
                &mut first_read,
                &above,
                &b,
                &body,
                &body,
                BooleanOp::Subtract,
                &declared,
                band,
                &Reversed::default(),
                [Some(held), None],
                alone([&body, &body]),
                &mut touches,
                &Default::default(),
            )
            .map(|()| touches.len())
        };
        let one_point = run(0.0, 1.5 * zero).expect("the vertices at one point");
        for dip in [1.5 * zero, 1e-3] {
            assert_eq!(
                run(0.9 * zero, dip).expect("the vertices a tie apart"),
                one_point,
                "a dip of {dip:e} reads as at one point"
            );
        }
    }

    /// Solids about a line through the origin, along `+z`, at one vertex of
    /// each: the fixtures of the rows that read a solid's faces on the line
    /// with its wedge.
    mod on_a_line {
        use super::*;
        use crate::boolean::sectors::{BoundSupport, NO_CURVATURE, PierceLever};
        use crate::boolean::vtxfac::PierceDatum;
        use geom_brep::{FaceSense, OutwardNormal};
        use geom_core::Point3;

        /// The origin.
        pub(super) fn origin() -> Point3<f64> {
            Point3::new(0.0, 0.0, 0.0)
        }

        /// The unit direction at `deg` degrees about the line from `+x`.
        pub(super) fn at(deg: f64) -> Vec3<f64> {
            let (s, c) = deg.to_radians().sin_cos();
            Vec3::new(c, s, 0.0)
        }

        /// A plane sector from `start` to `end`, unit chords, counterclockwise
        /// about its outward `normal`.
        pub(super) fn sector(
            start: Vec3<f64>,
            end: Vec3<f64>,
            normal: Vec3<f64>,
        ) -> BoolSector<f64> {
            let chord = |v| BoundSupport::Chord {
                base: origin(),
                far: origin() + v,
            };
            BoolSector {
                carried: None,
                he: crate::entity::HalfEdgeKey::default(),
                start,
                end,
                start_reach: chord(start),
                end_reach: chord(end),
                face: crate::entity::FaceKey::default(),
                at_vertex: crate::star::StarFace::Tangent(OutwardNormal::from_chart(
                    normal,
                    FaceSense::ALONG,
                )),
                arm: geom_core::test_support::fixture_lever(1.0),
                bend: crate::bound_side::FaceBend::Plane,
            }
        }

        /// The wedge of material from `lo` to `hi` degrees about the line, an
        /// edge on it.
        pub(super) fn wedge(lo: f64, hi: f64) -> [BoolSector<f64>; 2] {
            let z = Vec3::unit_z();
            [
                sector(z, at(hi), at(hi + 90.0)),
                sector(at(lo), z, at(lo - 90.0)),
            ]
        }

        /// The sector that holds the line inside a plane face whose outward
        /// normal is `n`, square to the line; or, `down`, the opposite ray.
        pub(super) fn face_across(n: Vec3<f64>, down: bool) -> [BoolSector<f64>; 1] {
            let h = std::f64::consts::FRAC_1_SQRT_2;
            let (p, z) = (n.cross(Vec3::unit_z()), Vec3::unit_z());
            [if down {
                sector((p - z) * h, (-p - z) * h, n)
            } else {
                sector((z - p) * h, (z + p) * h, n)
            }]
        }

        /// The two halves of the face `y = 0` on `face`, `+y` outward, parted
        /// by a bisector on the line.
        pub(super) fn face_parted(face: crate::entity::FaceKey) -> [BoolSector<f64>; 2] {
            let bisector =
                BoundSupport::straight_bisector(geom_core::test_support::fixture_lever(1.0));
            let (x, z) = (Vec3::unit_x(), Vec3::unit_z());
            [
                BoolSector {
                    start_reach: bisector,
                    face,
                    ..sector(z, x, Vec3::unit_y())
                },
                BoolSector {
                    end_reach: bisector,
                    face,
                    ..sector(-x, z, Vec3::unit_y())
                },
            ]
        }

        /// A face of outward normal `n` that a vertex of the other solid,
        /// `operand`'s, touches.
        pub(super) fn held(operand: Operand, n: Vec3<f64>) -> HeldFace<f64> {
            HeldFace {
                datum: PierceDatum {
                    normal: OutwardNormal::from_chart(n, FaceSense::ALONG),
                    bend: crate::bound_side::FaceBend::Plane,
                    lever: PierceLever::Everywhere(NO_CURVATURE()),
                },
                operand,
                vertex: crate::entity::VertexKey::default(),
                face: crate::entity::FaceKey::default(),
                partner: crate::entity::VertexKey::default(),
            }
        }

        /// The band the rows read at.
        pub(super) fn band() -> Band {
            Band::linear(geom_core::Tol::witness()).unwrap()
        }

        /// How many touches [`recl_edges`] reads where `a` and `b`, in the
        /// bodies given, meet along the line, and what it makes of `records`.
        pub(super) fn read_in(
            bodies: [&Body<f64>; 2],
            [a, b]: [&[BoolSector<f64>]; 2],
            mut records: Vec<PairRecord>,
            op: BooleanOp,
            held: [Option<HeldFace<f64>>; 2],
            beside: [Beside<'_, f64>; 2],
        ) -> Result<(usize, Vec<PairRecord>), BooleanError> {
            use crate::boolean::{Glue, GluedPairs};
            let declared = GluedPairs::<f64>::of_one_carrier(&Glue::none(), Default::default());
            let mut first_read = records.clone();
            let mut touches = Vec::new();
            recl_edges(
                &mut records,
                &mut first_read,
                a,
                b,
                bodies[0],
                bodies[1],
                op,
                &declared,
                band(),
                &Reversed::default(),
                held,
                beside,
                &mut touches,
                &Default::default(),
            )
            .map(|()| (touches.len(), records))
        }

        /// How many touches two wedges read ([`read_in`]).
        pub(super) fn touches(
            [a, b]: [&[BoolSector<f64>]; 2],
            op: BooleanOp,
            held: [Option<HeldFace<f64>>; 2],
            beside: [&[&[BoolSector<f64>]]; 2],
        ) -> Result<usize, BooleanError> {
            let body = Body::new();
            let records = vec![rec(0, 0, (On, Out), (On, Out))];
            let beside = beside.map(|sectors| Beside {
                operand: &body,
                sectors,
            });
            read_in([&body, &body], [a, b], records, op, held, beside).map(|(touches, _)| touches)
        }
    }

    /// `A − B`, `A ∪ B` and `A ∩ B`.
    const OPS: [BooleanOp; 3] = [BooleanOp::Subtract, BooleanOp::Union, BooleanOp::Intersect];

    /// A face that `PartnerAlongFace` refuses a line on, and how.
    fn along_face(err: BooleanError) -> super::super::AlongFace {
        match err {
            BooleanError::PartnerAlongFace { along, .. } => along,
            other => panic!("a partner along the face: {other:?}"),
        }
    }

    /// **A face that a solid holds the line in is its material's half-turn**,
    /// read with its edge's wedge. A's wedge stands on its face `y = 0`, B's
    /// lies under it. By the wedges alone each is outside the other; under the
    /// face B is in A, so `A − B` keeps both edges, a touch, and `A ∪ B` drops
    /// B's. A face that the line leaves at a definite slope holds nothing of
    /// it, and one that it leaves within the band refuses as a bound's side
    /// does.
    #[test]
    fn a_wedge_on_a_held_face_has_the_half_turn_under_it() {
        use crate::boolean::BooleanDecision;
        use on_a_line::{band, held, touches, wedge};
        let (above, below) = (wedge(63.0, 117.0), wedge(225.0, 315.0));
        let run = |op, n: Option<Vec3<f64>>| {
            let face = n.map(|n| held(Operand::B, n));
            touches([&above, &below], op, [face, None], [&[], &[]])
        };
        for (op, wedges, under) in [(BooleanOp::Subtract, 0, 1), (BooleanOp::Union, 1, 0)] {
            assert_eq!(run(op, None).unwrap(), wedges, "{op:?} by the wedges");
            let flat = run(op, Some(Vec3::unit_y())).unwrap();
            assert_eq!(flat, under, "{op:?} under the face");
            let tipped = run(op, Some(Vec3::new(0.0, 0.8, 0.6))).unwrap();
            assert_eq!(tipped, wedges, "{op:?} off the face");
        }
        let mid = (band().zero() + band().escalate()) / 2.0;
        let slight = Vec3::new(0.0, (1.0 - mid * mid).sqrt(), mid);
        let err = run(BooleanOp::Subtract, Some(slight))
            .expect_err("a line within the band of the face refuses");
        let Some((decision, _)) = err.escalated() else {
            panic!("an escalation: {err:?}");
        };
        assert_eq!(
            decision,
            BooleanDecision::Coincidence(Coincide::SectorSide, DeclarationRead::Moot),
        );
    }

    /// **A void under a solid's face stays a void**: A is the half-turn under
    /// `y = 0` less a quarter-turn, its wedge the void's complement, and B a
    /// narrow wedge in the void, outside A with the face as without it.
    #[test]
    fn a_wedge_in_a_void_under_a_held_face_is_outside() {
        use on_a_line::{held, touches, wedge};
        let (reflex, in_void) = (wedge(-45.0, 225.0), wedge(253.0, 287.0));
        for (op, disjoint) in [(BooleanOp::Subtract, 0), (BooleanOp::Union, 1)] {
            for face in [None, Some(held(Operand::B, Vec3::unit_y()))] {
                let got = touches([&reflex, &in_void], op, [face, None], [&[], &[]]);
                assert_eq!(got.unwrap(), disjoint, "{op:?}, the face {face:?}");
            }
        }
    }

    /// **A flank on the other solid's held face, and a curved held face, each
    /// refuse along the face**: guards only, since the touch's own reading
    /// refuses them first (`vtxfac::partner_side`).
    #[test]
    fn a_flank_on_a_held_face_and_a_curved_one_refuse_along_it() {
        use super::super::AlongFace;
        use on_a_line::{held, touches, wedge};
        let above = wedge(63.0, 117.0);
        let flat = held(Operand::B, Vec3::unit_y());
        let mut curved = flat;
        curved.datum.bend =
            crate::bound_side::FaceBend::cylinder(Vec3::unit_y(), Vec3::unit_z(), 1.0);
        for op in [BooleanOp::Subtract, BooleanOp::Union] {
            let along = |b: &[BoolSector<f64>], face| {
                along_face(
                    touches([&above, b], op, [Some(face), None], [&[], &[]])
                        .expect_err("a line along the face"),
                )
            };
            assert_eq!(
                along(&wedge(225.0, 360.0), flat),
                AlongFace::Flush,
                "{op:?}"
            );
            assert_eq!(
                along(&wedge(225.0, 315.0), curved),
                AlongFace::Curved,
                "{op:?}"
            );
        }
    }

    /// **Two faces that cross along the line, each touched by the other
    /// solid's vertex, refuse as a vertex read twice**: A's wedge over
    /// 80°..100° stands on `y = 0`, and B's over 120°..140° on a face whose
    /// half-turn is 225°..405°. Neither touch reads the crossing.
    #[test]
    fn two_held_faces_crossing_along_the_line_refuse() {
        use on_a_line::{at, held, touches, wedge};
        let faces = [
            Some(held(Operand::B, Vec3::unit_y())),
            Some(held(Operand::A, at(135.0))),
        ];
        for op in OPS {
            let err = touches(
                [&wedge(80.0, 100.0), &wedge(120.0, 140.0)],
                op,
                faces,
                [&[], &[]],
            )
            .expect_err("the faces cross along the line");
            assert!(
                matches!(err, BooleanError::VertexReadTwice { .. }),
                "{op:?}: {err:?}"
            );
        }
    }

    /// A's wedge over 63°..117° and its face on `y = 0`, both at one vertex,
    /// the face parted by a bisector on the line, against `b`: what
    /// `on_a_line::read_in` answers.
    fn at_the_faces_own_vertex(
        b: &[BoolSector<f64>],
        op: BooleanOp,
    ) -> Result<(usize, Vec<PairRecord>), BooleanError> {
        let o = on_a_line::origin();
        let (body, plane) = face_on(crate::test_support_fixtures::plane(
            &[o, o + Vec3::unit_x(), o + Vec3::unit_z()],
            geom_core::Tol::witness(),
        ));
        let [w0, w1] = on_a_line::wedge(63.0, 117.0);
        let [f0, f1] = on_a_line::face_parted(plane);
        let records = vec![
            rec(0, 0, (On, Out), (On, Out)),
            rec(2, 0, (On, Out), (On, Out)),
        ];
        let other = Body::new();
        on_a_line::read_in(
            [&body, &other],
            [&[w0, w1, f0, f1], b],
            records,
            op,
            [None, None],
            alone([&body, &other]),
        )
    }

    /// **A face of the solid's own vertex reads as a held one does**, so a
    /// touch along the line reads alike at its two ends (`touch_rows`).
    #[test]
    fn a_face_at_the_wedges_own_vertex_reads_as_a_held_one() {
        for (op, touch) in [(BooleanOp::Subtract, 1), (BooleanOp::Union, 0)] {
            let (touches, _) =
                at_the_faces_own_vertex(&on_a_line::wedge(225.0, 315.0), op).unwrap();
            assert_eq!(touches, touch, "{op:?}");
        }
    }

    /// **A wedge across a solid's own face crosses it on the face's flanker**:
    /// B's, over 330°..30°, crosses A's boundary along the face's half-turn and
    /// not along A's edge's wedge, and the germ goes where the half-turn read
    /// alone places it. A's edge, which is not the one crossed, touches B's
    /// where the op keeps it.
    #[test]
    fn a_wedge_across_a_solids_face_crosses_it_and_touches_its_edge() {
        for op in OPS {
            let (touches, records) =
                at_the_faces_own_vertex(&on_a_line::wedge(-30.0, 30.0), op).unwrap();
            let both = usize::from(op != BooleanOp::Intersect);
            assert_eq!(touches, both, "{op:?} across the face");
            assert!(
                records.iter().any(|r| r.a == 3 && r.b == 0 && r.intersect),
                "{op:?}: the germ on the face's flanker, {records:?}"
            );
        }
    }

    /// **A face at another of the solid's vertices at the point reads as a
    /// held one does** ([`EdgeEdge::touch`]), whether the line runs inside a
    /// sector of it or along a bisector, and holds nothing where it leaves the
    /// point the other way; over a void too.
    #[test]
    fn a_face_beside_the_vertex_reads_as_a_held_one() {
        use on_a_line::{face_across, face_parted, held, touches, wedge};
        let y = Vec3::unit_y();
        let face = held(Operand::B, y);
        let (inside, down) = (face_across(y, false), face_across(y, true));
        let parted = face_parted(crate::entity::FaceKey::default());
        let (above, below) = (wedge(63.0, 117.0), wedge(225.0, 315.0));
        let (reflex, in_void) = (wedge(-45.0, 225.0), wedge(253.0, 287.0));
        for op in [BooleanOp::Subtract, BooleanOp::Union] {
            for (there, as_held) in [
                (&inside[..], Some(face)),
                (&parted[..], Some(face)),
                (&down[..], None),
            ] {
                for (a, b) in [(&above, &below), (&reflex, &in_void), (&reflex, &above)] {
                    assert_eq!(
                        touches([a, b], op, [None, None], [&[there], &[]]).unwrap(),
                        touches([a, b], op, [as_held, None], [&[], &[]]).unwrap(),
                        "{op:?}, held {}",
                        as_held.is_some()
                    );
                }
            }
        }
    }

    /// **Each solid's face at another of its vertices is read at once**, the
    /// two faces' crossing being those vertices' own to read: A's wedge over
    /// 80°..100° lies in B's half-turn over -20°..160°, and B's over
    /// 260°..280° in A's under `y = 0`.
    #[test]
    fn faces_beside_both_vertices_are_read_together() {
        use on_a_line::{at, face_across, touches, wedge};
        let of_a = face_across(Vec3::unit_y(), false);
        let of_b = face_across(at(250.0), false);
        for (op, want) in OPS.into_iter().zip([0, 0, 1]) {
            let got = touches(
                [&wedge(80.0, 100.0), &wedge(260.0, 280.0)],
                op,
                [None, None],
                [&[&of_a], &[&of_b]],
            );
            assert_eq!(got.unwrap(), want, "{op:?}");
        }
    }

    /// **A solid that rests on its own face, a flank of its wedge on that
    /// face, has its material on both sides there**: A's block over 0°..90°
    /// rests on its wall `y = 0`. B's wedge is in the air, in the wall or in the
    /// block.
    ///
    /// Red, a kernel fault, where the wedge has to lie to one side of the face.
    #[test]
    fn a_wedge_resting_on_its_solids_own_face_is_read_with_it() {
        use on_a_line::{face_across, touches, wedge};
        let wall = face_across(Vec3::unit_y(), false);
        for (name, (lo, hi), want) in [
            ("in the air", (110.0, 160.0), [0, 1, 0]),
            ("in the wall", (225.0, 315.0), [1, 0, 0]),
            ("in the block", (25.0, 65.0), [1, 0, 0]),
        ] {
            for (op, want) in OPS.into_iter().zip(want) {
                let got = touches(
                    [&wedge(0.0, 90.0), &wedge(lo, hi)],
                    op,
                    [None, None],
                    [&[&wall], &[]],
                );
                assert_eq!(got.unwrap(), want, "{name}, {op:?}");
            }
        }
    }

    /// **An edge that the other solid's second wedge holds stays in a meet**:
    /// A's narrow wedge stands on its wall `y = 0`. B has a wide wedge over
    /// that one at another vertex, and a narrow one in the wall at this. The
    /// meet is the two narrow wedges, touching along the line.
    ///
    /// Red where a solid's wedge at another vertex is not read.
    #[test]
    fn a_wedge_beside_the_vertex_holds_the_others_edge() {
        use on_a_line::{face_across, touches, wedge};
        let (narrow, below) = (wedge(72.0, 108.0), wedge(252.0, 288.0));
        let wall = face_across(Vec3::unit_y(), false);
        let wide = wedge(58.0, 122.0);
        for (op, want) in OPS.into_iter().zip([0, 0, 1]) {
            let got = touches([&narrow, &below], op, [None, None], [&[&wall], &[&wide]]);
            assert_eq!(got.unwrap(), want, "{op:?}");
        }
    }

    /// **Two crossings along a contact line refuse typed**: A's edge's
    /// wedge over 63°..117° above the plane `y = 0`, with a face of its
    /// own on that plane (its half-turn below) folded in; B's corner over
    /// 330°..90° crosses both the face's 0° ray and A's 63° flank, two
    /// crossings of A's material's boundary along one line, which the
    /// insertion does not place apart (`CrossingsAlongAContactLine`).
    #[test]
    fn two_crossings_of_one_solids_boundary_along_a_contact_line_refuse_typed() {
        use super::super::sectors::BoundSupport;
        use crate::boolean::{Glue, GluedPairs};
        use crate::test_support_fixtures::prism_z;
        use geom_brep::OutwardNormal;
        use geom_core::{Point3, Tol};
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let o = Point3::new(0.0, 0.0, 0.0);
        let (x, z) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
        let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        let (pa, pb) = (
            prism_z::<f64>(&square, 0.0, 1.0, tol),
            prism_z::<f64>(&square, 0.0, 1.0, tol),
        );
        let he = |body: &crate::body::Body<f64>| body.half_edges.keys().next().unwrap();
        let (ha, hb) = (he(&pa.body), he(&pb.body));
        let chord = |d: Vec3<f64>| BoundSupport::Chord {
            base: o,
            far: o + d,
        };
        let sector = |he, start: Vec3<f64>, end: Vec3<f64>, normal: Vec3<f64>, face| BoolSector {
            carried: None,
            he,
            start,
            end,
            start_reach: chord(start),
            end_reach: chord(end),
            face,
            at_vertex: crate::star::StarFace::Tangent(OutwardNormal::from_chart(
                normal,
                geom_brep::FaceSense::ALONG,
            )),
            arm: geom_core::test_support::fixture_lever(1.0),
            bend: crate::bound_side::FaceBend::Plane,
        };
        let at = |deg: f64| {
            let (s, c) = deg.to_radians().sin_cos();
            Vec3::new(c, s, 0.0)
        };
        let none = crate::entity::FaceKey::default();
        let (lo, hi) = (63.0, 117.0);
        let top = pa.side_faces[0];
        let y = Vec3::new(0.0, 1.0, 0.0);
        let own = [
            sector(ha, z, at(lo), at(lo - 90.0), none),
            sector(ha, at(hi), z, at(hi + 90.0), none),
            BoolSector {
                carried: None,
                start_reach: BoundSupport::straight_bisector(
                    geom_core::test_support::fixture_lever(1.0),
                ),
                ..sector(ha, z, x, y, top)
            },
            BoolSector {
                carried: None,
                end_reach: BoundSupport::straight_bisector(geom_core::test_support::fixture_lever(
                    1.0,
                )),
                ..sector(ha, -x, z, y, top)
            },
        ];
        let b = [
            sector(hb, z, at(90.0), at(180.0), none),
            sector(hb, at(330.0), z, at(240.0), none),
        ];
        let declared = GluedPairs::<f64>::of_one_carrier(&Glue::none(), Default::default());
        for op in [BooleanOp::Subtract, BooleanOp::Union, BooleanOp::Intersect] {
            let mut records = vec![
                rec(0, 0, (On, Out), (On, Out)),
                rec(2, 0, (On, Out), (On, Out)),
            ];
            let mut first_read = records.clone();
            let err = recl_edges(
                &mut records,
                &mut first_read,
                &own,
                &b,
                &pa.body,
                &pb.body,
                op,
                &declared,
                band,
                &Reversed::default(),
                [None, None],
                alone([&pa.body, &pb.body]),
                &mut Vec::new(),
                &Default::default(),
            )
            .expect_err("two crossings along the line");
            let vertex = |body: &crate::body::Body<f64>, h| body.get_half_edge(h).unwrap().start;
            let want = (vertex(&pa.body, ha), vertex(&pb.body, hb));
            assert!(
                matches!(
                    err,
                    BooleanError::CrossingsAlongAContactLine { a_vertex, b_vertex }
                        if (a_vertex, b_vertex) == want
                ),
                "{op:?}: {err:?}"
            );
            // The same vertex as a slit's tip: where the ray's edge bounds
            // the face the slit lies in, the line is the slit's and the
            // refusal is the slit's construction gap; where the slit lies
            // in another face, the line is not the slit's and keeps its
            // lever.
            let slit_face = pa
                .body
                .face_of_half_edge(ha)
                .expect("the ray's edge bounds a face");
            let other_face = pa
                .body
                .faces()
                .map(|(f, _)| f)
                .find(|&f| {
                    f != slit_face
                        && pa.body.mate(ha).and_then(|m| pa.body.face_of_half_edge(m)) != Some(f)
                })
                .expect("a face the ray's edge does not bound");
            for (face, slit) in [(slit_face, true), (other_face, false)] {
                let tips = [
                    crate::sector_shape::SlitTips::of_pairs([(want.0, face)]),
                    crate::sector_shape::SlitTips::default(),
                ];
                let mut records = vec![
                    rec(0, 0, (On, Out), (On, Out)),
                    rec(2, 0, (On, Out), (On, Out)),
                ];
                let mut first_read = records.clone();
                let err = recl_edges(
                    &mut records,
                    &mut first_read,
                    &own,
                    &b,
                    &pa.body,
                    &pb.body,
                    op,
                    &declared,
                    band,
                    &Reversed::default(),
                    [None, None],
                    alone([&pa.body, &pb.body]),
                    &mut Vec::new(),
                    &tips,
                )
                .expect_err("two crossings along the line");
                let ok = if slit {
                    matches!(
                        err,
                        BooleanError::SlitLineCrossed {
                            operand: Operand::A,
                            vertex,
                            face: f,
                            gap: SlitLineGap::CrossedTwice,
                        } if vertex == want.0 && f == face
                    )
                } else {
                    matches!(err, BooleanError::CrossingsAlongAContactLine { .. })
                };
                assert!(ok, "{op:?}, the slit in {face:?}: {err:?}");
            }
        }
    }

    /// A body whose one skeletal face carries `surface`.
    fn face_on(surface: geom::Surface<f64>) -> (crate::body::Body<f64>, crate::entity::FaceKey) {
        let st = crate::fixtures::mvfs_state();
        let mut body = st.body;
        body.set_face_surface(
            st.face,
            crate::euler::FaceSurface::New {
                surface,
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .expect("a skeletal face takes any surface");
        (body, st.face)
    }

    /// The Program 15.10 mechanics on the Figure 15.9 shape (union,
    /// coplanar pair (a1, b2), Eq. 15.3 ⁺ row): the coplanar record is
    /// lumped and cancelled, the neighbors' shared-bound codes are
    /// rewritten to the lump, cancellation kills uniform records —
    /// checked against hand-derived expectations under OUR (start,
    /// end)-code representation. Exercised through synthetic sectors on
    /// bodies is done at the fixture level; here the array mechanics
    /// are pinned via the propagation-only helper.
    #[test]
    fn cancellation_kills_uniform_records() {
        let mut r = rec(0, 0, (In, In), (In, Out));
        cancel_uniform(&mut r);
        assert!(!r.intersect);
        let mut r = rec(0, 0, (In, Out), (Out, Out));
        cancel_uniform(&mut r);
        assert!(!r.intersect);
        let mut r = rec(0, 0, (In, Out), (Out, In));
        cancel_uniform(&mut r);
        assert!(r.intersect);
        // On-uniform is NOT cancelled here (15.10's own coplanar path
        // owns it).
        let mut r = rec(0, 0, (On, On), (On, On));
        cancel_uniform(&mut r);
        assert!(r.intersect);
    }

    /// `flankers`: a bound held as START of k is shared with k+1 (as
    /// its end); held as END of k, with k−1 (as its start).
    #[test]
    fn flanker_indexing() {
        assert_eq!(flankers(2, true, 4), (2, 3));
        assert_eq!(flankers(0, false, 4), (3, 0));
        assert_eq!(flankers(3, true, 4), (3, 0));
    }

    /// A sector's twins lie across its bisector bounds: the next entry
    /// across a bisector start, the previous across a bisector end,
    /// wrapping round the orbit, and none across a real edge.
    #[test]
    fn twins_lie_across_the_bisector_bounds() {
        use super::super::sectors::BoundSupport;
        let sector = |start_bisector: bool, end_bisector: bool| {
            let reach = |bisector| {
                if bisector {
                    BoundSupport::straight_bisector(geom_core::test_support::fixture_lever(1.0))
                } else {
                    BoundSupport::Extent(geom_core::test_support::fixture_lever(1.0))
                }
            };
            BoolSector {
                carried: None,
                he: crate::entity::HalfEdgeKey::default(),
                start: Vec3::new(1.0, 0.0, 0.0),
                end: Vec3::new(0.0, 1.0, 0.0),
                start_reach: reach(start_bisector),
                end_reach: reach(end_bisector),
                face: crate::entity::FaceKey::default(),
                at_vertex: crate::star::StarFace::Tangent(geom_brep::OutwardNormal::from_chart(
                    Vec3::new(0.0, 0.0, 1.0),
                    geom_brep::FaceSense::ALONG,
                )),
                arm: geom_core::test_support::fixture_lever(1.0),
                bend: crate::bound_side::FaceBend::Plane,
            }
        };
        // Two halved sectors, one split across the wrap.
        let halves = [
            sector(false, true),
            sector(true, false),
            sector(false, true),
            sector(true, false),
        ];
        let got: Vec<Vec<usize>> = (0..4).map(|i| twins(&halves, i)).collect();
        assert_eq!(got, [vec![0, 3], vec![1, 2], vec![2, 1], vec![3, 0]]);
        // A sector split in three: the middle entry has a twin each way.
        let thirds = [sector(true, false), sector(true, true), sector(false, true)];
        assert_eq!(twins(&thirds, 1), [1, 2, 0]);
        assert_eq!(twins(&thirds, 0), [0, 1]);
        assert_eq!(twins(&thirds, 2), [2, 1]);
        // No bisector bound: no twin.
        assert_eq!(twins(&[sector(false, false), sector(false, false)], 0), [0]);
    }

    /// Flank keys from side codes, an `On` one tied on a Zero.
    fn keyed(codes: [SideCode; 2]) -> [FlankKey; 2] {
        codes.map(|code| match code {
            SideCode::On => FlankKey::On(super::super::sectors::BoundTie::Read(
                super::super::sectors::OnReading {
                    predicate: BoundSideRead::ChordSide.erased(),
                    decided: geom_core::Decided {
                        sign: geom_core::Sign::Zero,
                        margin: geom_core::MarginDiag::value(0.0),
                        predicate: BoundSideRead::ChordSide.erased(),
                    },
                    by: crate::bound_side::TiedBy::Band,
                },
            )),
            code => FlankKey::Off(code),
        })
    }

    /// TOG's worked example (Fig. 18, ∪, identical orientation),
    /// through the fold: A's test sectors keyed (IN, ON) against B's
    /// reference cross on the IN sector, its ON one lumping Out (AonB⁺ →
    /// AoutB); B's keyed (OUT, ON) against A's cross on the OUT sector,
    /// its ON one lumping In (BonA⁺ → BinA).
    #[test]
    fn tog_fig18_worked_example() {
        let aligned = super::super::CarrierUse::fixture(geom_brep::CarrierRelation::SameOriented);
        let lumps = |side: Operand| {
            move |_: Flank, _| Ok(eq15_3_lump(BooleanOp::Union, side, aligned) == In)
        };
        assert_eq!(
            edge_sector_crossing(keyed([In, On]), lumps(Operand::A)).ok(),
            Some(Some((Flank::Before, true))),
            "A's IN sector crosses"
        );
        assert_eq!(
            edge_sector_crossing(keyed([Out, On]), lumps(Operand::B)).ok(),
            Some(Some((Flank::Before, true))),
            "B's OUT sector crosses"
        );
    }

    /// **An edge-sector crossing is recorded on the flanker Table II
    /// names**, cell by cell: a mixed pair across the flanker keyed Out
    /// (the one fold rule), beside a flanker on the face on the other
    /// one, and nothing where both lie on one side or both on the face.
    #[test]
    fn an_edge_sector_crossing_is_recorded_on_the_flanker_table_ii_names() {
        let lumping = |inside: bool| move |_: Flank, _| Ok(inside);
        let rows = [
            ([In, Out], false, Some((Flank::After, false))),
            ([Out, In], false, Some((Flank::Before, false))),
            ([In, In], false, None),
            ([Out, Out], false, None),
            ([On, In], false, Some((Flank::After, true))),
            ([On, In], true, None),
            ([On, Out], true, Some((Flank::After, true))),
            ([On, Out], false, None),
            ([In, On], false, Some((Flank::Before, true))),
            ([Out, On], true, Some((Flank::Before, true))),
            ([On, On], true, None),
        ];
        for (keys, inside, want) in rows {
            assert_eq!(
                edge_sector_crossing(keyed(keys), lumping(inside)).ok(),
                Some(want),
                "keys {keys:?}, the on-flanker lumping in: {inside}"
            );
        }
    }

    /// `mark_germ` rewrites the On bound to the transition partner.
    #[test]
    fn germ_rewrite() {
        let mut r = rec(0, 0, (On, In), (Out, On));
        mark_germ(&mut r).unwrap();
        assert_eq!(r.sa, (Out, In));
        assert_eq!(r.sb, (Out, In));
        assert!(r.intersect);
    }

    /// **The coincidence lump acts on a use only on the pair it names.**
    /// A glued sector pair's record carrying a use minted on another pair
    /// of faces is a kernel defect, and the lump panics on it. Red where
    /// the lump takes the record's use without checking it names the two
    /// sectors' faces.
    #[test]
    #[should_panic(expected = "a one-carrier use checked on")]
    fn the_coincidence_lump_takes_no_use_minted_on_another_pair() {
        use crate::bound_side::FaceBend;
        use geom_brep::CarrierRelation;
        let up = geom_core::Vec3::new(0.0, 0.0, 1.0);
        let corner = |n| super::super::sectors::flat_corner(up, 1e-3, n, FaceBend::Plane);
        let (a_sectors, b_sectors) = (vec![corner(1)], vec![corner(2)]);
        let elsewhere = corner(3).face;
        let other = super::super::CarrierUse::fixture_between(
            CarrierRelation::SameOpposite,
            [a_sectors[0].face, elsewhere],
        );
        let mut records = vec![super::super::sectors::PairRecord::coincident(
            0,
            0,
            super::super::fan::Coincident::Glued(other),
        )];
        let mut first = records.clone();
        let body = Body::<f64>::new();
        let declared = super::super::GluedPairs::<f64>::of_one_carrier(
            &super::super::Glue::none(),
            Default::default(),
        );
        let band = Band::linear(geom_core::Tol::witness()).unwrap();
        let _ = recl_sectors(
            (
                &super::super::pinch::Pinches::default(),
                [crate::VertexKey::default(); 2],
            ),
            &mut records,
            &mut first,
            &a_sectors,
            &b_sectors,
            &body,
            &body,
            BooleanOp::Union,
            &declared,
            band,
            &mut Vec::new(),
            &mut super::super::fate::Fates::default(),
        );
    }
}
