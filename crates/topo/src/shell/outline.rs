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
//! Along an edge between two opened faces no wall ends, and the two outlines
//! run along each other ([`Regions::shared`]). They part at the ends of that
//! stretch, where the walks change over as at a crossing ([`ties`]), and nothing
//! is left between them ([`close`]).
//!
//! At a crossing the four ways out alternate, so its two parts lie across
//! from each other, one of each kind, and each kind's boundary is traced
//! the way its face's boundary is.

use geom_brep::FaceSense;
use geom_core::k_stats::decide;
use geom_core::ladder::{Aborts, Refusal};
use geom_core::{Band, Decide, Margin, NonzeroSign, Point3, Real, Sign, Tol};

use super::beside::{Fused, Stretch, StretchEnd};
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
use crate::validate::{KnownMeetings, LoopCrossing, NoCrossings};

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
    /// The region whose face [`join`] keeps.
    pub(super) keeps: RimOutline,
    /// The face a refusal names.
    pub(super) designated: FaceKey,
    /// The stretches where the hollow's outline runs along the opened face's
    /// own, each the opened face's edge and the hollow's: another opened face
    /// is on its other side, so no wall ends there ([`super::beside`]).
    pub(super) shared: Vec<(EdgeKey, EdgeKey)>,
    /// Those that are one edge already, the two faces on its two sides: the
    /// rim of an opened face beside this one left it ([`Fused`]).
    pub(super) fused: Vec<EdgeKey>,
    /// The vertices on one point at the ends of those, the opened face's
    /// first.
    pub(super) ties: Vec<Tied>,
}

/// A vertex of the opened face's outline and one of the hollow's, on one
/// point.
#[derive(Clone, Copy)]
pub(super) struct Tied {
    pub(super) opened: VertexKey,
    pub(super) hollow: VertexKey,
    /// Whether the hollow's is the one that stays.
    pub(super) keeps_hollow: bool,
}

impl Tied {
    /// Whether the two are one vertex already.
    fn one(&self) -> bool {
        self.opened == self.hollow
    }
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
        ShellError::OpeningTouched {
            face: self.designated,
            thicker: opens,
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

    /// The region that lies outside the other beside walls that all go down
    /// from the opened face, on `side`: the hollow is inside the operand's
    /// outer shell, and round its void.
    pub(super) fn outer(side: RimShell) -> RimOutline {
        match side {
            RimShell::Outer => RimOutline::Opened,
            RimShell::Void => RimOutline::Hollow,
        }
    }

    /// The face that stays, and the one that dies.
    fn host(&self) -> (FaceKey, FaceKey) {
        match self.keeps {
            RimOutline::Opened => (self.opened, self.hollow),
            RimOutline::Hollow => (self.hollow, self.opened),
        }
    }

    /// Keeps the other face where the rim has parts in its region alone and the
    /// two faces have an edge already. Such a rim can have one part, and no
    /// face beside it on the surface to turn the kept one by.
    pub(super) fn keep_a_part<T: Real>(&mut self, lie: &Lie<T>, ways: &[Way]) {
        let met = ways.iter().flat_map(Way::beside);
        let mut parts = lie.outlines.iter().map(|o| o.clear).chain(met).flatten();
        let other = match self.keeps {
            RimOutline::Opened => RimOutline::Hollow,
            RimOutline::Hollow => RimOutline::Opened,
        };
        let first = parts.next();
        if !self.fused.is_empty() && first == Some(other) && parts.all(|of| of == other) {
            self.keeps = other;
        }
    }

    /// **How the outlines lie**: where each of the opened face's crosses each
    /// of the hollow's, and, of an outline that crosses none, which side of
    /// the other region it is on.
    ///
    /// # Errors
    ///
    /// Where two meet away from the shared stretches and do not cross (at a
    /// corner, along an edge or in a touch), [`ShellError::OpeningTouched`];
    /// [`ShellError::OpenFaceRimNotExpressible`] where that or a side is not
    /// read;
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
                let tied = self.tied(body, (outlines[a].key, outlines[b].key));
                if found.is_empty() && !tied {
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
        if outlines.iter().all(|o| o.clear.is_some()) && apart(0) && apart(first) {
            return Err(ShellError::OpeningFilled {
                face: self.designated,
            });
        }
        Ok(Lie { outlines, cuts })
    }

    /// Whether a loop that [`splice`] left runs along a shared stretch and back,
    /// with nothing between.
    fn spent<T: Real>(&self, body: &Body<T>, r#loop: LoopKey) -> bool {
        cycle_of(body, r#loop).into_iter().all(|he| {
            let edge = proven(&body.half_edges, he, EntityId::HalfEdge).edge;
            self.shared.iter().any(|&(a, b)| a == edge || b == edge)
        })
    }

