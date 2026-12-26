//! **The rim between two outlines**: the opened face's and the hollow's,
//! both in the opened face's surface.
//!
//! The wall ends in what lies inside one outline and not the other. Where
//! the opened face goes on past the hollow, the part outside the hollow is
//! wall seen from outside, and faces as the opened face does. Where the
//! hollow goes on past the opened face, under a wall that rises from the
//! face's edge, the part outside the opened face is that wall's end, and
//! faces the other way, into the hollow. What both cover is the opening.
//!
//! So the two outlines are cut where they cross ([`crossings`]), and at each
//! crossing the walk that comes in along one goes out along the other
//! ([`splice`]). The loops that come of it are the boundaries of the parts,
//! one face to a loop. Two outlines that do not cross make no cut, and the
//! part between them is one face with a ring.
//!
//! At a crossing the four ways out alternate, so its two parts lie across
//! from each other, one of each kind, and each kind's boundary is traced
//! the way its face's boundary is.

use geom_brep::FaceSense;
use geom_core::k_stats::decide;
use geom_core::{Band, Decide, Margin, Point3, Real, Sign, Tol};

use super::{
    HeKey, RimCrossing, RimOutline, RimPiece, ShellError, ShellRead, ShellRetired, TwinIndex,
};
use crate::body::Body;
use crate::entity::{EdgeKey, EntityId, FaceKey, LoopBoundary, LoopKey, VertexKey};
use crate::euler::{EulerOpError, FaceSurface, MefSite, NewCurve};
use crate::euler_ring::MekrSite;
use crate::live::proven;
use crate::validate::{LoopCrossing, RingContact, RingOuterVerdict};

/// The two outlines that bound one rim, each a loop, and the refusals'
/// words for them.
pub(super) struct Outlines {
    /// The boundary of the opened face, or of a hole in it.
    pub(super) opened: LoopKey,
    /// The hollow's boundary there.
    pub(super) hollow: LoopKey,
    /// The opened face's sense of the chart that the rim is on. A void's
    /// opened face has a chart of its own, the other way up.
    pub(super) opened_sense: FaceSense,
    /// The face a refusal names.
    pub(super) designated: FaceKey,
    /// What is refused where the two meet and do not cross.
    pub(super) meets: &'static str,
    /// What is refused where whether they meet is not read.
    pub(super) unread: &'static str,
}

impl Outlines {
    fn refuse<T: Real>(&self, what: &'static str) -> ShellError<T> {
        ShellError::OpenFaceRimNotExpressible {
            face: self.designated,
            what,
        }
    }

    fn undecided<T: Real>(&self, verdict: RingOuterVerdict) -> ShellError<T> {
        match verdict {
            RingOuterVerdict::Escalated(source) => ShellError::Escalated { source },
            RingOuterVerdict::Unread(_) => self.refuse(self.unread),
            RingOuterVerdict::Contact(_) | RingOuterVerdict::Disjoint => self.refuse(self.meets),
        }
    }
}

/// One place where the two outlines cross.
pub(super) struct Cut<T: Real> {
    /// The half-edge of the opened face's outline there, and the place on
    /// its edge.
    opened: (HeKey, T),
    /// The same of the hollow's.
    hollow: (HeKey, T),
    point: Point3<T>,
    /// Whether the opened face's outline runs into the hollow's there.
    /// The hollow's then runs into the opened face's, as each is walked
    /// with its own region on the same hand of its own normal, and the two
    /// normals are opposite.
    enters: bool,
}

fn sign<T: Decide>(read: ShellRead, margin: Margin<T>, band: Band) -> Result<Sign, ShellError<T>> {
    decide(read, margin, band).map_err(|source| ShellError::Escalated {
        source: source.erased(),
    })
}

