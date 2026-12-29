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

use super::square::{Stretch, StretchEnd};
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
use crate::validate::{KnownMeetings, LoopCrossing, NoCrossings};

const BESIDE_OPEN: &str = "it shares an edge with another open face, so no wall ends there";
const UNREAD: &str = "whether an outline of the open face meets one of the hollow behind it could \
                      not be read";
const PLACE_UNREAD: &str = "whether an outline of the open face lies over the hollow behind it, \
                            or one of the hollow's over the face, could not be read";
const END_CROSSED: &str = "a wall's square end runs on past its own edge there, and comes out from \
                           under a wall that rises";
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
    /// The stretches where the hollow's outline runs along the opened face's
    /// own, each the opened face's edge and the hollow's: a wall ends square
    /// there, and nothing of the opened face is left beside it
    /// ([`super::square`]).
    pub(super) shared: Vec<(EdgeKey, EdgeKey)>,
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
        if self.beside_open {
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
        // The groups of the outlines that meet another.
        let mut met: Vec<usize> = Vec::new();
        for a in 0..first {
            for b in first..outlines.len() {
                let found = self.crossings(body, (outlines[a].key, outlines[b].key), band)?;
                let tied = self.tied(body, (outlines[a].key, outlines[b].key));
                if found.is_empty() && !tied {
                    continue;
                }
                met.push(outlines[a].group.min(outlines[b].group));
                let group = outlines[a].group.min(outlines[b].group);
                let of_either = [outlines[a].group, outlines[b].group];
                for outline in &mut outlines {
                    if of_either.contains(&outline.group) {
                        outline.group = group;
                    }
                }
                for cut in &mut cuts {
                    if of_either.contains(&cut.group) {
                        cut.group = group;
                    }
                }
                for at in &mut met {
                    if of_either.contains(at) {
                        *at = group;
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
            if met.contains(&outline.group) {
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
        if met.is_empty() && apart(0) && apart(first) {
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
        (opened, hollow): (LoopKey, LoopKey),
        band: Band,
    ) -> Result<Vec<LoopCrossing<T>>, ShellError<T>> {
        let vertices: Vec<_> = (self.ties.iter())
            .map(|tie| (tie.opened, tie.hollow))
            .collect();
        let known = KnownMeetings {
            edges: &self.shared,
            vertices: &vertices,
        };
        let read = crate::validate::loop_crossings(body, opened, hollow, &known, band);
        read.map_err(|none| match none {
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
            Sign::Positive => Ok(true),
            Sign::Negative => Ok(false),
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

/// The two half-edges that leave a place where the outlines meet, one along
/// each, until the two vertices there are one.
pub(super) struct Way {
    opened: HeKey,
    hollow: HeKey,
    meets: Meets,
    group: usize,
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
    let loops = |of: RimOutline| lie.outlines.iter().filter(move |o| o.of == of);
    let around = |of: RimOutline, vertex: VertexKey| {
        loops(of)
            .find_map(|outline| {
                let cycle = cycle_of(body, outline.key);
                let at = cycle.iter().position(|&he| start(body, he) == vertex)?;
                let into = cycle[(at + cycle.len() - 1) % cycle.len()];
                Some((into, cycle[at], outline.group))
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
        let (o_in, o_out, group) = around(RimOutline::Opened, tie.opened);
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
                Sign::Zero => Err(regions.touch()),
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
            },
            group,
        });
    }
    Ok(ways)
}

/// **The two outlines' shared stretches made ready to join**: the opened
/// face's edges divided where a stretch ends inside one. Returns the stretches,
/// each the opened face's edge and the hollow's, the vertices that the two
/// have on one point, and the pieces.
#[allow(clippy::type_complexity)]
pub(super) fn tie<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    stretches: &[Stretch<T>],
    designated: FaceKey,
    tol: Tol,
) -> Result<(Vec<(EdgeKey, EdgeKey)>, Vec<Tied>, Divided), ShellError<T>> {
    let mut shared = Vec::with_capacity(stretches.len());
    let mut ties: Vec<Tied> = Vec::new();
    let mut divided = Divided::default();
    for stretch in stretches {
        let mut piece = stretch.edge;
        // From the far end, so that the piece that keeps its key holds the
        // other.
        for (stop, far) in [(&stretch.ends[1], true), (&stretch.ends[0], false)] {
            let opened = match stop.at {
                StretchEnd::Corner(vertex) => {
                    // One point by how the mouth was cut.
                    let at = body.resolve_vertex_point(vertex, crate::live::Proven);
                    if body.move_vertices(&[vertex, stop.vertex], at).is_none() {
                        unreachable!("both vertices were read on the outlines")
                    }
                    vertex
                }
                StretchEnd::Along(t) => {
                    let made =
                        body.split_edge_onto(piece, t, stop.vertex, tol)
                            .map_err(|error| ShellError::Rim {
                                face: designated,
                                error: error.from_driver(),
                            })?;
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
            };
            if ties.iter().all(|tie| tie.hollow != stop.vertex) {
                ties.push(Tied {
                    opened,
                    hollow: stop.vertex,
                    keeps_hollow: matches!(stop.at, StretchEnd::Along(_)),
                });
            }
        }
        shared.push((piece, stretch.mouth));
    }
    Ok((shared, ties, divided))
}

/// Divides every outline at every cut on it: a vertex on each of the two
/// that cross, both on one stored point.
pub(super) fn divide<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    cuts: &[Cut<T>],
    regions: &Regions,
    twins: &TwinIndex,
    mut divided: Divided,
    band: Band,
    tol: Tol,
) -> Result<(Vec<Way>, Divided), ShellError<T>> {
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
                    return Err(regions.refuse(END_CROSSED));
                };
                (&mut divided.twins, source)
            } else {
                // A piece that a shared stretch left is the same edge's.
                let held = divided.edges.iter().position(|&(piece, _)| piece == edge);
                let source = held.map_or(edge, |at| divided.edges.remove(at).1);
                (&mut divided.edges, source)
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
            meets: Meets::Cross {
                enters: cuts[k].enters,
            },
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
            (Some((a, b)), 2) if !a.ring && !b.ring => RimPlace::Round,
            (Some((a, b)), 2) if a.ring && b.ring && single_hole => RimPlace::Hole,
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
    tol: Tol,
) -> Result<Vec<(FaceKey, RimOutline)>, ShellError<T>> {
    let rim = |error| regions.rim(error);
    let host_of = match regions.side {
        RimShell::Outer => RimOutline::Opened,
        RimShell::Void => RimOutline::Hollow,
    };
    let pieces = pieces(body, host, (lie, ways), (regions, host_of), twins, band)?;
    let held = proven(&body.faces, host, EntityId::Face).outer;
    let spent: Vec<LoopKey> = (body.proven_face(host).record().loop_keys())
        .filter(|&key| regions.spent(body, key))
        .collect();
    let stays = |piece: &Piece| piece.outer == held && piece.of == host_of;
    // A ring of `face`, which lies in `on`, made a face that lies in `of`.
    let promoted = |body: &mut Body<T>, ring, (on, of): (RimOutline, RimOutline)| {
        let made = if on == of {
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
    for &ring in spent.iter().filter(|&&key| key != held) {
        let face = promoted(body, ring, (host_of, host_of))?;
        close(body, face, regions, dead, band, tol)?;
    }
    if spent.contains(&held) {
        close(body, host, regions, dead, band, tol)?;
        dead.faces.push(host);
    } else if !pieces.iter().any(stays) {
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

/// The description of `edge` between two faces, `of` their surfaces, along
/// `carrier` over `span`.
pub(super) fn of_pair<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    (edge, sides): (EdgeKey, [FaceKey; 2]),
    of: [(crate::geometry::SurfaceKey, &geom::Surface<T>); 2],
    (carrier, span): (&geom::Curve3<T>, (T, T)),
    band: Band,
) -> Result<geom_brep::EdgeDescriptionSpec<T>, ShellError<T>> {
    if !geom_brep::must_carry_reads(of[0].1, of[1].1) {
        return Ok(geom_brep::EdgeDescriptionSpec::Intersection {
            pair: geom_brep::SurfacePair::new(of[0].0, of[1].0),
            selector: geom_brep::CurveSelector::Witness(carrier.mid_point(span.0, span.1)),
        });
    }
    let reach = crate::wedge_reach::wedge_reach_unfinished(body, sides, carrier, span, band);
    geom_brep::reask_pair(of, carrier, span, reach.bounds(), None, band)
        .map_err(|refusal| super::rim_seam_refusal(edge, refusal))
}

/// **A shared stretch closed**: `face`, which lies between the opened face's
/// edge and the hollow's along one, dies with the hollow's edge, and the
/// wall's strip has the opened face's own.
fn close<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    face: FaceKey,
    regions: &Regions,
    dead: &mut ShellRetired,
    band: Band,
    tol: Tol,
) -> Result<(), ShellError<T>> {
    let rim = |error| regions.rim(error);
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
    let [strip, wall] = [going, stays].map(|he| super::face_across(body, he));
    let sides = [strip, wall];
    let of = sides.map(|face| {
        let surface = proven(&body.faces, face, EntityId::Face).surface;
        (surface, body.proven_face(face).expect_described())
    });
    let curve = body.stored_curve(kept).map_err(rim)?;
    let spec = of_pair(
        body,
        (kept, sides),
        of,
        (curve.carrier(), curve.params()),
        band,
    )?;
    let killed = body
        .kef_describing(going, &[(kept, spec)], tol)
        .map_err(rim)?;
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
                    if bounds.is_some_and(|(other, _)| other != of) {
                        return Err(unread());
                    }
                    bounds = Some((of, way.group));
                }
            }
            let (of, group) = bounds.ok_or_else(unread)?;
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
                let twin = |hole| outers.iter().find(|&&outer| stands(outer) == stands(hole));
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
        .filter_map(|way| {
            let Meets::Cross { enters } = way.meets else {
                return None;
            };
            Some(RimCrossing {
                vertex: start(body, way.opened),
                edge: source(way.opened).1,
                hollow: source(way.hollow).1,
                enters,
            })
        })
        .collect()
}
