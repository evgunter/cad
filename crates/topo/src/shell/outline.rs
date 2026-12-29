//! **The rim between two regions of one surface**: the opened face, with its
//! holes, and the hollow's section there, with its own.
//!
//! The wall ends in what one region covers and the other does not. What the
//! opened face covers past the hollow is wall seen from outside, and faces
//! as the opened face does. What the hollow covers past the opened face,
//! under a wall that rises from the face's edge, is that wall's end, and
//! faces the other way, into the hollow. What both cover is the opening.
//!
//! So every outline of the one is read against every outline of the other
//! ([`Regions::read`]), an outer boundary and a hole alike: a hole of the
//! opened face can lie under a wall that rises beside it, and no outline has
//! a partner that says where it lies. They are cut where they cross
//! ([`divide`]), and at each cut the walk that comes in along one goes out
//! along the other ([`splice`]). Each loop that comes of it, and each outline
//! that crosses none, bounds one of the two differences, as an outer boundary
//! or as a hole, and [`part`] makes a face of each piece.
//!
//! At a crossing the four ways out alternate, so its two parts lie across
//! from each other, one of each kind, and each kind's boundary is traced
//! the way its face's boundary is.

use geom_brep::FaceSense;
use geom_core::k_stats::decide;
use geom_core::ladder::{Aborts, Refusal};
use geom_core::{Band, Decide, Margin, NonzeroSign, Point3, Real, Sign, Tol};

use super::{
    HeKey, RimCrossing, RimOutline, RimPlace, RimShell, ShellError, ShellRead, ShellRetired,
    TwinIndex, cycle_of, glue_ring, loop_rekeyed,
};
use crate::body::Body;
use crate::contain::{CurvedPlacement, FaceContainment};
use crate::containment::LoopContainment;
use crate::entity::{EdgeKey, EntityId, FaceKey, LoopKey, VertexKey};
use crate::euler::{EulerOpError, FaceSurface, MefSite, NewCurve};
use crate::euler_ring::MekrSite;
use crate::live::proven;
use crate::loop_side::{self, DivisionSide, VertexPlaced};
use crate::loop_winding::LoopWinding;
use crate::validate::{LoopCrossing, NoCrossings};

fn m(n: &str) -> bool {
    std::env::var("R3_MUT").is_ok_and(|v| v == n)
}
const BESIDE_OPEN: &str = "it shares an edge with another open face, so no wall ends there";
const UNREAD: &str = "whether an outline of the open face meets one of the hollow behind it could \
                      not be read";
const PLACE_UNREAD: &str = "whether an outline of the open face lies over the hollow behind it, \
                            or one of the hollow's over the face, could not be read";
const PARTS_UNREAD: &str = "which outlines bound one piece of the rim could not be read";

/// The two regions that bound one rim, each a face of one shell of the same
/// solid until [`join`].
pub(super) struct Regions {
    /// The opened face.
    pub(super) opened: FaceKey,
    /// The hollow's face there.
    pub(super) hollow: FaceKey,
    /// The operand's shell that the opened face is on.
    pub(super) side: RimShell,
    /// The face a refusal names.
    pub(super) designated: FaceKey,
    /// Whether another opened face shares an edge with the opened one: the
    /// two regions then run along each other there.
    pub(super) beside_open: bool,
}

/// One outline of either region.
struct Outline {
    key: LoopKey,
    /// The region it bounds.
    of: RimOutline,
    /// Whether it bounds a hole of it.
    ring: bool,
    /// The outlines that are cut with it, itself among them, by the least
    /// index of them.
    group: usize,
    /// The region that the rim's part beside it lies in, where no cut is on
    /// it.
    clear: Option<RimOutline>,
}

/// One place where two outlines cross.
pub(super) struct Cut<T: Real> {
    /// The half-edge of the opened face's outline there, and the place on
    /// its edge.
    opened: (HeKey, T),
    /// The same of the hollow's.
    hollow: (HeKey, T),
    point: Point3<T>,
    /// Whether the opened face's outline runs into the hollow's region
    /// there. The hollow's then runs into the opened face's, as each is
    /// walked with its own region on the same hand of its own normal, and
    /// the two normals are opposite.
    enters: bool,
    /// The group of the two outlines.
    group: usize,
}