    /// Whether the two outlines have a vertex on one point.
    fn tied<T: Real>(&self, body: &Body<T>, (opened, hollow): (LoopKey, LoopKey)) -> bool {
        let of = |r#loop, vertex| {
            cycle_of(body, r#loop)
                .into_iter()
                .any(|he| start(body, he) == vertex)
        };
        self.ties
            .iter()
            .any(|tie| of(opened, tie.opened) && of(hollow, tie.hollow))
    }

    fn crossings<T: Decide + crate::props::AtRestPolicy>(
        &self,
        body: &Body<T>,
        opened: &Outline,
        hollow: &Outline,
        band: Band,
    ) -> Result<Vec<LoopCrossing<T>>, ShellError<T>> {
        let vertices: Vec<_> = (self.ties.iter())
            .map(|tie| (tie.opened, tie.hollow))
            .collect();
        let known = KnownMeetings {
            edges: &self.shared,
            vertices: &vertices,
        };
        let read = crate::validate::loop_crossings(body, opened.key, hollow.key, &known, band);
        read.map_err(|none| match none {
            NoCrossings::Meet => self.touch(self.overlap(body, band)),
            NoCrossings::Unread => self.refuse(UNREAD),
            NoCrossings::Undecided(source) => ShellError::Escalated { source },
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
    /// The pieces that the rims before this one made of the operand's edges.
    pub(super) before: Vec<(EdgeKey, EdgeKey)>,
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
        let own = self.edges.iter().chain(&self.before);
        let own = own.into_iter().find(|&&(piece, _)| piece == edge);
        Source::Own(own.map_or(edge, |row| row.1))
    }
}

/// The two half-edges that leave a place where the outlines meet, one along
/// each, until the two vertices there are one.
pub(super) struct Way {
    opened: HeKey,
    hollow: HeKey,
    meets: Meets,
    /// The opened face's outline, as [`Cut::outline`].
    outline: usize,
}

/// How two outlines meet at a [`Way`].
#[derive(Clone, Copy)]
enum Meets {
    /// They cross. Says whether the opened face's runs into the hollow's
    /// region there.
    Cross { enters: bool },
    /// They run along each other on one side of the vertex, or on both.
    Tie {
        /// The region that the part beside each half-edge lies in, where the
        /// half-edge is on no shared stretch.
        beside: [Option<RimOutline>; 2],
        keeps_hollow: bool,
        /// Whether the two vertices are one already.
        one: bool,
    },
}

impl Way {
    /// The region that the part beside each half-edge lies in, the opened
    /// face's half-edge first: past a crossing where the opened face's outline
    /// runs into the hollow's region, it bounds what is outside the opened
    /// face.
    fn beside(&self) -> [Option<RimOutline>; 2] {
        match self.meets {
            Meets::Cross { enters: true } => [Some(RimOutline::Hollow), Some(RimOutline::Opened)],
            Meets::Cross { enters: false } => [Some(RimOutline::Opened), Some(RimOutline::Hollow)],
            Meets::Tie { beside, .. } => beside,
        }
    }
}

/// The ways at the ties of `regions`, which [`splice`] takes with those at the
/// crossings.
///
/// Where the outlines part at a tie, the part of the rim between them lies in
/// the opened face where the walk round it, along the one and back along the
/// other, turns as the opened face's outline does.
pub(super) fn ties<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    regions: &Regions,
    lie: &Lie<T>,
    thickness: T,
    band: Band,
) -> Result<Vec<Way>, ShellError<T>> {
    let loops = |of: RimOutline| {
        let all = lie.outlines.iter().enumerate();
        all.filter(move |(_, o)| o.of == of)
    };
    let around = |of: RimOutline, vertex: VertexKey| {
        loops(of)
            .find_map(|(index, outline)| {
                let cycle = cycle_of(body, outline.key);
                let at = cycle.iter().position(|&he| start(body, he) == vertex)?;
                let into = cycle[(at + cycle.len() - 1) % cycle.len()];
                Some((into, cycle[at], index))
            })
            .unwrap_or_else(|| unreachable!("{vertex:?} is tied on an outline of the rim"))
    };
    let edge_of = |he| proven(&body.half_edges, he, EntityId::HalfEdge).edge;
    let shared = |he| {
        let edge = edge_of(he);
        regions.shared.iter().any(|&(a, b)| a == edge || b == edge)
    };
    // The direction away from the vertex along a half-edge that ends there.
    let away = |he: HeKey, leaves: bool| {
        let edge = edge_of(he);
        let data = body.linked_edge(edge, EntityId::HalfEdge(he), "edge");
        let Some(curve) = data.certified() else {
            unreachable!("{edge:?} was read for crossings, so it has a carrier")
        };
        let (t0, t1) = curve.params();
        let at_start = (data.record().he_plus == he) == leaves;
        if at_start {
            curve.carrier().deriv(t0).normalize()
        } else {
            -curve.carrier().deriv(t1).normalize()
        }
    };
    let mut ways = Vec::with_capacity(regions.ties.len());
    for tie in &regions.ties {
        let (o_in, o_out, outline) = around(RimOutline::Opened, tie.opened);
        let (h_in, h_out, _) = around(RimOutline::Hollow, tie.hollow);
        let view = body.proven_face(regions.opened);
        let at = body.resolve_vertex_point(tie.opened, crate::live::Proven);
        let sense = view.record().sense;
        let out = geom_brep::implicit_outward_normal(view.expect_described(), sense, at).vec();
        let part = |from: geom_core::Vec3<T>, to: geom_core::Vec3<T>| {
            let turn = from.cross(to).dot(out) * thickness;
            match sign(ShellRead::OutlineEnters, Margin::of(turn), band)? {
                Sign::Positive => Ok(Some(RimOutline::Opened)),
                Sign::Negative => Ok(Some(RimOutline::Hollow)),
                Sign::Zero => Err(regions.touch(true)),
            }
        };
        let beside = [
            if shared(o_out) {
                None
            } else {
                part(away(o_out, true), away(h_in, false))?
            },
            if shared(h_out) {
                None
            } else {
                part(away(h_out, true), away(o_in, false))?
            },
        ];
        ways.push(Way {
            opened: o_out,
            hollow: h_out,
            meets: Meets::Tie {
                beside,
                keeps_hollow: tie.keeps_hollow,
                one: tie.one(),
            },
            outline,
        });
    }
    Ok(ways)
}

/// **The two outlines' shared stretches made ready to join**: the opened
/// face's edges divided where a stretch ends inside one, and the hollow's
/// where one runs on. Returns the stretches,
/// each the opened face's edge and the hollow's, the vertices that the two
/// have on one point, and the pieces.
#[allow(clippy::type_complexity)]
pub(super) fn tie<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    stretches: &[Stretch<T>],
    (fused, twins): (&Fused, &TwinIndex),
    designated: FaceKey,
    tol: Tol,
) -> Result<(Vec<(EdgeKey, EdgeKey)>, Vec<Tied>, Divided), ShellError<T>> {
    let mut shared = Vec::with_capacity(stretches.len());
    let mut ties: Vec<Tied> = Vec::new();
    let mut divided = Divided {
        before: fused.pieces.clone(),
        ..Divided::default()
    };
    for stretch in stretches {
        let (mut piece, mut mouth) = (stretch.edge, stretch.mouth);
        let rim = |error: EulerOpError| ShellError::Rim {
            face: designated,
            error: error.from_driver(),
        };
        // From the far end, so that the piece that keeps its key holds the
        // other.
        for (stop, far) in [(&stretch.ends[1], true), (&stretch.ends[0], false)] {
            let mut hollow = fused.vertex(stop.vertex);
            let opened = match stop.at {
                StretchEnd::Corner(vertex) if fused.vertex(vertex) == hollow => hollow,
                StretchEnd::Corner(vertex) => {
                    // One point by how the mouth was cut.
                    let at = body.resolve_vertex_point(vertex, crate::live::Proven);
                    if body.move_vertices(&[vertex, hollow], at).is_none() {
                        unreachable!("both vertices were read on the outlines")
                    }
                    vertex
                }
                StretchEnd::Along(t) => {
                    let made = body.split_edge_onto(piece, t, hollow, tol).map_err(rim)?;
                    if divided.edges.last().is_none_or(|row| row.0 != stretch.edge) {
                        divided.edges.push((made.new_edge, stretch.edge));
                        divided.edges.push((stretch.edge, stretch.edge));
                    } else {
                        divided.edges.insert(0, (made.new_edge, stretch.edge));
                    }
                    if !far {
                        piece = made.new_edge;
                    }
                    made.vertex
                }
                StretchEnd::Past(vertex, t) => {
                    let opened = fused.vertex(vertex);
                    let made = body.split_edge_onto(mouth, t, opened, tol).map_err(rim)?;
                    let Some(origin) = twins.edges.get(stretch.mouth) else {
                        unreachable!("{mouth:?} bounds the hollow, whose every edge is a twin")
                    };
                    let rows = [(mouth, origin.clone()), (made.new_edge, origin.clone())];
                    let held = divided.twins.iter().position(|row| row.0 == mouth);
                    let at = held.map_or(divided.twins.len(), |at| {
                        divided.twins.remove(at);
                        at
                    });
                    divided.twins.splice(at..at, rows);
                    // The stretch lies before its far end, as the operand's edge
                    // runs, and after its near one.
                    if far != stretch.alike {
                        mouth = made.new_edge;
                    }
                    hollow = made.vertex;
                    opened
                }
            };
            if ties.iter().all(|tie| tie.hollow != hollow) {
                ties.push(Tied {
                    opened,
                    hollow,
                    keeps_hollow: matches!(stop.at, StretchEnd::Along(_)),
                });
            }
        }
        shared.push((piece, mouth));
    }
    Ok((shared, ties, divided))
}