/// Every place where the two outlines cross, in the order that the opened
/// face's outline is walked; none where the two stand clear of each other.
/// `surface` is the chart that the rim is on.
///
/// # Errors
///
/// [`ShellError::OpenFaceRimNotExpressible`] where the two meet and do not
/// cross: at a corner, along an edge or in a touch.
/// [`ShellError::Escalated`] where that is not decided.
pub(super) fn crossings<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    outlines: &Outlines,
    surface: &geom::Surface<T>,
    thickness: T,
    band: Band,
) -> Result<Vec<Cut<T>>, ShellError<T>> {
    let planar = matches!(surface, geom::Surface::Plane { .. });
    match crate::validate::ring_outer_contact(body, outlines.opened, outlines.hollow, band) {
        // The arms that find a crossing read a plane alone.
        RingOuterVerdict::Disjoint if planar => return Ok(Vec::new()),
        RingOuterVerdict::Disjoint | RingOuterVerdict::Contact(RingContact::EdgesMeet { .. }) => {}
        other => return Err(outlines.undecided(other)),
    }
    let found = crate::validate::loop_crossings(body, outlines.opened, outlines.hollow, band)
        .map_err(|verdict| outlines.undecided(verdict))?
        .ok_or_else(|| outlines.refuse(outlines.meets))?;
    let mut cuts = Vec::with_capacity(found.len());
    for LoopCrossing { point, on_a, on_b } in found {
        let out = geom_brep::implicit_outward_normal(surface, outlines.opened_sense, point).vec();
        let runs = |(he, t): (HeKey, T)| {
            let edge = proven(&body.half_edges, he, EntityId::HalfEdge).edge;
            let data = body.linked_edge(edge, EntityId::HalfEdge(he), "edge");
            let Some(curve) = data.certified() else {
                unreachable!("{edge:?} was read as a crossing's, so it has a carrier")
            };
            let along = curve.carrier().deriv(t).normalize();
            if proven(&body.edges, edge, EntityId::Edge).he_plus == he {
                along
            } else {
                -along
            }
        };
        let turn = runs(on_a).cross(runs(on_b)).dot(out);
        let enters = match sign(ShellRead::OutlineEnters, Margin::of(turn * thickness), band)? {
            Sign::Positive => true,
            Sign::Negative => false,
            Sign::Zero => return Err(outlines.refuse(outlines.meets)),
        };
        let enters = enters != super::r1_mut(3);
        cuts.push(Cut {
            opened: on_a,
            hollow: on_b,
            point,
            enters,
        });
    }
    if super::r1_mut(1) { cuts.pop(); }
    if super::r1_mut(2) { cuts.clear(); }
    if super::r1_mut(12) && cuts.len() > 1 { let e = cuts[0].enters; cuts[0].enters = cuts[1].enters; cuts[1].enters = e; }
    Ok(cuts)
}

/// The pieces of the edges that the cuts divide, each with the source edge
/// it is a piece of, in their order along it.
#[derive(Default)]
pub(super) struct Divided {
    /// Of the operand's own edges.
    pub(super) edges: Vec<(EdgeKey, EdgeKey)>,
    /// Of the hollow's.
    pub(super) twins: Vec<(EdgeKey, EdgeKey)>,
}

/// The two half-edges that leave a crossing, one along each outline, until
/// the two vertices there are one.
pub(super) struct Way {
    opened: HeKey,
    hollow: HeKey,
    enters: bool,
}