/// How the two regions' outlines lie.
pub(super) struct Lie<T: Real> {
    /// Every outline, the opened face's first, each region's outer boundary
    /// before its holes.
    outlines: Vec<Outline>,
    /// Every crossing, in the order that the opened face's outlines are
    /// walked.
    pub(super) cuts: Vec<Cut<T>>,
}

fn sign<T: Decide>(read: ShellRead, margin: Margin<T>, band: Band) -> Result<Sign, ShellError<T>> {
    decide(read, margin, band).map_err(|source| ShellError::Escalated {
        source: source.erased(),
    })
}

impl Regions {
    fn refuse<T: Real>(&self, what: &'static str) -> ShellError<T> {
        ShellError::OpenFaceRimNotExpressible {
            face: self.designated,
            what,
        }
    }

    /// Two outlines meet and do not cross.
    fn touch<T: Real>(&self) -> ShellError<T> {
        if self.beside_open && !m("beside") {
            self.refuse(BESIDE_OPEN)
        } else {
            ShellError::OpeningTouched {
                face: self.designated,
            }
        }
    }

    fn rim<T: Real>(&self, error: EulerOpError) -> ShellError<T> {
        ShellError::Rim {
            face: self.designated,
            error: error.from_driver(),
        }
    }

    /// The face that stays: the outer of the two beside walls that all go
    /// down from the opened face. The hollow is inside the operand's outer
    /// shell, and round its void.
    fn host(&self) -> (FaceKey, FaceKey) {
        match self.side {
            RimShell::Outer => (self.opened, self.hollow),
            RimShell::Void => (self.hollow, self.opened),
        }
    }

    /// **How the outlines lie**: where each of the opened face's crosses each
    /// of the hollow's, and, of an outline that crosses none, which side of
    /// the other region it is on.
    ///
    /// # Errors
    ///
    /// Where two meet and do not cross (at a corner, along an edge or in a
    /// touch), [`ShellError::OpeningTouched`], or
    /// [`ShellError::OpenFaceRimNotExpressible`] beside another opened face,
    /// and the latter too where that or a side is not read;
    /// [`ShellError::Escalated`] where it is not decided;
    /// [`ShellError::OpeningFilled`] where the two regions have nothing in
    /// common.
    pub(super) fn read<T: Decide + crate::props::AtRestPolicy>(
        &self,
        body: &Body<T>,
        thickness: T,
        band: Band,
    ) -> Result<Lie<T>, ShellError<T>> {
        let mut outlines: Vec<Outline> = Vec::new();
        for (face, of) in [
            (self.opened, RimOutline::Opened),
            (self.hollow, RimOutline::Hollow),
        ] {
            let data = proven(&body.faces, face, EntityId::Face);
            let rings = data.rings.iter().map(|&ring| (ring, true));
            for (key, ring) in core::iter::once((data.outer, false)).chain(rings) {
                outlines.push(Outline {
                    key,
                    of,
                    ring,
                    group: outlines.len(),
                    clear: None,
                });
            }
        }
        let first = outlines.iter().position(|o| o.of == RimOutline::Hollow);
        let first = first.unwrap_or_else(|| unreachable!("a face has an outer loop"));
        let mut cuts: Vec<Cut<T>> = Vec::new();
        for a in 0..first {
            for b in first..outlines.len() {
                if m("skip_ring_outer") && outlines[a].ring != outlines[b].ring {
                    continue;
                }
                if m("skip_ring_ring") && outlines[a].ring && outlines[b].ring {
                    continue;
                }
                let found = self.crossings(body, (outlines[a].key, outlines[b].key), band)?;
                if found.is_empty() {
                    continue;
                }
                let group = outlines[a].group.min(outlines[b].group);
                let of_either = [outlines[a].group, outlines[b].group];
                for outline in &mut outlines {
                    if of_either.contains(&outline.group) {
                        outline.group = group;
                    }
                }
                for cut in &mut cuts {
                    if !m("cut_group") && of_either.contains(&cut.group) {
                        cut.group = group;
                    }
                }
                for at in found {
                    let enters = self.enters(body, &at, thickness, band)?;
                    cuts.push(Cut {
                        opened: at.on_a,
                        hollow: at.on_b,
                        point: at.point,
                        enters,
                        group,
                    });
                }
            }
        }
        for outline in &mut outlines {
            if cuts.iter().any(|cut| cut.group == outline.group) {
                continue;
            }
            let (other, over, past) = match outline.of {
                RimOutline::Opened => (self.hollow, RimOutline::Hollow, RimOutline::Opened),
                RimOutline::Hollow => (self.opened, RimOutline::Opened, RimOutline::Hollow),
            };
            let inside = self.lies_in(body, outline.key, other, band)?;
            // An outline inside the other region has the opening on its own
            // region's side, and the other's difference on its far side.
            let inside = inside != m("side");
            outline.clear = Some(if inside { over } else { past });
        }
        // Two regions of which neither outer boundary is over the other
        // region, and no outlines cross, have no place in common.
        let apart = |at: usize| outlines[at].clear == Some(outlines[at].of);
        if !m("no_filled") && cuts.is_empty() && apart(0) && apart(first) {
            return Err(ShellError::OpeningFilled {
                face: self.designated,
            });
        }
        Ok(Lie { outlines, cuts })
    }