/// Divides every outline at every cut on it: a vertex on each of the two
/// that cross, both on one stored point. Returns the ways there and those of
/// `met`, at the ties.
pub(super) fn divide<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    cuts: &[Cut<T>],
    regions: &Regions,
    twins: &TwinIndex,
    (met, mut divided): (Vec<Way>, Divided),
    band: Band,
    tol: Tol,
) -> Result<(Vec<Way>, Divided), ShellError<T>> {
    let tied: Vec<_> = (met.iter())
        .map(|way| [way.opened, way.hollow].map(|he| start(body, he)))
        .collect();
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
                    unreachable!("{edge:?} bounds the hollow, whose every edge is a twin")
                };
                let rows = pieces.into_iter().map(|piece| (piece, origin.clone()));
                divided.twins.extend(rows);
            } else {
                // A piece that a shared stretch left is the same edge's.
                let held = divided.edges.iter().position(|&(piece, _)| piece == edge);
                let before = divided.before.iter().find(|row| row.0 == edge);
                let before = before.map_or(edge, |row| row.1);
                let source = held.map_or(before, |at| divided.edges.remove(at).1);
                let rows = pieces.into_iter().map(|piece| (piece, source));
                divided.edges.extend(rows);
            }
        }
    }
    // The half-edge of the outline of `he` that leaves `at`: one, as an
    // outline passes a vertex once.
    let leaving = |he: HeKey, at: Option<VertexKey>| {
        cycle_of(body, loop_of(body, he))
            .into_iter()
            .find(|&he| Some(start(body, he)) == at)
            .unwrap_or_else(|| unreachable!("each cut put a vertex on the loop of {he:?}"))
    };
    let crossed = (0..cuts.len()).map(|k| Way {
        opened: leaving(cuts[k].opened.0, on_opened[k]),
        hollow: leaving(cuts[k].hollow.0, on_hollow[k]),
        meets: Meets::Cross {
            enters: cuts[k].enters,
        },
        outline: cuts[k].outline,
    });
    // The half-edge that left a tie may be of the edge's far piece now.
    let met = met.into_iter().zip(tied).map(|(way, at)| Way {
        opened: leaving(way.opened, Some(at[0])),
        hollow: leaving(way.hollow, Some(at[1])),
        ..way
    });
    Ok((crossed.chain(met).collect(), divided))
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
    if !regions.fused.is_empty() {
        fuse(body, (host, guest), regions, dead, tol)?;
        for (face, ring) in promoted {
            let carried = loop_rekeyed(body, ring, from, onto);
            let killed = body
                .kfmrh_describing(host, face, &carried, tol)
                .map_err(rim)?;
            dead.surfaces.extend(killed.killed_surface);
        }
        return Ok(host);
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

/// [`join`] where the two faces have an edge already: the face that dies is
/// merged across it, and any other such edge then has the one face on both of
/// its sides, and goes.
fn fuse<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    (host, guest): (FaceKey, FaceKey),
    regions: &Regions,
    dead: &mut ShellRetired,
    tol: Tol,
) -> Result<(), ShellError<T>> {
    let rim = |error| regions.rim(error);
    let sides = |body: &Body<T>, edge| {
        let data = proven(&body.edges, edge, EntityId::Edge);
        [data.he_plus, data.he_minus]
    };
    let mut fused = regions.fused.iter().copied();
    let Some(first) = fused.next() else {
        unreachable!("asked where there is such an edge")
    };
    let going = sides(body, first)
        .into_iter()
        .find(|&he| body.face_of_linked(he) == guest)
        .ok_or_else(|| regions.refuse(LIE_TORN))?;
    let surface = |body: &Body<T>, face| proven(&body.faces, face, EntityId::Face).surface;
    let (from, onto) = (surface(body, guest), surface(body, host));
    let outer = proven(&body.faces, guest, EntityId::Face).outer;
    let mut carried: Vec<_> = Vec::new();
    for (edge, description) in loop_rekeyed(body, outer, from, onto) {
        if edge == first || carried.iter().any(|&(held, _)| held == edge) {
            continue;
        }
        let description = if regions.fused.contains(&edge) {
            // It has the one face on both of its sides until it goes.
            geom_brep::EdgeDescriptionSpec::Chart {
                surface: onto,
                image: None,
                wrap: false,
                declared: None,
            }
        } else {
            description
        };
        carried.push((edge, description));
    }
    let killed = body.kef_describing(going, &carried, tol).map_err(rim)?;
    dead.faces.push(killed.killed_face);
    dead.loops.push(killed.killed_loop);
    dead.surfaces.extend(killed.killed_surface);
    // An edge that ends inside the opening has a vertex there with no other
    // edge, and the two go together. That may leave the next one so. An edge
    // that has none goes between two outlines, and parts them.
    let mut rest: Vec<EdgeKey> = fused.collect();
    while !rest.is_empty() {
        let turn = rest.iter().enumerate().find_map(|(k, &edge)| {
            let [a, b] = sides(body, edge);
            let next = |he| proven(&body.half_edges, he, EntityId::HalfEdge).next;
            let into = [(a, b), (b, a)].into_iter().find(|&(i, o)| next(i) == o);
            into.map(|(into, _)| (k, into))
        });
        if let Some((k, into)) = turn {
            rest.remove(k);
            let killed = body.kev_describing(into, &[], tol).map_err(rim)?;
            dead.vertices.push(killed.killed_vertex);
        } else if let Some(edge) = rest.pop() {
            let [a, b] = sides(body, edge);
            body.kemr(a, b).map_err(rim)?;
        }
    }
    Ok(())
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
        // The edge that went with the join had both ways on it.
        if matches!(way.meets, Meets::Tie { one: true, .. }) {
            continue;
        }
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
        let kept = match way.meets {
            Meets::Tie {
                keeps_hollow: true, ..
            } => start(body, b),
            _ => start(body, a),
        };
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
    (regions, twins): (&Regions, &TwinIndex),
    dead: &mut ShellRetired,
    band: Band,
    tol: Tol,
) -> Result<Vec<(FaceKey, RimOutline)>, ShellError<T>> {
    let rim = |error| regions.rim(error);
    let host_of = regions.keeps;
    let pieces = pieces(body, host, (lie, ways), regions, host_of, twins, band)?;
    let held = proven(&body.faces, host, EntityId::Face).outer;
    let spent: Vec<LoopKey> = (body.proven_face(host).record().loop_keys())
        .filter(|&key| regions.spent(body, key))
        .collect();
    let bounds = match pieces.iter().position(|piece| piece.outer == held) {
        _ if spent.contains(&held) => Held::Spent,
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
    let mut closing: Vec<FaceKey> = Vec::with_capacity(spent.len());
    for &ring in spent.iter().filter(|&&key| key != held) {
        closing.push(promoted(body, ring, host_of, host_of)?);
    }
    match bounds {
        Held::Stays => {}
        Held::Spent => {
            close(body, host, regions, dead, tol)?;
            dead.faces.push(host);
        }
        Held::Hole(at) => {
            body.kfmrh(faces[at], host).map_err(rim)?;
            dead.faces.push(host);
        }
        // `host` faces the wrong way for it: its loops go to another face as
        // rings, and one of them comes back as the outer boundary of a face
        // made anew.
        Held::Turns(at) => {
            let other = (0..pieces.len()).find(|&other| other != at);
            let other = other.map(|other| (faces[other], pieces[other].of));
            let other = other.or_else(|| Some((*closing.first()?, host_of)));
            let (other, of) = other.ok_or_else(|| regions.refuse(LIE_TORN))?;
            filled(body, &pieces[at], other)?;
            body.kfmrh(other, host).map_err(rim)?;
            dead.faces.push(host);
            faces[at] = promoted(body, held, of, pieces[at].of)?;
            filled(body, &pieces[at], faces[at])?;
        }
    }
    for face in closing {
        close(body, face, regions, dead, tol)?;
    }
    let of = pieces.iter().map(|piece| piece.of);
    Ok(faces.into_iter().zip(of).collect())
}

/// What the outer boundary of the face that [`join`] left bounds, by the
/// piece's index. It is one loop, so it is of one piece.
enum Held {
    /// No part: the two regions share all of it.
    Spent,
    /// A part that the face is: it has that outer boundary, and faces alike.
    Stays,
    /// A part with that outer boundary that faces the other way.
    Turns(usize),
    /// A hole of a part.
    Hole(usize),
}

/// **A shared stretch closed**: `face`, which lies between the opened face's
/// edge and the hollow's along one, dies with the hollow's edge. One edge is
/// left, between the other opened face and the hollow's face behind it.
fn close<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    face: FaceKey,
    regions: &Regions,
    dead: &mut ShellRetired,
    tol: Tol,
) -> Result<(), ShellError<T>> {
    let hes = body.proven_face(face).half_edges();
    let edge_of = |he| proven(&body.half_edges, he, EntityId::HalfEdge).edge;
    let ours = |he: &HeKey| regions.shared.iter().any(|&(_, edge)| edge == edge_of(*he));
    let (Some(&going), Some(&stays)) = (
        hes.iter().find(|he| ours(he)),
        hes.iter().find(|he| !ours(he)),
    ) else {
        unreachable!("a spent loop runs along the opened face's edge and back along the hollow's")
    };
    let kept = edge_of(stays);
    let [a, b] = [going, stays].map(|he| {
        let mate = body.proven_mate(he, crate::live::link(EntityId::Face(face), "cycle"));
        let face = body.face_of_linked(mate.mate);
        proven(&body.faces, face, EntityId::Face).surface
    });
    // The two lie on one surface, which says nothing of where on it the edge
    // is, and it goes with the other face's rim.
    let spec = geom_brep::EdgeDescriptionSpec::OnPair {
        pair: geom_brep::SurfacePair::new(a, b),
        declared: None,
    };
    let killed = body
        .kef_describing(going, &[(kept, spec)], tol)
        .map_err(|error| regions.rim(error))?;
    dead.edges.push(killed.killed_edge);
    dead.surfaces.extend(killed.killed_surface);
    Ok(())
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
    for key in record.loop_keys().filter(|&key| !regions.spent(body, key)) {
        let clear = lie.outlines.iter().find(|o| o.key == key);
        let clear = clear.and_then(|o| Some((o, o.clear?)));
        let (of, outer) = if let Some((outline, of)) = clear {
            (of, (of == outline.of) != outline.ring)
        } else {
            let mut bounds: Option<(RimOutline, usize)> = None;
            for way in ways {
                let [opened, hollow] = way.beside();
                for (he, of) in [(way.opened, opened), (way.hollow, hollow)] {
                    let Some(of) = of.filter(|_| loop_of(body, he) == key) else {
                        continue;
                    };
                    // Each way keeps the two kinds apart, so a loop has both
                    // only where two ways were read against each other.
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
        .filter_map(|way| {
            let Meets::Cross { enters } = way.meets else {
                return None;
            };
            let (Source::Own(edge), Source::Twin(hollow)) =
                (source(way.opened), source(way.hollow))
            else {
                unreachable!("a way leaves along the opened face's own edge and along a twin")
            };
            Some(RimCrossing {
                vertex: start(body, way.opened),
                edge,
                hollow,
                enters,
            })
        })
        .collect()
}
