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
    HeKey, RimCrossing, RimOutline, RimPart, RimPlace, RimShell, ShellError, ShellRead,
    ShellRetired, TwinIndex, cycle_of, glue_ring, loop_rekeyed,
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
use crate::moved_cells::EdgeOrigin;
use crate::validate::{LoopCrossing, NoCrossings};

const BESIDE_OPEN: &str = "it shares an edge with another open face, so no wall ends there";
const UNREAD: &str = "whether an outline of the open face meets one of the hollow behind it could \
                      not be read";
const PLACE_UNREAD: &str = "whether an outline of the open face lies over the hollow behind it, \
                            or one of the hollow's over the face, could not be read";
const TURN_UNREAD: &str = "which outlines bound one piece of the rim could not be read";
/// The readings of how the outlines lie contradict each other, which no body
/// is a reason for.
const LIE_TORN: &str = "how the outlines of the open face and of the hollow behind it lie was \
                        read in two ways, which may be a kernel bug worth reporting";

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
    /// The edges that it walks, as they were before any cut.
    edges: Vec<EdgeKey>,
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
    /// The opened face's outline, as an index of [`Lie::outlines`].
    outline: usize,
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

    /// Two outlines meet and do not cross. `opens` says whether the two
    /// regions have a place in common, so that a wall a little thicker leaves
    /// some of the opening too.
    fn touch<T: Real>(&self, opens: bool) -> ShellError<T> {
        if self.beside_open {
            self.refuse(BESIDE_OPEN)
        } else {
            ShellError::OpeningTouched {
                face: self.designated,
                thicker: opens,
            }
        }
    }

    /// Whether a corner of either region is inside the other, which shows that
    /// the two have a place in common. One that is not placed shows nothing.
    fn overlap<T: Decide + crate::props::AtRestPolicy>(&self, body: &Body<T>, band: Band) -> bool {
        let regions = [(self.opened, self.hollow), (self.hollow, self.opened)];
        regions.into_iter().any(|(region, other)| {
            let loops = proven(&body.faces, region, EntityId::Face).loop_keys();
            let corners = loops.flat_map(|r#loop| cycle_of(body, r#loop));
            corners.into_iter().any(|he| {
                let at = body.resolve_vertex_point(start(body, he), crate::live::Proven);
                let placed = crate::contain::placement_unheld(body, other, at, band);
                matches!(
                    placed,
                    Ok((CurvedPlacement::Trim(Some(FaceContainment::In)), ..))
                )
            })
        })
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
                    edges: edges_of(body, key),
                });
            }
        }
        let first = outlines.iter().position(|o| o.of == RimOutline::Hollow);
        let first = first.unwrap_or_else(|| unreachable!("a face has an outer loop"));
        let mut cuts: Vec<Cut<T>> = Vec::new();
        for a in 0..first {
            for b in first..outlines.len() {
                let found = self.crossings(body, &outlines[a], &outlines[b], band)?;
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
                for at in found {
                    let enters = self.enters(body, &at, thickness, band)?;
                    cuts.push(Cut {
                        opened: at.on_a,
                        hollow: at.on_b,
                        point: at.point,
                        enters,
                        outline: a,
                    });
                }
            }
        }
        let groups: Vec<usize> = outlines.iter().map(|o| o.group).collect();
        for outline in &mut outlines {
            if groups
                .iter()
                .filter(|&&group| group == outline.group)
                .count()
                > 1
            {
                continue;
            }
            let (other, over, past) = match outline.of {
                RimOutline::Opened => (self.hollow, RimOutline::Hollow, RimOutline::Opened),
                RimOutline::Hollow => (self.opened, RimOutline::Opened, RimOutline::Hollow),
            };
            let inside = self.lies_in(body, outline.key, other, band)?;
            // An outline inside the other region has the opening on its own
            // region's side, and the other's difference on its far side.
            outline.clear = Some(if inside { over } else { past });
        }
        // Two regions of which neither outer boundary is over the other
        // region, and no outlines cross, have no place in common.
        let apart = |at: usize| outlines[at].clear == Some(outlines[at].of);
        if cuts.is_empty() && apart(0) && apart(first) {
            return Err(ShellError::OpeningFilled {
                face: self.designated,
            });
        }
        Ok(Lie { outlines, cuts })
    }

    fn crossings<T: Decide + crate::props::AtRestPolicy>(
        &self,
        body: &Body<T>,
        opened: &Outline,
        hollow: &Outline,
        band: Band,
    ) -> Result<Vec<LoopCrossing<T>>, ShellError<T>> {
        crate::validate::loop_crossings(body, opened.key, hollow.key, band).map_err(|none| {
            match none {
                NoCrossings::Meet => self.touch(self.overlap(body, band)),
                NoCrossings::Unread => self.refuse(UNREAD),
                NoCrossings::Undecided(source) => ShellError::Escalated { source },
            }
        })
    }

    /// Whether the opened face's outline runs into the hollow's region at a
    /// crossing.
    fn enters<T: Decide + crate::props::AtRestPolicy>(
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
            Sign::Positive => Ok(true),
            Sign::Negative => Ok(false),
            Sign::Zero => Err(self.touch(self.overlap(body, band))),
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

    /// Whether `pair.outer`, a loop of a flat face, holds `pair.hole`, which it
    /// neither crosses nor touches, by the first corner of the hole that
    /// places, as [`Self::lies_in`] reads one.
    fn holds<T: Decide + crate::props::AtRestPolicy>(
        &self,
        body: &Body<T>,
        pair: Placed,
        plane: geom::Frame<T>,
        band: Band,
    ) -> Result<bool, ShellError<T>> {
        let place = |at| {
            let placed = crate::point_in_loop(body, pair.outer, plane, at, band);
            placed.map(|placed| match placed {
                LoopContainment::In => VertexPlaced::Inside,
                LoopContainment::Out => VertexPlaced::Outside,
                LoopContainment::OnBoundary => VertexPlaced::On(()),
            })
        };
        self.side_of(body, pair.hole, place, crate::PointInLoopError::refusal)
    }

    /// Each hole of `loops` with the innermost outer boundary that holds it. The
    /// loops are a flat face's, and none crosses or touches another, so of
    /// two that hold one hole, one holds the other.
    fn nested<T: Decide + crate::props::AtRestPolicy>(
        &self,
        body: &Body<T>,
        loops: &Sorted,
        plane: geom::Frame<T>,
        band: Band,
    ) -> Result<Vec<Placed>, ShellError<T>> {
        let mut placed = Vec::with_capacity(loops.holes.len());
        for &hole in &loops.holes {
            let mut innermost: Option<LoopKey> = None;
            for &outer in &loops.outers {
                let pair = Placed { hole, outer };
                if self.holds(body, pair, plane, band)?
                    && innermost.map_or(Ok(true), |held| {
                        let pair = Placed {
                            hole: outer,
                            outer: held,
                        };
                        self.holds(body, pair, plane, band)
                    })?
                {
                    innermost = Some(outer);
                }
            }
            let outer = innermost.ok_or_else(|| self.refuse(LIE_TORN))?;
            placed.push(Placed { hole, outer });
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
    pub(super) twins: Vec<(EdgeKey, EdgeOrigin)>,
}

/// What an edge of a rim is of the source body.
pub(super) enum Source {
    /// The operand's own edge, or a piece of it.
    Own(EdgeKey),
    /// A cavity twin, or a piece of one.
    Twin(EdgeOrigin),
}

impl Divided {
    /// What `edge` is: a piece by the edge that was divided, a cavity twin by
    /// its row, and any other edge by itself.
    pub(super) fn source(&self, edge: EdgeKey, twins: &TwinIndex) -> Source {
        let twin = self.twins.iter().find(|(piece, _)| *piece == edge);
        if let Some(origin) = twin.map(|row| &row.1).or_else(|| twins.edges.get(edge)) {
            return Source::Twin(origin.clone());
        }
        let own = self.edges.iter().find(|&&(piece, _)| piece == edge);
        Source::Own(own.map_or(edge, |row| row.1))
    }
}

/// The two half-edges that leave a crossing, one along each outline, until
/// the two vertices there are one.
pub(super) struct Way {
    opened: HeKey,
    hollow: HeKey,
    enters: bool,
    /// The opened face's outline, as [`Cut::outline`].
    outline: usize,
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
                    Sign::Positive => {
                        slot = i;
                        break;
                    }
                    Sign::Negative => {}
                    // The outlines cross, so the regions overlap.
                    Sign::Zero => return Err(regions.touch(true)),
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
            if hollow {
                let Some(origin) = twins.edges.get(edge) else {
                    unreachable!("{edge:?} is on the hollow's outline, so it is a twin")
                };
                let rows = pieces.into_iter().map(|piece| (piece, origin.clone()));
                divided.twins.extend(rows);
            } else {
                let rows = pieces.into_iter().map(|piece| (piece, edge));
                divided.edges.extend(rows);
            }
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
            outline: cuts[k].outline,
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
    /// Writes where each of `parts`, all of one rim, stands ([`RimPlace`]):
    /// `single_hole` says whether the opened face has just one hole.
    pub(super) fn stand(&self, parts: &mut [RimPart], single_hole: bool, twins: &TwinIndex) {
        // A part lies in one region up to the other's outline, and that one
        // is the far side of the wall that ends there.
        // What the inset parts anew is cut by the seams of a round wall, and
        // the opened chart's own are gone from both regions here. So the loops
        // are the ones they were, every piece of an edge's twin is on the one
        // loop, and a bound that is of the same edges as an edge of the loop
        // is on it, whichever piece either is.
        let at_outer = |part: &RimPart| {
            let far = match part.of {
                RimOutline::Opened => RimOutline::Hollow,
                RimOutline::Hollow => RimOutline::Opened,
            };
            let outer = self.outlines.iter().find(|o| o.of == far && !o.ring);
            let outer = outer.unwrap_or_else(|| unreachable!("a face has an outer loop"));
            outer.edges.iter().any(|&edge| {
                let source = twins.edges.get(edge).cloned();
                part.bounds(far, &source.unwrap_or(EdgeOrigin::Edge(edge)))
            })
        };
        let stands: Vec<(RimOutline, bool)> = parts.iter().map(|p| (p.of, at_outer(p))).collect();
        // A wall that goes down round a hole ends in one part, all the way
        // round, however near the face's edge is: the two never meet.
        for (part, stand) in parts.iter_mut().zip(&stands) {
            let alone = stands.iter().filter(|&other| other == stand).count() == 1;
            part.place = match stand.1 {
                true if alone => RimPlace::Round,
                false if alone && single_hole => RimPlace::Hole,
                _ => RimPlace::Between,
            };
        }
    }
}

/// The loops of one region's difference, by what each bounds.
#[derive(Default)]
struct Sorted {
    outers: Vec<LoopKey>,
    holes: Vec<LoopKey>,
}

/// A hole and the outer boundary round it.
#[derive(Clone, Copy)]
struct Placed {
    hole: LoopKey,
    outer: LoopKey,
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
    let pieces = pieces(body, host, (lie, ways), regions, host_of, twins, band)?;
    let held = proven(&body.faces, host, EntityId::Face).outer;
    let bounds = match pieces.iter().position(|piece| piece.outer == held) {
        Some(at) if pieces[at].of == host_of => Held::Stays,
        Some(at) => Held::Turns(at),
        None => {
            let round = pieces.iter().position(|piece| piece.holes.contains(&held));
            Held::Hole(round.ok_or_else(|| regions.refuse(LIE_TORN))?)
        }
    };
    // A ring of a face that lies in `on` made a face that lies in `of`.
    let promoted = |body: &mut Body<T>, ring, on: RimOutline, of: RimOutline| {
        let made = if on == of {
            body.mfkrh_piece(ring)
        } else {
            body.mfkrh(ring, FaceSurface::Inherit)
        };
        made.map(|made| made.face).map_err(rim)
    };
    let filled = |body: &mut Body<T>, piece: &Piece, face| {
        let holes = piece.holes.iter().filter(|&&hole| hole != held);
        holes.copied().try_for_each(|hole| {
            let moved = body.ring_move(hole, face);
            moved.map(|_| ()).map_err(rim)
        })
    };
    // The piece that `host`'s own outer boundary is of has no face of its own
    // yet, and stands as `host`.
    let mut faces: Vec<FaceKey> = Vec::with_capacity(pieces.len());
    for piece in &pieces {
        let face = if piece.outer == held {
            host
        } else {
            let face = promoted(body, piece.outer, host_of, piece.of)?;
            filled(body, piece, face)?;
            face
        };
        faces.push(face);
    }
    match bounds {
        Held::Stays => {}
        Held::Hole(at) => {
            body.kfmrh(faces[at], host).map_err(rim)?;
            dead.faces.push(host);
        }
        // `host` faces the wrong way for it: its loops go to another face as
        // rings, and one of them comes back as the outer boundary of a face
        // made anew.
        Held::Turns(at) => {
            let other = (0..pieces.len()).find(|&other| other != at);
            let other = other.ok_or_else(|| regions.refuse(LIE_TORN))?;
            filled(body, &pieces[at], faces[other])?;
            body.kfmrh(faces[other], host).map_err(rim)?;
            dead.faces.push(host);
            faces[at] = promoted(body, held, pieces[other].of, pieces[at].of)?;
            filled(body, &pieces[at], faces[at])?;
        }
    }
    let of = pieces.iter().map(|piece| piece.of);
    Ok(faces.into_iter().zip(of).collect())
}

/// What the outer boundary of the face that [`join`] left bounds, by the
/// piece's index. It is one loop, so it is of one piece.
enum Held {
    /// A part that the face is: it has that outer boundary, and faces alike.
    Stays,
    /// A part with that outer boundary that faces the other way.
    Turns(usize),
    /// A hole of a part.
    Hole(usize),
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
    regions: &Regions,
    host_of: RimOutline,
    twins: &TwinIndex,
    band: Band,
) -> Result<Vec<Piece>, ShellError<T>> {
    let unread = || regions.refuse(TURN_UNREAD);
    let torn = || regions.refuse(LIE_TORN);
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
    let (mut on_opened, mut on_hollow) = (Sorted::default(), Sorted::default());
    let mut pieces: Vec<Piece> = Vec::new();
    let record = view.record();
    for key in record.loop_keys() {
        let clear = lie.outlines.iter().find(|o| o.key == key);
        let clear = clear.and_then(|o| Some((o, o.clear?)));
        let (of, outer) = if let Some((outline, of)) = clear {
            (of, (of == outline.of) != outline.ring)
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
                    // Each crossing keeps the two kinds apart, so a loop has
                    // both only where two crossings were read against each
                    // other.
                    if bounds.is_some_and(|(other, _)| other != of) {
                        return Err(torn());
                    }
                    bounds = Some((of, lie.outlines[way.outline].group));
                }
            }
            let (of, group) = bounds.ok_or_else(torn)?;
            let mut cut = lie.outlines.iter().filter(|o| o.group == group);
            let discs = match (cut.next(), cut.next(), cut.next()) {
                (Some(a), Some(b), None) => a.ring == b.ring,
                _ => false,
            };
            let outer = if discs {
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
        let sorted = match of {
            RimOutline::Opened => &mut on_opened,
            RimOutline::Hollow => &mut on_hollow,
        };
        if outer {
            sorted.outers.push(key);
            pieces.push(Piece {
                of,
                outer: key,
                holes: Vec::new(),
            });
        } else {
            sorted.holes.push(key);
        }
    }
    for (of, loops) in [
        (RimOutline::Opened, on_opened),
        (RimOutline::Hollow, on_hollow),
    ] {
        let placed: Vec<Placed> = match (&loops.outers[..], &loops.holes[..], facing(of)) {
            (_, [], _) => Vec::new(),
            (&[outer], holes, _) => holes.iter().map(|&hole| Placed { hole, outer }).collect(),
            (_, _, Some(plane)) => regions.nested(body, &loops, plane, band)?,
            // Off a plane a hole lies in the loop that stands for it.
            (outers, holes, None) => {
                let stands = |key| stands_for(body, key, twins);
                let twin = |hole| outers.iter().find(|&&outer| stands(outer) == stands(hole));
                let placed = holes.iter().map(|&hole| {
                    let outer = *twin(hole)?;
                    Some(Placed { hole, outer })
                });
                placed.collect::<Option<_>>().ok_or_else(unread)?
            }
        };
        for Placed { hole, outer } in placed {
            let piece = pieces.iter_mut().find(|piece| piece.outer == outer);
            let Some(piece) = piece else {
                unreachable!("{hole:?} was placed in an outer boundary of the same list")
            };
            piece.holes.push(hole);
        }
    }
    Ok(pieces)
}

/// The edges that a loop walks, in its order.
fn edges_of<T: Real>(body: &Body<T>, r#loop: LoopKey) -> Vec<EdgeKey> {
    let cycle = cycle_of(body, r#loop).into_iter();
    cycle
        .map(|he| proven(&body.half_edges, he, EntityId::HalfEdge).edge)
        .collect()
}

/// The operand's edges that a loop's stand for, sorted.
fn stands_for<T: Real>(body: &Body<T>, r#loop: LoopKey, twins: &TwinIndex) -> Vec<EdgeKey> {
    let edges = edges_of(body, r#loop).into_iter();
    let mut edges: Vec<EdgeKey> = edges
        .flat_map(|edge| match twins.edges.get(edge) {
            Some(origin) => origin.edges().to_vec(),
            None => vec![edge],
        })
        .collect();
    edges.sort_unstable();
    edges.dedup();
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
        .map(|way| {
            let (Source::Own(edge), Source::Twin(hollow)) =
                (source(way.opened), source(way.hollow))
            else {
                unreachable!("a way leaves along the opened face's own edge and along a twin")
            };
            RimCrossing {
                vertex: start(body, way.opened),
                edge,
                hollow,
                enters: way.enters,
            }
        })
        .collect()
}