    fn crossings<T: Decide + crate::props::AtRestPolicy>(
        &self,
        body: &Body<T>,
        (opened, hollow): (LoopKey, LoopKey),
        band: Band,
    ) -> Result<Vec<LoopCrossing<T>>, ShellError<T>> {
        let read = crate::validate::loop_crossings(body, opened, hollow, band);
        if (m("unread_empty") && matches!(read, Err(NoCrossings::Unread)))
            || (m("meet_empty") && matches!(read, Err(NoCrossings::Meet)))
        {
            return Ok(Vec::new());
        }
        read.map_err(|none| match none {
            NoCrossings::Meet if m("meet_other") => self.refuse(UNREAD),
            NoCrossings::Meet => self.touch(),
            NoCrossings::Unread => self.refuse(UNREAD),
            NoCrossings::Undecided(source) => ShellError::Escalated { source },
        })
    }

    /// Whether the opened face's outline runs into the hollow's region at a
    /// crossing.
    fn enters<T: Decide>(
        &self,
        body: &Body<T>,
        at: &LoopCrossing<T>,
        thickness: T,
        band: Band,
    ) -> Result<bool, ShellError<T>> {
        let view = body.proven_face(self.opened);
        let sense = view.record().sense;
        let out =
            geom_brep::implicit_outward_normal(view.expect_described(), sense, at.point).vec();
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
        let turn = runs(at.on_a).cross(runs(at.on_b)).dot(out);
        match sign(ShellRead::OutlineEnters, Margin::of(turn * thickness), band)? {
            Sign::Positive => Ok(!m("enters")),
            Sign::Negative => Ok(m("enters")),
            Sign::Zero => Err(self.touch()),
        }
    }

    /// Whether `outline`, which crosses no outline of `region` and touches
    /// none, lies in it. The first of its corners that places says it: each
    /// is clear of the region's boundary, so whichever corner the outline
    /// starts at, the answer is the same.
    fn lies_in<T: Decide + crate::props::AtRestPolicy>(
        &self,
        body: &Body<T>,
        outline: LoopKey,
        region: FaceKey,
        band: Band,
    ) -> Result<bool, ShellError<T>> {
        let place = |at| {
            let placed = crate::contain::placement_unheld(body, region, at, band);
            placed.map(|(placed, ..)| match placed {
                CurvedPlacement::Trim(Some(FaceContainment::In)) => VertexPlaced::Inside,
                CurvedPlacement::Trim(Some(FaceContainment::Out)) => VertexPlaced::Outside,
                // On the boundary, or not placed: the next corner is read.
                CurvedPlacement::Trim(_) | CurvedPlacement::OffCarrier => VertexPlaced::On(()),
            })
        };
        self.side_of(body, outline, place, crate::contain::ContainError::refusal)
    }