/// Divides both outlines at every cut: a vertex on each, the two on one
/// stored point.
pub(super) fn divide<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    cuts: &[Cut<T>],
    outlines: &Outlines,
    twins: &TwinIndex,
    band: Band,
    tol: Tol,
) -> Result<(Vec<Way>, Divided), ShellError<T>> {
    let mut divided = Divided::default();
    let mut on_opened: Vec<Option<VertexKey>> = vec![None; cuts.len()];
    let mut on_hollow: Vec<Option<VertexKey>> = vec![None; cuts.len()];
    let edge_of = |body: &Body<T>, he: HeKey| proven(&body.half_edges, he, EntityId::HalfEdge).edge;
    for hollow in [false, true] {
        let place = |k: usize| {
            if hollow {
                cuts[k].hollow
            } else {
                cuts[k].opened
            }
        };
        // Each divided edge with its cuts from its far end back, so that
        // the piece that keeps its key holds the ones still to make.
        let mut by_edge: Vec<(EdgeKey, Vec<usize>)> = Vec::new();
        for k in 0..cuts.len() {
            let (he, t) = place(k);
            let edge = edge_of(body, he);
            let at = by_edge.iter().position(|(e, _)| *e == edge);
            let Some(at) = at else {
                by_edge.push((edge, vec![k]));
                continue;
            };
            let data = body.linked_edge(edge, EntityId::HalfEdge(he), "edge");
            let Some(curve) = data.certified() else {
                unreachable!("{edge:?} was read as a crossing's, so it has a carrier")
            };
            let speed = geom::carrier_speed::speed_inf(curve.carrier());
            let list = &mut by_edge[at].1;
            let mut slot = list.len();
            for (i, &other) in list.iter().enumerate() {
                let past = Margin::metered(t - place(other).1, speed);
                // question-mark: not-a-search — an order needs each cut apart from those before it.
                match sign(ShellRead::OutlineCutOrder, past, band)? {
                    Sign::Positive => {
                        slot = i;
                        break;
                    }
                    Sign::Negative => {}
                    Sign::Zero => return Err(outlines.refuse(outlines.meets)),
                }
            }
            list.insert(slot, k);
        }
        for (edge, mut list) in by_edge {
            if super::r1_mut(4) { list.reverse(); }
            let mut pieces = Vec::with_capacity(list.len() + 1);
            for k in list {
                let t = place(k).1;
                let made = match on_opened[k] {
                    Some(onto) if hollow => body.split_edge_onto(edge, t, onto, tol),
                    _ => body.split_edge_at(edge, t, cuts[k].point, tol),
                }
                .map_err(|error| outlines.rim(error))?;
                let vertex = if hollow {
                    &mut on_hollow[k]
                } else {
                    &mut on_opened[k]
                };
                *vertex = Some(made.vertex);
                pieces.push(made.new_edge);
            }
            pieces.push(edge);
            pieces.reverse();
            let (rows, source) = if hollow {
                let Some(&source) = twins.edges.get(edge) else {
                    unreachable!("{edge:?} is on the hollow's outline, so it is a twin")
                };
                (&mut divided.twins, source)
            } else {
                (&mut divided.edges, edge)
            };
            rows.extend(pieces.into_iter().map(|piece| (piece, source)));
        }
    }
    // The half-edge of `loop` that leaves `at`: one, as the vertex is new.
    let leaving = |r#loop: LoopKey, at: Option<VertexKey>| {
        cycle(body, r#loop)
            .into_iter()
            .find(|&he| Some(start(body, he)) == at)
            .unwrap_or_else(|| unreachable!("each cut put a vertex on {:?}", r#loop))
    };
    let ways = (0..cuts.len())
        .map(|k| Way {
            opened: leaving(outlines.opened, on_opened[k]),
            hollow: leaving(outlines.hollow, on_hollow[k]),
            enters: cuts[k].enters,
        })
        .collect();
    Ok((ways, divided))
}

impl Outlines {
    fn rim<T: Real>(&self, error: EulerOpError) -> ShellError<T> {
        ShellError::Rim {
            face: self.designated,
            error: error.from_driver(),
        }
    }
}

fn start<T: Real>(body: &Body<T>, he: HeKey) -> VertexKey {
    proven(&body.half_edges, he, EntityId::HalfEdge).start
}

fn cycle<T: Real>(body: &Body<T>, r#loop: LoopKey) -> Vec<HeKey> {
    let LoopBoundary::Cycle { first } = proven(&body.loops, r#loop, EntityId::Loop).boundary else {
        unreachable!("{:?} is an outline, so it is a cycle", r#loop)
    };
    body.loop_walk(first).closed("loop", first)
}

fn loop_of<T: Real>(body: &Body<T>, he: HeKey) -> LoopKey {
    proven(&body.half_edges, he, EntityId::HalfEdge).parent_loop
}

/// **At each way, the walk that comes in along one outline goes out along
/// the other**: the two vertices become one, the opened face's. Both
/// outlines are loops of the face `host` on entry. A part of the opened face takes
/// its sense, and a rising wall's end the reverse.
///
/// `host` is that face, and stays with a part of the kind it was. Returns
/// the parts, one face to each, in the order that the cuts reach
/// them, and the vertices with the source edges that cross there.
pub(super) fn splice<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    (host, ways): (FaceKey, &[Way]),
    divided: &Divided,
    outlines: &Outlines,
    twins: &TwinIndex,
    dead: &mut ShellRetired,
    tol: Tol,
) -> Result<(Vec<RimPiece>, Vec<RimCrossing>), ShellError<T>> {
    let rim = |error| outlines.rim(error);
    let opened_sense = outlines.opened_sense;
    let source_of = |body: &Body<T>, he: HeKey| -> (RimOutline, EdgeKey) {
        let edge = proven(&body.half_edges, he, EntityId::HalfEdge).edge;
        let of = |rows: &[(EdgeKey, EdgeKey)]| {
            rows.iter()
                .find(|&&(piece, _)| piece == edge)
                .map(|&(_, source)| source)
        };
        if let Some(source) = of(&divided.twins).or_else(|| twins.edges.get(edge).copied()) {
            (RimOutline::Hollow, source)
        } else {
            (RimOutline::Opened, of(&divided.edges).unwrap_or(edge))
        }
    };
    let host_is_opened = proven(&body.faces, host, EntityId::Face).sense == opened_sense;
    let mut crossings = Vec::with_capacity(ways.len());
    for way in ways {
        let (a, b) = (way.opened, way.hollow);
        crossings.push(RimCrossing {
            vertex: start(body, a),
            edge: source_of(body, a).1,
            hollow: source_of(body, b).1,
            enters: way.enters,
        });
        let (la, lb) = (loop_of(body, a), loop_of(body, b));
        let joint = if la == lb {
            // The face stays with the part of its own kind.
            let site = if way.enters == host_is_opened {
                MefSite::Chords { he1: a, he2: b }
            } else {
                MefSite::Chords { he1: b, he2: a }
            };
            let made = body
                .mef(site, NewCurve::Joint, FaceSurface::Inherit, tol)
                .map_err(rim)?;
            [made.he_plus, made.he_minus]
        } else {
            let (fa, fb) = (body.face_of_linked(a), body.face_of_linked(b));
            // Every face here but `host` was made here, so its death is no
            // row's.
            let (stays, goes) = if fb == host { (fb, fa) } else { (fa, fb) };
            if stays != goes {
                body.kfmrh(stays, goes).map_err(rim)?;
            }
            // The loop that goes is one that is a ring.
            let outer = body.proven_face(stays).outer().0;
            let (target, ring) = if lb == outer { (b, a) } else { (a, b) };
            let made = body
                .mekr(MekrSite::Cycles { target, ring }, NewCurve::Joint, tol)
                .map_err(rim)?;
            dead.loops.push(made.killed_ring);
            [made.he_plus, made.he_minus]
        };
        let kept = start(body, a);
        let he = if start(body, joint[0]) == kept {
            joint[0]
        } else {
            joint[1]
        };
        body.kev_describing(he, &[], tol).map_err(rim)?;
    }
    let mut pieces: Vec<RimPiece> = Vec::new();
    for way in ways {
        // Past a crossing where the opened face's outline runs into the
        // hollow's, it bounds what is outside the opened face.
        let (outside, within) = if way.enters {
            (way.hollow, way.opened)
        } else {
            (way.opened, way.hollow)
        };
        for (he, of) in [(outside, RimOutline::Opened), (within, RimOutline::Hollow)] {
            let face = body.face_of_linked(he);
            if let Some(held) = pieces.iter().find(|piece| piece.face == face) {
                assert!(
                    held.of == of,
                    "{face:?} is a part of the opened face and of the hollow's (kernel bug)"
                );
                continue;
            }
            let mut piece = RimPiece {
                face,
                of,
                edges: Vec::new(),
                hollow_edges: Vec::new(),
            };
            for he in cycle(body, loop_of(body, he)) {
                let (on, source) = source_of(body, he);
                let list = match on {
                    RimOutline::Opened => &mut piece.edges,
                    RimOutline::Hollow => &mut piece.hollow_edges,
                };
                if !list.contains(&source) {
                    list.push(source);
                }
            }
            pieces.push(piece);
        }
    }
    for piece in &mut pieces {
        let sense = match piece.of {
            RimOutline::Opened => opened_sense,
            RimOutline::Hollow => if super::r1_mut(5) { opened_sense } else { opened_sense.reversed() },
        };
        // A part of the other kind is wound as a ring of `host` is, and a
        // ring made a face faces the other way.
        if proven(&body.faces, piece.face, EntityId::Face).sense != sense {
            let ring = body.kfmrh(host, piece.face).map_err(rim)?.ring;
            let turned = body.mfkrh(ring, FaceSurface::Inherit).map_err(rim)?;
            piece.face = turned.face;
        }
    }
    Ok((pieces, crossings))
}