    /// Whether loop `outer` of a flat face holds loop `inner`, which it
    /// neither crosses nor touches, by the first corner of `inner` that
    /// places, as [`Self::lies_in`] reads one.
    fn holds<T: Decide + crate::props::AtRestPolicy>(
        &self,
        body: &Body<T>,
        (outer, inner): (LoopKey, LoopKey),
        plane: geom::Frame<T>,
        band: Band,
    ) -> Result<bool, ShellError<T>> {
        let place = |at| {
            let placed = crate::point_in_loop(body, outer, plane, at, band);
            placed.map(|placed| match placed {
                LoopContainment::In => VertexPlaced::Inside,
                LoopContainment::Out => VertexPlaced::Outside,
                LoopContainment::OnBoundary => VertexPlaced::On(()),
            })
        };
        self.side_of(body, inner, place, crate::PointInLoopError::refusal)
    }

    /// Each of `holes` with the innermost of `outers` that holds it. The
    /// loops are a flat face's, and none crosses or touches another, so of
    /// two that hold one hole, one holds the other.
    fn nested<T: Decide + crate::props::AtRestPolicy>(
        &self,
        body: &Body<T>,
        (outers, holes): (&[LoopKey], &[LoopKey]),
        plane: geom::Frame<T>,
        band: Band,
    ) -> Result<Vec<(LoopKey, LoopKey)>, ShellError<T>> {
        let mut placed = Vec::with_capacity(holes.len());
        for &hole in holes {
            let mut innermost: Option<LoopKey> = None;
            for &outer in outers {
                if self.holds(body, (outer, hole), plane, band)?
                    && innermost.map_or(Ok(true), |held| {
                        if m("outermost") {
                            return Ok(false);
                        }
                        if m("last") {
                            return Ok(true);
                        }
                        self.holds(body, (held, outer), plane, band)
                    })?
                {
                    innermost = Some(outer);
                }
            }
            placed.push((innermost.ok_or_else(|| self.refuse(PARTS_UNREAD))?, hole));
        }
        Ok(placed)
    }

    /// Whether `outline` lies inside, by the first of its corners that `place`
    /// places.
    fn side_of<T: Decide, E>(
        &self,
        body: &Body<T>,
        outline: LoopKey,
        mut place: impl FnMut(Point3<T>) -> Result<VertexPlaced<()>, E>,
        standing: impl Fn(&E) -> Result<Refusal, Aborts>,
    ) -> Result<bool, ShellError<T>> {
        let corners = cycle_of(body, outline)
            .into_iter()
            .map(|he| body.resolve_vertex_point(start(body, he), crate::live::Proven));
        let read = |at| loop_side::sided(loop_side::of_reading(place(at), &standing));
        let asked = ShellRead::OutlinePlaced;
        match loop_side::side_of_a_loop_the_division_does_not_cross(asked, corners, read) {
            Ok(DivisionSide::Inside) => Ok(true),
            Ok(DivisionSide::Outside) => Ok(false),
            Ok(DivisionSide::Unsaid) => Err(self.refuse(PLACE_UNREAD)),
            Err(refused) => Err(match standing(&refused) {
                Ok(Refusal::Margin(source)) => ShellError::Escalated { source },
                _ => self.refuse(PLACE_UNREAD),
            }),
        }
    }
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

impl Divided {
    /// The outline that `edge` is on, and the source edge it stands for: a
    /// piece by the edge that was divided, a cavity twin by its source, and
    /// any other edge by itself.
    pub(super) fn source(&self, edge: EdgeKey, twins: &TwinIndex) -> (RimOutline, EdgeKey) {
        let of = |rows: &[(EdgeKey, EdgeKey)]| {
            let row = rows.iter().find(|&&(piece, _)| piece == edge);
            row.map(|&(_, source)| source)
        };
        if let Some(source) = of(&self.twins).or_else(|| twins.edges.get(edge).copied()) {
            (RimOutline::Hollow, source)
        } else {
            (RimOutline::Opened, of(&self.edges).unwrap_or(edge))
        }
    }
}

/// The two half-edges that leave a crossing, one along each outline, until
/// the two vertices there are one.
pub(super) struct Way {
    opened: HeKey,
    hollow: HeKey,
    enters: bool,
    group: usize,
}

/// Divides every outline at every cut on it: a vertex on each of the two
/// that cross, both on one stored point.
pub(super) fn divide<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    cuts: &[Cut<T>],
    regions: &Regions,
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
                    Sign::Positive if m("order") => {}
                    Sign::Positive => {
                        slot = i;
                        break;
                    }
                    Sign::Negative => {}
                    Sign::Zero => return Err(regions.touch()),
                }
            }
            list.insert(slot, k);
        }
        for (edge, list) in by_edge {
            let mut pieces = Vec::with_capacity(list.len() + 1);
            for k in list {
                let t = place(k).1;
                let made = match on_opened[k] {
                    Some(onto) if hollow => body.split_edge_onto(edge, t, onto, tol),
                    _ => body.split_edge_at(edge, t, cuts[k].point, tol),
                }
                .map_err(|error| regions.rim(error))?;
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
    // The half-edge of the outline of `he` that leaves `at`: one, as the
    // vertex is new.
    let leaving = |he: HeKey, at: Option<VertexKey>| {
        cycle_of(body, loop_of(body, he))
            .into_iter()
            .find(|&he| Some(start(body, he)) == at)
            .unwrap_or_else(|| unreachable!("each cut put a vertex on the loop of {he:?}"))
    };
    let ways = (0..cuts.len())
        .map(|k| Way {
            opened: leaving(cuts[k].opened.0, on_opened[k]),
            hollow: leaving(cuts[k].hollow.0, on_hollow[k]),
            enters: cuts[k].enters,
            group: cuts[k].group,
        })
        .collect();
    Ok((ways, divided))
}

fn start<T: Real>(body: &Body<T>, he: HeKey) -> VertexKey {
    proven(&body.half_edges, he, EntityId::HalfEdge).start
}

fn loop_of<T: Real>(body: &Body<T>, he: HeKey) -> LoopKey {
    proven(&body.half_edges, he, EntityId::HalfEdge).parent_loop
}

/// **The two shells joined through the opening**: every outline of both
/// regions becomes a loop of the face that stays, and the hollow's shell
/// fuses into the operand's. Returns that face, which the parts are then
/// made from.
pub(super) fn join<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    regions: &Regions,
    dead: &mut ShellRetired,
    tol: Tol,
) -> Result<FaceKey, ShellError<T>> {
    let rim = |error| regions.rim(error);
    let (host, guest) = regions.host();
    // The face that dies has to be free of rings, so each is promoted first
    // and joined after. A face made here is in no row, and nor is its death.
    let surface = |body: &Body<T>, face| proven(&body.faces, face, EntityId::Face).surface;
    let (from, onto) = (surface(body, guest), surface(body, host));
    let mut promoted = Vec::new();
    for ring in proven(&body.faces, guest, EntityId::Face).rings.clone() {
        let made = body.mfkrh_minting(ring, FaceSurface::Inherit, tol);
        promoted.push((made.map_err(rim)?.face, ring));
    }
    let glued = glue_ring(body, host, guest, regions.designated, tol, dead)?;
    for (face, ring) in promoted {
        let carried = loop_rekeyed(body, ring, from, onto);
        let killed = body
            .kfmrh_describing(host, face, &carried, tol)
            .map_err(rim)?;
        dead.surfaces.extend(killed.killed_surface);
    }
    debug_assert!(
        glued
            .killed_shell
            .is_none_or(|shell| dead.shells.contains(&shell)),
        "the glue lists the shell that it fuses away"
    );
    Ok(host)
}

/// **At each way, the walk that comes in along one outline goes out along
/// the other**: the two vertices become one, the opened face's. Every
/// outline is a loop of `host`, and so is every loop that comes of it.
pub(super) fn splice<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    host: FaceKey,
    ways: &[Way],
    regions: &Regions,
    dead: &mut ShellRetired,
    tol: Tol,
) -> Result<(), ShellError<T>> {
    let rim = |error| regions.rim(error);
    for way in ways {
        let (a, b) = (way.opened, way.hollow);
        let (la, lb) = (loop_of(body, a), loop_of(body, b));
        let joint = if la == lb {
            let site = MefSite::Chords { he1: a, he2: b };
            let made = body
                .mef(site, NewCurve::Joint, FaceSurface::Inherit, tol)
                .map_err(rim)?;
            // Only `host` was in a row.
            body.kfmrh(host, made.face).map_err(rim)?;
            [made.he_plus, made.he_minus]
        } else {
            // The loop that goes is a ring.
            let outer = proven(&body.faces, host, EntityId::Face).outer;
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
    Ok(())
}

impl<T: Real> Lie<T> {
    /// Where `face`, a part of the rim, stands: `single_hole` says whether the
    /// opened face has just one hole.
    pub(super) fn place(&self, body: &Body<T>, face: FaceKey, single_hole: bool) -> RimPlace {
        let bounds: Vec<_> = body.proven_face(face).record().loop_keys().collect();
        let clear = |of| {
            let uncut = |o: &&Outline| o.of == of && o.clear.is_some() && bounds.contains(&o.key);
            self.outlines.iter().find(uncut)
        };
        let both = clear(RimOutline::Opened).zip(clear(RimOutline::Hollow));
        match (both, bounds.len()) {
            (Some((a, b)), 2) if (!a.ring && !b.ring) || m("round_any") => RimPlace::Round,
            (Some((a, b)), 2) if a.ring && b.ring && (single_hole || m("any_hole")) => RimPlace::Hole,
            _ => RimPlace::Between,
        }
    }
}

/// One piece of a difference: its outer boundary, and its holes.
struct Piece {
    of: RimOutline,
    outer: LoopKey,
    holes: Vec<LoopKey>,
}

/// **The rim's parts, a face to each**, from the loops of `host`, which
/// [`splice`] left. A part of the opened face takes the face's sense, and a
/// rising wall's end the reverse. `host` stays, as a part of the kind it was,
/// where its outer boundary still bounds one, and dies otherwise.
///
/// Returns each part's face and the region it lies in.
pub(super) fn part<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    host: FaceKey,
    (lie, ways): (&Lie<T>, &[Way]),
    regions: &Regions,
    twins: &TwinIndex,
    dead: &mut ShellRetired,
    band: Band,
) -> Result<Vec<(FaceKey, RimOutline)>, ShellError<T>> {
    let rim = |error| regions.rim(error);
    let host_of = match regions.side {
        RimShell::Outer => RimOutline::Opened,
        RimShell::Void => RimOutline::Hollow,
    };
    let pieces = pieces(body, host, (lie, ways), (regions, host_of), twins, band)?;
    let held = proven(&body.faces, host, EntityId::Face).outer;
    let stays = |piece: &Piece| piece.outer == held && piece.of == host_of;
    // A ring of `face`, which lies in `on`, made a face that lies in `of`.
    let promoted = |body: &mut Body<T>, ring, (on, of): (RimOutline, RimOutline)| {
        let made = if (on == of) != m("sense") {
            body.mfkrh_piece(ring)
        } else {
            body.mfkrh(ring, FaceSurface::Inherit)
        };
        made.map(|made| made.face).map_err(rim)
    };
    let mut faces: Vec<Option<FaceKey>> = Vec::with_capacity(pieces.len());
    for piece in &pieces {
        let face = if stays(piece) {
            Some(host)
        } else if piece.outer == held {
            None
        } else {
            Some(promoted(body, piece.outer, (host_of, piece.of))?)
        };
        for &hole in &piece.holes {
            if let Some(face) = face.filter(|&face| face != host && hole != held) {
                body.ring_move(hole, face).map_err(rim)?;
            }
        }
        faces.push(face);
    }
    if !pieces.iter().any(stays) {
        // The outer boundary of `host` is a hole of a part now, or the outer
        // boundary of one that faces the other way: it goes to another face
        // as a ring, and `host` dies.
        let hole_of = pieces.iter().position(|piece| piece.holes.contains(&held));
        let other = hole_of.or_else(|| faces.iter().position(Option::is_some));
        let Some((other, onto)) = other.and_then(|at| Some((at, faces[at]?))) else {
            return Err(regions.refuse(PARTS_UNREAD));
        };
        let turned = faces.iter().position(Option::is_none);
        if let Some(turned) = turned {
            for &hole in &pieces[turned].holes {
                body.ring_move(hole, onto).map_err(rim)?;
            }
        }
        body.kfmrh(onto, host).map_err(rim)?;
        dead.faces.push(host);
        if let Some(turned) = turned {
            let of = (pieces[other].of, pieces[turned].of);
            let face = promoted(body, held, of)?;
            for &hole in &pieces[turned].holes {
                body.ring_move(hole, face).map_err(rim)?;
            }
            faces[turned] = Some(face);
        }
    }
    let made = faces.into_iter().zip(&pieces);
    Ok(made
        .map(|(face, piece)| {
            let face = face.unwrap_or_else(|| unreachable!("every piece has a face by now"));
            (face, piece.of)
        })
        .collect())
}

/// The loops of `host` sorted into the pieces that they bound, in the order
/// of the pieces' outer boundaries on `host`.
///
/// **What each loop bounds.** An outline that crosses none bounds what
/// [`Regions::read`] placed beside it, as its own region's boundary does
/// where that is a part of its region, and the other way round where it is
/// not. A loop of a cut group bounds what its crossings say. Two outlines cut
/// with no third, both outer boundaries or both holes, are the edges of two
/// discs, whose differences have no hole, so every loop is an outer boundary;
/// in any other group a loop's turn says which it is, and that is read on a
/// plane alone.
fn pieces<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    host: FaceKey,
    (lie, ways): (&Lie<T>, &[Way]),
    (regions, host_of): (&Regions, RimOutline),
    twins: &TwinIndex,
    band: Band,
) -> Result<Vec<Piece>, ShellError<T>> {
    let unread = || regions.refuse(PARTS_UNREAD);
    let view = body.proven_face(host);
    let plane = match view.expect_described() {
        geom::Surface::Plane { frame } => Some(match view.record().sense {
            FaceSense::ALONG => *frame,
            _ => frame.reversed(),
        }),
        _ => None,
    };
    // The plane as a part that lies in `of` faces.
    let facing = |of: RimOutline| {
        plane.map(|frame| {
            if of == host_of {
                frame
            } else {
                frame.reversed()
            }
        })
    };
    let mut outers: Vec<(RimOutline, LoopKey)> = Vec::new();
    let mut holes: Vec<(RimOutline, LoopKey)> = Vec::new();
    let record = view.record();
    for key in record.loop_keys() {
        let clear = lie.outlines.iter().find(|o| o.key == key);
        let clear = clear.and_then(|o| Some((o, o.clear?)));
        let (of, outer) = if let Some((outline, of)) = clear {
            (of, (of == outline.of) != (outline.ring && !m("clear_ring")))
        } else {
            let mut bounds: Option<(RimOutline, usize)> = None;
            for way in ways {
                // Past a crossing where the opened face's outline runs into
                // the hollow's region, it bounds what is outside the opened
                // face.
                let (opened, hollow) = if way.enters {
                    (RimOutline::Hollow, RimOutline::Opened)
                } else {
                    (RimOutline::Opened, RimOutline::Hollow)
                };
                for (he, of) in [(way.opened, opened), (way.hollow, hollow)] {
                    if loop_of(body, he) != key {
                        continue;
                    }
                    if !m("no_mixed") && bounds.is_some_and(|(other, _)| other != of) {
                        return Err(unread());
                    }
                    bounds = Some((of, way.group));
                }
            }
            let (of, group) = bounds.ok_or_else(unread)?;
            let mut cut = lie.outlines.iter().filter(|o| o.group == group);
            let discs = match (cut.next(), cut.next(), cut.next()) {
                (Some(a), Some(b), None) => a.ring == b.ring,
                _ => m("discs_all"),
            };
            let outer = if discs && !m("discs_none") {
                true
            } else {
                let normal = facing(of).ok_or_else(unread)?.axis();
                match body.planar_loop_winding(key, normal, band) {
                    LoopWinding::Wound(Ok(turn)) => turn == NonzeroSign::Positive,
                    LoopWinding::Wound(Err(at)) => {
                        return Err(ShellError::Escalated { source: at.gap });
                    }
                    LoopWinding::EnclosesNothing | LoopWinding::Unsupported(_) => {
                        return Err(unread());
                    }
                }
            };
            (of, outer)
        };
        if outer { &mut outers } else { &mut holes }.push((of, key));
    }
    let mut pieces: Vec<Piece> = outers
        .iter()
        .map(|&(of, outer)| Piece {
            of,
            outer,
            holes: Vec::new(),
        })
        .collect();
    for of in [RimOutline::Opened, RimOutline::Hollow] {
        let its = |all: &[(RimOutline, LoopKey)]| -> Vec<LoopKey> {
            let of_it = all.iter().filter(|&&(on, _)| on == of);
            of_it.map(|&(_, key)| key).collect()
        };
        let (outers, holes) = (its(&outers), its(&holes));
        let placed: Vec<(LoopKey, LoopKey)> = match (&outers[..], &holes[..], facing(of)) {
            (_, [], _) => Vec::new(),
            (&[outer], holes, _) => holes.iter().map(|&hole| (outer, hole)).collect(),
            (outers, holes, Some(plane)) => regions.nested(body, (outers, holes), plane, band)?,
            // Off a plane a hole lies in the loop that stands for it.
            (outers, holes, None) => {
                let stands = |key| stands_for(body, key, twins);
                let twin = |hole| outers.iter().find(|&&outer| m("twin_any") || stands(outer) == stands(hole));
                let placed = holes.iter().map(|&hole| Some((*twin(hole)?, hole)));
                placed.collect::<Option<_>>().ok_or_else(unread)?
            }
        };
        for (outer, hole) in placed {
            let piece = pieces.iter_mut().find(|piece| piece.outer == outer);
            let Some(piece) = piece else {
                unreachable!("{hole:?} was placed in an outer boundary of the same list")
            };
            piece.holes.push(hole);
        }
    }
    Ok(pieces)
}

/// The operand's edges that a loop's stand for, sorted.
fn stands_for<T: Real>(body: &Body<T>, r#loop: LoopKey, twins: &TwinIndex) -> Vec<EdgeKey> {
    let mut edges: Vec<EdgeKey> = cycle_of(body, r#loop)
        .into_iter()
        .map(|he| {
            let edge = proven(&body.half_edges, he, EntityId::HalfEdge).edge;
            twins.edges.get(edge).copied().unwrap_or(edge)
        })
        .collect();
    edges.sort_unstable();
    edges
}

/// The vertices where outlines cross, with the source edges that cross
/// there.
pub(super) fn crossed<T: Real>(
    body: &Body<T>,
    ways: &[Way],
    divided: &Divided,
    twins: &TwinIndex,
) -> Vec<RimCrossing> {
    let source = |he| divided.source(proven(&body.half_edges, he, EntityId::HalfEdge).edge, twins);
    ways.iter()
        .map(|way| RimCrossing {
            vertex: start(body, way.opened),
            edge: if m("cross_names") { source(way.hollow).1 } else { source(way.opened).1 },
            hollow: source(way.hollow).1,
            enters: way.enters,
        })
        .collect()
}
